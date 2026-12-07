# colorsys

[![crates.io][crates-badge]][crates.io]
[![docs.rs][docs-badge]][docs.rs]
[![CI][ci-badge]][ci]
[![MSRV][msrv-badge]][rust-version]
[![downloads][downloads-badge]][crates.io]
[![license][license-badge]][license]

<p align="center">
  <img src="https://raw.githubusercontent.com/emgyrz/colorsys.rs/master/assets/readme/hue-oklch.svg" alt="Orange with its hue rotated in Oklch in steps of 5 degrees">
  <br>
  <sub><code>Oklch::from(orange).rotate_hue(deg)</code>, <code>deg</code> from 0 to 355 in steps of 5</sub>
</p>

**Simple API for colors: parse, convert, transform.**

RGB, HSL, Oklab, Oklch, CMYK and ANSI 256; CSS strings and named colors.
No `unsafe`, no required dependencies, `no_std`. Maintained since 2019.

[Documentation][docs.rs] · [Changelog][changelog] · [crates.io][crates.io]

## Install

```sh
cargo add colorsys
```

Requires Rust 1.85 or newer.

## Quick start

```rust
use colorsys::{Hsl, Rgb};

let orange: Rgb = "#ff8000".parse().unwrap();
assert_eq!(Hsl::from(orange).to_css_string(), "hsl(30,100%,50%)");

let pale_blue = orange.rotate_hue(180.0).lighten(30.0).saturate(-40.0);
assert_eq!(pale_blue.to_hex_string(), "#adcceb");
```

## Features

- **Color models:** RGB, HSL, CMYK, the perceptual Oklab and Oklch, all with
  alpha, and ANSI 256 terminal colors; `From` / `Into` between them.
- **Parsing** of hex, `rgb()`, `hsl()`, `oklab()`, `oklch()` (CSS Color 4
  syntax included) and the CSS named colors, 148 and `transparent`.
- **Transformations** that chain: lighten, saturate, rotate hue, grayscale,
  invert, mix.
- WCAG **contrast** and **distance** between colors as the eye sees it.
- **`const`** colors, hex included; **`no_std`** and optional **`serde`**.

## Parsing, output and conversion

`Rgb` reads any of the formats; the other types read their own.

```rust
use colorsys::{Cmyk, Oklch, Rgb};

let colors: Vec<Rgb> = [
  "#ff8000",
  "rgb(255 128 0 / 50%)",
  "hsl(30deg 100% 50%)",
  "darkorange",
]
.iter()
.map(|s| s.parse().unwrap())
.collect();
assert_eq!(colors[1].to_css_string(), "rgba(255,128,0,0.5)");
assert_eq!(colors[1].to_hexa_string(), "#ff800080");
assert_eq!(colors[3].to_u8(), [255, 140, 0]);

let oklch = Oklch::from(colors[0]);
assert_eq!(oklch.to_css_string(), "oklch(0.7319 0.1858 52.98)");
let cmyk: Cmyk = colors[0].into();
assert_eq!(cmyk.to_css_string(), "device-cmyk(0% 50% 100% 0%)");
```

## Transformations

Every transformation returns a new color, so they can be chained; `with_*`
methods set one unit the same way.

```rust
use colorsys::Rgb;

let accent = Rgb::from([255, 128, 0]);
let overlay = accent.lighten(20.0).with_alpha(0.5);
assert_eq!(overlay.to_css_string(), "rgba(255,179,102,0.5)");
```

