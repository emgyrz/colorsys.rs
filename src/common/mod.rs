pub(crate) use css_fn::{CssArg, parse_color_fn};

mod css_fn;

pub(crate) mod approx;
pub(crate) mod mix;

// Used only by the tests of `Oklab` and `Oklch`.
#[cfg(all(test, any(feature = "std", feature = "libm")))]
pub(crate) mod test_colors;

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

// Float functions without a fallback of their own: from `std`, or from
// `libm` without it. Code that needs them is built only with one of the two.

// With both features `std` is used and `libm` is never called.
#[cfg(all(feature = "std", feature = "libm"))]
use libm as _;

#[cfg(feature = "std")]
#[inline]
pub(crate) fn f64_cbrt(n: f64) -> f64 {
  n.cbrt()
}

#[cfg(all(not(feature = "std"), feature = "libm"))]
#[inline]
pub(crate) fn f64_cbrt(n: f64) -> f64 {
  libm::cbrt(n)
}

#[cfg(feature = "std")]
#[inline]
pub(crate) fn f64_powf(n: f64, exp: f64) -> f64 {
  n.powf(exp)
}

#[cfg(all(not(feature = "std"), feature = "libm"))]
#[inline]
pub(crate) fn f64_powf(n: f64, exp: f64) -> f64 {
  libm::pow(n, exp)
}

#[cfg(feature = "std")]
#[inline]
pub(crate) fn f64_sqrt(n: f64) -> f64 {
  n.sqrt()
}

#[cfg(all(not(feature = "std"), feature = "libm"))]
#[inline]
pub(crate) fn f64_sqrt(n: f64) -> f64 {
  libm::sqrt(n)
}

#[cfg(feature = "std")]
#[inline]
pub(crate) fn f64_atan2(y: f64, x: f64) -> f64 {
  y.atan2(x)
}

#[cfg(all(not(feature = "std"), feature = "libm"))]
#[inline]
pub(crate) fn f64_atan2(y: f64, x: f64) -> f64 {
  libm::atan2(y, x)
}

/// Sine and cosine of `n` radians.
#[cfg(feature = "std")]
#[inline]
pub(crate) fn f64_sin_cos(n: f64) -> (f64, f64) {
  n.sin_cos()
}

/// Sine and cosine of `n` radians.
#[cfg(all(not(feature = "std"), feature = "libm"))]
#[inline]
pub(crate) fn f64_sin_cos(n: f64) -> (f64, f64) {
  libm::sincos(n)
}

#[cfg(any(feature = "std", feature = "libm"))]
use crate::consts::{
  SRGB_GAMMA, SRGB_LINEAR_MAX, SRGB_LINEAR_MAX_LINEAR, SRGB_OFFSET, SRGB_SLOPE,
};

/// RGB `0.0..=1.0` to linear light. Symmetric around zero, so values below
/// `0.0` of colors out of the range of `Rgb` keep their sign.
#[cfg(any(feature = "std", feature = "libm"))]
pub(crate) fn rgb_to_linear(c: f64) -> f64 {
  if c < 0.0 {
    -rgb_to_linear(-c)
  } else if c <= SRGB_LINEAR_MAX {
    c / SRGB_SLOPE
  } else {
    f64_powf((c + SRGB_OFFSET) / (1.0 + SRGB_OFFSET), SRGB_GAMMA)
  }
}

/// Linear light to RGB, the inverse of [`rgb_to_linear`].
#[cfg(any(feature = "std", feature = "libm"))]
pub(crate) fn linear_to_rgb(c: f64) -> f64 {
  if c < 0.0 {
    -linear_to_rgb(-c)
  } else if c <= SRGB_LINEAR_MAX_LINEAR {
    c * SRGB_SLOPE
  } else {
    // `(1 + offset) * p - offset`, written so that `1.0` gives exactly `1.0`
    let p = f64_powf(c, 1.0 / SRGB_GAMMA);
    p + SRGB_OFFSET * (p - 1.0)
  }
}

#[cfg(test)]
mod f64_round_test {
  use crate::common::f64_round;

  #[test]
  fn f64_round_test() {
    for (n, rounded) in
      [(0.3, 0.0), (0.7134, 1.0), (-1.13, -1.0), (100.45, 100.0), (55.5, 56.0)]
    {
      assert_eq!(f64_round(n), rounded, "{n}");
    }
  }
}
