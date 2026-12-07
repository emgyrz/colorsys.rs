use super::Oklch;
use crate::common::mix::{mix_hue, mix_units};
use crate::normalize::normalize_ratio;
use crate::ok::gamut::in_rgb;

/// Color transformations. They return a new color, so they can be chained:
/// `lch.lighten(0.1).rotate_hue(30.0)`. Alpha is kept, except in
/// [`mix`](Oklch::mix), which mixes it too.
///
/// Unlike the same methods of [`Hsl`](crate::Hsl), they change the color
/// about evenly to the eye: lightening a blue and a yellow by the same
/// amount looks like about the same change.
///
/// The result can be out of the range of [`Rgb`](crate::Rgb): a light color
/// cannot be as colorful as a darker one, a hue cannot always keep the
/// chroma of another. Such a color is kept as is, so that a chain of
/// transformations loses nothing; [`Rgb::from`](crate::Rgb) then lowers its
/// chroma, keeping lightness and hue up to a difference the eye cannot see.
/// ```
/// use colorsys::{Oklch, Rgb};
/// let orange = Oklch::from(Rgb::from([255, 128, 0]));
/// let teal = orange.rotate_hue(120.0);
/// assert!(!teal.is_in_rgb_gamut());
///
/// // about the lightness and the hue asked for, less chroma
/// let rgb = Oklch::from(Rgb::from(teal));
/// assert!((rgb.lightness() - teal.lightness()).abs() < 0.02);
/// assert!((rgb.hue() - teal.hue()).abs() < 3.0);
/// assert!(rgb.chroma() < teal.chroma());
/// ```
impl Oklch {
  /// Adds `amt` to lightness, which goes from `0.0` to `1.0`: `0.1` turns
  /// lightness `0.5` into `0.6`. Negative values darken; the result is
  /// clamped to `0.0..=1.0`.
  /// ```
  /// use colorsys::Oklch;
  /// let c = Oklch::new(0.5, 0.1, 120.0);
  /// assert_eq!(c.lighten(0.25).lightness(), 0.75);
  /// assert_eq!(c.lighten(-0.8).lightness(), 0.0);
  /// ```
  #[must_use]
  pub const fn lighten(self, amt: f64) -> Oklch {
    self.with_lightness(self.l + amt)
  }

  /// Adds `amt` to chroma. Negative values desaturate; chroma below zero
  /// becomes `0.0`, a gray.
  /// ```
  /// use colorsys::Oklch;
  /// let c = Oklch::new(0.5, 0.1, 120.0);
  /// assert!((c.saturate(0.05).chroma() - 0.15).abs() < 1e-12);
  /// assert_eq!(c.saturate(-0.3).chroma(), 0.0);
  /// ```
  #[must_use]
  pub const fn saturate(self, amt: f64) -> Oklch {
    self.with_chroma(self.c + amt)
  }

  /// Rotates hue by `deg` degrees; the result wraps around `0..360`.
  /// ```
  /// use colorsys::Oklch;
  /// let c = Oklch::new(0.5, 0.1, 300.0);
  /// assert_eq!(c.rotate_hue(90.0).hue(), 30.0);
  /// assert_eq!(c.rotate_hue(-330.0).hue(), 330.0);
  /// ```
  #[must_use]
  pub const fn rotate_hue(self, deg: f64) -> Oklch {
    self.with_hue(self.h + deg)
  }

  /// Shade of gray with the same lightness: chroma and hue become `0`. As
  /// lightness is perceptual, the gray looks as light as the color, unlike
  /// the gray of [`Hsl::grayscale`](crate::Hsl::grayscale).
  /// ```
  /// use colorsys::{Oklch, Rgb};
  /// let gray = Oklch::new(0.7, 0.15, 120.0).grayscale();
  /// assert_eq!(gray.to_array(), [0.7, 0.0, 0.0]);
  ///
  /// // a gray of `Rgb`, of the same lightness
  /// let [r, g, b] = Rgb::from(gray).to_u8();
  /// assert!(r == g && g == b);
  /// ```
  #[must_use]
  pub const fn grayscale(self) -> Oklch {
    Oklch { c: 0.0, h: 0.0, ..self }
  }

  /// The color `t` of the way from this one to `other`: `0.0` gives this
  /// color, `1.0` gives `other`, `0.5` the middle. `t` out of `0.0..=1.0` is
  /// clamped, `NaN` is `0.0`.
  ///
  /// Lightness and chroma are mixed as numbers, hue along the shorter arc of
  /// the circle, like CSS `color-mix(in oklch, ..)` does. A gray (chroma
  /// `0`) has no hue of its own: the mix takes the hue of the other color,
  /// so white and blue mix into a light blue, not through other hues. Alpha
  /// is premultiplied, as in [`Rgb::mix`](crate::Rgb::mix). The mix keeps
  /// the chroma of the colors, so it can be out of the range of `Rgb`.
  /// ```
  /// use colorsys::{Oklch, Rgb};
  /// let white = Oklch::from(Rgb::from([255, 255, 255]));
  /// let blue = Oklch::from(Rgb::from([0, 0, 255]));
  /// let mix = white.mix(blue, 0.5);
  /// assert_eq!(mix.hue(), blue.hue());
  /// assert_eq!(mix.chroma(), blue.chroma() / 2.0);
  /// ```
  #[must_use]
  #[inline]
  pub fn mix(self, other: Oklch, t: f64) -> Oklch {
    let hue = |c: Oklch| (c.c != 0.0).then_some(c.h);
    match normalize_ratio(t) {
      0.0 => self,
      1.0 => other,
      t => {
        let h = mix_hue(hue(self), hue(other), t);
        let ([l, c], alpha) = mix_units(
          ([self.l, self.c], self.alpha),
          ([other.l, other.c], other.alpha),
          t,
        );
        Oklch::new(l, c, h).with_alpha(alpha)
      }
    }
  }

  /// `true` if the color is in the range of `Rgb`, so that
  /// [`Rgb::from`](crate::Rgb) keeps it. Otherwise `Rgb::from` lowers its
  /// chroma, keeping lightness and hue up to a difference the eye cannot
  /// see.
  /// ```
  /// use colorsys::{Oklch, Rgb};
  /// let orange = Oklch::from(Rgb::from([255, 128, 0]));
  /// assert!(orange.is_in_rgb_gamut());
  /// // no teal is that colorful at that lightness
  /// assert!(!orange.rotate_hue(120.0).is_in_rgb_gamut());
  /// ```
  #[must_use]
  pub fn is_in_rgb_gamut(&self) -> bool {
    in_rgb(self.to_array())
  }
}
