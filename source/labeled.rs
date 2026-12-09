//! A phrase with labels (Sharadox: the email address, with "Website" over
//! the domain and "Email" under the whole address), as configured
//! (`labeled` on a phrase in `config.rs`). It is drawn as one asset: the
//! labels have no assets or characters of their own.
//!
//! Generated folders, for every configured corner theme (of the chips) and
//! color theme:
//! - `<phrase>/[<item data>/]<labeled folder>/<text direction>/<typeface>/
//!   <weight>/<casing>/<corner theme>/<color theme>/<palette>`;
//! - `…/add/background/…`, on the configured backgrounds (a list per corner
//!   theme, like the icon).
//!
//! Each label marks an extent of the text (`whole`, or `domain`: after the
//! last `@`) with a dashed line, from the text box's corners (y = 32 below,
//! y = 0 above): out by the gap, across to the other end, back by the gap;
//! then from the middle, out by the gap again, then the gap again before a
//! chip (the same gap as between the text and the line). Each straight
//! piece is its own subpath, so its dash pattern starts with a dash; with
//! the gap a whole number of patterns plus a dash (8 = 3 + 2 + 3), every
//! corner and every end touching the text or a chip is drawn. The chip is as tall
//! as a text line (32), with the padding on the left and right, its corners
//! rounded by the corner theme's configured radius, then scaled by `scale`
//! (Sharadox: 0.5, as a 32×32 view box shown at 16×16; the border keeps
//! its width), filled with the label
//! palette at the configured fill opacity (none: no fill) and bordered with
//! it at the configured border opacity.
//!
//! The `index` layer takes the phrase's style: the phrase in a group labeled
//! with it, then one group per label (`<label>-label`: `line`, `chip`,
//! `text`). The guides: the phrase's, each chip's (as a text line), then the
//! border of the whole, which includes the line and border strokes.

use crate::background::composition_folder;
use crate::compose::{compose, compositions};
use crate::config::LabeledSettings;
use crate::corner::CornerTheme;
use crate::font::{Font, LINE_HEIGHT, Layout, Typeface, Weight};
use crate::input::Input;
use crate::node::{Node, number, style};
use crate::skeleton::{Document, Layers, documents};
use crate::text::{guides, layer_style, written};
use crate::theme::{ColorTheme, Palette};

/// The phrase, drawn at one text direction, font and casing.
pub struct Phrase<'a> {
	/// `<phrase>/[<item data>/]`.
	pub item: &'a [String],
	pub direction: &'a str,
	/// `<typeface>/<weight>/<casing>`.
	pub fonts: &'a [String],
	pub label: &'a str,
	pub text: &'a str,
	pub layout: &'a Layout,
	pub index: &'a [Node],
	pub typeface: Typeface,
	pub weight: Weight,
	pub palettes: Vec<Palette>,
}

/// The extent of the text a label marks: from where the ink of its first
/// character starts to where the ink of its last one ends.
fn extent(phrase: &Phrase, name: &str) -> (f64, f64) {
	let glyphs = &phrase.layout.glyphs;
	assert_eq!(
		glyphs.len(),
		phrase.text.chars().count(),
		"`{}` is not one glyph per character",
		phrase.text
	);
	let first = match name {
		"whole" => 0,
		"domain" => {
			phrase
				.text
				.chars()
				.collect::<Vec<char>>()
				.iter()
				.rposition(|&character| character == '@')
				.unwrap_or_else(|| {
					panic!("`{}` has no `@` for a domain", phrase.text)
				})
				+ 1
		}
		other => panic!("unknown label extent `{other}`"),
	};
	let last = &glyphs[glyphs.len() - 1];
	(glyphs[first].position, last.position + last.ink_width)
}

/// One label, placed with the text box at (0, 0).
struct Label {
	line: String,
	chip: (f64, f64, f64),
	label: String,
	index: Vec<Node>,
}

