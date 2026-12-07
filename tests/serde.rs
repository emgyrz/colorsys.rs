//! Serialized format: plain fields, alpha optional on input.
#![cfg(feature = "serde")]

use colorsys::{Ansi256, Cmyk, Hsl, Rgb};
use serde_json::{from_str, json, to_value};

#[test]
fn format() {
  assert_eq!(
    to_value(Rgb::new(1.0, 2.0, 3.0).with_alpha(0.5)).unwrap(),
    json!({"r": 1.0, "g": 2.0, "b": 3.0, "a": 0.5})
  );
  assert_eq!(
    to_value(Hsl::from([10.0, 20.0, 30.0])).unwrap(),
    json!({"h": 10.0, "s": 20.0, "l": 30.0, "a": 1.0})
  );
  assert_eq!(
    to_value(Cmyk::new(1.0, 2.0, 3.0, 4.0)).unwrap(),
    json!({"c": 1.0, "m": 2.0, "y": 3.0, "k": 4.0, "a": 1.0})
  );
  assert_eq!(to_value(Ansi256(42)).unwrap(), json!(42));
}

#[test]
fn round_trip() {
  fn check<T>(v: T)
  where
    T: serde::Serialize
      + serde::de::DeserializeOwned
      + PartialEq
      + core::fmt::Debug,
  {
    let s = serde_json::to_string(&v).unwrap();
    assert_eq!(from_str::<T>(&s).unwrap(), v, "{}", s);
  }
  check(Rgb::new(1.5, 2.0, 255.0).with_alpha(0.25));
  check(Hsl::new(359.5, 0.0, 100.0));
  check(Cmyk::new(1.0, 2.0, 3.0, 4.0).with_alpha(0.1));
  check(Ansi256(200));
}

#[test]
fn alpha_is_optional() {
  let rgb: Rgb = from_str(r#"{"r": 1, "g": 2, "b": 3}"#).unwrap();
  assert_eq!(rgb, Rgb::from([1.0, 2.0, 3.0]));
  assert_eq!(rgb.alpha(), 1.0);
}

#[test]
fn values_are_brought_into_range() {
  let rgb: Rgb = from_str(r#"{"r": 1000, "g": -5, "b": 3, "a": 7}"#).unwrap();
  assert_eq!(rgb, Rgb::from([255.0, 0.0, 3.0]));

  let hsl: Hsl = from_str(r#"{"h": -90, "s": 150, "l": 50}"#).unwrap();
  assert_eq!(hsl, Hsl::from([270.0, 100.0, 50.0]));

  let cmyk: Cmyk = from_str(r#"{"c": 200, "m": 0, "y": 0, "k": -1}"#).unwrap();
  assert_eq!(cmyk.to_array(), [100.0, 0.0, 0.0, 0.0]);
}

#[test]
fn missing_unit_is_an_error() {
  assert!(from_str::<Rgb>(r#"{"r": 1, "g": 2}"#).is_err());
  assert!(from_str::<Hsl>(r#"{"r": 1, "g": 2, "b": 3}"#).is_err());
}

/// `a` is a unit of Oklab, so its alpha is `alpha`.
#[cfg(any(feature = "std", feature = "libm"))]
#[test]
fn oklab() {
  use colorsys::Oklab;

  let lab = Oklab::new(0.5, 0.1, -0.2).with_alpha(0.25);
  assert_eq!(
    to_value(lab).unwrap(),
    json!({"l": 0.5, "a": 0.1, "b": -0.2, "alpha": 0.25})
  );
  let s = serde_json::to_string(&lab).unwrap();
  assert_eq!(from_str::<Oklab>(&s).unwrap(), lab);

  // alpha is optional, lightness is clamped
  assert_eq!(
    from_str::<Oklab>(r#"{"l": 2, "a": 0.1, "b": -0.2}"#).unwrap(),
    Oklab::new(1.0, 0.1, -0.2)
  );
}

#[cfg(any(feature = "std", feature = "libm"))]
#[test]
fn oklch() {
  use colorsys::Oklch;

  let lch = Oklch::new(0.5, 0.1, 200.0).with_alpha(0.25);
  assert_eq!(
    to_value(lch).unwrap(),
    json!({"l": 0.5, "c": 0.1, "h": 200.0, "alpha": 0.25})
  );
  let s = serde_json::to_string(&lch).unwrap();
  assert_eq!(from_str::<Oklch>(&s).unwrap(), lch);

  // alpha is optional, hue wraps around, chroma below zero becomes zero
  assert_eq!(
    from_str::<Oklch>(r#"{"l": 0.5, "c": -1, "h": -90}"#).unwrap(),
    Oklch::new(0.5, 0.0, 270.0)
  );
}
