#[cfg(not(feature = "std"))]
use alloc::vec::Vec;

use super::split_css_fn;

/// Parses one argument. Saturation and lightness (indexes 1 and 2)
/// may end with `%`. Any finite value is accepted: hue (index 0) is wrapped
/// later, the other units are clamped.
fn parse_unit(ind: usize, arg: &str) -> Option<f64> {
  let arg = match ind {
    1 | 2 => arg.strip_suffix('%').unwrap_or(arg),
    _ => arg,
  };
  // `inf` and `NaN` are rejected
  arg.parse::<f64>().ok().filter(|num| num.is_finite())
}

/// `None` if `s` is not `hsl(h,s%,l%)` / `hsla(h,s%,l%,a)` with finite
/// numbers.
pub fn hsl_from_str(s: &str) -> Option<([f64; 3], Option<f64>)> {
  let lower = s.to_lowercase();
  let (args, with_alpha) = split_css_fn(&lower, "hsl")?;

  let nums = args
    .iter()
    .enumerate()
    .map(|(ind, arg)| parse_unit(ind, arg))
    .collect::<Option<Vec<f64>>>()?;

  let hsl = [nums[0], nums[1], nums[2]];
  let alpha = if with_alpha { Some(nums[3]) } else { None };

  Some((hsl, alpha))
}
