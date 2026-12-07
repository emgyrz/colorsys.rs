//! CSS strings of the Oklab family: `oklab(l a b / alpha)` and
//! `oklch(l c h / alpha)`. These functions have no comma-separated form.

#[cfg(not(feature = "std"))]
use alloc::string::String;

use crate::common::{CssArg, parse_color_fn};
use crate::consts::RATIO_MAX;
use crate::normalize::round;

/// `100%` of `a`, `b` and chroma.
const PERCENT_AB: f64 = 0.4;

/// Lightness: a number, `0.0..=1.0`, or a percentage.
fn lightness(arg: CssArg) -> Option<f64> {
  arg.scaled(1.0)
}

/// `a`, `b` or chroma: a number, or a percentage of `0.4`.
fn ab(arg: CssArg) -> Option<f64> {
  arg.scaled(PERCENT_AB)
}

/// `None` if `s` is not `oklab(l a b)` / `oklab(l a b / alpha)`.
pub(crate) fn parse_oklab(s: &str) -> Option<[f64; 4]> {
  parse_color_fn(s, &["oklab"], false)?.units(lightness, ab, ab)
}

/// `None` if `s` is not `oklch(l c h)` / `oklch(l c h / alpha)`.
pub(crate) fn parse_oklch(s: &str) -> Option<[f64; 4]> {
  parse_color_fn(s, &["oklch"], false)?.units(lightness, ab, CssArg::hue)
}

/// `name(x y z)`, or `name(x y z / alpha)` if alpha rounded to hundredths is
/// below `1`. The units are written as given: the caller rounds them.
pub(crate) fn format(name: &str, [x, y, z]: [f64; 3], alpha: f64) -> String {
  match round(alpha, 2) {
    RATIO_MAX => format!("{name}({x} {y} {z})"),
    a => format!("{name}({x} {y} {z} / {a})"),
  }
}

#[cfg(test)]
mod test {
  use super::{parse_oklab, parse_oklch};

  #[test]
  fn units() {
    assert_eq!(parse_oklab("oklab(0.5 0.1 -0.2)"), Some([0.5, 0.1, -0.2, 1.0]));
    assert_eq!(
      parse_oklab(" OKLab( 50% 25% -50% / 50% ) "),
      Some([0.5, 0.1, -0.2, 0.5])
    );
    assert_eq!(
      parse_oklch("oklch(0.5 0.1 0.25turn / 0.3)"),
      Some([0.5, 0.1, 90.0, 0.3])
    );
    assert_eq!(
      parse_oklch("oklch(none 100% none / none)"),
      Some([0.0, 0.4, 0.0, 0.0])
    );
  }

  #[test]
  fn invalid() {
    for s in [
      "oklab(0.5, 0.1, 0.1)",
      "oklab(0.5 0.1)",
      "oklab(0.5deg 0.1 0.1)",
      "oklab(0.5 0.1 0.1deg)",
      "oklaba(0.5 0.1 0.1)",
      "oklch(0.5 0.1 0.1)",
      "lab(0.5 0.1 0.1)",
    ] {
      assert_eq!(parse_oklab(s), None, "{s}");
    }
    for s in ["oklch(0.5 0.1 10%)", "oklch(0.5 1deg 10)", "oklch(0.5, 0.1, 10)"]
    {
      assert_eq!(parse_oklch(s), None, "{s}");
    }
  }

  #[test]
  fn formatting() {
    use crate::{Oklab, Oklch};
    assert_eq!(
      Oklch::new(0.62795, 0.257683, 29.233885).to_css_string(),
      "oklch(0.628 0.25768 29.23)"
    );
    assert_eq!(
      Oklab::new(1.0, -1e-9, 0.0).with_alpha(0.456).to_css_string(),
      "oklab(1 0 0 / 0.46)"
    );
    // a hue just below 360 is rounded to 0, not 360
    assert_eq!(
      Oklch::new(0.5, 0.1, 359.996).to_css_string(),
      "oklch(0.5 0.1 0)"
    );
  }
}
