//! Conversions between color models and string formats and back.

use colorsys::{Ansi256, Cmyk, Hsl, Rgb};

/// Every 15th value of each channel: 18^3 colors including black and white.
fn rgb_grid() -> impl Iterator<Item = Rgb> {
  (0..=255).step_by(15).flat_map(|r| {
    (0..=255).step_by(15).flat_map(move |g| {
      (0..=255)
        .step_by(15)
        .map(move |b| Rgb::from([r as f64, g as f64, b as f64]))
    })
  })
}

#[test]
fn rgb_hsl_rgb() {
  for rgb in rgb_grid() {
    let back = Rgb::from(Hsl::from(&rgb));
    assert!(back.approx_eq_eps(&rgb, 1e-9), "{:?} -> {:?}", rgb, back);
  }
}

#[test]
fn rgb_cmyk_rgb() {
  for rgb in rgb_grid() {
    let back = Rgb::from(Cmyk::from(&rgb));
    assert!(back.approx_eq_eps(&rgb, 1e-9), "{:?} -> {:?}", rgb, back);
  }
}

#[test]
fn hsl_to_rgb_stays_in_range() {
  for h in (0..360).step_by(3) {
    for s in (0..=100).step_by(5) {
      for l in (0..=100).step_by(5) {
        let rgb = Rgb::from(Hsl::from([h as f64, s as f64, l as f64]));
        assert!(
          rgb.to_array().iter().all(|v| (0.0..=255.0).contains(v)),
          "hsl({},{},{}) -> {:?}",
          h,
          s,
          l,
          rgb
        );
      }
    }
  }
}

#[test]
fn hex_every_channel_value() {
  for v in 0..=255u8 {
    for arr in [[v, 0, 0], [0, v, 0], [0, 0, v]] {
      let rgb = Rgb::from(arr);
      let hex = rgb.to_hex_string();
      assert_eq!(hex.len(), 7, "{}", hex);
      assert_eq!(hex.parse::<Rgb>().unwrap(), rgb, "{}", hex);
    }
  }
}

#[test]
fn hexa_every_alpha_value() {
  for v in 0..=255u8 {
    let rgb = Rgb::new(1.0, 2.0, 3.0).with_alpha(v as f64 / 255.0);
    let hexa = rgb.to_hexa_string();
    assert_eq!(hexa.len(), 9, "{}", hexa);
    let back = hexa.parse::<Rgb>().unwrap();
    assert!(back.approx_eq(&rgb), "{} -> {:?}", hexa, back);
  }
  // opaque: `ff` alpha
  assert_eq!(Rgb::from([1, 2, 3]).to_hexa_string(), "#010203ff");
}

#[test]
fn css_string_with_alpha() {
  let rgb = Rgb::new(10.0, 20.0, 30.0).with_alpha(0.5);
  assert_eq!(rgb.to_css_string(), "rgba(10,20,30,0.5)");
  assert_eq!(rgb.to_css_string().parse::<Rgb>().unwrap(), rgb);

  let hsl = Hsl::new(10.0, 20.0, 30.0).with_alpha(0.25);
  assert_eq!(hsl.to_css_string(), "hsla(10,20%,30%,0.25)");
  assert_eq!(hsl.to_css_string().parse::<Hsl>().unwrap(), hsl);

  // alpha is rounded to two digits; 0.999 rounds to 1, i.e. opaque
  assert_eq!(
    Rgb::new(1.0, 2.0, 3.0).with_alpha(0.123).to_css_string(),
    "rgba(1,2,3,0.12)"
  );
  assert_eq!(
    Rgb::new(1.0, 2.0, 3.0).with_alpha(0.999).to_css_string(),
    "rgb(1,2,3)"
  );
}

#[test]
fn css_string_has_no_negative_zero() {
  assert_eq!(Rgb::from([-0.0, 5.0, 5.0]).to_css_string(), "rgb(0,5,5)");
  assert_eq!(Hsl::from([-0.0, 50.0, 50.0]).to_css_string(), "hsl(0,50%,50%)");
  let mut hsl = Hsl::default();
  hsl.set_hue(-0.0);
  hsl.set_alpha(-0.0);
  assert_eq!(hsl.to_css_string(), "hsla(0,0%,0%,0)");
}

