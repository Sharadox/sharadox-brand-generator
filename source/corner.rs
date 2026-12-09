//! Corner themes, as configured (Sharadox: `square` radius 0, `rounded` 1,
//! `circle` 2).
//!
//! The input is drawn in the sharp corner theme (radius 0). Another corner
//! theme rounds:
//! - every **external** corner of the artwork paths (a corner whose inside is
//!   filled); internal corners (holes, notches) stay sharp. Each corner becomes
//!   an arc tangent to both edges. When the arcs at both ends of an edge do
//!   not fit on it, both radii shrink by the same factor so they meet exactly;
//! - every guide `rect` (the shapes), except `border`, which delimits the
//!   canvas of the element, not its shape.

use crate::config;
use crate::node::{Node, number};

/// A configured corner theme (its position in `cornerThemes`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CornerTheme(usize);

impl CornerTheme {
	pub fn named(name: &str) -> CornerTheme {
		CornerTheme(
			config::get()
				.corner_themes
				.iter()
				.position(|corner| corner.name == name)
				.unwrap_or_else(|| panic!("unknown corner theme `{name}`")),
		)
	}

	pub fn list(names: &[String]) -> Vec<CornerTheme> {
		names.iter().map(|name| CornerTheme::named(name)).collect()
	}

	/// The sharp corner theme (radius 0): inputs are drawn in it.
	pub fn sharp() -> CornerTheme {
		CornerTheme(
			config::get()
				.corner_themes
				.iter()
				.position(|corner| corner.radius == 0.0)
				.expect("no corner theme has radius 0"),
		)
	}

	pub fn folder(self) -> &'static str {
		&config::get().corner_themes[self.0].name
	}

	pub fn radius(self) -> f64 {
		config::get().corner_themes[self.0].radius
	}

	fn is_sharp(self) -> bool {
		self.radius() == 0.0
	}

	/// The artwork (`index` layer children) in this corner theme.
	pub fn artwork(self, nodes: &[Node]) -> Vec<Node> {
		if self.is_sharp() {
			return nodes.to_vec();
		}
		nodes
			.iter()
			.map(|node| {
				let mut node = node.clone();
				for (key, value) in &mut node.attributes {
					if key == "d" {
						*value = rounded_path(value, self.radius());
					}
				}
				node.children = self.artwork(&node.children);
				node
			})
			.collect()
	}

	/// The guides (`template` children) in this corner theme.
	pub fn guides(self, nodes: &[Node]) -> Vec<Node> {
		self.shapes(nodes, self.radius())
	}

	/// Sets `rx`/`ry` of every `rect` except `border` (which delimits the
	/// element's canvas, not its shape) to `radius`.
	pub fn shapes(self, nodes: &[Node], radius: f64) -> Vec<Node> {
		if self.is_sharp() {
			return nodes.to_vec();
		}
		nodes
			.iter()
			.map(|node| {
				let mut node = node.clone();
				let border = node.attributes.iter().any(|(key, value)| {
					key == "inkscape:label" && value == "border"
				});
				if node.name == "rect" && !border {
					for (key, value) in &mut node.attributes {
						if key == "rx" || key == "ry" {
							*value = number(radius);
						}
					}
				}
				node.children = self.shapes(&node.children, radius);
				node
			})
			.collect()
	}
}

type Point = (f64, f64);

/// Reads `M x y L x y … Z` subpaths (absolute, spaced: the project's form).
fn polygons(d: &str) -> Vec<Vec<Point>> {
	let tokens: Vec<&str> = d.split_whitespace().collect();
	let mut result: Vec<Vec<Point>> = Vec::new();
	let mut index = 0;
	while index < tokens.len() {
		let coordinate = |at: usize| -> f64 {
			tokens[at].parse().unwrap_or_else(|_| {
				panic!("cannot round the path `{d}`: bad number at {at}")
			})
		};
		match tokens[index] {
			"M" => {
				result
					.push(vec![(coordinate(index + 1), coordinate(index + 2))]);
				index += 3;
			}
			"L" => {
				result
					.last_mut()
					.expect("a path starts with M")
					.push((coordinate(index + 1), coordinate(index + 2)));
				index += 3;
			}
			"Z" => index += 1,
			other => panic!(
				"cannot round the path `{d}`: only M, L and Z are supported, \
				 found `{other}`"
			),
		}
	}
	for polygon in &mut result {
		if polygon.len() > 1 && polygon.first() == polygon.last() {
			polygon.pop();
		}
	}
	result
}

