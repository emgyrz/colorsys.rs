use core::fmt;

/// Error of parsing a color from a string: `"#ff8000".parse::<Rgb>()`,
/// `"hsl(30,100%,50%)".parse::<Hsl>()`.
///
/// Tells which format the string looked like. The string itself is not
/// kept: include it in your own message if needed.
/// ```
/// use colorsys::{Hsl, ParseError, Rgb};
///
/// assert_eq!("#ff800".parse::<Rgb>(), Err(ParseError::InvalidHex));
/// assert_eq!("rgb(1,2)".parse::<Rgb>(), Err(ParseError::InvalidRgb));
/// assert_eq!("hsl(1,2%)".parse::<Hsl>(), Err(ParseError::InvalidHsl));
/// assert_eq!("orange1".parse::<Rgb>(), Err(ParseError::UnknownFormat));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ParseError {
  /// Neither of the formats the color type accepts: for `Rgb` the string
  /// does not start with `rgb`, `hsl` or, with the `std` or the `libm`
  /// feature, `oklab` or `oklch`, and is neither hex nor a
  /// [named color](crate::named); for `Hsl`, `Oklab` and `Oklch` it does not
  /// start with `hsl`, `oklab` and `oklch` respectively.
  UnknownFormat,
  /// Looks like hex (starts with `#` or has only hex digits), but is not
  /// `#rgb`, `#rgba`, `#rrggbb` or `#rrggbbaa`.
  /// [`Rgb::from_hex`](crate::Rgb::from_hex) gives it for any string that is
  /// not hex.
  InvalidHex,
  /// Starts with `rgb`, but is not a valid `rgb()` / `rgba()`, see
  /// [`Rgb`'s `FromStr`](crate::Rgb#impl-FromStr-for-Rgb). Numbers out of
  /// range are not an error, they are clamped.
  InvalidRgb,
  /// Starts with `hsl`, but is not a valid `hsl()` / `hsla()`, see
  /// [`Hsl`'s `FromStr`](crate::Hsl#impl-FromStr-for-Hsl). Numbers out of
  /// range are not an error: hue wraps around, the others are clamped.
  InvalidHsl,
  /// Starts with `oklab`, but is not a valid `oklab(l a b)` /
  /// `oklab(l a b / alpha)`. Numbers out of range are not an error, they are
  /// brought into range.
  InvalidOklab,
  /// Starts with `oklch`, but is not a valid `oklch(l c h)` /
  /// `oklch(l c h / alpha)`. Numbers out of range are not an error, they are
  /// brought into range.
  InvalidOklch,
}

impl fmt::Display for ParseError {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
    f.write_str(match self {
      ParseError::UnknownFormat => "unknown color format",
      ParseError::InvalidHex => {
        "invalid hex color, expected #rgb, #rgba, #rrggbb or #rrggbbaa"
      }
      ParseError::InvalidRgb => {
        "invalid rgb() color, expected rgb(r, g, b) or rgb(r g b / a)"
      }
      ParseError::InvalidHsl => {
        "invalid hsl() color, expected hsl(h, s%, l%) or hsl(h s% l% / a)"
      }
      ParseError::InvalidOklab => {
        "invalid oklab() color, expected oklab(l a b) or oklab(l a b / alpha)"
      }
      ParseError::InvalidOklch => {
        "invalid oklch() color, expected oklch(l c h) or oklch(l c h / alpha)"
      }
    })
  }
}

impl core::error::Error for ParseError {}
