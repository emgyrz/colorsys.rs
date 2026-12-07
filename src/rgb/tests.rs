use crate::{Hsl, ParseError, Rgb};

#[test]
fn lighten() {
  let green = Rgb::from([80.0, 186.0, 90.0]);
  for (amt, expected) in [
    (15.0, [135, 208, 142]),
    (45.0, [245, 251, 245]),
    (-23.0, [42, 107, 48]),
    (-203.0, [0, 0, 0]),
  ] {
    assert_eq!(green.lighten(amt).to_u8(), expected, "{amt}");
  }
}

#[test]
fn from_str_tst() {
  fn parse_rgb(s: &str) -> Result<Rgb, ParseError> {
    s.parse::<Rgb>()
  }

  assert_eq!(
    parse_rgb("Rgb(134,11,251)").unwrap(),
    Rgb::from([134.0, 11.0, 251.0])
  );
  assert_eq!(
    parse_rgb("rgba(134.9,11.1,250.55, 0.9)").unwrap(),
    Rgb::from([134.9, 11.1, 250.55, 0.9])
  );
  assert_eq!(parse_rgb("rgb (0,   0,0)").unwrap(), Rgb::default());

  assert!(parse_rgb("12,1,97)").is_err());
  assert!(parse_rgb("").is_err());
  assert!(parse_rgb("ffcc0g").is_err());

  // out of range: clamped, not an error
  for (s, expected) in [
    ("rgba(1,2,3,200)", [1.0, 2.0, 3.0, 1.0]),
    ("rgba(1,2,3,1.5)", [1.0, 2.0, 3.0, 1.0]),
    ("rgba(1,2,3,-0.5)", [1.0, 2.0, 3.0, 0.0]),
    ("rgb(256,-1,1e3)", [255.0, 0.0, 255.0, 1.0]),
  ] {
    assert_eq!(parse_rgb(s).unwrap().to_array_alpha(), expected, "{}", s);
  }
  // not numbers
  for s in ["rgb(inf,0,0)", "rgb(0,NaN,0)", "rgba(0,0,0,infinity)"] {
    assert_eq!(parse_rgb(s), Err(ParseError::InvalidRgb), "{}", s);
  }

  // whitespace is trimmed around arguments, never removed inside them
  assert_eq!(
    parse_rgb(" rgb(1,\t2 ,3\n) ").unwrap().to_array(),
    [1.0, 2.0, 3.0]
  );
  for s in ["rgb(1 0,2,3)", "rgb(1,2,3 4)", "rgb(nan,2,3)", "rgb(1,2%,3)"] {
    assert_eq!(parse_rgb(s), Err(ParseError::InvalidRgb), "{}", s);
  }
}

#[test]
fn from_str_css_color_4() {
  for (s, expected) in [
    ("rgb(255 128 0)", [255.0, 128.0, 0.0, 1.0]),
    ("rgb(255 128 0 / 0.5)", [255.0, 128.0, 0.0, 0.5]),
    ("rgb(255 128 0 / 50%)", [255.0, 128.0, 0.0, 0.5]),
    ("rgba(1,2,3,50%)", [1.0, 2.0, 3.0, 0.5]),
    ("rgb(1,2,3,0.5)", [1.0, 2.0, 3.0, 0.5]),
    ("rgba(1,2,3)", [1.0, 2.0, 3.0, 1.0]),
    ("rgb(100%,50%,0%)", [255.0, 127.5, 0.0, 1.0]),
    ("rgb(100% 128 0%)", [255.0, 128.0, 0.0, 1.0]),
    ("rgb(none 128 none / none)", [0.0, 128.0, 0.0, 0.0]),
    ("RGB(1E2 2 3/1)", [100.0, 2.0, 3.0, 1.0]),
  ] {
    assert_eq!(parse(s).to_array_alpha(), expected, "{}", s);
  }
  for s in [
    "rgb(1,2%,3)",
    "rgb(1,none,3)",
    "rgb(1deg 2 3)",
    "rgb(1 2 3 / 1turn)",
    "rgb(1 2 3, 0.5)",
    "rgb(1,2,3 / 0.5)",
  ] {
    assert_eq!(s.parse::<Rgb>(), Err(ParseError::InvalidRgb), "{}", s);
  }

  fn parse(s: &str) -> Rgb {
    s.parse().unwrap()
  }
}

