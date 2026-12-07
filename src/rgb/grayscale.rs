use crate::consts::{REC601_FACTORS, REC709_FACTORS, REC2100_FACTORS};

/// How [`Rgb::grayscale_with`](crate::Rgb::grayscale_with) computes the
/// gray level `y`; every channel becomes `y`. Weights are applied to the
/// stored (gamma-encoded) values, so the weighted methods give luma, not
/// linear luminance.
///
/// More methods may be added, so the enum is `#[non_exhaustive]`.
/// ```
/// use colorsys::{GrayScaleMethod, Rgb};
///
/// let c = Rgb::from([200.0, 100.0, 50.0]);
/// assert_eq!(c.grayscale_with(GrayScaleMethod::Average).red(), 350.0 / 3.0);
/// assert_eq!(c.grayscale_with(GrayScaleMethod::HslLightness).red(), 125.0);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum GrayScaleMethod {
  /// `(r + g + b) / 3`.
  Average,
  /// `(max + min) / 2` of the channels: the HSL lightness of the color, which
  /// is kept. The default of
  /// [`Rgb::grayscale`](crate::Rgb::grayscale), as in CSS preprocessors.
  HslLightness,
  /// Luma by ITU-R BT.601 (SDTV): `0.299 r + 0.587 g + 0.114 b`.
  Rec601,
  /// Luma by ITU-R BT.709 (HDTV):
  /// `0.2126 r + 0.7152 g + 0.0722 b`, the weights of CSS
  /// `filter: grayscale(1)`.
  Rec709,
  /// Luma by ITU-R BT.2100 (UHDTV, HDR): `0.2627 r + 0.6780 g + 0.0593 b`.
  Rec2100,
}

/// The gray level `y` of a color, `[r, g, b]`, by `method`.
pub(crate) fn gray_level([r, g, b]: [f64; 3], method: GrayScaleMethod) -> f64 {
  // `fr r + fg g + fb b` with `fb = 1 - fr - fg`, written so that a gray,
  // white too, gives exactly its own level
  let weighted = |[fr, fg, _]: [f64; 3]| b + (r - b) * fr + (g - b) * fg;
  match method {
    GrayScaleMethod::Average => (r + g + b) / 3.0,
    GrayScaleMethod::HslLightness => (r.max(g).max(b) + r.min(g).min(b)) / 2.0,
    GrayScaleMethod::Rec601 => weighted(REC601_FACTORS),
    GrayScaleMethod::Rec709 => weighted(REC709_FACTORS),
    GrayScaleMethod::Rec2100 => weighted(REC2100_FACTORS),
  }
}

#[cfg(test)]
mod test {
  use super::GrayScaleMethod::*;
  use crate::Rgb;

  #[test]
  fn weighted_grayscale_is_gray() {
    for (method, expected) in
      [(Rec601, 124.2), (Rec709, 117.65), (Rec2100, 123.305)]
    {
      let gray = Rgb::from([200.0, 100.0, 50.0]).grayscale_with(method);
      for v in gray.to_array() {
        assert!((v - expected).abs() < 0.01, "{} != {}", v, expected);
      }
    }
  }
}
