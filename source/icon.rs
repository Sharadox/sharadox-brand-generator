//! The icon: alone, and added to the background, as configured (`icon` in
//! `config.rs`).
//!
//! Generated folders, for every configured corner theme and color theme:
//! - `icon/<corner theme>/<color theme>/<palette>` (Sharadox: `brand`);
//! - `…/add/background/[<ratio>/]<corner theme>/<same color
//!   theme>/<background palette>`, on the configured background corner
//!   themes (Sharadox: `square` → square; `rounded` → square, rounded;
//!   `circle` → square, circle) and canvases (Sharadox: `inherit` is not made
//!   on 16x9 and 9x16).
//!
//! The input is `input/icon/<sharp corner theme>/<color
//! theme>/<palette>/add/template/inkscape.svg`, drawn in any color theme.

use crate::background::composition_folder;
use crate::compose::{compose, compositions};
use crate::config;
use crate::corner::CornerTheme;
use crate::input::Input;
use crate::skeleton::{Document, Layers, documents};
use crate::theme::{ColorTheme, Palette};

/// `icon` is the icon input and `background` the background input; see
/// `compose.rs` for how they are added together.
pub fn generate(icon: &Input, background: &Input) -> Vec<Document> {
	let settings = &config::get().icon;
	let palette = Palette::named(&settings.palette);
	let mut result = Vec::new();
	for corner in CornerTheme::list(&settings.corner_themes) {
		// The input is drawn sharp; the other corner themes round it.
		let mut cornered = icon.clone();
		cornered.index = corner.artwork(&icon.index);
		cornered.template = corner.guides(&icon.template);
		let icon = &cornered;
		for theme in ColorTheme::list(&settings.color_themes) {
			let folder: Vec<String> =
				["icon", corner.folder(), theme.folder(), palette.folder()]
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
			result.extend(documents(&folder, theme, &alone, &settings.exports));

			for (background_corner, canvas) in
				compositions(&settings.backgrounds, Some(corner), theme, None)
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
						theme,
					),
					theme,
					&on_background,
					&settings.exports,
				));
			}
		}
	}
	result
}
