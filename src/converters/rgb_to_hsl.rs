use crate::consts::PERCENT_MAX;
use crate::{Hsl, Rgb};

#[inline]
pub fn rgb_to_hsl(rgb: &Rgb) -> Hsl {
  let [r, g, b] = rgb.to_ratio();

  // the first of the maximal channels, in the order red (0), green (1),
  // blue (2)
  let (max, max_channel) = if r >= g && r >= b {
    (r, 0)
  } else if g >= b {
    (g, 1)
  } else {
    (b, 2)
  };
  let min = r.min(g).min(b);
  let sum = max + min;
  let lightness = sum / 2.0;

  if max == min {
    return Hsl::new(0.0, 0.0, lightness * PERCENT_MAX).with_alpha(rgb.a);
  }

  let delta = max - min;
  let saturation =
    if lightness > 0.5 { delta / (2.0 - sum) } else { delta / sum };

  // in sixths of the circle
  let hue = match max_channel {
    0 => (g - b) / delta + if g < b { 6.0 } else { 0.0 },
    1 => (b - r) / delta + 2.0,
    _ => (r - g) / delta + 4.0,
  };

  Hsl::new(hue * 60.0, saturation * PERCENT_MAX, lightness * PERCENT_MAX)
    .with_alpha(rgb.a)
}

#[test]
fn rgb_to_hsl_rounded() {
  for (rgb, hsl) in [
    ([255.0, 255.0, 255.0], [0.0, 0.0, 100.0]),
    ([0.0, 0.0, 0.0], [0.0, 0.0, 0.0]),
    ([215.0, 231.0, 236.0], [194.0, 36.0, 88.0]),
    ([108.0, 225.0, 36.0], [97.0, 76.0, 51.0]),
    ([215.0, 0.0, 99.0], [332.0, 100.0, 42.0]),
    ([10.0, 10.0, 10.0], [0.0, 0.0, 4.0]),
  ] {
    let got = rgb_to_hsl(&Rgb::from(rgb));
    assert!(got.approx_eq_eps(&Hsl::from(hsl), 0.5), "{rgb:?}: {got:?}");
  }
}
