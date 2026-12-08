# Sharadox Brand Generator

Generates a brand's asset library (icon, background, name, descriptions and their characters) from hand-drawn Inkscape sources: every variant in its own folder, as an Inkscape SVG (`inkscape.svg`), a production SVG (`index.svg`), PNGs and favicons. Its default configuration is Sharadox's ([Sharadox Brand](https://github.com/Sharadox/sharadox-brand)); any brand can configure its own colors, color themes, corner themes, typefaces, weights, canvases, variants and exports.

## Use

A brand repository holds its inputs in `source/generator/input/` and receives the assets in `source/`. From the brand repository:

```sh
cargo run --release --manifest-path <path to sharadox-brand-generator>/Cargo.toml              # everything
cargo run --release --manifest-path <path to sharadox-brand-generator>/Cargo.toml -- --no-image # SVGs only
```

Needs Rust, Inkscape 1.4, ImageMagick, Node.js with Prettier, and the fonts of the configured typefaces (Geist and Geist Mono by default). See [`CLAUDE.md`](CLAUDE.md) for the inputs, the configuration (`input/default/index.json`, overridden by the brand's `source/generator/input/index.json`) and the output format.

## License

Copyright © 2026 Micael Pires (Sharadox). Licensed under the [Sharadox Open Source License](https://github.com/Sharadox/sharadox-open-source-license), version 0.1.0: see [`LICENCA.md`](LICENCA.md) (binding, Portuguese), [`LICENSE.md`](LICENSE.md) (informative English translation) and [`NOTICE.md`](NOTICE.md).
