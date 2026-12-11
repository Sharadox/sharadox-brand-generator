//! Corner themes, as configured (Sharadox: `square` radius 0, `rounded` 1,
//! `circle` 2).
//!
//! The input is drawn in the sharp corner theme (radius 0). Another corner
//! theme rounds:
//! - every **external** corner of the artwork paths (a corner whose inside is
//!   filled); internal corners (holes, notches) stay sharp. Each corner becomes
//!   an arc tangent to both edges (input arcs are kept; a corner next to one
//!   must be internal or smooth). When the arcs at both ends of an edge do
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

/// A circular arc edge (`A r r 0 large sweep x y`).
#[derive(Clone, Copy)]
struct Arc {
	radius: f64,
	large: u8,
	sweep: u8,
}

/// A closed subpath: its vertices and, for each vertex, the edge that
/// arrives at it from the previous vertex (`None`: a straight line).
struct Subpath {
	points: Vec<Point>,
	edges: Vec<Option<Arc>>,
}

impl Subpath {
	fn previous(&self, index: usize) -> usize {
		(index + self.points.len() - 1) % self.points.len()
	}

	fn next(&self, index: usize) -> usize {
		(index + 1) % self.points.len()
	}

	/// The center of the arc arriving at `index` (SVG arc rules, circular,
	/// not rotated).
	fn center(&self, index: usize, arc: Arc) -> Point {
		let from = self.points[self.previous(index)];
		let to = self.points[index];
		let (direction, length) = unit(from, to);
		let half = length / 2.0;
		let distance = (arc.radius * arc.radius - half * half).max(0.0).sqrt();
		let sign = if arc.large == arc.sweep { -1.0 } else { 1.0 };
		(
			(from.0 + to.0) / 2.0 - sign * distance * direction.1,
			(from.1 + to.1) / 2.0 + sign * distance * direction.0,
		)
	}

	/// Direction of travel along the arc arriving at `index`, at `point`.
	fn tangent(&self, index: usize, arc: Arc, point: Point) -> Point {
		let center = self.center(index, arc);
		let (radial, _) = unit(center, point);
		if arc.sweep == 1 {
			(-radial.1, radial.0)
		} else {
			(radial.1, -radial.0)
		}
	}

	/// Unit vector from vertex `index` back along its incoming edge.
	fn to_previous(&self, index: usize) -> Point {
		let point = self.points[index];
		match self.edges[index] {
			Some(arc) => {
				let (x, y) = self.tangent(index, arc, point);
				(-x, -y)
			}
			None => unit(point, self.points[self.previous(index)]).0,
		}
	}

	/// Unit vector from vertex `index` forward along its outgoing edge.
	fn to_next(&self, index: usize) -> Point {
		let point = self.points[index];
		let next = self.next(index);
		match self.edges[next] {
			Some(arc) => self.tangent(next, arc, point),
			None => unit(point, self.points[next]).0,
		}
	}

	/// The outline as a polygon, arcs flattened (for the fill test).
	fn flattened(&self) -> Vec<Point> {
		let mut result = Vec::new();
		for index in 0..self.points.len() {
			if let Some(arc) = self.edges[index] {
				let center = self.center(index, arc);
				let from = self.points[self.previous(index)];
				let to = self.points[index];
				let start = (from.1 - center.1).atan2(from.0 - center.0);
				let mut angle =
					(to.1 - center.1).atan2(to.0 - center.0) - start;
				let full = std::f64::consts::TAU;
				if arc.sweep == 1 {
					while angle <= 0.0 {
						angle += full;
					}
				} else {
					while angle >= 0.0 {
						angle -= full;
					}
				}
				const STEPS: usize = 64;
				for step in 1..STEPS {
					let at = start + angle * step as f64 / STEPS as f64;
					result.push((
						center.0 + arc.radius * at.cos(),
						center.1 + arc.radius * at.sin(),
					));
				}
			}
			result.push(self.points[index]);
		}
		result
	}
}

