#[cfg(not(feature = "std"))]
use alloc::string::ToString;

use crate::common::test_colors::rgb_grid;
use crate::{Oklab, Oklch, Rgb};

/// Reference values of the Oklab model for the primaries of `Rgb`.
#[test]
fn reference_values() {
  for (rgb, lab) in [
    ([255, 255, 255], [1.0, 0.0, 0.0]),
    ([0, 0, 0], [0.0, 0.0, 0.0]),
    ([255, 0, 0], [0.627955, 0.224863, 0.125846]),
    ([0, 255, 0], [0.866440, -0.233888, 0.179498]),
    ([0, 0, 255], [0.452014, -0.032457, -0.311528]),
  ] {
    let got = Oklab::from(Rgb::from(rgb));
    assert!(got.approx_eq_eps(&Oklab::from(lab), 1e-6), "{rgb:?}: {got:?}");
  }
  assert_eq!(Oklab::from(Rgb::default()), Oklab::default());
}

#[test]
fn round_trip() {
  for rgb in rgb_grid(15) {
    let back = Rgb::from(Oklab::from(rgb));
    assert!(rgb.approx_eq(&back), "{rgb:?} -> {back:?}");
  }
}

#[test]
fn grays_have_no_a_and_b() {
  for v in [1, 50, 128, 200, 254] {
    let lab = Oklab::from(Rgb::from([v, v, v]));
    assert!(lab.a().abs() < 1e-15 && lab.b().abs() < 1e-15, "{v}: {lab:?}");
  }
}

#[test]
fn lightness_grows_with_gray() {
  let mut prev = -1.0;
  for v in 0..=255 {
    let l = Oklab::from(Rgb::from([v, v, v])).lightness();
    assert!(l > prev, "{v}");
    prev = l;
  }
}

#[test]
fn alpha_is_kept() {
  let rgb = Rgb::from([10, 200, 30]).with_alpha(0.25);
  let lab = Oklab::from(&rgb);
  assert_eq!(lab.alpha(), 0.25);
  assert_eq!(Rgb::from(&lab).alpha(), 0.25);
}

#[test]
fn out_of_range_keeps_lightness() {
  // too much `a` for any color of `Rgb`: chroma is lowered, lightness and
  // hue are kept up to a just noticeable difference
  let lab = Oklab::new(0.6, 0.5, 0.0);
  let back = Oklab::from(Rgb::from(lab));
  assert!((back.lightness() - 0.6).abs() < 0.02, "{back:?}");
  assert!(back.a() > 0.0 && back.a() < 0.5 && back.b().abs() < 0.02);
  assert_eq!(Rgb::from(Oklab::new(1.0, 0.0, 0.0)).to_u8(), [255, 255, 255]);
}

#[test]
fn values_are_normalized() {
  let c = Oklab::new(1.5, f64::NAN, f64::INFINITY);
  assert_eq!(c.to_array(), [1.0, 0.0, 0.0]);
  let c = Oklab::new(-0.5, -0.0, f64::NEG_INFINITY);
  assert_eq!(c.to_array(), [0.0, 0.0, 0.0]);
  assert!(c.a().is_sign_positive());
  // `a` and `b` have no range
  assert_eq!(Oklab::new(0.5, 3.0, -3.0).to_array(), [0.5, 3.0, -3.0]);

  let mut c = Oklab::default();
  c.set_lightness(f64::NAN);
  c.set_a(f64::NAN);
  c.set_b(0.2);
  c.set_alpha(-1.0);
  assert_eq!(c.to_array_alpha(), [0.0, 0.0, 0.2, 0.0]);
  assert_eq!(Oklab::from([0.5, 0.1, 0.1, 7.0]).alpha(), 1.0);

  // clamped, not reset, like other units with a range
  let c = Oklab::new(f64::INFINITY, 0.0, 0.0).with_alpha(f64::INFINITY);
  assert_eq!(c.to_array_alpha(), [1.0, 0.0, 0.0, 1.0]);
}

#[test]
fn size() {
  assert_eq!(core::mem::size_of::<Oklab>(), 32);
}

#[test]
fn css_string_round_trip() {
  for rgb in rgb_grid(5) {
    let s = Oklab::from(rgb).to_css_string();
    assert_eq!(s.parse::<Rgb>().unwrap().to_u8(), rgb.to_u8(), "{s}");
  }
  let c = Oklab::new(0.5, -0.1, 0.0).with_alpha(0.25);
  assert_eq!(c.to_string(), "oklab(0.5 -0.1 0 / 0.25)");
  assert_eq!(c.to_string().parse::<Oklab>().unwrap(), c);
  // out of the range of `Rgb`: parsed like `Rgb::from` converts
  let rgb: Rgb = "oklab(0.6 0.5 0)".parse().unwrap();
  assert_eq!(rgb, Rgb::from(Oklab::new(0.6, 0.5, 0.0)));
}

#[test]
fn mix() {
  let red = Oklab::from(Rgb::from([255, 0, 0]));
  let blue = Oklab::from(Rgb::from([0, 0, 255]));
  assert_eq!(red.mix(blue, 0.0), red);
  assert_eq!(red.mix(blue, 1.0), blue);
  assert_eq!(red.mix(blue, -1.0), red);
  // the plain middle of the units
  let mid = red.mix(blue, 0.5);
  let [r, b] = [red.to_array(), blue.to_array()];
  for i in 0..3 {
    assert!((mid.to_array()[i] - (r[i] + b[i]) / 2.0).abs() < 1e-15, "{i}");
  }
  // CSS `color-mix(in oklab, red, blue)`
  assert_eq!(Rgb::from(mid).to_u8(), [140, 83, 162]);
  // a transparent color does not tint the mix
  let mix = red.mix(blue.with_alpha(0.0), 0.5);
  assert!(mix.approx_eq(&red.with_alpha(0.5)), "{mix:?}");
}

#[test]
fn white_is_exact() {
  let white = Rgb::from([255, 255, 255]);
  assert_eq!(Oklab::from(white).to_array(), [1.0, 0.0, 0.0]);
  assert_eq!(Rgb::from(Oklab::from(white)), white);
  assert_eq!(Rgb::from(crate::Oklch::from(white)), white);
  assert_eq!(Rgb::from(Oklab::new(1.0, 0.0, 0.0)), white);
}

#[test]
fn distance_is_the_same_for_every_type() {
  for (a, b) in rgb_grid(51).zip(rgb_grid(51).skip(7)) {
    let lab = Oklab::from(a).distance(&Oklab::from(b));
    // symmetric, zero only for the same color, alpha ignored
    assert_eq!(lab, Oklab::from(b).distance(&Oklab::from(a)));
    assert_eq!(Oklab::from(a).distance(&Oklab::from(a)), 0.0);
    assert_eq!(a.with_alpha(0.3).distance(&b), lab, "{a:?} {b:?}");
    // the same through `Rgb` and `Oklch`, up to rounding
    let lch = Oklch::from(a).distance(&Oklch::from(b));
    assert!((lch - lab).abs() < 1e-12, "{a:?} {b:?}");
  }
}
