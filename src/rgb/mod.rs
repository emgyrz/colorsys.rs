#[cfg(not(feature = "std"))]
use alloc::string::String;

pub use grayscale::GrayScaleMethod;

use crate::Hsl;
use crate::common::approx::{DEFAULT_APPROX_EQ_PRECISION, approx_arrays};
use crate::common::{f64_round, starts_with_ignore_case};
use crate::consts::{RATIO_MAX, RGB_UNIT_MAX};
use crate::converters;
use crate::err::ParseError;
use crate::normalize::{normalize_rgb_unit, round};

#[cfg(test)]
mod tests;

#[cfg(any(feature = "std", feature = "libm"))]
mod contrast;
#[cfg(any(feature = "std", feature = "libm"))]
mod distance;
mod from;
mod from_str;
mod grayscale;
#[cfg(any(feature = "std", feature = "libm"))]
mod linear;
mod transform;

/// The RGB color model: red, green and blue from `0.0` to `255.0` and alpha
/// from `0.0` (transparent) to `1.0` (opaque, the default).
///
/// The color space is sRGB, the one of hex and CSS colors and of most screens
/// and images. Conversions to other color models rely on it.
///
/// Values out of range are clamped wherever they come from (`new`, `From`,
/// setters, parsing, transformations); `NaN` becomes `0.0`.
///
/// # Example
/// ```
/// use colorsys::Rgb;
///
/// let mut c = Rgb::new(255.0, 128.0, 0.0);
/// assert_eq!(c.green(), 128.0);
///
/// c.set_blue(300.0); // out of range: clamped
/// assert_eq!(c.blue(), 255.0);
///
/// let c = c.with_red(0.0).lighten(-20.0).with_alpha(0.5);
/// assert_eq!(c.to_css_string(), "rgba(0,77,153,0.5)");
/// ```
#[derive(Debug, PartialEq, Clone, Copy)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(from = "RgbSerde"))]
pub struct Rgb {
  pub(crate) r: f64,
  pub(crate) g: f64,
  pub(crate) b: f64,
  /// `1.0` for an opaque color
  pub(crate) a: f64,
}

serde_def!(Rgb, RgbSerde, [r, g, b], a);
alpha_def!(Rgb, a);
ratio_def!(
  Rgb,
  3,
  [RGB_UNIT_MAX; 3],
  r#"use colorsys::Rgb;

let rgb = Rgb::from_ratio([1.0, 0.5, 0.0]);
assert_eq!(rgb, Rgb::from([255.0, 127.5, 0.0]));
assert_eq!(rgb.to_ratio(), [1.0, 0.5, 0.0]);

let rgba = Rgb::from_ratio_alpha([1.0, 0.5, 0.0, 0.3]);
assert_eq!(rgba.to_ratio_alpha(), [1.0, 0.5, 0.0, 0.3]);"#
);

impl Rgb {
  /// Opaque color; out-of-range units are clamped. Add alpha with
  /// [`with_alpha`](Rgb::with_alpha).
  /// ```
  /// use colorsys::Rgb;
  /// let c = Rgb::new(255.0, 127.5, 0.0).with_alpha(0.5);
  /// assert_eq!(c.to_array(), [255.0, 127.5, 0.0]);
  /// assert_eq!(c.alpha(), 0.5);
  /// ```
  #[inline]
  #[must_use]
  pub const fn new(r: f64, g: f64, b: f64) -> Rgb {
    Rgb {
      r: normalize_rgb_unit(r),
      g: normalize_rgb_unit(g),
      b: normalize_rgb_unit(b),
      a: RATIO_MAX,
    }
  }