#[test]
fn ansi_cube_round_trip() {
  for code in 16..=231u8 {
    let ansi: Ansi256 = Rgb::from(Ansi256(code)).into();
    assert_eq!(ansi.0, code);
  }
}

#[test]
fn ansi_system_and_gray_colors() {
  let system = [
    [0, 0, 0],
    [128, 0, 0],
    [0, 128, 0],
    [128, 128, 0],
    [0, 0, 128],
    [128, 0, 128],
    [0, 128, 128],
    [192, 192, 192],
    [128, 128, 128],
    [255, 0, 0],
    [0, 255, 0],
    [255, 255, 0],
    [0, 0, 255],
    [255, 0, 255],
    [0, 255, 255],
    [255, 255, 255],
  ];
  for (code, rgb) in system.iter().enumerate() {
    assert_eq!(&Rgb::from(Ansi256(code as u8)).to_u8(), rgb, "{}", code);
  }
  // 24 grays from 8 to 238 in steps of 10
  for code in 232..=255u8 {
    let v = (code - 232) * 10 + 8;
    assert_eq!(Rgb::from(Ansi256(code)).to_u8(), [v, v, v]);
  }
}

#[test]
fn ratio_round_trips() {
  let rgb = Rgb::new(12.0, 200.0, 255.0).with_alpha(0.3);
  let ratio = rgb.to_ratio_alpha();
  let [r, g, b, alpha] = ratio;
  assert!((r - 12.0 / 255.0).abs() < 1e-12);
  assert_eq!((b, alpha), (1.0, 0.3));
  assert!(Rgb::from_ratio_alpha(ratio).approx_eq(&rgb));
  assert!(Rgb::from_ratio([r, g, b]).approx_eq(&Rgb::new(12.0, 200.0, 255.0)));

  let hsl = Hsl::new(270.0, 40.0, 60.0).with_alpha(0.7);
  assert_eq!(hsl.to_ratio_alpha(), [0.75, 0.4, 0.6, 0.7]);
  assert!(Hsl::from_ratio_alpha([0.75, 0.4, 0.6, 0.7]).approx_eq(&hsl));

  let cmyk = Cmyk::new(10.0, 20.0, 30.0, 40.0).with_alpha(0.5);
  let ratio = cmyk.to_ratio_alpha();
  let [_, _, _, key, alpha] = ratio;
  assert!((key - 0.4).abs() < 1e-12);
  assert_eq!(alpha, 0.5);
  assert!(Cmyk::from_ratio_alpha(ratio).approx_eq(&cmyk));
}

#[test]
fn ratio_values_out_of_range() {
  // clamped like in `new`
  assert_eq!(Rgb::from_ratio([-1.0, 0.5, 2.0]), Rgb::from([0.0, 127.5, 255.0]));
  assert_eq!(Rgb::from_ratio_alpha([0.0, 0.0, 0.0, 3.0]).alpha(), 1.0);
  assert_eq!(Rgb::from_ratio([f64::NAN, 0.0, 0.0]), Rgb::default());
  assert_eq!(
    Cmyk::from_ratio([5.0, 0.0, 0.0, -1.0]).to_ratio_alpha(),
    [1.0, 0.0, 0.0, 0.0, 1.0]
  );
  // hue wraps, as everywhere else (HslRatio used to clamp it)
  assert_eq!(Hsl::from_ratio([1.5, 0.5, 0.5]).hue(), 180.0);
  assert_eq!(Hsl::from_ratio([-0.25, 0.5, 0.5]).hue(), 270.0);
  assert_eq!(Hsl::from_ratio([1.0, 0.5, 0.5]).hue(), 0.0);
}

#[test]
fn alpha_survives_conversions() {
  let rgb = Rgb::new(10.0, 20.0, 30.0).with_alpha(0.4);
  assert_eq!(Hsl::from(&rgb).alpha(), 0.4);
  assert_eq!(Rgb::from(Hsl::from(&rgb)).alpha(), 0.4);
  assert_eq!(Cmyk::from(&rgb).alpha(), 0.4);
  assert_eq!(Rgb::from(Cmyk::from(&rgb)).alpha(), 0.4);
  assert_eq!(rgb.to_ratio_alpha()[3], 0.4);
  assert_eq!(rgb.to_array_alpha()[3], 0.4);
}
