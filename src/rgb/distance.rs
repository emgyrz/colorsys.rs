use super::Rgb;
use crate::Oklab;

impl Rgb {
  /// The distance to `other` as the eye sees it: ΔEOK of CSS Color 4, the
  /// [`Oklab::distance`] of the two colors. `0.0` for the same color, `1.0`
  /// from black to white; below about `0.02` the colors look the same. Alpha
  /// is ignored. Needs the `std` or the `libm` feature.
  ///
  /// Each call converts both colors to [`Oklab`]: to compare one color with
  /// many, convert them once and use [`Oklab::distance`].
  /// ```
  /// use colorsys::Rgb;
  ///
  /// let black = Rgb::from([0, 0, 0]);
  /// let white = Rgb::from([255, 255, 255]);
  /// assert_eq!(black.distance(&white), 1.0);
  ///
  /// // the same step of red, green and blue looks bigger in the dark
  /// let dark = black.distance(&Rgb::from([40, 40, 40]));
  /// let light = white.distance(&Rgb::from([215, 215, 215]));
  /// assert!(dark > 2.0 * light);
  ///
  /// // too close to tell apart
  /// let orange = Rgb::from([255, 128, 0]);
  /// assert!(orange.distance(&Rgb::from([255, 130, 2])) < 0.02);
  /// ```
  #[must_use]
  pub fn distance(&self, other: &Rgb) -> f64 {
    Oklab::from(self).distance(&Oklab::from(other))
  }
}
