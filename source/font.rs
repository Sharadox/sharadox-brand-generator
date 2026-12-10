//! Typefaces, font weights and text casings, and the text layout: the
//! glyphs of a text shaped with the font's kerning (rustybuzz, the same
//! shaping Inkscape uses), with their outlines and exact ink extents.
//!
//! Typefaces and weights are configured (`config.rs`); Sharadox's are Geist
//! (`sans-serif`, the default) and Geist Mono (`monospace`). Font files are
//! read from the configured `fonts` folder (`FONTS` overrides it).

use crate::config;
use crate::node::number;
use rustybuzz::ttf_parser::Tag;
use rustybuzz::ttf_parser::{GlyphId, OutlineBuilder};
use rustybuzz::{Face, Feature, UnicodeBuffer};

/// Text size, baseline and line box height, in user units.
pub const FONT_SIZE: f64 = 22.0;
pub const BASELINE: f64 = 24.0;
pub const LINE_HEIGHT: f64 = 32.0;
/// A text line is 4 parts of 8: the top and bottom ones are (nearly) always
/// empty, the 2 middle ones hold the main part of the letters. Vertical
/// spacing (gaps above or below a text, background padding) is measured to
/// the middle ones, so the top and bottom parts are skipped.
pub const LINE_INSET: f64 = LINE_HEIGHT / 4.0;

/// A configured typeface (its position in `typefaces`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Typeface(usize);

impl Typeface {
	pub fn named(name: &str) -> Typeface {
		Typeface(
			config::get()
				.typefaces
				.iter()
				.position(|typeface| typeface.name == name)
				.unwrap_or_else(|| panic!("unknown typeface `{name}`")),
		)
	}

	pub fn list(names: &[String]) -> Vec<Typeface> {
		names.iter().map(|name| Typeface::named(name)).collect()
	}

	/// Every configured typeface.
	pub fn all() -> Vec<Typeface> {
		(0..config::get().typefaces.len()).map(Typeface).collect()
	}

	pub fn folder(self) -> &'static str {
		&config::get().typefaces[self.0].name
	}

	pub fn family(self) -> &'static str {
		&config::get().typefaces[self.0].family
	}
}

/// A configured font weight (its position in `weights`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Weight(usize);

impl Weight {
	pub fn named(name: &str) -> Weight {
		Weight(
			config::get()
				.weights
				.iter()
				.position(|weight| weight.name == name)
				.unwrap_or_else(|| panic!("unknown weight `{name}`")),
		)
	}

	pub fn list(names: &[String]) -> Vec<Weight> {
		names.iter().map(|name| Weight::named(name)).collect()
	}

	/// Every configured weight.
	pub fn all() -> Vec<Weight> {
		(0..config::get().weights.len()).map(Weight).collect()
	}

	pub fn folder(self) -> &'static str {
		&config::get().weights[self.0].name
	}

	pub fn value(self) -> String {
		config::get().weights[self.0].value.to_string()
	}
}

/// Text casings. They are not weights: `text` and `emphasis` here are the
/// casing names, independent of the font weight.
///
/// Inputs are written in title case without a full stop (`emphasis`), e.g.
/// `Technologies That Simplify the World`; every other casing is made from
/// it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Casing {
	Lowercase,
	Uppercase,
	/// Sentence case with a full stop: `Technologies that simplify the
	/// world.`
	Text,
	/// Title case without a full stop, the input as written.
	Emphasis,
}

impl Casing {
	pub fn named(name: &str) -> Casing {
		match name {
			"lowercase" => Casing::Lowercase,
			"uppercase" => Casing::Uppercase,
			"text" => Casing::Text,
			"emphasis" => Casing::Emphasis,
			_ => panic!("unknown casing `{name}`"),
		}
	}

	pub fn list(names: &[String]) -> Vec<Casing> {
		names.iter().map(|name| Casing::named(name)).collect()
	}

