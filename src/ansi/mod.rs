use crate::{Cmyk, Hsl, Rgb};

/// A code of the 256-color palette used in ANSI escape sequences of terminal
/// emulators. Every `u8` is a valid code:
///
/// - `0..=15`: system colors,
/// - `16..=231`: 6x6x6 color cube,
/// - `232..=255`: grayscale ramp.
///
/// # Example
/// ```
/// use colorsys::{Ansi256, Rgb};
///
/// let rgb = "#875fff".parse::<Rgb>().unwrap();
/// let ansi256 = Ansi256::from(rgb);
/// assert_eq!(ansi256.0, 99);
///
/// let green_yellow = Ansi256(154);
/// let rgb2 = Rgb::from(green_yellow);
/// assert_eq!(rgb2.to_hex_string(), "#afff00");
///
/// let code = green_yellow.0;
/// println!("\x1b[38;5;{code}mgreen-yellow text\x1b[0m");
/// ```
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Ansi256(pub u8);

impl From<u8> for Ansi256 {
  #[inline]
  fn from(code: u8) -> Self {
    Ansi256(code)
  }
}

/// Colors of the system codes `0..=15`.
#[rustfmt::skip]
const SYSTEM_COLORS: [[u8; 3]; 16] = [
  [0, 0, 0],       [128, 0, 0],     [0, 128, 0],     [128, 128, 0],
  [0, 0, 128],     [128, 0, 128],   [0, 128, 128],   [192, 192, 192],
  [128, 128, 128], [255, 0, 0],     [0, 255, 0],     [255, 255, 0],
  [0, 0, 255],     [255, 0, 255],   [0, 255, 255],   [255, 255, 255],
];

/// Channel levels of the 6x6x6 color cube (codes `16..=231`).
const CUBE_LEVELS: [u8; 6] = [0, 95, 135, 175, 215, 255];

/// Boundaries between the levels of the cube: the midpoints between
/// neighbouring levels (`47.5` rounded up to `48`). A value equal to a
/// boundary gets the upper level.
const CUBE_THRESHOLDS: [u8; 5] = [48, 115, 155, 195, 235];

/// Index (`0..=5`) of the nearest level of the 6x6x6 color cube.
#[inline]
fn cube_level(v: u8) -> u8 {
  CUBE_THRESHOLDS.partition_point(|&t| t <= v) as u8
}

/// Index (`0..=23`) of the gray of the grayscale ramp (codes `232..=255`,
/// grays `8, 18, .., 238`) nearest to the average of the channels; `sum` is
/// `r + g + b`. That gray is also the nearest gray to the color itself.
#[inline]
fn gray_index(sum: u16) -> u8 {
  // nearest k for 3 * (8 + 10 k) = sum
  ((sum.saturating_sub(24) + 15) / 30).min(23) as u8
}

/// Squared distance between two colors.
#[inline]
fn distance(a: [u8; 3], b: [u8; 3]) -> u32 {
  a.iter().zip(b).map(|(x, y)| u32::from(x.abs_diff(y)).pow(2)).sum()
}

/// The nearest color (by squared distance in RGB) of the 6x6x6 cube
/// (`16..=231`) and the grayscale ramp (`232..=255`). System colors
/// (`0..=15`) are not used: terminals let users change them. Alpha is
/// ignored. Every code `16..=255` converted to `Rgb` and back gives the same
/// code.
/// ```
/// use colorsys::{Ansi256, Rgb};
/// assert_eq!(Ansi256::from(Rgb::from([255, 0, 0])).0, 196);
/// // grays and near-grays use the grayscale ramp
/// assert_eq!(Ansi256::from(Rgb::from([128, 128, 128])).0, 244);
/// assert_eq!(Ansi256::from(Rgb::from([100, 100, 100])).0, 241);
/// ```
impl From<&Rgb> for Ansi256 {
  #[inline]
  fn from(rgb: &Rgb) -> Self {
    let rgb = rgb.to_u8();
    let [r, g, b] = rgb.map(cube_level);
    let cube = [r, g, b].map(|i| CUBE_LEVELS[i as usize]);

    let gray_ind = gray_index(rgb.iter().map(|&v| u16::from(v)).sum());
    let gray = 8 + 10 * gray_ind;

    if distance(rgb, cube) <= distance(rgb, [gray; 3]) {
      Ansi256(16 + r * 36 + g * 6 + b)
    } else {
      Ansi256(232 + gray_ind)
    }
  }
}

impl From<Rgb> for Ansi256 {
  #[inline]
  fn from(rgb: Rgb) -> Self {
    Ansi256::from(&rgb)
  }
}

/// The color of the code. Opaque.
///
/// - `0..=15`, system colors. Terminals let users change them, so these are
///   just common defaults: `0` is black, `1..=6` are dark colors with channel
///   value `128` (`1` is `[128, 0, 0]`), `7` is `[192, 192, 192]`, `8` is
///   `[128, 128, 128]`, `9..=15` are the bright colors with `255` (`9` is
///   `[255, 0, 0]`, `15` is white).
/// - `16..=231`, the 6x6x6 cube with levels `0, 95, 135, 175, 215, 255`.
/// - `232..=255`, the grayscale ramp `8, 18, .., 238`.
/// ```
/// use colorsys::{Ansi256, Rgb};
/// assert_eq!(Rgb::from(Ansi256(1)).to_u8(), [128, 0, 0]);
/// assert_eq!(Rgb::from(Ansi256(9)).to_u8(), [255, 0, 0]);
/// assert_eq!(Rgb::from(Ansi256(208)).to_u8(), [255, 135, 0]);
/// assert_eq!(Rgb::from(Ansi256(244)).to_u8(), [128, 128, 128]);
/// ```
impl From<Ansi256> for Rgb {
  #[inline]
  fn from(ansi256: Ansi256) -> Self {
    let code = ansi256.0;
    match code {
      0..=15 => Rgb::from(SYSTEM_COLORS[code as usize]),
      16..=231 => {
        let i = code - 16;
        Rgb::from([i / 36, i / 6 % 6, i % 6].map(|l| CUBE_LEVELS[l as usize]))
      }
      232..=255 => Rgb::from([8 + 10 * (code - 232); 3]),
    }
  }
}

