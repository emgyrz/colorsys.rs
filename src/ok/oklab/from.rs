use crate::ok::convert::linear_rgb_to_oklab;
use crate::ok::gamut::oklab_to_rgb_units_fitted;
use crate::{Oklab, Rgb};

array_def!(Oklab, 3, [l, a, b], alpha, "Lightness, `a` and `b`");

fn from_rgb(rgb: &Rgb) -> Oklab {
  let [l, a, b] = linear_rgb_to_oklab(rgb.to_linear());
  Oklab::new(l, a, b).with_alpha(rgb.a)
}

fn to_rgb(lab: &Oklab) -> Rgb {
  let [r, g, b] = oklab_to_rgb_units_fitted(lab.to_array());
  Rgb::new(r, g, b).with_alpha(lab.alpha)
}

/// Alpha is kept.
/// ```
/// use colorsys::{Oklab, Rgb};
/// let rgb = Rgb::from([255, 255, 255]).with_alpha(0.5);
/// let lab = Oklab::from(&rgb);
/// assert!(lab.approx_eq_eps(&Oklab::new(1.0, 0.0, 0.0).with_alpha(0.5), 1e-6));
/// ```
impl From<&Rgb> for Oklab {
  #[inline]
  fn from(rgb: &Rgb) -> Oklab {
    from_rgb(rgb)
  }
}

/// Alpha is kept. A color out of the range of `Rgb` is brought into it the
/// way CSS Color 4 maps colors for display: its chroma, the distance from
/// gray, is lowered, and lightness and hue are kept up to a difference the
/// eye cannot see. See [`is_in_rgb_gamut`](Oklab::is_in_rgb_gamut).
/// ```
/// use colorsys::{Oklab, Rgb};
/// let lab = Oklab::new(0.627955, 0.224863, 0.125846).with_alpha(0.5);
/// assert_eq!(Rgb::from(&lab).to_css_string(), "rgba(255,0,0,0.5)");
/// ```
impl From<&Oklab> for Rgb {
  #[inline]
  fn from(lab: &Oklab) -> Rgb {
    to_rgb(lab)
  }
}

from_owned!(Rgb => Oklab, Oklab => Rgb);
