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
  // a gray, white too, stays exactly the same with every method
  for method in cases.map(|c| c.0) {
    for v in 0..=255u8 {
      let gray = Rgb::from([v, v, v]);
      assert_eq!(gray.grayscale_with(method), gray, "{method:?} {v}");
    }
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

  // the last value is alpha, out of range is clamped
  let cmyka = Cmyk::from([10.0, 20.0, 30.0, 40.0, 0.5]);
  assert_eq!(cmyka.to_array_alpha(), [10.0, 20.0, 30.0, 40.0, 0.5]);
  assert_eq!(Cmyk::from([0.0, 0.0, 0.0, 0.0, 2.0]).alpha(), 1.0);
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
  // every 4093rd of the 16.7 million colors of `u8`, as 0xRRGGBB
  for i in (0..=0xff_ffff_u32).step_by(4093) {
    let [_, r, g, b] = i.to_be_bytes();
    let alpha = (i % 101) as f64 / 100.0; // some alpha from 0.0 to 1.0
    let rgb = Rgb::from([r, g, b]).with_alpha(alpha);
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
  // `black_box` hides the values from the compiler: computed at run time
  use std::hint::black_box as at_runtime;

  const RGB: Rgb = Rgb::new(300.0, -5.0, f64::NAN)
    .with_green(128.4)
    .with_alpha(1.5)
    .opacify(-0.25);
  const HSL: Hsl =
    Hsl::new(-90.0, 150.0, 50.0).lighten(10.0).rotate_hue(400.0).invert();
  const CMYK: Cmyk =
    Cmyk::new(10.0, 200.0, -1.0, 40.0).with_key(f64::INFINITY).with_alpha(0.5);
  const U8: [u8; 4] = RGB.to_u8_alpha();

  let rgb = Rgb::new(at_runtime(300.0), at_runtime(-5.0), at_runtime(f64::NAN))
    .with_green(at_runtime(128.4))
    .with_alpha(at_runtime(1.5))
    .opacify(at_runtime(-0.25));
  let hsl = Hsl::new(at_runtime(-90.0), at_runtime(150.0), at_runtime(50.0))
    .lighten(at_runtime(10.0))
    .rotate_hue(at_runtime(400.0))
    .invert();
  let cmyk = Cmyk::new(
    at_runtime(10.0),
    at_runtime(200.0),
    at_runtime(-1.0),
    at_runtime(40.0),
  )
  .with_key(at_runtime(f64::INFINITY))
  .with_alpha(at_runtime(0.5));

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

/// `Rgb::from_hex_const` reads the same hex as `from_hex` and panics on the
/// rest.
#[test]
fn rgb_from_hex_const() {
  const ORANGE: Rgb = Rgb::from_hex_const("#ff800088");
  assert_eq!(Rgb::from_hex("#ff800088"), Ok(ORANGE));

  for s in ["#f80", "F80", "#f808", "#ff8000", " #FF8000\n", "ff800088"] {
    assert_eq!(Ok(Rgb::from_hex_const(s)), Rgb::from_hex(s), "{s:?}");
  }
  // every alpha byte the same as through `[u8; 4]`
  for a in 0..=255u8 {
    let s = format!("#000000{a:02x}");
    assert_eq!(Rgb::from_hex_const(&s), Rgb::from([0, 0, 0, a]), "{s}");
  }
  for s in
    ["rgb(255,128,0)", "orange", "", "#", "#ff800", "##f80", "#ff8000ff0"]
  {
    let result = std::panic::catch_unwind(|| Rgb::from_hex_const(s));
    assert!(result.is_err(), "{s:?}");
  }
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
  assert_eq!("orange1".parse::<Rgb>(), Err(ParseError::UnknownFormat));
  assert_eq!("#ff800".parse::<Rgb>(), Err(ParseError::InvalidHex));
  assert_eq!("rgb(1,2)".parse::<Rgb>(), Err(ParseError::InvalidRgb));
}

/// `mix` gives exactly the colors at its ends and clamps `t`.
#[test]
fn mix_ends_and_t_out_of_range() {
  let a = Rgb::from([10.0, 20.5, 30.0]).with_alpha(0.3);
  let b = Rgb::from([200.0, 100.0, 0.7]).with_alpha(0.9);
  assert_eq!(a.mix(b, 0.0), a);
  assert_eq!(a.mix(b, 1.0), b);
  assert_eq!(a.mix(b, -2.0), a);
  assert_eq!(a.mix(b, 7.0), b);
  assert_eq!(a.mix(b, f64::NAN), a);

  let a = Hsl::new(350.0, 40.0, 30.0).with_alpha(0.3);
  let b = Hsl::new(10.0, 80.0, 70.0);
  assert_eq!(a.mix(b, 0.0), a);
  assert_eq!(a.mix(b, 1.0), b);
  assert_eq!(a.mix(b, 2.0), b);
}

/// The mix from `a` to `b` at `t` is the mix from `b` to `a` at `1 - t`.
#[test]
fn mix_is_symmetric() {
  let a = Rgb::from([255, 128, 0]).with_alpha(0.25);
  let b = Rgb::from([0, 64, 255]).with_alpha(0.75);
  for t in [0.1, 0.25, 0.5, 0.9] {
    assert!(a.mix(b, t).approx_eq(&b.mix(a, 1.0 - t)), "{t}");
    let (x, y) = (Hsl::from(a), Hsl::from(b));
    assert!(x.mix(y, t).approx_eq(&y.mix(x, 1.0 - t)), "{t}");
  }
}

#[test]
fn mix_alpha_is_premultiplied() {
  let red = Rgb::from([255, 0, 0]);
  let blue = Rgb::from([0, 0, 255]);
  // half transparent blue counts half
  let mix = red.mix(blue.with_alpha(0.5), 0.5);
  assert!((mix.alpha() - 0.75).abs() < 1e-12);
  assert!(mix.approx_eq(&Rgb::from([170.0, 0.0, 85.0, 0.75])), "{mix:?}");
  // both transparent: the plain middle, still transparent
  let mix = red.with_alpha(0.0).mix(blue.with_alpha(0.0), 0.5);
  assert_eq!(mix.to_array_alpha(), [127.5, 0.0, 127.5, 0.0]);
}

#[test]
fn hsl_mix_hue() {
  let mix = |h1: f64, h2: f64| {
    Hsl::new(h1, 100.0, 50.0).mix(Hsl::new(h2, 100.0, 50.0), 0.5).hue()
  };
  assert_eq!(mix(350.0, 10.0), 0.0);
  assert_eq!(mix(10.0, 350.0), 0.0);
  assert_eq!(mix(0.0, 240.0), 300.0);
  assert_eq!(mix(30.0, 90.0), 60.0);
  // a gray takes the hue of the other color, two grays stay gray
  let gray = Hsl::new(200.0, 0.0, 40.0);
  assert_eq!(gray.mix(Hsl::new(30.0, 60.0, 40.0), 0.5).hue(), 30.0);
  let mix = gray.mix(Hsl::new(100.0, 0.0, 60.0), 0.5);
  assert_eq!(mix.to_array(), [0.0, 0.0, 50.0]);
}
