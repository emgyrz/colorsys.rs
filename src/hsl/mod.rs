#[cfg(not(feature = "std"))]
use alloc::string::String;

use crate::common::approx::{
  DEFAULT_APPROX_EQ_PRECISION, approx_arrays, approx_hue,
};
use crate::common::{f64_round, starts_with_ignore_case};
use crate::consts::{HUE_MAX, PERCENT_MAX, RATIO_MAX};
use crate::normalize::{normalize_hue, normalize_percent, round};
use crate::{ParseError, Rgb};

#[cfg(test)]
mod tests;

mod from;
mod from_str;
mod transform;

/// The HSL color model: hue from `0.0` to `360.0` degrees, saturation and
/// lightness from `0.0` to `100.0` and alpha from `0.0` (transparent) to `1.0`
/// (opaque, the default).
///
/// Hue is an angle, so it wraps around (`-10.0` becomes `350.0`, `360.0`
/// becomes `0.0`). Other values out of range are clamped. This holds wherever
/// they come from (`new`, `From`, setters, parsing, transformations); `NaN`
/// becomes `0.0`.
///
/// # Example
/// ```
/// use colorsys::Hsl;
///
/// let mut c = Hsl::new(30.0, 100.0, 50.0);
/// c.set_hue(-90.0); // an angle: wraps around
/// assert_eq!(c.hue(), 270.0);
///
/// let c = c.with_saturation(50.0).lighten(20.0).with_alpha(0.5);
/// assert_eq!(c.to_css_string(), "hsla(270,50%,70%,0.5)");
/// ```
#[derive(Debug, PartialEq, Clone, Copy)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(from = "HslSerde"))]
pub struct Hsl {
  pub(crate) h: f64,
  pub(crate) s: f64,
  pub(crate) l: f64,
  /// `1.0` for an opaque color
  pub(crate) a: f64,
}

serde_def!(Hsl, HslSerde, [h, s, l], a);
alpha_def!(Hsl, a);
ratio_def!(
  Hsl,
  3,
  [HUE_MAX, PERCENT_MAX, PERCENT_MAX],
  r#"use colorsys::Hsl;

let hsl = Hsl::from_ratio([0.75, 0.4, 0.6]);
assert_eq!(hsl, Hsl::from([270.0, 40.0, 60.0]));
assert_eq!(hsl.to_ratio(), [0.75, 0.4, 0.6]);

// hue is an angle: it wraps around
assert_eq!(Hsl::from_ratio([1.25, 0.4, 0.6]).hue(), 90.0);"#
);

impl Hsl {
  /// Opaque color; hue wraps around, out-of-range saturation and lightness
  /// are clamped. Add alpha with [`with_alpha`](Hsl::with_alpha).
  /// ```
  /// use colorsys::Hsl;
  /// let c = Hsl::new(270.0, 40.0, 60.0).with_alpha(0.5);
  /// assert_eq!(c.to_array(), [270.0, 40.0, 60.0]);
  /// assert_eq!(c.alpha(), 0.5);
  /// ```
  #[inline]
  #[must_use]
  pub const fn new(h: f64, s: f64, l: f64) -> Hsl {
    Hsl {
      h: normalize_hue(h),
      s: normalize_percent(s),
      l: normalize_percent(l),
      a: RATIO_MAX,
    }
  }

  /// `hsl(h,s%,l%)`, or `hsla(h,s%,l%,a)` if alpha rounded to hundredths is
  /// below `1`. Units are rounded to integers; a hue rounded up to `360` is
  /// written as `0`.
  /// ```
  /// use colorsys::Hsl;
  /// let c = Hsl::new(120.4, 50.0, 49.6);
  /// assert_eq!(c.to_css_string(), "hsl(120,50%,50%)");
  /// assert_eq!(c.with_alpha(0.456).to_css_string(), "hsla(120,50%,50%,0.46)");
  /// assert_eq!(Hsl::new(359.6, 50.0, 50.0).to_css_string(), "hsl(0,50%,50%)");
  /// ```
  #[must_use]
  pub fn to_css_string(&self) -> String {
    let [h, s, l] = self.to_array().map(f64_round);
    // a hue just below 360 rounds up to it
    let h = if h >= HUE_MAX { 0.0 } else { h };
    match round(self.a, 2) {
      RATIO_MAX => format!("hsl({h},{s}%,{l}%)"),
      a => format!("hsla({h},{s}%,{l}%,{a})"),
    }
  }

