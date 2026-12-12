//! A phrase with labels (Sharadox: the email address, with "Website" over
//! the domain and "Email" under the whole address), as configured
//! (`labeled` on a phrase in `config.rs`). It is drawn as one asset: the
//! labels have no assets or characters of their own.
//!
//! Generated folders, for every configured corner style (of the chips) and
//! color style:
//! - `<phrase>/[<item data>/]<text direction>/<typeface>/<weight>/<casing>/
//!   <color style>/<palette>/add/<labeled folder>/<corner style>/<same color
//!   style>/<label palette>` (Sharadox: `add/qr-code/…`), like any phrase
//!   added to an asset;
//! - `…/add/background/…`, on the configured backgrounds (a list per corner
//!   style, like the icon).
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
//! A label can be a QR code instead of text (`qr`, a template with
//! `{whole}` and `{domain}`; Sharadox: `https://{domain}` over "Website",
//! `mailto:{whole}` under "Email"): a square box styled like a chip
//! (`qr.display` plus `qr.padding` on each side, outlined, radius per corner
//! style), with the code inside it (drawn at `qr.code`, shown at
//! `qr.display`, in `qr.palette`). The code's dark modules are traced
//! into outlines (modules touching only at a corner stay apart), and their
//! outer corners are rounded by the corner style: a fraction of a module
//! (`qr.moduleRadii`; Sharadox: rounded ¼, like radius 1 on a 4-unit square;
//! circle ½, like radius 2: lone modules become dots). Every code uses the
//! same QR version (the largest one needed), so the codes match.
//!
//! The `index` layer takes the phrase's style: the phrase in a group labeled
//! with it, then one group per label (`<label>-label`: `line`, `chip`,
//! `text`). The guides: the phrase's, each chip's (as a text line), then the
//! border of the whole, which includes the line and border strokes.

use crate::background::composition_folder;
use crate::compose::{compose, compositions};
use crate::config::LabeledSettings;
use crate::corner::{CornerStyle, round};
use crate::font::{Font, LINE_HEIGHT, LINE_INSET, Layout, Typeface, Weight};
use crate::input::Input;
use crate::node::{Node, number, style};
use crate::skeleton::{Document, Layers, documents};
use crate::style::{ColorStyle, Palette};
use crate::text::{guides, layer_style, written};
use qrcode::{Color, EcLevel, QrCode, Version};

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

/// Half the widest stroke (lines and chip borders), which the canvas
/// includes.
fn half_stroke(settings: &LabeledSettings) -> f64 {
	settings.line.width.max(settings.border_width) / 2.0
}

/// One label, placed with the text box at (0, 0).
struct Label {
	line: String,
	/// x, y, width and height of the chip (or the QR box).
	chip: (f64, f64, f64, f64),
	label: String,
	/// The text, or the QR code.
	content: Content,
}

enum Content {
	Text(Vec<Node>),
	/// The code's outlines (x, y of the code square; module size).
	Qr {
		outlines: Vec<Vec<(f64, f64)>>,
		module: f64,
	},
}

