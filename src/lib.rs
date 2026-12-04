//! Color conversion and manipulation: RGB, HSL, CMYK and ANSI 256 colors,
//! hex and CSS strings, lighten, saturate, rotate hue, grayscale. No
//! required dependencies, works without `std`.
//!
//! # Color models
//!
//! | Type        | Units                                                    | Strings                         |
//! |-------------|----------------------------------------------------------|---------------------------------|
//! | [`Rgb`]     | red, green, blue `0..=255`, alpha                        | hex, `rgb()`, `rgba()`          |
//! | [`Hsl`]     | hue `0..360`, saturation, lightness `0..=100`, alpha     | `hsl()`, `hsla()`               |
//! | [`Cmyk`]    | cyan, magenta, yellow, key `0..=100`, alpha              | `device-cmyk()` (output only)   |
//! | [`Ansi256`] | color code `0..=255` of terminal emulators               |                                 |
//!
//! Units are `f64`, alpha goes from `0.0` (transparent) to `1.0` (opaque, the
//! default). A value out of range never fails: it is clamped to the range,
//! and hue, being an angle, wraps around (`-10.0` becomes `350.0`). `NaN`
//! becomes `0.0`. This holds wherever the value comes from: constructors,
//! setters, parsing and transformations. Only in strings non-finite numbers
//! (`inf`, `nan`, `1e999`) are errors.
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
//! ```
//!
//! # Parsing
//!
//! [`Rgb`] parses hex (`#rgb`, `#rgba`, `#rrggbb`, `#rrggbbaa`) and
//! `rgb()` / `rgba()`, [`Hsl`] parses `hsl()` / `hsla()`. Errors are
//! [`ParseError`]. Where only hex is allowed, use
//! [`Rgb::from_hex`].
//!
//! ```
//! use colorsys::{Hsl, ParseError, Rgb};
//!
//! let a: Rgb = "#f80".parse().unwrap();
//! let b: Rgb = "rgba(255, 136, 0, 0.5)".parse().unwrap();
//! let c: Hsl = "hsl(32, 100%, 50%)".parse().unwrap();
//! assert_eq!(a, b.with_alpha(1.0));
//!
//! assert_eq!("orange".parse::<Rgb>(), Err(ParseError::UnknownFormat));
//! assert_eq!(Rgb::from_hex("rgb(255,136,0)"), Err(ParseError::InvalidHex));
//! ```
//!
//! # Conversion
//!
//! Every pair of color types converts with [`From`] / [`Into`]: by value,
//! and from [`Rgb`], [`Hsl`] and [`Cmyk`] also by reference. Alpha is kept
//! ([`Ansi256`] has none: converted from it, colors are opaque).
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
//! [`rotate_hue`](Rgb::rotate_hue), [`grayscale`](Rgb::grayscale),
//! [`invert`](Rgb::invert) and [`opacify`](Rgb::opacify) take the color by
//! value and return a new one, so they chain. They exist on [`Rgb`], [`Hsl`]
//! and [`Cmyk`]. Lightness, saturation and hue are those of HSL, as in CSS
//! preprocessors.
//!
//! To set a unit to a value, `with_*` methods ([`with_red`](Rgb::with_red),
//! [`with_lightness`](Hsl::with_lightness), [`with_alpha`](Rgb::with_alpha),
//! etc.) return a new color too, while `set_*` change the color in place.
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
//! [`approx_eq`](Rgb::approx_eq) instead.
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
//! | Feature | Default | Description                                                            |
//! |---------|---------|------------------------------------------------------------------------|
//! | `std`   | yes     | Without it the crate is `no_std` (needs `alloc`).                      |
//! | `serde` | no      | `Serialize` / `Deserialize` for every color type. Works without `std`. |
//!
//! For `no_std`:
//!
//! ```toml
//! [dependencies]
//! colorsys = { version = "1", default-features = false }
//! ```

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
mod rgb;

pub use ansi::Ansi256;
pub use cmyk::Cmyk;
pub use err::ParseError;
pub use hsl::Hsl;
pub use rgb::{GrayScaleMethod, Rgb};

// Checks the examples of README.md, which is not part of the docs.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
