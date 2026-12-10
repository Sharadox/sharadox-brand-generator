//! The fixed `inkscape.svg` skeleton shared by every asset: root, editor
//! settings (read from the input), the `index` layer (artwork) and the `template` group (guides),
//! plus the 3 variants of every asset folder.

use crate::config::{self, Exports};
use crate::node::{Node, number, style};
use crate::theme::{ColorTheme, Palette, guide};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Variant {
	/// `inkscape.svg`: artwork visible, guides hidden.
	Index,
	/// `template/`: artwork hidden, guides visible.
	Template,
	/// `add/template/`: both visible.
	AddTemplate,
}

impl Variant {
	pub const ALL: [Variant; 3] =
		[Variant::Index, Variant::Template, Variant::AddTemplate];

	pub fn folder(self) -> &'static [&'static str] {
		match self {
			Variant::Index => &[],
			Variant::Template => &["template"],
			Variant::AddTemplate => &["add", "template"],
		}
	}
}

/// Everything that differs between assets.
pub struct Layers {
	/// Editor settings, read from the input (`sodipodi:namedview`).
	pub named_view: Node,
	pub width: f64,
	pub height: f64,
	/// The empty part at the top and at the bottom that vertical spacing
	/// skips: a text line's top and bottom parts (see `LINE_INSET`); 0 for a
	/// solid shape.
	pub inset: (f64, f64),
	/// `index` layer style, without `display`.
	pub index_style: Vec<(String, String)>,
	pub index: Vec<Node>,
	/// `template` group stroke width (`0.05` or `calc(0.05 * 33.75)`).
	pub guide_stroke_width: String,
	pub template: Vec<Node>,
}

/// One file set to write: a folder (relative to `source/`), its color theme,
/// and the tree with palette tokens.
pub struct Document {
	pub folder: Vec<String>,
	pub theme: ColorTheme,
	pub tree: Node,
	pub width: f64,
	pub height: f64,
	/// What the asset exports (PNGs, favicon).
	pub exports: &'static Exports,
}

/// The 3 variant documents of one asset folder.
pub fn documents(
	folder: &[String],
	theme: ColorTheme,
	layers: &Layers,
	exports: &'static Exports,
) -> Vec<Document> {
	Variant::ALL
		.into_iter()
		.map(|variant| {
			let mut path = folder.to_vec();
			path.extend(variant.folder().iter().map(|part| part.to_string()));
			Document {
				folder: path,
				theme,
				tree: document(layers, variant),
				width: layers.width,
				height: layers.height,
				exports,
			}
		})
		.collect()
}

fn hidden(visible: bool, mut properties: Vec<(String, String)>) -> String {
	if !visible {
		properties.insert(0, ("display".to_string(), "none".to_string()));
	}
	style(&properties)
}

pub fn document(layers: &Layers, variant: Variant) -> Node {
	// The layer highlight takes the editor grid's palette (`foreground`).
	let foreground = Palette::named(&config::get().editor.grid).token();
	let index = Node::new("g")
		.attribute(
			"style",
			hidden(variant != Variant::Template, layers.index_style.clone()),
		)
		.attribute("inkscape:groupmode", "layer")
		.attribute("inkscape:label", "index")
		.attribute("inkscape:highlight-color", foreground.clone())
		.children(layers.index.clone());
	let template = Node::new("g")
		.attribute(
			"style",
			hidden(
				variant != Variant::Index,
				vec![
					("fill".to_string(), "none".to_string()),
					("stroke".to_string(), guide().to_string()),
					(
						"stroke-width".to_string(),
						layers.guide_stroke_width.clone(),
					),
				],
			),
		)
		.attribute("inkscape:label", "template")
		.attribute("inkscape:highlight-color", guide())
		.attribute("sodipodi:insensitive", "true")
		.children(layers.template.clone());
	Node::new("svg")
		.attribute("xmlns", "http://www.w3.org/2000/svg")
		.attribute(
			"viewBox",
			format!("0 0 {} {}", number(layers.width), number(layers.height)),
		)
		.attribute(
			"xmlns:inkscape",
			"http://www.inkscape.org/namespaces/inkscape",
		)
		.attribute(
			"xmlns:sodipodi",
			"http://sodipodi.sourceforge.net/DTD/sodipodi-0.dtd",
		)
		.child(layers.named_view.clone())
		.child(index)
		.child(template)
}
