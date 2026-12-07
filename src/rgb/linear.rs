use super::Rgb;
use crate::common::{linear_to_rgb, rgb_to_linear};

impl Rgb {
  /// Red, green and blue as linear light, `0.0..=1.0`: the gamma of sRGB
  /// removed, so that values add up like light does. Shaders, blending and
  /// lighting work with these. Alpha is not included, it is linear already.
  /// Needs the `std` or the `libm` feature.
  /// ```
  /// use colorsys::Rgb;
  /// let [r, g, b] = Rgb::from([255, 128, 0]).to_linear();
  /// assert_eq!((r, b), (1.0, 0.0));
  /// // half of 255 is about a fifth of the light
  /// assert!((g - 0.2158605).abs() < 1e-7);
  /// ```
  #[must_use]
  pub fn to_linear(&self) -> [f64; 3] {
    self.to_ratio().map(rgb_to_linear)
  }

  /// An opaque color from red, green and blue as linear light, the inverse
  /// of [`to_linear`](Rgb::to_linear). Values out of `0.0..=1.0` are clamped,
  /// `NaN` is `0.0`. Add alpha with [`with_alpha`](Rgb::with_alpha). Needs
  /// the `std` or the `libm` feature.
  /// ```
  /// use colorsys::Rgb;
  /// let c = Rgb::from_linear([1.0, 0.2158605, 0.0]);
  /// assert_eq!(c.to_u8(), [255, 128, 0]);
  ///
  /// // mixing light: the average of red and green light is a dark yellow
  /// // in linear terms, but brighter than the average of the stored values
  /// let [r1, g1, b1] = Rgb::from([255, 0, 0]).to_linear();
  /// let [r2, g2, b2] = Rgb::from([0, 255, 0]).to_linear();
  /// let mix = Rgb::from_linear([(r1 + r2) / 2.0, (g1 + g2) / 2.0, (b1 + b2) / 2.0]);
  /// assert_eq!(mix.to_u8(), [188, 188, 0]);
  /// ```
  #[must_use]
  pub fn from_linear(linear: [f64; 3]) -> Rgb {
    Rgb::from_ratio(linear.map(linear_to_rgb))
  }
}

#[cfg(test)]
mod tests {
  use crate::Rgb;

  #[test]
  fn round_trip_every_channel_value() {
    for v in 0..=255u8 {
      let rgb = Rgb::from([v, 0, 255 - v]);
      let back = Rgb::from_linear(rgb.to_linear());
      assert!(back.approx_eq(&rgb), "{v}: {back:?}");
      assert_eq!(back.to_u8(), rgb.to_u8(), "{v}");
    }
    assert_eq!(Rgb::from_linear([0.0, 1.0, 0.0]), Rgb::from([0, 255, 0]));
  }

  #[test]
  fn linear_grows_with_the_channel() {
    let mut prev = -1.0;
    for v in 0..=255u8 {
      let [r, _, _] = Rgb::from([v, 0, 0]).to_linear();
      assert!(r > prev, "{v}");
      prev = r;
    }
  }

  #[test]
  fn out_of_range_is_clamped() {
    let c = Rgb::from_linear([-0.5, 2.0, f64::NAN]);
    assert_eq!(c.to_array_alpha(), [0.0, 255.0, 0.0, 1.0]);
    let c = Rgb::from_linear([f64::INFINITY, f64::NEG_INFINITY, 0.5]);
    assert_eq!(c.to_array()[..2], [255.0, 0.0]);
  }

  #[test]
  fn alpha_is_not_part_of_it() {
    let c = Rgb::from([10, 200, 90]);
    assert_eq!(c.with_alpha(0.3).to_linear(), c.to_linear());
    assert_eq!(Rgb::from_linear(c.to_linear()).alpha(), 1.0);
  }
}
