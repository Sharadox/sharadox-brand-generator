//! The print PDF of an asset on a print canvas (`business-card`):
//! PDF/X-1a:2001, written directly from the production `index.svg` (no
//! external tools).
//!
//! - The page is the canvas in millimeters, bleed included (`MediaBox` =
//!   `BleedBox`); `TrimBox` is the cut line, the bleed inside the edge.
//! - Every color is the color theme's configured CMYK value of its palette
//!   (`DeviceCMYK`); a color that is not a palette color, or a translucent
//!   one, stops the run (print has no transparency: the composition already
//!   made translucent colors opaque).
//! - The output intent names the configured registered characterization
//!   (`FOGRA39`), without embedding a profile.
//! - Everything is drawn as paths (text is already outlined), so there are
//!   no fonts. The file is the same on every run: fixed dates, and an ID
//!   made from the content.

use crate::config::{self, CanvasSettings};
use crate::theme::{ColorTheme, Palette};
use pdf_writer::types::{
	LineCapStyle, LineJoinStyle, OutputIntentSubtype, TrappingStatus,
};
use pdf_writer::{Content, Date, Finish, Name, Pdf, Rect, Ref, TextStr};
use usvg::tiny_skia_path::PathSegment;

const POINTS_PER_MILLIMETER: f32 = 72.0 / 25.4;

/// The PDF of an `index.svg` drawn on a print canvas in a color theme.
pub fn pdf(svg: &str, canvas: &CanvasSettings, theme: ColorTheme) -> Vec<u8> {
	let print = canvas.print.as_ref().expect("not a print canvas");
	let settings = config::get()
		.print
		.as_ref()
		.expect("print canvases need `print`");
	let tree = usvg::Tree::from_str(
		svg,
		&usvg::Options::default(),
		&usvg::Resolvers::default(),
	)
	.unwrap_or_else(|error| panic!("cannot read a print SVG: {error}"));
	let colors = Colors::of(theme);

	let mut content = Content::new();
	// SVG user units are millimeters, y down; PDF points, y up.
	let k = POINTS_PER_MILLIMETER;
	content.transform([k, 0.0, 0.0, -k, 0.0, canvas.height as f32 * k]);
	draw(&mut content, tree.root(), &colors);
	let content = content.finish();

	let catalog_id = Ref::new(1);
	let pages_id = Ref::new(2);
	let page_id = Ref::new(3);
	let content_id = Ref::new(4);
	let info_id = Ref::new(5);
	let mut pdf = Pdf::new();
	// PDF/X-1a:2001 is based on PDF 1.3.
	pdf.set_version(1, 3);
	{
		let mut catalog = pdf.catalog(catalog_id);
		catalog.pages(pages_id);
		let mut intents = catalog.output_intents();
		let mut intent = intents.push();
		intent
			.subtype(OutputIntentSubtype::PDFX)
			.output_condition(TextStr(&settings.output_condition))
			.output_condition_identifier(TextStr(
				&settings.output_condition_identifier,
			))
			.registry_name(TextStr(&settings.registry_name))
			.info(TextStr(&settings.output_condition));
		intent.finish();
		intents.finish();
	}
	pdf.pages(pages_id).kids([page_id]).count(1);
	let (width, height) = (canvas.width as f32 * k, canvas.height as f32 * k);
	let bleed = print.bleed as f32 * k;
	let mut page = pdf.page(page_id);
	page.parent(pages_id)
		.media_box(Rect::new(0.0, 0.0, width, height))
		.bleed_box(Rect::new(0.0, 0.0, width, height))
		.trim_box(Rect::new(bleed, bleed, width - bleed, height - bleed))
		.contents(content_id);
	page.finish();
	pdf.stream(content_id, &content);
	let date = Date::new(settings.date[0] as u16)
		.month(settings.date[1] as u8)
		.day(settings.date[2] as u8)
		.hour(0)
		.minute(0)
		.second(0)
		.utc_offset_hour(0)
		.utc_offset_minute(0);
	{
		let mut info = pdf.document_info(info_id);
		info.title(TextStr(&canvas.name))
			.producer(TextStr("sharadox-brand-generator"))
			.creation_date(date)
			.modified_date(date)
			.trapped(TrappingStatus::NotTrapped);
		info.pair(Name(b"GTS_PDFXVersion"), TextStr("PDF/X-1:2001"));
		info.pair(Name(b"GTS_PDFXConformance"), TextStr("PDF/X-1a:2001"));
	}
	let id = identifier(&content);
	pdf.set_file_id((id.clone(), id));
	pdf.finish()
}

/// Each palette's RGB color and CMYK print color in a color theme.
struct Colors {
	pairs: Vec<([u8; 3], [f32; 4], Palette)>,
}

impl Colors {
	fn of(theme: ColorTheme) -> Colors {
		let settings = config::get()
			.color_themes
			.iter()
			.find(|settings| settings.name == theme.folder())
			.expect("unknown color theme");
		let mut pairs = Vec::new();
		for palette in Palette::all() {
			let cmyk =
				settings.cmyk.get(palette.folder()).unwrap_or_else(|| {
					panic!(
						"the color theme `{}` has no `{}` CMYK color",
						theme.folder(),
						palette.folder()
					)
				});
			let hex = theme.hex(palette);
			let rgb = [1, 3, 5].map(|at| {
				u8::from_str_radix(&hex[at..at + 2], 16).expect("a hex color")
			});
			pairs.push((
				rgb,
				cmyk.map(|value| (value / 100.0) as f32),
				palette,
			));
		}
		Colors { pairs }
	}

