//! Text assets: phrases (the name, descriptions…) and their characters.
//!
//! Generated folders:
//! - phrases, as configured (`phrases` in `config.rs`), read from
//!   `input/<phrase>/index.txt` or `input/<phrase>/<item data>/index.txt`
//!   (one per language): `<phrase>/[<item data>/]<text direction>/<typeface>/
//!   <weight>/<casing>/<color theme>/<palette>`, plus their configured compositions
//!   (`add/background/…`). The input `index.txt` is copied to the output.
//!   Sharadox: the name (`sans-serif`, `emphasis` weight and casing, `brand`,
//!   on every background) and the descriptions (`sans-serif`, `text` weight,
//!   `uppercase`, `middleground`, on no background).
//! - characters, made as needed: every character a phrase writes, in the
//!   variants that phrase uses (its text directions included), at
//!   `<character>/<text direction>/<typeface>/<weight>/
//!   [<lowercase | uppercase>]/<color theme>/<palette>`, with no background
//!   compositions. A letter folder is the lowercase letter (`a`), and the
//!   casing folder picks `a` or `A`; named characters (`full-stop`, `at-sign`) have no
//!   casing. Spaces have no ink and no asset. Characters no longer needed
//!   are deleted.
//!
//! The canvas of a character or a phrase fits its ink ("fit-content"): from
//! where the first glyph's ink starts to where the last one's ends, 32 tall.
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
use crate::theme::{ColorTheme, Palette};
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
	let mut letters = Vec::new();
	for glyph in layout.glyphs.iter().rev() {
		let drawn = self::character(font, glyph.character);
		assert!(
			(drawn.width - glyph.ink_width).abs() < 1e-9,
			"`{}` is drawn differently inside `{text}`",
			glyph.character
		);
		let mut group = Node::new("g");
		if glyph.position != 0.0 {
			group = group.attribute(
				"transform",
				format!("translate({} 0)", number(glyph.position)),
			);
		}
		letters.push(
			group
				.attribute("inkscape:label", character_label(glyph.character))
				.children(drawn.nodes),
		);
	}
	let mut editable = Node::new("text")
		.attribute("x", number(-layout.glyphs[0].bearing))
		.attribute("y", number(BASELINE));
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

/// One text asset at one font: adds its color themes and palettes, and its
/// compositions.
struct Asset<'a> {
	named_view: &'a Node,
	background: &'a Input,
	typeface: Typeface,
	weight: Weight,
	width: f64,
	index: Vec<Node>,
	label: &'a str,
}

impl Asset<'_> {
	fn add(
		&self,
		folder: &[String],
		variants: &[(ColorTheme, Palette)],
		backgrounds: &Option<Backgrounds>,
		exports: &'static Exports,
		result: &mut Vec<Document>,
	) {
		for &(theme, palette) in variants {
			let mut path = folder.to_vec();
			path.extend([theme.folder(), palette.folder()].map(String::from));
			let alone = Layers {
				named_view: self.named_view.clone(),
				width: self.width,
				height: LINE_HEIGHT,
				inset: (LINE_INSET, LINE_INSET),
				index_style: layer_style(self.typeface, self.weight, palette),
				index: self.index.clone(),
				guide_stroke_width: "0.05".to_string(),
				template: guides(self.width),
			};
			result.extend(documents(&path, theme, &alone, exports));
			for (corner, canvas) in compositions(backgrounds, None, theme) {
				let on_background = compose(
					&alone,
					self.label,
					self.background,
					canvas,
					corner,
				);
				result.extend(documents(
					&composition_folder(&path, canvas, corner, theme),
					theme,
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
				folder: vec![settings.name.clone()],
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
				folder: vec![settings.name.clone(), item.clone()],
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
	}

	// Characters are made as needed: every character a phrase writes, in
	// the color themes and palettes that phrase uses (`needed`, per font).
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
			let asset =
				|width: f64, index: Vec<Node>, label: &'static str| Asset {
					named_view,
					background,
					typeface,
					weight,
					width,
					index,
					label,
				};

			let mut needed: Vec<(char, &'static str, ColorTheme, Palette)> =
				Vec::new();
			for phrase in phrases.iter().filter(|phrase| {
				Typeface::list(&phrase.settings.typefaces).contains(&typeface)
					&& Weight::list(&phrase.settings.weights).contains(&weight)
			}) {
				let settings = phrase.settings;
				let label = settings.name.as_str();
				let variants: Vec<(ColorTheme, Palette)> =
					ColorTheme::list(&settings.color_themes)
						.into_iter()
						.flat_map(|theme| {
							Palette::list(&settings.palettes)
								.into_iter()
								.map(move |palette| (theme, palette))
						})
						.collect();
				for casing in Casing::list(&settings.casings) {
					let text = casing.apply(&phrase.value);
					let layout = font.layout(&text);
					// The logotype writes the phrase in its own color themes
					// and palette.
					let mut written = variants.clone();
					if let Some(logotype) = logotype
						.filter(|logotype| logotype.phrase == settings.name)
					{
						let palette = Palette::named(&logotype.palette);
						for theme in ColorTheme::list(&logotype.color_themes) {
							if !written.contains(&(theme, palette)) {
								written.push((theme, palette));
							}
						}
					}
					for glyph in &layout.glyphs {
						for direction in &settings.directions {
							for &(theme, palette) in &written {
								let key = (
									glyph.character,
									direction.as_str(),
									theme,
									palette,
								);
								if !needed.contains(&key) {
									needed.push(key);
								}
							}
						}
					}
					let index = self::written(&font, &layout, &text, label);
					let fonts =
						[typeface.folder(), weight.folder(), casing.folder()]
							.map(String::from);
					// Only left-to-right text is drawn so far (checked by
					// the configuration), so every direction shares the layout.
					for direction in &settings.directions {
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
								width: layout.width,
								index: index.clone(),
							});
						}
						if let Some(labeled) = &settings.labeled {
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
						asset(layout.width, index.clone(), label).add(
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
				let variants: Vec<(ColorTheme, Palette)> = needed
					.iter()
					.filter(|(other, other_direction, ..)| {
						*other == character && *other_direction == direction
					})
					.map(|&(_, _, theme, palette)| (theme, palette))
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
				let drawn = self::character(&font, character);
				asset(drawn.width, drawn.nodes, "character").add(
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