/// Reads `M x y L x y A r r 0 large sweep x y … Z` subpaths (absolute,
/// spaced: the project's form; arcs are circular and not rotated).
fn subpaths(d: &str) -> Vec<Subpath> {
	let tokens: Vec<&str> = d.split_whitespace().collect();
	let mut result: Vec<Subpath> = Vec::new();
	let mut index = 0;
	while index < tokens.len() {
		let coordinate = |at: usize| -> f64 {
			tokens
				.get(at)
				.and_then(|token| token.parse().ok())
				.unwrap_or_else(|| {
					panic!("cannot round the path `{d}`: bad number at {at}")
				})
		};
		let flag = |at: usize| -> u8 {
			match tokens.get(at) {
				Some(&"0") => 0,
				Some(&"1") => 1,
				_ => panic!("cannot round the path `{d}`: bad flag at {at}"),
			}
		};
		match tokens[index] {
			"M" => {
				result.push(Subpath {
					points: vec![(
						coordinate(index + 1),
						coordinate(index + 2),
					)],
					edges: vec![None],
				});
				index += 3;
			}
			"L" => {
				let subpath = result.last_mut().expect("a path starts with M");
				subpath
					.points
					.push((coordinate(index + 1), coordinate(index + 2)));
				subpath.edges.push(None);
				index += 3;
			}
			"A" => {
				let radius = coordinate(index + 1);
				if coordinate(index + 2) != radius
					|| coordinate(index + 3) != 0.0
				{
					panic!(
						"cannot round the path `{d}`: only circular, not \
						 rotated arcs are supported"
					);
				}
				let arc = Arc {
					radius,
					large: flag(index + 4),
					sweep: flag(index + 5),
				};
				let subpath = result.last_mut().expect("a path starts with M");
				subpath
					.points
					.push((coordinate(index + 6), coordinate(index + 7)));
				subpath.edges.push(Some(arc));
				index += 8;
			}
			"Z" => index += 1,
			other => panic!(
				"cannot round the path `{d}`: only M, L, A and Z are \
				 supported, found `{other}`"
			),
		}
	}
	for subpath in &mut result {
		if subpath.points.len() > 1
			&& subpath.points.first() == subpath.points.last()
		{
			// The last edge closes the subpath: it arrives at the first point.
			subpath.points.pop();
			subpath.edges[0] = subpath.edges.pop().flatten();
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

/// Rounds every external corner of a path of `M x y L x y A … Z` subpaths
/// (filled even-odd) by `radius` (see [`CornerTheme::artwork`]).
pub fn round(d: &str, radius: f64) -> String {
	if radius == 0.0 {
		return d.to_string();
	}
	rounded_path(d, radius)
}

fn rounded_path(d: &str, radius: f64) -> String {
	let subpaths = subpaths(d);
	let polygons: Vec<Vec<Point>> =
		subpaths.iter().map(Subpath::flattened).collect();
	let mut parts: Vec<String> = Vec::new();
	for subpath in &subpaths {
		let polygon = &subpath.points;
		let count = polygon.len();
		let corners: Vec<Corner> = (0..count)
			.map(|index| {
				let point = polygon[index];
				let to_previous = subpath.to_previous(index);
				let to_next = subpath.to_next(index);
				let bisector =
					(to_previous.0 + to_next.0, to_previous.1 + to_next.1);
				let cosine =
					to_previous.0 * to_next.0 + to_previous.1 * to_next.1;
				let angle = cosine.clamp(-1.0, 1.0).acos();
				let probe =
					(point.0 + bisector.0 * 1e-6, point.1 + bisector.1 * 1e-6);
				// A smooth joint (a line tangent to an arc) is no corner.
				let external = angle < std::f64::consts::PI - 1e-6
					&& filled(probe, &polygons);
				let arcs = subpath.edges[index].is_some()
					|| subpath.edges[subpath.next(index)].is_some();
				if external && arcs {
					panic!(
						"cannot round the path `{d}`: the external corner at \
						 {point:?} touches an arc"
					);
				}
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
		// fit on their shared edge (a line: corners next to arcs stay sharp).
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
				let to_previous = subpath.to_previous(index);
				let to_next = subpath.to_next(index);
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
		// The edge arriving at `to`: the input's arc, or a line.
		let edge = |index: usize, to: Point| match subpath.edges[index] {
			Some(input) => {
				let radius = number(input.radius);
				format!(
					"A {radius} {radius} 0 {} {} {}",
					input.large,
					input.sweep,
					xy(to)
				)
			}
			None => format!("L {}", xy(to)),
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
				None if index != 0 || subpath.edges[0].is_some() => {
					(polygon[index], None)
				}
				None => continue,
			};
			if xy(to) != xy(current) {
				parts.push(edge(index, to));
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
