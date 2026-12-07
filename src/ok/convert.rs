//! Conversions of the Oklab family on plain arrays. Nothing is clamped:
//! colors out of the range of `Rgb` keep their values, so that they can be
//! checked and brought into range.

use crate::common::{
  f64_atan2, f64_cbrt, f64_sin_cos, f64_sqrt, linear_to_rgb,
};
use crate::consts::{HUE_MAX, RGB_UNIT_MAX};

/// Chroma below this is gray: only rounding noise, so chroma and hue
/// become `0.0`. Grays of `Rgb` have chroma below `1e-15`; a difference of
/// `0.01` in one channel of `Rgb` already gives about `1.5e-5`.
pub(crate) const ACHROMATIC: f64 = 1e-12;

// The matrices of the Oklab model, with the largest coefficient of a row
// changed in the 8th to 10th decimal so that each row sums exactly to its
// value for white: grays then have `a` and `b` of about `0.0` and white has
// `l` of `1.0`. As published, white had `b` of `3.7e-8`. The reference
// values of the model, given to 6 decimals, do not change. Where the sum in
// `f64` still missed by a rounding error, one coefficient is changed in its
// last digits too, so that white converts to Oklab `[1, 0, 0]` and back to
// exactly white.

/// Linear RGB to LMS cone responses.
const RGB_TO_LMS: [[f64; 3]; 3] = [
  [0.4122214708, 0.5363325363, 0.0514459929],
  [0.2119034982, 0.6806995452, 0.1073969566],
  [0.0883024619, 0.2817188376, 0.6299787005],
];

/// Cube roots of LMS to Oklab.
const LMS_TO_LAB: [[f64; 3]; 3] = [
  [0.2104542553, 0.7936177915, -0.0040720468],
  [1.9779984951, -2.4285922050, 0.45059370990000014],
  [0.0259040371, 0.7827717662, -0.8086758033],
];

/// The exact inverse of `LMS_TO_LAB`, so that a color converted to Oklab and
/// back is the same color.
const LAB_TO_LMS: [[f64; 3]; 3] = [
  [1.0, 0.39633779213961545, 0.2158037480800242],
  [1.0, -0.10556134142437773, -0.06385417128064441],
  [1.0, -0.08948417709814849, -1.291485475235071],
];

/// The inverse of `RGB_TO_LMS`; one coefficient of the red and of the green
/// row is changed in the last digits, see above.
const LMS_TO_RGB: [[f64; 3]; 3] = [
  [4.076741660928431, -3.3077115895449607, 0.23096992861652937],
  [-1.2684380037611442, 2.609757399982288, -0.34131939622114355],
  [-0.004196086631061399, -0.7034186142758744, 1.7076147009069358],
];

fn mul(m: &[[f64; 3]; 3], v: [f64; 3]) -> [f64; 3] {
  m.map(|row| row[0] * v[0] + row[1] * v[1] + row[2] * v[2])
}

/// Linear RGB to Oklab `[l, a, b]`.
pub(crate) fn linear_rgb_to_oklab(rgb: [f64; 3]) -> [f64; 3] {
  let lms = mul(&RGB_TO_LMS, rgb).map(f64_cbrt);
  mul(&LMS_TO_LAB, lms)
}

/// Oklab `[l, a, b]` to linear RGB, the inverse of [`linear_rgb_to_oklab`].
pub(crate) fn oklab_to_linear_rgb(lab: [f64; 3]) -> [f64; 3] {
  let lms = mul(&LAB_TO_LMS, lab).map(|x| x * x * x);
  mul(&LMS_TO_RGB, lms)
}

/// Units of `Rgb`, `0.0..=255.0`, to Oklab.
#[cfg(test)]
pub(crate) fn rgb_units_to_oklab(rgb: [f64; 3]) -> [f64; 3] {
  use crate::common::rgb_to_linear;
  linear_rgb_to_oklab(rgb.map(|c| rgb_to_linear(c / RGB_UNIT_MAX)))
}

