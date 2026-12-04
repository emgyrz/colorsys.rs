#[cfg(not(feature = "std"))]
use alloc::vec::Vec;

/// Splits a lowercase CSS-like function `name(x, y, z)` or `namea(x, y, z, a)`
/// into trimmed arguments. Returns the arguments and whether the `...a(` form
/// was used, or `None` if the name or the number of arguments does not match.
///
/// Whitespace is only trimmed around the name and each argument, never removed
/// from inside an argument, so `"1 0"` stays one invalid argument.
pub(crate) fn split_css_fn<'a>(
  s: &'a str,
  name: &str,
) -> Option<(Vec<&'a str>, bool)> {
  let s = s.trim();
  let open = s.find('(')?;
  let args = s[open + 1..].strip_suffix(')')?;
  let with_alpha = match s[..open].trim_end().strip_prefix(name)? {
    "" => false,
    "a" => true,
    _ => return None,
  };
  let args: Vec<&str> = args.split(',').map(str::trim).collect();
  let expected_len = if with_alpha { 4 } else { 3 };
  if args.len() != expected_len {
    return None;
  }
  Some((args, with_alpha))
}

#[cfg(test)]
mod test {
  use super::split_css_fn;

  #[test]
  fn split_css_fn_test() {
    assert_eq!(
      split_css_fn(" rgb( 1 ,\t2,3\n) ", "rgb"),
      Some((vec!["1", "2", "3"], false))
    );
    assert_eq!(
      split_css_fn("rgba(1,2,3,0.5)", "rgb"),
      Some((vec!["1", "2", "3", "0.5"], true))
    );
    assert_eq!(
      split_css_fn("rgb(1 0,2,3)", "rgb"),
      Some((vec!["1 0", "2", "3"], false))
    );
    for s in [
      "rgb(1,2,3,4)",
      "rgba(1,2,3)",
      "rgbx(1,2,3)",
      "rgb(1,2,3",
      "hsl(1,2,3)",
      "rgb(1,2)x",
    ] {
      assert_eq!(split_css_fn(s, "rgb"), None, "{}", s);
    }
  }
}
