//! Backgrounds an asset can be placed on, and the placement math.
//!
//! The `padded` canvas is the asset plus the configured padding on every
//! side, unscaled. Vertically, both canvases use the asset's spaced part:
//! without its empty top and bottom (`Layers::inset`, a text line's outer
//! parts), so the padding and centering are measured to the letters. The ratio canvases (`1x1`, `16x9`, `9x16` by default) are
//! configured with their pixel size.
//!
//! A print canvas (`business-card`) is configured in millimeters, bleed
//! included, with a fixed asset width; the asset must stay inside its safe
//! area (bleed + safe margin from the edge).

use crate::config::{self, PrintCanvas};
use crate::node::number;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Canvas {
	Padded,
	/// A configured ratio canvas (its position in `canvases`).
	Ratio(usize),
}

/// The guides are drawn for a 32-unit base: on a ratio canvas their stroke
/// is scaled by the canvas's shorter side / 32 (1080 / 32 = 33.75).
const GUIDE_BASE: f64 = 32.0;

impl Canvas {
	/// `padded`, then every ratio canvas, in the configured order.
	pub fn all() -> Vec<Canvas> {
		std::iter::once(Canvas::Padded)
			.chain((0..config::get().canvases.len()).map(Canvas::Ratio))
			.collect()
	}

	/// The configuration name: `padded` or the ratio.
	pub fn name(self) -> &'static str {
		match self {
			Canvas::Padded => "padded",
			Canvas::Ratio(index) => &config::get().canvases[index].name,
		}
	}

	/// The ratio folder, empty for the padded canvas.
	pub fn folder(self) -> Option<&'static str> {
		match self {
			Canvas::Padded => None,
			Canvas::Ratio(_) => Some(self.name()),
		}
	}

	/// The print settings of a print canvas.
	pub fn print(self) -> Option<&'static PrintCanvas> {
		match self {
			Canvas::Padded => None,
			Canvas::Ratio(index) => {
				config::get().canvases[index].print.as_ref()
			}
		}
	}

	/// The canvas size for an asset of the given size.
	pub fn size(self, width: f64, height: f64) -> (f64, f64) {
		match self {
			Canvas::Padded => {
				let padding = config::get().padding;
				(width + 2.0 * padding, height + 2.0 * padding)
			}
			Canvas::Ratio(index) => {
				let canvas = &config::get().canvases[index];
				(canvas.width, canvas.height)
			}
		}
	}

	/// The asset transform: padded = `translate(padding padding)`; ratios =
	/// as large as possible without exceeding 50% of the canvas width or
	/// height, centered.
	pub fn transform(self, width: f64, height: f64) -> Transform {
		match self {
			Canvas::Padded => {
				let padding = config::get().padding;
				Transform {
					x: padding,
					y: padding,
					scale: 1.0,
				}
			}
			Canvas::Ratio(index) => {
				let settings = &config::get().canvases[index];
				let (canvas_width, canvas_height) = self.size(width, height);
				let scale = match settings.asset_width {
					Some(asset_width) => asset_width / width,
					None => (canvas_width / 2.0 / width)
						.min(canvas_height / 2.0 / height),
				};
				Transform {
					x: (canvas_width - width * scale) / 2.0,
					y: (canvas_height - height * scale) / 2.0,
					scale,
				}
			}
		}
	}

	/// The stroke width of the template guides drawn on this canvas.
	pub fn guide_stroke_width(self) -> String {
		match self {
			Canvas::Padded => "0.05".to_string(),
			Canvas::Ratio(_) => {
				let (width, height) = self.size(0.0, 0.0);
				format!(
					"calc(0.05 * {})",
					number(width.min(height) / GUIDE_BASE)
				)
			}
		}
	}
}

pub struct Transform {
	pub x: f64,
	pub y: f64,
	pub scale: f64,
}

impl Transform {
	pub fn scaled(&self) -> bool {
		self.scale != 1.0
	}

	pub fn text(&self) -> String {
		let translate =
			format!("translate({} {})", number(self.x), number(self.y));
		if self.scaled() {
			format!("{translate} scale({})", number(self.scale))
		} else {
			translate
		}
	}
}
