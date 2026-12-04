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
