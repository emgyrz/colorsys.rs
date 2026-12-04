use crate::consts::{ALL_MIN, HUE_MAX, PERCENT_MAX};

use super::Hsl;

/// Color transformations. They return a new color, so they can be chained:
/// `hsl.lighten(10.0).rotate_hue(30.0)`; to change a color in place write
/// `hsl = hsl.lighten(10.0)`. Alpha is kept.
impl Hsl {
  /// Adds `amt` to lightness, in percentage points: `10.0` turns lightness
  /// `50` into `60`. Negative values darken; the result is clamped to
  /// `0..=100`.
  /// ```
  /// use colorsys::Hsl;
  /// let c = Hsl::new(120.0, 50.0, 50.0);
  /// assert_eq!(c.lighten(10.0).lightness(), 60.0);
  /// assert_eq!(c.lighten(-80.0).lightness(), 0.0);
  /// ```
  #[must_use]
  pub const fn lighten(self, amt: f64) -> Hsl {
    let mut c = self;
    c.set_lightness(c.l + amt);
    c
  }

  /// Adds `amt` to saturation, in percentage points. Negative values
  /// desaturate; the result is clamped to `0..=100`.
  /// ```
  /// use colorsys::Hsl;
  /// let c = Hsl::new(120.0, 50.0, 50.0);
  /// assert_eq!(c.saturate(20.0).saturation(), 70.0);
  /// assert_eq!(c.saturate(80.0).saturation(), 100.0);
  /// ```
  #[must_use]
  pub const fn saturate(self, amt: f64) -> Hsl {
    let mut c = self;
    c.set_saturation(c.s + amt);
    c
  }

  /// Rotates hue by `deg` degrees; the result wraps around `0..360`.
  /// ```
  /// use colorsys::Hsl;
  /// let c = Hsl::new(300.0, 50.0, 50.0);
  /// assert_eq!(c.rotate_hue(90.0).hue(), 30.0);
  /// assert_eq!(c.rotate_hue(-330.0).hue(), 330.0);
  /// ```
  #[must_use]
  pub const fn rotate_hue(self, deg: f64) -> Hsl {
    let mut c = self;
    c.set_hue(c.h + deg);
    c
  }

  /// Shade of gray with the same lightness: hue and saturation become `0`,
  /// as in CSS preprocessors. The same as
  /// [`Rgb::grayscale`](crate::Rgb::grayscale).
  /// ```
  /// use colorsys::Hsl;
  /// let gray = Hsl::new(120.0, 50.0, 40.0).grayscale();
  /// assert_eq!(gray.to_array(), [0.0, 0.0, 40.0]);
  /// ```
  #[must_use]
  pub const fn grayscale(self) -> Hsl {
    let mut c = self;
    c.h = ALL_MIN;
    c.s = ALL_MIN;
    c
  }

  /// Same result as [`Rgb::invert`](crate::Rgb::invert): hue is rotated by
  /// 180°, lightness is mirrored (`100 - l`), saturation is unchanged.
  /// ```
  /// use colorsys::Hsl;
  /// let c = Hsl::new(30.0, 100.0, 20.0).invert();
  /// assert_eq!(c.to_array(), [210.0, 100.0, 80.0]);
  /// ```
  #[must_use]
  pub const fn invert(self) -> Hsl {
    let mut c = self.rotate_hue(HUE_MAX * 0.5);
    c.set_lightness(PERCENT_MAX - c.l);
    c
  }
}

#[cfg(test)]
mod test {
  use crate::{Hsl, Rgb};

  #[test]
  fn invert_matches_rgb() {
    let colors = [[0.0, 100.0, 20.0], [210.0, 40.0, 70.0], [95.0, 0.0, 33.0]];
    for t in colors {
      let mut hsl = Hsl::from(t);
      let mut rgb = Rgb::from(&hsl);
      hsl = hsl.invert();
      rgb = rgb.invert();
      assert!(Rgb::from(&hsl).approx_eq_eps(&rgb, 1e-9), "{:?}", t);
    }
  }
}
