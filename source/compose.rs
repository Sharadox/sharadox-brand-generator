//! Adding an asset to a background (`add/background/…`).
//!
//! The background is fitted to the canvas; the asset goes on top:
//! - the asset's `index` layer style becomes the layer style, so the
//!   background's own properties that differ move down onto its elements
//!   (`fill: {background}` on the background rect);
//! - the asset is transformed onto the canvas: a single element takes the
//!   transform itself; several are wrapped in a group labeled with the asset;
//! - the asset's guides go in a transformed group labeled with the asset,
//!   before the background's guides, so `border` stays last.
//!
//! An asset with an empty `index` layer (a generic template) is added
//! without the background's artwork: only the guides.

use crate::background;
use crate::canvas::{Canvas, Transform};
use crate::config::{Backgrounds, CornerSelection};
use crate::corner::CornerStyle;
use crate::input::Input;
use crate::node::{Node, number, parse_style, style};
use crate::skeleton::Layers;
use crate::style::{ColorStyle, Palette};

/// The backgrounds (corner style, canvas) an asset in color style `style`
/// is added to, as configured. `own` is the asset's corner style, for a
/// selection per corner style (the icon); `direction` is the logotype's, for
/// a selection of directions.
pub fn compositions(
	backgrounds: &Option<Backgrounds>,
	own: Option<CornerStyle>,
	style: ColorStyle,
	direction: Option<&str>,
) -> Vec<(CornerStyle, Canvas)> {
	let Some(backgrounds) = backgrounds else {
		return Vec::new();
	};
	if let (Some(directions), Some(direction)) =
		(&backgrounds.directions, direction)
		&& !directions.iter().any(|name| name == direction)
	{
		return Vec::new();
	}
	let corners: Vec<CornerStyle> = match &backgrounds.corner_styles {
		CornerSelection::All(list) => CornerStyle::list(list),
		CornerSelection::PerCorner(map) => {
			let own = own.expect("a per-corner selection needs a corner style");
			map.get(own.folder())
				.map(|list| CornerStyle::list(list))
				.unwrap_or_default()
		}
	};
	let canvases: Vec<Canvas> = Canvas::all()
		.into_iter()
		.filter(|canvas| {
			backgrounds
				.canvases
				.get(canvas.name())
				.is_some_and(|selection| {
					selection.styles().iter().any(|name| name == style.folder())
						&& match (selection.directions(), direction) {
							(Some(directions), Some(direction)) => {
								directions.iter().any(|name| name == direction)
							}
							_ => true,
						}
				})
		})
		.collect();
	corners
		.into_iter()
		.flat_map(|corner| canvases.iter().map(move |&canvas| (corner, canvas)))
		.collect()
}

