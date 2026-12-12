//! The brand configuration: everything that is a brand choice rather than a
//! rule of the system (colors, color themes, corner themes, typefaces,
//! weights, canvases, which variants each asset gets and what it exports).
//!
//! `input/default/index.json` (in this repository) is the built-in default:
//! Sharadox's. A brand changes it with an optional `index.json` in its own
//! inputs (`source/generator/input/index.json` of the brand repository), merged over the default as a
//! JSON Merge Patch (RFC 7386): objects merge key by key, `null` removes a
//! key, anything else (lists, numbers, text) replaces the default's value.
//! So a brand writes only what differs, for example just `colorThemes`.
//!
//! Every name used in an asset (a color theme, palette, corner theme,
//! typeface, weight, casing or canvas) must be defined; the run stops on an
//! unknown name.

use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::OnceLock;

static CONFIGURATION: OnceLock<Configuration> = OnceLock::new();

/// The configuration of this run (loaded by [`load`]).
pub fn get() -> &'static Configuration {
	CONFIGURATION
		.get()
		.expect("the configuration is not loaded")
}

/// Loads the built-in `input/default/index.json`, merged with the brand's
/// `<inputs>/index.json` if it exists.
pub fn load(inputs: &Path) {
	let mut value: Value =
		serde_json::from_str(include_str!("../input/default/index.json"))
			.expect("input/default/index.json is not valid JSON");
	let brand = inputs.join("index.json");
	if let Ok(text) = std::fs::read_to_string(&brand) {
		let overrides: Value =
			serde_json::from_str(&text).unwrap_or_else(|error| {
				panic!("{} is not valid JSON: {error}", brand.display())
			});
		merge(&mut value, overrides);
	}
	let configuration: Configuration = serde_json::from_value(value)
		.unwrap_or_else(|error| panic!("bad configuration: {error}"));
	configuration.check();
	CONFIGURATION
		.set(configuration)
		.unwrap_or_else(|_| panic!("the configuration is loaded twice"));
}

fn merge(base: &mut Value, overrides: Value) {
	match (base, overrides) {
		(Value::Object(base), Value::Object(overrides)) => {
			for (key, value) in overrides {
				if value.is_null() {
					base.remove(&key);
					continue;
				}
				match base.get_mut(&key) {
					Some(existing) => merge(existing, value),
					None => {
						base.insert(key, value);
					}
				}
			}
		}
		(base, overrides) => *base = overrides,
	}
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Configuration {
	/// The folder of the font files (`FONTS` overrides it).
	pub fonts: String,
	/// Every palette (color role). Order matters only for ties: an input
	/// color shared by several palettes becomes the input's own palette, or
	/// else the first one listed.
	pub palettes: Vec<String>,
	/// The color of every template guide.
	pub guide: String,
	pub editor: Editor,
	pub color_themes: Vec<ColorThemeSettings>,
	pub corner_themes: Vec<CornerThemeSettings>,
	pub typefaces: Vec<TypefaceSettings>,
	pub weights: Vec<WeightSettings>,
	/// The padding of the `padded` canvas, around the asset.
	pub padding: f64,
	/// The ratio canvases (the `padded` canvas always exists).
	pub canvases: Vec<CanvasSettings>,
	pub png: Png,
	/// The text separator when `input/text/separator/index/index.txt` does
	/// not exist.
	pub separator: String,
	pub icon: IconSettings,
	pub background: BackgroundSettings,
	pub phrases: Vec<PhraseSettings>,
	/// The icon with a phrase; none if missing (or `null` in a brand's
	/// configuration).
	#[serde(default)]
	pub logotype: Option<LogotypeSettings>,
	pub characters: CharacterSettings,
	/// The print standard of the print canvases' PDFs; none: no PDFs.
	#[serde(default)]
	pub print: Option<PrintSettings>,
}

/// The output intent of every print PDF (PDF/X-1a:2001): a registered
/// characterization, named, not embedded.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PrintSettings {
	/// The registered characterization (`FOGRA39`).
	pub output_condition_identifier: String,
	/// Its description (`Coated FOGRA39 (ISO 12647-2:2004)`).
	pub output_condition: String,
	/// The registry it is in (`http://www.color.org`).
	pub registry_name: String,
	/// The creation date written in every PDF (year, month, day), so runs
	/// give the same files.
	pub date: [u32; 3],
}

