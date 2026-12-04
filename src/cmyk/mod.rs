#[cfg(not(feature = "std"))]
use alloc::string::String;

use crate::Rgb;
use crate::common::approx::{DEFAULT_APPROX_EQ_PRECISION, approx_arrays};
use crate::common::f64_round;
use crate::consts::{PERCENT_MAX, RATIO_MAX};
use crate::normalize::{normalize_percent, normalize_ratio, round_ratio};

mod from;

/// The CMYK color model: cyan, magenta, yellow and key (black) from `0.0` to
/// `100.0` and alpha from `0.0` (transparent) to `1.0` (opaque, the default).
///
/// Values out of range are clamped wherever they come from (`new`, `From`,
/// setters, transformations); `NaN` becomes `0.0`.
///
/// # Example
/// ```
/// use colorsys::Cmyk;
///
/// let mut cmyk = Cmyk::new(33.1, 999.9, 11.0, 0.0);
///
/// assert_eq!(cmyk.cyan(), 33.1);
/// assert_eq!(cmyk.magenta(), 100.0);
///
/// cmyk.set_yellow(73.0);
/// assert_eq!(cmyk.to_array(), [33.1, 100.0, 73.0, 0.0]);
/// ```
#[derive(Debug, PartialEq, Clone, Copy)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(from = "CmykSerde"))]
pub struct Cmyk {
  pub(crate) c: f64,
  pub(crate) m: f64,
  pub(crate) y: f64,
  pub(crate) k: f64,
  /// `1.0` for an opaque color
  pub(crate) a: f64,
}

ratio_def!(
  Cmyk,
  4,
  5,
  [PERCENT_MAX, PERCENT_MAX, PERCENT_MAX, PERCENT_MAX],
  r#"use colorsys::Cmyk;

let cmyk = Cmyk::from_ratio([0.1, 0.2, 0.3, 0.4]);
assert_eq!(cmyk.to_array(), [10.0, 20.0, 30.0, 40.0]);
assert_eq!(cmyk.to_ratio(), [0.1, 0.2, 0.3, 0.4]);"#
);
serde_def!(Cmyk, CmykSerde, 4, [c, m, y, k]);

impl Cmyk {
  /// Opaque color; out-of-range units are clamped. Add alpha with
  /// [`with_alpha`](Cmyk::with_alpha).
  /// ```
  /// use colorsys::Cmyk;
  /// let c = Cmyk::new(10.0, 20.0, 30.0, 40.0).with_alpha(0.5);
  /// assert_eq!(c.to_array(), [10.0, 20.0, 30.0, 40.0]);
  /// assert_eq!(c.alpha(), 0.5);
  /// ```
  #[inline]
  #[must_use]
  pub const fn new(c: f64, m: f64, y: f64, k: f64) -> Cmyk {
    Cmyk {
      c: normalize_percent(c),
      m: normalize_percent(m),
      y: normalize_percent(y),
      k: normalize_percent(k),
      a: RATIO_MAX,
    }
  }

  /// Cyan, `0.0..=100.0`.
  #[inline]
  #[must_use]
  pub const fn cyan(&self) -> f64 {
    self.c
  }
  /// Magenta, `0.0..=100.0`.
  #[inline]
  #[must_use]
  pub const fn magenta(&self) -> f64 {
    self.m
  }
  /// Yellow, `0.0..=100.0`.
  #[inline]
  #[must_use]
  pub const fn yellow(&self) -> f64 {
    self.y
  }
  /// Key (black), `0.0..=100.0`.
  #[inline]
  #[must_use]
  pub const fn key(&self) -> f64 {
    self.k
  }

  /// Sets cyan; clamped to `0.0..=100.0`, `NaN` becomes `0.0`.
  #[inline]
  pub const fn set_cyan(&mut self, c: f64) {
    self.c = normalize_percent(c);
  }
  /// Sets magenta; clamped to `0.0..=100.0`, `NaN` becomes `0.0`.
  #[inline]
  pub const fn set_magenta(&mut self, m: f64) {
    self.m = normalize_percent(m);
  }
  /// Sets yellow; clamped to `0.0..=100.0`, `NaN` becomes `0.0`.
  #[inline]
  pub const fn set_yellow(&mut self, y: f64) {
    self.y = normalize_percent(y);
  }
  /// Sets key (black); clamped to `0.0..=100.0`, `NaN` becomes `0.0`.
  #[inline]
  pub const fn set_key(&mut self, k: f64) {
    self.k = normalize_percent(k);
  }

