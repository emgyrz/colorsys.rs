//! The Oklab color model and its polar form Oklch. Built only with the `std`
//! or the `libm` feature: the conversions need float functions that `core`
//! does not have.

pub use oklab::Oklab;
pub use oklch::Oklch;

mod convert;
mod css;
mod gamut;
mod oklab;
mod oklch;

/// A unit without a range: kept as is, but `NaN`, infinity and `-0.0` become
/// `0.0`.
#[inline]
const fn normalize_unbounded(val: f64) -> f64 {
  if val.is_finite() && val != 0.0 { val } else { 0.0 }
}

/// Chroma: `0.0` or more, without an upper bound. Below zero, `NaN` and
/// infinity become `0.0`.
#[inline]
const fn normalize_chroma(val: f64) -> f64 {
  if val.is_finite() && val > 0.0 { val } else { 0.0 }
}
