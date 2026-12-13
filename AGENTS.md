# sharadox-brand-generator: agent guide

> **Moved.** This generator was replaced by [brand-generator-web-library](https://github.com/Sharadox/brand-generator-web-library) (2026-12-13), its TypeScript port, byte-identical on every Sharadox and Micael Pires file, published on npm as `@sharadox/brand-generator-web-library`; brands are now `<brand>-brand-web-library` repositories (`sharadox-brand-web-library`, `micael-pires-brand-web-library`). Its `AGENTS.md` carries this guide's specification forward. Work there; this repository is kept as it was until the owner archives it.

The guide for any agent (or person) working in this repository. It is vendor-neutral: an agent product that looks for
another file name gets a local, uncommitted adapter pointing here (for Claude Code, a git-ignored `CLAUDE.md`
containing `@AGENTS.md`).

## What it is for

The Sharadox Brand Generator builds a brand repository's asset library from its hand-drawn inputs: every variant of the
icon, background, name, descriptions, email address, QR codes, logotype, characters and print cards in its own folder,
as an Inkscape SVG (`inkscape.svg`), a production SVG (`index.svg`), PNGs, favicons and print PDFs. It is
brand-agnostic; its default configuration is Sharadox's. The brands it builds are
[sharadox-brand](https://github.com/Sharadox/sharadox-brand) and
[micael-pires-brand](https://github.com/Sharadox/micael-pires-brand) (`../sharadox-brand`, `../micael-pires-brand`).
Each brand's `AGENTS.md` holds its own conventions: vocabulary, path grammar, files per folder and its choices. Read it
too when working on output.

## Layout

- `source/`: the Rust code (one module per file, see [Modules](#how-it-works)); Cargo's `src/` is renamed to `source/`
  in `Cargo.toml`
- `source/license/`: the license texts, `portuguese.md` (binding) and `english.md` (translation)
- `input/default/`: the built-in default configuration (`index.json`, Sharadox's) and the default background input
- `.github/`: continuous integration and Dependabot, written by the tool's `workflow-sync` from
  `Sharadox/git-hub-action-library` (do not edit by hand)
- `Cargo.toml`, `Cargo.lock`, `rustfmt.toml` (tabs, width 80): the Rust package
- `package.json`: the checks as scripts (so the workspace tool can `ship` and CI can `verify`), pnpm pinned, never
  published (`"private": true`)
- `turbo.json`: committed here, unlike the JavaScript repositories, whose `@sharadox/turborepo-configuration-web-library`
  kinds only know `source/**` TypeScript inputs: every task here hashes every file, so a change to `Cargo.toml` or
  `input/` is never served from the cache
- `prettier.config.mjs`: the organization's Prettier configuration (`@sharadox/prettier-configuration-web-library`)
- `LICENSE.md`: the license hub; `README.md`; `SECURITY.md`; `llms.txt`: this repository summarized for language models

## Commands

- **Install:** `pnpm install` (pnpm is pinned in `package.json`; Node is the current LTS). Rust: `. ~/.cargo/env`.
- **Format:** `pnpm format` (Prettier, then `cargo fmt`); `pnpm format:check` checks both.
- **Lint:** `pnpm lint` (`cargo clippy --release --all-targets -- -D warnings`).
- **Tests:** `pnpm test:unit` (`cargo test --release`).
- **Every quick check at once:** `pnpm verify` (Turborepo). The tool's `ship` runs them before anything is pushed.
- **Run on a brand:** from the brand repository (installed with `pnpm install`, so its Prettier is there):
  `cargo run --release --manifest-path ../sharadox-brand-generator/Cargo.toml` (see [How it works](#how-it-works)).

The workspace's `sharadox` program (`node ../sharadox-tool/source/command/entry/index.ts <command>`) runs the branch
flow: `worktree-create`, `ship`, `check`, `merge`.

## Rules

Read the [workspace guide](https://github.com/Sharadox/sharadox-tool/blob/index/AGENTS.md)
(`../sharadox-tool/AGENTS.md` in the workspace) first: its rules are never broken. The ones that matter most here:

- **Worktrees and the branch flow:** work in `~/source/.worktree/sharadox-brand-generator/<feature>.development`
  (`sharadox worktree-create sharadox-brand-generator <feature>`), never in the main folder; `ship`, `check`, `merge`
  into `development`. Never push to `index` or `development`; `index` only when the owner asks. GitHub access goes
  through the tool (the Sharadox Automation GitHub App): no tokens or helper scripts in the repository.
- **Test first:** write the Rust test (`#[cfg(test)] mod tests` beside the code), see it fail for the right reason,
  then write the code. `cargo fmt --check`, `cargo clippy` with no warnings and `cargo test` always pass.
- **Every change keeps the brands' output identical** unless the owner asked for a change: run on every brand (in a
  worktree of each) and check `git status` there shows only the intended change. A generator change ships with the
  brands regenerated (the brand pull requests carry the new output).
- **Never put a brand's assets in this repository** (they are under the brand's own license): only code, the default
  configuration and the default background. Brand inputs live in the brand repository.
- **Names:** American English, no abbreviations, kebab case; "styles", never "themes" (color, corner and typeface
  styles). `·` (middle dot) is the text separator. No Python in the repository.
- **Secrets:** never printed, never committed. Nothing that costs money without the owner's yes.
- **License:** Sharadox Verifiable Source License (Licença de Código Verificável Sharadox), written by the tool's
  `license-update`: `LICENSE.md` is the only license file at the root; the texts are in `source/license/`.
  `package.json` says `"license": "SEE LICENSE IN LICENSE.md"`, and `Cargo.toml` `license-file = "LICENSE.md"`.

## Specialist agent

An agent opened in this repository is its **specialist** (the three brand repositories share one in practice). It takes
work from the **orchestrator**, the agent at the workspace root, and:

1. plans the work here and sends the orchestrator, in one round, anything only the owner can answer (each question with
   a proposed default; the owner answers in batches, "1. ok 2. …"; don't over-explain with numbers);
2. may split the work among **doer** agents, each on its own `<feature>.development` worktree, test first;
3. reviews their work against this file and the workspace guide and ships it with the tool (`ship`, `check`, `merge`),
   together with the brands' regenerated output;
4. reports back: what changed, the pull requests and their checks, links to the regenerated assets, anything left for
   the owner.

It changes only this repository and the brand repositories: work another repository needs goes back to the
orchestrator.

## How it works

Rust. The code lives in `source/` rather than Cargo's default `src/`,
following the naming rule. It is formatted with `cargo fmt`, using tabs
and a width of 80 (`rustfmt.toml`), and must pass `cargo clippy` with no
warnings.

A **brand repository** holds its inputs in `source/generator/input/` and
receives the generated assets in `source/`. Run from the brand repository
(the path argument defaults to the current folder):

```sh
cargo run --release --manifest-path ~/source/sharadox-brand-generator/Cargo.toml              # everything
cargo run --release --manifest-path ~/source/sharadox-brand-generator/Cargo.toml -- --no-image # SVGs only, fast
cargo run --release --manifest-path ~/source/sharadox-brand-generator/Cargo.toml -- <brand repository>
```

A run moves the old generated folders to
`~/.cache/sharadox-brand-generator/image-cache/<brand folder>` (or
`$XDG_CACHE_HOME/…`) and reuses every PNG/favicon whose `inkscape.svg` is
byte-identical, so only new or changed assets are exported. A cache left by a
run that stopped early is kept (it still holds the previous output). A
`--no-image` run leaves the generated folders **without** PNGs (and empties
the cache); restore unchanged ones with `git checkout` in the brand
repository before the next full run, or do a full run before committing.

What a run does:

1. Loads the [configuration](#configuration) and reads the inputs from the brand's
   `source/generator/input/`.
2. Builds every asset variant as a tree with palette tokens (`{foreground}`,
   `{background}`, `{middleground}`).
3. **Deletes and rebuilds** the folders it owns: `GENERATED` in `main.rs`
   (`icon`, `logotype`, `background`, `text/separator`), every configured phrase
   (`name`, `description`), the output of every input folder, and every
   character folder (a single character, or a named one: `full-stop`, `at-sign`). Never hand-edit
   files in them; change the generator, the configuration or the input
   instead.
4. Writes `inkscape.svg` (tokens become the color style's hex) and
   `index.svg`, and the `index.txt` files (the phrase inputs, copied, and the
   separator).
5. Runs Prettier over the generated folders: the brand repository's own
   (`node_modules/prettier`, from its `pnpm install`) with its
   `prettier.config.mjs`, so the output passes the brand's `format:check`
   (`PRETTIER=<path to prettier.cjs>` points at another one).
6. Exports the PNGs with Inkscape in parallel, from each `inkscape.svg`. Every
   run gets its own `--app-id-tag`, because parallel instances sharing one
   D-Bus ID crash. Then it packs `favicon.ico` with `magick`.

Output is deterministic: two runs give byte-identical files.

Modules:

| File            | Role                                                                   |
| --------------- | ---------------------------------------------------------------------- |
| `main.rs`       | orchestration, generated folders, which PNGs each folder gets          |
| `config.rs`     | the brand configuration: defaults, `input/index.json`, name checks     |
| `node.rs`       | the XML tree, `style` helpers, number formatting, serialization        |
| `style.rs`      | color styles, palettes, token resolution, `rgb()`                      |
| `canvas.rs`     | padded/ratio canvases, placement math, guide stroke width              |
| `compose.rs`    | adding an asset to a background (`add/background/…`)                   |
| `font.rs`       | typefaces, weights, casings; shaping, outlines, ink extents            |
| `text.rs`       | phrases (name, descriptions) and their characters                      |
| `corner.rs`     | corner styles: rounding artwork corners and guide shapes               |
| `skeleton.rs`   | the fixed `inkscape.svg` skeleton, variants, rectangles, canvas guides |
| `input.rs`      | finds and reads a hand-drawn input (artwork and guides)                |
| `production.rs` | `inkscape.svg` tree → `index.svg` tree                                 |
| `export.rs`     | Prettier, Inkscape PNG export, ImageMagick favicon                     |
| `print.rs`      | the PDF/X-1a of an asset on a print canvas (`usvg` + `pdf-writer`)     |
| `icon.rs`       | the icon asset                                                         |
| `background.rs` | the background asset, and fitting it to any canvas                     |

### Inputs

All in the brand repository's `source/generator/input/`. An input is drawn in the sharp corner
style (radius 0, `square`) and in **any color style with colors of its own**
(`black` or `white`); the generator finds which one by its path and reads the
colors with that style. Two inputs of one asset (two color styles) stop the
run. Inputs are the `add/template` version (artwork and guides visible).

| Input          | Path                                                                    | Without it                                         |
| -------------- | ----------------------------------------------------------------------- | -------------------------------------------------- |
| configuration  | `index.json`                                                            | the defaults (`input/default/index.json`, here)    |
| icon           | `icon/square/<black\|white>/brand/add/template/inkscape.svg`            | no icon                                            |
| background     | `background/square/<black\|white>/background/add/template/inkscape.svg` | the default (padded canvas filled with background) |
| name           | `name/index.txt` (`Sharadox`)                                           | no name                                            |
| product name   | `<product>/name/index.txt` (`design/name`: `Design`)                    | no product name                                    |
| descriptions   | `description/<language>/index.txt`, one folder per language             | no description                                     |
| email address  | `email/address/index.txt`                                               | no email address                                   |
| text separator | `text/separator/index/index.txt`                                        | the configured `separator` (`·`)                   |

- Sharadox does **not** pass a background input (user rule: don't pass an
  input that gives the same result as the default).
- Phrase inputs (`index.txt`, no trailing newline) are written in **title
  case without a full stop** (`Technologies That Simplify the World`); the
  generator makes every other casing from it. They are **copied to the
  output** (`source/name/index.txt`, `source/description/english/index.txt`).
- A phrase is any configured `phrases` entry: `input/<name>/index.txt`, or one
  `input/<name>/<item data>/index.txt` per item data folder (language).
- A phrase name may start with folders, kebab-case and separated by `/`: a
  product's phrase is `<product>/<phrase>` (`design/name`, the name of
  Sharadox Design), read from `input/design/name/index.txt` and written to
  `source/design/name/…`, the path grammar after the product unchanged. The
  configuration check refuses any other name.
- The Geist fonts are needed too, outside the repo (see Configuration).

### Configuration

`input/default/index.json` (in this repository) is the built-in default:
**Sharadox's** (compiled into the generator; `cargo run` rebuilds it).
A brand writes `source/generator/input/index.json` (in its own repository) with only what
differs; it is merged over the default as a JSON Merge Patch (RFC 7386):
objects merge key by key, `null` removes a key, lists and values replace. Every
name used must be defined, or the run stops. Sharadox has no
`input/index.json` (its values are the defaults).

| Key            | What it sets (Sharadox's default)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| -------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `fonts`        | font folder (`/usr/share/fonts/OTF`; `FONTS` env overrides)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   |
| `palettes`     | the color roles (`background`, `foreground`, `brand`, `middleground`)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| `guide`        | guide color (`#00ffff`)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| `editor`       | palettes of the Inkscape page and grid (`background`, `foreground`)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           |
| `colorStyles`  | each with `colors` per palette (`black`, `white`) and their print `cmyk` (percentages), or a `light`/`dark` pair (`inherit` = `white` + `black`)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| `cornerStyles` | name and radius (`square` 0, `rounded` 1, `circle` 2); one must have radius 0                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 |
| `typefaces`    | name, CSS family, font file with `{weight}` (`sans-serif` = Geist, the default; `monospace` = Geist Mono)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| `weights`      | name, CSS value, file part (`text` 400 Regular, `interactive` 500 Medium, `emphasis` 600 SemiBold)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| `padding`      | padding of the `padded` canvas (16), measured to a text's middle parts                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        |
| `canvases`     | ratio canvases and pixel sizes (`1x1` 1080², `16x9` 1920×1080, `9x16` 1080×1920); optional `assetWidth` (every asset on it that wide) and `print` (`bleed`, `safe`, `translucent` palette): a print canvas in millimeters (`business-card` 89×59)                                                                                                                                                                                                                                                                                                                                                                                             |
| `png`          | `longestSide` of `index.png` (1080)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           |
| `separator`    | default text separator (`·`)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| `icon`         | palette, corner styles, color styles, `exports`, `backgrounds` (per icon corner style; per canvas, the color styles)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          |
| `background`   | palette, corner styles, color styles, canvases, `exports`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| `phrases`      | per phrase (optional `labeled`, see `labeled.rs`; its `qr` has `code` (the drawing size), `display` (the size shown in labels), `padding`, radii and optional `assets`: the codes on their own): text `directions` (`left-to-right`, `right-to-left`, `top-to-bottom`, `bottom-to-top`: stacked letters; optional `reversed` makes the last two follow their direction; labels only on `left-to-right`), typefaces, weights, casings, color styles, palettes, `exports`, optional `backgrounds`. A phrase can be listed more than once: each entry is one variant set (all combinations of its lists); a folder two sets make is written once |
| `logotype`     | optional: phrase, palette, gap, `addGap`, `add` (phrases added below: a name, or `{ phrase, typefaces?, weights?, casings?, palettes? }` to keep only those variants), directions, icon corner styles, color styles, `exports`, `backgrounds` (like `icon`)                                                                                                                                                                                                                                                                                                                                                                                   |
| `print`        | the PDF/X-1a output intent (`FOGRA39`, registry `http://www.color.org`) and the `date` written in every PDF                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   |
| `characters`   | `exports` and optional `backgrounds` of the characters (their variants follow the phrases)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    |

`exports`: `png` (`index.png`; never on light/dark styles), `sizes` (extra
square PNGs) and `favicon` (sizes packed into `favicon.ico`), the last two on
square canvases only. `backgrounds`: `cornerStyles` (a list, or a list per
asset corner style for the icon), `canvases` (each canvas → the color
styles made on it, or `{ colorStyles, directions }` to make it only for
those logotype directions; a canvas left out gets no composition) and, for
the logotype, optional `directions` (only those logotype directions). A
`logotype.add` selection can have its own `backgrounds`, added to the
logotype's for the logotype with that phrase.

Sharadox's current choices (user rules, 2026-12-08), all in
`input/default/index.json`:

- Icon: `brand`; `square`, `rounded`, `circle`; `black`, `white`, `inherit`;
  PNG + 16/32/48/180/192/512 + favicon 16/32/48; on the `square` background;
  every canvas, but no `inherit` on 16x9 and 9x16.
- Backgrounds are `square` only (user rule, 2026-12-10): rounded and circle
  backgrounds (the icon's radius scaled up) were too alike to tell apart, and
  platforms crop icons into their own shapes. The generator can still make
  them: list them in `backgrounds.cornerStyles` or `background.cornerStyles`.
- Background: `background`; `square`; `black`, `white`; padded, 1x1,
  16x9, 9x16; PNG.
- Name: `sans-serif`, `emphasis` weight, `emphasis` casing (`Sharadox`),
  `black`, `white`, `brand`; every canvas.
- Product name (owner's decision, 2026-12-13): `design/name` (`Design`, for
  Sharadox Design, a Sharadox (free) Product), exactly the name's variants, so
  it is drawn like the logotype's name (typeface, weight, height, baseline).
- Description, two variant sets: `sans-serif`, `text` weight, `uppercase`,
  `black`, `white`; `middleground` with no backgrounds (the logotype's), and
  `foreground` on every canvas.
- Email address: `email/address/…`, `sans-serif`, `interactive` weight,
  `lowercase` (as typed), `black`, `white`, `foreground`; every canvas. Also `labeled`
  (`email/address/…/foreground/add/qr-code/…`): "Website" over the domain,
  "Email" under the whole address, each label being a QR code in a chip-styled
  box (`https://{domain}`, `mailto:{whole}`; see `labeled.rs`, which uses the
  `qrcode` crate). The box is `qr.code` (40) plus `qr.padding` (4) on each
  side.
- QR codes on their own (`labeled.qr.assets`; user rule, 2026-12-11), for use
  outside the cards: `<website|email>/qr-code/<code|box>/<square|rounded|circle>/<black|white>/foreground`;
  `code` = the code alone, at its drawing size (`qr.code` = 32×32, the icon's
  view box; user rule, 2026-12-12), no quiet zone; `box` = the code in its box,
  with the labels' padding, border and radii (49×49: the 48 box and half its
  1px border); PNG;
  backgrounds like the icon (`square`), `padded`, `1x1`, `16x9`, `9x16`. The
  dashed lines have no assets of their own.
- Logotype: the icon + the name, gap 8, `brand`; adds the descriptions 8 below
  (`add/description`); all 4 directions; `square`,
  `rounded`, `circle` (the icon's); `black`, `white`; PNG; backgrounds like
  the icon, every canvas.
- Characters: PNG; only what the phrases and the logotype need.
- Business card (user rules, 2026-12-10; for 360imprimir.pt, whose guide asks
  for 89×59 mm with 2 mm bleed, a 2 mm safe area, CMYK, PDF/X-1a:2001 and
  FOGRA39): front = the `left-to-right` logotype + the middleground uppercase
  description (both languages, all 3 icon corners), back = the QR-code email
  (all 3 corners); `black` and `white`; square background only; both 60 mm
  wide, so the QR codes (error correction L: 25×25 modules, drawn at 32 and shown at `qr.display` = 32 in a 48 box, padding 8; user rules, 2026-12-11/12: change the size on the card with `display`, never the drawing size) are 8 mm with 0.32 mm modules, boxes 12 mm. Each side is its own `index.pdf`. Print colors are what
  Illustrator's automatic conversion gives (user rule, 2026-12-11: design in
  RGB, convert like Illustrator): sRGB → FOGRA39 (`Coated_Fogra39L_VIGC_300`),
  relative colorimetric with black point compensation, whole percentages.
  `black`: background C72 M62 Y52 K100 (rich black), foreground/brand 0,
  middleground C31 M24 Y24 K20; `white`: foreground/brand K100 (pure black:
  small text and thin shapes on a light background stay crisp; user rule,
  2026-12-12), middleground C37 M31 Y29 K59. The profile is X-Rite's, so it is not in the
  repo; recompute them when a palette changes (see [Print colors](#print-colors)). On the card the
  15% lines and QR boxes become `middleground` (print has no transparency).

### Generated so far

- **Icon** (`icon.rs`): the artwork and the guide tree are copied from the
  input as drawn. Only the styling, transforms and viewBoxes change.
- **Background** (`background.rs`): the input is the padded background
  (64×64 = the 32×32 icon + the padding on every side). On another canvas
  (`place`), every rect covering the whole input (`background`, `border`)
  covers the whole canvas, and the centered circle (`safe-area`) keeps its
  share of the side, on square canvases only. Anything else in the input stops
  the generator with an error, until a rule for it is added.
- **Compositions** (`add/background/…`, `compose.rs`): each asset and the
  background are generated **individually** from their own inputs; a
  composition is made by **adding** them:
  - the canvas is the background placed for the asset's size, in the same
    color style and the configured corner style;
  - `index`: the asset's layer style; the background's elements first, with
    the background's own layer properties that differ moved onto them
    (`fill: {background}`), then the asset, transformed;
  - `template`: the asset's guides in a transformed group, then the
    background's guides (`border` stays last).
- **Corner styles**: see
  [Base unit and line thickness](#base-unit-and-line-thickness).
- **Text** (`text.rs`, `font.rs`):
  - Text separator (no trailing newline): `text/separator/index/index.txt` =
    the bare separator (input or `·`); `text/separator/index.txt` = with a
    space on each side: `·`.
  - Characters are **made as needed**: every character a phrase writes, only
    in the variants that phrase uses (typeface, weight, color style, palette),
    at `<character>/<text direction>/<typeface>/<weight>/[<lowercase|uppercase>]/<color style>/<palette>`
    (the text directions of the phrases that use it).
  - Phrases: `<phrase>/[<item data>/]<text
direction>/<typeface>/<weight>/<casing>/<color style>/<palette>`. The text
    direction (`directions` per phrase: `left-to-right`, `right-to-left`,
    `top-to-bottom`, `bottom-to-top`; see `text::placement`) is a folder even with one value, so the
    paths never change when more arrive (user rule, 2026-12-09). Every text has
    it: characters and the name inside the logotype too (user rule, 2026-12-09);
    only the directions used are generated. A letter folder is the lowercase
    letter (folders `S` and `s` would clash on case-insensitive file systems);
    the casing folder picks the case. Characters that cannot be a folder name
    are named (`NAMED` in `text.rs`: `.` = `full-stop`, `@` = `at-sign`) and
    have no casing folder; spaces have no ink and no asset. Characters get
    background compositions only if `characters.backgrounds` is set (Sharadox:
    none). Characters no longer needed anywhere are **deleted**.
  - Layout: glyphs are shaped with the font's kerning, without ligatures (every
    text is built from its characters; the editable `<text>` gets
    `font-variant-ligatures: none` when the font would join letters, like `fi`),
    by `rustybuzz` (the same shaping as Inkscape). The canvas is "fit-content":
    from the first glyph's ink start to the last glyph's ink end (exact curve
    extrema), 32 tall. A phrase is built from the character assets themselves,
    each at the ink position the layout gives it (same code everywhere).
  - The black files matched the human's manual letters and name (numbers
    within 0.00013, the old files' Inkscape rounding noise) before those were
    deleted from `source/old`.
- **Logotype** (`logotype.rs`, called from `text.rs` for each font and casing
  of its phrase): the icon (in the corner style) and the phrase drawn exactly
  as in their own assets, at
  `logotype/<direction>/[<item data>/]<text direction>/<typeface>/<weight>/<casing>/<corner style>/<color style>/<palette>` (the direction first, like any item data; user rule, 2026-12-08).
  - Layout, gap `g` (8): `left-to-right` = icon, then the phrase at
    `translate(wi+g 0)`; `right-to-left` = the phrase, then the icon at
    `translate(wn+g 0)`; both `wi+g+wn` wide, as tall as the taller part (the
    other centered). `top-to-bottom` = the icon, the phrase at
    `translate(0 hi+g)`; `bottom-to-top` = the phrase, the icon at
    `translate(0 32+g)`; both as wide as the wider part (the other centered,
    e.g. the icon at `(wn−32)/2`), `hi+g+32` tall.
  - `index`: the phrase's layer style (font trio, fill, stroke); a `g`
    labeled with the phrase (`name`, translated if needed) holding the
    phrase's hidden letters and editable text, then the icon element,
    translated if needed, with the icon's own properties that differ
    (`fill-rule: evenodd`) on it.
  - `template`: the phrase's guides in a `g` labeled with the phrase, the
    icon's guides in a `g` labeled `icon` (each translated like its
    artwork), then the `border` of the whole logotype.
  - Added phrases (`add`, Sharadox: the descriptions; user rules,
    2026-12-08): `…/<palette>/add/<phrase>/[<item data>/]<text direction>/<typeface>/<weight>/<casing>/<same color style>/<its palette>`,
    then their own `add/background/…`. The phrase is scaled to the
    logotype's width (`scale(wl / wp)`) and placed `addGap` (8) below it
    (`bottom-to-top`: above it). `index`: the logotype's layer style; a `g`
    labeled `logotype` (translated in `bottom-to-top`), then a `g` labeled
    with the phrase, `translate(0 y) scale(s)`, with its own style
    properties that differ (font trio kept together; e.g. `font-weight:
400`, `fill: {middleground}`). `template`: the logotype's guides, the
    phrase's (stroke width `0.05 / s`, so it stays 0.05 on screen), then the
    border of the whole.
  - Checked against the human's manual Sharadox logotypes (all 4
    directions): same structure, numbers within rounding, before those were
    deleted from `source/old`.
- Check: the generated `black` `inkscape.svg` files were byte-identical to the
  human's manual files before those were deleted from `source/old`. Since
  then, on the user's request, `fill-rule: evenodd` sits on the composition
  `index` layer instead of on the icon path (it renders the same).

### Adding a new asset type

1. Ask the user for the input and the exact list of variants wanted. Ask
   before acting.
2. Put the input under `source/generator/input/<its path>`. Do not change the
   user's original.
3. Add its settings to `config.rs` and `input/default/index.json` (variants,
   exports, backgrounds), a module like `icon.rs`, and add it to `GENERATED`
   and to `main.rs`.
4. If the brand has manual versions of it, check the generated `black`
   `inkscape.svg` files against them. They should match unless the user asked
   for a change. Look at a few PNGs.
5. Run twice and compare checksums (deterministic), then run
   `cargo fmt` and `cargo clippy`.
6. Delete the manual versions (with the user's OK), update this file, commit.

## SVG skeleton (`inkscape.svg`)

```svg
<svg
	xmlns="http://www.w3.org/2000/svg"
	viewBox="0 0 W H"
	xmlns:inkscape="http://www.inkscape.org/namespaces/inkscape"
	xmlns:sodipodi="http://sodipodi.sourceforge.net/DTD/sodipodi-0.dtd"
>
	<sodipodi:namedview …editor settings… >
		<inkscape:grid … />
	</sodipodi:namedview>
	<g
		style="…"
		inkscape:groupmode="layer"
		inkscape:label="index"
		inkscape:highlight-color="{foreground}"
	>…artwork…</g>
	<g
		style="…"
		inkscape:label="template"
		inkscape:highlight-color="#00ffff"
		sodipodi:insensitive="true"
	>…guides…</g>
</svg>
```

- The editor settings (`sodipodi:namedview` and its `inkscape:grid`) are
  **read from the input** (`input.rs`), so an edit there (e.g. grid opacity)
  reaches every generated file on the next run. Only the colors change per
  color style: `pagecolor` and `inkscape:deskcolor` take the background
  palette, and the grid `color` and `empcolor` take the foreground palette.
- Edit the input, never a generated file: generated folders are rebuilt on
  every run.
- The `index` layer is the artwork. When it is empty it is written as
  `></g>`.
- The `template` group holds the guides. It is **not** an Inkscape layer (no
  `inkscape:groupmode`), and it is locked (`sodipodi:insensitive`).
- Labels use kebab-case (`horizontal-center`, `safe-area`).

### Attribute order (on every element)

1. Geometry, always written, including zeros:
   - `rect`: `x y width height rx ry`;
   - `circle`: `cx cy r`;
   - `line`: `x1 y1 x2 y2`;
   - `path`: `d`;
   - `text`: `x y`.
2. `transform`
3. `style` (in `index.svg`: `class`, then the presentation attributes)
4. `inkscape:groupmode`
5. `inkscape:label`
6. `inkscape:highlight-color`
7. `sodipodi:insensitive`

### Style property order

```
?display?, ?font-family?, ?font-weight?, ?font-size?, fill, ?fill-rule?, stroke, stroke-width
```

- `?x?` means: include it only when needed. `fill`, `stroke` and
  `stroke-width` are mandatory on the layer-level `index` and `template`
  groups.
- When the item contains text, the 3 font properties `font-family`,
  `font-weight` and `font-size` always appear together, on the `index` layer.
- **Styling goes on the highest element possible.** In `inkscape.svg` that is
  the `index` layer and the `template` group, never `<svg>`, because the
  Inkscape GUI ignores styles there. Inner elements carry only the overrides
  they need: `style="display: none"`, `style="fill: {background}"`,
  `style="stroke-width: 0.05"`.
- Layer styles by kind:
  - Text `index` layer:
    `font-family: Geist; font-weight: 600; font-size: 22px; fill: …; stroke: none; stroke-width: 0`.
    Monospace uses `font-family: Geist Mono`.
  - Icon `index` layer (alone and in compositions):
    `fill: {brand}; fill-rule: evenodd; stroke: none; stroke-width: 0`.
  - Background `index` layer: `fill: {background}; stroke: none; stroke-width: 0`.
  - `template` group: `fill: none; stroke: #00ffff; stroke-width: 0.05`.
    On 1080-based canvases the stroke width is `calc(0.05 * 33.75)`.

### Numbers

- Keep full precision, exactly as computed. Never round by hand. The
  generator's `number()` writes up to 12 decimals and trims trailing zeros:
  `16.875`, `270`, `1.6875`.
- Transforms are written `translate(x y) scale(s)`, separated by spaces, never
  commas. A translate of 0 on an axis is still written: `translate(40 0)`.
- Paths use absolute, spaced commands: `M 0 16 L 32 16`.
- Colors in `inkscape.svg` are lowercase 6-digit hex.

## `index.svg` format

The generator makes it directly from the `inkscape.svg` tree, without an
Inkscape export (`production.rs`):

- The root keeps only `xmlns` and `viewBox`, with no width or height.
- The editor settings and every `inkscape:`, `sodipodi:` and `xmlns:`
  attribute are removed.
- Guides are `<line>`s, never `<path>`s. `inkscape.svg` draws each straight
  guide twice, a hidden `<line>` plus a `<path>`, only because Inkscape can
  edit paths but not lines. `index.svg` keeps the line (made visible) and
  drops the path.
- Other hidden elements (`display: none`) are removed, such as the hidden
  layer. For text, the outline paths will be kept instead of the `<text>`.
- `style` becomes SVG presentation attributes, in the same order:
  `fill="rgb(255 255 255)" fill-rule="evenodd" stroke="none" stroke-width="0"`.
- Colors are written as `rgb(r g b)`, with spaces and no commas. `calc(a * b)`
  is evaluated (`1.6875`).
- `x`, `y`, `rx` and `ry` are always present, even when they are 0.
- **A `<g>` is kept only when it is needed to select a part of the asset.**
  - When both the `index` and `template` groups are present (`add/template`),
    both are kept, so each can be selected on its own.
  - When only one is left, it is dropped and its attributes move up to
    `<svg>` (the highest element possible).
  - An empty `index` or `template` group is dropped.
  - **Any other `<g>` with exactly one child is removed.** Its attributes
    move down to that child: the group's `transform` goes before the child's,
    and the child's own presentation values win. Groups with several children
    are kept, even without attributes.
- **`inherit`**: this is the only file of an `inherit` folder.
  - `<style>` is used only for what strictly needs CSS: the style colors.
    Everything else stays SVG attributes.
  - No classes or ids. Rules target the highest element possible: `:root` by
    default, otherwise a structural selector such as `:root > rect` or
    `:root > g:first-of-type > rect`.
  - The `white` rules come first, then the `black` rules inside
    `@media (prefers-color-scheme: dark)`. Every rule, and the media query, is
    separated from the previous one by a blank line, inside the media query
    too.

## Colors

| Palette        | `black` (dark, default) | `white` (light) |
| -------------- | ----------------------- | --------------- |
| `background`   | `#000000` (0 0 0)       | `#ffffff`       |
| `foreground`   | `#ffffff` (255 255 255) | `#000000`       |
| `brand`        | `#ffffff` (255 255 255) | `#000000`       |
| `middleground` | `#a1a1a1` (161 161 161) | `#5e5e5e`       |

- Template guides use `#00ffff` in every color style. It is not a palette.
- `brand` is the color the icon is drawn in. Sharadox's brand color has the
  same values as `foreground`, but it is its own palette: the icon is
  identified as `brand` (folder and token), never `foreground`. When two
  palettes share a value, an input's colors are read as the palette in its
  own path (`input::read`'s `palette`).
- `inherit` = `white` by default, `black` in dark mode.
- On the user's naming, colors are written in CSS as, for example:
  - `foreground-color-rgb 255 255 255`
  - `foreground-color rgb(255 255 255)`
  - `foreground-transparent-color rgb(255 255 255 / 15%)`

## Geometry

### Base unit and line thickness

- The base is the **icon: viewBox `0 0 32 32`**. Everything else is built by
  adding to it.
- Drawn lines have a thickness of **4**, so a dot is 4×4.
- Corner style radius, applied to **external corners only**, never internal
  ones:
  - `square` = 0;
  - `rounded` = 1;
  - `circle` = 2, which makes a 4×4 dot a circle.

- Inputs are drawn `square`; the generator makes `rounded` and `circle`
  (`corner.rs`):
  - artwork paths: every external corner (its inside is filled, tested with
    the even-odd rule) becomes an arc tangent to both edges
    (`A r r 0 0 1 x y`); internal corners (holes, the center pinch) stay
    sharp;
  - input paths may use `M`, `L`, `A` (circular, not rotated:
    `A r r 0 large sweep x y`) and `Z`. Input arcs are kept as they are; a line tangent to
    an arc is a smooth joint, not a corner. An external corner next to an arc
    is not supported (the generator panics);
  - when the arcs at both ends of an edge don't fit on it, both radii shrink
    by the same factor so the arcs meet exactly. On the icon this happens in
    `circle` on the short bar ends (2.83 long): the radius there is about
    1.92 or 1.9998;
  - guides: every `rect` shape gets `rx`/`ry` = the radius, except `border`,
    which delimits the element's canvas, not its shape. Lines and circles
    don't change.
- The icon has all 3 corner styles; the background can have them too
  (Sharadox: `square` only). The background's own shapes (its `background` rect, not `border`)
  get `rx`/`ry` = the corner style radius × the scale the background's own
  asset (the 32×32 icon) has on that canvas: 1/2 on the padded canvas and
  16.875/33.75 on `1x1`, `16x9` and `9x16`. It does not depend on what is
  placed on it, so every asset gets the same background.
- **Pairings:** `backgrounds.cornerStyles` picks the background corner styles:
  a list, or a list per asset corner style (for example `rounded` →
  `square`, `rounded`); always in the same color style. Sharadox: `square`
  only, for every asset (user rule, 2026-12-10).

- The current Sharadox icon is one `path` labeled `icon`, using
  `fill-rule: evenodd`. It is in the generator input.

### Backgrounds and the display-asset hierarchy

1. The **icon** is 32×32.
2. **Padded canvas** (`background/square/…`, no ratio): canvas = asset + **16
   on every side**, and the asset is placed at `translate(16 16)` with no
   scale. The icon on it gives 64×64, which is the base "display asset" and
   defines the **minimum padding** every display asset must have.
3. **Display assets in the default ratios**:

   | Ratio  | Canvas    |
   | ------ | --------- |
   | `1x1`  | 1080×1080 |
   | `16x9` | 1920×1080 |
   | `9x16` | 1080×1920 |
   - README rule: the asset is as large as possible without exceeding 50% of
     the background width or height.
   - `s = min((W/2)/w, (H/2)/h)`, then
     `translate((W − w·s)/2 (H − h·s)/2) scale(s)`.
   - Example: the icon on 16x9 is `translate(690 270) scale(16.875)`.
   - Guide stroke on these canvases is `calc(0.05 * 33.75)` (33.75 = 1080/32).
     The scaled guide group inside resets it with `style="stroke-width: 0.05"`.

4. **Print canvases** (`business-card`): the canvas in millimeters, bleed
   included (89×59 = 85×55 + 2 on every side); every asset is placed at the
   configured width (60), centered, and must stay inside the safe area (bleed
   - safe margin from the edge; the run stops otherwise). The template gets
     `trim` (the cut line) and `safe` guide rects before `border`. Translucent
     strokes and fills take the canvas's `translucent` palette, opaque. The
     main variant also gets `index.pdf` (`print.rs`): PDF/X-1a:2001, PDF 1.3,
     `MediaBox` = `BleedBox` = the page, `TrimBox` = the cut line,
     `DeviceCMYK` only (each palette's `cmyk`; any other color, transparency,
     image or text stops the run), the FOGRA39 output intent (named, not
     embedded), fixed dates and a content-hash ID (the same file every run).

- **safe-area**: a guide circle on square background canvases only, centered,
  with r = 3/8 of the side: `r="24"` on 64×64 and `r="405"` on 1080×1080. The
  icon alone has none.
- The background alone holds
  `<rect x="0" y="0" width="W" height="H" rx="0" ry="0" inkscape:label="background"/>`
  in an `index` layer filled with `{background}`.

### Composition layout (`add/background/…`)

```svg
<g style="fill: {brand}; fill-rule: evenodd; stroke: none; stroke-width: 0" inkscape:groupmode="layer" inkscape:label="index" …>
	<rect … style="fill: {background}" inkscape:label="background" />
	<path d="…" transform="…" inkscape:label="icon" />
	<!-- or, for a logotype or name: <g transform="…" inkscape:label="logotype|name">…</g> -->
</g>
<g style="<template style for the canvas>" inkscape:label="template" …>
	<g transform="<same transform>" style="stroke-width: 0.05" inkscape:label="<asset>">…asset guides…</g>
	<circle … inkscape:label="safe-area" />   <!-- square canvases only -->
	<rect … inkscape:label="border" />
</g>
```

- The `index` layer keeps the asset's own layer style, `fill-rule` included
  (it changes nothing on the background rect).
- The background rect is first and overrides `fill`.
- The icon and its background always share the color style; the corner
  styles pair as described in [Corner styles](#base-unit-and-line-thickness);
  the icon uses `brand` and the background uses `background`.
- On the padded canvas the transform is just `translate(16 16)`, with no
  `style` on the guide group.

### Guide trees (template group content)

Guides are drawn twice: a hidden
`<line … style="display: none" inkscape:label="index"/>` followed by
`<path d="M … L …" inkscape:label="index"/>`.

- **Icon guides**: taken from the input as drawn:
  - `line/diagonal/{horizontal, vertical, index}/{down, up}`;
  - `line/horizontal-center`;
  - `line/vertical-center`;
  - `shape/{in, out}/{horizontal-rectangle, vertical-rectangle, circle, square}`;
  - `rect` `border`.
- **Text guides**:
  `line/{horizontal-down, horizontal-center, horizontal-up}`, then `rect`
  `border`.
- Compositions nest each part's guide tree in a `g` labeled with that part
  (`icon`, `name`, `logotype`). The canvas's own `safe-area` and `border` come
  last. `border` is always the last element.

## Text

- `font-size: 22px`, baseline `y="24"`, line box height 32. Guides: lines at
  y = 24 (`horizontal-down`), 16 (`horizontal-center`) and 8
  (`horizontal-up`), then the `border`.
- `inkscape.svg`: the editable `<text>` gets a negative `x` equal to the left
  side bearing, so the ink starts at x = 0 (`<text x="-1.166" y="24">` for
  `S` in Geist 600). Next to it, the outline `<path … style="display:
none">` with the same label: the production version. Both are labeled
  with the character (`S`, `s`, `full-stop`).
- The name: a hidden per-letter breakdown (the character assets, from
  **last to first**, each in `<g transform="translate(<x> 0)"
inkscape:label="<character>">`; the first has no transform), then the
  visible full `<text … inkscape:label="name">`.
- `index.svg`: no `<text>`. Each `<text>` is dropped and the hidden outline
  next to it is shown (`production.rs`, `outlines`); font properties go.
- On a background, an asset with several top elements (the name) is wrapped
  in `<g transform="…" inkscape:label="name">`; a single one (the icon path)
  takes the transform itself.

## Formatting

`cargo fmt` (tabs, width 80, `rustfmt.toml`) and `cargo clippy` with no
warnings. Everything else (Markdown, JSON, YAML) is formatted with the
organization's Prettier configuration (`prettier.config.mjs`): `pnpm format`
writes both, `pnpm format:check` checks both. The license texts in
`source/license/` come from the license repository as they are.

## Checklist: verifying

- `pnpm verify` passes (`cargo fmt --check`, Prettier, `cargo clippy`,
  `cargo test`).
- A full run on every brand (`sharadox-brand`, `micael-pires-brand`, each in
  its own worktree) finishes with no error and leaves
  `git status` there empty (unless the change is meant to change the output),
  and a second run is byte-identical.
- To test a brand configuration, commit first, add a temporary
  `source/generator/input/index.json` in the brand repository, run with
  `--no-image`, inspect, then remove it and restore with `git checkout` and
  `git clean`.

## Playbook (how-to and gotchas, moved from the local agent memory, 2026-12-12)

### Adding or changing an asset

1. Ask the user all open questions first, in one numbered list with a
   proposed default for each (the user answers in batches, "1. ok 2. …").
   Don't over-explain with numbers.
2. A worktree per repository touched, on the same `<feature>.development`
   branch (`sharadox worktree-create <repository> <feature>`): a generator
   change and a brand change are two pull requests in two repositories. Run
   the generator from the generator's worktree on the brand's worktree.
3. Brand choices go in `input/default/index.json` (Sharadox) or the brand's
   `source/generator/input/index.json`, never in Rust, when config can do it.
4. Iterate with `-- --no-image`, then a full run. Run the generator with its
   output to a file (`> run.log 2>&1`), never piped into a filter that can
   exit early: a SIGPIPE killed a run mid-export once (rerun to recover).
5. Verify: `cargo fmt`, `cargo clippy --release -- -D warnings`, Prettier
   `--check` **without a pipe** before committing (`… | tail -1 && git commit`
   does not stop on failure), `prettier --write` after every doc edit; rerun
   on every brand and expect `git status` clean except the intended change;
   look at a preview.
6. `ship`, `check`, `merge` each repository (see [Merging](#merging-github)),
   regenerate, report.

### Previews

- `index.svg`: `rsvg-convert -w 900 -b black <file> -o out.png` (Inkscape
  and ImageMagick render it blank: they can't read `rgb(r g b)`).
- `inkscape.svg`: `inkscape <file> --export-type=png --export-filename=out.png --export-width=1200 --export-background=black`.
- PDFs: `pdftoppm -r 300 -png -singlefile <pdf> out`; `pdfinfo -box` (PDF
  1.3, TrimBox inside the bleed, PDF/X subtitle); grep the content for color
  operators (only `k`/`K`; values like `0 0 0 1 k`).
- Parallel `inkscape` runs crash with `Gio::DBus::Error`: export.rs gives
  each a unique `--app-id-tag` and retries.

### Image cache

- A run moves the old generated folders to the cache
  (`~/.cache/sharadox-brand-generator/image-cache/<brand folder>`) and reuses
  PNGs whose `inkscape.svg` is unchanged, so only new or changed assets are
  exported.
- A `--no-image` run deletes the PNGs. Before the next full run, restore the
  unchanged ones from git so the cache can reuse them.
- A crashed run leaves the cache holding the old output; the next run keeps
  it. Don't delete it by hand.

### Merging (GitHub)

- Direct pushes to `index`/`development` are rejected by the organization's
  ruleset; changes arrive only through pull requests, which merge when the
  checks "Branch flow" and "Verify" pass. The tool does it all with the
  Sharadox Automation GitHub App's short-lived tokens: `ship <repository>
--title "…"` from the worktree (formats, runs the checks, commits, pushes,
  opens the pull request), `check <branch> <repository>`, `merge <repository>
<branch>` (squash into `development`, then removes the worktree). Taking
  `development` to `index` waits for the owner's word.
- Two feature branches at once: check conflicts with `git merge-tree
--write-tree --name-only A B`; merge the first, rebase the second on the
  new `development`, regenerate, push again, then merge.

### Print colors

- CMYK values are what Illustrator's automatic conversion gives (user rule,
  2026-12-11): sRGB → FOGRA39 with relative colorimetric intent and black
  point compensation, rounded to whole percentages, with the profile
  `Coated_Fogra39L_VIGC_300.icc` from color.org (X-Rite copyright: never
  commit it; download it when needed). They were computed with Python
  Pillow's `ImageCms`; Python is not allowed in the repositories, so the
  next recompute needs another way (see [Open items](#open-items)).
- Exception (user rule, 2026-12-12): the `white` color style's foreground
  and brand are pure black K100, so small text and QR codes on light cards
  stay crisp (no misregistration fringes). Rich black stays for the black
  card's large background. Possible follow-up offered, not decided: the
  white style's gray (C37 M31 Y29 K59) as black ink only.
- Per-asset checks such as the safe area belong in `compose`, not in
  `transform` (`background::place` also uses `canvas.transform`).

## Open items

- The CMYK recompute (print colors) used Python Pillow `ImageCms`; it needs a
  non-Python way when a palette next changes (for example a small Rust
  command with a color management crate, or LittleCMS's `transicc`). Not
  built yet.
- Generator goal (owner, 2026-12-10): able to make every combination of every
  axis, with the brand configuration opting in or out; not started.
- Right-to-left text is not marked `direction: rtl` inside the SVG.
