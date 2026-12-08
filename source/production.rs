//! Turns an `inkscape.svg` tree into the production `index.svg` tree, by
//! editing the code directly (no Inkscape export):
//! - drops the editor settings and every `inkscape:`/`sodipodi:` attribute;
//! - guides become `<line>`s: inkscape.svg keeps a hidden `<line>` next to an
//!   editable `<path>` (Inkscape only edits paths); index.svg keeps the line;
//! - text becomes outlines: each `<text>` is dropped and the hidden outline
//!   next to it is shown, so index.svg needs no font; font properties go;
//! - drops other hidden elements (`display: none`);
//! - turns `style` properties into SVG attributes, in the same order;
//! - writes colors as `rgb(r g b)` and evaluates `calc(a * b)`;
//! - keeps a `<g>` only when it is needed to select a part of the asset:
//!   an empty `index`/`template` group is dropped; when only one is left, its
//!   attributes move up to `<svg>`; any other `<g>` with a single child is
//!   removed and its attributes move down to that child;
//! - a light/dark color theme (`inherit`): the theme colors (the only thing
//!   that needs CSS) go into a `<style>` on `:root`, or on a structural
//!   selector when one element needs its own color. The light theme
//!   (`white`) is the default, the dark one (`black`) is inside
//!   `@media (prefers-color-scheme: dark)`. No classes.

use crate::node::{Node, number, parse_style};
use crate::theme::{ColorTheme, Palette, rgb};

pub fn index(tree: &Node, theme: ColorTheme) -> Node {
	let mut root = convert(tree, 0)
		.into_iter()
		.next()
		.expect("the root is never hidden");
	lift_single_group(&mut root);
	root.children = root.children.into_iter().map(unwrap_single).collect();
	let mut rules: Vec<(String, String, Palette)> = Vec::new();
	colors(&mut root, ":root", theme, &mut rules);
	if !rules.is_empty() {
		root.children
			.insert(0, Node::new("style").text(css(&rules, theme)));
	}
	root
}

/// `index` and `template` are both kept only when both are present: each
/// can then be selected on its own. A single one is not needed: `<svg>`
/// selects it, so its attributes move up to `<svg>`.
fn lift_single_group(root: &mut Node) {
	if root.children.len() == 1 && root.children[0].name == "g" {
		let group = root.children.remove(0);
		root.attributes.extend(group.attributes);
		root.children = group.children;
	}
}

/// A `<g>` with exactly one child is not needed: it is removed and its
/// attributes move down to the child (see [`merge`]). Applied bottom-up.
fn unwrap_single(mut node: Node) -> Node {
	node.children = node.children.into_iter().map(unwrap_single).collect();
	if node.name == "g" && node.children.len() == 1 {
		let child = node.children.remove(0);
		return merge(&node.attributes, child);
	}
	node
}

/// Presentation attributes in the canonical style order.
const PRESENTATION: [&str; 8] = [
	"display",
	"font-family",
	"font-weight",
	"font-size",
	"fill",
	"fill-rule",
	"stroke",
	"stroke-width",
];

/// Moves a removed group's attributes onto its child: the child keeps its
/// geometry first, then `transform` (the group's, then the child's), then the
/// presentation attributes in canonical order. The child's own values win,
/// as they would in the browser.
fn merge(group: &[(String, String)], child: Node) -> Node {
	let find = |list: &[(String, String)], key: &str| {
		list.iter()
			.find(|(name, _)| name == key)
			.map(|(_, value)| value.clone())
	};
	let mut attributes: Vec<(String, String)> = child
		.attributes
		.iter()
		.filter(|(key, _)| {
			key != "transform" && !PRESENTATION.contains(&key.as_str())
		})
		.cloned()
		.collect();
	let transform: Vec<String> = [
		find(group, "transform"),
		find(&child.attributes, "transform"),
	]
	.into_iter()
	.flatten()
	.collect();
	if !transform.is_empty() {
		attributes.push(("transform".to_string(), transform.join(" ")));
	}
	for key in PRESENTATION {
		if let Some(value) =
			find(&child.attributes, key).or_else(|| find(group, key))
		{
			attributes.push((key.to_string(), value));
		}
	}
	for (key, value) in group.iter().chain(child.attributes.iter()) {
		if !attributes.iter().any(|(name, _)| name == key) {
			attributes.push((key.clone(), value.clone()));
		}
	}
	Node {
		attributes,
		..child
	}
}

/// Resolves palette tokens: `rgb(…)` for `black` and `white`; for `inherit`,
/// a CSS rule on the element's selector (the attribute is removed).
fn colors(
	node: &mut Node,
	selector: &str,
	theme: ColorTheme,
	rules: &mut Vec<(String, String, Palette)>,
) {
	let mut kept = Vec::new();
	for (key, value) in node.attributes.drain(..) {
		match Palette::from_token(&value) {
			Some(palette) if theme.follows_system() => {
				rules.push((selector.to_string(), key, palette));
			}
			Some(palette) => {
				kept.push((key, rgb(theme.hex(palette)).unwrap()));
			}
			None => kept.push((key, value)),
		}
	}
	node.attributes = kept;
	let names: Vec<String> = node
		.children
		.iter()
		.map(|child| child.name.clone())
		.collect();
	for (position, child) in node.children.iter_mut().enumerate() {
		let same: Vec<usize> = (0..names.len())
			.filter(|&other| names[other] == child.name)
			.collect();
		let mut part = child.name.clone();
		if same.len() > 1 {
			let order =
				same.iter().position(|&other| other == position).unwrap();
			if order == 0 {
				part.push_str(":first-of-type");
			} else {
				part.push_str(&format!(":nth-of-type({})", order + 1));
			}
		}
		colors(child, &format!("{selector} > {part}"), theme, rules);
	}
}

