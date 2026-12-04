#[cfg(not(feature = "std"))]
use alloc::vec::Vec;

use crate::common::split_css_fn;

/// `None` if `s` is not `rgb(r,g,b)` / `rgba(r,g,b,a)` with finite numbers.
/// Values out of range are returned as is and clamped by the caller.
pub fn rgb(s: &str) -> Option<([f64; 3], Option<f64>)> {
  let lower = s.to_lowercase();
  let (args, with_alpha) = split_css_fn(&lower, "rgb")?;

  let mut nums = Vec::with_capacity(args.len());
  for arg in &args {
    match arg.parse::<f64>() {
      // `inf` and `NaN` are rejected
      Ok(num) if num.is_finite() => nums.push(num),
      _ => return None,
    }
  }
  let rgb = [nums[0], nums[1], nums[2]];
  let alpha = if with_alpha { Some(nums[3]) } else { None };

  Some((rgb, alpha))
}
