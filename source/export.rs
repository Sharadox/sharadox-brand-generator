//! External tools: Prettier formats the SVGs, Inkscape exports the PNGs,
//! ImageMagick packs the favicon.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

/// Makes every Inkscape instance's application ID unique.
static INSTANCE: AtomicUsize = AtomicUsize::new(0);

fn run(command: &mut Command) {
	let output = command
		.output()
		.unwrap_or_else(|error| panic!("cannot run {command:?}: {error}"));
	if !output.status.success() {
		panic!(
			"{command:?} failed:\n{}{}",
			String::from_utf8_lossy(&output.stdout),
			String::from_utf8_lossy(&output.stderr)
		);
	}
}

/// The brand repository's own Prettier
/// (`node_modules/prettier/bin/prettier.cjs`, installed with `pnpm install`),
/// so the generated files match the brand's `format:check`; `PRETTIER`
/// (`overridden`) points at another one.
fn prettier_location(overridden: Option<String>, repository: &Path) -> PathBuf {
	match overridden {
		Some(location) => PathBuf::from(location),
		None => repository.join("node_modules/prettier/bin/prettier.cjs"),
	}
}

/// Formats every SVG under the given folders with the brand repository's
/// Prettier configuration (`prettier.config.mjs`).
pub fn prettier(repository: &Path, folders: &[PathBuf]) {
	let mut command = Command::new("node");
	command
		.current_dir(repository)
		.arg(prettier_location(
			std::env::var("PRETTIER").ok(),
			repository,
		))
		.arg("--write")
		// Folders without SVGs (`text/separator`) are fine.
		.arg("--no-error-on-unmatched-pattern")
		.arg("--log-level")
		.arg("warn");
	for folder in folders {
		command.arg(folder.join("**/*.svg"));
	}
	run(&mut command);
}

/// One PNG to export: its size, and whether it is the asset's main PNG
/// (`index.png`); the others are named `<width>x<height>.png`.
pub struct Image {
	pub width: u32,
	pub height: u32,
	pub index: bool,
}

impl Image {
	pub fn name(&self) -> String {
		if self.index {
			"index.png".to_string()
		} else {
			format!("{}x{}.png", self.width, self.height)
		}
	}
}

pub struct Job {
	pub folder: PathBuf,
	pub images: Vec<Image>,
	/// The sizes packed into `favicon.ico` (none: no favicon).
	pub favicon: Vec<u32>,
}

/// Exports every job's PNGs from its `inkscape.svg`, in parallel.
pub fn images(jobs: Vec<Job>) {
	let total = jobs.len();
	let queue = Mutex::new(jobs);
	let done = Mutex::new(0usize);
	let workers =
		std::thread::available_parallelism().map_or(4, |count| count.get());
	std::thread::scope(|scope| {
		for _ in 0..workers {
			scope.spawn(|| {
				loop {
					let job = queue.lock().unwrap().pop();
					let Some(job) = job else { break };
					export(&job);
					let mut done = done.lock().unwrap();
					*done += 1;
					eprint!("\rimages: {}/{total}", *done);
				}
			});
		}
	});
	eprintln!();
}

/// Every Inkscape run gets its own application ID (`--app-id-tag`): parallel
/// instances sharing one D-Bus ID crash. A run that still fails is retried.
fn export(job: &Job) {
	let mut actions = vec![
		"export-type:png".to_string(),
		"export-area-page".to_string(),
	];
	for image in &job.images {
		actions.push(format!("export-width:{}", image.width));
		actions.push(format!("export-height:{}", image.height));
		actions.push(format!(
			"export-filename:{}",
			job.folder.join(image.name()).display()
		));
		actions.push("export-do".to_string());
	}
	for attempt in 1..=3 {
		let instance = INSTANCE.fetch_add(1, Ordering::Relaxed);
		let status = Command::new("inkscape")
			.arg(format!(
				"--app-id-tag=generator{}x{instance}",
				std::process::id()
			))
			.arg(format!("--actions={}", actions.join(";")))
			.arg(job.folder.join("inkscape.svg"))
			.output()
			.expect("cannot run inkscape")
			.status;
		if status.success() {
			break;
		}
		if attempt == 3 {
			panic!("inkscape failed 3 times on {}", job.folder.display());
		}
	}
	if !job.favicon.is_empty() {
		let mut magick = Command::new("magick");
		magick.current_dir(&job.folder);
		for side in &job.favicon {
			magick.arg(format!("{side}x{side}.png"));
		}
		run(magick.arg("favicon.ico"));
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn prettier_is_the_brand_repository_s_own() {
		assert_eq!(
			prettier_location(None, Path::new("/brand")),
			PathBuf::from("/brand/node_modules/prettier/bin/prettier.cjs")
		);
	}

	#[test]
	fn prettier_can_be_overridden() {
		assert_eq!(
			prettier_location(
				Some("/elsewhere/prettier.cjs".into()),
				Path::new("/brand")
			),
			PathBuf::from("/elsewhere/prettier.cjs")
		);
	}
}
