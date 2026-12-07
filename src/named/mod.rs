//! The named colors of CSS: the 148 keywords of
//! [CSS Color 4](https://www.w3.org/TR/css-color-4/#named-colors) and
//! `transparent`, as [`Rgb`] constants.
//!
//! Each constant is the CSS keyword in upper case. [`Rgb`]'s `parse` reads
//! the keywords too, ignoring case. Some colors have two names: `gray` and
//! `grey` (also in `darkgray`, `slategray`, ...), `aqua` and `cyan`,
//! `fuchsia` and `magenta`.
//! ```
//! use colorsys::{Rgb, named};
//!
//! assert_eq!(named::REBECCAPURPLE.to_hex_string(), "#663399");
//! assert_eq!("RebeccaPurple".parse::<Rgb>().unwrap(), named::REBECCAPURPLE);
//!
//! // CSS `green` is not the brightest green, that is `lime`
//! assert_eq!(named::GREEN.to_hex_string(), "#008000");
//! assert_eq!(named::LIME.to_hex_string(), "#00ff00");
//!
//! assert_eq!(named::TRANSPARENT.to_css_string(), "rgba(0,0,0,0)");
//! ```

use crate::Rgb;

#[cfg(test)]
mod tests;

/// Defines the constants and `TABLE` of `(NAME, [r, g, b, alpha])` in the
/// order given, which must be sorted by name. The name is the constant's
/// one: CSS keywords ignore case, and `macro_rules!` cannot lowercase it.
/// The table keeps `u8`s, not `Rgb`: 24 bytes per entry instead of 48.
/// Alpha is `0` or `1`.
macro_rules! named_colors {
  ($($id:ident $r:literal, $g:literal, $b:literal $(/ $a:literal)?;)*) => {
    $(
      // The swatch uses the keyword itself, CSS ignores its case.
      #[doc = concat!(
        "<span style=\"display:inline-block;width:1.5em;height:1em;",
        "vertical-align:middle;border:1px solid gray;background:",
        stringify!($id), "\"></span> `rgb(", $r, " ", $g, " ", $b,
        $(" / ", $a,)? ")`"
      )]
      pub const $id: Rgb = Rgb::new($r as f64, $g as f64, $b as f64)
        $(.with_alpha($a as f64))?;
    )*

    /// All colors sorted by name, for binary search.
    const TABLE: &[(&str, [u8; 4])] =
      &[$((stringify!($id), [$r, $g, $b, 255 $(* $a)?])),*];

    /// The constants in the order of `TABLE`.
    #[cfg(test)]
    const CONSTANTS: &[Rgb] = &[$($id),*];
  };
}

/// The color named `name`, ignoring ASCII case. No whitespace is trimmed.
pub(crate) fn find(name: &str) -> Option<Rgb> {
  let upper = || name.bytes().map(|b| b.to_ascii_uppercase());
  TABLE
    .binary_search_by(|(key, _)| key.bytes().cmp(upper()))
    .ok()
    .map(|i| Rgb::from(TABLE[i].1))
}

