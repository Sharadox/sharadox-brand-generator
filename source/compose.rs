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
use crate::corner::CornerTheme;
use crate::input::Input;
use crate::node::{Node, parse_style, style};
use crate::skeleton::Layers;
use crate::theme::ColorTheme;

/// The backgrounds (corner theme, canvas) an asset in color theme `theme`
/// is added to, as configured. `own` is the asset's corner theme, for a
/// selection per corner theme (the icon).
pub fn compositions(
	backgrounds: &Option<Backgrounds>,
	own: Option<CornerTheme>,
	theme: ColorTheme,
) -> Vec<(CornerTheme, Canvas)> {
	let Some(backgrounds) = backgrounds else {
		return Vec::new();
	};
	let corners: Vec<CornerTheme> = match &backgrounds.corner_themes {
		CornerSelection::All(list) => CornerTheme::list(list),
		CornerSelection::PerCorner(map) => {
			let own = own.expect("a per-corner selection needs a corner theme");
			map.get(own.folder())
				.map(|list| CornerTheme::list(list))
				.unwrap_or_default()
		}
	};
	let canvases: Vec<Canvas> = Canvas::all()
		.into_iter()
		.filter(|canvas| {
			backgrounds
				.canvases
				.get(canvas.name())
				.is_some_and(|themes| {
					themes.iter().any(|name| name == theme.folder())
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
	corner: CornerTheme,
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
	let mut index = Vec::new();
	if !asset.index.is_empty() {
		let own: Vec<(String, String)> = base
			.index_style
			.iter()
			.filter(|property| !asset.index_style.contains(property))
			.cloned()
			.collect();
		index.extend(base.index.iter().map(|node| styled(node, &own)));
		if let [single] = asset.index.as_slice() {
			index.push(placed(single, &transform));
		} else {
			index.push(
				Node::new("g")
					.attribute("transform", transform.clone())
					.attribute("inkscape:label", label)
					.children(asset.index.clone()),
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