  /// Hue in degrees, `0.0..360.0`.
  #[inline]
  #[must_use]
  pub const fn hue(&self) -> f64 {
    self.h
  }
  /// Saturation, `0.0..=100.0`.
  #[inline]
  #[must_use]
  pub const fn saturation(&self) -> f64 {
    self.s
  }
  /// Lightness, `0.0..=100.0`.
  #[inline]
  #[must_use]
  pub const fn lightness(&self) -> f64 {
    self.l
  }

  /// Sets hue in degrees; any value wraps around into `0.0..360.0`
  /// (`-10.0` becomes `350.0`), `NaN` and infinity become `0.0`.
  #[inline]
  pub const fn set_hue(&mut self, val: f64) {
    self.h = normalize_hue(val);
  }
  /// Sets saturation; clamped to `0.0..=100.0`, `NaN` becomes `0.0`.
  #[inline]
  pub const fn set_saturation(&mut self, val: f64) {
    self.s = normalize_percent(val);
  }
  /// Sets lightness; clamped to `0.0..=100.0`, `NaN` becomes `0.0`.
  #[inline]
  pub const fn set_lightness(&mut self, val: f64) {
    self.l = normalize_percent(val);
  }

  /// The same color with hue `val`, wrapped around like in
  /// [`set_hue`](Hsl::set_hue).
  /// ```
  /// use colorsys::Hsl;
  ///
  /// let c = Hsl::new(30.0, 100.0, 50.0).with_hue(-90.0).with_lightness(80.0);
  /// assert_eq!(c.to_array(), [270.0, 100.0, 80.0]);
  /// ```
  #[must_use]
  #[inline]
  pub const fn with_hue(mut self, val: f64) -> Hsl {
    self.set_hue(val);
    self
  }
  /// The same color with saturation `val`, clamped like in
  /// [`set_saturation`](Hsl::set_saturation).
  #[must_use]
  #[inline]
  pub const fn with_saturation(mut self, val: f64) -> Hsl {
    self.set_saturation(val);
    self
  }
  /// The same color with lightness `val`, clamped like in
  /// [`set_lightness`](Hsl::set_lightness).
  #[must_use]
  #[inline]
  pub const fn with_lightness(mut self, val: f64) -> Hsl {
    self.set_lightness(val);
    self
  }

  /// `true` if every unit and alpha differ by at most `1e-9`. Hue is compared
  /// as an angle: `359.9999999999` and `0.0` are equal. To compare different
  /// color models, convert first: `hsl.approx_eq(&Hsl::from(rgb))`.
  #[must_use]
  pub fn approx_eq(&self, other: &Hsl) -> bool {
    self.approx_eq_eps(other, DEFAULT_APPROX_EQ_PRECISION)
  }

  /// `true` if every unit and alpha differ by at most `precision`. Hue is
  /// compared as an angle, by the shorter way around the circle.
  /// ```
  /// use colorsys::Hsl;
  /// let a = Hsl::from([120.0, 50.0, 50.0]);
  /// let b = Hsl::from([120.001, 50.0, 50.0]);
  /// assert!(!a.approx_eq(&b));
  /// assert!(a.approx_eq_eps(&b, 0.01));
  ///
  /// // 359.995 is 0.01 away from 0.005, not 359.99
  /// let c = Hsl::from([359.995, 50.0, 50.0]);
  /// let d = Hsl::from([0.005, 50.0, 50.0]);
  /// assert!(c.approx_eq_eps(&d, 0.01));
  /// ```
  #[must_use]
  pub fn approx_eq_eps(&self, other: &Hsl, precision: f64) -> bool {
    let [h, s, l, a] = self.to_array_alpha();
    let [oh, os, ol, oa] = other.to_array_alpha();
    approx_hue(h, oh, precision)
      && approx_arrays([s, l, a], [os, ol, oa], precision)
  }
}