/// Which palettes the Inkscape editor colors (page, grid) take.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Editor {
	pub page: String,
	pub grid: String,
}

/// A color theme: its own colors, or (like `inherit`) a pair of other color
/// themes, one for light mode (the default) and one for dark mode.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ColorThemeSettings {
	pub name: String,
	#[serde(default)]
	pub colors: BTreeMap<String, String>,
	/// Each palette's print color, in CMYK percentages (print canvases).
	#[serde(default)]
	pub cmyk: BTreeMap<String, [f64; 4]>,
	pub light: Option<String>,
	pub dark: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CornerThemeSettings {
	pub name: String,
	/// The corner radius of an asset drawn at its input size (0 = sharp).
	pub radius: f64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TypefaceSettings {
	pub name: String,
	/// The CSS font family.
	pub family: String,
	/// The font file name; `{weight}` becomes the weight's `file`.
	pub file: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WeightSettings {
	pub name: String,
	/// The CSS font weight.
	pub value: u16,
	/// The font file's weight part (`Regular`, `SemiBold`…).
	pub file: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(rename_all = "camelCase")]
pub struct CanvasSettings {
	pub name: String,
	/// The size (a print canvas: in millimeters, bleed included).
	pub width: f64,
	pub height: f64,
	/// The width of every asset on it (none: as large as possible within
	/// half the canvas), centered.
	pub asset_width: Option<f64>,
	/// A canvas for print: it also gets a PDF.
	pub print: Option<PrintCanvas>,
}

/// A print canvas (`business-card`): its bleed and safe area, and the
/// palette that replaces translucent colors (print has no transparency).
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PrintCanvas {
	/// The background beyond the cut line, on every side.
	pub bleed: f64,
	/// The margin inside the cut line that the asset stays within.
	pub safe: f64,
	pub translucent: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Png {
	/// The longest side of `index.png`, unless the canvas is already bigger.
	pub longest_side: f64,
}

/// What an asset exports besides `inkscape.svg` and `index.svg`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Exports {
	/// `index.png` (black and white color themes; `inherit` has no PNGs).
	pub png: bool,
	/// Extra square PNGs (`<size>x<size>.png`), for square canvases only.
	#[serde(default)]
	pub sizes: Vec<u32>,
	/// The sizes packed into `favicon.ico`, for square canvases only.
	#[serde(default)]
	pub favicon: Vec<u32>,
}

/// The backgrounds an asset is added to (`add/background/…`).
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Backgrounds {
	/// The background corner themes: a list, or, for assets with corner
	/// themes (the icon), a list per asset corner theme.
	pub corner_themes: CornerSelection,
	/// Each canvas (`padded` or a ratio), with the color themes made on it.
	pub canvases: BTreeMap<String, CanvasSelection>,
	/// Only these logotype directions (none: every direction).
	pub directions: Option<Vec<String>>,
}

/// The color themes made on a canvas: a list, or a list with the logotype
/// directions made on it (none: every direction the backgrounds allow).
#[derive(Deserialize)]
#[serde(untagged)]
pub enum CanvasSelection {
	Themes(Vec<String>),
	Detailed(DetailedCanvas),
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DetailedCanvas {
	pub color_themes: Vec<String>,
	pub directions: Option<Vec<String>>,
}

impl CanvasSelection {
	pub fn themes(&self) -> &[String] {
		match self {
			CanvasSelection::Themes(list) => list,
			CanvasSelection::Detailed(detailed) => &detailed.color_themes,
		}
	}

	pub fn directions(&self) -> Option<&[String]> {
		match self {
			CanvasSelection::Themes(_) => None,
			CanvasSelection::Detailed(detailed) => {
				detailed.directions.as_deref()
			}
		}
	}
}

#[derive(Deserialize)]
#[serde(untagged)]
pub enum CornerSelection {
	All(Vec<String>),
	PerCorner(BTreeMap<String, Vec<String>>),
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct IconSettings {
	pub palette: String,
	pub corner_themes: Vec<String>,
	pub color_themes: Vec<String>,
	pub exports: Exports,
	pub backgrounds: Option<Backgrounds>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BackgroundSettings {
	pub palette: String,
	pub corner_themes: Vec<String>,
	pub color_themes: Vec<String>,
	pub canvases: Vec<String>,
	pub exports: Exports,
}

/// A text asset written from `input/<name>/index.txt` (or from
/// `input/<name>/<item data>/index.txt`, e.g. one per language).
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PhraseSettings {
	pub name: String,
	/// The text directions (a folder after the item data):
	/// `left-to-right`, `right-to-left`, `top-to-bottom` (stacked letters),
	/// `bottom-to-top`; see `text::placement`.
	pub directions: Vec<String>,
	/// Right-to-left and bottom-to-top follow their direction: the first
	/// letter on the right, or at the bottom (default: read normally).
	#[serde(default)]
	pub reversed: bool,
	pub typefaces: Vec<String>,
	pub weights: Vec<String>,
	pub casings: Vec<String>,
	pub color_themes: Vec<String>,
	pub palettes: Vec<String>,
	pub exports: Exports,
	pub backgrounds: Option<Backgrounds>,
	/// Also drawn with labels (`labeled.rs`).
	#[serde(default)]
	pub labeled: Option<LabeledSettings>,
}

/// The icon with a phrase (Sharadox: the name), in every font and casing of
/// that phrase; see `logotype.rs`.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LogotypeSettings {
	/// The phrase written next to the icon.
	pub phrase: String,
	/// The palette of both the icon and the phrase.
	pub palette: String,
	/// The space between the icon and the phrase.
	pub gap: f64,
	/// The space between the logotype and an added phrase (Sharadox: half
	/// the gap).
	pub add_gap: f64,
	/// Phrases added to the logotype (`add/<phrase>`, below it), scaled to
	/// its width, in their own palettes: a phrase name (every variant of it
	/// that is drawn), or a selection of its variants.
	#[serde(default)]
	pub add: Vec<AddedPhrase>,
	/// `left-to-right`, `right-to-left`, `top-to-bottom`, `bottom-to-top`.
	pub directions: Vec<String>,
	/// The icon's corner themes.
	pub corner_themes: Vec<String>,
	pub color_themes: Vec<String>,
	pub exports: Exports,
	pub backgrounds: Option<Backgrounds>,
}

/// A phrase drawn with labels marking extents of it; see `labeled.rs`.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LabeledSettings {
	/// The folder after `add/` on the phrase's path (`qr-code`).
	pub folder: String,
	/// In drawing order.
	pub labels: Vec<LabelSettings>,
	/// The label text: typeface, weight and palette (also the chip's
	/// fill and border).
	pub typeface: String,
	pub weight: String,
	pub palette: String,
	/// The opacity of the chip fill; none (or `null`) = no fill.
	#[serde(default)]
	pub fill_opacity: Option<f64>,
	/// The opacity of the chip border.
	pub border_opacity: f64,
	pub border_width: f64,
	/// The space between the text, the line and the chip.
	pub gap: f64,
	/// The chip padding on the left and right (not scaled).
	pub padding: f64,
	/// The chip size (with its text, padding and radius) against a text line.
	pub scale: f64,
	pub line: LineSettings,
	/// The QR code boxes, for labels with `qr`.
	#[serde(default)]
	pub qr: Option<QrSettings>,
	/// The chip corner radius of each corner theme made.
	pub radii: BTreeMap<String, f64>,
	pub color_themes: Vec<String>,
	pub exports: Exports,
	/// The background corner themes per chip corner theme, and canvases.
	pub backgrounds: Option<Backgrounds>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LabelSettings {
	pub text: String,
	/// `whole`, or `domain` (after the last `@`).
	pub extent: String,
	/// `top` or `bottom`.
	pub side: String,
	/// A QR code of this text (`{whole}` = the phrase, `{domain}` = after
	/// its last `@`), past the chip; see `qr` on the labeled settings.
	#[serde(default)]
	pub qr: Option<String>,
}

/// The QR code labels: a box styled like a chip, with the code inside.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct QrSettings {
	/// The palette of the code (its dark modules).
	pub palette: String,
	/// The side the code is drawn at (its view box; Sharadox: 32, the icon's).
	pub code: f64,
	/// The side the code is shown at in labeled layouts: drawn at `code`,
	/// then scaled, like the chip text; the padding and the box border keep
	/// their size.
	pub display: f64,
	/// The space between the code and its box (the box's side is the code
	/// plus twice this).
	pub padding: f64,
	/// `L`, `M`, `Q` or `H`.
	pub error_correction: String,
	/// The box corner radius per corner theme (none: sharp). Sharadox: the
	/// icon's 0, 1 and 2 on 32, scaled to the box.
	pub box_radii: BTreeMap<String, f64>,
	/// The radius of the code's outer corners per corner theme, as a
	/// fraction of a module (none: sharp).
	pub module_radii: BTreeMap<String, f64>,
	/// The codes as assets of their own (none: only as labels); see
	/// `labeled::codes`.
	#[serde(default)]
	pub assets: Option<QrAssets>,
}

impl QrSettings {
	/// The side of the box of the code on its own.
	pub fn size(&self) -> f64 {
		self.code + 2.0 * self.padding
	}

	/// The side of the box in labeled layouts.
	pub fn display_size(&self) -> f64 {
		self.display + 2.0 * self.padding
	}
}

/// The QR codes on their own: `<label>/<folder>/<code|box>/<corner
/// theme>/<color theme>/<palette>`, in the labeled corner themes.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct QrAssets {
	pub folder: String,
	/// `code` (the code alone) and `box` (the code in its box).
	pub kinds: Vec<String>,
	pub color_themes: Vec<String>,
	pub exports: Exports,
	pub backgrounds: Option<Backgrounds>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LineSettings {
	pub palette: String,
	/// The stroke opacity (none: opaque).
	#[serde(default)]
	pub opacity: Option<f64>,
	pub width: f64,
	/// The dash length, and the gap the dashes are spaced closest to.
	pub dash: f64,
	pub gap: f64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CharacterSettings {
	pub exports: Exports,
	/// The backgrounds every character is added to (none by default).
	#[serde(default)]
	pub backgrounds: Option<Backgrounds>,
}

/// A phrase added to the logotype: its name, or its name with the variants
/// to use (each list, when given, keeps only those values).
#[derive(Deserialize)]
#[serde(untagged)]
pub enum AddedPhrase {
	Name(String),
	Selection(PhraseSelection),
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PhraseSelection {
	pub phrase: String,
	pub typefaces: Option<Vec<String>>,
	pub weights: Option<Vec<String>>,
	pub casings: Option<Vec<String>>,
	pub palettes: Option<Vec<String>>,
	/// More backgrounds for the logotype with this phrase, besides the
	/// logotype's own.
	pub backgrounds: Option<Backgrounds>,
}

impl AddedPhrase {
	pub fn phrase(&self) -> &str {
		match self {
			AddedPhrase::Name(name) => name,
			AddedPhrase::Selection(selection) => &selection.phrase,
		}
	}

	/// Whether a drawn variant (`<typeface>/<weight>/<casing>` and palette)
	/// is selected.
	pub fn selects(&self, name: &str, fonts: &[String], palette: &str) -> bool {
		let keeps = |list: &Option<Vec<String>>, value: &str| {
			list.as_ref()
				.is_none_or(|list| list.iter().any(|v| v == value))
		};
		self.phrase() == name
			&& match self {
				AddedPhrase::Name(_) => true,
				AddedPhrase::Selection(selection) => {
					keeps(&selection.typefaces, &fonts[0])
						&& keeps(&selection.weights, &fonts[1])
						&& keeps(&selection.casings, &fonts[2])
						&& keeps(&selection.palettes, palette)
				}
			}
	}
}

impl Configuration {
	/// Stops on any name that is not defined.
	fn check(&self) {
		let known = |kind: &str, names: Vec<&str>, used: &[String]| {
			for name in used {
				assert!(
					names.contains(&name.as_str()),
					"the configuration uses an unknown {kind} `{name}`"
				);
			}
		};
		let palettes: Vec<&str> =
			self.palettes.iter().map(String::as_str).collect();
		let themes: Vec<&str> = self
			.color_themes
			.iter()
			.map(|theme| theme.name.as_str())
			.collect();
		let corners: Vec<&str> = self
			.corner_themes
			.iter()
			.map(|corner| corner.name.as_str())
			.collect();
		let typefaces: Vec<&str> = self
			.typefaces
			.iter()
			.map(|typeface| typeface.name.as_str())
			.collect();
		let weights: Vec<&str> = self
			.weights
			.iter()
			.map(|weight| weight.name.as_str())
			.collect();
		let mut canvases = vec!["padded"];
		canvases
			.extend(self.canvases.iter().map(|canvas| canvas.name.as_str()));
		let casings = vec!["lowercase", "uppercase", "text", "emphasis"];

		known(
			"palette",
			palettes.clone(),
			&[self.editor.page.clone(), self.editor.grid.clone()],
		);
		for theme in &self.color_themes {
			match (&theme.light, &theme.dark) {
				(Some(light), Some(dark)) => {
					assert!(
						theme.colors.is_empty(),
						"the color theme `{}` has both colors and light/dark",
						theme.name
					);
					known(
						"color theme",
						themes.clone(),
						std::slice::from_ref(light),
					);
					known(
						"color theme",
						themes.clone(),
						std::slice::from_ref(dark),
					);
				}
				(None, None) => {
					for palette in &self.palettes {
						assert!(
							theme.colors.contains_key(palette),
							"the color theme `{}` has no `{palette}` color",
							theme.name
						);
					}
				}
				_ => panic!(
					"the color theme `{}` needs both light and dark",
					theme.name
				),
			}
		}
		assert!(
			self.corner_themes.iter().any(|corner| corner.radius == 0.0),
			"a corner theme with radius 0 is needed: inputs are drawn in it"
		);
		let backgrounds = |backgrounds: &Option<Backgrounds>| {
			let Some(backgrounds) = backgrounds else {
				return;
			};
			match &backgrounds.corner_themes {
				CornerSelection::All(list) => {
					known("corner theme", corners.clone(), list);
				}
				CornerSelection::PerCorner(map) => {
					for (corner, list) in map {
						known(
							"corner theme",
							corners.clone(),
							std::slice::from_ref(corner),
						);
						known("corner theme", corners.clone(), list);
					}
				}
			}
			for (canvas, selection) in &backgrounds.canvases {
				known("canvas", canvases.clone(), std::slice::from_ref(canvas));
				known("color theme", themes.clone(), selection.themes());
				if let Some(directions) = selection.directions() {
					known(
						"logotype direction",
						crate::logotype::DIRECTIONS.to_vec(),
						directions,
					);
				}
			}
			if let Some(directions) = &backgrounds.directions {
				known(
					"logotype direction",
					crate::logotype::DIRECTIONS.to_vec(),
					directions,
				);
			}
		};
		for canvas in &self.canvases {
			if let Some(print) = &canvas.print {
				known(
					"palette",
					palettes.clone(),
					std::slice::from_ref(&print.translucent),
				);
				assert!(
					self.print.is_some(),
					"the print canvas `{}` needs `print`",
					canvas.name
				);
			}
		}
		for theme in &self.color_themes {
			let keys: Vec<String> = theme.cmyk.keys().cloned().collect();
			known("palette", palettes.clone(), &keys);
		}
		known(
			"palette",
			palettes.clone(),
			std::slice::from_ref(&self.icon.palette),
		);
		known("corner theme", corners.clone(), &self.icon.corner_themes);
		known("color theme", themes.clone(), &self.icon.color_themes);
		backgrounds(&self.icon.backgrounds);
		backgrounds(&self.characters.backgrounds);
		known(
			"palette",
			palettes.clone(),
			std::slice::from_ref(&self.background.palette),
		);
		known(
			"corner theme",
			corners.clone(),
			&self.background.corner_themes,
		);
		known("color theme", themes.clone(), &self.background.color_themes);
		known("canvas", canvases.clone(), &self.background.canvases);
		for phrase in &self.phrases {
			known(
				"text direction",
				crate::text::DIRECTIONS.to_vec(),
				&phrase.directions,
			);
			known("typeface", typefaces.clone(), &phrase.typefaces);
			known("weight", weights.clone(), &phrase.weights);
			known("casing", casings.clone(), &phrase.casings);
			known("color theme", themes.clone(), &phrase.color_themes);
			known("palette", palettes.clone(), &phrase.palettes);
			backgrounds(&phrase.backgrounds);
			if let Some(labeled) = &phrase.labeled {
				known(
					"typeface",
					typefaces.clone(),
					std::slice::from_ref(&labeled.typeface),
				);
				known(
					"weight",
					weights.clone(),
					std::slice::from_ref(&labeled.weight),
				);
				known(
					"palette",
					palettes.clone(),
					&[labeled.palette.clone(), labeled.line.palette.clone()],
				);
				let radii: Vec<String> =
					labeled.radii.keys().cloned().collect();
				known("corner theme", corners.clone(), &radii);
				known("color theme", themes.clone(), &labeled.color_themes);
				for label in &labeled.labels {
					known(
						"label extent",
						vec!["whole", "domain"],
						std::slice::from_ref(&label.extent),
					);
					known(
						"label side",
						vec!["top", "bottom"],
						std::slice::from_ref(&label.side),
					);
				}
				if let Some(qr) = &labeled.qr {
					known(
						"palette",
						palettes.clone(),
						std::slice::from_ref(&qr.palette),
					);
					known(
						"QR error correction",
						vec!["L", "M", "Q", "H"],
						std::slice::from_ref(&qr.error_correction),
					);
					for radii in [&qr.box_radii, &qr.module_radii] {
						let radii: Vec<String> =
							radii.keys().cloned().collect();
						known("corner theme", corners.clone(), &radii);
					}
					if let Some(assets) = &qr.assets {
						known(
							"QR asset kind",
							vec!["code", "box"],
							&assets.kinds,
						);
						known(
							"color theme",
							themes.clone(),
							&assets.color_themes,
						);
						backgrounds(&assets.backgrounds);
					}
				}
				backgrounds(&labeled.backgrounds);
			}
		}
		if let Some(logotype) = &self.logotype {
			let phrases: Vec<&str> = self
				.phrases
				.iter()
				.map(|phrase| phrase.name.as_str())
				.collect();
			known(
				"phrase",
				phrases.clone(),
				std::slice::from_ref(&logotype.phrase),
			);
			let added: Vec<String> = logotype
				.add
				.iter()
				.map(|added| added.phrase().to_string())
				.collect();
			known("phrase", phrases, &added);
			for added in &logotype.add {
				if let AddedPhrase::Selection(selection) = added {
					for (kind, list, values) in [
						("typeface", &selection.typefaces, typefaces.clone()),
						("weight", &selection.weights, weights.clone()),
						("casing", &selection.casings, casings.clone()),
						("palette", &selection.palettes, palettes.clone()),
					] {
						if let Some(list) = list {
							known(kind, values, list);
						}
					}
					backgrounds(&selection.backgrounds);
				}
			}
			known(
				"palette",
				palettes.clone(),
				std::slice::from_ref(&logotype.palette),
			);
			known(
				"logotype direction",
				crate::logotype::DIRECTIONS.to_vec(),
				&logotype.directions,
			);
			known("corner theme", corners.clone(), &logotype.corner_themes);
			known("color theme", themes.clone(), &logotype.color_themes);
			backgrounds(&logotype.backgrounds);
		}
	}
}
