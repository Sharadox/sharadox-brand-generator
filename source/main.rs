//! Sharadox Brand Generator: builds every asset variant of a brand from the
//! hand-drawn inputs of a brand repository, writes `inkscape.svg` and
//! `index.svg`, formats them with Prettier, then exports PNGs and favicons.
//!
//! A brand repository holds its inputs in `source/generator/input/` and
//! receives the generated assets in `source/`.
//!
//! Everything that is a brand choice is configured (`config.rs`): the
//! built-in default is Sharadox's (`input/default/index.json` in this
//! repository), and a brand overrides it with its own
//! `source/generator/input/index.json`.
//!
//! Run: `cargo run --release --manifest-path <this repository>/Cargo.toml --
//! [--no-image] [<brand repository>]` (the brand repository defaults to the
//! current folder). `--no-image` skips the PNG/favicon export (much faster).

mod background;
mod canvas;
mod compose;
mod config;
mod corner;
mod export;
mod font;
mod icon;
mod input;
mod labeled;
mod logotype;
mod node;
mod print;
mod production;
mod skeleton;
mod text;
mod theme;

use export::{Image, Job};
use skeleton::Document;
use std::path::PathBuf;
use theme::Palette;

/// Folders (relative to `source/`) the generator owns completely: they are
/// deleted and rebuilt on every run. `text.rs` adds the phrases and the
/// characters.
const GENERATED: [&str; 4] =
	["icon", "logotype", "background", "text/separator"];

fn main() {
	let arguments: Vec<String> = std::env::args().skip(1).collect();
	let with_images =
		!arguments.iter().any(|argument| argument == "--no-image");
	let repository = arguments
		.iter()
		.find(|argument| !argument.starts_with("--"))
		.map_or_else(
			|| std::env::current_dir().expect("no current folder"),
			PathBuf::from,
		)
		.canonicalize()
		.expect("the brand repository does not exist");
	let source = repository.join("source");
	let inputs = source.join("generator/input");
	assert!(
		inputs.is_dir(),
		"{} has no source/generator/input: is it a brand repository?",
		repository.display()
	);

	config::load(&inputs);
	let configuration = config::get();

	let mut documents: Vec<Document> = Vec::new();
	// Without a background input, the built-in default is used: the padded
	// canvas filled with the background color.
	let background_palette = Palette::named(&configuration.background.palette);
	let background_input =
		input::find(&inputs, "background", background_palette).unwrap_or_else(
			|| {
				input::default(
					include_str!(
						"../input/default/background/square/black/background/add/template/inkscape.svg"
					),
					background_palette,
				)
			},
		);
	let icon_input = input::find(
		&inputs,
		"icon",
		Palette::named(&configuration.icon.palette),
	);
	match &icon_input {
		Some(icon_input) => {
			documents.extend(icon::generate(icon_input, &background_input));
		}
		None => eprintln!("icon and logotype: no icon input, not generated"),
	}
	documents.extend(background::generate(&background_input));
	let phrases = text::phrases(&inputs);
	let text = text::generate(&phrases, icon_input.as_ref(), &background_input);

	// The text separator: the input's, or the configured one by default.
	let separator =
		std::fs::read_to_string(inputs.join("text/separator/index/index.txt"))
			.unwrap_or_else(|_| configuration.separator.clone());
	documents.extend(text.documents);
	let mut generated: Vec<String> =
		GENERATED.iter().map(|folder| folder.to_string()).collect();
	generated.extend(text.folders);
	// The output of every input folder is owned too, so a phrase removed from
	// the configuration disappears.
	for entry in std::fs::read_dir(&inputs).expect("cannot read input/") {
		let entry = entry.unwrap();
		let name = entry.file_name().to_string_lossy().to_string();
		if entry.path().is_dir()
			&& name != "text"
			&& name != "default"
			&& !generated.contains(&name)
		{
			generated.push(name);
		}
	}
	// Characters no longer needed by any asset are deleted too.
	for entry in std::fs::read_dir(&source).expect("cannot read source/") {
		let name = entry.unwrap().file_name().to_string_lossy().to_string();
		if text::is_character_folder(&name) && !generated.contains(&name) {
			generated.push(name);
		}
	}

	// The old generated folders move to a cache instead of being deleted:
	// images whose `inkscape.svg` did not change are reused, not exported
	// again (the output is deterministic).
	// The cache lives outside the brand repository, one per brand:
	// `~/.cache/sharadox-brand-generator/image-cache/<brand folder>`.
	let cache = std::env::var("XDG_CACHE_HOME")
		.map(PathBuf::from)
		.unwrap_or_else(|_| {
			PathBuf::from(std::env::var("HOME").expect("HOME is not set"))
				.join(".cache")
		})
		.join("sharadox-brand-generator/image-cache")
		.join(
			repository
				.file_name()
				.expect("the brand folder has no name"),
		);
	// A cache left by a run that stopped early still holds the previous
	// output (with its images): keep it, and drop what that run wrote.
	let resumed = cache.exists();
	for folder in &generated {
		let from = source.join(folder);
		let to = cache.join(folder);
		if !from.exists() {
			continue;
		}
		if resumed && to.exists() {
			std::fs::remove_dir_all(&from)
				.expect("cannot clean a generated folder");
			continue;
		}
		std::fs::create_dir_all(to.parent().unwrap())
			.expect("cannot create the image cache");
		move_folder(&from, &to);
	}

	// A phrase can be configured more than once (variant sets); a folder two
	// sets both make is written once.
	let mut seen = std::collections::HashSet::new();
	documents.retain(|document| seen.insert(document.folder.clone()));
	let mut jobs = Vec::new();
	for document in &documents {
		let folder = document
			.folder
			.iter()
			.fold(source.clone(), |path, part| path.join(part));
		std::fs::create_dir_all(&folder).expect("cannot create a folder");
		if !document.theme.follows_system() {
			let tree = theme::resolve(&document.tree, document.theme);
			std::fs::write(folder.join("inkscape.svg"), node::serialize(&tree))
				.expect("cannot write inkscape.svg");
			if document.exports.png {
				jobs.push(job(folder.clone(), document));
			}
		}
		let index = production::index(&document.tree, document.theme);
		let index = node::serialize(&index);
		if let Some(canvas) = print_canvas(&document.folder)
			&& !document.theme.follows_system()
		{
			std::fs::write(
				folder.join("index.pdf"),
				print::pdf(&index, canvas, document.theme),
			)
			.expect("cannot write index.pdf");
		}
		std::fs::write(folder.join("index.svg"), index)
			.expect("cannot write index.svg");
	}
	// No trailing newline: each file holds exactly its text. The phrase
	// inputs are kept on the output. `text/separator` is the separator as
	// used between words (with a space on each side); `text/separator/index`
	// is the bare character.
	let write = |relative: &str, value: &str| {
		let path = source.join(relative);
		std::fs::create_dir_all(path.parent().unwrap())
			.expect("cannot create a folder");
		std::fs::write(&path, value)
			.unwrap_or_else(|error| panic!("cannot write {relative}: {error}"));
	};
	for phrase in &phrases {
		write(
			&format!("{}/index.txt", phrase.folder.join("/")),
			&phrase.value,
		);
	}
	write("text/separator/index.txt", &format!(" {separator} "));
	write("text/separator/index/index.txt", &separator);
	eprintln!("svg: {} folders", documents.len());

	export::prettier(
		&repository,
		&generated
			.iter()
			.map(|folder| PathBuf::from("source").join(folder))
			.collect::<Vec<_>>(),
	);
	eprintln!("prettier: done");

	// Reuse every cached image whose `inkscape.svg` is unchanged.
	let mut reused = 0;
	jobs.retain(|job| {
		let relative = job.folder.strip_prefix(&source).unwrap();
		let cached = cache.join(relative);
		let same = std::fs::read(cached.join("inkscape.svg")).ok()
			== std::fs::read(job.folder.join("inkscape.svg")).ok();
		let mut files: Vec<String> =
			job.images.iter().map(export::Image::name).collect();
		if !job.favicon.is_empty() {
			files.push("favicon.ico".to_string());
		}
		if !same || !files.iter().all(|file| cached.join(file).exists()) {
			return true;
		}
		for file in &files {
			let (from, to) = (cached.join(file), job.folder.join(file));
			if std::fs::rename(&from, &to).is_err() {
				std::fs::copy(&from, &to).expect("cannot reuse a cached image");
			}
		}
		reused += 1;
		false
	});
	if cache.exists() {
		std::fs::remove_dir_all(&cache).expect("cannot clean the image cache");
	}
	eprintln!("images: {reused} folders reused, {} to export", jobs.len());

	if with_images {
		export::images(jobs);
	}
}

