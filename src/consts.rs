pub const RGB_UNIT_MAX: f64 = 255.0;
pub const HUE_MAX: f64 = 360.0;
pub const PERCENT_MAX: f64 = 100.0;
pub const RATIO_MAX: f64 = 1.0;
pub const ALL_MIN: f64 = 0.0;

// Weights of red, green and blue in luma by ITU-R recommendations. Those of
// BT.709 are also the weights of relative luminance in sRGB and WCAG.

/// BT.601 (SDTV).
pub const REC601_FACTORS: [f64; 3] = [0.299, 0.587, 0.114];
/// BT.709 (HDTV), sRGB.
pub const REC709_FACTORS: [f64; 3] = [0.2126, 0.7152, 0.0722];
/// BT.2100 (UHDTV, HDR).
pub const REC2100_FACTORS: [f64; 3] = [0.2627, 0.6780, 0.0593];

// The transfer function of sRGB: RGB `0.0..=1.0` to linear light and back.

/// Below this RGB value the function is linear.
#[cfg(any(feature = "std", feature = "libm"))]
pub const SRGB_LINEAR_MAX: f64 = 0.04045;
/// `SRGB_LINEAR_MAX` in linear light.
#[cfg(any(feature = "std", feature = "libm"))]
pub const SRGB_LINEAR_MAX_LINEAR: f64 = 0.0031308;
/// Slope of the linear part.
#[cfg(any(feature = "std", feature = "libm"))]
pub const SRGB_SLOPE: f64 = 12.92;
/// Offset of the power part.
#[cfg(any(feature = "std", feature = "libm"))]
pub const SRGB_OFFSET: f64 = 0.055;
/// Exponent of the power part.
#[cfg(any(feature = "std", feature = "libm"))]
pub const SRGB_GAMMA: f64 = 2.4;

/// Added to both luminances in the contrast ratio of WCAG, for the light
/// reflected by the screen.
#[cfg(any(feature = "std", feature = "libm"))]
pub const WCAG_FLARE: f64 = 0.05;
