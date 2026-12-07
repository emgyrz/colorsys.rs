use super::Rgb;
use crate::consts::{REC709_FACTORS, WCAG_FLARE};

impl Rgb {
  /// Relative luminance as defined by WCAG: from `0.0` for black to `1.0`
  /// for white. Alpha is ignored. Needs the `std` or the `libm` feature.
  ///
  /// Lightness of HSL tells little about it: yellow and blue of the same
  /// lightness differ more than tenfold.
  /// ```
  /// use colorsys::{Hsl, Rgb};
  ///
  /// assert_eq!(Rgb::from([255, 255, 255]).luminance(), 1.0);
  /// assert_eq!(Rgb::from([0, 0, 0]).luminance(), 0.0);
  ///
  /// let yellow = Rgb::from(Hsl::new(60.0, 100.0, 50.0));
  /// let blue = Rgb::from(Hsl::new(240.0, 100.0, 50.0));
  /// assert!((yellow.luminance() - 0.9278).abs() < 1e-4);
  /// assert!((blue.luminance() - 0.0722).abs() < 1e-4);
  /// ```
  #[must_use]
  pub fn luminance(&self) -> f64 {
    let [r, g, b] = self.to_linear();
    let [fr, fg, fb] = REC709_FACTORS;
    fr * r + fg * g + fb * b
  }

  /// Contrast ratio of two colors as defined by WCAG: from `1.0` for the
  /// same luminance to `21.0` for black and white. The order of the colors
  /// does not matter, alpha is ignored. WCAG asks for at least `4.5` for
  /// text, `3.0` for large text. Needs the `std` or the `libm` feature.
  ///
  /// Colors of other models are compared after `Rgb::from`.
  /// ```
  /// use colorsys::{Hsl, Rgb};
  ///
  /// let white = Rgb::from([255, 255, 255]);
  /// let black = Rgb::from([0, 0, 0]);
  /// assert_eq!(white.contrast_ratio(&black), 21.0);
  /// assert_eq!(black.contrast_ratio(&white), 21.0);
  ///
  /// let gray = Rgb::from([118, 118, 118]);
  /// assert!(gray.contrast_ratio(&white) >= 4.5);
  ///
  /// let text = Rgb::from(Hsl::new(210.0, 50.0, 40.0));
  /// assert!(text.contrast_ratio(&white) >= 4.5);
  /// ```
  #[must_use]
  pub fn contrast_ratio(&self, other: &Rgb) -> f64 {
    let (a, b) = (self.luminance(), other.luminance());
    let (lighter, darker) = if a > b { (a, b) } else { (b, a) };
    (lighter + WCAG_FLARE) / (darker + WCAG_FLARE)
  }

  /// `true` if black text on this color has a higher
  /// [contrast ratio](Rgb::contrast_ratio) than white text: luminance above
  /// about `0.179`, which is gray `#767676` and lighter. Then dark text and
  /// icons suit this background, otherwise light ones. The better of black
  /// and white always has a contrast of at least `4.58`, enough for text by
  /// WCAG. Alpha is ignored. Needs the `std` or the `libm` feature.
  /// ```
  /// use colorsys::Rgb;
  /// use colorsys::named::{BLACK, WHITE, YELLOW, BLUE};
  ///
  /// assert!(YELLOW.is_light());
  /// assert!(!BLUE.is_light());
  ///
  /// let bg = Rgb::from_hex("#3d7ab8").unwrap();
  /// let text = if bg.is_light() { BLACK } else { WHITE };
  /// assert!(text.contrast_ratio(&bg) >= 4.5);
  /// ```
  #[must_use]
  pub fn is_light(&self) -> bool {
    let y = self.luminance() + WCAG_FLARE;
    // the contrast with black is above the contrast with white
    y / WCAG_FLARE > (1.0 + WCAG_FLARE) / y
  }
}

#[cfg(test)]
mod tests {
  use crate::Rgb;
  use crate::named::{BLACK, WHITE};

  #[test]
  fn luminance_of_primaries() {
    let close = |a: f64, b: f64| (a - b).abs() < 1e-12;
    assert!(close(Rgb::from([255, 0, 0]).luminance(), 0.2126));
    assert!(close(Rgb::from([0, 255, 0]).luminance(), 0.7152));
    assert!(close(Rgb::from([0, 0, 255]).luminance(), 0.0722));
  }

  #[test]
  fn luminance_ignores_alpha() {
    let c = Rgb::from([10, 200, 90]);
    assert_eq!(c.luminance(), c.with_alpha(0.2).luminance());
  }

  #[test]
  fn contrast_ratio_known_values() {
    let on_white =
      |hex: &str| Rgb::from_hex(hex).unwrap().contrast_ratio(&WHITE);

    // #767676 is the lightest gray with a contrast of 4.5 on white
    let lightest_ok = on_white("#767676");
    assert!(lightest_ok > 4.5);
    assert!((lightest_ok - 4.5422).abs() < 1e-4);
    assert!(on_white("#777777") < 4.5);

    assert_eq!(WHITE.contrast_ratio(&WHITE), 1.0);
  }

  #[test]
  fn is_light_threshold_in_grays() {
    assert!(!Rgb::from([117, 117, 117]).is_light());
    assert!(Rgb::from([118, 118, 118]).is_light());
    assert!(WHITE.is_light());
    assert!(!BLACK.is_light());
  }

  #[test]
  fn is_light_picks_the_better_text_color() {
    for r in (0..=255).step_by(5) {
      for g in (0..=255).step_by(5) {
        for b in (0..=255).step_by(5) {
          let bg = Rgb::from([r, g, b]);
          let (on_black, on_white) =
            (bg.contrast_ratio(&BLACK), bg.contrast_ratio(&WHITE));
          assert_eq!(bg.is_light(), on_black > on_white, "{bg:?}");
          assert!(on_black.max(on_white) >= 4.58, "{bg:?}");
        }
      }
    }
  }

  #[test]
  fn is_light_ignores_alpha() {
    let c = Rgb::from([200, 200, 200]);
    assert!(c.with_alpha(0.0).is_light());
  }
}