	pub fn folder(self) -> &'static str {
		match self {
			Casing::Lowercase => "lowercase",
			Casing::Uppercase => "uppercase",
			Casing::Text => "text",
			Casing::Emphasis => "emphasis",
		}
	}

	/// The input (title case, no full stop) in this casing.
	pub fn apply(self, value: &str) -> String {
		match self {
			Casing::Lowercase => value.to_lowercase(),
			Casing::Uppercase => value.to_uppercase(),
			Casing::Text => {
				let mut characters = value.chars();
				match characters.next() {
					Some(first) => {
						first.to_uppercase().collect::<String>()
							+ &characters.as_str().to_lowercase()
							+ "."
					}
					None => String::new(),
				}
			}
			Casing::Emphasis => value.to_string(),
		}
	}
}

/// One glyph of a laid-out text.
pub struct Glyph {
	pub character: char,
	/// The outline as an SVG path, moved so its ink starts at x = 0, with
	/// the baseline at y = 24.
	pub path: String,
	/// The left side bearing: how far the ink starts after the pen position.
	pub bearing: f64,
	pub ink_width: f64,
	/// Where the ink starts, from the ink start of the whole text.
	pub position: f64,
}

pub struct Layout {
	pub glyphs: Vec<Glyph>,
	pub width: f64,
}

pub struct Font {
	data: Vec<u8>,
}

impl Font {
	pub fn load(typeface: Typeface, weight: Weight) -> Font {
		let configuration = config::get();
		let folder = std::env::var("FONTS")
			.unwrap_or_else(|_| configuration.fonts.clone());
		let file = configuration.typefaces[typeface.0]
			.file
			.replace("{weight}", &configuration.weights[weight.0].file);
		let path = format!("{folder}/{file}");
		Font {
			data: std::fs::read(&path)
				.unwrap_or_else(|error| panic!("cannot read {path}: {error}")),
		}
	}

	/// Whether the font joins some of the text's characters into one glyph
	/// by default (a ligature, like `fi`), which `layout` turns off.
	pub fn joins(&self, text: &str) -> bool {
		let face = Face::from_slice(&self.data, 0).expect("bad font file");
		let mut buffer = UnicodeBuffer::new();
		buffer.push_str(text);
		rustybuzz::shape(&face, &[], buffer).len() != text.chars().count()
	}

	pub fn layout(&self, text: &str) -> Layout {
		let face = Face::from_slice(&self.data, 0).expect("bad font file");
		let scale = FONT_SIZE / f64::from(face.units_per_em());
		let mut buffer = UnicodeBuffer::new();
		buffer.push_str(text);
		// No ligatures: every text is built from its characters (one glyph
		// each, like `fi` in `Simplificam`).
		let features = ["liga", "clig", "dlig"].map(|tag| {
			Feature::new(
				Tag::from_bytes(tag.as_bytes().try_into().unwrap()),
				0,
				..,
			)
		});
		let shaped = rustybuzz::shape(&face, &features, buffer);
		let mut pen = 0.0;
		let mut glyphs = Vec::new();
		let mut start: Option<f64> = None;
		let mut end = 0.0;
		for (info, place) in
			shaped.glyph_infos().iter().zip(shaped.glyph_positions())
		{
			let character = text[info.cluster as usize..]
				.chars()
				.next()
				.expect("a glyph has a character");
			let mut outline = Outline::default();
			face.outline_glyph(GlyphId(info.glyph_id as u16), &mut outline);
			let origin = pen + f64::from(place.x_offset);
			pen += f64::from(place.x_advance);
			let Some((minimum, maximum)) = outline.extent() else {
				continue;
			};
			let ink_start = (origin + minimum) * scale;
			let text_start = *start.get_or_insert(ink_start);
			end = (origin + maximum) * scale;
			glyphs.push(Glyph {
				character,
				path: outline.path(minimum, scale),
				bearing: minimum * scale,
				ink_width: (maximum - minimum) * scale,
				position: ink_start - text_start,
			});
		}
		Layout {
			glyphs,
			width: end - start.unwrap_or(0.0),
		}
	}
}

type Point = (f64, f64);

#[derive(Default)]
struct Outline {
	/// Contours of segments: each segment is its points (2: line, 3:
	/// quadratic, 4: cubic), in font units with y up.
	contours: Vec<Vec<Vec<Point>>>,
	current: Point,
}

impl OutlineBuilder for Outline {
	fn move_to(&mut self, x: f32, y: f32) {
		self.current = (f64::from(x), f64::from(y));
		self.contours.push(Vec::new());
	}

