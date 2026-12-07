#[cfg(not(feature = "std"))]
use alloc::string::String;

use crate::ParseError;
use crate::common::approx::{DEFAULT_APPROX_EQ_PRECISION, approx_arrays};
use crate::common::mix::mix_units;
use crate::common::starts_with_ignore_case;
use crate::consts::RATIO_MAX;
use crate::normalize::{normalize_ratio, round};
use crate::ok::css::{format, parse_oklab};
use crate::ok::gamut::{delta_e, lab_in_rgb};
use crate::ok::normalize_unbounded;

#[cfg(test)]
mod tests;

mod from;

/// The Oklab color model: lightness `l` from `0.0` (black) to `1.0` (white),
/// `a` from green (negative) to red (positive), `b` from blue (negative) to
/// yellow (positive), and alpha from `0.0` (transparent) to `1.0` (opaque,
/// the default).
///
/// Oklab is perceptual: a change of a unit looks about as big for any color,
/// unlike in RGB or HSL. Colors of [`Rgb`](crate::Rgb) have `a` from about
/// `-0.23` to `0.28` and `b` from about `-0.31` to `0.20`.
///
/// Lightness and alpha out of range are clamped. `a` and `b` have no range:
/// only infinity becomes `0.0`. `NaN` becomes `0.0` everywhere. This holds
/// wherever the values come from (`new`, `From`, setters).
///
/// Needs the `std` or the `libm` feature.
///
/// # Example
/// ```
/// use colorsys::{Oklab, Rgb};
///
/// let lab = Oklab::from(Rgb::from([255, 0, 0]));
/// assert!((lab.lightness() - 0.628).abs() < 1e-3);
/// assert!((lab.a() - 0.225).abs() < 1e-3);
/// assert!((lab.b() - 0.126).abs() < 1e-3);
///
/// assert_eq!(Rgb::from(lab).to_hex_string(), "#ff0000");
/// ```
#[derive(Debug, PartialEq, Clone, Copy)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(from = "OklabSerde"))]
pub struct Oklab {
  pub(crate) l: f64,
  pub(crate) a: f64,
  pub(crate) b: f64,
  /// `1.0` for an opaque color
  pub(crate) alpha: f64,
}

// `a` is a unit of Oklab, so alpha is `alpha`.
serde_def!(Oklab, OklabSerde, [l, a, b], alpha);

alpha_def!(Oklab, alpha);

impl Oklab {
  /// Opaque color; lightness is clamped to `0.0..=1.0`. Add alpha with
  /// [`with_alpha`](Oklab::with_alpha).
  /// ```
  /// use colorsys::Oklab;
  /// let c = Oklab::new(0.7, 0.1, -0.05).with_alpha(0.5);
  /// assert_eq!(c.to_array(), [0.7, 0.1, -0.05]);
  /// assert_eq!(c.alpha(), 0.5);
  ///
  /// assert_eq!(Oklab::new(1.5, 0.0, 0.0).lightness(), 1.0);
  /// ```
  #[inline]
  #[must_use]
  pub const fn new(l: f64, a: f64, b: f64) -> Oklab {
    Oklab {
      l: normalize_ratio(l),
      a: normalize_unbounded(a),
      b: normalize_unbounded(b),
      alpha: RATIO_MAX,
    }
  }

  /// `oklab(l a b)`, or `oklab(l a b / alpha)` if alpha rounded to
  /// hundredths is below `1`. Lightness is rounded to 4 decimals, `a` and `b`
  /// to 5: enough for any color of [`Rgb`](crate::Rgb) to be read back as
  /// the same color.
  /// ```
  /// use colorsys::{Oklab, Rgb};
  /// let c = Oklab::from(Rgb::from([255, 128, 0]));
  /// assert_eq!(c.to_css_string(), "oklab(0.7319 0.11186 0.14836)");
  /// assert_eq!(c.with_alpha(0.5).to_css_string(), "oklab(0.7319 0.11186 0.14836 / 0.5)");
  /// ```
  #[must_use]
  pub fn to_css_string(&self) -> String {
    let [l, a, b] = [round(self.l, 4), round(self.a, 5), round(self.b, 5)];
    format("oklab", [l, a, b], self.alpha)
  }

