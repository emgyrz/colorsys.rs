//! Parser of CSS color functions (`rgb()`, `hsl()`, ...) as in CSS Color 4,
//! shared by all color types. It only splits and types the arguments: which
//! function names and argument types are allowed is up to the color type.

/// One argument of a CSS color function.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum CssArg {
  /// `12.5`
  Number(f64),
  /// `12.5%`, the number before `%`.
  Percent(f64),
  /// `90deg`, `1.5rad`, `100grad`, `0.25turn`, converted to degrees.
  Angle(f64),
  /// `none`, only in the space-separated syntax.
  None,
}

impl CssArg {
  /// A number as is, a percentage as that share of `full` (the value of
  /// `100%`), `none` as `0`; `None` for an angle. Not clamped.
  pub(crate) fn scaled(self, full: f64) -> Option<f64> {
    match self {
      CssArg::Number(n) => Some(n),
      CssArg::Percent(p) => Some(p / 100.0 * full),
      CssArg::None => Some(0.0),
      CssArg::Angle(_) => None,
    }
  }

  /// A number or a percentage as the same number (`50` and `50%` are both
  /// `50.0`), `none` as `0`; `None` for an angle. For units whose `100%` is
  /// `100`. Not clamped.
  pub(crate) fn number_or_percent(self) -> Option<f64> {
    match self {
      CssArg::Number(n) | CssArg::Percent(n) => Some(n),
      CssArg::None => Some(0.0),
      CssArg::Angle(_) => None,
    }
  }

  /// Hue in degrees: a number or an angle, `none` as `0`; `None` for a
  /// percentage. Not wrapped.
  pub(crate) fn hue(self) -> Option<f64> {
    match self {
      CssArg::Number(deg) | CssArg::Angle(deg) => Some(deg),
      CssArg::None => Some(0.0),
      CssArg::Percent(_) => None,
    }
  }
}

/// A parsed `name(a, b, c)` / `name(a b c / alpha)`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct CssFn<'a> {
  /// The name as written, with whitespace trimmed; compare ignoring case.
  pub name: &'a str,
  pub args: [CssArg; 3],
  pub alpha: Option<CssArg>,
  /// Comma-separated (legacy) syntax was used.
  pub legacy: bool,
}

impl CssFn<'_> {
  /// `[x, y, z, alpha]`: each argument read by its function, alpha as a
  /// ratio, `1.0` (opaque) if not given. `None` if any of them is not valid.
  /// As read, not brought into range.
  pub(crate) fn units(
    &self,
    x: impl Fn(CssArg) -> Option<f64>,
    y: impl Fn(CssArg) -> Option<f64>,
    z: impl Fn(CssArg) -> Option<f64>,
  ) -> Option<[f64; 4]> {
    let [a, b, c] = self.args;
    let alpha = self.alpha.map_or(Some(1.0), |a| a.scaled(1.0))?;
    Some([x(a)?, y(b)?, z(c)?, alpha])
  }
}

/// [`parse_css_fn`] for a color function named one of `names`, ignoring
/// ASCII case. The comma-separated syntax is accepted only if `legacy`.
pub(crate) fn parse_color_fn<'a>(
  s: &'a str,
  names: &[&str],
  legacy: bool,
) -> Option<CssFn<'a>> {
  let css = parse_css_fn(s)?;
  let named = names.iter().any(|n| css.name.eq_ignore_ascii_case(n));
  (named && (legacy || !css.legacy)).then_some(css)
}

/// Parses `name(a, b, c)`, `name(a, b, c, alpha)` (legacy syntax) or
/// `name(a b c)`, `name(a b c / alpha)` (space-separated syntax). Case and
/// whitespace around tokens are ignored. Every argument is a finite number,
/// optionally followed by `%` or an angle unit, or `none` (space-separated
/// syntax only). `None` if the string is not of this shape.
pub(crate) fn parse_css_fn(s: &str) -> Option<CssFn<'_>> {
  let s = s.trim();
  let open = s.find('(')?;
  let name = s[..open].trim_end();
  let inner = s[open + 1..].strip_suffix(')')?;
  if name.is_empty() {
    return None;
  }

  let mut args = [CssArg::None; 3];
  let mut alpha = None;
  let legacy = inner.contains(',');

  if legacy {
    let mut parts = inner.split(',');
    for arg in &mut args {
      *arg = parse_arg(parts.next()?.trim(), true)?;
    }
    if let Some(a) = parts.next() {
      alpha = Some(parse_arg(a.trim(), true)?);
    }
    if parts.next().is_some() {
      return None;
    }
  } else {
    let (main, slash) = match inner.split_once('/') {
      Some((main, rest)) => (main, Some(rest)),
      None => (inner, None),
    };
    let mut tokens = main.split_whitespace();
    for arg in &mut args {
      *arg = parse_arg(tokens.next()?, false)?;
    }
    if tokens.next().is_some() {
      return None;
    }
    if let Some(rest) = slash {
      let mut tokens = rest.split_whitespace();
      alpha = Some(parse_arg(tokens.next()?, false)?);
      if tokens.next().is_some() {
        return None;
      }
    }
  }

  Some(CssFn { name, args, alpha, legacy })
}

