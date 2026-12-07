//! Bringing Oklab colors into the range of `Rgb`, the way CSS Color 4 maps
//! colors for display: chroma is lowered with lightness and hue kept, until
//! clipping red, green and blue changes the color less than the eye can see.

use crate::common::f64_sqrt;
use crate::consts::RGB_UNIT_MAX;
use crate::ok::convert::{
  linear_rgb_to_oklab, linear_rgb_to_units, oklab_to_linear_rgb,
  oklab_to_oklch, oklch_to_oklab,
};

/// Linear RGB channels this close outside of `0.0..=1.0` still count as in
/// range: it is only rounding noise of the conversions.
const EPSILON: f64 = 1e-9;

/// A just noticeable difference: the distance in Oklab below which two
/// colors look the same.
const JND: f64 = 0.02;

/// The precision of the chroma search.
const SEARCH_EPSILON: f64 = 0.0001;

/// `true` if linear RGB channels are at most `tolerance` outside of
/// `0.0..=1.0`.
fn linear_in_range(linear: [f64; 3], tolerance: f64) -> bool {
  linear.iter().all(|c| (-tolerance..=1.0 + tolerance).contains(c))
}

/// Like [`linear_in_range`], for Oklab `[l, a, b]`.
fn in_range(lab: [f64; 3], tolerance: f64) -> bool {
  linear_in_range(oklab_to_linear_rgb(lab), tolerance)
}

/// `true` if Oklab `[l, a, b]` is a color of `Rgb`, up to rounding noise.
pub(crate) fn lab_in_rgb(lab: [f64; 3]) -> bool {
  in_range(lab, EPSILON)
}

/// `true` if Oklch `[l, c, h]` is a color of `Rgb`, up to rounding noise.
pub(crate) fn in_rgb(lch: [f64; 3]) -> bool {
  lab_in_rgb(oklch_to_oklab(lch))
}

/// Linear RGB of Oklab `[l, a, b]` with each channel clamped to
/// `0.0..=1.0`.
fn clip(lab: [f64; 3]) -> [f64; 3] {
  oklab_to_linear_rgb(lab).map(|c| c.clamp(0.0, 1.0))
}

/// The distance between two colors in Oklab: ΔEOK of CSS Color 4.
pub(crate) fn delta_e(x: [f64; 3], y: [f64; 3]) -> f64 {
  let [dl, da, db] = [x[0] - y[0], x[1] - y[1], x[2] - y[2]];
  f64_sqrt(dl * dl + da * da + db * db)
}

/// Oklab `[l, a, b]` to units of `Rgb`. A color in the range is converted as
/// is. A color out of it is mapped as in CSS Color 4: if clipping red, green
/// and blue changes it by less than [`JND`], it is clipped; otherwise chroma
/// is lowered by a binary search, with lightness and hue kept, until the
/// clipped color is just under `JND` away. Lightness and hue of the result
/// are those asked for, up to a difference the eye cannot see.
pub(crate) fn oklab_to_rgb_units_fitted(lab: [f64; 3]) -> [f64; 3] {
  let linear = oklab_to_linear_rgb(lab);
  if linear_in_range(linear, EPSILON) {
    return linear_rgb_to_units(linear);
  }
  let [l, c, h] = oklab_to_oklch(lab);
  if l >= 1.0 {
    return [RGB_UNIT_MAX; 3];
  }
  if l <= 0.0 {
    return [0.0; 3];
  }
  let mut clipped = clip(lab);
  if delta_e(linear_rgb_to_oklab(clipped), lab) < JND {
    return linear_rgb_to_units(clipped);
  }
  // Chroma computed from huge `a` and `b`, which `new` accepts, can be
  // infinite; the search would never end. Halving from `f64::MAX` ends.
  let (mut min, mut max) = (0.0, if c.is_finite() { c } else { f64::MAX });
  let mut min_in_range = true;
  while max - min > SEARCH_EPSILON {
    let chroma = (min + max) / 2.0;
    let current = oklch_to_oklab([l, chroma, h]);
    if min_in_range && in_range(current, 0.0) {
      min = chroma;
      continue;
    }
    clipped = clip(current);
    let e = delta_e(linear_rgb_to_oklab(clipped), current);
    if e < JND {
      if JND - e < SEARCH_EPSILON {
        break;
      }
      min_in_range = false;
      min = chroma;
    } else {
      max = chroma;
    }
  }
  linear_rgb_to_units(clipped)
}

