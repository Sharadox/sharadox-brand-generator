//! Text assets: phrases (the name, descriptions…) and their characters.
//!
//! Generated folders:
//! - phrases, as configured (`phrases` in `config.rs`), read from
//!   `input/<phrase>/index.txt` or `input/<phrase>/<item data>/index.txt`
//!   (one per language; a product's phrase is named `<product>/<phrase>`,
//!   like `design/name`): `<phrase>/[<item data>/]<text direction>/<typeface>/
//!   <weight>/<casing>/<color style>/<palette>`, plus their configured compositions
//!   (`add/background/…`). The input `index.txt` is copied to the output.
//!   Sharadox: the name (`sans-serif`, `emphasis` weight and casing, `brand`,
//!   on every background) and the descriptions (`sans-serif`, `text` weight,
//!   `uppercase`, `middleground`, on no background).
//! - characters, made as needed: every character a phrase writes, in the
//!   variants that phrase uses (its text directions included), at
//!   `<character>/<text direction>/<typeface>/<weight>/
//!   [<lowercase | uppercase>]/<color style>/<palette>`, with no background
//!   compositions. A letter folder is the lowercase letter (`a`), and the
//!   casing folder picks `a` or `A`; named characters (`full-stop`, `at-sign`) have no
//!   casing. Spaces have no ink and no asset. Characters no longer needed
//!   are deleted.
//!
//! Text directions (`placement`): `left-to-right` and `right-to-left` are a
//! line; `top-to-bottom` and `bottom-to-top` stack upright letters in a 32
//! wide column, one every 22. A phrase's `reversed` setting makes
//! right-to-left and bottom-to-top follow their direction (first letter on
//! the right, or at the bottom). A stacked character is one cell: 32 × 32,
//! centered. Labels (`labeled.rs`) are drawn for `left-to-right` only.
//!
//! The canvas of a character or a phrase fits its ink ("fit-content"): from
//! where the first glyph's ink starts to where the last one's ends, 32 tall
//! (a line; a stacked column is 32 wide and fits its letters).
//! Each asset has an editable `<text>` (moved left by the side bearing, so
//! the ink starts at x = 0, on the baseline y = 24) and, hidden next to it,
//! the outline `<path>`, which is the production version. A phrase is built
//! from the character assets themselves (the same code everywhere), each
//! placed where the font's layout and kerning put it.

use crate::background::composition_folder;
use crate::compose::{compose, compositions};
use crate::config::{self, Backgrounds, Exports, PhraseSettings};
use crate::font::{
	BASELINE, Casing, FONT_SIZE, Font, LINE_HEIGHT, LINE_INSET, Layout,
	Typeface, Weight,
};
use crate::input::Input;
use crate::node::{Node, number};
use crate::skeleton::{Document, Layers, documents};
use crate::style::{ColorStyle, Palette};
use std::path::Path;

pub struct Output {
	pub documents: Vec<Document>,
	/// The folders (relative to `source/`) this module owns.
	pub folders: Vec<String>,
}

/// Characters without a case, named by their folder (a character cannot
/// always be a folder name).
const NAMED: [(char, &str); 2] = [('.', "full-stop"), ('@', "at-sign")];

fn named(character: char) -> Option<&'static str> {
	NAMED
		.iter()
		.find(|(other, _)| *other == character)
		.map(|(_, name)| *name)
}

/// The folder of a character and its casing folder, if it has one.
fn character_folder(character: char) -> (String, Option<&'static str>) {
	if let Some(name) = named(character) {
		return (name.to_string(), None);
	}
	assert!(
		character.is_alphabetic(),
		"the generator has no folder name for the character `{character}`"
	);
	let casing = if character.is_uppercase() {
		"uppercase"
	} else {
		"lowercase"
	};
	(character.to_lowercase().collect(), Some(casing))
}

/// The label of a character's path and text.
fn character_label(character: char) -> String {
	named(character).map_or_else(|| character.to_string(), String::from)
}