#[rustfmt::skip]
named_colors! {
  ALICEBLUE            240, 248, 255;
  ANTIQUEWHITE         250, 235, 215;
  AQUA                   0, 255, 255;
  AQUAMARINE           127, 255, 212;
  AZURE                240, 255, 255;
  BEIGE                245, 245, 220;
  BISQUE               255, 228, 196;
  BLACK                  0,   0,   0;
  BLANCHEDALMOND       255, 235, 205;
  BLUE                   0,   0, 255;
  BLUEVIOLET           138,  43, 226;
  BROWN                165,  42,  42;
  BURLYWOOD            222, 184, 135;
  CADETBLUE             95, 158, 160;
  CHARTREUSE           127, 255,   0;
  CHOCOLATE            210, 105,  30;
  CORAL                255, 127,  80;
  CORNFLOWERBLUE       100, 149, 237;
  CORNSILK             255, 248, 220;
  CRIMSON              220,  20,  60;
  CYAN                   0, 255, 255;
  DARKBLUE               0,   0, 139;
  DARKCYAN               0, 139, 139;
  DARKGOLDENROD        184, 134,  11;
  DARKGRAY             169, 169, 169;
  DARKGREEN              0, 100,   0;
  DARKGREY             169, 169, 169;
  DARKKHAKI            189, 183, 107;
  DARKMAGENTA          139,   0, 139;
  DARKOLIVEGREEN        85, 107,  47;
  DARKORANGE           255, 140,   0;
  DARKORCHID           153,  50, 204;
  DARKRED              139,   0,   0;
  DARKSALMON           233, 150, 122;
  DARKSEAGREEN         143, 188, 143;
  DARKSLATEBLUE         72,  61, 139;
  DARKSLATEGRAY         47,  79,  79;
  DARKSLATEGREY         47,  79,  79;
  DARKTURQUOISE          0, 206, 209;
  DARKVIOLET           148,   0, 211;
  DEEPPINK             255,  20, 147;
  DEEPSKYBLUE            0, 191, 255;
  DIMGRAY              105, 105, 105;
  DIMGREY              105, 105, 105;
  DODGERBLUE            30, 144, 255;
  FIREBRICK            178,  34,  34;
  FLORALWHITE          255, 250, 240;
  FORESTGREEN           34, 139,  34;
  FUCHSIA              255,   0, 255;
  GAINSBORO            220, 220, 220;
  GHOSTWHITE           248, 248, 255;
  GOLD                 255, 215,   0;
  GOLDENROD            218, 165,  32;
  GRAY                 128, 128, 128;
  GREEN                  0, 128,   0;
  GREENYELLOW          173, 255,  47;
  GREY                 128, 128, 128;
  HONEYDEW             240, 255, 240;
  HOTPINK              255, 105, 180;
  INDIANRED            205,  92,  92;
  INDIGO                75,   0, 130;
  IVORY                255, 255, 240;
  KHAKI                240, 230, 140;
  LAVENDER             230, 230, 250;
  LAVENDERBLUSH        255, 240, 245;
  LAWNGREEN            124, 252,   0;
  LEMONCHIFFON         255, 250, 205;
  LIGHTBLUE            173, 216, 230;
  LIGHTCORAL           240, 128, 128;
  LIGHTCYAN            224, 255, 255;
  LIGHTGOLDENRODYELLOW 250, 250, 210;
  LIGHTGRAY            211, 211, 211;
  LIGHTGREEN           144, 238, 144;
  LIGHTGREY            211, 211, 211;
  LIGHTPINK            255, 182, 193;
  LIGHTSALMON          255, 160, 122;
  LIGHTSEAGREEN         32, 178, 170;
  LIGHTSKYBLUE         135, 206, 250;
  LIGHTSLATEGRAY       119, 136, 153;
  LIGHTSLATEGREY       119, 136, 153;
  LIGHTSTEELBLUE       176, 196, 222;
  LIGHTYELLOW          255, 255, 224;
  LIME                   0, 255,   0;
  LIMEGREEN             50, 205,  50;
  LINEN                250, 240, 230;
  MAGENTA              255,   0, 255;
  MAROON               128,   0,   0;
  MEDIUMAQUAMARINE     102, 205, 170;
  MEDIUMBLUE             0,   0, 205;
  MEDIUMORCHID         186,  85, 211;
  MEDIUMPURPLE         147, 112, 219;
  MEDIUMSEAGREEN        60, 179, 113;
  MEDIUMSLATEBLUE      123, 104, 238;
  MEDIUMSPRINGGREEN      0, 250, 154;
  MEDIUMTURQUOISE       72, 209, 204;
  MEDIUMVIOLETRED      199,  21, 133;
  MIDNIGHTBLUE          25,  25, 112;
  MINTCREAM            245, 255, 250;
  MISTYROSE            255, 228, 225;
  MOCCASIN             255, 228, 181;
  NAVAJOWHITE          255, 222, 173;
  NAVY                   0,   0, 128;
  OLDLACE              253, 245, 230;
  OLIVE                128, 128,   0;
  OLIVEDRAB            107, 142,  35;
  ORANGE               255, 165,   0;
  ORANGERED            255,  69,   0;
  ORCHID               218, 112, 214;
  PALEGOLDENROD        238, 232, 170;
  PALEGREEN            152, 251, 152;
  PALETURQUOISE        175, 238, 238;
  PALEVIOLETRED        219, 112, 147;
  PAPAYAWHIP           255, 239, 213;
  PEACHPUFF            255, 218, 185;
  PERU                 205, 133,  63;
  PINK                 255, 192, 203;
  PLUM                 221, 160, 221;
  POWDERBLUE           176, 224, 230;
  PURPLE               128,   0, 128;
  REBECCAPURPLE        102,  51, 153;
  RED                  255,   0,   0;
  ROSYBROWN            188, 143, 143;
  ROYALBLUE             65, 105, 225;
  SADDLEBROWN          139,  69,  19;
  SALMON               250, 128, 114;
  SANDYBROWN           244, 164,  96;
  SEAGREEN              46, 139,  87;
  SEASHELL             255, 245, 238;
  SIENNA               160,  82,  45;
  SILVER               192, 192, 192;
  SKYBLUE              135, 206, 235;
  SLATEBLUE            106,  90, 205;
  SLATEGRAY            112, 128, 144;
  SLATEGREY            112, 128, 144;
  SNOW                 255, 250, 250;
  SPRINGGREEN            0, 255, 127;
  STEELBLUE             70, 130, 180;
  TAN                  210, 180, 140;
  TEAL                   0, 128, 128;
  THISTLE              216, 191, 216;
  TOMATO               255,  99,  71;
  TRANSPARENT            0,   0,   0 / 0;
  TURQUOISE             64, 224, 208;
  VIOLET               238, 130, 238;
  WHEAT                245, 222, 179;
  WHITE                255, 255, 255;
  WHITESMOKE           245, 245, 245;
  YELLOW               255, 255,   0;
  YELLOWGREEN          154, 205,  50;
}
