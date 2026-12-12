//! The icon: alone, and added to the background, as configured (`icon` in
//! `config.rs`).
//!
//! Generated folders, for every configured corner style and color style:
//! - `icon/<corner style>/<color style>/<palette>` (Sharadox: `brand`);
//! - `…/add/background/[<ratio>/]<corner style>/<same color
//!   style>/<background palette>`, on the configured background corner
//!   styles (Sharadox: `square` → square; `rounded` → square, rounded;
//!   `circle` → square, circle) and canvases (Sharadox: `inherit` is not made
//!   on 16x9 and 9x16).
//!
//! The input is `input/icon/<sharp corner style>/<color
//! style>/<palette>/add/template/inkscape.svg`, drawn in any color style.

use crate::background::composition_folder;
use crate::compose::{compose, compositions};
use crate::config;
use crate::corner::CornerStyle;
use crate::input::Input;
use crate::skeleton::{Document, Layers, documents};
use crate::style::{ColorStyle, Palette};

/// `icon` is the icon input and `background` the background input; see
/// `compose.rs` for how they are added together.
pub fn generate(icon: &Input, background: &Input) -> Vec<Document> {
	let settings = &config::get().icon;
	let palette = Palette::named(&settings.palette);
	let mut result = Vec::new();
	for corner in CornerStyle::list(&settings.corner_styles) {
		// The input is drawn sharp; the other corner styles round it.
		let mut cornered = icon.clone();
		cornered.index = corner.artwork(&icon.index);
		cornered.template = corner.guides(&icon.template);
		let icon = &cornered;
		for style in ColorStyle::list(&settings.color_styles) {
			let folder: Vec<String> =
				["icon", corner.folder(), style.folder(), palette.folder()]
					.map(String::from)
					.to_vec();

			// The icon alone: the input exactly as drawn.
			let alone = Layers {
				named_view: icon.named_view.clone(),
				width: icon.width,
				height: icon.height,
				inset: (0.0, 0.0),
				index_style: icon.index_style.clone(),
				index: icon.index.clone(),
				guide_stroke_width: "0.05".to_string(),
				template: icon.template.clone(),
			};
			result.extend(documents(&folder, style, &alone, &settings.exports));

			for (background_corner, canvas) in
				compositions(&settings.backgrounds, Some(corner), style, None)
			{
				let on_background = compose(
					&alone,
					"icon",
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
	result
}
