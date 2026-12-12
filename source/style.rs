//! Color styles and their palettes, as configured (`config.rs`).
//!
//! Trees are built with palette tokens such as `{foreground}`. Writing a
//! file resolves them to the color style's hex value (`inkscape.svg`), to
//! `rgb(…)` (`index.svg`), or, for a light/dark color style (`inherit`), to
//! CSS that follows the system preference.

use crate::config;
use crate::node::Node;

/// A configured color style (its position in `colorStyles`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColorStyle(usize);

impl ColorStyle {
	pub fn named(name: &str) -> ColorStyle {
		ColorStyle(
			config::get()
				.color_styles
				.iter()
				.position(|style| style.name == name)
				.unwrap_or_else(|| panic!("unknown color style `{name}`")),
		)
	}

	pub fn list(names: &[String]) -> Vec<ColorStyle> {
		names.iter().map(|name| ColorStyle::named(name)).collect()
	}

	/// The color styles with colors of their own (not light/dark pairs):
	/// the ones an input can be drawn in.
	pub fn drawable() -> Vec<ColorStyle> {
		(0..config::get().color_styles.len())
			.map(ColorStyle)
			.filter(|style| !style.follows_system())
			.collect()
	}

	pub fn folder(self) -> &'static str {
		&config::get().color_styles[self.0].name
	}

	/// A light/dark color style (`inherit`): it has no colors of its own, so
	/// it gets no `inkscape.svg` and no PNGs.
	pub fn follows_system(self) -> bool {
		config::get().color_styles[self.0].light.is_some()
	}

	/// The color style shown in light mode (the default), or itself.
	pub fn light(self) -> ColorStyle {
		match &config::get().color_styles[self.0].light {
			Some(name) => ColorStyle::named(name),
			None => self,
		}
	}

	/// The color style shown in dark mode, or itself.
	pub fn dark(self) -> ColorStyle {
		match &config::get().color_styles[self.0].dark {
			Some(name) => ColorStyle::named(name),
			None => self,
		}
	}

	/// The hex value of a palette in this color style (a light/dark color
	/// style gives its dark style's).
	pub fn hex(self, palette: Palette) -> &'static str {
		let style = &config::get().color_styles[self.dark().0];
		style.colors.get(palette.folder()).unwrap_or_else(|| {
			panic!(
				"the color style `{}` has no `{}`",
				style.name,
				palette.folder()
			)
		})
	}
}

/// A configured palette (its position in `palettes`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette(usize);

impl Palette {
	pub fn all() -> Vec<Palette> {
		(0..config::get().palettes.len()).map(Palette).collect()
	}

	pub fn named(name: &str) -> Palette {
		Palette(
			config::get()
				.palettes
				.iter()
				.position(|palette| palette == name)
				.unwrap_or_else(|| panic!("unknown palette `{name}`")),
		)
	}

	pub fn list(names: &[String]) -> Vec<Palette> {
		names.iter().map(|name| Palette::named(name)).collect()
	}

	pub fn folder(self) -> &'static str {
		&config::get().palettes[self.0]
	}

	/// The token used inside trees, e.g. `{foreground}`.
	pub fn token(self) -> String {
		format!("{{{}}}", self.folder())
	}

	pub fn from_token(value: &str) -> Option<Palette> {
		Palette::all()
			.into_iter()
			.find(|palette| palette.token() == value)
	}
}

/// The guide color of every template. It is not a palette.
pub fn guide() -> &'static str {
	&config::get().guide
}

/// Replaces every palette token in the tree with this color style's hex value.
pub fn resolve(tree: &Node, style: ColorStyle) -> Node {
	let mut tree = tree.clone();
	tree.map_values(&|value| {
		let mut value = value.to_string();
		for palette in Palette::all() {
			value = value.replace(&palette.token(), style.hex(palette));
		}
		value
	});
	tree
}

/// `#rrggbb` → `rgb(r g b)`.
pub fn rgb(hex: &str) -> Option<String> {
	let digits = hex.strip_prefix('#')?;
	if digits.len() != 6 {
		return None;
	}
	let channel =
		|index: usize| u8::from_str_radix(&digits[index..index + 2], 16).ok();
	Some(format!(
		"rgb({} {} {})",
		channel(0)?,
		channel(2)?,
		channel(4)?
	))
}