  /// Parses hex only: `#rgb`, `#rgba`, `#rrggbb` or `#rrggbbaa`. `#` is
  /// optional, case and surrounding whitespace are ignored. Any other string,
  /// `rgb()` too, is [`ParseError::InvalidHex`].
  ///
  /// [`parse`](str::parse) reads the same hex and `rgb()` / `rgba()` as well;
  /// use `from_hex` where only hex is allowed, e.g. in a config.
  /// ```
  /// use colorsys::{ParseError, Rgb};
  ///
  /// let c = Rgb::from_hex("#ff800066").unwrap();
  /// assert_eq!(c.to_u8_alpha(), [255, 128, 0, 102]);
  /// assert_eq!(Rgb::from_hex("F80"), Ok(Rgb::from([255, 136, 0])));
  ///
  /// assert_eq!(Rgb::from_hex("rgb(255,128,0)"), Err(ParseError::InvalidHex));
  /// assert!("rgb(255,128,0)".parse::<Rgb>().is_ok());
  /// ```
  pub fn from_hex(s: &str) -> Result<Rgb, ParseError> {
    converters::hex_to_rgba(s.trim())
      .map(Rgb::from)
      .ok_or(ParseError::InvalidHex)
  }

  /// Like [`from_hex`](Rgb::from_hex), for constants: `const`, and panics
  /// instead of returning an error. In a `const` the panic is a compile
  /// error, so a typo in a hardcoded color is caught before the program
  /// runs. Surrounding ASCII whitespace is ignored.
  /// ```
  /// use colorsys::Rgb;
  ///
  /// const BG: Rgb = Rgb::from_hex_const("#1e1e2e");
  /// const OVERLAY: Rgb = Rgb::from_hex_const("#1e1e2e80");
  /// assert_eq!(BG.to_u8(), [30, 30, 46]);
  /// assert_eq!(Rgb::from_hex("#1e1e2e80"), Ok(OVERLAY));
  /// ```
  /// ```compile_fail
  /// use colorsys::Rgb;
  ///
  /// const BG: Rgb = Rgb::from_hex_const("#1e1e2g"); // `g`: compile error
  /// assert_eq!(BG.alpha(), 1.0);
  /// ```
  ///
  /// # Panics
  ///
  /// If `s` is not `#rgb`, `#rgba`, `#rrggbb` or `#rrggbbaa`, as for
  /// [`ParseError::InvalidHex`]. For strings that are not hardcoded, such as
  /// those of a config, use [`from_hex`](Rgb::from_hex).
  #[must_use]
  #[track_caller]
  pub const fn from_hex_const(s: &str) -> Rgb {
    match converters::hex_to_rgba(s.trim_ascii()) {
      Some([r, g, b, a]) => Rgb::new(r as f64, g as f64, b as f64)
        .with_alpha(a as f64 / RGB_UNIT_MAX),
      None => {
        panic!("not a hex color: expected #rgb, #rgba, #rrggbb or #rrggbbaa")
      }
    }
  }

  /// `#rrggbb`, always 6 digits, units rounded to integers. **Alpha is
  /// dropped**: for a translucent color use
  /// [`to_hexa_string`](Rgb::to_hexa_string).
  /// ```
  /// use colorsys::Rgb;
  /// let c = Rgb::new(255.0, 128.0, 0.0).with_alpha(0.4);
  /// assert_eq!(c.to_hex_string(), "#ff8000");
  /// assert_eq!(c.to_hexa_string(), "#ff800066");
  /// ```
  #[must_use]
  pub fn to_hex_string(&self) -> String {
    let [r, g, b] = self.to_u8();
    format!("#{r:02x}{g:02x}{b:02x}")
  }

  /// `#rrggbbaa`, always 8 digits, even for an opaque color (`ff` alpha).
  /// ```
  /// use colorsys::Rgb;
  /// assert_eq!(Rgb::new(255.0, 128.0, 0.0).to_hexa_string(), "#ff8000ff");
  /// ```
  #[must_use]
  pub fn to_hexa_string(&self) -> String {
    let [r, g, b, a] = self.to_u8_alpha();
    format!("#{r:02x}{g:02x}{b:02x}{a:02x}")
  }

  /// Red, `0.0..=255.0`.
  #[inline]
  #[must_use]
  pub const fn red(&self) -> f64 {
    self.r
  }
  /// Green, `0.0..=255.0`.
  #[inline]
  #[must_use]
  pub const fn green(&self) -> f64 {
    self.g
  }
  /// Blue, `0.0..=255.0`.
  #[inline]
  #[must_use]
  pub const fn blue(&self) -> f64 {
    self.b
  }