pub fn generate(
	settings: &'static LabeledSettings,
	phrase: &Phrase,
	background: &Input,
) -> Vec<Document> {
	let gap = settings.gap;
	let text_font = Font::load(
		Typeface::named(&settings.typeface),
		Weight::named(&settings.weight),
	);
	let labels: Vec<Label> = settings
		.labels
		.iter()
		.map(|label| {
			let (start, end) = extent(phrase, &label.extent);
			let (edge, out) = match label.side.as_str() {
				"bottom" => (LINE_HEIGHT, 1.0),
				"top" => (0.0, -1.0),
				other => panic!("unknown label side `{other}`"),
			};
			let across = edge + out * gap;
			let middle = (start + end) / 2.0;
			let reach = edge + out * 2.0 * gap;
			let layout = text_font.layout(&label.text);
			// The chip is drawn at its text-line size (32 tall), then scaled.
			let scale = settings.scale;
			let width = (layout.width + 2.0 * settings.padding) * scale;
			let chip_height = LINE_HEIGHT * scale;
			let top = if out > 0.0 {
				reach + gap
			} else {
				reach - gap - chip_height
			};
			let point = |x: f64, y: f64| format!("{} {}", number(x), number(y));
			Label {
				line: format!(
					"M {} L {} M {} L {} M {} L {} M {} L {}",
					point(start, edge),
					point(start, across),
					point(start, across),
					point(end, across),
					point(end, edge),
					point(end, across),
					point(middle, across),
					point(middle, reach),
				),
				chip: (middle - width / 2.0, top, width),
				label: label.text.to_lowercase(),
				index: written(&text_font, &layout, &label.text, &label.text),
			}
		})
		.collect();

	// The canvas: the text box, the lines and the chips, with the strokes.
	let half = settings.line.width.max(settings.border_width) / 2.0;
	let mut left = 0.0_f64;
	let mut right = phrase.layout.width;
	let mut up = 0.0_f64;
	let mut down = LINE_HEIGHT;
	for label in &labels {
		let (x, y, width) = label.chip;
		left = left.min(x - half);
		right = right.max(x + width + half);
		up = up.min(y - half);
		down = down.max(y + LINE_HEIGHT * settings.scale + half);
	}
	let (dx, dy) = (-left, -up);
	let (width, height) = (right - left, down - up);
	let translate = |x: f64, y: f64| {
		format!("translate({} {})", number(x + dx), number(y + dy))
	};
	let line_style = style(&[
		("fill", "none".to_string()),
		("stroke", Palette::named(&settings.line.palette).token()),
		("stroke-width", number(settings.line.width)),
		(
			"stroke-dasharray",
			settings
				.line
				.dasharray
				.iter()
				.map(|&value| number(value))
				.collect::<Vec<_>>()
				.join(" "),
		),
	]);
	let palette = Palette::named(&settings.palette);
	let mut result = Vec::new();
	for (corner_name, &radius) in &settings.radii {
		let corner = CornerTheme::named(corner_name);
		for &phrase_palette in &phrase.palettes {
			let phrase_style =
				layer_style(phrase.typeface, phrase.weight, phrase_palette);
			// The chip text's own style: the font trio, and its fill if it
			// differs.
			let mut text_style: Vec<(String, String)> = layer_style(
				Typeface::named(&settings.typeface),
				Weight::named(&settings.weight),
				palette,
			)
			.into_iter()
			.filter(|(key, value)| {
				key.starts_with("font-")
					|| (key == "fill"
						&& !phrase_style
							.contains(&(key.clone(), value.clone())))
			})
			.collect();
			let font_differs = text_style.iter().any(|property| {
				property.0.starts_with("font-")
					&& !phrase_style.contains(property)
			});
			if !font_differs {
				text_style.retain(|(key, _)| !key.starts_with("font-"));
			}
			// No fill opacity: no fill (the chip is not in an active
			// state).
			let mut chip_style = Vec::new();
			match settings.fill_opacity {
				None => {
					chip_style.push(("fill".to_string(), "none".to_string()))
				}
				Some(opacity) => {
					if palette != phrase_palette {
						chip_style.push(("fill".to_string(), palette.token()));
					}
					chip_style
						.push(("fill-opacity".to_string(), number(opacity)));
				}
			}
			chip_style.push(("stroke".to_string(), palette.token()));
			if settings.border_opacity != 1.0 {
				chip_style.push((
					"stroke-opacity".to_string(),
					number(settings.border_opacity),
				));
			}
			chip_style.push((
				"stroke-width".to_string(),
				number(settings.border_width),
			));

			let mut index = vec![
				Node::new("g")
					.attribute("transform", translate(0.0, 0.0))
					.attribute("inkscape:label", phrase.label)
					.children(phrase.index.to_vec()),
			];
			let mut template = vec![
				Node::new("g")
					.attribute("transform", translate(0.0, 0.0))
					.attribute("inkscape:label", phrase.label)
					.children(guides(phrase.layout.width)),
			];
			for label in &labels {
				let (x, y, chip_width) = label.chip;
				let scale = settings.scale;
				let scaled = |x: f64, y: f64| {
					format!("{} scale({})", translate(x, y), number(scale))
				};
				let mut text = Node::new("g").attribute(
					"transform",
					scaled(x + settings.padding * scale, y),
				);
				if !text_style.is_empty() {
					text = text.attribute("style", style(&text_style));
				}
				index.push(
					Node::new("g")
						.attribute(
							"inkscape:label",
							format!("{}-label", label.label),
						)
						.children([
							Node::new("path")
								.attribute("d", shift(&label.line, dx, dy))
								.attribute("style", line_style.clone())
								.attribute("inkscape:label", "line"),
							Node::new("rect")
								.attribute("x", number(x + dx))
								.attribute("y", number(y + dy))
								.attribute("width", number(chip_width))
								.attribute(
									"height",
									number(LINE_HEIGHT * scale),
								)
								.attribute("rx", number(radius * scale))
								.attribute("ry", number(radius * scale))
								.attribute("style", style(&chip_style))
								.attribute("inkscape:label", "chip"),
							text.attribute("inkscape:label", "text")
								.children(label.index.clone()),
						]),
				);
				// The chip guides, at the text-line size, scaled; the
				// stroke stays 0.05 on screen.
				template.push(
					Node::new("g")
						.attribute("transform", scaled(x, y))
						.attribute(
							"style",
							style(&[("stroke-width", number(0.05 / scale))]),
						)
						.attribute(
							"inkscape:label",
							format!("{}-label", label.label),
						)
						.children(guides(chip_width / scale)),
				);
			}
			template.push(
				Node::new("rect")
					.attribute("x", "0")
					.attribute("y", "0")
					.attribute("width", number(width))
					.attribute("height", number(height))
					.attribute("rx", "0")
					.attribute("ry", "0")
					.attribute("inkscape:label", "border"),
			);
			let layers = Layers {
				named_view: background.named_view.clone(),
				width,
				height,
				index_style: phrase_style,
				index,
				guide_stroke_width: "0.05".to_string(),
				template,
			};
			for theme in ColorTheme::list(&settings.color_themes) {
				let mut folder = phrase.item.to_vec();
				folder.push(settings.folder.clone());
				folder.push(phrase.direction.to_string());
				folder.extend(phrase.fonts.iter().cloned());
				folder.extend(
					[corner.folder(), theme.folder(), phrase_palette.folder()]
						.map(String::from),
				);
				result.extend(documents(
					&folder,
					theme,
					&layers,
					&settings.exports,
				));
				for (background_corner, canvas) in
					compositions(&settings.backgrounds, Some(corner), theme)
				{
					let on_background = compose(
						&layers,
						&settings.folder,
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

/// Moves every `x y` point of a path written with `M`/`L` by (dx, dy).
fn shift(path: &str, dx: f64, dy: f64) -> String {
	let mut parts = Vec::new();
	let mut numbers = Vec::new();
	for part in path.split(' ') {
		match part.parse::<f64>() {
			Ok(value) => {
				numbers.push(value);
				if numbers.len() == 2 {
					parts.push(number(numbers[0] + dx));
					parts.push(number(numbers[1] + dy));
					numbers.clear();
				}
			}
			Err(_) => parts.push(part.to_string()),
		}
	}
	parts.join(" ")
}
