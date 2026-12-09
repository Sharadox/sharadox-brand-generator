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
//! dash is its own subpath (no `stroke-dasharray`), laid out so the line
//! always looks finished: an L-shaped dash on each corner (mitered), a
//! T-shaped one where the middle branch leaves, a full dash at each end
//! touching the text or a chip, and evenly spaced dashes between them (gaps
//! as close to the configured one as fits).
//!
//! The chip text and corners are drawn as a text line (32 tall), then
//! scaled by `scale` (Sharadox: 0.75, as a 32×32 view box shown at 24×24);
//! the padding on the left and right, the border width and the line stay at
//! their size. The chip is filled with the label palette at the configured
//! fill opacity (none: no fill) and bordered with it at the configured
//! border opacity.
//!
//! A label can have a QR code (`qr`, a template with `{whole}` and
//! `{domain}`; Sharadox: `https://{domain}` over "Website",
//! `mailto:{whole}` under "Email"): a square box in the label palette, past
//! the chip (by `qr.gap`), with a tip pointing at the chip, holding the
//! code's dark modules in the code palette (Sharadox: the background color)
//! with a quiet zone. Every code uses the same QR version (the largest one
//! needed), so the boxes match. The box corners use the configured radius of
//! the corner theme.
//!
//! The `index` layer takes the phrase's style: the phrase in a group labeled
//! with it, then one group per label (`<label>-label`: `line`, `chip`,
//! `text`). The guides: the phrase's, each chip's (as a text line), then the
//! border of the whole, which includes the line and border strokes.

use crate::background::composition_folder;
use crate::compose::{compose, compositions};
use crate::config::{LabeledSettings, QrSettings};
use crate::corner::CornerTheme;
use crate::font::{Font, LINE_HEIGHT, Layout, Typeface, Weight};
use crate::input::Input;
use crate::node::{Node, number, style};
use crate::skeleton::{Document, Layers, documents};
use crate::text::{guides, layer_style, written};
use crate::theme::{ColorTheme, Palette};
use qrcode::{Color, EcLevel, QrCode};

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
	qr: Option<Qr>,
}

/// A QR code box: a square in the label palette with a tip pointing at the
/// chip, and the code's dark modules in the code palette.
struct Qr {
	/// x, y and side of the box.
	square: (f64, f64, f64),
	/// The tip polygon (its base runs into the box, so no seam shows).
	tip: Vec<(f64, f64)>,
	/// The dark modules, as horizontal runs: x, y, width (one module tall).
	runs: Vec<(f64, f64, f64)>,
	module: f64,
}

/// The text after the last `@` (a domain).
fn domain(text: &str) -> &str {
	text.rsplit_once('@').map_or(text, |(_, domain)| domain)
}

fn error_correction(name: &str) -> EcLevel {
	match name {
		"L" => EcLevel::L,
		"M" => EcLevel::M,
		"Q" => EcLevel::Q,
		"H" => EcLevel::H,
		other => panic!("unknown QR error correction `{other}`"),
	}
}

