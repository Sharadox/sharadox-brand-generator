//! The logotype: the icon and a phrase (Sharadox: the name) side by side or
//! stacked, as configured (`logotype` in `config.rs`).
//!
//! Generated folders, for every font and casing of the phrase, configured
//! corner style (of the icon), color style and direction:
//! - `logotype/<direction>/[<item data>/]<text direction>/<typeface>/<weight>/<casing>/
//!   <corner style>/<color style>/<palette>` (the direction is the
//!   logotype's own item data, so it comes first);
//! - `…/add/background/[<ratio>/]<corner style>/<same color
//!   style>/<background palette>`, on the configured background corner
//!   styles and canvases.
//!
//! Layout (gap `g`, icon `wi × hi`, phrase `wn × 32`):
//! - `left-to-right` / `right-to-left`: side by side, `wi + g + wn` wide, as
//!   tall as the taller one; the shorter one is centered vertically;
//! - `top-to-bottom` / `bottom-to-top`: stacked, the gap measured to the phrase's middle
//!   parts (`LINE_INSET` skipped), `hi + g - 8 + 32` tall, as wide
//!   as the wider one; the narrower one is centered horizontally.
//!
//! Phrases added to the logotype (`add`; Sharadox: the descriptions) make
//! `…/<palette>/add/<phrase>/[<item data>/]<text direction>/<typeface>/<weight>/<casing>/<same
//! color style>/<its palette>` (then their own `add/background/…`): the
//! phrase is scaled to the logotype's width and placed the add gap below it (measured to its middle parts)
//! (`bottom-to-top`: above it). The logotype goes in a group labeled
//! `logotype`, then the phrase in a group labeled with it, with its own style
//! properties that differ (the font trio stays together); the guides are the
//! logotype's, then the phrase's (stroke width kept at 0.05 once scaled),
//! then the border of the whole.
//!
//! The `index` layer takes the phrase's style; the phrase comes first (a
//! group labeled with the phrase), then the icon (its own style properties
//! that differ, like `fill-rule`, move onto it). The guides are the phrase's,
//! then the icon's, each in a group placed like its artwork, then the border
//! of the whole logotype.

use crate::background::composition_folder;
use crate::compose::{compose, compositions, placed, styled};
use crate::config::{
	AddedPhrase, Backgrounds, LogotypeSettings, PhraseSettings,
};
use crate::corner::CornerStyle;
use crate::font::{LINE_INSET, Typeface, Weight};
use crate::input::Input;
use crate::node::{Node, number, style};
use crate::skeleton::{Document, Layers, documents};
use crate::style::{ColorStyle, Palette};
use crate::text::layer_style;

/// The directions a logotype can be laid out in.
pub const DIRECTIONS: [&str; 4] = [
	"left-to-right",
	"right-to-left",
	"top-to-bottom",
	"bottom-to-top",
];

/// A phrase, drawn at one font and casing (see `text.rs`).
pub struct Phrase {
	pub settings: &'static PhraseSettings,
	/// The item data folders (`english`), if any.
	pub item: Vec<String>,
	/// The text direction (`left-to-right`).
	pub direction: String,
	/// The phrase's canvas height (32 for a line; a stacked column is
	/// taller) and its guides.
	pub height: f64,
	pub template: Vec<Node>,
	/// `<typeface>/<weight>/<casing>`.
	pub fonts: Vec<String>,
	pub typeface: Typeface,
	pub weight: Weight,
	pub width: f64,
	pub index: Vec<Node>,
}

impl Phrase {
	fn label(&self) -> &'static str {
		&self.settings.name
	}

	fn style(&self, palette: Palette) -> Vec<(String, String)> {
		layer_style(self.typeface, self.weight, palette)
	}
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