  /// Lightness, `0.0..=1.0`.
  #[inline]
  #[must_use]
  pub const fn lightness(&self) -> f64 {
    self.l
  }
  /// Green (negative) to red (positive).
  #[inline]
  #[must_use]
  pub const fn a(&self) -> f64 {
    self.a
  }
  /// Blue (negative) to yellow (positive).
  #[inline]
  #[must_use]
  pub const fn b(&self) -> f64 {
    self.b
  }

  /// Sets lightness; clamped to `0.0..=1.0`, `NaN` becomes `0.0`.
  #[inline]
  pub const fn set_lightness(&mut self, val: f64) {
    self.l = normalize_ratio(val);
  }
  /// Sets `a`; `NaN` and infinity become `0.0`.
  #[inline]
  pub const fn set_a(&mut self, val: f64) {
    self.a = normalize_unbounded(val);
  }
  /// Sets `b`; `NaN` and infinity become `0.0`.
  #[inline]
  pub const fn set_b(&mut self, val: f64) {
    self.b = normalize_unbounded(val);
  }

  /// The same color with lightness `val`, clamped like in
  /// [`set_lightness`](Oklab::set_lightness).
  /// ```
  /// use colorsys::Oklab;
  ///
  /// let c = Oklab::new(0.5, 0.1, 0.1).with_lightness(0.8).with_b(-0.1);
  /// assert_eq!(c.to_array(), [0.8, 0.1, -0.1]);
  /// ```
  #[must_use]
  #[inline]
  pub const fn with_lightness(mut self, val: f64) -> Oklab {
    self.set_lightness(val);
    self
  }
  /// The same color with `a` set to `val`, like in [`set_a`](Oklab::set_a).
  #[must_use]
  #[inline]
  pub const fn with_a(mut self, val: f64) -> Oklab {
    self.set_a(val);
    self
  }
  /// The same color with `b` set to `val`, like in [`set_b`](Oklab::set_b).
  #[must_use]
  #[inline]
  pub const fn with_b(mut self, val: f64) -> Oklab {
    self.set_b(val);
    self
  }

  /// The color `t` of the way from this one to `other`: `0.0` gives this
  /// color, `1.0` gives `other`, `0.5` the middle. `t` out of `0.0..=1.0` is
  /// clamped, `NaN` is `0.0`.
  ///
  /// Like CSS `color-mix(in oklab, ..)`; Oklab is also where CSS
  /// interpolates colors when no color space is given. The mix changes
  /// about evenly to the eye, which makes it the one for gradients.
  /// Alpha is premultiplied, as in [`Rgb::mix`](crate::Rgb::mix).
  /// ```
  /// use colorsys::{Oklab, Rgb};
  /// let red = Oklab::from(Rgb::from([255, 0, 0]));
  /// let blue = Oklab::from(Rgb::from([0, 0, 255]));
  /// let mix = Rgb::from(red.mix(blue, 0.5));
  /// // lighter than the middle in sRGB, `#800080`
  /// assert_eq!(mix.to_hex_string(), "#8c53a2");
  /// ```
  #[must_use]
  #[inline]
  pub fn mix(self, other: Oklab, t: f64) -> Oklab {
    match normalize_ratio(t) {
      0.0 => self,
      1.0 => other,
      t => {
        let (lab, alpha) = mix_units(
          (self.to_array(), self.alpha),
          (other.to_array(), other.alpha),
          t,
        );
        Oklab::from(lab).with_alpha(alpha)
      }
    }
  }

  /// `true` if the color is in the range of [`Rgb`](crate::Rgb), so that
  /// `Rgb::from` keeps it. Otherwise `Rgb::from` lowers its chroma, the
  /// distance from gray, keeping lightness and hue up to a difference the eye
  /// cannot see.
  /// ```
  /// use colorsys::{Oklab, Rgb};
  /// assert!(Oklab::from(Rgb::from([255, 128, 0])).is_in_rgb_gamut());
  /// assert!(!Oklab::new(0.6, 0.5, 0.0).is_in_rgb_gamut());
  /// ```
  #[must_use]
  pub fn is_in_rgb_gamut(&self) -> bool {
    lab_in_rgb(self.to_array())
  }

