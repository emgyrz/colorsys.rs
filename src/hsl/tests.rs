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