#[test]
fn from_str_hsl() {
  for s in ["hsl(30,100%,50%)", " HSLA(30deg 100% 50% / 1) ", "hsl(390 100 50)"]
  {
    assert_eq!(
      s.parse::<Rgb>().unwrap(),
      Rgb::from([255.0, 127.5, 0.0]),
      "{}",
      s
    );
  }
  let hsl: Hsl = "hsla(210, 40%, 30%, 0.25)".parse().unwrap();
  let rgb: Rgb = "hsla(210, 40%, 30%, 0.25)".parse().unwrap();
  assert_eq!(rgb, Rgb::from(hsl));
  assert_eq!(rgb.alpha(), 0.25);
}

#[test]
fn from_str_named() {
  use crate::named;
  for (s, color) in [
    ("rebeccapurple", named::REBECCAPURPLE),
    (" RebeccaPurple\n", named::REBECCAPURPLE),
    ("GREY", named::GRAY),
    ("transparent", named::TRANSPARENT),
    ("Transparent", Rgb::from([0.0, 0.0, 0.0, 0.0])),
  ] {
    assert_eq!(s.parse::<Rgb>(), Ok(color), "{:?}", s);
  }
}

#[test]
fn from_str_hex_tst() {
  let orange = Rgb::from([255, 136, 0]);
  for s in
    ["#ff8800", "ff8800", "#FF8800", " #f80\n", "f80", "#ff8800ff", "#f80f"]
  {
    assert_eq!(s.parse::<Rgb>().unwrap(), orange, "{:?}", s);
  }
  let translucent = "#ff880066".parse::<Rgb>().unwrap();
  assert_eq!(translucent.to_array(), orange.to_array());
  assert!((translucent.alpha() - 0.4).abs() < 1e-12);

  for (s, err) in [
    ("", ParseError::UnknownFormat),
    ("orange1", ParseError::UnknownFormat),
    ("currentcolor", ParseError::UnknownFormat),
    ("rebecca purple", ParseError::UnknownFormat),
    ("hsv(1,2%,3%)", ParseError::UnknownFormat),
    ("hsl(1,2%)", ParseError::InvalidHsl),
    (" HSLx(1,2%,3%)", ParseError::InvalidHsl),
    ("жжж", ParseError::UnknownFormat),
    ("#", ParseError::InvalidHex),
    ("#ff880", ParseError::InvalidHex),
    ("ff88001", ParseError::InvalidHex),
    ("#orange", ParseError::InvalidHex),
    ("rgb", ParseError::InvalidRgb),
    ("rgbff", ParseError::InvalidRgb),
    (" RGB(1,2)", ParseError::InvalidRgb),
  ] {
    assert_eq!(s.parse::<Rgb>(), Err(err), "{:?}", s);
  }
}

#[test]
fn alpha_is_clamped() {
  let mut rgb = Rgb::default();
  rgb.set_alpha(123.0);
  assert_eq!(rgb.alpha(), 1.0);
  rgb.set_alpha(-5.0);
  assert_eq!(rgb.alpha(), 0.0);

  assert_eq!(Rgb::new(1.0, 2.0, 3.0).with_alpha(5.0).alpha(), 1.0);
  assert_eq!(Rgb::new(1.0, 2.0, 3.0).with_alpha(-5.0).alpha(), 0.0);
}

#[test]
fn to_hex_tst() {
  let rgba = Rgb::new(57.3, 12.7, 53.0).with_alpha(0.33);
  assert_eq!("#390d35", rgba.to_hex_string());
  assert_eq!("#390d3554", rgba.to_hexa_string());

  let rgba2 = Rgb::new(67.0, 253.0, 101.0).with_alpha(0.85);
  assert_eq!("#43fd65", rgba2.to_hex_string());
  assert_eq!("#43fd65d9", rgba2.to_hexa_string());
}

#[test]
fn rgb_iter() {
  let rgb1 = "37ea4c".parse::<Rgb>().unwrap();
  assert_eq!(rgb1.to_array(), [55.0, 234.0, 76.0]);
  assert_eq!(rgb1.to_u8(), [55, 234, 76]);
}

#[test]
fn rgb_from() {
  let rgb1 = "37ea4c".parse::<Rgb>().unwrap();
  let as_u8 = rgb1.to_u8();
  let as_f64 = Rgb::from(as_u8).to_array();
  let with_alpha = Rgb::from(as_f64).to_array_alpha();
  assert_eq!(Rgb::from(with_alpha), rgb1);
}
