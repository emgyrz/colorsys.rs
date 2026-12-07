#[cfg(not(feature = "std"))]
use alloc::string::String;

use crate::common::approx::{
  DEFAULT_APPROX_EQ_PRECISION, approx_arrays, approx_hue,
};
use crate::common::starts_with_ignore_case;
use crate::consts::{HUE_MAX, RATIO_MAX};
use crate::normalize::{normalize_hue, normalize_ratio, round};
use crate::ok::css::{format, parse_oklch};
use crate::ok::normalize_chroma;
use crate::{Oklab, ParseError};

#[cfg(test)]
mod tests;

mod from;
mod transform;

/// The Oklch color model, [`Oklab`] in polar form: lightness
/// `l` from `0.0` (black) to `1.0` (white), chroma `c` from `0.0` (gray) up,
/// hue `h` from `0.0` to `360.0` degrees, and alpha from `0.0` (transparent)
/// to `1.0` (opaque, the default).
///
/// Unlike in [`Hsl`](crate::Hsl), lightness and chroma are perceptual: colors
/// with the same lightness look about as light, whatever their hue. Colors of
/// [`Rgb`](crate::Rgb) have chroma up to about `0.32`. Grays converted from
/// other models have chroma and hue `0.0`.
///
/// Lightness and alpha out of range are clamped, hue wraps around (`-10.0`
/// becomes `350.0`). Chroma has no upper bound, below zero it becomes `0.0`.
/// `NaN` becomes `0.0`, infinite chroma and hue too. This holds wherever the
/// values come from (`new`, `From`, setters).
///
/// Needs the `std` or the `libm` feature.
///
/// # Example
/// ```
/// use colorsys::{Oklch, Rgb};
///
/// let lch = Oklch::from(Rgb::from([255, 0, 0]));
/// assert!((lch.lightness() - 0.628).abs() < 1e-3);
/// assert!((lch.chroma() - 0.258).abs() < 1e-3);
/// assert!((lch.hue() - 29.23).abs() < 1e-2);
///
/// assert_eq!(Rgb::from(lch).to_hex_string(), "#ff0000");
/// ```
#[derive(Debug, PartialEq, Clone, Copy)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(from = "OklchSerde"))]
pub struct Oklch {
  pub(crate) l: f64,
  pub(crate) c: f64,
  pub(crate) h: f64,
  /// `1.0` for an opaque color
  pub(crate) alpha: f64,
}

// Alpha is `alpha`, as in `Oklab`.
serde_def!(Oklch, OklchSerde, [l, c, h], alpha);

alpha_def!(Oklch, alpha);

impl Oklch {
  /// Opaque color; lightness is clamped to `0.0..=1.0`, chroma below zero
  /// becomes `0.0`, hue wraps around. Add alpha with
  /// [`with_alpha`](Oklch::with_alpha).
  /// ```
  /// use colorsys::Oklch;
  /// let c = Oklch::new(0.7, 0.1, 400.0).with_alpha(0.5);
  /// assert_eq!(c.to_array(), [0.7, 0.1, 40.0]);
  /// assert_eq!(c.alpha(), 0.5);
  /// ```
  #[inline]
  #[must_use]
  pub const fn new(l: f64, c: f64, h: f64) -> Oklch {
    Oklch {
      l: normalize_ratio(l),
      c: normalize_chroma(c),
      h: normalize_hue(h),
      alpha: RATIO_MAX,
    }
  }

  /// `oklch(l c h)`, or `oklch(l c h / alpha)` if alpha rounded to
  /// hundredths is below `1`. Lightness is rounded to 4 decimals, chroma to
  /// 5 and hue to 2: enough for any color of [`Rgb`](crate::Rgb) to be read
  /// back as the same color.
  /// ```
  /// use colorsys::{Oklch, Rgb};
  /// let c = Oklch::from(Rgb::from([255, 128, 0]));
  /// assert_eq!(c.to_css_string(), "oklch(0.7319 0.1858 52.98)");
  /// assert_eq!(c.with_alpha(0.5).to_css_string(), "oklch(0.7319 0.1858 52.98 / 0.5)");
  /// ```
  #[must_use]
  pub fn to_css_string(&self) -> String {
    // a hue just below 360 rounds up to it, written as 0
    let mut h = round(self.h, 2);
    if h >= HUE_MAX {
      h = 0.0;
    }
    format("oklch", [round(self.l, 4), round(self.c, 5), h], self.alpha)
  }

  /// Lightness, `0.0..=1.0`.
  #[inline]
  #[must_use]
  pub const fn lightness(&self) -> f64 {
    self.l
  }
  /// Chroma, `0.0` for gray and more for more colorful colors.
  #[inline]
  #[must_use]
  pub const fn chroma(&self) -> f64 {
    self.c
  }
  /// Hue in degrees, `0.0..360.0`.
  #[inline]
  #[must_use]
  pub const fn hue(&self) -> f64 {
    self.h
  }

  /// Sets lightness; clamped to `0.0..=1.0`, `NaN` becomes `0.0`.
  #[inline]
  pub const fn set_lightness(&mut self, val: f64) {
    self.l = normalize_ratio(val);
  }
  /// Sets chroma; below zero, `NaN` and infinity become `0.0`.
  #[inline]
  pub const fn set_chroma(&mut self, val: f64) {
    self.c = normalize_chroma(val);
  }
  /// Sets hue in degrees; any value wraps around into `0.0..360.0`
  /// (`-10.0` becomes `350.0`), `NaN` and infinity become `0.0`.
  #[inline]
  pub const fn set_hue(&mut self, val: f64) {
    self.h = normalize_hue(val);
  }

