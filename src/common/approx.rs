use crate::common::f64_abs;
use crate::consts::HUE_MAX;

/// Precision of `approx_eq` (documented there as `1e-9`).
pub(crate) const DEFAULT_APPROX_EQ_PRECISION: f64 = 1e-9;

/// `true` if `x` and `y` differ by at most `precision`
/// (so equal values match even with zero precision).
pub(crate) fn approx(x: f64, y: f64, precision: f64) -> bool {
  f64_abs(x - y) <= precision
}

/// `true` if every pair of values differs by at most `precision`; compares
/// colors by `to_array_alpha()`, units and alpha.
pub(crate) fn approx_arrays<const N: usize>(
  a: [f64; N],
  b: [f64; N],
  precision: f64,
) -> bool {
  a.iter().zip(b).all(|(x, y)| approx(*x, y, precision))
}

/// Like [`approx`], for hues: compares them as angles, by the shorter way
/// around the circle, so `359.9999999999` and `0.0` match.
pub(crate) fn approx_hue(x: f64, y: f64, precision: f64) -> bool {
  let d = f64_abs(x - y);
  let d = if d > HUE_MAX / 2.0 { HUE_MAX - d } else { d };
  d <= precision
}
