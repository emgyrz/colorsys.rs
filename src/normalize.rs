use super::consts::{ALL_MIN, HUE_MAX, PERCENT_MAX, RATIO_MAX, RGB_UNIT_MAX};
use crate::common::f64_round;

#[inline]
const fn normalize(val: f64, max: f64) -> f64 {
  if val.is_nan() || val == ALL_MIN { ALL_MIN } else { val.clamp(ALL_MIN, max) }
}

#[inline]
pub const fn normalize_percent(val: f64) -> f64 {
  normalize(val, PERCENT_MAX)
}

#[inline]
pub const fn normalize_rgb_unit(val: f64) -> f64 {
  normalize(val, RGB_UNIT_MAX)
}

#[inline]
pub const fn normalize_ratio(val: f64) -> f64 {
  normalize(val, RATIO_MAX)
}

/// Wraps `r` into `0..entire`. Non-finite input yields NaN instead of looping.
///
/// Values at most one period out of range (all of them in conversions) are
/// wrapped without `%`, which is a `fmod` call; the result is the same:
/// `r - entire` is exact for `entire <= r < 2 * entire`.
#[inline]
pub const fn bound(r: f64, entire: f64) -> f64 {
  // comparisons instead of `Range::contains`, which is not `const`
  if ALL_MIN <= r && r < entire {
    r
  } else if entire <= r && r < entire * 2.0 {
    r - entire
  } else if -entire <= r && r < ALL_MIN {
    r + entire
  } else {
    let n = r % entire;
    if n < ALL_MIN { n + entire } else { n }
  }
}

#[inline]
pub const fn bound_hue(h: f64) -> f64 {
  bound(h, HUE_MAX)
}

/// Wraps hue into `0..360`. NaN, infinite hue and `-0.0` become `0.0`.
#[inline]
pub const fn normalize_hue(h: f64) -> f64 {
  let h = bound_hue(h);
  // `-1e-20 + 360.0` rounds to exactly `360.0`
  if h.is_nan() || h == ALL_MIN || h >= HUE_MAX { ALL_MIN } else { h }
}

/// `v` rounded to `decimals`; `-0.0` becomes `0.0`.
pub(crate) fn round(v: f64, decimals: u32) -> f64 {
  let k = [1.0, 10.0, 100.0, 1e3, 1e4, 1e5][decimals as usize];
  let r = f64_round(v * k) / k;
  if r == 0.0 { 0.0 } else { r }
}
