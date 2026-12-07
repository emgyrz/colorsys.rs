use crate::common::{CssArg, parse_color_fn};

/// `[h, s, l, alpha]`, or `None` if `s` is not a CSS `hsl()` / `hsla()`. Any
/// finite value is accepted: hue is wrapped later, the other units are
/// clamped. Saturation and lightness may be numbers even in the legacy
/// syntax, where CSS requires `%`.
pub fn hsl(s: &str) -> Option<[f64; 4]> {
  parse_color_fn(s, &["hsl", "hsla"], true)?.units(
    CssArg::hue,
    CssArg::number_or_percent,
    CssArg::number_or_percent,
  )
}
