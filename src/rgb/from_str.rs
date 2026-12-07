use crate::common::{CssArg, parse_color_fn};
use crate::consts::RGB_UNIT_MAX;

/// `[r, g, b, alpha]`, or `None` if `s` is not a CSS `rgb()` / `rgba()`.
/// Values out of range are returned as is and clamped by the caller.
pub fn rgb(s: &str) -> Option<[f64; 4]> {
  let css = parse_color_fn(s, &["rgb", "rgba"], true)?;
  // The legacy syntax takes all numbers or all percentages.
  if css.legacy {
    let percents = css.args.map(|a| matches!(a, CssArg::Percent(_)));
    if percents != [percents[0]; 3] {
      return None;
    }
  }
  let unit = |arg: CssArg| arg.scaled(RGB_UNIT_MAX);
  css.units(unit, unit, unit)
}