/// `index.png` has its longest side at the configured size (1080), unless
/// the canvas is already that big (the ratio canvases keep their own size).
/// Square canvases also get the asset's configured extra sizes and favicon
/// (Sharadox: icons only, 16, 32, 48, 180, 192 and 512, favicon 16, 32, 48).
/// The print canvas of a composition folder's main variant
/// (`…/add/background/<print canvas>/…`, not a template), which gets a PDF.
fn print_canvas(folder: &[String]) -> Option<&'static config::CanvasSettings> {
	if folder.last().is_some_and(|part| part == "template") {
		return None;
	}
	folder.windows(3).find_map(|parts| {
		if parts[0] != "add" || parts[1] != "background" {
			return None;
		}
		config::get()
			.canvases
			.iter()
			.find(|canvas| canvas.name == parts[2] && canvas.print.is_some())
	})
}

fn job(folder: PathBuf, document: &Document) -> Job {
	let side = config::get().png.longest_side;
	let longest = document.width.max(document.height);
	let scale = if longest >= side { 1.0 } else { side / longest };
	let (width, height) = (
		(document.width * scale).round() as u32,
		(document.height * scale).round() as u32,
	);
	let exports = document.exports;
	let mut images = vec![Image {
		width,
		height,
		index: true,
	}];
	let mut favicon = Vec::new();
	if width == height {
		let mut sides: Vec<u32> = exports.sizes.clone();
		sides.extend(exports.favicon.iter().copied());
		sides.sort_unstable();
		sides.dedup();
		images.splice(
			0..0,
			sides.into_iter().map(|side| Image {
				width: side,
				height: side,
				index: false,
			}),
		);
		favicon = exports.favicon.clone();
	}
	Job {
		folder,
		images,
		favicon,
	}
}

/// Moves a folder; across file systems, copies it and deletes the original.
fn move_folder(from: &std::path::Path, to: &std::path::Path) {
	if std::fs::rename(from, to).is_ok() {
		return;
	}
	copy_folder(from, to);
	std::fs::remove_dir_all(from).expect("cannot delete a moved folder");
}

fn copy_folder(from: &std::path::Path, to: &std::path::Path) {
	std::fs::create_dir_all(to).expect("cannot create a folder");
	for entry in std::fs::read_dir(from).expect("cannot read a folder") {
		let entry = entry.unwrap();
		let target = to.join(entry.file_name());
		if entry.path().is_dir() {
			copy_folder(&entry.path(), &target);
		} else {
			std::fs::copy(entry.path(), &target).expect("cannot copy a file");
		}
	}
}