	fn line_to(&mut self, x: f32, y: f32) {
		let point = (f64::from(x), f64::from(y));
		self.segment(vec![self.current, point]);
	}

	fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
		let point = (f64::from(x), f64::from(y));
		self.segment(vec![self.current, (f64::from(x1), f64::from(y1)), point]);
	}

	fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
		let point = (f64::from(x), f64::from(y));
		self.segment(vec![
			self.current,
			(f64::from(x1), f64::from(y1)),
			(f64::from(x2), f64::from(y2)),
			point,
		]);
	}

	fn close(&mut self) {}
}

impl Outline {
	fn segment(&mut self, points: Vec<Point>) {
		self.current = *points.last().unwrap();
		self.contours
			.last_mut()
			.expect("a contour starts with move_to")
			.push(points);
	}

	/// The exact horizontal ink extent: segment ends and curve extrema.
	fn extent(&self) -> Option<(f64, f64)> {
		let mut values: Vec<f64> = Vec::new();
		for segment in self.contours.iter().flatten() {
			let x: Vec<f64> = segment.iter().map(|point| point.0).collect();
			values.push(x[0]);
			values.push(*x.last().unwrap());
			for t in extrema(&x) {
				values.push(evaluate(&x, t));
			}
		}
		let minimum = values.iter().copied().reduce(f64::min)?;
		let maximum = values.iter().copied().reduce(f64::max)?;
		Some((minimum, maximum))
	}

	/// Absolute, spaced commands (`M`, `L`, `Q`, `C`, `Z`), in user units.
	fn path(&self, minimum: f64, scale: f64) -> String {
		let xy = |point: &Point| {
			format!(
				"{} {}",
				number((point.0 - minimum) * scale),
				number(BASELINE - point.1 * scale)
			)
		};
		let mut parts = Vec::new();
		for contour in &self.contours {
			let Some(first) = contour.first() else {
				continue;
			};
			parts.push(format!("M {}", xy(&first[0])));
			for segment in contour {
				let command = match segment.len() {
					2 => "L",
					3 => "Q",
					_ => "C",
				};
				let points: Vec<String> = segment[1..].iter().map(xy).collect();
				parts.push(format!("{command} {}", points.join(" ")));
			}
			parts.push("Z".to_string());
		}
		parts.join(" ")
	}
}

/// Parameters in (0, 1) where a quadratic or cubic Bézier coordinate has a
/// local extremum.
fn extrema(values: &[f64]) -> Vec<f64> {
	let inside = |t: f64| t > 0.0 && t < 1.0;
	match values.len() {
		3 => {
			let denominator = values[0] - 2.0 * values[1] + values[2];
			if denominator == 0.0 {
				return Vec::new();
			}
			let t = (values[0] - values[1]) / denominator;
			if inside(t) { vec![t] } else { Vec::new() }
		}
		4 => {
			// Derivative: a t² + b t + c.
			let (p0, p1, p2, p3) = (values[0], values[1], values[2], values[3]);
			let a = 3.0 * (-p0 + 3.0 * p1 - 3.0 * p2 + p3);
			let b = 6.0 * (p0 - 2.0 * p1 + p2);
			let c = 3.0 * (p1 - p0);
			let roots = if a.abs() < 1e-12 {
				if b.abs() < 1e-12 {
					Vec::new()
				} else {
					vec![-c / b]
				}
			} else {
				let discriminant = b * b - 4.0 * a * c;
				if discriminant < 0.0 {
					Vec::new()
				} else {
					let root = discriminant.sqrt();
					vec![(-b + root) / (2.0 * a), (-b - root) / (2.0 * a)]
				}
			};
			roots.into_iter().filter(|&t| inside(t)).collect()
		}
		_ => Vec::new(),
	}
}

fn evaluate(values: &[f64], t: f64) -> f64 {
	let u = 1.0 - t;
	match values.len() {
		2 => u * values[0] + t * values[1],
		3 => u * u * values[0] + 2.0 * u * t * values[1] + t * t * values[2],
		_ => {
			u * u * u * values[0]
				+ 3.0 * u * u * t * values[1]
				+ 3.0 * u * t * t * values[2]
				+ t * t * t * values[3]
		}
	}
}
