//! Mixing of two colors, as CSS `color-mix()` does it.

use crate::consts::HUE_MAX;

/// `a` at `t == 0.0`, `b` at `t == 1.0`, a straight line in between.
fn lerp(a: f64, b: f64, t: f64) -> f64 {
  a * (1.0 - t) + b * t
}

/// Units and alpha of the color `t` of the way from `a` to `b`, with
/// premultiplied alpha as in CSS: each unit counts as much as its color is
/// opaque, so a nearly transparent color barely tints the mix. Hue is not a
/// unit here: it is mixed with [`mix_hue`].
pub(crate) fn mix_units<const N: usize>(
  (a, alpha_a): ([f64; N], f64),
  (b, alpha_b): ([f64; N], f64),
  t: f64,
) -> ([f64; N], f64) {
  let alpha = lerp(alpha_a, alpha_b, t);
  // Premultiplied, the units are `lerp(x * alpha_a, y * alpha_b, t) / alpha`,
  // which is `lerp(x, y, w)` with `w`, the share of `b`, weighted by how
  // opaque each color is. One division for all units, and `w` stays in
  // `0..=1` even for the tiniest alpha. With the same alpha `w` is `t`; with
  // both colors transparent it would be 0 / 0: the units are mixed as they
  // are, so the transparent mix still has a meaningful color.
  let w = if alpha_a == alpha_b || alpha == 0.0 {
    t
  } else {
    (alpha_b * t / alpha).min(1.0)
  };
  let mut units = [0.0; N];
  for ((u, x), y) in units.iter_mut().zip(a).zip(b) {
    *u = lerp(x, y, w);
  }
  (units, alpha)
}

/// Hue `t` of the way from `a` to `b` in degrees, along the shorter arc of
/// the circle; not wrapped into `0..360`. A hue that is `None` (a gray has
/// none) takes the other one, as in CSS.
pub(crate) fn mix_hue(a: Option<f64>, b: Option<f64>, t: f64) -> f64 {
  let (a, b) = match (a, b) {
    (Some(a), Some(b)) => (a, b),
    (Some(h), None) | (None, Some(h)) => return h,
    (None, None) => return 0.0,
  };
  let mut d = b - a;
  if d > HUE_MAX / 2.0 {
    d -= HUE_MAX;
  } else if d < -HUE_MAX / 2.0 {
    d += HUE_MAX;
  }
  a + d * t
}

#[cfg(test)]
mod test {
  use super::{mix_hue, mix_units};

  #[test]
  fn units_with_premultiplied_alpha() {
    // the same alpha: a plain average
    let (units, alpha) =
      mix_units(([0.0, 100.0], 0.5), ([50.0, 0.0], 0.5), 0.5);
    assert_eq!((units, alpha), ([25.0, 50.0], 0.5));
    // an opaque and a transparent color: the opaque one, half transparent
    let (units, alpha) = mix_units(([255.0], 1.0), ([0.0], 0.0), 0.5);
    assert_eq!((units, alpha), ([255.0], 0.5));
    // both transparent: a plain average
    let (units, alpha) = mix_units(([10.0], 0.0), ([20.0], 0.0), 0.5);
    assert_eq!((units, alpha), ([15.0], 0.0));
  }

  #[test]
  fn hue_takes_the_shorter_arc() {
    for (a, b, t, expected) in [
      (0.0, 240.0, 0.5, -60.0),
      (240.0, 0.0, 0.5, 300.0),
      (350.0, 10.0, 0.5, 360.0),
      (10.0, 350.0, 0.25, 5.0),
      (90.0, 270.0, 0.5, 180.0),
      (30.0, 60.0, 0.5, 45.0),
    ] {
      assert_eq!(mix_hue(Some(a), Some(b), t), expected, "{a} {b} {t}");
    }
    assert_eq!(mix_hue(None, Some(200.0), 0.1), 200.0);
    assert_eq!(mix_hue(Some(200.0), None, 0.9), 200.0);
    assert_eq!(mix_hue(None, None, 0.5), 0.0);
  }
}
