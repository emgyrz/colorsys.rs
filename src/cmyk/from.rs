use crate::converters::{cmyk_to_rgb, rgb_to_cmyk};
use crate::{Cmyk, Hsl, Rgb};

array_def!(Cmyk, 4, [c, m, y, k], a, "Cyan, magenta, yellow and key");

/// Naive conversion without a color profile: `k = 1 - max(r, g, b)`.
/// Pure black is `[0, 0, 0, 100]`. Alpha is kept.
/// ```
/// use colorsys::{Cmyk, Rgb};
/// assert_eq!(Cmyk::from(Rgb::from([255, 0, 0])).to_array(), [0.0, 100.0, 100.0, 0.0]);
/// ```
impl From<&Rgb> for Cmyk {
  #[inline]
  fn from(rgb: &Rgb) -> Self {
    rgb_to_cmyk(rgb)
  }
}

/// Naive conversion without a color profile: `r = 255 (1 - c)(1 - k)`, etc.
/// Alpha is kept.
impl From<&Cmyk> for Rgb {
  #[inline]
  fn from(cmyk: &Cmyk) -> Self {
    cmyk_to_rgb(cmyk)
  }
}

/// Through `Rgb`: the same as `Cmyk::from(Rgb::from(hsl))`. Alpha is kept.
impl From<&Hsl> for Cmyk {
  #[inline]
  fn from(hsl: &Hsl) -> Self {
    Cmyk::from(Rgb::from(hsl))
  }
}

/// Through `Rgb`: the same as `Hsl::from(Rgb::from(cmyk))`. Alpha is kept.
impl From<&Cmyk> for Hsl {
  #[inline]
  fn from(cmyk: &Cmyk) -> Self {
    Hsl::from(Rgb::from(cmyk))
  }
}

from_owned!(Rgb => Cmyk, Cmyk => Rgb, Hsl => Cmyk, Cmyk => Hsl);
