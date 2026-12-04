//! Alpha, comparison, transformations and conversions between models.

use colorsys::{Ansi256, Cmyk, GrayScaleMethod, Hsl, Rgb};

#[test]
fn opacify_and_set_alpha() {
  let mut rgb = Rgb::default();
  assert_eq!(rgb.alpha(), 1.0);
  rgb = rgb.opacify(-0.3);
  assert!((rgb.alpha() - 0.7).abs() < 1e-12);
  rgb = rgb.opacify(-5.0);
  assert_eq!(rgb.alpha(), 0.0);
  rgb = rgb.opacify(5.0);
  assert_eq!(rgb.alpha(), 1.0);

  // opaque color has no alpha in css
  rgb.set_alpha(0.5);
  assert_eq!(rgb.to_css_string(), "rgba(0,0,0,0.5)");
  rgb.set_alpha(1.0);
  assert_eq!(rgb.to_css_string(), "rgb(0,0,0)");
  assert_eq!(rgb, Rgb::default());
}

#[test]
fn transforms_keep_alpha() {
  let mut rgb = Rgb::new(10.0, 20.0, 30.0).with_alpha(0.4);
  rgb = rgb.lighten(10.0);
  rgb = rgb.saturate(10.0);
  rgb = rgb.rotate_hue(10.0);
  rgb = rgb.invert();
  rgb = rgb.grayscale();
  rgb = rgb.grayscale_with(GrayScaleMethod::Rec709);
  assert_eq!(rgb.alpha(), 0.4);

  let mut hsl = Hsl::new(10.0, 20.0, 30.0).with_alpha(0.4);
  hsl = hsl.lighten(10.0);
  hsl = hsl.saturate(10.0);
  hsl = hsl.rotate_hue(10.0);
  hsl = hsl.invert();
  hsl = hsl.grayscale();
  assert_eq!(hsl.alpha(), 0.4);
}

#[test]
fn transforms_match_between_models() {
  let start = Rgb::from([200.0, 100.0, 50.0]);
  let hsl = Hsl::from(start);
  // (the same transformation for Rgb, for Hsl and for Cmyk)
  let steps: [(Rgb, Hsl, Cmyk); 5] = [
    (
      start.lighten(-17.0),
      hsl.lighten(-17.0),
      Cmyk::from(start).lighten(-17.0),
    ),
    (
      start.saturate(-30.0),
      hsl.saturate(-30.0),
      Cmyk::from(start).saturate(-30.0),
    ),
    (
      start.rotate_hue(123.0),
      hsl.rotate_hue(123.0),
      Cmyk::from(start).rotate_hue(123.0),
    ),
    (start.invert(), hsl.invert(), Cmyk::from(start).invert()),
    (start.grayscale(), hsl.grayscale(), Cmyk::from(start).grayscale()),
  ];
  for (i, (rgb, hsl, cmyk)) in steps.into_iter().enumerate() {
    assert!(
      rgb.approx_eq_eps(&Rgb::from(cmyk), 1e-9),
      "step {}: {:?} vs {:?}",
      i,
      rgb,
      Rgb::from(cmyk)
    );
    assert!(
      rgb.approx_eq_eps(&Rgb::from(hsl), 1e-9),
      "step {}: {:?} vs {:?}",
      i,
      rgb,
      Rgb::from(&hsl)
    );
  }
}

#[test]
fn grayscale_methods() {
  let cases = [
    (GrayScaleMethod::Average, 350.0 / 3.0),
    (GrayScaleMethod::HslLightness, 125.0),
    (GrayScaleMethod::Rec601, 124.2),
    (GrayScaleMethod::Rec709, 117.65),
    (GrayScaleMethod::Rec2100, 123.305),
  ];
  for (method, expected) in cases {
    let mut rgb = Rgb::from([200.0, 100.0, 50.0]);
    rgb = rgb.grayscale_with(method);
    for v in rgb.to_array() {
      assert!(
        (v - expected).abs() < 1e-9,
        "{:?}: {} != {}",
        method,
        v,
        expected
      );
    }
  }
  // white stays white with every method
  for method in cases.map(|c| c.0) {
    let mut white = Rgb::from([255, 255, 255]);
    white = white.grayscale_with(method);
    assert!(white.approx_eq(&Rgb::from([255, 255, 255])), "{:?}", method);
  }
}