pub fn generate(
	settings: &'static LabeledSettings,
	phrase: &Phrase,
	background: &Input,
) -> Vec<Document> {
	let gap = settings.gap;
	// The QR codes: their contents, all at the same version (the largest
	// any of them needs), so every box has the same size.
	let contents: Vec<Option<String>> = settings
		.labels
		.iter()
		.map(|label| {
			label.qr.as_ref().map(|template| {
				template
					.replace("{whole}", phrase.text)
					.replace("{domain}", domain(phrase.text))
			})
		})
		.collect();
	let qr_settings = settings.qr.as_ref();
	let level = qr_settings
		.map(|qr| error_correction(&qr.error_correction))
		.unwrap_or(EcLevel::M);
	let version = contents
		.iter()
		.flatten()
		.map(|content| {
			QrCode::with_error_correction_level(content, level)
				.expect("the QR content does not fit a QR code")
				.version()
		})
		.max_by_key(|version| version.width());
	let text_font = Font::load(
		Typeface::named(&settings.typeface),
		Weight::named(&settings.weight),
	);
	let labels: Vec<Label> = settings
		.labels
		.iter()
		.zip(&contents)
		.map(|(label, content)| {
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
			let width = layout.width * scale + 2.0 * settings.padding;
			let chip_height = LINE_HEIGHT * scale;
			let top = if out > 0.0 {
				reach + gap
			} else {
				reach - gap - chip_height
			};
			let (dash, half) = (settings.line.dash, settings.line.dash / 2.0);
			let target = settings.line.gap;
			// The dashes at the nodes: an L at each corner, a T at the
			// middle; then the evenly spaced dashes of each straight run.
			let mut lines = vec![
				vec![
					(start, across - out * half),
					(start, across),
					(start + half, across),
				],
				vec![
					(end, across - out * half),
					(end, across),
					(end - half, across),
				],
				vec![(middle - half, across), (middle + half, across)],
				vec![(middle, across), (middle, across + out * half)],
			];
			use End::{Flush, Shared};
			for (from, to, first, last) in [
				((start, edge), (start, across), Flush, Shared),
				((end, edge), (end, across), Flush, Shared),
				((start, across), (middle, across), Shared, Shared),
				((middle, across), (end, across), Shared, Shared),
				((middle, across), (middle, reach), Shared, Flush),
			] {
				lines.extend(dashes(from, to, first, last, dash, target));
			}
			let line = lines
				.iter()
				.map(|points| {
					points
						.iter()
						.enumerate()
						.map(|(index, &(x, y))| {
							let command = if index == 0 { "M" } else { "L" };
							format!("{command} {} {}", number(x), number(y))
						})
						.collect::<Vec<_>>()
						.join(" ")
				})
				.collect::<Vec<_>>()
				.join(" ");
			let qr = content.as_ref().map(|content| {
				let settings = qr_settings.expect("a label QR needs `qr`");
				let code = QrCode::with_version(
					content,
					version.expect("a QR version"),
					level,
				)
				.expect("the QR content does not fit the QR version");
				let modules = code.width();
				let (module, quiet) = (settings.module, settings.quiet_zone);
				let side = (modules as f64 + 2.0 * quiet) * module;
				let (tip_width, tip_height) =
					(settings.tip.width, settings.tip.height);
				let chip_edge = if out > 0.0 { top + chip_height } else { top };
				let apex = chip_edge + out * settings.gap;
				let base = apex + out * tip_height;
				let box_y = if out > 0.0 { base } else { base - side };
				let colors = code.to_colors();
				let mut runs = Vec::new();
				for row in 0..modules {
					let mut column = 0;
					while column < modules {
						if colors[row * modules + column] == Color::Dark {
							let first = column;
							while column < modules
								&& colors[row * modules + column] == Color::Dark
							{
								column += 1;
							}
							runs.push((
								middle - side / 2.0
									+ (quiet + first as f64) * module,
								box_y + (quiet + row as f64) * module,
								(column - first) as f64 * module,
							));
						} else {
							column += 1;
						}
					}
				}
				Qr {
					square: (middle - side / 2.0, box_y, side),
					tip: vec![
						(middle - tip_width / 2.0, base + out),
						(middle - tip_width / 2.0, base),
						(middle, apex),
						(middle + tip_width / 2.0, base),
						(middle + tip_width / 2.0, base + out),
					],
					runs,
					module,
				}
			});
			Label {
				line,
				chip: (middle - width / 2.0, top, width),
				label: label.text.to_lowercase(),
				index: written(&text_font, &layout, &label.text, &label.text),
				qr,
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
		if let Some(qr) = &label.qr {
			let (x, y, side) = qr.square;
			left = left.min(x);
			right = right.max(x + side);
			up = up.min(y);
			down = down.max(y + side);
		}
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
				let mut text = Node::new("g")
					.attribute("transform", scaled(x + settings.padding, y));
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
						])
						.children(label.qr.as_ref().map(|qr| {
							qr_node(
								qr,
								corner_name,
								qr_settings,
								phrase_palette,
								dx,
								dy,
							)
						})),
				);
				if let Some(qr) = &label.qr {
					let (x, y, side) = qr.square;
					template.push(
						Node::new("rect")
							.attribute("x", number(x + dx))
							.attribute("y", number(y + dy))
							.attribute("width", number(side))
							.attribute("height", number(side))
							.attribute("rx", "0")
							.attribute("ry", "0")
							.attribute(
								"inkscape:label",
								format!("{}-qr", label.label),
							),
					);
				}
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

/// A QR code box: the square (rounded by the corner theme's configured
/// radius), the tip, then the code.
fn qr_node(
	qr: &Qr,
	corner: &str,
	settings: Option<&'static QrSettings>,
	phrase_palette: Palette,
	dx: f64,
	dy: f64,
) -> Node {
	let settings = settings.expect("a label QR needs `qr`");
	let radius = settings.radii.get(corner).copied().unwrap_or(0.0);
	let (x, y, side) = qr.square;
	let point =
		|(x, y): (f64, f64)| format!("{} {}", number(x + dx), number(y + dy));
	let tip = qr
		.tip
		.iter()
		.enumerate()
		.map(|(index, &position)| {
			format!(
				"{} {}",
				if index == 0 { "M" } else { "L" },
				point(position)
			)
		})
		.collect::<Vec<_>>()
		.join(" ")
		+ " Z";
	let code = qr
		.runs
		.iter()
		.map(|&(x, y, width)| {
			format!(
				"M {} H {} V {} H {} Z",
				point((x, y)),
				number(x + width + dx),
				number(y + qr.module + dy),
				number(x + dx),
			)
		})
		.collect::<Vec<_>>()
		.join(" ");
	// The box takes the layer fill unless its palette differs.
	let palette = Palette::named(&settings.palette);
	let mut group = Node::new("g");
	if palette != phrase_palette {
		group = group.attribute("style", style(&[("fill", palette.token())]));
	}
	group.attribute("inkscape:label", "qr").children([
		Node::new("rect")
			.attribute("x", number(x + dx))
			.attribute("y", number(y + dy))
			.attribute("width", number(side))
			.attribute("height", number(side))
			.attribute("rx", number(radius))
			.attribute("ry", number(radius))
			.attribute("inkscape:label", "box"),
		Node::new("path")
			.attribute("d", tip)
			.attribute("inkscape:label", "tip"),
		Node::new("path")
			.attribute("d", code)
			.attribute(
				"style",
				style(&[(
					"fill",
					Palette::named(&settings.code_palette).token(),
				)]),
			)
			.attribute("inkscape:label", "code"),
	])
}

/// How a straight run of the line ends: with a full dash of its own
/// (`Flush`, at the text or a chip), or at a node (a corner or the middle)
/// whose dash covers half a dash of the run.
#[derive(Clone, Copy)]
enum End {
	Flush,
	Shared,
}

/// The dashes of a straight run between its end dashes, spaced evenly: as
/// many as fit with gaps closest to `target`.
fn dashes(
	from: (f64, f64),
	to: (f64, f64),
	first: End,
	last: End,
	dash: f64,
	target: f64,
) -> Vec<Vec<(f64, f64)>> {
	let length = ((to.0 - from.0).powi(2) + (to.1 - from.1).powi(2)).sqrt();
	let at = |distance: f64| {
		let ratio = distance / length;
		(
			from.0 + (to.0 - from.0) * ratio,
			from.1 + (to.1 - from.1) * ratio,
		)
	};
	let taken = |end: End| match end {
		End::Flush => dash,
		End::Shared => dash / 2.0,
	};
	let mut result = Vec::new();
	if let End::Flush = first {
		result.push(vec![at(0.0), at(dash)]);
	}
	if let End::Flush = last {
		result.push(vec![at(length - dash), at(length)]);
	}
	let free = length - taken(first) - taken(last);
	let count = ((free - target) / (dash + target)).round().max(0.0);
	let gap = (free - count * dash) / (count + 1.0);
	let mut distance = taken(first);
	for _ in 0..count as usize {
		distance += gap;
		result.push(vec![at(distance), at(distance + dash)]);
		distance += dash;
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
