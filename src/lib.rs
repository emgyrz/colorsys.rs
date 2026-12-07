//! Color conversion and manipulation: RGB, HSL, Oklab, Oklch, CMYK and
//! ANSI 256 colors, hex and CSS strings, CSS named colors, lighten, saturate,
//! rotate hue, grayscale, mixing, contrast and the distance between colors.
//! No required dependencies, works without `std`.
//!
//! # Color models
//!
//! | Type        | Units                                                | Strings                                                           |
//! |-------------|------------------------------------------------------|-------------------------------------------------------------------|
//! | [`Rgb`]     | red, green, blue `0..=255`, alpha                    | hex, `rgb[a]()`, `hsl[a]()`, `oklab()`, `oklch()`, [names](named) |
//! | [`Hsl`]     | hue `0..360`, saturation, lightness `0..=100`, alpha | `hsl()`, `hsla()`                                                 |
//! | [`Oklab`]   | lightness `0..=1`, `a`, `b`, alpha                   | `oklab()`                                                         |
//! | [`Oklch`]   | lightness `0..=1`, chroma, hue `0..360`, alpha       | `oklch()`                                                         |
//! | [`Cmyk`]    | cyan, magenta, yellow, key `0..=100`, alpha          | `device-cmyk()` (output only)                                     |
//! | [`Ansi256`] | color code `0..=255` of terminal emulators           |                                                                   |
//!
//! [`Oklab`], [`Oklch`] and `oklab()`, `oklch()` in [`Rgb`] need the `std` or
//! the `libm` feature.
//!
//! Units are `f64`, alpha goes from `0.0` (transparent) to `1.0` (opaque, the
//! default). A value out of range never fails: it is brought into range as
//! each type documents. Mostly it is clamped; hue, being an angle, wraps
//! around (`-10.0` becomes `350.0`); `a` and `b` of [`Oklab`] have no range,
//! chroma of [`Oklch`] none above. `NaN` becomes `0.0`. This holds wherever
//! the value comes from: constructors, setters, parsing and transformations.
//! Only in strings non-finite numbers (`inf`, `nan`, `1e999`) are errors.
//!
//! # Quick start
//!
//! ```
//! use colorsys::{Hsl, Rgb};
//!
//! let orange: Rgb = "#ff8000".parse().unwrap();
//! let hsl = Hsl::from(orange);
//! assert_eq!(hsl.to_css_string(), "hsl(30,100%,50%)");
//!
//! let pale_blue = orange.rotate_hue(180.0).lighten(30.0).saturate(-40.0);
//! assert_eq!(pale_blue.to_hex_string(), "#adcceb");
//! ```
//!
//! # Creating colors
//!
//! ```
//! use colorsys::{Cmyk, Hsl, Rgb};
//!
//! let a = Rgb::new(255.0, 128.0, 0.0);
//! let b = Rgb::from([255, 128, 0]); // [u8; 3]
//! let b2 = Rgb::from([255, 128, 0, 128]); // [u8; 4], alpha 0..=255
//! let c = Rgb::from([255.0, 128.0, 0.0, 0.5]); // [f64; 4], with alpha
//! let d = Rgb::from_ratio([1.0, 0.5, 0.0]); // channels as 0.0..=1.0
//! let e = Hsl::new(30.0, 100.0, 50.0).with_alpha(0.5);
//! let f = Cmyk::new(0.0, 50.0, 100.0, 0.0);
//! assert_eq!(a, b);
//!
//! // constructors, getters, `with_*` and `to_array` are `const`
//! const OVERLAY: Rgb = Rgb::new(0.0, 0.0, 0.0).with_alpha(0.5);
//! // hex too; a string that is not hex is a compile error
//! const BG: Rgb = Rgb::from_hex_const("#1e1e2e");
//! ```
//!
//! # Parsing
//!
//! [`Rgb`] parses hex (`#rgb`, `#rgba`, `#rrggbb`, `#rrggbbaa`),
//! `rgb()` / `rgba()`, `hsl()` / `hsla()` (converted) and the
//! [named colors](named) of CSS (`rebeccapurple`), [`Hsl`] parses
//! `hsl()` / `hsla()`. Both take the
//! comma-separated and the CSS Color 4 space-separated syntax
//! (`rgb(255 136 0 / 50%)`). [`Oklab`] and [`Oklch`] parse `oklab()` and
//! `oklch()`, and so does [`Rgb`] with the `std` or the `libm` feature.
//! Errors are [`ParseError`]. Where only hex is allowed, use
//! [`Rgb::from_hex`].
//!
//! ```
//! use colorsys::{Hsl, ParseError, Rgb};
//!
//! let a: Rgb = "#f80".parse().unwrap();
//! let b: Rgb = "rgba(255, 136, 0, 0.5)".parse().unwrap();
//! let c: Hsl = "hsl(32deg 100% 50% / 50%)".parse().unwrap();
//! assert_eq!(a, b.with_alpha(1.0));
//! assert_eq!(Rgb::from(c), b);
//!
//! let d: Rgb = "DarkOrange".parse().unwrap();
//! assert_eq!(d.to_hex_string(), "#ff8c00");
//!
//! assert_eq!("orange1".parse::<Rgb>(), Err(ParseError::UnknownFormat));
//! assert_eq!(Rgb::from_hex("rgb(255,136,0)"), Err(ParseError::InvalidHex));
//! ```
//!
//! # Conversion
//!
//! Colors convert with [`From`] / [`Into`]: [`Rgb`], [`Hsl`], [`Cmyk`] and
//! [`Ansi256`] into each other, [`Oklab`] and [`Oklch`] into each other and
//! [`Rgb`]; other pairs go through [`Rgb`]. By value, and from every type but
//! [`Ansi256`] also by reference. Alpha is kept ([`Ansi256`] has none:
//! converted from it, colors are opaque).
//!
//! ```
//! use colorsys::{Ansi256, Cmyk, Hsl, Rgb};
//!
//! let rgb = Rgb::from([255, 128, 0]);
//! let hsl = Hsl::from(&rgb);
//! let cmyk: Cmyk = hsl.into();
//! let ansi = Ansi256::from(cmyk);
//! assert_eq!(ansi, Ansi256(208));
//! ```
//!
//! # Output
//!
//! ```
//! use colorsys::Rgb;
//!
//! let c = Rgb::from([255.0, 128.0, 0.0, 0.5]);
//! assert_eq!(c.to_hex_string(), "#ff8000");
//! assert_eq!(c.to_hexa_string(), "#ff800080");
//! assert_eq!(c.to_css_string(), "rgba(255,128,0,0.5)");
//! assert_eq!(c.to_string(), "rgba(255,128,0,0.5)"); // Display
//! assert_eq!(c.to_u8(), [255, 128, 0]);
//! assert_eq!(c.to_u8_alpha(), [255, 128, 0, 128]);
//! assert_eq!(c.to_array_alpha(), [255.0, 128.0, 0.0, 0.5]);
//! ```
//!
//! # Transformations
//!
//! [`lighten`](Rgb::lighten), [`saturate`](Rgb::saturate),
//! [`rotate_hue`](Rgb::rotate_hue), [`grayscale`](Rgb::grayscale)
//! and [`invert`](Rgb::invert) take the color by value and return a new
//! one, so they chain. They exist on [`Rgb`], [`Hsl`] and [`Cmyk`].
//! Lightness, saturation and hue are those of HSL, as in CSS preprocessors.
//!
//! [`Oklch`] has [`lighten`](Oklch::lighten), [`saturate`](Oklch::saturate),
//! [`rotate_hue`](Oklch::rotate_hue) and [`grayscale`](Oklch::grayscale)
//! too, which change the color about evenly to the eye. Their result can be
//! out of the range of [`Rgb`]; `Rgb::from` brings it back by lowering
//! chroma, keeping lightness and hue up to a difference the eye cannot see.
//!
//! ```
//! # #[cfg(any(feature = "std", feature = "libm"))] {
//! use colorsys::{Oklch, Rgb};
//!
//! let orange = Rgb::from([255, 128, 0]);
//! // in HSL the result is much lighter than orange, in Oklch it is not
//! assert_eq!(orange.rotate_hue(120.0).to_hex_string(), "#00ff80");
//! let teal = Rgb::from(Oklch::from(orange).rotate_hue(120.0));
//! assert_eq!(teal.to_hex_string(), "#00c89e");
//! # }
//! ```
//!
//! [`mix`](Rgb::mix) mixes two colors like CSS `color-mix()`, in the model of
//! the type: sRGB for [`Rgb`], HSL for [`Hsl`]. [`Oklab`] and [`Oklch`] mix
//! about evenly to the eye, which suits gradients.
//!
//! To set a unit to a value, `with_*` methods ([`with_red`](Rgb::with_red),
//! [`with_lightness`](Hsl::with_lightness), [`with_alpha`](Rgb::with_alpha),
//! etc.) return a new color too, while `set_*` change the color in place.
//! Every type has `alpha`, `set_alpha`, `with_alpha` and
//! [`opacify`](Rgb::opacify), which adds to alpha.
//!
//! ```
//! use colorsys::{GrayScaleMethod, Rgb};
//!
//! let c = Rgb::from([30, 108, 77]);
//! assert_eq!(c.lighten(20.0).to_hex_string(), "#34bc86");
//! assert_eq!(c.grayscale().to_hex_string(), "#454545");
//! assert_eq!(c.grayscale_with(GrayScaleMethod::Rec709).to_hex_string(), "#595959");
//! assert_eq!(c.invert().to_hex_string(), "#e193b2");
//! assert_eq!(c.with_red(0.0).with_alpha(0.5).to_css_string(), "rgba(0,108,77,0.5)");
//! ```
//!
//! # Terminal colors
//!
//! [`Ansi256`] is a code of the 256-color palette of terminal emulators.
//! Converting a color to it picks the nearest color of codes `16..=255`; the
//! system colors `0..=15` are skipped, as terminals let users change them.
//!
//! ```
//! use colorsys::{Ansi256, Rgb};
//!
//! let code = Ansi256::from(Rgb::from([255, 128, 0])).0;
//! println!("\x1b[38;5;{code}mOrange text\x1b[0m");
//! ```
//!
//! # Comparing
//!
//! `==` compares the `f64` units exactly. After conversions use
//! [`approx_eq`](Rgb::approx_eq) instead. How different two colors look
//! is [`distance`](Rgb::distance): `0.0` for the same color, `1.0` from
//! black to white, below about `0.02` too close to tell apart.
//!
//! ```
//! use colorsys::{Hsl, Rgb};
//!
//! let rgb = Rgb::from([57.3, 12.7, 53.0]);
//! let back = Rgb::from(Hsl::from(rgb));
//! assert!(rgb.approx_eq(&back));
//! ```
//!
//! # Cargo features
//!
//! | Feature | Default | Description                                                                          |
//! |---------|---------|--------------------------------------------------------------------------------------|
//! | `std`   | yes     | Without it the crate is `no_std` (needs `alloc`).                                    |
//! | `libm`  | no      | Without `std`: math for `Oklab`, `Oklch`, luminance, contrast, distance, linear RGB. |
//! | `serde` | no      | `Serialize` / `Deserialize` for every color type. Works without `std`.               |
//!
//! For `no_std`, with [`Oklab`] and [`Oklch`] computed by `libm`:
//!
//! ```toml
//! [dependencies]
//! colorsys = { version = "1", default-features = false, features = ["libm"] }
//! ```

#![forbid(unsafe_code)]
#![allow(clippy::many_single_char_names)]
#![cfg_attr(not(feature = "std"), no_std)]

#[cfg(not(feature = "std"))]
#[macro_use]
extern crate alloc;

mod macros;

mod ansi;
mod cmyk;
mod common;
mod consts;
mod converters;
mod err;
mod hsl;
mod normalize;
#[cfg(any(feature = "std", feature = "libm"))]
mod ok;
mod rgb;

pub mod named;

pub use ansi::Ansi256;
pub use cmyk::Cmyk;
pub use err::ParseError;
pub use hsl::Hsl;
#[cfg(any(feature = "std", feature = "libm"))]
pub use ok::{Oklab, Oklch};
pub use rgb::{GrayScaleMethod, Rgb};

// Checks the examples of README.md, which is not part of the docs. They use
// Oklab and Oklch, so they need float math.
#[cfg(all(doctest, any(feature = "std", feature = "libm")))]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
