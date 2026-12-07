use crate::consts::{HUE_MAX, PERCENT_MAX};

use super::Hsl;
use crate::common::mix::{mix_hue, mix_units};
use crate::normalize::normalize_ratio;

/// Color transformations. They return a new color, so they can be chained:
/// `hsl.lighten(10.0).rotate_hue(30.0)`; to change a color in place write
/// `hsl = hsl.lighten(10.0)`. Alpha is kept, except in [`mix`](Hsl::mix),
/// which mixes it too.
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
    self.with_lightness(self.l + amt)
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
    self.with_saturation(self.s + amt)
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
    self.with_hue(self.h + deg)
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
    Hsl { h: 0.0, s: 0.0, ..self }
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
    let c = self.rotate_hue(HUE_MAX * 0.5);
    c.with_lightness(PERCENT_MAX - c.l)
  }

  /// The color `t` of the way from this one to `other`: `0.0` gives this
  /// color, `1.0` gives `other`, `0.5` the middle. `t` out of `0.0..=1.0` is
  /// clamped, `NaN` is `0.0`.
  ///
  /// Saturation and lightness are mixed as numbers, hue along the shorter
  /// arc of the circle, like CSS `color-mix(in hsl, ..)` does. A gray
  /// (saturation `0`) has no hue of its own: the mix takes the hue of the
  /// other color. Alpha is premultiplied, as in [`Rgb::mix`](crate::Rgb::mix).
  /// ```
  /// use colorsys::Hsl;
  /// let red = Hsl::new(0.0, 100.0, 50.0);
  /// let blue = Hsl::new(240.0, 100.0, 50.0);
  /// // through magenta, the shorter way, not through green
  /// assert_eq!(red.mix(blue, 0.5).to_css_string(), "hsl(300,100%,50%)");
  ///
  /// let gray = Hsl::new(0.0, 0.0, 50.0);
  /// assert_eq!(gray.mix(blue, 0.5).to_css_string(), "hsl(240,50%,50%)");
  /// ```
  #[must_use]
  #[inline]
  pub fn mix(self, other: Hsl, t: f64) -> Hsl {
    let hue = |c: Hsl| (c.s != 0.0).then_some(c.h);
    match normalize_ratio(t) {
      0.0 => self,
      1.0 => other,
      t => {
        let h = mix_hue(hue(self), hue(other), t);
        let ([s, l], alpha) = mix_units(
          ([self.s, self.l], self.a),
          ([other.s, other.l], other.a),
          t,
        );
        Hsl::new(h, s, l).with_alpha(alpha)
      }
    }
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
