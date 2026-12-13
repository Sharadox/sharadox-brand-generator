# Sharadox Brand Generator

> **Moved.** This generator was replaced by [brand-generator-web-library](https://github.com/Sharadox/brand-generator-web-library) (2026-12-13), its TypeScript port, byte-identical on every Sharadox and Micael Pires file, published on npm as `@sharadox/brand-generator-web-library`; brands are now `<brand>-brand-web-library` repositories (`sharadox-brand-web-library`, `micael-pires-brand-web-library`). Its `AGENTS.md` carries this guide's specification forward. Work there; this repository is kept as it was until the owner archives it.

Generates a brand's asset library (icon, background, name, descriptions, email address, QR codes, logotype, characters and print cards) from hand-drawn Inkscape sources: every variant in its own folder, as an Inkscape SVG (`inkscape.svg`), a production SVG (`index.svg`), PNGs, favicons and PDF/X-1a print files. Its default configuration is Sharadox's ([Sharadox Brand](https://github.com/Sharadox/sharadox-brand)); any brand can configure its own colors, color styles, corner styles, typefaces, weights, canvases, variants and exports ([Micael Pires Brand](https://github.com/Sharadox/micael-pires-brand) is another).

## Use

A brand repository holds its inputs in `source/generator/input/` and receives the assets in `source/`. From the brand repository, after `pnpm install` (the generator formats its SVGs with the brand's own Prettier):

```sh
cargo run --release --manifest-path <path to sharadox-brand-generator>/Cargo.toml              # everything
cargo run --release --manifest-path <path to sharadox-brand-generator>/Cargo.toml -- --no-image # SVGs only
```

Needs Rust, Inkscape 1.4, ImageMagick, Node.js with pnpm, and the fonts of the configured typefaces (Geist and Geist Mono by default). `PRETTIER=<path to prettier.cjs>` uses another Prettier. See [`AGENTS.md`](AGENTS.md) for the inputs, the configuration (`input/default/index.json`, overridden by the brand's `source/generator/input/index.json`) and the output format.

## Develop

`pnpm install`, then `pnpm verify` runs the checks: Prettier and `cargo fmt --check`, `cargo clippy` with no warnings, and `cargo test`. Branches follow `<feature>.development` → `development` → `index`.

## License

Licença de Código Verificável Sharadox (Sharadox Verifiable Source License), versão 0.3.0. See [LICENSE.md](LICENSE.md): the [Portuguese text](source/license/portuguese.md) is the binding one, the [English translation](source/license/english.md) is for convenience. It is not an open source license: the code can be read and verified, but not freely used.