/// Linear RGB to units of `Rgb`. Not clamped: out of `0.0..=255.0` for a
/// color out of the range of `Rgb`.
pub(crate) fn linear_rgb_to_units(linear: [f64; 3]) -> [f64; 3] {
  linear.map(|c| linear_to_rgb(c) * RGB_UNIT_MAX)
}

/// Oklab to units of `Rgb`, the inverse of [`rgb_units_to_oklab`]. Not
/// clamped, like [`linear_rgb_to_units`].
#[cfg(test)]
pub(crate) fn oklab_to_rgb_units(lab: [f64; 3]) -> [f64; 3] {
  linear_rgb_to_units(oklab_to_linear_rgb(lab))
}

/// Oklab `[l, a, b]` to Oklch `[l, c, h]`, hue in degrees `0.0..360.0`.
/// Grays get chroma and hue `0.0`, see [`ACHROMATIC`].
pub(crate) fn oklab_to_oklch([l, a, b]: [f64; 3]) -> [f64; 3] {
  let c = f64_sqrt(a * a + b * b);
  if c < ACHROMATIC {
    return [l, 0.0, 0.0];
  }
  let h = f64_atan2(b, a).to_degrees();
  [l, c, if h < 0.0 { h + HUE_MAX } else { h }]
}

/// Oklch `[l, c, h]` to Oklab `[l, a, b]`, the inverse of [`oklab_to_oklch`].
pub(crate) fn oklch_to_oklab([l, c, h]: [f64; 3]) -> [f64; 3] {
  let (sin, cos) = f64_sin_cos(h.to_radians());
  [l, c * cos, c * sin]
}

#[cfg(test)]
mod test {
  use super::{
    oklab_to_oklch, oklab_to_rgb_units, oklch_to_oklab, rgb_units_to_oklab,
  };

  #[test]
  fn lch_round_trip() {
    for lab in [[0.5, 0.1, 0.0], [0.5, 0.0, 0.1], [0.7, -0.2, -0.05]] {
      let back = oklch_to_oklab(oklab_to_oklch(lab));
      for (x, y) in back.iter().zip(lab) {
        assert!((x - y).abs() < 1e-15, "{lab:?} -> {back:?}");
      }
    }
    // the hue of each quarter of the circle
    for (lab, h) in [
      ([0.5, 0.1, 0.0], 0.0),
      ([0.5, 0.0, 0.1], 90.0),
      ([0.5, -0.1, 0.0], 180.0),
      ([0.5, 0.0, -0.1], 270.0),
    ] {
      let lch = oklab_to_oklch(lab);
      assert!((lch[2] - h).abs() < 1e-12, "{lab:?} -> {lch:?}");
    }
  }

  #[test]
  fn gray_has_chroma_and_hue_zero() {
    assert_eq!(oklab_to_oklch([1.0, 1e-16, -1e-16]), [1.0, 0.0, 0.0]);
    // a real color, however pale, keeps its hue
    let lch = oklab_to_oklch([0.5, 0.0, 1e-9]);
    assert!((lch[2] - 90.0).abs() < 1e-9, "{lch:?}");
  }

  #[test]
  fn grays_are_on_the_axis() {
    for v in 0..=1020 {
      let gray = f64::from(v) / 4.0;
      let [l, a, b] = rgb_units_to_oklab([gray; 3]);
      assert!(a.abs() < 1e-15 && b.abs() < 1e-15, "{gray}: {a} {b}");
      // and back: an exact gray
      let rgb = oklab_to_rgb_units([l, 0.0, 0.0]);
      assert!(rgb.iter().all(|c| (c - gray).abs() < 1e-9), "{rgb:?}");
    }
    assert_eq!(rgb_units_to_oklab([255.0; 3])[0], 1.0);
  }

  #[test]
  fn out_of_range_is_kept() {
    let rgb = oklab_to_rgb_units([0.6, 0.5, 0.0]);
    assert!(rgb.iter().any(|c| !(0.0..=255.0).contains(c)), "{rgb:?}");
    // and converts back to the same Oklab
    let back = rgb_units_to_oklab(rgb);
    for (x, y) in back.iter().zip([0.6, 0.5, 0.0]) {
      assert!((x - y).abs() < 1e-12, "{back:?}");
    }
  }
}