/// Even-odd fill test, as the artwork uses `fill-rule: evenodd`.
fn filled(point: Point, polygons: &[Vec<Point>]) -> bool {
	let mut inside = false;
	for polygon in polygons {
		for index in 0..polygon.len() {
			let a = polygon[index];
			let b = polygon[(index + 1) % polygon.len()];
			if (a.1 > point.1) != (b.1 > point.1) {
				let x = a.0 + (point.1 - a.1) / (b.1 - a.1) * (b.0 - a.0);
				if point.0 < x {
					inside = !inside;
				}
			}
		}
	}
	inside
}

fn unit(from: Point, to: Point) -> (Point, f64) {
	let (x, y) = (to.0 - from.0, to.1 - from.1);
	let length = (x * x + y * y).sqrt();
	((x / length, y / length), length)
}

struct Corner {
	/// Tangent distance per unit of radius (`1 / tan(angle / 2)`), or `None`
	/// for a corner that stays sharp.
	factor: Option<f64>,
	/// Arc direction (SVG sweep flag).
	sweep: u8,
}

/// Rounds every external corner of a path of `M x y L x y … Z` polygons
/// (filled even-odd) by `radius` (see [`CornerTheme::artwork`]).
pub fn round(d: &str, radius: f64) -> String {
	if radius == 0.0 {
		return d.to_string();
	}
	rounded_path(d, radius)
}

fn rounded_path(d: &str, radius: f64) -> String {
	let polygons = polygons(d);
	let mut parts: Vec<String> = Vec::new();
	for polygon in &polygons {
		let count = polygon.len();
		let corners: Vec<Corner> = (0..count)
			.map(|index| {
				let point = polygon[index];
				let (to_previous, _) =
					unit(point, polygon[(index + count - 1) % count]);
				let (to_next, _) = unit(point, polygon[(index + 1) % count]);
				let bisector =
					(to_previous.0 + to_next.0, to_previous.1 + to_next.1);
				let cosine =
					to_previous.0 * to_next.0 + to_previous.1 * to_next.1;
				let angle = cosine.clamp(-1.0, 1.0).acos();
				let probe =
					(point.0 + bisector.0 * 1e-6, point.1 + bisector.1 * 1e-6);
				let external = angle < std::f64::consts::PI - 1e-9
					&& filled(probe, &polygons);
				// Incoming direction × outgoing direction: positive turns
				// clockwise on screen (y down).
				let cross =
					-to_previous.0 * to_next.1 + to_previous.1 * to_next.0;
				Corner {
					factor: external.then(|| 1.0 / (angle / 2.0).tan()),
					sweep: u8::from(cross > 0.0),
				}
			})
			.collect();
		// Shrink the radius of a corner when its arc and the next one do not
		// fit on their shared edge.
		let mut radii = vec![radius; count];
		for index in 0..count {
			let next = (index + 1) % count;
			let (_, length) = unit(polygon[index], polygon[next]);
			let needed = corners[index].factor.unwrap_or(0.0) * radius
				+ corners[next].factor.unwrap_or(0.0) * radius;
			if needed > length {
				let scale = length / needed;
				radii[index] = radii[index].min(radius * scale);
				radii[next] = radii[next].min(radius * scale);
			}
		}
		// Tangent points: where the arc leaves the incoming edge (`start`)
		// and joins the outgoing edge (`end`).
		let ends: Vec<Option<(Point, Point)>> = (0..count)
			.map(|index| {
				let factor = corners[index].factor?;
				let point = polygon[index];
				let distance = factor * radii[index];
				let (to_previous, _) =
					unit(point, polygon[(index + count - 1) % count]);
				let (to_next, _) = unit(point, polygon[(index + 1) % count]);
				Some((
					(
						point.0 + to_previous.0 * distance,
						point.1 + to_previous.1 * distance,
					),
					(
						point.0 + to_next.0 * distance,
						point.1 + to_next.1 * distance,
					),
				))
			})
			.collect();
		let xy =
			|point: Point| format!("{} {}", number(point.0), number(point.1));
		let arc = |index: usize, end: Point| {
			let radius = number(radii[index]);
			format!(
				"A {radius} {radius} 0 0 {} {}",
				corners[index].sweep,
				xy(end)
			)
		};
		// Lines are skipped when they would have no length (two arcs that
		// meet exactly).
		let mut current = match ends[0] {
			Some((_, end)) => end,
			None => polygon[0],
		};
		parts.push(format!("M {}", xy(current)));
		for index in (1..count).chain(std::iter::once(0)) {
			let (to, end) = match ends[index] {
				Some((start, end)) => (start, Some(end)),
				None if index != 0 => (polygon[index], None),
				None => continue,
			};
			if xy(to) != xy(current) {
				parts.push(format!("L {}", xy(to)));
			}
			current = to;
			if let Some(end) = end {
				parts.push(arc(index, end));
				current = end;
			}
		}
		parts.push("Z".to_string());
	}
	parts.join(" ")
}