/// Adds a phrase below the logotype (`bottom-to-top`: above it), scaled to
/// the logotype's width.
fn add(
	logotype: &Layers,
	direction: &str,
	phrase: &Phrase,
	palette: Palette,
	gap: f64,
) -> Layers {
	let scale = logotype.width / phrase.width;
	let phrase_height = phrase.height * scale;
	// The gap runs from the logotype's spaced part to the phrase's middle
	// parts (its empty outer part, scaled, is skipped).
	let inset = LINE_INSET * scale;
	let (top, bottom) = logotype.inset;
	let (logotype_y, phrase_y, height, spaced) = if direction == "bottom-to-top"
	{
		let logotype_y = phrase_height - inset + gap - top;
		let height = (logotype_y + logotype.height).max(phrase_height);
		(logotype_y, 0.0, height, (inset, bottom))
	} else {
		let phrase_y = logotype.height - bottom + gap - inset;
		let height = (phrase_y + phrase_height).max(logotype.height);
		(0.0, phrase_y, height, (top, inset))
	};
	let width = logotype.width;
	let transform = match translate(0.0, phrase_y) {
		Some(translate) => format!("{translate} scale({})", number(scale)),
		None => format!("scale({})", number(scale)),
	};
	// The phrase's own properties; the font trio stays together.
	let phrase_style = phrase.style(palette);
	let font_differs = phrase_style.iter().any(|property| {
		property.0.starts_with("font-")
			&& !logotype.index_style.contains(property)
	});
	let own: Vec<(String, String)> = phrase_style
		.into_iter()
		.filter(|property| {
			!logotype.index_style.contains(property)
				|| (font_differs && property.0.starts_with("font-"))
		})
		.collect();
	let mut phrase_group =
		Node::new("g").attribute("transform", transform.clone());
	if !own.is_empty() {
		phrase_group = phrase_group.attribute("style", style(&own));
	}
	let index = vec![
		group("logotype", 0.0, logotype_y, logotype.index.clone()),
		phrase_group
			.attribute("inkscape:label", phrase.label())
			.children(phrase.index.clone()),
	];
	let template = vec![
		group("logotype", 0.0, logotype_y, logotype.template.clone()),
		Node::new("g")
			.attribute("transform", transform)
			.attribute(
				"style",
				style(&[("stroke-width", number(0.05 / scale))]),
			)
			.attribute("inkscape:label", phrase.label())
			.children(phrase.template.clone()),
		Node::new("rect")
			.attribute("x", "0")
			.attribute("y", "0")
			.attribute("width", number(width))
			.attribute("height", number(height))
			.attribute("rx", "0")
			.attribute("ry", "0")
			.attribute("inkscape:label", "border"),
	];
	Layers {
		named_view: logotype.named_view.clone(),
		width,
		height,
		inset: spaced,
		index_style: logotype.index_style.clone(),
		index,
		guide_stroke_width: logotype.guide_stroke_width.clone(),
		template,
	}
}

/// Every logotype, from the drawn phrases (the logotype's phrase and the
/// phrases added to it, at every font and casing).
pub fn generate(
	settings: &'static LogotypeSettings,
	phrases: &[Phrase],
	icon: &Input,
	background: &Input,
) -> Vec<Document> {
	let mut result = Vec::new();
	for phrase in phrases
		.iter()
		.filter(|phrase| phrase.settings.name == settings.phrase)
	{
		result.extend(logotypes(settings, phrase, phrases, icon, background));
	}
	result
}

