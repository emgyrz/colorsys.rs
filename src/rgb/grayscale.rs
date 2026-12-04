use super::Rgb;

/// How [`Rgb::grayscale_with`] computes the gray level `y`; every channel
/// becomes `y`. Weights are applied to the stored (gamma-encoded sRGB)
/// values, so the weighted methods give luma, not linear luminance.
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
  /// is kept. The default of [`Rgb::grayscale`], as in CSS preprocessors.
  HslLightness,
  /// Luma by ITU-R BT.601 (SDTV): `0.299 r + 0.587 g + 0.114 b`.
  Rec601,
  /// Luma by ITU-R BT.709 (HDTV, sRGB primaries):
  /// `0.2126 r + 0.7152 g + 0.0722 b`, the weights of CSS
  /// `filter: grayscale(1)`.
  Rec709,
  /// Luma by ITU-R BT.2100 (UHDTV, HDR): `0.2627 r + 0.6780 g + 0.0593 b`.
  Rec2100,
}

const R_REC601_FACTOR: f64 = 0.299;
const G_REC601_FACTOR: f64 = 0.587;
const B_REC601_FACTOR: f64 = 0.114;
const REC601_FACTORS: [f64; 3] =
  [R_REC601_FACTOR, G_REC601_FACTOR, B_REC601_FACTOR];

const R_REC709_FACTOR: f64 = 0.2126;
const G_REC709_FACTOR: f64 = 0.7152;
const B_REC709_FACTOR: f64 = 0.0722;
const REC709_FACTORS: [f64; 3] =
  [R_REC709_FACTOR, G_REC709_FACTOR, B_REC709_FACTOR];

const R_REC2100_FACTOR: f64 = 0.2627;
const G_REC2100_FACTOR: f64 = 0.6780;
const B_REC2100_FACTOR: f64 = 0.0593;
const REC2100_FACTORS: [f64; 3] =
  [R_REC2100_FACTOR, G_REC2100_FACTOR, B_REC2100_FACTOR];

fn set_gray(rgb: &mut Rgb, y: f64) {
  rgb.r = y;
  rgb.g = y;
  rgb.b = y;
}

/// Sets every channel to the weighted sum (luma) of the channels.
fn mul(rgb: &mut Rgb, [fr, fg, fb]: [f64; 3]) {
  let y = rgb.r * fr + rgb.g * fg + rgb.b * fb;
  set_gray(rgb, y);
}

fn rgb_to_grayscale_rec601(rgb: &mut Rgb) {
  mul(rgb, REC601_FACTORS)
}

fn rgb_to_grayscale_rec709(rgb: &mut Rgb) {
  mul(rgb, REC709_FACTORS);
}

fn rgb_to_grayscale_rec2100(rgb: &mut Rgb) {
  mul(rgb, REC2100_FACTORS);
}

fn rgb_to_grayscale_avg(rgb: &mut Rgb) {
  set_gray(rgb, (rgb.r + rgb.g + rgb.b) / 3.0);
}

fn rgb_to_grayscale_hsl_lightness(rgb: &mut Rgb) {
  let max = rgb.r.max(rgb.g).max(rgb.b);
  let min = rgb.r.min(rgb.g).min(rgb.b);
  set_gray(rgb, (max + min) / 2.0);
}

pub fn rgb_grayscale(rgb: &mut Rgb, method: GrayScaleMethod) {
  match method {
    GrayScaleMethod::Average => rgb_to_grayscale_avg(rgb),
    GrayScaleMethod::HslLightness => rgb_to_grayscale_hsl_lightness(rgb),
    GrayScaleMethod::Rec601 => rgb_to_grayscale_rec601(rgb),
    GrayScaleMethod::Rec709 => rgb_to_grayscale_rec709(rgb),
    GrayScaleMethod::Rec2100 => rgb_to_grayscale_rec2100(rgb),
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
      let mut rgb = Rgb::from([200.0, 100.0, 50.0]);
      rgb = rgb.grayscale_with(method);
      for v in rgb.to_array() {
        assert!((v - expected).abs() < 0.01, "{} != {}", v, expected);
      }
    }
  }
}