  /// The same color with lightness `val`, clamped like in
  /// [`set_lightness`](Oklch::set_lightness).
  /// ```
  /// use colorsys::Oklch;
  ///
  /// let c = Oklch::new(0.5, 0.1, 30.0).with_lightness(0.8).with_hue(-90.0);
  /// assert_eq!(c.to_array(), [0.8, 0.1, 270.0]);
  /// ```
  #[must_use]
  #[inline]
  pub const fn with_lightness(mut self, val: f64) -> Oklch {
    self.set_lightness(val);
    self
  }
  /// The same color with chroma `val`, like in
  /// [`set_chroma`](Oklch::set_chroma).
  #[must_use]
  #[inline]
  pub const fn with_chroma(mut self, val: f64) -> Oklch {
    self.set_chroma(val);
    self
  }
  /// The same color with hue `val`, wrapped around like in
  /// [`set_hue`](Oklch::set_hue).
  #[must_use]
  #[inline]
  pub const fn with_hue(mut self, val: f64) -> Oklch {
    self.set_hue(val);
    self
  }

  /// The distance to `other` as the eye sees it, the same as
  /// [`Oklab::distance`]: measured in Oklab, so hue counts the less the
  /// grayer the colors are. Alpha is ignored.
  /// ```
  /// use colorsys::Oklch;
  ///
  /// // the same 30° of hue
  /// let vivid = Oklch::new(0.7, 0.15, 30.0).distance(&Oklch::new(0.7, 0.15, 60.0));
  /// let grayish = Oklch::new(0.7, 0.02, 30.0).distance(&Oklch::new(0.7, 0.02, 60.0));
  /// assert!(vivid > 5.0 * grayish);
  ///
  /// // a gray has no hue
  /// assert_eq!(Oklch::new(0.5, 0.0, 0.0).distance(&Oklch::new(0.5, 0.0, 180.0)), 0.0);
  /// ```
  #[must_use]
  pub fn distance(&self, other: &Oklch) -> f64 {
    Oklab::from(self).distance(&Oklab::from(other))
  }

  /// `true` if every unit and alpha differ by at most `1e-9`. Hue is compared
  /// as an angle: `359.9999999999` and `0.0` are equal. To compare different
  /// color models, convert first: `lch.approx_eq(&Oklch::from(rgb))`.
  #[must_use]
  pub fn approx_eq(&self, other: &Oklch) -> bool {
    self.approx_eq_eps(other, DEFAULT_APPROX_EQ_PRECISION)
  }

  /// `true` if every unit and alpha differ by at most `precision`. Hue is
  /// compared as an angle, by the shorter way around the circle.
  /// ```
  /// use colorsys::Oklch;
  /// let a = Oklch::new(0.5, 0.1, 359.999);
  /// let b = Oklch::new(0.5, 0.1, 0.001);
  /// assert!(!a.approx_eq(&b));
  /// assert!(a.approx_eq_eps(&b, 0.01));
  /// ```
  #[must_use]
  pub fn approx_eq_eps(&self, other: &Oklch, precision: f64) -> bool {
    let [l, c, h, a] = self.to_array_alpha();
    let [ol, oc, oh, oa] = other.to_array_alpha();
    approx_hue(h, oh, precision)
      && approx_arrays([l, c, a], [ol, oc, oa], precision)
  }
}

/// Opaque black: `Oklch::new(0.0, 0.0, 0.0)`.
impl Default for Oklch {
  fn default() -> Oklch {
    Oklch::new(0.0, 0.0, 0.0)
  }
}

/// Parses CSS `oklch(l c h)` / `oklch(l c h / alpha)`, values separated by
/// spaces:
/// - lightness is a number `0..=1` or a percentage (`100%` is `1`);
/// - chroma is a number or a percentage (`100%` is `0.4`);
/// - hue is a number of degrees or an angle: `deg`, `rad`, `grad`, `turn`;
/// - alpha is a number `0..=1` or a percentage;
/// - `none` is `0`.
///
/// Case and whitespace around values are ignored. Numbers out of range are
/// brought into range like in [`new`](Oklch::new); non-finite ones (`inf`,
/// `nan`, `1e999`) are an error.
/// ```
/// use colorsys::Oklch;
///
/// let c: Oklch = "oklch(0.7 0.15 120)".parse().unwrap();
/// assert_eq!(c.to_array(), [0.7, 0.15, 120.0]);
///
/// let d: Oklch = "oklch(70% 37.5% 0.5turn / 50%)".parse().unwrap();
/// assert!(d.approx_eq(&Oklch::new(0.7, 0.15, 180.0).with_alpha(0.5)));
/// ```
impl core::str::FromStr for Oklch {
  type Err = ParseError;
  fn from_str(s: &str) -> Result<Oklch, ParseError> {
    if !starts_with_ignore_case(s, "oklch") {
      return Err(ParseError::UnknownFormat);
    }
    parse_oklch(s).map(Oklch::from).ok_or(ParseError::InvalidOklch)
  }
}

/// Formats the color as a CSS string, same as
/// [`to_css_string`](Oklch::to_css_string). Width, fill and alignment are
/// supported.
impl core::fmt::Display for Oklch {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.pad(&self.to_css_string())
  }
}