pub fn layer_style(
	typeface: Typeface,
	weight: Weight,
	palette: Palette,
) -> Vec<(String, String)> {
	[
		("font-family", typeface.family().to_string()),
		("font-weight", weight.value().to_string()),
		("font-size", format!("{}px", number(FONT_SIZE))),
		("fill", palette.token()),
		("stroke", "none".to_string()),
		("stroke-width", "0".to_string()),
	]
	.map(|(key, value)| (key.to_string(), value))
	.to_vec()
}

/// The text guides: the down (baseline), center and up lines, then the
/// border.
pub fn guides(width: f64) -> Vec<Node> {
	let line = |label: &str, y: f64| {
		let (x2, y) = (number(width), number(y));
		Node::new("g").attribute("inkscape:label", label).children([
			Node::new("line")
				.attribute("x1", "0")
				.attribute("y1", y.clone())
				.attribute("x2", x2.clone())
				.attribute("y2", y.clone())
				.attribute("style", "display: none")
				.attribute("inkscape:label", "index"),
			Node::new("path")
				.attribute("d", format!("M 0 {y} L {x2} {y}"))
				.attribute("inkscape:label", "index"),
		])
	};
	vec![
		Node::new("g")
			.attribute("inkscape:label", "line")
			.children([
				line("horizontal-down", BASELINE),
				line("horizontal-center", LINE_HEIGHT / 2.0),
				line("horizontal-up", LINE_HEIGHT / 4.0),
			]),
		Node::new("rect")
			.attribute("x", "0")
			.attribute("y", "0")
			.attribute("width", number(width))
			.attribute("height", number(LINE_HEIGHT))
			.attribute("rx", "0")
			.attribute("ry", "0")
			.attribute("inkscape:label", "border"),
	]
}

/// Where each glyph of a layout goes in a text direction: the ink's left
/// edge and the top of its 32 line, and the canvas.
///
/// - `left-to-right`: the layout as shaped, `width × 32`;
/// - `right-to-left`: the same, read normally; `reversed` (the phrase
///   setting) mirrors the order, so the first letter is on the right;
/// - `top-to-bottom`, `bottom-to-top`: upright letters stacked in a column
///   32 wide (the line height turned), each centered across it, one every
///   22 (the font size, like CSS upright vertical text): each letter keeps
///   its own 32 line, so the column is `22 × (letters − 1) + 32` tall, with
///   the same empty top and bottom parts as a line. `bottom-to-top` reads
///   like `top-to-bottom`; `reversed` puts the first letter at the bottom.
pub struct Placement {
	pub at: Vec<(f64, f64)>,
	pub width: f64,
	pub height: f64,
	pub stacked: bool,
}

pub const DIRECTIONS: [&str; 4] = [
	"left-to-right",
	"right-to-left",
	"top-to-bottom",
	"bottom-to-top",
];

pub fn placement(
	layout: &Layout,
	direction: &str,
	reversed: bool,
) -> Placement {
	let glyphs = &layout.glyphs;
	let count = glyphs.len();
	match direction {
		"left-to-right" | "right-to-left" => Placement {
			at: glyphs
				.iter()
				.map(|glyph| {
					let x = if reversed && direction == "right-to-left" {
						layout.width - glyph.position - glyph.ink_width
					} else {
						glyph.position
					};
					(x, 0.0)
				})
				.collect(),
			width: layout.width,
			height: LINE_HEIGHT,
			stacked: false,
		},
		"top-to-bottom" | "bottom-to-top" => Placement {
			at: glyphs
				.iter()
				.enumerate()
				.map(|(index, glyph)| {
					let step = if reversed && direction == "bottom-to-top" {
						count - 1 - index
					} else {
						index
					};
					(
						(LINE_HEIGHT - glyph.ink_width) / 2.0,
						FONT_SIZE * step as f64,
					)
				})
				.collect(),
			width: LINE_HEIGHT,
			height: FONT_SIZE * count.saturating_sub(1) as f64 + LINE_HEIGHT,
			stacked: true,
		},
		other => panic!("unknown text direction `{other}`"),
	}
}

