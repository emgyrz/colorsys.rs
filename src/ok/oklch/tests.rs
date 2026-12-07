#[cfg(not(feature = "std"))]
use alloc::string::ToString;

use crate::common::test_colors::rgb_grid;
use crate::{Oklab, Oklch, Rgb};

/// Reference values of Oklch for the primaries of `Rgb`. Hue is in degrees, so
/// the precision is coarser than for Oklab.
#[test]
fn reference_values() {
  for (rgb, lch) in [
    ([255, 0, 0], [0.627955, 0.257683, 29.233885]),
    ([0, 255, 0], [0.866440, 0.294827, 142.495339]),
    ([0, 0, 255], [0.452014, 0.313214, 264.052021]),
    ([255, 128, 0], [0.731895, 0.185803, 52.984680]),
  ] {
    let got = Oklch::from(Rgb::from(rgb));
    assert!(got.approx_eq_eps(&Oklch::from(lch), 1e-5), "{rgb:?}: {got:?}");
  }
}

#[test]
fn round_trip_rgb() {
  for rgb in rgb_grid(15) {
    let back = Rgb::from(Oklch::from(rgb));
    assert!(rgb.approx_eq(&back), "{rgb:?} -> {back:?}");
  }
}

#[test]
fn round_trip_oklab() {
  for lab in [[0.5, 0.1, -0.2], [0.9, -0.3, 0.0], [0.2, 0.0, 0.05]] {
    let lab = Oklab::from(lab).with_alpha(0.3);
    let back = Oklab::from(Oklch::from(lab));
    assert!(lab.approx_eq(&back), "{lab:?} -> {back:?}");
  }
}

#[test]
fn grays_have_chroma_and_hue_zero() {
  for v in [0, 1, 50, 128, 200, 254, 255] {
    let lch = Oklch::from(Rgb::from([v, v, v]));
    assert_eq!((lch.chroma(), lch.hue()), (0.0, 0.0), "{v}: {lch:?}");
  }
  // a hue of a gray does not matter
  let gray = Rgb::from(Oklch::new(0.5, 0.0, 123.0));
  let [r, g, b] = gray.to_array();
  assert!((r - g).abs() < 1e-9 && (g - b).abs() < 1e-9, "{gray:?}");
}

#[test]
fn values_are_normalized() {
  let c = Oklch::new(1.5, -0.1, -90.0);
  assert_eq!(c.to_array(), [1.0, 0.0, 270.0]);
  let c = Oklch::new(f64::NAN, f64::INFINITY, f64::INFINITY);
  assert_eq!(c.to_array(), [0.0, 0.0, 0.0]);
  // chroma has no upper bound
  assert_eq!(Oklch::new(0.5, 3.0, 720.0).to_array(), [0.5, 3.0, 0.0]);

  let mut c = Oklch::default();
  c.set_lightness(0.4);
  c.set_chroma(f64::NAN);
  c.set_hue(370.0);
  c.set_alpha(-1.0);
  assert_eq!(c.to_array_alpha(), [0.4, 0.0, 10.0, 0.0]);
  assert_eq!(Oklch::from([0.5, 0.1, 10.0, 7.0]).alpha(), 1.0);
}

#[test]
fn alpha_is_kept() {
  let rgb = Rgb::from([10, 200, 30]).with_alpha(0.25);
  let lch = Oklch::from(&rgb);
  assert_eq!(lch.alpha(), 0.25);
  assert_eq!(Rgb::from(&lch).alpha(), 0.25);
  assert_eq!(Oklab::from(lch).alpha(), 0.25);
}

#[test]
fn size() {
  assert_eq!(core::mem::size_of::<Oklch>(), 32);
}

#[test]
fn css_string_round_trip() {
  for rgb in rgb_grid(5) {
    let s = Oklch::from(rgb).to_css_string();
    assert_eq!(s.parse::<Rgb>().unwrap().to_u8(), rgb.to_u8(), "{s}");
  }
  let c = Oklch::new(0.5, 0.1, 200.0).with_alpha(0.25);
  assert_eq!(c.to_string(), "oklch(0.5 0.1 200 / 0.25)");
  assert_eq!(c.to_string().parse::<Oklch>().unwrap(), c);
  assert_eq!(format!("[{:>30}]", c), format!("[{:>30}]", c.to_string()));
}