|    | Code | Result |
|----|------|--------|
| ![#ff8000](https://raw.githubusercontent.com/emgyrz/colorsys.rs/master/assets/readme/swatch-ff8000.svg) | `accent` | `#ff8000` |
| ![#ffb366](https://raw.githubusercontent.com/emgyrz/colorsys.rs/master/assets/readme/swatch-ffb366.svg) | `accent.lighten(20.0)` | `#ffb366` |
| ![#994d00](https://raw.githubusercontent.com/emgyrz/colorsys.rs/master/assets/readme/swatch-994d00.svg) | `accent.lighten(-20.0)` | `#994d00` |
| ![#bf8040](https://raw.githubusercontent.com/emgyrz/colorsys.rs/master/assets/readme/swatch-bf8040.svg) | `accent.saturate(-50.0)` | `#bf8040` |
| ![#00ff80](https://raw.githubusercontent.com/emgyrz/colorsys.rs/master/assets/readme/swatch-00ff80.svg) | `accent.rotate_hue(120.0)` | `#00ff80` |
| ![#808080](https://raw.githubusercontent.com/emgyrz/colorsys.rs/master/assets/readme/swatch-808080.svg) | `accent.grayscale()` | `#808080` |
| ![#007fff](https://raw.githubusercontent.com/emgyrz/colorsys.rs/master/assets/readme/swatch-007fff.svg) | `accent.invert()` | `#007fff` |
| ![#adcceb](https://raw.githubusercontent.com/emgyrz/colorsys.rs/master/assets/readme/swatch-adcceb.svg) | `accent.rotate_hue(180.0).lighten(30.0).saturate(-40.0)` | `#adcceb` |

Lightness and saturation above are those of HSL, as in CSS preprocessors. HSL
is not even to the eye: rotating the hue of orange turns it into bright
yellow and cyan, then into dark blue.

![orange.rotate_hue(deg) in HSL](https://raw.githubusercontent.com/emgyrz/colorsys.rs/master/assets/readme/hue.svg)

In Oklch, the polar form of the perceptual Oklab, lightness and colorfulness
stay as they are:

![Oklch::from(orange).rotate_hue(deg)](https://raw.githubusercontent.com/emgyrz/colorsys.rs/master/assets/readme/hue-oklch.svg)

```rust
use colorsys::{Oklch, Rgb};

let orange = Rgb::from([255, 128, 0]);
assert_eq!(orange.rotate_hue(120.0).to_hex_string(), "#00ff80");

let teal = Rgb::from(Oklch::from(orange).rotate_hue(120.0));
assert_eq!(teal.to_hex_string(), "#00c89e");
```

## Themes

Colors can be constants, hex too: a string that is not hex is a compile
error. `contrast_ratio` checks that text is readable on its background.

```rust
use colorsys::Rgb;

const BG: Rgb = Rgb::from_hex_const("#1e1e2e");
const TEXT: Rgb = Rgb::from_hex_const("#cdd6f4");
const OVERLAY: Rgb = BG.with_alpha(0.8);

assert!(TEXT.contrast_ratio(&BG) >= 4.5); // WCAG AA for text
assert_eq!(OVERLAY.to_css_string(), "rgba(30,30,46,0.8)");
```

## Gradients

`mix` blends two colors like CSS `color-mix()`. In sRGB the middle of red
and green is a dull olive; in Oklab it is as bright as the ends.

![red.mix(green, t) in sRGB](https://raw.githubusercontent.com/emgyrz/colorsys.rs/master/assets/readme/mix-srgb.svg)

![red.mix(green, t) in Oklab](https://raw.githubusercontent.com/emgyrz/colorsys.rs/master/assets/readme/mix-oklab.svg)

```rust
use colorsys::{Oklab, Rgb};

let red = Oklab::from(Rgb::from([255, 0, 0]));
let green = Oklab::from(Rgb::from([0, 255, 0]));
let gradient: Vec<String> = (0..=4)
  .map(|i| Rgb::from(red.mix(green, i as f64 / 4.0)).to_hex_string())
  .collect();
assert_eq!(gradient[2], "#d0a800");
```

## Nearest color

`distance` tells how different two colors look (ΔEOK of CSS Color 4): `0.0`
for the same color, `1.0` from black to white, below about `0.02` too close
to tell apart.

```rust
use colorsys::Rgb;

let palette = ["#1e1e2e", "#f38ba8", "#a6e3a1", "#89b4fa"];
let palette = palette.map(Rgb::from_hex_const);
let salmon = Rgb::from_hex_const("#ff8c69");
let nearest = palette
  .iter()
  .min_by(|a, b| salmon.distance(a).total_cmp(&salmon.distance(b)))
  .unwrap();
assert_eq!(nearest.to_hex_string(), "#f38ba8");
```

## Terminal colors

`Ansi256` picks the closest of the 256 colors of terminal emulators.

```rust
use colorsys::{Ansi256, Rgb};

let code = Ansi256::from(Rgb::from([255, 128, 0])).0;
assert_eq!(code, 208);
println!("\x1b[38;5;{code}mOrange text\x1b[0m");
```

## Examples

Runnable programs in [`examples/`][examples]:

- [`palette`][example-palette] builds a palette from one color, given as hex,
  `rgb()`, `hsl()` or a name: shades, harmonies, a gradient and muted colors,
  made in Oklch and in HSL side by side, and the readable text color on it.
- [`terminal`][example-terminal] defines a terminal theme as `const` colors and
  prints each one in 24-bit and in the closest ANSI 256 color, with its
  contrast to the background.

```sh
cargo run --example palette -- "#3b82f6"
cargo run --example terminal
```

## Cargo features

| Feature | Default | Description                                                                          |
|---------|---------|--------------------------------------------------------------------------------------|
| `std`   | yes     | Without it the crate is `no_std` (needs `alloc`).                                    |
| `libm`  | no      | Without `std`: math for `Oklab`, `Oklch`, luminance, contrast, distance, linear RGB. |
| `serde` | no      | `Serialize` / `Deserialize` for every color type. Works without `std`.               |

For `no_std` with Oklab, Oklch:

```toml
[dependencies]
colorsys = { version = "1", default-features = false, features = ["libm"] }
```

## License

[MIT][license]

[crates.io]: https://crates.io/crates/colorsys
[docs.rs]: https://docs.rs/colorsys
[changelog]: https://github.com/emgyrz/colorsys.rs/blob/master/CHANGELOG.md
[ci]: https://github.com/emgyrz/colorsys.rs/actions/workflows/tests.yml?query=branch%3Amaster
[license]: https://github.com/emgyrz/colorsys.rs/blob/master/LICENSE
[examples]: https://github.com/emgyrz/colorsys.rs/tree/master/examples
[example-palette]: https://github.com/emgyrz/colorsys.rs/blob/master/examples/palette.rs
[example-terminal]: https://github.com/emgyrz/colorsys.rs/blob/master/examples/terminal.rs
[rust-version]: https://blog.rust-lang.org/2025/02/20/Rust-1.85.0/
[crates-badge]: https://img.shields.io/crates/v/colorsys.svg
[docs-badge]: https://img.shields.io/docsrs/colorsys
[ci-badge]: https://github.com/emgyrz/colorsys.rs/actions/workflows/tests.yml/badge.svg?branch=master
[msrv-badge]: https://img.shields.io/badge/rust-1.85%2B-orange.svg
[downloads-badge]: https://img.shields.io/crates/d/colorsys.svg
[license-badge]: https://img.shields.io/crates/l/colorsys.svg