/// Angle units with their size in degrees. `grad` goes before `rad`, which
/// is its suffix.
const ANGLE_UNITS: [(&str, f64); 4] = [
  ("deg", 1.0),
  ("grad", 0.9),
  ("rad", 180.0 / core::f64::consts::PI),
  ("turn", 360.0),
];

fn parse_arg(token: &str, legacy: bool) -> Option<CssArg> {
  if token.eq_ignore_ascii_case("none") {
    return if legacy { None } else { Some(CssArg::None) };
  }
  if let Some(num) = token.strip_suffix('%') {
    return parse_num(num).map(CssArg::Percent);
  }
  for (unit, deg) in ANGLE_UNITS {
    if let Some(num) = strip_suffix_ignore_case(token, unit) {
      return parse_num(num).map(|n| CssArg::Angle(n * deg));
    }
  }
  parse_num(token).map(CssArg::Number)
}

/// A finite number: `inf`, `NaN` and overflowing `1e999` are rejected.
fn parse_num(s: &str) -> Option<f64> {
  s.parse::<f64>().ok().filter(|n| n.is_finite())
}

fn strip_suffix_ignore_case<'a>(s: &'a str, suffix: &str) -> Option<&'a str> {
  let at = s.len().checked_sub(suffix.len())?;
  let (head, tail) = (s.get(..at)?, s.get(at..)?);
  tail.eq_ignore_ascii_case(suffix).then_some(head)
}

#[cfg(test)]
mod test {
  use super::CssArg::{Angle, None as N, Number, Percent};
  use super::{CssArg, CssFn, parse_css_fn};

  fn f(
    name: &str,
    args: [CssArg; 3],
    alpha: Option<CssArg>,
    legacy: bool,
  ) -> Option<CssFn<'_>> {
    Some(CssFn { name, args, alpha, legacy })
  }

  #[test]
  fn legacy_syntax() {
    let nums = [Number(1.0), Number(2.0), Number(3.0)];
    assert_eq!(parse_css_fn(" rgb( 1 ,\t2,3\n) "), f("rgb", nums, None, true));
    assert_eq!(
      parse_css_fn("RGBA (1,2%,3,0.5)"),
      f(
        "RGBA",
        [Number(1.0), Percent(2.0), Number(3.0)],
        Some(Number(0.5)),
        true
      )
    );
    assert_eq!(
      parse_css_fn("hsl(0.5turn,1,1,50%)"),
      f(
        "hsl",
        [Angle(180.0), Number(1.0), Number(1.0)],
        Some(Percent(50.0)),
        true
      )
    );
  }

  #[test]
  fn space_syntax() {
    assert_eq!(
      parse_css_fn("rgb(1 2% none)"),
      f("rgb", [Number(1.0), Percent(2.0), N], None, false)
    );
    assert_eq!(
      parse_css_fn("oklch( 70%  0.1\t200DEG/none )"),
      f("oklch", [Percent(70.0), Number(0.1), Angle(200.0)], Some(N), false)
    );
    assert_eq!(
      parse_css_fn("x(1 2 3/ 50%)"),
      f(
        "x",
        [Number(1.0), Number(2.0), Number(3.0)],
        Some(Percent(50.0)),
        false
      )
    );
  }

  #[test]
  fn angle_units() {
    for (s, deg) in [
      ("x(90deg 0 0)", 90.0),
      ("x(100grad 0 0)", 90.0),
      ("x(-0.25TURN 0 0)", -90.0),
      ("x(3.141592653589793rad 0 0)", 180.0),
    ] {
      match parse_css_fn(s).unwrap().args[0] {
        Angle(a) => assert!((a - deg).abs() < 1e-9, "{s}: {a}"),
        other => panic!("{s}: {other:?}"),
      }
    }
  }

  #[test]
  fn invalid() {
    for s in [
      "",
      "(1,2,3)",
      "rgb(1,2,3",
      "rgb(1,2,3)x",
      "rgb(1,2)",
      "rgb(1,2,3,4,5)",
      "rgb(1,2,3,)",
      "rgb(1,,3)",
      "rgb(1 0,2,3)",
      "rgb(1,2,3 / 1)",
      "rgb(1,none,3)",
      "rgb(1 2)",
      "rgb(1 2 3 4)",
      "rgb(1 2 3 /)",
      "rgb(1 2 3 / 1 2)",
      "rgb(1 2 3 / 1 / 2)",
      "rgb(1 2 / 3)",
      "rgb(inf 0 0)",
      "rgb(NaN 0 0)",
      "rgb(1e999 0 0)",
      "rgb(1px 0 0)",
      "rgb(1 % 0 0)",
      "rgb(% 0 0)",
      "rgb(deg 0 0)",
    ] {
      assert_eq!(parse_css_fn(s), None, "{s:?}");
    }
  }
}