/// The guides of a placed text: a line's (`guides`), or, stacked, the
/// column's center line and border.
pub fn placed_guides(placement: &Placement) -> Vec<Node> {
	if !placement.stacked {
		return guides(placement.width);
	}
	let (x, y2) = (number(placement.width / 2.0), number(placement.height));
	vec![
		Node::new("g")
			.attribute("inkscape:label", "column")
			.children([Node::new("g")
				.attribute("inkscape:label", "vertical-center")
				.children([
					Node::new("line")
						.attribute("x1", x.clone())
						.attribute("y1", "0")
						.attribute("x2", x.clone())
						.attribute("y2", y2.clone())
						.attribute("style", "display: none")
						.attribute("inkscape:label", "index"),
					Node::new("path")
						.attribute("d", format!("M {x} 0 L {x} {y2}"))
						.attribute("inkscape:label", "index"),
				])]),
		Node::new("rect")
			.attribute("x", "0")
			.attribute("y", "0")
			.attribute("width", number(placement.width))
			.attribute("height", number(placement.height))
			.attribute("rx", "0")
			.attribute("ry", "0")
			.attribute("inkscape:label", "border"),
	]
}

/// A character's artwork: the hidden outline, then the editable text.
struct Character {
	nodes: Vec<Node>,
	width: f64,
}

fn character(font: &Font, character: char) -> Character {
	let layout = font.layout(&character.to_string());
	let [glyph] = layout.glyphs.as_slice() else {
		panic!("`{character}` is not exactly one glyph");
	};
	let label = character_label(character);
	Character {
		nodes: vec![
			Node::new("path")
				.attribute("d", glyph.path.clone())
				.attribute("style", "display: none")
				.attribute("inkscape:label", label.clone()),
			Node::new("text")
				.attribute("x", number(-glyph.bearing))
				.attribute("y", number(BASELINE))
				.attribute("inkscape:label", label)
				.text(character.to_string()),
		],
		width: glyph.ink_width,
	}
}

/// A text's artwork, built from the character artwork (each placed where
/// the layout puts its ink): the hidden letters, then the editable text,
/// both labeled `label`.
pub fn written(
	font: &Font,
	layout: &Layout,
	text: &str,
	label: &str,
) -> Vec<Node> {
	written_placed(
		font,
		layout,
		&placement(layout, "left-to-right", false),
		text,
		label,
	)
}

/// `written`, in a text direction: each letter goes where the placement
/// puts it; the editable text then positions each character itself.
pub fn written_placed(
	font: &Font,
	layout: &Layout,
	placement: &Placement,
	text: &str,
	label: &str,
) -> Vec<Node> {
	let mut letters = Vec::new();
	for (glyph, &(x, y)) in layout.glyphs.iter().zip(&placement.at).rev() {
		let drawn = self::character(font, glyph.character);
		assert!(
			(drawn.width - glyph.ink_width).abs() < 1e-9,
			"`{}` is drawn differently inside `{text}`",
			glyph.character
		);
		let mut group = Node::new("g");
		if x != 0.0 || y != 0.0 {
			group = group.attribute(
				"transform",
				format!("translate({} {})", number(x), number(y)),
			);
		}
		letters.push(
			group
				.attribute("inkscape:label", character_label(glyph.character))
				.children(drawn.nodes),
		);
	}
	let linear = placement
		.at
		.iter()
		.zip(&layout.glyphs)
		.all(|(&(x, y), glyph)| y == 0.0 && x == glyph.position);
	let mut editable = if linear {
		Node::new("text")
			.attribute("x", number(-layout.glyphs[0].bearing))
			.attribute("y", number(BASELINE))
	} else {
		let list = |values: Vec<f64>| {
			values.into_iter().map(number).collect::<Vec<_>>().join(" ")
		};
		Node::new("text")
			.attribute(
				"x",
				list(
					layout
						.glyphs
						.iter()
						.zip(&placement.at)
						.map(|(glyph, &(x, _))| x - glyph.bearing)
						.collect(),
				),
			)
			.attribute(
				"y",
				list(placement.at.iter().map(|&(_, y)| y + BASELINE).collect()),
			)
	};
	// The editable text shows the letters as drawn: no ligatures.
	if font.joins(text) {
		editable = editable.attribute("style", "font-variant-ligatures: none");
	}
	vec![
		Node::new("g")
			.attribute("style", "display: none")
			.attribute("inkscape:label", label)
			.children(letters),
		editable
			.attribute("inkscape:label", label)
			.text(text.to_string()),
	]
}