  /// The distance to `other` as the eye sees it: the straight line between
  /// the colors in Oklab, ΔEOK of CSS Color 4. `0.0` for the same color,
  /// `1.0` from black to white; below about `0.02` the colors look the same.
  /// Alpha is ignored.
  ///
  /// The nearest color of a palette:
  /// ```
  /// use colorsys::{Oklab, Rgb};
  ///
  /// let palette = [[255, 0, 0], [255, 128, 0], [0, 128, 255]]
  ///   .map(|c| Oklab::from(Rgb::from(c)));
  /// let color = Oklab::from(Rgb::from([250, 140, 40]));
  /// let nearest = palette
  ///   .iter()
  ///   .min_by(|a, b| color.distance(a).total_cmp(&color.distance(b)))
  ///   .unwrap();
  /// assert_eq!(Rgb::from(nearest).to_hex_string(), "#ff8000");
  /// ```
  #[must_use]
  pub fn distance(&self, other: &Oklab) -> f64 {
    delta_e(self.to_array(), other.to_array())
  }

  /// `true` if every unit and alpha differ by at most `1e-9`. To compare
  /// different color models, convert first: `lab.approx_eq(&Oklab::from(rgb))`.
  #[must_use]
  pub fn approx_eq(&self, other: &Oklab) -> bool {
    self.approx_eq_eps(other, DEFAULT_APPROX_EQ_PRECISION)
  }

  /// `true` if every unit and alpha differ by at most `precision`.
  /// ```
  /// use colorsys::Oklab;
  /// let a = Oklab::new(0.5, 0.1, 0.1);
  /// let b = Oklab::new(0.5001, 0.1, 0.1);
  /// assert!(!a.approx_eq(&b));
  /// assert!(a.approx_eq_eps(&b, 0.001));
  /// ```
  #[must_use]
  pub fn approx_eq_eps(&self, other: &Oklab, precision: f64) -> bool {
    approx_arrays(self.to_array_alpha(), other.to_array_alpha(), precision)
  }
}

/// Opaque black: `Oklab::new(0.0, 0.0, 0.0)`.
impl Default for Oklab {
  fn default() -> Oklab {
    Oklab::new(0.0, 0.0, 0.0)
  }
}

/// Parses CSS `oklab(l a b)` / `oklab(l a b / alpha)`, values separated by
/// spaces:
/// - lightness is a number `0..=1` or a percentage (`100%` is `1`);
/// - `a` and `b` are numbers or percentages (`100%` is `0.4`);
/// - alpha is a number `0..=1` or a percentage;
/// - `none` is `0`.
///
/// Case and whitespace around values are ignored. Numbers out of range are
/// brought into range like in [`new`](Oklab::new); non-finite ones (`inf`,
/// `nan`, `1e999`) are an error.
/// ```
/// use colorsys::Oklab;
///
/// let c: Oklab = "oklab(0.7 0.1 -0.05)".parse().unwrap();
/// assert_eq!(c.to_array(), [0.7, 0.1, -0.05]);
///
/// let d: Oklab = "oklab(70% 25% -12.5% / 50%)".parse().unwrap();
/// assert!(d.approx_eq(&c.with_alpha(0.5)));
/// ```
impl core::str::FromStr for Oklab {
  type Err = ParseError;
  fn from_str(s: &str) -> Result<Oklab, ParseError> {
    if !starts_with_ignore_case(s, "oklab") {
      return Err(ParseError::UnknownFormat);
    }
    parse_oklab(s).map(Oklab::from).ok_or(ParseError::InvalidOklab)
  }
}

/// Formats the color as a CSS string, same as
/// [`to_css_string`](Oklab::to_css_string). Width, fill and alignment are
/// supported.
impl core::fmt::Display for Oklab {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.pad(&self.to_css_string())
  }
}
