pub(crate) use css_fn::split_css_fn;
pub use hsl_from_str::hsl_from_str;

mod css_fn;
mod hsl_from_str;

pub(crate) mod approx;

/// `true` if `s`, with leading whitespace trimmed, starts with ASCII `prefix`,
/// ignoring case.
pub(crate) fn starts_with_ignore_case(s: &str, prefix: &str) -> bool {
  let s = s.trim_start();
  s.get(..prefix.len()).is_some_and(|p| p.eq_ignore_ascii_case(prefix))
}

/// Alpha of an opaque color; default for a missing alpha in serde.
#[cfg_attr(not(feature = "serde"), allow(dead_code))]
pub(crate) fn opaque() -> f64 {
  1.0
}

#[cfg(feature = "std")]
#[inline]
pub(crate) fn f64_abs(n: f64) -> f64 {
  n.abs()
}

#[cfg(not(feature = "std"))]
#[inline]
pub(crate) fn f64_abs(n: f64) -> f64 {
  if n < 0.0 { -n } else { n }
}

#[cfg(feature = "std")]
#[inline]
pub(crate) fn f64_round(n: f64) -> f64 {
  n.round()
}

#[cfg(not(feature = "std"))]
#[inline]
pub(crate) fn f64_round(n: f64) -> f64 {
  let f = if n == 0.0 { 0.0 } else { n % 1.0 };

  if f.is_nan() || f == 0.0 {
    n
  } else if n > 0.0 {
    if f < 0.5 { n - f } else { n - f + 1.0 }
  } else if -f < 0.5 {
    n - f
  } else {
    n - f - 1.0
  }
}

#[cfg(test)]
mod f64_round_test {
  use crate::common::f64_round;

  fn _test_data() -> [(f64, f64); 5] {
    [(0.3, 0.0), (0.7134, 1.0), (-1.13, -1.0), (100.45, 100.0), (55.5, 56.0)]
  }

  fn _run() {
    _test_data().into_iter().for_each(|(n, rounded)| {
      assert_eq!(f64_round(n), rounded);
    });
  }

  #[test]
  fn f64_round_test() {
    _run()
  }
}