/// The QR codes of the labels as assets of their own (`qr.assets`;
/// Sharadox: `<website|email>/qr-code/<code|box>/<corner style>/<color
/// style>/foreground`), for every labeled corner style: `code`, the code
/// alone, `qr.code` square, no quiet zone (the box or the place it is used
/// gives it); `box`, the code in its box, exactly as in the labels: the box
/// `qr.code` plus `qr.padding` on each side, and its border's half width
/// around it. The `index` layer takes the code's palette; the guides: the
/// box, the code, then the border. On the configured backgrounds, like the
/// icon.
pub fn codes(
	settings: &'static LabeledSettings,
	text: &str,
	background: &Input,
) -> Vec<Document> {
	let Some(qr) = settings.qr.as_ref() else {
		return Vec::new();
	};
	let Some(assets) = qr.assets.as_ref() else {
		return Vec::new();
	};
	let (contents, level, version) = codes_of(settings, text);
	let palette = Palette::named(&qr.palette);
	let label_palette = Palette::named(&settings.palette);
	let mut box_style = Vec::new();
	match settings.fill_opacity {
		None => box_style.push(("fill".to_string(), "none".to_string())),
		Some(opacity) => {
			if label_palette != palette {
				box_style.push(("fill".to_string(), label_palette.token()));
			}
			box_style.push(("fill-opacity".to_string(), number(opacity)));
		}
	}
	box_style.push(("stroke".to_string(), label_palette.token()));
	if settings.border_opacity != 1.0 {
		box_style.push((
			"stroke-opacity".to_string(),
			number(settings.border_opacity),
		));
	}
	box_style.push(("stroke-width".to_string(), number(settings.border_width)));
	let guide = |x: f64, side: f64, radius: f64, name: &str| {
		Node::new("rect")
			.attribute("x", number(x))
			.attribute("y", number(x))
			.attribute("width", number(side))
			.attribute("height", number(side))
			.attribute("rx", number(radius))
			.attribute("ry", number(radius))
			.attribute("inkscape:label", name)
	};
	let mut result = Vec::new();
	for (label, content) in settings.labels.iter().zip(&contents) {
		let Some(content) = content else { continue };
		let name = label.text.to_lowercase();
		for corner_name in settings.radii.keys() {
			let corner = CornerStyle::named(corner_name);
			let fraction =
				qr.module_radii.get(corner_name).copied().unwrap_or(0.0);
			let box_radius =
				qr.box_radii.get(corner_name).copied().unwrap_or(0.0);
			for kind in &assets.kinds {
				// Where the box and the code start, and the canvas side.
				let (start, code_start, side) = match kind.as_str() {
					"code" => (0.0, 0.0, qr.code),
					"box" => {
						let half = settings.border_width / 2.0;
						(half, half + qr.padding, qr.size() + 2.0 * half)
					}
					other => panic!("unknown QR asset kind `{other}`"),
				};
				let (outlines, module) = trace(
					content,
					version.expect("a QR version"),
					level,
					qr.code,
					(code_start, code_start),
				);
				let code = Node::new("path")
					.attribute(
						"d",
						code_path(&outlines, 0.0, 0.0, fraction * module),
					)
					.attribute("inkscape:label", "code");
				let code_guide = guide(code_start, qr.code, 0.0, "code");
				let (index, mut template) = if kind == "box" {
					(
						vec![
							guide(start, qr.size(), box_radius, "box")
								.attribute("style", style(&box_style)),
							code,
						],
						vec![
							guide(start, qr.size(), box_radius, "box"),
							code_guide,
						],
					)
				} else {
					(vec![code], vec![code_guide])
				};
				template.push(guide(0.0, side, 0.0, "border"));
				let layers = Layers {
					named_view: background.named_view.clone(),
					width: side,
					height: side,
					inset: (0.0, 0.0),
					index_style: vec![
						("fill".to_string(), palette.token()),
						("stroke".to_string(), "none".to_string()),
						("stroke-width".to_string(), "0".to_string()),
					],
					index,
					guide_stroke_width: "0.05".to_string(),
					template,
				};
				for style in ColorStyle::list(&assets.color_styles) {
					let folder: Vec<String> = [
						&name,
						assets.folder.as_str(),
						kind,
						corner.folder(),
						style.folder(),
						palette.folder(),
					]
					.map(String::from)
					.to_vec();
					result.extend(documents(
						&folder,
						style,
						&layers,
						&assets.exports,
					));
					for (background_corner, canvas) in compositions(
						&assets.backgrounds,
						Some(corner),
						style,
						None,
					) {
						let on_background = compose(
							&layers,
							&assets.folder,
							background,
							canvas,
							background_corner,
						);
						result.extend(documents(
							&composition_folder(
								&folder,
								canvas,
								background_corner,
								style,
							),
							style,
							&on_background,
							&assets.exports,
						));
					}
				}
			}
		}
	}
	result
}