#[test]
fn parse_errors() {
  use crate::ParseError;
  assert_eq!("oklab(0.5 0 0)".parse::<Oklch>(), Err(ParseError::UnknownFormat));
  assert_eq!("oklch(0.5 0)".parse::<Oklch>(), Err(ParseError::InvalidOklch));
  assert_eq!("oklch(0.5, 0, 0)".parse::<Rgb>(), Err(ParseError::InvalidOklch));
  assert_eq!("oklab(0.5 0)".parse::<Rgb>(), Err(ParseError::InvalidOklab));
}

#[test]
fn transformations_lose_nothing() {
  let orange = Oklch::from(Rgb::from([255, 128, 0])).with_alpha(0.5);
  // out of the range of `Rgb` on the way, back to the same color
  let back =
    orange.rotate_hue(120.0).lighten(0.2).rotate_hue(-120.0).lighten(-0.2);
  assert!(back.approx_eq(&orange), "{back:?}");
  assert_eq!(orange.rotate_hue(120.0).alpha(), 0.5);
}

#[test]
fn colors_of_rgb_are_in_its_range() {
  for rgb in rgb_grid(15) {
    let lch = Oklch::from(rgb);
    assert!(lch.is_in_rgb_gamut(), "{lch:?}");
    assert!(Oklab::from(lch).is_in_rgb_gamut(), "{lch:?}");
  }
}

/// Out of the range of `Rgb`, `Rgb::from` lowers chroma and keeps lightness
/// and hue up to a just noticeable difference, from both `Oklch` and `Oklab`.
#[test]
fn rgb_from_out_of_range_keeps_lightness_and_hue() {
  use crate::ok::gamut::test::distance_to_lightness_and_hue;
  for h in (0..360).step_by(15) {
    for l in [0.2, 0.5, 0.8, 0.95] {
      let c = Oklch::new(l, 0.4, f64::from(h)).with_alpha(0.3);
      assert!(!c.is_in_rgb_gamut(), "{c:?}");
      for rgb in [Rgb::from(c), Rgb::from(Oklab::from(c))] {
        let back = Oklab::from(rgb);
        assert_eq!(rgb.alpha(), 0.3);
        assert!(back.is_in_rgb_gamut());
        assert!(Oklch::from(back).chroma() < c.chroma(), "{c:?}: {back:?}");
        let d = distance_to_lightness_and_hue(back.to_array(), l, c.hue());
        assert!(d < 0.02, "{c:?}: {back:?}, {d}");
      }
    }
  }
  // black and white: no chroma is left
  assert_eq!(Rgb::from(Oklch::new(1.0, 0.2, 90.0)).to_u8(), [255, 255, 255]);
  assert_eq!(Rgb::from(Oklch::new(0.0, 0.2, 90.0)).to_u8(), [0, 0, 0]);
}

#[test]
fn grayscale_keeps_lightness_and_alpha() {
  for rgb in [[255, 128, 0], [0, 0, 255], [30, 200, 90], [128, 128, 128]] {
    let lch = Oklch::from(Rgb::from(rgb)).with_alpha(0.4);
    let gray = lch.grayscale();
    assert_eq!(gray.to_array_alpha(), [lch.lightness(), 0.0, 0.0, 0.4]);
    let back = Oklch::from(Rgb::from(gray));
    assert!((back.lightness() - lch.lightness()).abs() < 1e-9, "{rgb:?}");
    assert_eq!(back.chroma(), 0.0, "{rgb:?}");
  }
}

#[test]
fn mix() {
  let white = Oklch::from(Rgb::from([255, 255, 255]));
  let blue = Oklch::from(Rgb::from([0, 0, 255])).with_alpha(0.5);
  assert_eq!(white.mix(blue, 0.0), white);
  assert_eq!(white.mix(blue, 1.0), blue);
  // white has no hue: the mix keeps that of blue all the way
  for t in [0.1, 0.5, 0.9] {
    let mix = white.mix(blue, t);
    assert_eq!(mix.hue(), blue.hue(), "{t}");
    assert!((mix.alpha() - (1.0 - t * 0.5)).abs() < 1e-12, "{t}");
  }
  // the shorter arc, across 0
  let a = Oklch::new(0.6, 0.1, 340.0);
  let b = Oklch::new(0.6, 0.1, 20.0);
  assert!((a.mix(b, 0.5).hue() - 0.0).abs() < 1e-9);
  assert!((a.mix(b, 0.25).hue() - 350.0).abs() < 1e-9);
}
