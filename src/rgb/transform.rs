use consts::RGB_UNIT_MAX;

use super::Rgb;
use super::grayscale::{GrayScaleMethod, gray_level};
use crate::common::mix::mix_units;
use crate::normalize::{normalize_ratio, normalize_rgb_unit};
use crate::{Hsl, consts};

/// Color transformations. They return a new color, so they can be chained:
/// `rgb.lighten(10.0).rotate_hue(30.0)`; to change a color in place write
/// `rgb = rgb.lighten(10.0)`. Alpha is kept, except in [`mix`](Rgb::mix),
/// which mixes it too. [`lighten`](Rgb::lighten), [`saturate`](Rgb::saturate)
/// and [`rotate_hue`](Rgb::rotate_hue) work in HSL, see the same methods of
/// [`Hsl`]; `mix` works in sRGB.
impl Rgb {
  /// Adds `amt` to HSL lightness, in percentage points: `10.0` turns
  /// lightness `50` into `60`. Negative values darken; the result is clamped
  /// to `0..=100`.
  /// ```
  /// use colorsys::Rgb;
  /// let rgb = Rgb::from([30.0, 108.0, 77.0]);
  ///
  /// assert_eq!(rgb.lighten(20.0).to_css_string(), "rgb(52,188,134)");
  /// assert_eq!(rgb.lighten(-20.0).to_css_string(), "rgb(8,28,20)");
  /// assert_eq!(rgb.lighten(301.123).to_css_string(), "rgb(255,255,255)");
  /// ```
  #[must_use]
  pub fn lighten(self, amt: f64) -> Rgb {
    Rgb::from(Hsl::from(self).lighten(amt))
  }

  /// Adds `amt` to HSL saturation, in percentage points. Negative values
  /// desaturate; the result is clamped to `0..=100`.
  /// ```
  /// use colorsys::Rgb;
  /// let rgb = Rgb::from([30.0, 108.0, 77.0]);
  /// assert_eq!(rgb.saturate(20.0).to_css_string(), "rgb(16,122,80)");
  /// assert_eq!(rgb.saturate(-100.0).to_css_string(), "rgb(69,69,69)");
  /// ```
  #[must_use]
  pub fn saturate(self, amt: f64) -> Rgb {
    Rgb::from(Hsl::from(self).saturate(amt))
  }

  /// Rotates HSL hue by `deg` degrees; the result wraps around `0..360`.
  /// ```
  /// use colorsys::Rgb;
  /// let red = Rgb::from([255, 0, 0]);
  /// assert_eq!(red.rotate_hue(120.0).to_hex_string(), "#00ff00");
  /// assert_eq!(red.rotate_hue(-120.0).to_hex_string(), "#0000ff");
  /// ```
  #[must_use]
  pub fn rotate_hue(self, deg: f64) -> Rgb {
    Rgb::from(Hsl::from(self).rotate_hue(deg))
  }

  /// Shade of gray with the same HSL lightness: every channel becomes the
  /// average of the largest and the smallest one
  /// ([`GrayScaleMethod::HslLightness`]), as in CSS preprocessors. The same
  /// as [`Hsl::grayscale`].
  /// ```
  /// use colorsys::Rgb;
  /// let gray = Rgb::from([200.0, 100.0, 50.0]).grayscale();
  /// assert_eq!(gray.to_array(), [125.0, 125.0, 125.0]);
  /// ```
  #[must_use]
  pub fn grayscale(self) -> Rgb {
    self.grayscale_with(GrayScaleMethod::HslLightness)
  }

  /// Shade of gray computed with the given method, see [`GrayScaleMethod`].
  /// ```
  /// use colorsys::{GrayScaleMethod, Rgb};
  /// let gray = Rgb::from([200.0, 100.0, 50.0]).grayscale_with(GrayScaleMethod::Rec709);
  /// assert_eq!(gray.to_u8(), [118, 118, 118]);
  /// ```
  #[must_use]
  pub fn grayscale_with(self, method: GrayScaleMethod) -> Rgb {
    let y = normalize_rgb_unit(gray_level(self.to_array(), method));
    Rgb { r: y, g: y, b: y, ..self }
  }

  /// Inverts every channel: `255 - value`.
  /// ```
  /// use colorsys::Rgb;
  /// let c = Rgb::from([255, 128, 0]).invert();
  /// assert_eq!(c.to_u8(), [0, 127, 255]);
  /// ```
  #[must_use]
  pub const fn invert(self) -> Rgb {
    Rgb {
      r: RGB_UNIT_MAX - self.r,
      g: RGB_UNIT_MAX - self.g,
      b: RGB_UNIT_MAX - self.b,
      ..self
    }
  }

  /// The color `t` of the way from this one to `other`: `0.0` gives this
  /// color, `1.0` gives `other`, `0.5` the middle. `t` out of `0.0..=1.0` is
  /// clamped, `NaN` is `0.0`.
  ///
  /// The channels are mixed as stored, in sRGB, like CSS
  /// `color-mix(in srgb, ..)` does. Alpha is premultiplied, as in CSS: a
  /// color counts as much as it is opaque, so a transparent one does not
  /// tint the mix. For gradients mix `Oklab` colors instead: in sRGB the
  /// middle of two colors often looks duller and darker than expected.
  /// ```
  /// use colorsys::Rgb;
  /// let red = Rgb::from([255, 0, 0]);
  /// let blue = Rgb::from([0, 0, 255]);
  /// assert_eq!(red.mix(blue, 0.5).to_array(), [127.5, 0.0, 127.5]);
  /// assert_eq!(red.mix(blue, 0.0), red);
  ///
  /// // a transparent color makes the mix transparent, not bluer
  /// let mix = red.mix(blue.with_alpha(0.0), 0.5);
  /// assert_eq!(mix.to_css_string(), "rgba(255,0,0,0.5)");
  /// ```
  #[must_use]
  #[inline]
  pub fn mix(self, other: Rgb, t: f64) -> Rgb {
    match normalize_ratio(t) {
      0.0 => self,
      1.0 => other,
      t => {
        let (rgb, alpha) =
          mix_units((self.to_array(), self.a), (other.to_array(), other.a), t);
        Rgb::from(rgb).with_alpha(alpha)
      }
    }
  }
}

#[cfg(test)]
mod test {
  use crate::Rgb;

  #[test]
  fn lighten_darken_test() {
    let asserts = [
      ([30.0, 108.0, 77.0], 20.0, [52, 188, 134]),
      ([30.0, 108.0, 77.0], 90.0, [255, 255, 255]),
      ([30.0, 108.0, 77.0], -20.0, [8, 28, 20]),
      ([0.0, 0.0, 0.0], 50.0, [128, 128, 128]),
      ([0.0, 0.0, 0.0], -50.0, [0, 0, 0]),
      ([0.0, 0.0, 0.0], 300.5, [255, 255, 255]),
    ];

    for a in asserts.iter() {
      let (origin, amt, result) = *a;
      let mut rgb = Rgb::from(origin);
      rgb = rgb.lighten(amt);
      assert_eq!(rgb.to_u8(), result);
    }
  }
}
