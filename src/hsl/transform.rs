use crate::consts::{ALL_MIN, HUE_MAX, PERCENT_MAX};
use crate::normalize::bound_hue;
use crate::{ColorTransform, SaturationInSpace};

use super::Hsl;

/// Converts HSL saturation/lightness (ratios) to HSV saturation/value.
fn sl_to_sv(s: f64, l: f64) -> (f64, f64) {
  let v = l + s * l.min(1.0 - l);
  let sv = if v == 0.0 { 0.0 } else { 2.0 * (1.0 - l / v) };
  (sv, v)
}

/// Converts HSV saturation/value (ratios) to HSL saturation/lightness.
fn sv_to_sl(sv: f64, v: f64) -> (f64, f64) {
  let l = v * (1.0 - sv / 2.0);
  let m = l.min(1.0 - l);
  let s = if m == 0.0 { 0.0 } else { (v - l) / m };
  (s, l)
}

impl Hsl {
  fn saturate_hsv(&mut self, amt: f64) {
    let (sv, v) =
      sl_to_sv(self.units[1] / PERCENT_MAX, self.units[2] / PERCENT_MAX);
    let sv = ((sv * PERCENT_MAX + amt) / PERCENT_MAX).clamp(0.0, 1.0);
    let (s, l) = sv_to_sl(sv, v);
    self.units.list[1].set(s * PERCENT_MAX);
    self.units.list[2].set(l * PERCENT_MAX);
  }
}

impl ColorTransform for Hsl {
  fn lighten(&mut self, amt: f64) {
    self.units.list[2].increase(amt);
  }

  fn saturate(&mut self, sat: SaturationInSpace) {
    match sat {
      SaturationInSpace::Hsl(s) => self.units.list[1].increase(s),
      SaturationInSpace::Hsv(s) => self.saturate_hsv(s),
    }
  }

  fn adjust_hue(&mut self, hue: f64) {
    let h = bound_hue(self.units[0] + hue);
    self.units.list[0].set(h);
  }

  fn grayscale_simple(&mut self) {
    self.units.list[0].value = ALL_MIN;
    self.units.list[1].value = ALL_MIN;
  }

  /// Same result as `Rgb::invert`: hue is rotated by 180°,
  /// lightness is mirrored (`100 - l`), saturation is unchanged.
  fn invert(&mut self) {
    let h = (self.units[0] + HUE_MAX * 0.5) % HUE_MAX;
    self.units.list[0].set(h);
    self.units.list[2].set(PERCENT_MAX - self.units[2]);
  }
}

#[cfg(test)]
mod test {
  use crate::{ApproxEq, ColorTransform, Hsl, Rgb, SaturationInSpace};

  #[test]
  fn invert_matches_rgb() {
    let colors = [(0.0, 100.0, 20.0), (210.0, 40.0, 70.0), (95.0, 0.0, 33.0)];
    for t in colors {
      let mut hsl = Hsl::from(t);
      let mut rgb = Rgb::from(&hsl);
      hsl.invert();
      rgb.invert();
      assert!(Rgb::from(&hsl).approx_eq_clarify(&rgb, 1e-9), "{:?}", t);
    }
  }

  #[test]
  fn saturate_hsv() {
    // hsl(120,50%,50%) == hsv(120,66.67%,75%)
    let mut hsl = Hsl::from((120.0, 50.0, 50.0));
    hsl.saturate(SaturationInSpace::Hsv(100.0 / 3.0));
    // hsv(120,100%,75%) == hsl(120,100%,37.5%)
    assert!(hsl.approx_eq_clarify(&Hsl::from((120.0, 100.0, 37.5)), 1e-9));

    let mut hsl = Hsl::from((120.0, 50.0, 50.0));
    hsl.saturate(SaturationInSpace::Hsv(-100.0));
    // hsv(120,0%,75%) == hsl(120,0%,75%)
    assert!(hsl.approx_eq_clarify(&Hsl::from((120.0, 0.0, 75.0)), 1e-9));

    // black stays black, value is preserved
    let mut black = Hsl::from((0.0, 0.0, 0.0));
    black.saturate(SaturationInSpace::Hsv(50.0));
    assert!(black.approx_eq(&Hsl::from((0.0, 0.0, 0.0))));
  }
}
