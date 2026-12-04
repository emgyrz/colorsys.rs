use crate::consts::{HUE_MAX, PERCENT_MAX, RGB_UNIT_MAX};
use crate::{Hsl, Rgb};

const ONE: f64 = 1.0;
const TWO: f64 = 2.0;
const SIX: f64 = 6.0;

const ONE_THIRD: f64 = ONE / 3.0;
const TWO_THIRD: f64 = TWO / 3.0;

/// Wraps `r` from `-1.0..2.0` into `0.0..1.0`. Here it gets the hue ratio
/// (`0..=1`) plus or minus a third, so one period is enough; the result is
/// the same as wrapping with `%` (`r - 1.0` and `r + 1.0` are exact here).
#[inline]
fn wrap_ratio(r: f64) -> f64 {
  if r < 0.0 {
    r + ONE
  } else if r >= ONE {
    r - ONE
  } else {
    r
  }
}

#[inline]
pub(crate) fn hsl_to_rgb(hsl: &Hsl) -> Rgb {
  let (h, s, l) = (hsl.h / HUE_MAX, hsl.s / PERCENT_MAX, hsl.l / PERCENT_MAX);
  if s == 0.0 {
    let unit = RGB_UNIT_MAX * l;
    return Rgb::new(unit, unit, unit).with_alpha(hsl.a);
  }

  let temp1 = if l < 0.5 { l * (ONE + s) } else { l + s - l * s };

  let temp2 = TWO * l - temp1;
  let hue = h;

  let temp_r = wrap_ratio(hue + ONE_THIRD);
  let temp_g = wrap_ratio(hue);
  let temp_b = wrap_ratio(hue - ONE_THIRD);

  let r = calc_rgb_unit(temp_r, temp1, temp2);
  let g = calc_rgb_unit(temp_g, temp1, temp2);
  let b = calc_rgb_unit(temp_b, temp1, temp2);
  Rgb::new(r, g, b).with_alpha(hsl.a)
}

#[inline]
fn calc_rgb_unit(unit: f64, temp1: f64, temp2: f64) -> f64 {
  let mut result = temp2;
  if SIX * unit < ONE {
    result = temp2 + (temp1 - temp2) * SIX * unit
  } else if TWO * unit < ONE {
    result = temp1
  } else if 3.0 * unit < TWO {
    result = temp2 + (temp1 - temp2) * (TWO_THIRD - unit) * SIX
  }
  result * RGB_UNIT_MAX
}

#[cfg(test)]
mod test {
  use crate::{Hsl, Rgb};

  #[test]
  fn hsl_to_rgb_tst() {
    use crate::converters::hsl_to_rgb;

    fn a(x: [f64; 3], y: [f64; 3]) -> bool {
      let hsl = Hsl::from(x);
      let rgb = Rgb::from(y);
      hsl_to_rgb(&hsl).approx_eq_eps(&rgb, 0.5)
    }

    assert!(a([200.0, 100.0, 30.0], [0.0, 102.0, 153.0]));
    assert!(a([192.0, 67.0, 28.0], [24.0, 100.0, 119.0]));
    assert!(a([48.0, 70.0, 50.0], [217.0, 181.0, 38.0]));
    assert!(a([359.0, 33.0, 77.0], [216.0, 177.0, 178.0]));
  }
}
