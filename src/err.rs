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
/// assert_eq!("orange".parse::<Rgb>(), Err(ParseError::UnknownFormat));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ParseError {
  /// Neither of the formats the color type accepts: for `Rgb` the string
  /// does not start with `rgb` and is not hex, for `Hsl` it does not start
  /// with `hsl`.
  UnknownFormat,
  /// Looks like hex (starts with `#` or has only hex digits), but is not
  /// `#rgb`, `#rgba`, `#rrggbb` or `#rrggbbaa`. [`Rgb::from_hex`](crate::Rgb::from_hex) gives
  /// it for
  /// any string that is not hex.
  InvalidHex,
  /// Starts with `rgb`, but is not `rgb(r,g,b)` / `rgba(r,g,b,a)` with
  /// finite numbers. Numbers out of range are not an error, they are clamped.
  InvalidRgb,
  /// Starts with `hsl`, but is not `hsl(h,s%,l%)` / `hsla(h,s%,l%,a)` with
  /// finite numbers. Numbers out of range are not an error: hue wraps
  /// around, the others are clamped.
  InvalidHsl,
}

impl fmt::Display for ParseError {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
    f.write_str(match self {
      ParseError::UnknownFormat => "unknown color format",
      ParseError::InvalidHex => {
        "invalid hex color, expected #rgb, #rgba, #rrggbb or #rrggbbaa"
      }
      ParseError::InvalidRgb => {
        "invalid rgb() color, expected rgb(r,g,b) or rgba(r,g,b,a)"
      }
      ParseError::InvalidHsl => {
        "invalid hsl() color, expected hsl(h,s%,l%) or hsla(h,s%,l%,a)"
      }
    })
  }
}

impl core::error::Error for ParseError {}