  /// Sets red; clamped to `0.0..=255.0`, `NaN` becomes `0.0`.
  #[inline]
  pub const fn set_red(&mut self, val: f64) {
    self.r = normalize_rgb_unit(val);
  }
  /// Sets green; clamped to `0.0..=255.0`, `NaN` becomes `0.0`.
  #[inline]
  pub const fn set_green(&mut self, val: f64) {
    self.g = normalize_rgb_unit(val);
  }
  /// Sets blue; clamped to `0.0..=255.0`, `NaN` becomes `0.0`.
  #[inline]
  pub const fn set_blue(&mut self, val: f64) {
    self.b = normalize_rgb_unit(val);
  }

  /// The same color with red `val`, clamped like in [`set_red`](Rgb::set_red).
  /// ```
  /// use colorsys::Rgb;
  ///
  /// let c = Rgb::from([255, 128, 0]).with_red(0.0).with_blue(300.0);
  /// assert_eq!(c.to_array(), [0.0, 128.0, 255.0]);
  /// ```
  #[must_use]
  #[inline]
  pub const fn with_red(mut self, val: f64) -> Rgb {
    self.set_red(val);
    self
  }
  /// The same color with green `val`, clamped like in
  /// [`set_green`](Rgb::set_green).
  #[must_use]
  #[inline]
  pub const fn with_green(mut self, val: f64) -> Rgb {
    self.set_green(val);
    self
  }
  /// The same color with blue `val`, clamped like in
  /// [`set_blue`](Rgb::set_blue).
  #[must_use]
  #[inline]
  pub const fn with_blue(mut self, val: f64) -> Rgb {
    self.set_blue(val);
    self
  }

  /// `true` if every unit and alpha differ by at most `1e-9`.
  /// To compare different color models, convert first:
  /// `rgb.approx_eq(&Rgb::from(hsl))`.
  #[must_use]
  pub fn approx_eq(&self, other: &Rgb) -> bool {
    self.approx_eq_eps(other, DEFAULT_APPROX_EQ_PRECISION)
  }

  /// `true` if every unit and alpha differ by at most `precision`.
  /// ```
  /// use colorsys::Rgb;
  /// let a = Rgb::from([10.0, 20.0, 30.0]);
  /// let b = Rgb::from([10.0, 20.0, 30.001]);
  /// assert!(!a.approx_eq(&b));
  /// assert!(a.approx_eq_eps(&b, 0.01));
  /// ```
  #[must_use]
  pub fn approx_eq_eps(&self, other: &Rgb, precision: f64) -> bool {
    approx_arrays(self.to_array_alpha(), other.to_array_alpha(), precision)
  }

  /// `rgb(r,g,b)`, or `rgba(r,g,b,a)` if alpha rounded to hundredths is below
  /// `1`. Units are rounded to integers.
  /// ```
  /// use colorsys::Rgb;
  /// let rgb = Rgb::from([55.0, 31.1, 201.9]);
  /// assert_eq!(rgb.to_css_string(), "rgb(55,31,202)");
  /// assert_eq!(rgb.with_alpha(0.456).to_css_string(), "rgba(55,31,202,0.46)");
  /// ```
  #[must_use]
  pub fn to_css_string(&self) -> String {
    let [r, g, b] = self.to_array().map(f64_round);
    match round(self.a, 2) {
      RATIO_MAX => format!("rgb({r},{g},{b})"),
      a => format!("rgba({r},{g},{b},{a})"),
    }
  }
}

//
//
//
// Default
//
/// Opaque black: `Rgb::new(0.0, 0.0, 0.0)`.
impl Default for Rgb {
  fn default() -> Rgb {
    Rgb::new(0.0, 0.0, 0.0)
  }
}

