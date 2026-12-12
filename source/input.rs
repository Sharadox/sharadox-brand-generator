//! Reads a hand-drawn input `inkscape.svg`: the artwork of its `index` layer
//! and the guides of its `template` group, kept exactly as drawn.

use crate::config;
use crate::corner::CornerStyle;
use crate::node::{Node, parse_style};
use crate::style::{ColorStyle, Palette};
use std::path::Path;

const INKSCAPE: &str = "http://www.inkscape.org/namespaces/inkscape";
const SODIPODI: &str = "http://sodipodi.sourceforge.net/DTD/sodipodi-0.dtd";

#[derive(Clone)]
pub struct Input {
	pub width: f64,
	pub height: f64,
	/// The editor settings (`sodipodi:namedview`), with the page and desk
	/// colors as `{background}` and the grid colors as `{foreground}`, so
	/// every color style gets them.
	pub named_view: Node,
	/// The `index` layer style without `display`, with the input color
	/// style's colors turned into palette tokens.
	pub index_style: Vec<(String, String)>,
	/// The children of the `index` layer.
	pub index: Vec<Node>,
	/// The children of the `template` group.
	pub template: Vec<Node>,
}

/// Reads the input of an asset drawn in `palette`:
/// `<inputs>/<asset>/<sharp corner style>/<color style>/<palette>/add/template/inkscape.svg`,
/// drawn in any color style that has colors of its own (`black` or `white`).
/// Its colors become palette tokens using that color style; a color shared
/// by several palettes (`brand` = `foreground`) becomes `palette`'s token.
/// `None` when there is no input; two inputs (two color styles) stop the run.
pub fn find(inputs: &Path, asset: &str, palette: Palette) -> Option<Input> {
	let found: Vec<(ColorStyle, std::path::PathBuf)> = ColorStyle::drawable()
		.into_iter()
		.map(|style| {
			let path = inputs
				.join(asset)
				.join(CornerStyle::sharp().folder())
				.join(style.folder())
				.join(palette.folder())
				.join("add/template/inkscape.svg");
			(style, path)
		})
		.filter(|(_, path)| path.exists())
		.collect();
	match found.as_slice() {
		[] => None,
		[(style, path)] => {
			let text = std::fs::read_to_string(path).unwrap_or_else(|error| {
				panic!("cannot read {}: {error}", path.display())
			});
			Some(parse(&text, path, Some(*style), palette))
		}
		_ => panic!(
			"the `{asset}` input exists in more than one color style; keep one"
		),
	}
}

/// Reads a built-in default input. Its colors are not tied to a color style:
/// every color of the `index` layer style becomes `palette`'s token.
pub fn default(text: &str, palette: Palette) -> Input {
	parse(text, Path::new("the built-in default"), None, palette)
}

fn parse(
	text: &str,
	path: &Path,
	style: Option<ColorStyle>,
	palette: Palette,
) -> Input {
	let document = roxmltree::Document::parse(text).unwrap_or_else(|error| {
		panic!("cannot parse {}: {error}", path.display())
	});
	let root = document.root_element();
	let view_box: Vec<f64> = root
		.attribute("viewBox")
		.expect("the input has no viewBox")
		.split_whitespace()
		.map(|value| value.parse().expect("bad viewBox number"))
		.collect();
	let group = |label: &str| {
		root.children()
			.find(|node| {
				node.is_element()
					&& node.attribute((INKSCAPE, "label")) == Some(label)
			})
			.unwrap_or_else(|| panic!("the input has no `{label}` group"))
	};
	let named_view = root
		.children()
		.find(|node| {
			node.tag_name().namespace() == Some(SODIPODI)
				&& node.tag_name().name() == "namedview"
		})
		.expect("the input has no sodipodi:namedview");
	Input {
		width: view_box[2],
		height: view_box[3],
		named_view: tokenized(convert(named_view)),
		index_style: parse_style(
			group("index").attribute("style").unwrap_or_default(),
		)
		.into_iter()
		.filter(|(property, _)| property != "display")
		.map(|(property, value)| {
			let token = match style {
				Some(style) => std::iter::once(palette)
					.chain(Palette::all())
					.find(|palette| style.hex(*palette) == value)
					.map(|palette| palette.token()),
				None => value.starts_with('#').then(|| palette.token()),
			};
			(property, token.unwrap_or(value))
		})
		.collect(),
		index: elements(group("index")),
		template: elements(group("template")),
	}
}

/// Page and desk colors take the configured editor page palette
/// (`background`); grid colors take the grid palette (`foreground`).
fn tokenized(mut node: Node) -> Node {
	let editor = &config::get().editor;
	let token = |key: &str| match key {
		"pagecolor" | "inkscape:deskcolor" => {
			Some(Palette::named(&editor.page).token())
		}
		"color" | "empcolor" if node.name == "inkscape:grid" => {
			Some(Palette::named(&editor.grid).token())
		}
		_ => None,
	};
	let attributes: Vec<(String, String)> = node
		.attributes
		.iter()
		.map(|(key, value)| {
			(key.clone(), token(key).unwrap_or_else(|| value.clone()))
		})
		.collect();
	node.attributes = attributes;
	node.children = node.children.into_iter().map(tokenized).collect();
	node
}

fn elements(parent: roxmltree::Node) -> Vec<Node> {
	parent
		.children()
		.filter(|node| node.is_element())
		.map(convert)
		.collect()
}

fn convert(node: roxmltree::Node) -> Node {
	let mut result = Node::new(&prefixed(
		node.tag_name().namespace(),
		node.tag_name().name(),
	));
	for attribute in node.attributes() {
		result = result.attribute(
			&prefixed(attribute.namespace(), attribute.name()),
			attribute.value(),
		);
	}
	let children = elements(node);
	if children.is_empty()
		&& let Some(text) =
			node.text().map(str::trim).filter(|text| !text.is_empty())
	{
		result = result.text(text);
	}
	result.children(children)
}

fn prefixed(namespace: Option<&str>, name: &str) -> String {
	match namespace {
		Some(INKSCAPE) => format!("inkscape:{name}"),
		Some(SODIPODI) => format!("sodipodi:{name}"),
		_ => name.to_string(),
	}
}
