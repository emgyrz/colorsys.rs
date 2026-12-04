use crate::converters::*;

use super::{Hsl, Rgb};

/// Hue, saturation and lightness; opaque.
impl From<[f64; 3]> for Hsl {
  #[inline]
  fn from([h, s, l]: [f64; 3]) -> Hsl {
    Hsl::new(h, s, l)
  }
}

/// The last value is alpha.
impl From<[f64; 4]> for Hsl {
  #[inline]
  fn from([h, s, l, a]: [f64; 4]) -> Hsl {
    Hsl::new(h, s, l).with_alpha(a)
  }
}

impl Hsl {
  /// Hue, saturation and lightness.
  #[inline]
  #[must_use]
  pub const fn to_array(&self) -> [f64; 3] {
    [self.h, self.s, self.l]
  }

  /// Hue, saturation, lightness and alpha.
  #[inline]
  #[must_use]
  pub const fn to_array_alpha(&self) -> [f64; 4] {
    [self.h, self.s, self.l, self.a]
  }
}

#[inline]
fn from_rgb(rgb: &Rgb) -> Hsl {
  rgb_to_hsl(rgb)
}

/// Alpha is kept.
/// ```
/// use colorsys::{Hsl, Rgb};
/// let rgb = Rgb::from([215, 231, 236]).with_alpha(0.5);
/// assert_eq!(Hsl::from(&rgb).to_css_string(), "hsla(194,36%,88%,0.5)");
/// ```
impl From<&Rgb> for Hsl {
  #[inline]
  fn from(rgb: &Rgb) -> Self {
    from_rgb(rgb)
  }
}

impl From<Rgb> for Hsl {
  #[inline]
  fn from(rgb: Rgb) -> Self {
    from_rgb(&rgb)
  }
}
