#[cfg(not(feature = "std"))]
use alloc::string::String;

pub use grayscale::GrayScaleMethod;

use crate::common::approx::{DEFAULT_APPROX_EQ_PRECISION, approx_arrays};
use crate::common::{f64_round, starts_with_ignore_case};
use crate::consts::{RATIO_MAX, RGB_UNIT_MAX};
use crate::converters;
use crate::err::ParseError;
use crate::normalize::{normalize_ratio, normalize_rgb_unit, round_ratio};

#[cfg(test)]
mod tests;

mod from;
mod from_str;
mod grayscale;
mod transform;

/// The RGB color model: red, green and blue from `0.0` to `255.0` and alpha
/// from `0.0` (transparent) to `1.0` (opaque, the default).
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

serde_def!(Rgb, RgbSerde, 3, [r, g, b]);
ratio_def!(
  Rgb,
  3,
  4,
  [RGB_UNIT_MAX, RGB_UNIT_MAX, RGB_UNIT_MAX],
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
    let ([r, g, b], alpha) =
      converters::hex_to_rgb(s.trim()).ok_or(ParseError::InvalidHex)?;
    Ok(
      Rgb::new(r.into(), g.into(), b.into())
        .with_alpha(alpha.unwrap_or(RATIO_MAX)),
    )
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
    converters::rgb_to_hex(self)
  }

  /// `#rrggbbaa`, always 8 digits, even for an opaque color (`ff` alpha).
  /// ```
  /// use colorsys::Rgb;
  /// assert_eq!(Rgb::new(255.0, 128.0, 0.0).to_hexa_string(), "#ff8000ff");
  /// ```
  #[must_use]
  pub fn to_hexa_string(&self) -> String {
    converters::rgb_to_hexa(self)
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

  /// Alpha channel, from `0.0` (transparent) to `1.0` (opaque).
  #[inline]
  #[must_use]
  pub const fn alpha(&self) -> f64 {
    self.a
  }

  /// Sets alpha. Values out of `0.0..=1.0` are clamped, `NaN` becomes `0.0`.
  /// ```
  /// use colorsys::Rgb;
  /// let mut c = Rgb::default();
  /// c.set_alpha(0.45);
  /// assert_eq!(c.alpha(), 0.45);
  /// c.set_alpha(123.0);
  /// assert_eq!(c.alpha(), 1.0);
  /// ```
  #[inline]
  pub const fn set_alpha(&mut self, a: f64) {
    self.a = normalize_ratio(a);
  }

  /// The same color with alpha `a`, clamped like in
  /// [`set_alpha`](Rgb::set_alpha).
  #[must_use]
  #[inline]
  pub const fn with_alpha(mut self, a: f64) -> Rgb {
    self.set_alpha(a);
    self
  }

  /// Adds `amt` to alpha (negative makes the color more transparent).
  /// The result is clamped like in [`set_alpha`](Rgb::set_alpha).
  /// ```
  /// use colorsys::Rgb;
  /// let c = Rgb::default().opacify(-0.3);
  /// assert!((c.alpha() - 0.7).abs() < 1e-12);
  /// ```
  #[must_use]
  #[inline]
  pub const fn opacify(self, amt: f64) -> Rgb {
    let a = self.a + amt;
    self.with_alpha(a)
  }

  /// `true` if every unit and alpha differ by at most `1e-9`.
  /// To compare different color models, convert first:
  /// `rgb.approx_eq(&Rgb::from(hsl))`.
  #[must_use]
  pub fn approx_eq(&self, other: &Rgb) -> bool {
    approx_arrays(
      self.to_array_alpha(),
      other.to_array_alpha(),
      DEFAULT_APPROX_EQ_PRECISION,
    )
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
    match round_ratio(self.a) {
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
/// and CSS `rgb(r,g,b)` / `rgba(r,g,b,a)`. Case and surrounding whitespace
/// are ignored. Numbers out of range are clamped, not rejected; non-finite
/// ones (`inf`, `nan`, `1e999`) are an error.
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
/// let clamped: Rgb = "rgba(300, -5, 0, 1.5)".parse().unwrap();
/// assert_eq!(clamped.to_css_string(), "rgb(255,0,0)");
///
/// assert!("orange".parse::<Rgb>().is_err());
/// ```
impl core::str::FromStr for Rgb {
  type Err = ParseError;
  fn from_str(s: &str) -> Result<Rgb, ParseError> {
    if starts_with_ignore_case(s, "rgb") {
      let ([r, g, b], alpha) =
        from_str::rgb(s).ok_or(ParseError::InvalidRgb)?;
      return Ok(Rgb::new(r, g, b).with_alpha(alpha.unwrap_or(RATIO_MAX)));
    }
    Rgb::from_hex(s).map_err(|_| {
      let hex = s.trim();
      let looks_like_hex = hex.starts_with('#')
        || !hex.is_empty() && hex.bytes().all(|b| b.is_ascii_hexdigit());
      if looks_like_hex {
        ParseError::InvalidHex
      } else {
        ParseError::UnknownFormat
      }
    })
  }
}