//
//
//
// Default
//
/// Opaque black: `Hsl::new(0.0, 0.0, 0.0)`.
impl Default for Hsl {
  fn default() -> Hsl {
    Hsl::new(0.0, 0.0, 0.0)
  }
}

//
//
//
// FromStr
//
/// Parses CSS `hsl()` / `hsla()` as in CSS Color 4:
/// - comma-separated `hsl(h, s%, l%)`, `hsl(h, s%, l%, a)` or
///   space-separated `hsl(h s% l%)`, `hsl(h s% l% / a)`;
/// - `hsl` and `hsla` are the same, either takes alpha or not;
/// - hue is a number of degrees or an angle: `deg`, `rad`, `grad`, `turn`;
/// - `%` after saturation and lightness may be omitted (CSS requires it
///   with commas);
/// - alpha is a number `0..=1` or a percentage;
/// - `none` (space-separated only) is `0`.
///
/// Case and whitespace around values are ignored. Numbers out of range are
/// not rejected: hue wraps around, saturation and lightness are clamped to
/// `0..=100`, alpha to `0..=1`. Non-finite numbers (`inf`, `nan`, `1e999`)
/// are an error.
///
/// Only `hsl()` is accepted. For a string in any format (hex, `rgb()`,
/// `hsl()`) parse [`Rgb`] and convert it.
/// ```
/// use colorsys::{Hsl, ParseError, Rgb};
///
/// let hsl: Hsl = "hsla(390, 50%, 50%, 0.5)".parse().unwrap();
/// assert_eq!(hsl.to_css_string(), "hsla(30,50%,50%,0.5)");
///
/// let clamped: Hsl = "hsl(30, 150%, -10%)".parse().unwrap();
/// assert_eq!(clamped.to_array(), [30.0, 100.0, 0.0]);
///
/// let turn: Hsl = "hsl(0.5turn 50% 50% / 25%)".parse().unwrap();
/// assert_eq!(turn.to_css_string(), "hsla(180,50%,50%,0.25)");
///
/// assert_eq!("hsl(30,50,50)".parse::<Hsl>().unwrap(), "hsl(30,50%,50%)".parse().unwrap());
///
/// assert_eq!("#ff8000".parse::<Hsl>(), Err(ParseError::UnknownFormat));
/// let any = "#ff8000".parse::<Rgb>().map(Hsl::from).unwrap();
/// assert_eq!(any.to_css_string(), "hsl(30,100%,50%)");
/// ```
impl core::str::FromStr for Hsl {
  type Err = ParseError;
  fn from_str(s: &str) -> Result<Hsl, ParseError> {
    if !starts_with_ignore_case(s, "hsl") {
      return Err(ParseError::UnknownFormat);
    }
    from_str::hsl(s).map(Hsl::from).ok_or(ParseError::InvalidHsl)
  }
}

/// Formats the color as a CSS string, same as
/// [`to_css_string`](Hsl::to_css_string).
/// Width, fill and alignment are supported.
///
/// ```
/// use colorsys::Hsl;
///
/// let color = Hsl::from([210.0, 50.0, 40.0]);
/// assert_eq!(color.to_string(), "hsl(210,50%,40%)");
/// assert_eq!(format!("[{:>20}]", color), format!("[{:>20}]", "hsl(210,50%,40%)"));
/// ```
impl core::fmt::Display for Hsl {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.pad(&self.to_css_string())
  }
}