/// The QR codes of the labels (none for a text label), their error
/// correction, and their version: all at the same one (the largest any of
/// them needs), so every code has the same size.
fn codes_of(
	settings: &LabeledSettings,
	text: &str,
) -> (Vec<Option<String>>, EcLevel, Option<Version>) {
	let contents: Vec<Option<String>> = settings
		.labels
		.iter()
		.map(|label| {
			label.qr.as_ref().map(|template| {
				template
					.replace("{whole}", text)
					.replace("{domain}", domain(text))
			})
		})
		.collect();
	let level = settings
		.qr
		.as_ref()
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
	(contents, level, version)
}

/// The outlines of a QR code `side` wide with its top left corner at
/// `origin`, and the size of a module.
fn trace(
	content: &str,
	version: Version,
	level: EcLevel,
	side: f64,
	origin: (f64, f64),
) -> (Vec<Vec<(f64, f64)>>, f64) {
	let code = QrCode::with_version(content, version, level)
		.expect("the QR content does not fit the QR version");
	let modules = code.width();
	let module = side / modules as f64;
	let dark: Vec<bool> = code
		.to_colors()
		.into_iter()
		.map(|color| color == Color::Dark)
		.collect();
	let outlines = outlines(&dark, modules)
		.into_iter()
		.map(|outline| {
			outline
				.into_iter()
				.map(|(column, row)| {
					(
						origin.0 + column as f64 * module,
						origin.1 + row as f64 * module,
					)
				})
				.collect()
		})
		.collect();
	(outlines, module)
}

