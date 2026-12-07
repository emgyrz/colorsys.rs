use crate::ok::convert::{oklab_to_oklch, oklch_to_oklab};
use crate::{Oklab, Oklch, Rgb};

array_def!(Oklch, 3, [l, c, h], alpha, "Lightness, chroma and hue");

fn from_oklab(lab: &Oklab) -> Oklch {
  let [l, c, h] = oklab_to_oklch(lab.to_array());
  Oklch::new(l, c, h).with_alpha(lab.alpha)
}

fn to_oklab(lch: &Oklch) -> Oklab {
  let [l, a, b] = oklch_to_oklab(lch.to_array());
  Oklab::new(l, a, b).with_alpha(lch.alpha)
}

/// Alpha is kept. Grays get chroma and hue `0.0`.
/// ```
/// use colorsys::{Oklab, Oklch};
/// let lab = Oklab::new(0.5, 0.0, 0.1).with_alpha(0.5);
/// let lch = Oklch::from(&lab);
/// assert!(lch.approx_eq(&Oklch::new(0.5, 0.1, 90.0).with_alpha(0.5)));
/// ```
impl From<&Oklab> for Oklch {
  #[inline]
  fn from(lab: &Oklab) -> Oklch {
    from_oklab(lab)
  }
}

/// Alpha is kept.
impl From<&Oklch> for Oklab {
  #[inline]
  fn from(lch: &Oklch) -> Oklab {
    to_oklab(lch)
  }
}

/// Alpha is kept. Grays get chroma and hue `0.0`.
/// ```
/// use colorsys::{Oklch, Rgb};
/// let lch = Oklch::from(Rgb::from([128, 128, 128]));
/// assert_eq!((lch.chroma(), lch.hue()), (0.0, 0.0));
/// ```
impl From<&Rgb> for Oklch {
  #[inline]
  fn from(rgb: &Rgb) -> Oklch {
    from_oklab(&Oklab::from(rgb))
  }
}

/// Alpha is kept. A color out of the range of `Rgb` is brought into it the
/// way CSS Color 4 maps colors for display: its chroma is lowered, and
/// lightness and hue are kept up to a difference the eye cannot see. See
/// [`is_in_rgb_gamut`](Oklch::is_in_rgb_gamut).
/// ```
/// use colorsys::{Oklch, Rgb};
/// let lch = Oklch::new(0.627955, 0.257683, 29.2339).with_alpha(0.5);
/// assert_eq!(Rgb::from(&lch).to_css_string(), "rgba(255,0,0,0.5)");
/// ```
impl From<&Oklch> for Rgb {
  #[inline]
  fn from(lch: &Oklch) -> Rgb {
    Rgb::from(to_oklab(lch))
  }
}

from_owned!(Oklab => Oklch, Oklch => Oklab, Rgb => Oklch, Oklch => Rgb);