#[cfg(test)]
pub(crate) mod test {
  use super::{JND, in_rgb, oklab_to_rgb_units_fitted};
  use crate::ok::convert::{
    oklab_to_oklch, oklch_to_oklab, rgb_units_to_oklab,
  };

  fn fitted_lch(lch: [f64; 3]) -> ([f64; 3], [f64; 3]) {
    let rgb = oklab_to_rgb_units_fitted(oklch_to_oklab(lch));
    (rgb, oklab_to_oklch(rgb_units_to_oklab(rgb)))
  }

  #[test]
  fn grays_are_in_rgb() {
    for l in [0.0, 0.001, 0.5, 0.999, 1.0] {
      assert!(in_rgb([l, 0.0, 0.0]), "{l}");
    }
    assert_eq!(fitted_lch([1.0, 0.3, 120.0]).0, [255.0; 3]);
    assert_eq!(fitted_lch([0.0, 0.3, 120.0]).0, [0.0; 3]);
  }

  /// The distance in Oklab from `lab` to the closest color with lightness
  /// `l` and hue `h`, of any chroma.
  pub(crate) fn distance_to_lightness_and_hue(
    lab: [f64; 3],
    l: f64,
    h: f64,
  ) -> f64 {
    let (sin, cos) = h.to_radians().sin_cos();
    let along = (lab[1] * cos + lab[2] * sin).max(0.0);
    let [da, db] = [lab[1] - along * cos, lab[2] - along * sin];
    ((lab[0] - l).powi(2) + da * da + db * db).sqrt()
  }

  #[test]
  fn result_is_in_range_with_lightness_and_hue_kept() {
    for h in (0..360).step_by(5) {
      for l in [0.05, 0.2, 0.5, 0.8, 0.95, 0.99] {
        let asked = [l, 0.4, f64::from(h)];
        let (rgb, got) = fitted_lch(asked);
        assert!(rgb.iter().all(|c| (0.0..=255.0).contains(c)), "{rgb:?}");
        assert!(got[1] < asked[1], "{asked:?}: {got:?}");
        // up to a just noticeable difference
        let lab = rgb_units_to_oklab(rgb);
        let d = distance_to_lightness_and_hue(lab, l, asked[2]);
        assert!(d < JND + 1e-9, "{asked:?}: {got:?}, {d}");
      }
    }
  }

  /// Huge units, which `new` accepts, end the search too, with a color.
  #[test]
  fn huge_chroma() {
    for lab in [
      [0.5, 1e200, 0.0],
      [0.5, f64::MAX, -f64::MAX],
      [0.5, 1e120, 1e-300],
      oklch_to_oklab([0.5, 1e300, 30.0]),
      oklch_to_oklab([0.5, f64::MAX, 250.0]),
    ] {
      let rgb = oklab_to_rgb_units_fitted(lab);
      assert!(
        rgb.iter().all(|c| (0.0..=255.0).contains(c)),
        "{lab:?}: {rgb:?}"
      );
    }
  }

  /// A color on the edge of the range of `Rgb`, pushed out only by rounding,
  /// is clipped back, not moved along its lightness and hue.
  #[test]
  fn colors_on_the_edge_are_clipped() {
    let rgb = [0.0, 0.0, 5.0];
    let [l, c, h] = oklab_to_oklch(rgb_units_to_oklab(rgb));
    // as written in a string: 4 and 5 decimals, hue 2
    let round_to = |v: f64, decimals: i32| {
      let k = 10f64.powi(decimals);
      (v * k).round() / k
    };
    let lch = [round_to(l, 4), round_to(c, 5), round_to(h, 2)];
    let (back, _) = fitted_lch(lch);
    assert_eq!(back.map(|c| c.round()), rgb, "{back:?}");
  }
}
