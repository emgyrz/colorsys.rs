use crate::common::f64_round;
use crate::{ApproxEq, ColorTuple, Hsl, Rgb};

fn round(n: f64) -> u32 {
  f64_round(n) as u32
}

fn round_tuple(t: &ColorTuple) -> (u32, u32, u32) {
  let (x, y, z) = *t;
  (round(x), round(y), round(z))
}

#[test]
fn hsl_to_rgb() {
  let hsl = Hsl::from((126.0, 43.0, 52.0));
  let rgb = Rgb::from(&hsl);
  assert_eq!(round_tuple(&rgb.as_ref().into()), (80, 185, 90));

  let hsl_new = Hsl::from(&rgb);
  assert!(hsl_new.approx_eq(&hsl));
}

#[test]
fn adjust_hue_wraps() {
  use crate::ColorTransform;

  let cases = [(10.0, 20.0, 30.0), (10.0, -20.0, 350.0), (10.0, 710.0, 0.0)];
  for (start, amt, expected) in cases {
    let mut hsl = Hsl::from((start, 50.0, 50.0));
    hsl.adjust_hue(amt);
    assert!((hsl.hue() - expected).abs() < 1e-9, "{}", hsl.hue());
  }

  // used to loop forever
  let mut hsl = Hsl::default();
  hsl.adjust_hue(1e20);
  hsl.adjust_hue(f64::INFINITY);
}

#[test]
fn hue_wraps_on_set() {
  let mut hsl = Hsl::default();
  for (input, expected) in
    [(-10.0, 350.0), (370.0, 10.0), (360.0, 0.0), (720.5, 0.5)]
  {
    hsl.set_hue(input);
    assert!((hsl.hue() - expected).abs() < 1e-9, "{} -> {}", input, hsl.hue());
  }
  assert!((Hsl::new(-90.0, 50.0, 50.0, None).hue() - 270.0).abs() < 1e-9);
  assert!((Hsl::from((400.0, 50.0, 50.0)).hue() - 40.0).abs() < 1e-9);
}

#[test]
fn nan_becomes_zero() {
  use crate::ColorAlpha;

  let hsl = Hsl::new(f64::NAN, f64::NAN, f64::NAN, Some(f64::NAN));
  assert_eq!(hsl.to_css_string(), "hsla(0,0%,0%,0)");

  let mut hsl = Hsl::default();
  hsl.set_hue(f64::INFINITY);
  assert_eq!(hsl.hue(), 0.0);
  hsl.set_alpha(f64::NAN);
  assert_eq!(hsl.alpha(), 0.0);

  let rgb = Rgb::new(f64::NAN, 10.0, f64::NAN, None);
  assert_eq!(rgb.to_css_string(), "rgb(0,10,0)");
}

#[test]
fn parse_any_hue_angle() {
  for (s, hue) in [
    ("hsl(400, 50%, 50%)", 40.0),
    ("hsl(-90, 50%, 50%)", 270.0),
    ("hsla(720, 50%, 50%, 0.5)", 0.0),
    ("hsl(360, 50%, 50%)", 0.0),
  ] {
    let hsl: Hsl = s.parse().unwrap();
    assert!((hsl.hue() - hue).abs() < 1e-9, "{} -> {}", s, hsl.hue());
  }

  for s in ["hsl(inf, 50%, 50%)", "hsl(NaN, 50%, 50%)", "hsl(10, 101%, 50%)"] {
    assert!(s.parse::<Hsl>().is_err(), "{}", s);
  }
}
