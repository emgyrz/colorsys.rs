use crate::converters::rgb_to_hsl;

array_def!(Hsl, 3, [h, s, l], a, "Hue, saturation and lightness");

use super::{Hsl, Rgb};

/// Alpha is kept.
/// ```
/// use colorsys::{Hsl, Rgb};
/// let rgb = Rgb::from([215, 231, 236]).with_alpha(0.5);
/// assert_eq!(Hsl::from(&rgb).to_css_string(), "hsla(194,36%,88%,0.5)");
/// ```
impl From<&Rgb> for Hsl {
  #[inline]
  fn from(rgb: &Rgb) -> Self {
    rgb_to_hsl(rgb)
  }
}

from_owned!(Rgb => Hsl);