/// The path of a traced code, moved by (`dx`, `dy`), its outer corners
/// rounded by `radius`.
fn code_path(
	outlines: &[Vec<(f64, f64)>],
	dx: f64,
	dy: f64,
	radius: f64,
) -> String {
	round(
		&outlines
			.iter()
			.map(|outline| {
				outline
					.iter()
					.enumerate()
					.map(|(index, &(x, y))| {
						format!(
							"{} {} {}",
							if index == 0 { "M" } else { "L" },
							number(x + dx),
							number(y + dy)
						)
					})
					.collect::<Vec<_>>()
					.join(" ")
					+ " Z"
			})
			.collect::<Vec<_>>()
			.join(" "),
		radius,
	)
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
	let (contents, level, version) = codes_of(settings, phrase.text);
	let qr_settings = settings.qr.as_ref();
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
			// The chip is drawn at its text-line size (32 tall), then scaled;
			// a QR label is a square box instead.
			let scale = settings.scale;
			let (width, chip_height) = match (content, qr_settings) {
				(Some(_), Some(qr)) => (qr.display_size(), qr.display_size()),
				_ => (
					layout.width * scale + 2.0 * settings.padding,
					LINE_HEIGHT * scale,
				),
			};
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
			let content = match content {
				None => Content::Text(written(
					&text_font,
					&layout,
					&label.text,
					&label.text,
				)),
				Some(content) => {
					let settings = qr_settings.expect("a label QR needs `qr`");
					let (outlines, module) = trace(
						content,
						version.expect("a QR version"),
						level,
						settings.display,
						(
							middle - settings.display / 2.0,
							top + settings.padding,
						),
					);
					Content::Qr { outlines, module }
				}
			};
			Label {
				line,
				chip: (middle - width / 2.0, top, width, chip_height),
				label: label.text.to_lowercase(),
				content,
			}
		})
		.collect();

	// The canvas: the text box, the lines and the chips, with the strokes.
	let half = settings.line.width.max(settings.border_width) / 2.0;
	let mut left = 0.0_f64;
	let mut right = phrase.layout.width;
	let mut up = 0.0_f64;
	let mut down = LINE_HEIGHT;
	// The spaced part: the text's middle parts, the lines and the chips.
	let mut spaced_up = LINE_INSET;
	let mut spaced_down = LINE_HEIGHT - LINE_INSET;
	for label in &labels {
		let (_, y, _, height) = label.chip;
		spaced_up = spaced_up.min(y - half_stroke(settings));
		spaced_down = spaced_down.max(y + height + half_stroke(settings));
	}
	for label in &labels {
		let (x, y, width, height) = label.chip;
		left = left.min(x - half);
		right = right.max(x + width + half);
		up = up.min(y - half);
		down = down.max(y + height + half);
	}
	let (dx, dy) = (-left, -up);
	let (width, height) = (right - left, down - up);
	let translate = |x: f64, y: f64| {
		format!("translate({} {})", number(x + dx), number(y + dy))
	};
	let mut line_style = vec![
		("fill", "none".to_string()),
		("stroke", Palette::named(&settings.line.palette).token()),
	];
	if let Some(opacity) = settings.line.opacity {
		line_style.push(("stroke-opacity", number(opacity)));
	}
	line_style.push(("stroke-width", number(settings.line.width)));
	let line_style = style(&line_style);
	let palette = Palette::named(&settings.palette);
	let mut result = Vec::new();
	for (corner_name, &radius) in &settings.radii {
		let corner = CornerStyle::named(corner_name);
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
				let (x, y, chip_width, chip_height) = label.chip;
				let scale = settings.scale;
				let scaled = |x: f64, y: f64| {
					format!("{} scale({})", translate(x, y), number(scale))
				};
				let line = Node::new("path")
					.attribute("d", shift(&label.line, dx, dy))
					.attribute("style", line_style.clone())
					.attribute("inkscape:label", "line");
				let chip = |radius: f64, name: &str| {
					Node::new("rect")
						.attribute("x", number(x + dx))
						.attribute("y", number(y + dy))
						.attribute("width", number(chip_width))
						.attribute("height", number(chip_height))
						.attribute("rx", number(radius))
						.attribute("ry", number(radius))
						.attribute("style", style(&chip_style))
						.attribute("inkscape:label", name)
				};
				let group = Node::new("g").attribute(
					"inkscape:label",
					format!("{}-label", label.label),
				);
				match &label.content {
					Content::Text(nodes) => {
						let mut text = Node::new("g").attribute(
							"transform",
							scaled(x + settings.padding, y),
						);
						if !text_style.is_empty() {
							text = text.attribute("style", style(&text_style));
						}
						index.push(
							group.children([
								line,
								chip(radius * scale, "chip"),
								text.attribute("inkscape:label", "text")
									.children(nodes.clone()),
							]),
						);
						// The chip guides, at the text-line size, scaled;
						// the stroke stays 0.05 on screen.
						template.push(
							Node::new("g")
								.attribute("transform", scaled(x, y))
								.attribute(
									"style",
									style(&[(
										"stroke-width",
										number(0.05 / scale),
									)]),
								)
								.attribute(
									"inkscape:label",
									format!("{}-label", label.label),
								)
								.children(guides(chip_width / scale)),
						);
					}
					Content::Qr { outlines, module } => {
						let qr = qr_settings.expect("a label QR needs `qr`");
						let fraction = qr
							.module_radii
							.get(corner_name)
							.copied()
							.unwrap_or(0.0);
						let code =
							code_path(outlines, dx, dy, fraction * module);
						let palette = Palette::named(&qr.palette);
						let mut code_node =
							Node::new("path").attribute("d", code);
						if palette != phrase_palette {
							code_node = code_node.attribute(
								"style",
								style(&[("fill", palette.token())]),
							);
						}
						let box_radius = qr
							.box_radii
							.get(corner_name)
							.copied()
							.unwrap_or(0.0);
						index.push(group.children([
							line,
							chip(box_radius, "box"),
							code_node.attribute("inkscape:label", "code"),
						]));
						let inset = qr.padding;
						template.push(
							Node::new("g")
								.attribute(
									"inkscape:label",
									format!("{}-label", label.label),
								)
								.children([
									Node::new("rect")
										.attribute("x", number(x + dx))
										.attribute("y", number(y + dy))
										.attribute("width", number(chip_width))
										.attribute(
											"height",
											number(chip_height),
										)
										.attribute("rx", number(box_radius))
										.attribute("ry", number(box_radius))
										.attribute("inkscape:label", "box"),
									Node::new("rect")
										.attribute("x", number(x + inset + dx))
										.attribute("y", number(y + inset + dy))
										.attribute("width", number(qr.display))
										.attribute("height", number(qr.display))
										.attribute("rx", "0")
										.attribute("ry", "0")
										.attribute("inkscape:label", "code"),
								]),
						);
					}
				}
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
				inset: (spaced_up - up, down - spaced_down),
				index_style: phrase_style,
				index,
				guide_stroke_width: "0.05".to_string(),
				template,
			};
			for style in ColorStyle::list(&settings.color_styles) {
				// The phrase's own path, then the labels added to it, with
				// their own axes (corner style, color style, palette).
				let mut folder = phrase.item.to_vec();
				folder.push(phrase.direction.to_string());
				folder.extend(phrase.fonts.iter().cloned());
				folder.extend(
					[
						style.folder(),
						phrase_palette.folder(),
						"add",
						&settings.folder,
						corner.folder(),
						style.folder(),
						palette.folder(),
					]
					.map(String::from),
				);
				result.extend(documents(
					&folder,
					style,
					&layers,
					&settings.exports,
				));
				for (background_corner, canvas) in compositions(
					&settings.backgrounds,
					Some(corner),
					style,
					None,
				) {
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
							style,
						),
						style,
						&on_background,
						&settings.exports,
					));
				}
			}
		}
	}
	result
}

