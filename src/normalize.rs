use super::consts::{ALL_MIN, HUE_MAX, PERCENT_MAX, RATIO_MAX, RGB_UNIT_MAX};
use crate::common::{f64_round};

fn normalize(val: f64, max: f64) -> f64 {
  if val < ALL_MIN {
    return ALL_MIN;
  }
  if val > max {
    return max;
  }
  val
}

pub fn normalize_percent(val: f64) -> f64 {
  normalize(val, PERCENT_MAX)
}

pub fn normalize_rgb_unit(val: f64) -> f64 {
  normalize(val, RGB_UNIT_MAX)
}

pub fn normalize_ratio(val: f64) -> f64 {
  normalize(val, RATIO_MAX)
}


/// Wraps `r` into `0..entire`. Non-finite input yields NaN instead of looping.
pub fn bound(r: f64, entire: f64) -> f64 {
  let n = r % entire;
  if n < ALL_MIN { n + entire } else { n }
}

pub fn bound_ratio(r: f64) -> f64 {
  bound(r, RATIO_MAX)
}

pub fn bound_hue(h: f64) -> f64 {
  bound(h, HUE_MAX)
}

pub fn round_ratio(r: f64) -> f64 {
  f64_round(r * 100.0) / 100.0
}