/// Formats the color as a CSS string, same as
/// [`to_css_string`](Rgb::to_css_string).
/// Width, fill and alignment are supported.
///
/// ```
/// use colorsys::Rgb;
///
/// let color = Rgb::new(255.0, 128.4, 0.0).with_alpha(0.5);
/// assert_eq!(color.to_string(), "rgba(255,128,0,0.5)");
/// assert_eq!(format!("[{:>20}]", color), format!("[{:>20}]", "rgba(255,128,0,0.5)"));
/// ```
impl core::fmt::Display for Rgb {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.pad(&self.to_css_string())
  }
}

//
//
//
// FromStr
//
/// Parses hex (`#rgb`, `#rgba`, `#rrggbb`, `#rrggbbaa`; `#` is optional)
/// and CSS `rgb()` / `rgba()` as in CSS Color 4:
/// - comma-separated `rgb(r, g, b)`, `rgb(r, g, b, a)` or space-separated
///   `rgb(r g b)`, `rgb(r g b / a)`;
/// - `rgb` and `rgba` are the same, either takes alpha or not;
/// - red, green and blue are numbers `0..=255` or percentages; with commas
///   all three must be the same kind;
/// - alpha is a number `0..=1` or a percentage;
/// - `none` (space-separated only) is `0`.
///
/// Also parses `hsl()` / `hsla()` the way [`Hsl`] does and converts it, and
/// the [named colors](crate::named) of CSS (`rebeccapurple`, `transparent`),
/// so a color from a config or CSS can be read without knowing its format.
/// With the `std` or the `libm` feature, `oklab()` and `oklch()` too, the
/// way [`Oklab`](crate::Oklab) and [`Oklch`](crate::Oklch) parse them;
/// colors out of the range of `Rgb` are brought into it like `Rgb::from`
/// does.
///
/// Case and whitespace around values are ignored. Numbers out of range are
/// clamped, not rejected; non-finite ones (`inf`, `nan`, `1e999`) are an
/// error.
/// ```
/// use colorsys::Rgb;
///
/// let a: Rgb = "#ff8000".parse().unwrap();
/// let b: Rgb = "rgb(255, 128, 0)".parse().unwrap();
/// assert_eq!(a, b);
///
/// let c: Rgb = "FF800066".parse().unwrap();
/// assert_eq!(c.to_hexa_string(), "#ff800066");
///
/// let d: Rgb = "rgb(100% 50.2% 0 / 50%)".parse().unwrap();
/// assert_eq!(d.to_css_string(), "rgba(255,128,0,0.5)");
///
/// let clamped: Rgb = "rgba(300, -5, 0, 1.5)".parse().unwrap();
/// assert_eq!(clamped.to_css_string(), "rgb(255,0,0)");
///
/// let e: Rgb = "hsl(30deg 100% 50%)".parse().unwrap();
/// assert_eq!(e.to_hex_string(), "#ff8000");
///
/// let f: Rgb = "Orange".parse().unwrap();
/// assert_eq!(f.to_hex_string(), "#ffa500");
///
/// assert!("orange1".parse::<Rgb>().is_err());
/// ```
impl core::str::FromStr for Rgb {
  type Err = ParseError;
  fn from_str(s: &str) -> Result<Rgb, ParseError> {
    if starts_with_ignore_case(s, "rgb") {
      return from_str::rgb(s).map(Rgb::from).ok_or(ParseError::InvalidRgb);
    }
    if starts_with_ignore_case(s, "hsl") {
      return s.parse::<Hsl>().map(Rgb::from);
    }
    #[cfg(any(feature = "std", feature = "libm"))]
    {
      if starts_with_ignore_case(s, "oklab") {
        return s.parse::<crate::Oklab>().map(Rgb::from);
      }
      if starts_with_ignore_case(s, "oklch") {
        return s.parse::<crate::Oklch>().map(Rgb::from);
      }
    }
    if let Ok(color) = Rgb::from_hex(s) {
      return Ok(color);
    }
    let s = s.trim();
    if let Some(color) = crate::named::find(s) {
      return Ok(color);
    }
    let looks_like_hex = s.starts_with('#')
      || !s.is_empty() && s.bytes().all(|b| b.is_ascii_hexdigit());
    Err(if looks_like_hex {
      ParseError::InvalidHex
    } else {
      ParseError::UnknownFormat
    })
  }
}