/// The outlines of the dark modules of a `size`×`size` grid (row by row),
/// in module units, each a closed polygon without repeated or collinear
/// points. Outer edges run clockwise (y down) and holes the other way, so
/// the even-odd rule fills them right. Modules that touch only at a corner
/// stay apart: at such a point the outline turns toward its own module.
fn outlines(dark: &[bool], size: usize) -> Vec<Vec<(i64, i64)>> {
	let at = |column: i64, row: i64| {
		column >= 0
			&& row >= 0
			&& (column as usize) < size
			&& (row as usize) < size
			&& dark[row as usize * size + column as usize]
	};
	// Every module edge that is not shared with another dark module, as
	// (from, to), clockwise around its module.
	let mut edges: Vec<((i64, i64), (i64, i64))> = Vec::new();
	for row in 0..size as i64 {
		for column in 0..size as i64 {
			if !at(column, row) {
				continue;
			}
			let (x, y) = (column, row);
			if !at(column, row - 1) {
				edges.push(((x, y), (x + 1, y)));
			}
			if !at(column + 1, row) {
				edges.push(((x + 1, y), (x + 1, y + 1)));
			}
			if !at(column, row + 1) {
				edges.push(((x + 1, y + 1), (x, y + 1)));
			}
			if !at(column - 1, row) {
				edges.push(((x, y + 1), (x, y)));
			}
		}
	}
	let mut used = vec![false; edges.len()];
	let mut result = Vec::new();
	for first in 0..edges.len() {
		if used[first] {
			continue;
		}
		let mut points = vec![edges[first].0];
		let mut current = first;
		loop {
			used[current] = true;
			let (from, to) = edges[current];
			let direction = (to.0 - from.0, to.1 - from.1);
			// Turn right (toward the module) first, then straight, then left.
			let right = (-direction.1, direction.0);
			let left = (direction.1, -direction.0);
			let next = [right, direction, left].iter().find_map(|turn| {
				edges.iter().enumerate().position(|(index, &(start, end))| {
					!used[index]
						&& start == to
						&& (end.0 - start.0, end.1 - start.1) == *turn
				})
			});
			match next {
				Some(next) => {
					points.push(to);
					current = next;
				}
				None => break,
			}
		}
		// Drop points in the middle of a straight run.
		let count = points.len();
		let corners: Vec<(i64, i64)> = (0..count)
			.filter(|&index| {
				let previous = points[(index + count - 1) % count];
				let point = points[index];
				let next = points[(index + 1) % count];
				(point.0 - previous.0) * (next.1 - point.1)
					!= (point.1 - previous.1) * (next.0 - point.0)
			})
			.map(|index| points[index])
			.collect();
		result.push(corners);
	}
	result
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
