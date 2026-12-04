# colorsys

[![crates.io][crates-badge]][crates.io]
[![docs.rs][docs-badge]][docs.rs]
[![CI][ci-badge]][ci]
[![MSRV][msrv-badge]][rust-version]
[![downloads][downloads-badge]][crates.io]
[![license][license-badge]][license]

<p align="center">
  <img src="https://raw.githubusercontent.com/emgyrz/colorsys.rs/master/assets/readme/hue.svg" alt="Orange with its hue rotated in steps of 5 degrees">
  <br>
  <sub><code>orange.rotate_hue(deg)</code>, <code>deg</code> from 0 to 355 in steps of 5</sub>
</p>

**Easy color conversion and manipulation for Rust: RGB, HSL, CMYK and ANSI 256
colors, hex and CSS strings. No required dependencies, works without `std`.**

[Documentation][docs.rs] · [Changelog][changelog] · [crates.io][crates.io]

## Install

```sh
cargo add colorsys
```

Requires Rust 1.88 or newer.

## Quick start

```rust
use colorsys::{Hsl, Rgb};

let orange: Rgb = "#ff8000".parse().unwrap();
assert_eq!(Hsl::from(orange).to_css_string(), "hsl(30,100%,50%)");

let pale_blue = orange.rotate_hue(180.0).lighten(30.0).saturate(-40.0);
assert_eq!(pale_blue.to_hex_string(), "#adcceb");
```

## Features

- **Color models:** RGB, HSL, CMYK, all with alpha, and ANSI 256 terminal colors.
- **Conversion** between every pair of them with `From` / `Into`.
- **Parsing** of hex (`#f80`, `#ff8000cc`), `rgb()`, `rgba()`, `hsl()`, `hsla()`.
- **Output** as hex, CSS strings, `[u8; 3]`, `[u8; 4]`, `[f64; 4]` and ratios
  `0.0..=1.0`.
- **Transformations** that chain: lighten, saturate, rotate hue, grayscale,
  invert, opacify, and `with_*` to set one unit (`with_alpha(0.5)`).
- **Constants:** constructors, getters and `with_*` are `const fn`, so
  palettes and themes can be `const`.
- **Forgiving values:** out-of-range units are clamped and hue wraps around
  instead of failing.
- **`no_std`** and optional **`serde`** support, no other dependencies.

## Transformations

Every transformation returns a new color, so they can be chained; `with_*`
methods set one unit the same way. Colors can be constants.

```rust
use colorsys::Rgb;

const ORANGE: Rgb = Rgb::new(255.0, 128.0, 0.0);

let overlay = ORANGE.lighten(20.0).with_alpha(0.5);
assert_eq!(overlay.to_css_string(), "rgba(255,179,102,0.5)");
```

In the table `orange` is `ORANGE`:

|    | Code | Result |
|----|------|--------|
| ![#ff8000](https://raw.githubusercontent.com/emgyrz/colorsys.rs/master/assets/readme/swatch-ff8000.svg) | `orange` | `#ff8000` |
| ![#ffb366](https://raw.githubusercontent.com/emgyrz/colorsys.rs/master/assets/readme/swatch-ffb366.svg) | `orange.lighten(20.0)` | `#ffb366` |
| ![#994d00](https://raw.githubusercontent.com/emgyrz/colorsys.rs/master/assets/readme/swatch-994d00.svg) | `orange.lighten(-20.0)` | `#994d00` |
| ![#bf8040](https://raw.githubusercontent.com/emgyrz/colorsys.rs/master/assets/readme/swatch-bf8040.svg) | `orange.saturate(-50.0)` | `#bf8040` |
| ![#00ff80](https://raw.githubusercontent.com/emgyrz/colorsys.rs/master/assets/readme/swatch-00ff80.svg) | `orange.rotate_hue(120.0)` | `#00ff80` |
| ![#808080](https://raw.githubusercontent.com/emgyrz/colorsys.rs/master/assets/readme/swatch-808080.svg) | `orange.grayscale()` | `#808080` |
| ![#007fff](https://raw.githubusercontent.com/emgyrz/colorsys.rs/master/assets/readme/swatch-007fff.svg) | `orange.invert()` | `#007fff` |
| ![#adcceb](https://raw.githubusercontent.com/emgyrz/colorsys.rs/master/assets/readme/swatch-adcceb.svg) | `orange.rotate_hue(180.0).lighten(30.0).saturate(-40.0)` | `#adcceb` |

## Parsing and output

```rust
use colorsys::{Hsl, Rgb};

let rgb: Rgb = "rgba(255, 128, 0, 0.5)".parse().unwrap();
assert_eq!(rgb.to_hexa_string(), "#ff800080");
assert_eq!(rgb.to_css_string(), "rgba(255,128,0,0.5)");
assert_eq!(rgb.to_u8_alpha(), [255, 128, 0, 128]);

let hsl: Hsl = "hsl(30, 100%, 50%)".parse().unwrap();
assert_eq!(hsl.to_string(), "hsl(30,100%,50%)");
```

## Conversion

```rust
use colorsys::{Ansi256, Cmyk, Hsl, Rgb};

let rgb = Rgb::from([255, 128, 0]);
let hsl = Hsl::from(&rgb);
let cmyk: Cmyk = hsl.into();
assert_eq!(cmyk.to_css_string(), "device-cmyk(0% 50% 100% 0%)");
assert_eq!(Ansi256::from(cmyk), Ansi256(208));
```

## Terminal colors

```rust
use colorsys::{Ansi256, Rgb};

let code = Ansi256::from(Rgb::from([255, 128, 0])).0;
println!("\x1b[38;5;{code}mOrange text\x1b[0m");
```

## Cargo features

| Feature | Default | Description                                                            |
|---------|---------|------------------------------------------------------------------------|
| `std`   | yes     | Without it the crate is `no_std` (needs `alloc`).                      |
| `serde` | no      | `Serialize` / `Deserialize` for every color type. Works without `std`. |

```toml
[dependencies]
colorsys = { version = "1", default-features = false, features = ["serde"] }
```

## License

[MIT][license]

[crates.io]: https://crates.io/crates/colorsys
[docs.rs]: https://docs.rs/colorsys
[changelog]: https://github.com/emgyrz/colorsys.rs/blob/master/CHANGELOG.md
[ci]: https://github.com/emgyrz/colorsys.rs/actions/workflows/tests.yml?query=branch%3Amaster
[license]: https://github.com/emgyrz/colorsys.rs/blob/master/LICENSE
[rust-version]: https://blog.rust-lang.org/2025/06/26/Rust-1.88.0/
[crates-badge]: https://img.shields.io/crates/v/colorsys.svg
[docs-badge]: https://img.shields.io/docsrs/colorsys
[ci-badge]: https://github.com/emgyrz/colorsys.rs/actions/workflows/tests.yml/badge.svg?branch=master
[msrv-badge]: https://img.shields.io/badge/rust-1.88%2B-orange.svg
[downloads-badge]: https://img.shields.io/crates/d/colorsys.svg
[license-badge]: https://img.shields.io/crates/l/colorsys.svg
