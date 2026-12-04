use crate::consts::{ALL_MIN, PERCENT_MAX, RGB_UNIT_MAX};
use crate::{Hsl, Rgb};

#[inline]
pub fn rgb_to_hsl(rgb: &Rgb) -> Hsl {
  let [red, green, blue] = rgb.to_array().map(|v| v / RGB_UNIT_MAX);

  // first of the maximal units wins, as red, green, blue
  let (max, max_unit) = if red >= green && red >= blue {
    (red, 0)
  } else if green >= blue {
    (green, 1)
  } else {
    (blue, 2)
  };
  let min = red.min(green).min(blue);
  let max_plus_min = max + min;
  let luminance = (max_plus_min) / 2.0;

  if max.eq(&min) {
    return Hsl::new(ALL_MIN, ALL_MIN, luminance * PERCENT_MAX)
      .with_alpha(rgb.a);
  }

  let max_min_delta = max - min;
  let saturation = if luminance > 0.5 {
    max_min_delta / (2.0 - max_plus_min)
  } else {
    max_min_delta / (max_plus_min)
  };

  let hue = match max_unit {
    // red
    0 => {
      let x = if green < blue { 6.0 } else { ALL_MIN };
      (green - blue) / max_min_delta + x
    }
    // green
    1 => (blue - red) / max_min_delta + 2.0,
    // blue
    2 => (red - green) / max_min_delta + 4.0,
    _ => {
      unreachable!()
    }
  };

  Hsl::new(hue * 60.0, saturation * PERCENT_MAX, luminance * PERCENT_MAX)
    .with_alpha(rgb.a)
}

#[test]
fn rgb_to_hsl_tst() {
  use crate::{Hsl, Rgb};
  fn a(x: [f64; 3], y: [f64; 3]) -> bool {
    rgb_to_hsl(&Rgb::from(x)).approx_eq_eps(&Hsl::from(y), 0.5)
  }
  let asserts = [
    ([255.0, 255.0, 255.0], [0.0, 0.0, 100.0]),
    ([0.0, 0.0, 0.0], [0.0, 0.0, 0.0]),
    ([215.0, 231.0, 236.0], [194.0, 36.0, 88.0]),
    ([108.0, 225.0, 36.0], [97.0, 76.0, 51.0]),
    ([215.0, 0.0, 99.0], [332.0, 100.0, 42.0]),
    ([10.0, 10.0, 10.0], [0.0, 0.0, 4.0]),
  ];

  asserts.iter().for_each(|tuples| {
    assert!(a(tuples.0, tuples.1));
  });
}
