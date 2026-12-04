use crate::consts::RGB_UNIT_MAX;
use crate::converters::*;
use crate::{Hsl, Rgb};

/// Red, green and blue; opaque.
/// ```
/// use colorsys::Rgb;
/// assert_eq!(Rgb::from([255, 128, 0]).to_hex_string(), "#ff8000");
/// ```
impl From<[u8; 3]> for Rgb {
  #[inline]
  fn from([r, g, b]: [u8; 3]) -> Rgb {
    Rgb::new(r.into(), g.into(), b.into())
  }
}

/// Red, green and blue; opaque.
impl From<[f64; 3]> for Rgb {
  #[inline]
  fn from([r, g, b]: [f64; 3]) -> Rgb {
    Rgb::new(r, g, b)
  }
}

/// Red, green, blue and alpha, all `0..=255` as in `#rrggbbaa`: alpha `255`
/// is opaque, `0` is transparent. Mind it with literals:
/// `Rgb::from([255, 0, 0, 1])` is almost transparent.
/// ```
/// use colorsys::Rgb;
/// let c = Rgb::from([255, 128, 0, 102]);
/// assert_eq!(c.alpha(), 0.4);
/// assert_eq!(c.to_hexa_string(), "#ff800066");
/// ```
impl From<[u8; 4]> for Rgb {
  #[inline]
  fn from([r, g, b, a]: [u8; 4]) -> Rgb {
    Rgb::new(r.into(), g.into(), b.into())
      .with_alpha(f64::from(a) / RGB_UNIT_MAX)
  }
}

/// The last value is alpha.
impl From<[f64; 4]> for Rgb {
  #[inline]
  fn from([r, g, b, a]: [f64; 4]) -> Rgb {
    Rgb::new(r, g, b).with_alpha(a)
  }
}

impl Rgb {
  /// Units rounded to the nearest integer.
  /// ```
  /// use colorsys::Rgb;
  /// assert_eq!(Rgb::from([12.7, 254.5, 0.4]).to_u8(), [13, 255, 0]);
  /// ```
  #[inline]
  #[must_use]
  pub const fn to_u8(&self) -> [u8; 3] {
    [round_u8(self.r), round_u8(self.g), round_u8(self.b)]
  }

  /// Units and alpha rounded to the nearest integer, all `0..=255`: alpha
  /// `255` is opaque, as in [`to_hexa_string`](Rgb::to_hexa_string).
  /// ```
  /// use colorsys::Rgb;
  /// let c = Rgb::from([12.7, 254.5, 0.4]).with_alpha(0.4);
  /// assert_eq!(c.to_u8_alpha(), [13, 255, 0, 102]);
  /// ```
  #[inline]
  #[must_use]
  pub const fn to_u8_alpha(&self) -> [u8; 4] {
    let [r, g, b] = self.to_u8();
    [r, g, b, round_u8(self.a * RGB_UNIT_MAX)]
  }

  /// Red, green and blue.
  /// ```
  /// use colorsys::Rgb;
  /// let [r, g, b] = Rgb::from([255, 128, 0]).to_array();
  /// assert_eq!((r, g, b), (255.0, 128.0, 0.0));
  /// ```
  #[inline]
  #[must_use]
  pub const fn to_array(&self) -> [f64; 3] {
    [self.r, self.g, self.b]
  }

  /// Red, green, blue and alpha.
  #[inline]
  #[must_use]
  pub const fn to_array_alpha(&self) -> [f64; 4] {
    [self.r, self.g, self.b, self.a]
  }
}

/// `v.round() as u8` for `v` in `0.0..=255.0`, without a libm call: adding
/// the largest value below 0.5 (not 0.5 itself, which would make
/// 0.49999999999999994 round up) and truncating.
#[inline]
const fn round_u8(v: f64) -> u8 {
  (v + 0.49999999999999994) as u8
}

#[inline]
fn from_hsl(hsl: &Hsl) -> Rgb {
  hsl_to_rgb(hsl)
}

/// Alpha is kept.
/// ```
/// use colorsys::{Hsl, Rgb};
/// let hsl = Hsl::new(48.0, 70.0, 50.0).with_alpha(0.5);
/// assert_eq!(Rgb::from(&hsl).to_css_string(), "rgba(217,181,38,0.5)");
/// ```
impl From<&Hsl> for Rgb {
  #[inline]
  fn from(hsl: &Hsl) -> Self {
    from_hsl(hsl)
  }
}

impl From<Hsl> for Rgb {
  #[inline]
  fn from(hsl: Hsl) -> Self {
    from_hsl(&hsl)
  }
}

#[cfg(test)]
mod test {
  use crate::Rgb;

  #[test]
  fn to_u8_rounds_like_round() {
    let mut values = vec![0.0, 0.49999999999999994, 254.5, 255.0];
    for k in 0..255 {
      let half = k as f64 + 0.5;
      // the neighbours of a positive `half`; `next_down` / `next_up` need
      // Rust 1.86
      let below = f64::from_bits(half.to_bits() - 1);
      let above = f64::from_bits(half.to_bits() + 1);
      values.extend([half, below, above]);
    }
    for v in values {
      let expected = v.round() as u8;
      assert_eq!(Rgb::from([v, 0.0, 0.0]).to_u8()[0], expected, "{v}");
    }
  }

  #[test]
  fn array_conversions() {
    let rgb = Rgb::from([12.7, 254.5, 0.4]);
    assert_eq!(rgb.to_u8(), [13, 255, 0]);
    assert_eq!(rgb.to_array(), [12.7, 254.5, 0.4]);
    assert_eq!(rgb.to_array_alpha(), [12.7, 254.5, 0.4, 1.0]);
    assert_eq!(
      Rgb::from([1.0, 2.0, 3.0, 0.5]).to_array_alpha(),
      [1.0, 2.0, 3.0, 0.5]
    );
    assert_eq!(Rgb::from([1u8, 2, 3]), Rgb::from([1.0, 2.0, 3.0]));
    assert_eq!(Rgb::from([1u8, 2, 3, 255]), Rgb::from([1.0, 2.0, 3.0]));
    assert_eq!(Rgb::from([1u8, 2, 3, 0]).alpha(), 0.0);
  }

  /// Every alpha byte survives `[u8; 4]` -> `Rgb` -> `[u8; 4]` and gives the
  /// same alpha digits as hex.
  #[test]
  fn u8_alpha_round_trip() {
    for a in 0..=255u8 {
      let rgb = Rgb::from([10, 20, 30, a]);
      assert_eq!(rgb.to_u8_alpha(), [10, 20, 30, a]);
      assert_eq!(&rgb.to_hexa_string()[7..], format!("{a:02x}"));
      let parsed: Rgb = format!("#0a141e{a:02x}").parse().unwrap();
      assert_eq!(parsed, rgb);
    }
  }
}
