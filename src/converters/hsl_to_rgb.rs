use crate::{Hsl, Rgb};

/// Wraps `t` from `-1.0..2.0` into `0.0..1.0`. Here it gets the hue as a
/// ratio (`0..=1`) plus or minus a third, so one period is enough; the result
/// is the same as wrapping with `%` (`t - 1.0` and `t + 1.0` are exact here).
#[inline]
fn wrap(t: f64) -> f64 {
  if t < 0.0 {
    t + 1.0
  } else if t >= 1.0 {
    t - 1.0
  } else {
    t
  }
}

#[inline]
pub(crate) fn hsl_to_rgb(hsl: &Hsl) -> Rgb {
  let [h, s, l] = hsl.to_ratio();
  if s == 0.0 {
    return Rgb::from_ratio_alpha([l, l, l, hsl.a]);
  }

  // the largest and the smallest channel, as ratios
  let max = if l < 0.5 { l * (1.0 + s) } else { l + s - l * s };
  let min = 2.0 * l - max;

  let r = channel(wrap(h + 1.0 / 3.0), min, max);
  let g = channel(wrap(h), min, max);
  let b = channel(wrap(h - 1.0 / 3.0), min, max);
  Rgb::from_ratio_alpha([r, g, b, hsl.a])
}

/// A channel as a ratio, `0.0..=1.0`, at `t` turns of the hue circle
/// (`0.0..1.0`) from its own hue: `max` near it, `min` opposite, linear in
/// between.
#[inline]
fn channel(t: f64, min: f64, max: f64) -> f64 {
  if 6.0 * t < 1.0 {
    min + (max - min) * 6.0 * t
  } else if 2.0 * t < 1.0 {
    max
  } else if 3.0 * t < 2.0 {
    min + (max - min) * (2.0 / 3.0 - t) * 6.0
  } else {
    min
  }
}

#[test]
fn hsl_to_rgb_rounded() {
  for (hsl, rgb) in [
    ([200.0, 100.0, 30.0], [0.0, 102.0, 153.0]),
    ([192.0, 67.0, 28.0], [24.0, 100.0, 119.0]),
    ([48.0, 70.0, 50.0], [217.0, 181.0, 38.0]),
    ([359.0, 33.0, 77.0], [216.0, 177.0, 178.0]),
  ] {
    let got = hsl_to_rgb(&Hsl::from(hsl));
    assert!(got.approx_eq_eps(&Rgb::from(rgb), 0.5), "{hsl:?}: {got:?}");
  }
}
