use crate::{Hsl, ParseError, Rgb};

#[test]
fn hsl_to_rgb() {
  let hsl = Hsl::from([126.0, 43.0, 52.0]);
  let rgb = Rgb::from(&hsl);
  assert_eq!(rgb.to_u8(), [80, 185, 90]);

  let hsl_new = Hsl::from(&rgb);
  assert!(hsl_new.approx_eq(&hsl));
}

#[test]
fn rotate_hue_wraps() {
  let cases = [(10.0, 20.0, 30.0), (10.0, -20.0, 350.0), (10.0, 710.0, 0.0)];
  for (start, amt, expected) in cases {
    let mut hsl = Hsl::from([start, 50.0, 50.0]);
    hsl = hsl.rotate_hue(amt);
    assert!((hsl.hue() - expected).abs() < 1e-9, "{}", hsl.hue());
  }

  // used to loop forever
  let hsl = Hsl::default().rotate_hue(1e20).rotate_hue(f64::INFINITY);
  assert_eq!(hsl.hue(), 0.0);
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
  assert!((Hsl::new(-90.0, 50.0, 50.0).hue() - 270.0).abs() < 1e-9);
  assert!((Hsl::from([400.0, 50.0, 50.0]).hue() - 40.0).abs() < 1e-9);
}

#[test]
fn nan_becomes_zero() {
  let hsl = Hsl::new(f64::NAN, f64::NAN, f64::NAN).with_alpha(f64::NAN);
  assert_eq!(hsl.to_css_string(), "hsla(0,0%,0%,0)");

  let mut hsl = Hsl::default();
  hsl.set_hue(f64::INFINITY);
  assert_eq!(hsl.hue(), 0.0);
  hsl.set_alpha(f64::NAN);
  assert_eq!(hsl.alpha(), 0.0);

  let rgb = Rgb::new(f64::NAN, 10.0, f64::NAN);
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

  for s in ["hsl(inf, 50%, 50%)", "hsl(NaN, 50%, 50%)", "hsl(1, inf%, 50%)"] {
    assert_eq!(s.parse::<Hsl>(), Err(ParseError::InvalidHsl), "{}", s);
  }

  // out of range: clamped, not an error
  for (s, expected) in [
    ("hsl(10, 101%, 50%)", [10.0, 100.0, 50.0, 1.0]),
    ("hsl(10, -5%, 150%)", [10.0, 0.0, 100.0, 1.0]),
    ("hsla(10, 50%, 50%, 2)", [10.0, 50.0, 50.0, 1.0]),
  ] {
    let hsl: Hsl = s.parse().unwrap();
    assert_eq!(hsl.to_array_alpha(), expected, "{}", s);
  }
}

#[test]
fn parse_percent_and_whitespace() {
  for (s, css) in [
    ("hsl(120, 50%, 50%)", "hsl(120,50%,50%)"),
    ("hsl(120,50,50)", "hsl(120,50%,50%)"),
    (" HSLA( 120 ,\t50% , 50%, 0.5 ) ", "hsla(120,50%,50%,0.5)"),
  ] {
    assert_eq!(s.parse::<Hsl>().unwrap().to_css_string(), css, "{}", s);
  }

  // `%` only at the end of saturation/lightness, no spaces inside numbers
  for s in [
    "hsl(1%0, 50%, 50%)",
    "hsl(10, 5%0, 50%)",
    "hsl(120%, 50%, 50%)",
    "hsl(1 20, 50%, 50%)",
    "hsl(120, 50 %, 50%)",
    "hsl(120deg, 50deg, 50%)",
    "hsl(120 50% 50%, 0.5)",
  ] {
    assert_eq!(s.parse::<Hsl>(), Err(ParseError::InvalidHsl), "{}", s);
  }
}

#[test]
fn parse_css_color_4() {
  for (s, expected) in [
    ("hsl(120 50% 50%)", [120.0, 50.0, 50.0, 1.0]),
    ("hsl(120 50 50 / 0.5)", [120.0, 50.0, 50.0, 0.5]),
    ("hsl(120deg 50% 50% / 25%)", [120.0, 50.0, 50.0, 0.25]),
    ("hsl(0.25turn, 50%, 50%)", [90.0, 50.0, 50.0, 1.0]),
    ("hsl(100grad 50% 50%)", [90.0, 50.0, 50.0, 1.0]),
    ("hsl(none none 50% / none)", [0.0, 0.0, 50.0, 0.0]),
    ("hsla(120 50% 50%)", [120.0, 50.0, 50.0, 1.0]),
    ("hsl(120,50%,50%,0.5)", [120.0, 50.0, 50.0, 0.5]),
    ("hsla(120, 50%, 50%, 50%)", [120.0, 50.0, 50.0, 0.5]),
  ] {
    let hsl: Hsl = s.parse().unwrap();
    let got = hsl.to_array_alpha();
    for (g, e) in got.iter().zip(expected) {
      assert!((g - e).abs() < 1e-9, "{} -> {:?}", s, got);
    }
  }
  for s in ["hsl(120,none,50%)", "hsl(120 50% 50% / 1deg)", "hsl(1rad%, 1, 1)"]
  {
    assert_eq!(s.parse::<Hsl>(), Err(ParseError::InvalidHsl), "{}", s);
  }
}

#[test]
fn tiny_negative_hue_is_zero_not_360() {
  // -1e-20 + 360.0 rounds to exactly 360.0
  let mut hsl = Hsl::default();
  hsl.set_hue(-1e-20);
  assert_eq!(hsl.hue(), 0.0);
  assert_eq!(Hsl::from([-1e-20, 50.0, 50.0]).hue(), 0.0);
}

#[test]
fn size() {
  assert_eq!(core::mem::size_of::<Hsl>(), 32);
  assert_eq!(core::mem::size_of::<Rgb>(), 32);
  assert_eq!(core::mem::size_of::<crate::Cmyk>(), 40);
}

#[test]
fn parse_error_kinds() {
  for s in ["", "orange", "#ff8000", "rgb(1,2,3)", "hs(1,2%,3%)"] {
    assert_eq!(s.parse::<Hsl>(), Err(ParseError::UnknownFormat), "{:?}", s);
  }
  for s in ["hsl", " HSL(1,2%)", "hslx(1,2%,3%)", "hsl(1,2%,3%"] {
    assert_eq!(s.parse::<Hsl>(), Err(ParseError::InvalidHsl), "{:?}", s);
  }
}
