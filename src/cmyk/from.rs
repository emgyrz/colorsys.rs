use crate::converters::{cmyk_to_rgb, rgb_to_cmyk};
use crate::{Cmyk, Hsl, Rgb};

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

impl From<Rgb> for Cmyk {
  #[inline]
  fn from(rgb: Rgb) -> Self {
    rgb_to_cmyk(&rgb)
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

impl From<Cmyk> for Rgb {
  #[inline]
  fn from(cmyk: Cmyk) -> Self {
    cmyk_to_rgb(&cmyk)
  }
}

/// Through `Rgb`: the same as `Cmyk::from(Rgb::from(hsl))`. Alpha is kept.
impl From<&Hsl> for Cmyk {
  #[inline]
  fn from(hsl: &Hsl) -> Self {
    Cmyk::from(Rgb::from(hsl))
  }
}

impl From<Hsl> for Cmyk {
  #[inline]
  fn from(hsl: Hsl) -> Self {
    Cmyk::from(&hsl)
  }
}

/// Through `Rgb`: the same as `Hsl::from(Rgb::from(cmyk))`. Alpha is kept.
impl From<&Cmyk> for Hsl {
  #[inline]
  fn from(cmyk: &Cmyk) -> Self {
    Hsl::from(Rgb::from(cmyk))
  }
}

impl From<Cmyk> for Hsl {
  #[inline]
  fn from(cmyk: Cmyk) -> Self {
    Hsl::from(&cmyk)
  }
}

/// Cyan, magenta, yellow and key; opaque.
impl From<[f64; 4]> for Cmyk {
  #[inline]
  fn from([c, m, y, k]: [f64; 4]) -> Self {
    Cmyk::new(c, m, y, k)
  }
}

impl Cmyk {
  /// Cyan, magenta, yellow and key.
  #[inline]
  #[must_use]
  pub const fn to_array(&self) -> [f64; 4] {
    [self.c, self.m, self.y, self.k]
  }

  /// Cyan, magenta, yellow, key and alpha.
  #[inline]
  #[must_use]
  pub const fn to_array_alpha(&self) -> [f64; 5] {
    [self.c, self.m, self.y, self.k, self.a]
  }
}