pub fn compose(
	asset: &Layers,
	label: &str,
	background: &Input,
	canvas: Canvas,
	corner: CornerStyle,
) -> Layers {
	// The canvas is sized and the asset placed by its spaced part: the
	// asset without its empty top and bottom (a text line's outer parts).
	let (top, bottom) = asset.inset;
	let spaced = asset.height - top - bottom;
	let base =
		background::place(background, canvas, corner, asset.width, spaced);
	let placement = canvas.transform(asset.width, spaced);
	let transform = Transform {
		y: placement.y - top * placement.scale,
		..placement
	};
	let scaled = transform.scaled();
	let transform = transform.text();
	let print = canvas.print();
	if let Some(print) = print {
		let margin = print.bleed + print.safe;
		assert!(
			placement.x >= margin - 1e-9 && placement.y >= margin - 1e-9,
			"the {label} is outside the safe area of `{}`",
			canvas.name()
		);
	}
	let asset_index: Vec<Node> = match print {
		Some(print) => {
			let token = Palette::named(&print.translucent).token();
			asset
				.index
				.iter()
				.map(|node| opaque(node, &token))
				.collect()
		}
		None => asset.index.clone(),
	};
	let mut index = Vec::new();
	if !asset_index.is_empty() {
		let own: Vec<(String, String)> = base
			.index_style
			.iter()
			.filter(|property| !asset.index_style.contains(property))
			.cloned()
			.collect();
		index.extend(base.index.iter().map(|node| styled(node, &own)));
		if let [single] = asset_index.as_slice() {
			index.push(placed(single, &transform));
		} else {
			index.push(
				Node::new("g")
					.attribute("transform", transform.clone())
					.attribute("inkscape:label", label)
					.children(asset_index),
			);
		}
	}
	let mut guides = Node::new("g").attribute("transform", transform);
	if scaled {
		guides = guides
			.attribute("style", style(&[("stroke-width", "0.05".to_string())]));
	}
	let guides = guides
		.attribute("inkscape:label", label)
		.children(asset.template.clone());
	let mut template = vec![guides];
	template.extend(base.template);
	if let Some(print) = print {
		// The cut line and the safe area, before `border`.
		let at = template
			.iter()
			.position(|node| node.get("inkscape:label") == Some("border"))
			.unwrap_or(template.len());
		for (name, inset) in
			[("trim", print.bleed), ("safe", print.bleed + print.safe)]
		{
			template.insert(
				at,
				Node::new("rect")
					.attribute("x", number(inset))
					.attribute("y", number(inset))
					.attribute("width", number(base.width - 2.0 * inset))
					.attribute("height", number(base.height - 2.0 * inset))
					.attribute("rx", "0")
					.attribute("ry", "0")
					.attribute("inkscape:label", name),
			);
		}
	}
	Layers {
		named_view: asset.named_view.clone(),
		width: base.width,
		height: base.height,
		inset: (0.0, 0.0),
		index_style: asset.index_style.clone(),
		index,
		guide_stroke_width: base.guide_stroke_width,
		template,
	}
}

/// Print has no transparency: a translucent stroke or fill (`stroke-opacity`,
/// `fill-opacity`) takes the print canvas's `translucent` palette instead,
/// opaque.
fn opaque(node: &Node, token: &str) -> Node {
	let mut node = node.clone();
	if let Some(value) = node.get("style").map(str::to_string) {
		let mut properties = parse_style(&value);
		for (paint, opacity) in
			[("stroke", "stroke-opacity"), ("fill", "fill-opacity")]
		{
			if let Some(position) =
				properties.iter().position(|(key, _)| key == opacity)
			{
				properties.remove(position);
				match properties.iter_mut().find(|(key, _)| key == paint) {
					Some(property) => property.1 = token.to_string(),
					None => {
						properties.push((paint.to_string(), token.to_string()))
					}
				}
			}
		}
		assert!(
			!properties.iter().any(|(key, _)| key == "opacity"),
			"print has no transparency: `opacity` is not supported"
		);
		node.set("style", style(&properties));
	}
	node.children = node
		.children
		.iter()
		.map(|child| opaque(child, token))
		.collect();
	node
}

/// Adds a transform to a drawn element, keeping the attribute order:
/// geometry, `transform`, `style`, then `inkscape:*`.
pub fn placed(node: &Node, transform: &str) -> Node {
	let mut result = Node::new(&node.name);
	let mut added = false;
	for (key, value) in &node.attributes {
		if !added && (key == "style" || key.contains(':')) {
			result = result.attribute("transform", transform);
			added = true;
		}
		result = result.attribute(key, value.clone());
	}
	if !added {
		result = result.attribute("transform", transform);
	}
	result
		.text_option(node.text.clone())
		.children(node.children.clone())
}

/// Adds style properties to an element (merged into its `style`, or a new
/// `style` before the `inkscape:*` attributes).
pub fn styled(node: &Node, properties: &[(String, String)]) -> Node {
	if properties.is_empty() {
		return node.clone();
	}
	let mut result = Node::new(&node.name);
	let mut added = false;
	for (key, value) in &node.attributes {
		if key == "style" {
			let mut merged = parse_style(value);
			merged.extend(properties.iter().cloned());
			result = result.attribute("style", style(&merged));
			added = true;
			continue;
		}
		if !added && key.contains(':') {
			result = result.attribute("style", style(properties));
			added = true;
		}
		result = result.attribute(key, value.clone());
	}
	if !added {
		result = result.attribute("style", style(properties));
	}
	result
		.text_option(node.text.clone())
		.children(node.children.clone())
}