fn logotypes(
	settings: &'static LogotypeSettings,
	phrase: &Phrase,
	phrases: &[Phrase],
	icon: &Input,
	background: &Input,
) -> Vec<Document> {
	let palette = Palette::named(&settings.palette);
	let gap = settings.gap;
	let phrase_style = phrase.style(palette);
	let mut result = Vec::new();
	// Every document of one asset: alone, then on its backgrounds (the
	// logotype's, and those of the added phrase's selections).
	let mut add_documents = |folder: &[String],
	                         style,
	                         corner,
	                         direction: &str,
	                         extra: &[&Option<Backgrounds>],
	                         layers: &Layers| {
		result.extend(documents(folder, style, layers, &settings.exports));
		let mut placements = Vec::new();
		for backgrounds in
			std::iter::once(&settings.backgrounds).chain(extra.iter().copied())
		{
			for placement in
				compositions(backgrounds, Some(corner), style, Some(direction))
			{
				if !placements.contains(&placement) {
					placements.push(placement);
				}
			}
		}
		for (background_corner, canvas) in placements {
			let on_background = compose(
				layers,
				"logotype",
				background,
				canvas,
				background_corner,
			);
			result.extend(documents(
				&composition_folder(folder, canvas, background_corner, style),
				style,
				&on_background,
				&settings.exports,
			));
		}
	};
	for corner in CornerStyle::list(&settings.corner_styles) {
		let icon_index = corner.artwork(&icon.index);
		let icon_template = corner.guides(&icon.template);
		// The icon's own style properties that the phrase's style lacks.
		let own: Vec<(String, String)> = icon
			.index_style
			.iter()
			.filter(|property| !phrase_style.contains(property))
			.cloned()
			.collect();
		for name in &settings.directions {
			let (iw, ih, nw, nh) =
				(icon.width, icon.height, phrase.width, phrase.height);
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
				// Stacked: the gap runs to the name's middle parts.
				"top-to-bottom" => {
					let width = iw.max(nw);
					(
						width,
						ih + gap - LINE_INSET + nh,
						((width - iw) / 2.0, 0.0),
						((width - nw) / 2.0, ih + gap - LINE_INSET),
					)
				}
				"bottom-to-top" => {
					let width = iw.max(nw);
					(
						width,
						nh - LINE_INSET + gap + ih,
						((width - iw) / 2.0, nh - LINE_INSET + gap),
						((width - nw) / 2.0, 0.0),
					)
				}
				other => panic!("unknown logotype direction `{other}`"),
			};

			let mut index = vec![group(
				phrase.label(),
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
					phrase.label(),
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
			// The spaced part: the icon and the name's middle parts.
			let spaced_top = icon_at.1.min(name_at.1 + LINE_INSET);
			let spaced_bottom =
				(icon_at.1 + ih).max(name_at.1 + nh - LINE_INSET);
			let alone = Layers {
				named_view: icon.named_view.clone(),
				width,
				height,
				inset: (spaced_top, height - spaced_bottom),
				index_style: phrase_style.clone(),
				index,
				guide_stroke_width: "0.05".to_string(),
				template,
			};

			for style in ColorStyle::list(&settings.color_styles) {
				let mut folder = vec!["logotype".to_string(), name.clone()];
				// The phrase's own path: item data, text direction, fonts.
				folder.extend(phrase.item.iter().cloned());
				folder.push(phrase.direction.clone());
				folder.extend(phrase.fonts.iter().cloned());
				folder.extend(
					[corner.folder(), style.folder(), palette.folder()]
						.map(String::from),
				);
				add_documents(&folder, style, corner, name, &[], &alone);
				for added in phrases.iter().filter(|added| {
					settings.add.iter().any(|selection| {
						selection.phrase() == added.settings.name
					}) && ColorStyle::list(&added.settings.color_styles)
						.contains(&style)
				}) {
					for added_palette in Palette::list(&added.settings.palettes)
						.into_iter()
						.filter(|palette| {
							settings.add.iter().any(|selection| {
								selection.selects(
									&added.settings.name,
									&added.fonts,
									palette.folder(),
								)
							})
						}) {
						let mut folder = folder.clone();
						folder.extend(["add", added.label()].map(String::from));
						// The added phrase's own path, text direction
						// included.
						folder.extend(added.item.iter().cloned());
						folder.push(added.direction.clone());
						folder.extend(added.fonts.iter().cloned());
						folder.extend(
							[style.folder(), added_palette.folder()]
								.map(String::from),
						);
						let layers = add(
							&alone,
							name,
							added,
							added_palette,
							settings.add_gap,
						);
						let extra: Vec<&Option<Backgrounds>> = settings
							.add
							.iter()
							.filter(|selection| {
								selection.selects(
									&added.settings.name,
									&added.fonts,
									added_palette.folder(),
								)
							})
							.filter_map(|selection| match selection {
								AddedPhrase::Selection(selection) => {
									Some(&selection.backgrounds)
								}
								AddedPhrase::Name(_) => None,
							})
							.collect();
						add_documents(
							&folder, style, corner, name, &extra, &layers,
						);
					}
				}
			}
		}
	}
	result
}