  /// The same color with cyan `val`, clamped like in
  /// [`set_cyan`](Cmyk::set_cyan).
  /// ```
  /// use colorsys::Cmyk;
  ///
  /// let c = Cmyk::new(0.0, 50.0, 100.0, 0.0).with_key(20.0).with_cyan(150.0);
  /// assert_eq!(c.to_array(), [100.0, 50.0, 100.0, 20.0]);
  /// ```
  #[must_use]
  #[inline]
  pub const fn with_cyan(mut self, val: f64) -> Cmyk {
    self.set_cyan(val);
    self
  }
  /// The same color with magenta `val`, clamped like in
  /// [`set_magenta`](Cmyk::set_magenta).
  #[must_use]
  #[inline]
  pub const fn with_magenta(mut self, val: f64) -> Cmyk {
    self.set_magenta(val);
    self
  }
  /// The same color with yellow `val`, clamped like in
  /// [`set_yellow`](Cmyk::set_yellow).
  #[must_use]
  #[inline]
  pub const fn with_yellow(mut self, val: f64) -> Cmyk {
    self.set_yellow(val);
    self
  }
  /// The same color with key `val`, clamped like in [`set_key`](Cmyk::set_key).
  #[must_use]
  #[inline]
  pub const fn with_key(mut self, val: f64) -> Cmyk {
    self.set_key(val);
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
  /// use colorsys::Cmyk;
  /// let mut c = Cmyk::default();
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
  /// [`set_alpha`](Cmyk::set_alpha).
  #[must_use]
  #[inline]
  pub const fn with_alpha(mut self, a: f64) -> Cmyk {
    self.set_alpha(a);
    self
  }

  /// Adds `amt` to alpha (negative makes the color more transparent).
  /// The result is clamped like in [`set_alpha`](Cmyk::set_alpha).
  /// ```
  /// use colorsys::Cmyk;
  /// let c = Cmyk::default().opacify(-0.3);
  /// assert!((c.alpha() - 0.7).abs() < 1e-12);
  /// ```
  #[must_use]
  #[inline]
  pub const fn opacify(self, amt: f64) -> Cmyk {
    let a = self.a + amt;
    self.with_alpha(a)
  }

  /// `true` if every unit and alpha differ by at most `1e-9`.
  /// To compare different color models, convert first:
  /// `cmyk.approx_eq(&Cmyk::from(rgb))`.
  #[must_use]
  pub fn approx_eq(&self, other: &Cmyk) -> bool {
    approx_arrays(
      self.to_array_alpha(),
      other.to_array_alpha(),
      DEFAULT_APPROX_EQ_PRECISION,
    )
  }

  /// `true` if every unit and alpha differ by at most `precision`.
  /// ```
  /// use colorsys::Cmyk;
  /// let a = Cmyk::from([10.0, 20.0, 30.0, 40.0]);
  /// let b = Cmyk::from([10.0, 20.0, 30.0, 40.001]);
  /// assert!(!a.approx_eq(&b));
  /// assert!(a.approx_eq_eps(&b, 0.01));
  /// ```
  #[must_use]
  pub fn approx_eq_eps(&self, other: &Cmyk, precision: f64) -> bool {
    approx_arrays(self.to_array_alpha(), other.to_array_alpha(), precision)
  }

  /// CSS [`device-cmyk()`](https://developer.mozilla.org/en-US/docs/Web/CSS/color_value/device-cmyk)
  /// string. Units are rounded to whole percents. Alpha is rounded to
  /// hundredths and written only if it is below `1` then.
  /// ```
  /// use colorsys::Cmyk;
  /// let c = Cmyk::new(10.0, 20.4, 30.6, 40.0);
  /// assert_eq!(c.to_css_string(), "device-cmyk(10% 20% 31% 40%)");
  /// assert_eq!(
  ///   c.with_alpha(0.5).to_css_string(),
  ///   "device-cmyk(10% 20% 31% 40% / 0.5)"
  /// );
  /// ```
  #[must_use]
  pub fn to_css_string(&self) -> String {
    let [c, m, y, k] = self.to_array().map(f64_round);
    match round_ratio(self.a) {
      RATIO_MAX => format!("device-cmyk({c}% {m}% {y}% {k}%)"),
      a => format!("device-cmyk({c}% {m}% {y}% {k}% / {a})"),
    }
  }
}

/// Color transformations, done in RGB/HSL: see the same methods of [`Rgb`].
/// They return a new color, so they can be chained. Alpha is kept.
impl Cmyk {
  /// Adds `amt` to HSL lightness, in percentage points; see
  /// [`Rgb::lighten`].
  /// ```
  /// use colorsys::Cmyk;
  /// let c = Cmyk::new(0.0, 50.0, 100.0, 0.0).lighten(20.0);
  /// assert_eq!(c.to_css_string(), "device-cmyk(0% 30% 60% 0%)");
  /// ```
  #[must_use]
  pub fn lighten(self, amt: f64) -> Cmyk {
    Cmyk::from(Rgb::from(self).lighten(amt))
  }

  /// Adds `amt` to HSL saturation, in percentage points; see
  /// [`Rgb::saturate`].
  #[must_use]
  pub fn saturate(self, amt: f64) -> Cmyk {
    Cmyk::from(Rgb::from(self).saturate(amt))
  }

  /// Rotates HSL hue by `deg` degrees; see [`Rgb::rotate_hue`].
  #[must_use]
  pub fn rotate_hue(self, deg: f64) -> Cmyk {
    Cmyk::from(Rgb::from(self).rotate_hue(deg))
  }

  /// Shade of gray with the same HSL lightness, see [`Rgb::grayscale`].
  #[must_use]
  pub fn grayscale(self) -> Cmyk {
    Cmyk::from(Rgb::from(self).grayscale())
  }

  /// Inverted color, see [`Rgb::invert`].
  #[must_use]
  pub fn invert(self) -> Cmyk {
    Cmyk::from(Rgb::from(self).invert())
  }
}

/// Formats the color as a CSS string, same as
/// [`to_css_string`](Cmyk::to_css_string).
/// Width, fill and alignment are supported.
/// ```
/// use colorsys::Cmyk;
///
/// let color = Cmyk::new(0.0, 50.0, 100.0, 0.0);
/// assert_eq!(color.to_string(), "device-cmyk(0% 50% 100% 0%)");
/// assert_eq!(format!("[{:>30}]", color), "[   device-cmyk(0% 50% 100% 0%)]");
/// ```
impl core::fmt::Display for Cmyk {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.pad(&self.to_css_string())
  }
}

/// Opaque black: `Cmyk::new(0.0, 0.0, 0.0, 100.0)`.
impl Default for Cmyk {
  fn default() -> Cmyk {
    Cmyk::new(0.0, 0.0, 0.0, PERCENT_MAX)
  }
}