#[test]
fn approx_eq() {
  let a = Rgb::from([10.0, 20.0, 30.0]);
  let b = Rgb::from([10.0, 20.0, 30.0 + 1e-6]);
  assert!(!a.approx_eq(&b));
  assert!(a.approx_eq_eps(&b, 1e-5));
  // zero precision: only equal values match
  assert!(a.approx_eq_eps(&a, 0.0));
  assert!(!a.approx_eq_eps(&b, 0.0));

  // no alpha is the same as alpha 1.0
  let opaque = Rgb::new(1.0, 2.0, 3.0);
  assert!(opaque.approx_eq(&Rgb::new(1.0, 2.0, 3.0).with_alpha(1.0 - 1e-12)));
  assert!(!opaque.approx_eq(&Rgb::new(1.0, 2.0, 3.0).with_alpha(0.9)));

  // other models are converted first
  let hsl = Hsl::from(&a);
  assert!(a.approx_eq(&Rgb::from(hsl)));
  assert!(!b.approx_eq_eps(&Rgb::from(hsl), 1e-9));
}

#[test]
fn cmyk_basics() {
  let black = Cmyk::default();
  assert_eq!(black.to_array(), [0.0, 0.0, 0.0, 100.0]);
  assert_eq!(Rgb::from(black).to_u8(), [0, 0, 0]);

  let mut cmyk = Cmyk::new(-5.0, 150.0, 20.0, 30.0);
  assert_eq!(cmyk.to_array(), [0.0, 100.0, 20.0, 30.0]);
  cmyk.set_cyan(10.0);
  cmyk.set_magenta(-1.0);
  cmyk.set_yellow(200.0);
  cmyk.set_key(f64::NAN);
  assert_eq!(cmyk.to_array(), [10.0, 0.0, 100.0, 0.0]);
  assert_eq!(
    (cmyk.cyan(), cmyk.magenta(), cmyk.yellow(), cmyk.key()),
    (10.0, 0.0, 100.0, 0.0)
  );

  // pure colors
  let red = Cmyk::from(Rgb::from([255, 0, 0]));
  assert_eq!(red.to_array(), [0.0, 100.0, 100.0, 0.0]);
  let white = Cmyk::from(Rgb::from([255, 255, 255]));
  assert_eq!(white.to_array(), [0.0, 0.0, 0.0, 0.0]);
}

#[test]
fn colors_are_copy() {
  let rgb = Rgb::from([1.0, 2.0, 3.0]);
  let hsl = Hsl::from(rgb); // `rgb` is copied, not moved
  let cmyk = Cmyk::from(rgb);
  assert_eq!(Rgb::from(hsl), Rgb::from(hsl));
  assert_eq!(Rgb::from(cmyk), Rgb::from(cmyk));
}

#[test]
fn display_is_css_string() {
  let rgb = Rgb::new(10.0, 20.0, 30.0).with_alpha(0.5);
  assert_eq!(rgb.to_string(), rgb.to_css_string());
  assert_eq!(format!("{}", Rgb::from([1, 2, 3])), "rgb(1,2,3)");
  let hsl = Hsl::new(10.0, 20.0, 30.0).with_alpha(0.25);
  assert_eq!(hsl.to_string(), "hsla(10,20%,30%,0.25)");
  assert_eq!(format!("{:-<18}|", Hsl::default()), "hsl(0,0%,0%)------|");
  // round trip through Display and FromStr
  assert_eq!(rgb.to_string().parse::<Rgb>().unwrap(), rgb);
}

#[test]
fn direct_conversions_match_conversions_through_rgb() {
  for i in (0..1u32 << 24).step_by(4093) {
    let rgb = Rgb::from([(i >> 16) as u8, (i >> 8) as u8, i as u8])
      .with_alpha((i % 101) as f64 / 100.0);
    let (hsl, cmyk) = (Hsl::from(rgb), Cmyk::from(rgb));

    assert_eq!(Cmyk::from(hsl), Cmyk::from(Rgb::from(hsl)));
    assert_eq!(Cmyk::from(&hsl), Cmyk::from(Rgb::from(hsl)));
    assert_eq!(Hsl::from(cmyk), Hsl::from(Rgb::from(cmyk)));
    assert_eq!(Hsl::from(&cmyk), Hsl::from(Rgb::from(cmyk)));
    assert_eq!(Ansi256::from(hsl), Ansi256::from(Rgb::from(hsl)));
    assert_eq!(Ansi256::from(&hsl), Ansi256::from(Rgb::from(hsl)));
    assert_eq!(Ansi256::from(cmyk), Ansi256::from(Rgb::from(cmyk)));
    assert_eq!(Ansi256::from(&cmyk), Ansi256::from(Rgb::from(cmyk)));
    // alpha is kept between Hsl and Cmyk
    assert_eq!(Cmyk::from(hsl).alpha(), rgb.alpha());
    assert_eq!(Hsl::from(cmyk).alpha(), rgb.alpha());
  }
  for code in 0..=255u8 {
    let ansi = Ansi256(code);
    assert_eq!(Hsl::from(ansi), Hsl::from(Rgb::from(ansi)));
    assert_eq!(Cmyk::from(ansi), Cmyk::from(Rgb::from(ansi)));
  }
}