/// The default (`white`) rules, then the dark-mode (`black`) rules, with a
/// blank line between every rule and before the media query.
/// Prettier formats it afterwards.
fn css(rules: &[(String, String, Palette)], theme: ColorTheme) -> String {
	let block = |theme: ColorTheme, indent: &str| {
		let mut selectors: Vec<&str> = Vec::new();
		for (selector, ..) in rules {
			if !selectors.contains(&selector.as_str()) {
				selectors.push(selector);
			}
		}
		selectors
			.iter()
			.map(|selector| {
				let declarations: Vec<String> = rules
					.iter()
					.filter(|(other, ..)| other == selector)
					.map(|(_, property, palette)| {
						format!(
							"{property}: {};",
							rgb(theme.hex(*palette)).unwrap()
						)
					})
					.collect();
				format!("{indent}{selector} {{ {} }}", declarations.join(" "))
			})
			.collect::<Vec<_>>()
			.join("\n\n")
	};
	format!(
		"\n{}\n\n@media (prefers-color-scheme: dark) {{\n{}\n}}\n",
		block(theme.light(), ""),
		block(theme.dark(), "\t")
	)
}

/// `depth` 0 is `<svg>`; depth 1 holds the `index` and `template` groups,
/// the only groups that may be dropped. Deeper groups are kept as they are.
fn convert(node: &Node, depth: usize) -> Vec<Node> {
	if node.name.contains(':') {
		return Vec::new();
	}
	let mut attributes: Vec<(String, String)> = Vec::new();
	for (key, value) in &node.attributes {
		if key.starts_with("inkscape:")
			|| key.starts_with("sodipodi:")
			|| key.starts_with("xmlns:")
		{
			continue;
		}
		if key != "style" {
			attributes.push((key.clone(), value.clone()));
			continue;
		}
		for (property, value) in parse_style(value) {
			if property == "display" && value == "none" {
				return Vec::new();
			}
			// No text is left in index.svg (see `outlines`).
			if property.starts_with("font-") {
				continue;
			}
			attributes.push((property, attribute_value(&value)));
		}
	}
	let children: Vec<Node> = guide_lines(&outlines(&node.children))
		.iter()
		.flat_map(|child| convert(child, depth + 1))
		.collect();
	if node.name == "g" && depth == 1 {
		if children.is_empty() {
			return Vec::new();
		}
		if attributes.is_empty() {
			return children;
		}
	}
	vec![Node {
		name: node.name.clone(),
		attributes,
		children,
		text: node.text.clone(),
	}]
}

/// `<text>` is for editing in Inkscape; the hidden outline next to it is the
/// production version. Among siblings that include a `<text>`, the texts are
/// dropped and the hidden elements (the outline path, or the name's hidden
/// per-letter breakdown) become visible.
fn outlines(children: &[Node]) -> Vec<Node> {
	if !children.iter().any(|child| child.name == "text") {
		return children.to_vec();
	}
	children
		.iter()
		.filter(|child| child.name != "text")
		.map(visible)
		.collect()
}

/// Among siblings, a hidden `<line>` and a `<path d="M x1 y1 L x2 y2">` with
/// the same points are one guide: the line is kept (made visible) and the
/// path is dropped.
fn guide_lines(children: &[Node]) -> Vec<Node> {
	let points = |line: &Node| -> Option<String> {
		let value = |key: &str| {
			line.attributes
				.iter()
				.find(|(name, _)| name == key)
				.map(|(_, value)| value.clone())
		};
		Some(format!(
			"M {} {} L {} {}",
			value("x1")?,
			value("y1")?,
			value("x2")?,
			value("y2")?
		))
	};
	let path_d = |path: &Node| {
		path.attributes
			.iter()
			.find(|(name, _)| name == "d")
			.map(|(_, value)| value.clone())
	};
	let lines: Vec<String> = children
		.iter()
		.filter(|child| child.name == "line")
		.filter_map(points)
		.collect();
	let paths: Vec<String> = children
		.iter()
		.filter(|child| child.name == "path")
		.filter_map(path_d)
		.collect();
	children
		.iter()
		.filter(|child| {
			!(child.name == "path"
				&& path_d(child).is_some_and(|d| lines.contains(&d)))
		})
		.map(|child| {
			if child.name == "line"
				&& points(child).is_some_and(|d| paths.contains(&d))
			{
				visible(child)
			} else {
				child.clone()
			}
		})
		.collect()
}

/// Removes `display: none` from an element's style.
fn visible(node: &Node) -> Node {
	let mut result = node.clone();
	result.attributes = node
		.attributes
		.iter()
		.filter_map(|(key, value)| {
			if key != "style" {
				return Some((key.clone(), value.clone()));
			}
			let properties: Vec<(String, String)> = parse_style(value)
				.into_iter()
				.filter(|(property, value)| {
					!(property == "display" && value == "none")
				})
				.collect();
			if properties.is_empty() {
				None
			} else {
				Some((key.clone(), crate::node::style(&properties)))
			}
		})
		.collect();
	result
}

fn attribute_value(value: &str) -> String {
	if let Some(color) = rgb(value) {
		return color;
	}
	if let Some(expression) = value
		.strip_prefix("calc(")
		.and_then(|rest| rest.strip_suffix(')'))
	{
		let product: Option<f64> = expression
			.split('*')
			.map(|factor| factor.trim().parse::<f64>().ok())
			.product();
		if let Some(product) = product {
			return number(product);
		}
	}
	value.to_string()
}