	/// The CMYK color of an RGB palette color. Palettes with the same RGB
	/// color must have the same CMYK color.
	fn cmyk(&self, paint: &usvg::Paint, opacity: f32) -> [f32; 4] {
		let usvg::Paint::Color(color) = paint else {
			panic!("print supports only plain colors");
		};
		assert!(opacity == 1.0, "print has no transparency");
		let rgb = [color.red, color.green, color.blue];
		let found: Vec<&([u8; 3], [f32; 4], Palette)> =
			self.pairs.iter().filter(|pair| pair.0 == rgb).collect();
		let first = found.first().unwrap_or_else(|| {
			panic!("the print color {rgb:?} is not a palette color")
		});
		assert!(
			found.iter().all(|pair| pair.1 == first.1),
			"palettes with the color {rgb:?} have different CMYK colors"
		);
		first.1
	}
}

fn draw(content: &mut Content, group: &usvg::Group, colors: &Colors) {
	assert!(
		group.opacity().get() == 1.0
			&& group.clip_path().is_none()
			&& group.mask().is_none()
			&& group.filters().is_empty(),
		"print supports no group opacity, clip paths, masks or filters"
	);
	for node in group.children() {
		match node {
			usvg::Node::Group(group) => draw(content, group, colors),
			usvg::Node::Path(path) => {
				if path.is_visible() {
					shape(content, path, colors);
				}
			}
			usvg::Node::Image(_) | usvg::Node::Text(_) => {
				panic!("print supports only paths (text must be outlined)")
			}
		}
	}
}

fn shape(content: &mut Content, path: &usvg::Path, colors: &Colors) {
	content.save_state();
	let t = path.abs_transform();
	content.transform([t.sx, t.ky, t.kx, t.sy, t.tx, t.ty]);
	if let Some(fill) = path.fill() {
		let [c, m, y, k] = colors.cmyk(fill.paint(), fill.opacity().get());
		content.set_fill_cmyk(c, m, y, k);
		outline(content, path.data());
		match fill.rule() {
			usvg::FillRule::NonZero => content.fill_nonzero(),
			usvg::FillRule::EvenOdd => content.fill_even_odd(),
		};
	}
	if let Some(stroke) = path.stroke() {
		let [c, m, y, k] = colors.cmyk(stroke.paint(), stroke.opacity().get());
		content.set_stroke_cmyk(c, m, y, k);
		content.set_line_width(stroke.width().get());
		content.set_line_cap(match stroke.linecap() {
			usvg::LineCap::Butt => LineCapStyle::ButtCap,
			usvg::LineCap::Round => LineCapStyle::RoundCap,
			usvg::LineCap::Square => LineCapStyle::ProjectingSquareCap,
		});
		content.set_line_join(match stroke.linejoin() {
			usvg::LineJoin::Miter | usvg::LineJoin::MiterClip => {
				LineJoinStyle::MiterJoin
			}
			usvg::LineJoin::Round => LineJoinStyle::RoundJoin,
			usvg::LineJoin::Bevel => LineJoinStyle::BevelJoin,
		});
		content.set_miter_limit(stroke.miterlimit().get());
		if let Some(dashes) = stroke.dasharray() {
			content
				.set_dash_pattern(dashes.iter().copied(), stroke.dashoffset());
		}
		outline(content, path.data());
		content.stroke();
	}
	content.restore_state();
}

fn outline(content: &mut Content, data: &usvg::tiny_skia_path::Path) {
	let mut last = (0.0, 0.0);
	for segment in data.segments() {
		match segment {
			PathSegment::MoveTo(p) => {
				content.move_to(p.x, p.y);
				last = (p.x, p.y);
			}
			PathSegment::LineTo(p) => {
				content.line_to(p.x, p.y);
				last = (p.x, p.y);
			}
			PathSegment::QuadTo(c, p) => {
				// A quadratic curve as a cubic one.
				let (x0, y0) = last;
				content.cubic_to(
					x0 + 2.0 / 3.0 * (c.x - x0),
					y0 + 2.0 / 3.0 * (c.y - y0),
					p.x + 2.0 / 3.0 * (c.x - p.x),
					p.y + 2.0 / 3.0 * (c.y - p.y),
					p.x,
					p.y,
				);
				last = (p.x, p.y);
			}
			PathSegment::CubicTo(c1, c2, p) => {
				content.cubic_to(c1.x, c1.y, c2.x, c2.y, p.x, p.y);
				last = (p.x, p.y);
			}
			PathSegment::Close => {
				content.close_path();
			}
		}
	}
}

/// A file ID made from the content (FNV-1a, twice with different seeds), so
/// the same drawing gives the same file.
fn identifier(content: &[u8]) -> Vec<u8> {
	let hash = |seed: u64| {
		content.iter().fold(seed, |hash, byte| {
			(hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3)
		})
	};
	let mut id = hash(0xcbf2_9ce4_8422_2325).to_be_bytes().to_vec();
	id.extend(hash(0x8422_2325_cbf2_9ce4).to_be_bytes());
	id
}