/// Colors built in `const` are the same as built at run time, out-of-range
/// values included.
#[test]
fn const_colors_match_runtime() {
  use std::hint::black_box as rt;

  const RGB: Rgb = Rgb::new(300.0, -5.0, f64::NAN)
    .with_green(128.4)
    .with_alpha(1.5)
    .opacify(-0.25);
  const HSL: Hsl =
    Hsl::new(-90.0, 150.0, 50.0).lighten(10.0).rotate_hue(400.0).invert();
  const CMYK: Cmyk =
    Cmyk::new(10.0, 200.0, -1.0, 40.0).with_key(f64::INFINITY).with_alpha(0.5);
  const U8: [u8; 4] = RGB.to_u8_alpha();

  let rgb = Rgb::new(rt(300.0), rt(-5.0), rt(f64::NAN))
    .with_green(rt(128.4))
    .with_alpha(rt(1.5))
    .opacify(rt(-0.25));
  let hsl = Hsl::new(rt(-90.0), rt(150.0), rt(50.0))
    .lighten(rt(10.0))
    .rotate_hue(rt(400.0))
    .invert();
  let cmyk = Cmyk::new(rt(10.0), rt(200.0), rt(-1.0), rt(40.0))
    .with_key(rt(f64::INFINITY))
    .with_alpha(rt(0.5));

  assert_eq!(RGB, rgb);
  assert_eq!(HSL, hsl);
  assert_eq!(CMYK, cmyk);
  assert_eq!(U8, rgb.to_u8_alpha());
  assert_eq!(U8, [255, 128, 0, 191]);
  assert_eq!(HSL.to_array(), [130.0, 100.0, 40.0]);
}

/// Hue is an angle: hues on both sides of `0` / `360` are close.
#[test]
fn hsl_approx_eq_wraps_hue() {
  let near_red = Hsl::from(Rgb::from([255.0, 0.0, 1e-10]));
  assert!(near_red.hue() > 359.0);
  assert!(near_red.approx_eq(&Hsl::new(0.0, 100.0, 50.0)));
  assert!(Hsl::new(0.0, 100.0, 50.0).approx_eq(&near_red));

  let a = Hsl::new(359.0, 50.0, 50.0);
  assert!(a.approx_eq_eps(&Hsl::new(1.0, 50.0, 50.0), 2.0));
  assert!(!a.approx_eq_eps(&Hsl::new(1.0, 50.0, 50.0), 1.9));
  assert!(
    !Hsl::new(0.0, 50.0, 50.0)
      .approx_eq_eps(&Hsl::new(180.0, 50.0, 50.0), 179.0)
  );
  assert!(
    Hsl::new(0.0, 50.0, 50.0)
      .approx_eq_eps(&Hsl::new(180.0, 50.0, 50.0), 180.0)
  );
  // other units are not wrapped
  assert!(!a.approx_eq(&a.with_lightness(50.1)));
}

/// `Rgb::from_hex` reads the same hex as `parse` and nothing else.
#[test]
fn rgb_from_hex() {
  use colorsys::ParseError;

  for s in ["#f80", "F80", "#f808", "#ff8000", " #FF8000\n", "ff800088"] {
    assert_eq!(Rgb::from_hex(s), s.parse::<Rgb>(), "{s:?}");
    assert!(Rgb::from_hex(s).is_ok(), "{s:?}");
  }
  for s in [
    "rgb(255,128,0)",
    "rgba(1,2,3,0.5)",
    "orange",
    "",
    "#",
    "#ff800",
    "##f80",
    "#ff8000ff0",
  ] {
    assert_eq!(Rgb::from_hex(s), Err(ParseError::InvalidHex), "{s:?}");
  }
  // parse keeps its own error kinds
  assert_eq!("orange".parse::<Rgb>(), Err(ParseError::UnknownFormat));
  assert_eq!("#ff800".parse::<Rgb>(), Err(ParseError::InvalidHex));
  assert_eq!("rgb(1,2)".parse::<Rgb>(), Err(ParseError::InvalidRgb));
}