/// One text asset at one font: adds its color styles and palettes, and its
/// compositions.
struct Asset<'a> {
	named_view: &'a Node,
	background: &'a Input,
	typeface: Typeface,
	weight: Weight,
	width: f64,
	height: f64,
	index: Vec<Node>,
	/// The guides: a line's, or a stacked column's.
	template: Vec<Node>,
	label: &'a str,
}

impl Asset<'_> {
	fn add(
		&self,
		folder: &[String],
		variants: &[(ColorStyle, Palette)],
		backgrounds: &Option<Backgrounds>,
		exports: &'static Exports,
		result: &mut Vec<Document>,
	) {
		for &(style, palette) in variants {
			let mut path = folder.to_vec();
			path.extend([style.folder(), palette.folder()].map(String::from));
			let alone = Layers {
				named_view: self.named_view.clone(),
				width: self.width,
				height: self.height,
				inset: (LINE_INSET, LINE_INSET),
				index_style: layer_style(self.typeface, self.weight, palette),
				index: self.index.clone(),
				guide_stroke_width: "0.05".to_string(),
				template: self.template.clone(),
			};
			result.extend(documents(&path, style, &alone, exports));
			for (corner, canvas) in compositions(backgrounds, None, style, None)
			{
				let on_background = compose(
					&alone,
					self.label,
					self.background,
					canvas,
					corner,
				);
				result.extend(documents(
					&composition_folder(&path, canvas, corner, style),
					style,
					&on_background,
					exports,
				));
			}
		}
	}
}

/// A phrase asset (the name, a description…), read from its input and
/// built from the character assets.
pub struct Phrase {
	/// The item folders: `name`, or `description/english`.
	pub folder: Vec<String>,
	/// The text as written in the input: title case, no full stop.
	pub value: String,
	pub settings: &'static PhraseSettings,
}

/// The folders a phrase is written in: its name, split at `/`. A product's
/// phrase is named after the product first (`design/name`: the name of
/// Sharadox Design, read from `input/design/name/index.txt` and written to
/// `design/name/…`), so the path grammar after the product is the brand's own.
pub fn phrase_folder(name: &str) -> Vec<String> {
	name.split('/').map(String::from).collect()
}

/// Every configured phrase with an input: `input/<name>/index.txt`, or one
/// per item data folder, `input/<name>/<item data>/index.txt` (e.g. one per
/// language). A phrase without input is not generated.
pub fn phrases(inputs: &Path) -> Vec<Phrase> {
	let mut result = Vec::new();
	for settings in &config::get().phrases {
		let folder = inputs.join(&settings.name);
		let read = |path: &Path| {
			std::fs::read_to_string(path).unwrap_or_else(|error| {
				panic!("cannot read {}: {error}", path.display())
			})
		};
		if folder.join("index.txt").exists() {
			result.push(Phrase {
				folder: phrase_folder(&settings.name),
				value: read(&folder.join("index.txt")),
				settings,
			});
			continue;
		}
		let Ok(entries) = std::fs::read_dir(&folder) else {
			eprintln!("{}: no input, not generated", settings.name);
			continue;
		};
		let mut items: Vec<String> = entries
			.filter_map(|entry| entry.ok())
			.filter(|entry| entry.path().join("index.txt").exists())
			.map(|entry| entry.file_name().to_string_lossy().to_string())
			.collect();
		items.sort();
		for item in items {
			result.push(Phrase {
				folder: [phrase_folder(&settings.name), vec![item.clone()]]
					.concat(),
				value: read(&folder.join(&item).join("index.txt")),
				settings,
			});
		}
	}
	result
}