/// Through `Rgb`: the same as `Ansi256::from(Rgb::from(hsl))`.
impl From<&Hsl> for Ansi256 {
  #[inline]
  fn from(hsl: &Hsl) -> Self {
    Ansi256::from(Rgb::from(hsl))
  }
}

impl From<Hsl> for Ansi256 {
  #[inline]
  fn from(hsl: Hsl) -> Self {
    Ansi256::from(&hsl)
  }
}

/// Through `Rgb`: the same as `Ansi256::from(Rgb::from(cmyk))`.
impl From<&Cmyk> for Ansi256 {
  #[inline]
  fn from(cmyk: &Cmyk) -> Self {
    Ansi256::from(Rgb::from(cmyk))
  }
}

impl From<Cmyk> for Ansi256 {
  #[inline]
  fn from(cmyk: Cmyk) -> Self {
    Ansi256::from(&cmyk)
  }
}

/// Through `Rgb`: the same as `Hsl::from(Rgb::from(ansi256))`. Opaque.
impl From<Ansi256> for Hsl {
  #[inline]
  fn from(ansi256: Ansi256) -> Self {
    Hsl::from(Rgb::from(ansi256))
  }
}

/// Through `Rgb`: the same as `Cmyk::from(Rgb::from(ansi256))`. Opaque.
impl From<Ansi256> for Cmyk {
  #[inline]
  fn from(ansi256: Ansi256) -> Self {
    Cmyk::from(Rgb::from(ansi256))
  }
}

#[cfg(test)]
mod test {
  use super::distance;
  use crate::Rgb;
  use crate::ansi::Ansi256;
  #[cfg(not(feature = "std"))]
  use alloc::vec::Vec;

  #[test]
  fn rgb_to_ansi_test() {
    let test_data = [
      ([95u8, 0, 175], 55u8),
      ([135, 95, 255], 99),
      ([135, 255, 255], 123),
      ([215, 175, 95], 179),
      ([255, 215, 255], 225),
    ];
    for (rgb_arr, ansi_code) in &test_data {
      let ansi: Ansi256 = Rgb::from(*rgb_arr).into();
      assert_eq!(ansi.0, *ansi_code);
    }
  }

  /// `Ansi256::from(&Rgb)` gives the nearest color among codes `16..=255`.
  #[test]
  fn rgb_to_ansi_picks_nearest_code() {
    let palette: Vec<[u8; 3]> =
      (16..=255u8).map(|c| Rgb::from(Ansi256(c)).to_u8()).collect();
    let colors = (0..1u32 << 24)
      .step_by(997)
      .map(|i| [(i >> 16) as u8, (i >> 8) as u8, i as u8])
      .chain(
        (0..=255u8)
          .flat_map(|v| [[v, v, v], [v, 0, 0], [v, v, 0], [v, 128, 255 - v]]),
      );
    for rgb in colors {
      let got = Rgb::from(Ansi256::from(Rgb::from(rgb))).to_u8();
      let best = palette.iter().map(|&p| distance(rgb, p)).min().unwrap();
      assert_eq!(distance(rgb, got), best, "{:?} -> {:?}", rgb, got);
    }
  }

  #[test]
  fn cube_and_gray_codes_round_trip() {
    for code in 16..=255u8 {
      assert_eq!(Ansi256::from(Rgb::from(Ansi256(code))), Ansi256(code));
    }
  }

  #[test]
  fn grays_use_the_grayscale_ramp() {
    for (rgb, code) in [
      ([128, 128, 128], 244),
      ([100, 100, 100], 241),
      ([30, 30, 30], 234),
      ([0, 0, 0], 16),
      ([255, 255, 255], 231),
      ([8, 8, 8], 232),
      ([238, 238, 238], 255),
    ] {
      assert_eq!(Ansi256::from(Rgb::from(rgb)).0, code, "{:?}", rgb);
    }
  }

  #[test]
  fn from_u8() {
    assert_eq!(Ansi256::from(42), Ansi256(42));
    assert_eq!(Ansi256(42).0, 42);
  }

  #[test]
  fn ansi_to_rgb_test() {
    let test_data = [
      (9u8, [255u8, 0, 0]),
      (211, [255, 135, 175]),
      (187, [215, 215, 175]),
      (171, [215, 95, 255]),
      (77, [95, 215, 95]),
      (0, [0, 0, 0]),
      (13, [255, 0, 255]),
      (249, [178, 178, 178]),
    ];
    for (ansi_code, rgb_arr) in &test_data {
      assert_eq!(&Rgb::from(Ansi256(*ansi_code)).to_u8(), rgb_arr);
    }
  }
}
