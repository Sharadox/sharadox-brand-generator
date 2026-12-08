//! The logotype: the icon and a phrase (Sharadox: the name) side by side or
//! stacked, as configured (`logotype` in `config.rs`).
//!
//! Generated folders, for every font and casing of the phrase, configured
//! corner theme (of the icon), color theme and direction:
//! - `logotype/<direction>/[<item data>/]<typeface>/<weight>/<casing>/
//!   <corner theme>/<color theme>/<palette>` (the direction is the
//!   logotype's own item data, so it comes first);
//! - `…/add/background/[<ratio>/]<corner theme>/<same color
//!   theme>/<background palette>`, on the configured background corner
//!   themes and canvases.
//!
//! Layout (gap `g`, icon `wi × hi`, phrase `wn × 32`):
//! - `left-to-right` / `right-to-left`: side by side, `wi + g + wn` wide, as
//!   tall as the taller one; the shorter one is centered vertically;
//! - `top-to-bottom` / `bottom-to-top`: stacked, `hi + g + 32` tall, as wide
//!   as the wider one; the narrower one is centered horizontally.
//!
//! The `index` layer takes the phrase's style; the phrase comes first (a
//! group labeled with the phrase), then the icon (its own style properties
//! that differ, like `fill-rule`, move onto it). The guides are the phrase's,
//! then the icon's, each in a group placed like its artwork, then the border
//! of the whole logotype.

use crate::background::composition_folder;
use crate::compose::{compose, compositions, placed, styled};
use crate::config::LogotypeSettings;
use crate::corner::CornerTheme;
use crate::font::LINE_HEIGHT;
use crate::input::Input;
use crate::node::{Node, number};
use crate::skeleton::{Document, Layers, documents};
use crate::theme::{ColorTheme, Palette};

/// The directions a logotype can be laid out in.
pub const DIRECTIONS: [&str; 4] = [
	"left-to-right",
	"right-to-left",
	"top-to-bottom",
	"bottom-to-top",
];

/// The phrase, drawn at one font and casing (see `text.rs`).
pub struct Phrase<'a> {
	/// The folders after `logotype`: `[<item data>/]<typeface>/<weight>/
	/// <casing>`.
	pub folder: Vec<String>,
	pub label: &'a str,
	pub width: f64,
	pub index: Vec<Node>,
	pub template: Vec<Node>,
	/// The phrase's `index` layer style, in the logotype palette.
	pub style: Vec<(String, String)>,
}

fn translate(x: f64, y: f64) -> Option<String> {
	(x != 0.0 || y != 0.0)
		.then(|| format!("translate({} {})", number(x), number(y)))
}

/// A group labeled `label`, moved to (x, y) if needed.
fn group(label: &str, x: f64, y: f64, children: Vec<Node>) -> Node {
	let mut node = Node::new("g");
	if let Some(transform) = translate(x, y) {
		node = node.attribute("transform", transform);
	}
	node.attribute("inkscape:label", label).children(children)
}

pub fn generate(
	settings: &'static LogotypeSettings,
	phrase: &Phrase,
	icon: &Input,
	background: &Input,
) -> Vec<Document> {
	let palette = Palette::named(&settings.palette);
	let gap = settings.gap;
	let mut result = Vec::new();
	for corner in CornerTheme::list(&settings.corner_themes) {
		let icon_index = corner.artwork(&icon.index);
		let icon_template = corner.guides(&icon.template);
		// The icon's own style properties that the phrase's style lacks.
		let own: Vec<(String, String)> = icon
			.index_style
			.iter()
			.filter(|property| !phrase.style.contains(property))
			.cloned()
			.collect();
		for name in &settings.directions {
			let (iw, ih, nw, nh) =
				(icon.width, icon.height, phrase.width, LINE_HEIGHT);
			let (width, height, icon_at, name_at) = match name.as_str() {
				"left-to-right" => {
					let height = ih.max(nh);
					(
						iw + gap + nw,
						height,
						(0.0, (height - ih) / 2.0),
						(iw + gap, (height - nh) / 2.0),
					)
				}
				"right-to-left" => {
					let height = ih.max(nh);
					(
						nw + gap + iw,
						height,
						(nw + gap, (height - ih) / 2.0),
						(0.0, (height - nh) / 2.0),
					)
				}
				"top-to-bottom" => {
					let width = iw.max(nw);
					(
						width,
						ih + gap + nh,
						((width - iw) / 2.0, 0.0),
						((width - nw) / 2.0, ih + gap),
					)
				}
				"bottom-to-top" => {
					let width = iw.max(nw);
					(
						width,
						nh + gap + ih,
						((width - iw) / 2.0, nh + gap),
						((width - nw) / 2.0, 0.0),
					)
				}
				other => panic!("unknown logotype direction `{other}`"),
			};

			let mut index = vec![group(
				phrase.label,
				name_at.0,
				name_at.1,
				phrase.index.clone(),
			)];
			match (icon_index.as_slice(), translate(icon_at.0, icon_at.1)) {
				([single], transform) => {
					let mut node = styled(single, &own);
					if let Some(transform) = transform {
						node = placed(&node, &transform);
					}
					index.push(node);
				}
				(nodes, _) => {
					let mut node = Node::new("g");
					if let Some(transform) = translate(icon_at.0, icon_at.1) {
						node = node.attribute("transform", transform);
					}
					node = styled(&node, &own);
					index.push(
						node.attribute("inkscape:label", "icon")
							.children(nodes.to_vec()),
					);
				}
			}
			let template = vec![
				group(
					phrase.label,
					name_at.0,
					name_at.1,
					phrase.template.clone(),
				),
				group("icon", icon_at.0, icon_at.1, icon_template.clone()),
				Node::new("rect")
					.attribute("x", "0")
					.attribute("y", "0")
					.attribute("width", number(width))
					.attribute("height", number(height))
					.attribute("rx", "0")
					.attribute("ry", "0")
					.attribute("inkscape:label", "border"),
			];
			let alone = Layers {
				named_view: icon.named_view.clone(),
				width,
				height,
				index_style: phrase.style.clone(),
				index,
				guide_stroke_width: "0.05".to_string(),
				template,
			};

			for theme in ColorTheme::list(&settings.color_themes) {
				let mut folder = vec!["logotype".to_string(), name.clone()];
				folder.extend(phrase.folder.iter().cloned());
				folder.extend(
					[corner.folder(), theme.folder(), palette.folder()]
						.map(String::from),
				);
				result.extend(documents(
					&folder,
					theme,
					&alone,
					&settings.exports,
				));
				for (background_corner, canvas) in
					compositions(&settings.backgrounds, Some(corner), theme)
				{
					let on_background = compose(
						&alone,
						"logotype",
						background,
						canvas,
						background_corner,
					);
					result.extend(documents(
						&composition_folder(
							&folder,
							canvas,
							background_corner,
							theme,
						),
						theme,
						&on_background,
						&settings.exports,
					));
				}
			}
		}
	}
	result
}