/// Whether a folder in `source/` holds a character asset: a single
/// character, or a named one (`full-stop`, `at-sign`). Every run deletes them all and
/// makes only the characters still needed, so unused ones disappear.
pub fn is_character_folder(name: &str) -> bool {
	name.chars().count() == 1 || NAMED.iter().any(|(_, other)| *other == name)
}

/// `icon` is the icon input, for the logotype (none: no logotype).
pub fn generate(
	phrases: &[Phrase],
	icon: Option<&Input>,
	background: &Input,
) -> Output {
	let logotype = config::get().logotype.as_ref().filter(|_| icon.is_some());
	// The phrases the logotype uses, as drawn at each font and casing.
	let mut drawn: Vec<crate::logotype::Phrase> = Vec::new();
	let named_view = &background.named_view;
	let mut documents = Vec::new();
	let mut folders: Vec<String> = Vec::new();
	for phrase in phrases {
		if !folders.contains(&phrase.folder[0]) {
			folders.push(phrase.folder[0].clone());
		}
		// The labels' QR codes as assets of their own, from the phrase as
		// typed.
		if let Some(labeled) = &phrase.settings.labeled
			&& labeled.qr.as_ref().is_some_and(|qr| qr.assets.is_some())
		{
			documents.extend(crate::labeled::codes(
				labeled,
				&phrase.value,
				background,
			));
			// Each label's folder (`website`, `email`) holds its code.
			for label in &labeled.labels {
				let name = label.text.to_lowercase();
				if label.qr.is_some() && !folders.contains(&name) {
					folders.push(name);
				}
			}
		}
	}

	// Characters are made as needed: every character a phrase writes, in
	// the color styles and palettes that phrase uses (`needed`, per font).
	let mut character_folders: Vec<String> = Vec::new();
	let character_exports = &config::get().characters.exports;

	for typeface in Typeface::all() {
		for weight in Weight::all() {
			let used = phrases.iter().any(|phrase| {
				Typeface::list(&phrase.settings.typefaces).contains(&typeface)
					&& Weight::list(&phrase.settings.weights).contains(&weight)
			});
			if !used {
				continue;
			}
			let font = Font::load(typeface, weight);
			let asset = |placement: &Placement,
			             index: Vec<Node>,
			             label: &'static str| Asset {
				named_view,
				background,
				typeface,
				weight,
				width: placement.width,
				height: placement.height,
				index,
				template: placed_guides(placement),
				label,
			};

			let mut needed: Vec<(char, &'static str, ColorStyle, Palette)> =
				Vec::new();
			for phrase in phrases.iter().filter(|phrase| {
				Typeface::list(&phrase.settings.typefaces).contains(&typeface)
					&& Weight::list(&phrase.settings.weights).contains(&weight)
			}) {
				let settings = phrase.settings;
				let label = settings.name.as_str();
				let variants: Vec<(ColorStyle, Palette)> =
					ColorStyle::list(&settings.color_styles)
						.into_iter()
						.flat_map(|style| {
							Palette::list(&settings.palettes)
								.into_iter()
								.map(move |palette| (style, palette))
						})
						.collect();
				for casing in Casing::list(&settings.casings) {
					let text = casing.apply(&phrase.value);
					let layout = font.layout(&text);
					// The logotype writes the phrase in its own color styles
					// and palette.
					let mut written = variants.clone();
					if let Some(logotype) = logotype
						.filter(|logotype| logotype.phrase == settings.name)
					{
						let palette = Palette::named(&logotype.palette);
						for style in ColorStyle::list(&logotype.color_styles) {
							if !written.contains(&(style, palette)) {
								written.push((style, palette));
							}
						}
					}
					for glyph in &layout.glyphs {
						for direction in &settings.directions {
							for &(style, palette) in &written {
								let key = (
									glyph.character,
									direction.as_str(),
									style,
									palette,
								);
								if !needed.contains(&key) {
									needed.push(key);
								}
							}
						}
					}
					let fonts =
						[typeface.folder(), weight.folder(), casing.folder()]
							.map(String::from);
					for direction in &settings.directions {
						let placement =
							placement(&layout, direction, settings.reversed);
						let index = written_placed(
							&font, &layout, &placement, &text, label,
						);
						if logotype.is_some_and(|logotype| {
							logotype.phrase == settings.name
								|| logotype.add.iter().any(|added| {
									added.phrase() == settings.name
								})
						}) {
							drawn.push(crate::logotype::Phrase {
								settings,
								item: phrase.folder[1..].to_vec(),
								direction: direction.clone(),
								fonts: fonts.to_vec(),
								typeface,
								weight,
								width: placement.width,
								height: placement.height,
								template: placed_guides(&placement),
								index: index.clone(),
							});
						}
						// Labels mark extents of a horizontal line read
						// normally: only left-to-right.
						if let Some(labeled) = settings
							.labeled
							.as_ref()
							.filter(|_| direction == "left-to-right")
						{
							documents.extend(crate::labeled::generate(
								labeled,
								&crate::labeled::Phrase {
									item: &phrase.folder,
									direction,
									fonts: &fonts,
									label,
									text: &text,
									layout: &layout,
									index: &index,
									typeface,
									weight,
									palettes: Palette::list(&settings.palettes),
								},
								background,
							));
						}
						let mut folder = phrase.folder.clone();
						folder.push(direction.clone());
						folder.extend(fonts.clone());
						asset(&placement, index.clone(), label).add(
							&folder,
							&variants,
							&settings.backgrounds,
							&settings.exports,
							&mut documents,
						);
					}
				}
			}

			// Characters, as needed by the phrases above.
			let mut characters: Vec<(char, &str)> = Vec::new();
			for &(character, direction, ..) in &needed {
				if !characters.contains(&(character, direction)) {
					characters.push((character, direction));
				}
			}
			for (character, direction) in characters {
				let variants: Vec<(ColorStyle, Palette)> = needed
					.iter()
					.filter(|(other, other_direction, ..)| {
						*other == character && *other_direction == direction
					})
					.map(|&(_, _, style, palette)| (style, palette))
					.collect();
				let (name_folder, casing) = character_folder(character);
				if !character_folders.contains(&name_folder) {
					character_folders.push(name_folder.clone());
				}
				let mut folder = vec![
					name_folder,
					direction.to_string(),
					typeface.folder().to_string(),
					weight.folder().to_string(),
				];
				folder.extend(casing.map(String::from));
				// Stacked, a character is one cell of the column: centered
				// across it.
				let drawn = self::character(&font, character);
				let placement = placement(
					&font.layout(&character.to_string()),
					direction,
					false,
				);
				let (x, _) = placement.at[0];
				let nodes = if x == 0.0 {
					drawn.nodes
				} else {
					vec![
						Node::new("g")
							.attribute(
								"transform",
								format!("translate({} 0)", number(x)),
							)
							.attribute(
								"inkscape:label",
								character_label(character),
							)
							.children(drawn.nodes),
					]
				};
				asset(&placement, nodes, "character").add(
					&folder,
					&variants,
					&config::get().characters.backgrounds,
					character_exports,
					&mut documents,
				);
			}
		}
	}
	if let (Some(logotype), Some(icon)) = (logotype, icon) {
		documents.extend(crate::logotype::generate(
			logotype, &drawn, icon, background,
		));
	}
	folders.extend(character_folders);
	Output { documents, folders }
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_product_phrase_is_written_in_the_product_folder() {
		assert_eq!(phrase_folder("name"), ["name"]);
		assert_eq!(phrase_folder("design/name"), ["design", "name"]);
	}
}
