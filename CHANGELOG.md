# Changelog

## 1.2.0 (2026-12-07)

### Added
- `Oklab` and `Oklch`: perceptual color models, with conversions to and
  from `Rgb`, `oklab()` / `oklch()` strings and transformations in Oklch.
  `"oklch(..)".parse::<Rgb>()` reads these strings too. New errors
  `ParseError::InvalidOklab`, `InvalidOklch`.
- `parse` reads the CSS Color 4 syntax of `rgb()` and `hsl()`:
  `rgb(255 128 0 / 50%)`, percentages, hue units (`0.5turn`), `none`.
- `Rgb` parses `hsl()` and CSS named colors too; the `named` module has them
  as constants (`named::REBECCAPURPLE`).
- `mix` for `Rgb`, `Hsl`, `Oklab` and `Oklch`, like CSS `color-mix()`.
- `distance` for `Rgb`, `Oklab` and `Oklch`: how different two colors look
  (ΔEOK of CSS Color 4).
- `Rgb::luminance` and `Rgb::contrast_ratio` of WCAG, `Rgb::is_light`: black
  text on the color has a higher contrast than white.
- `Rgb::to_linear` and `Rgb::from_linear`: linear light.
- `Rgb::from_hex_const`: hex in a `const`, a string that is not hex is a
  compile error.
- `Cmyk` from `[f64; 5]`, with alpha.
- `libm` feature: everything above that needs float math (Oklab, Oklch,
  luminance, contrast, linear light, `Rgb::distance`) works without `std`
  with it.

### Changed
- Performance improvements.
- `Hsl::to_css_string` writes a hue that rounds to `360` as `0`.

### Fixed
- `Rgb::grayscale_with` with `Rec709` and `Rec2100` keeps a gray as it is:
  white became `254.99999999999997` and `255.00000000000003`, out of range.

## 1.1.1 (2026-12-05)

### Changed
- Minimum supported Rust version is 1.85 instead of 1.88: the crate never
  needed more.

## 1.1.0 (2026-12-04)

### Added
- `Rgb::from_hex`: parses hex only (`#rgb`, `#rgba`, `#rrggbb`, `#rrggbbaa`),
  any other string is `ParseError::InvalidHex`. `parse` reads `rgb()` too.

## 1.0.0 (2026-12-04)

### Breaking changes

Creating and converting colors:
- `new` takes no alpha: `Rgb::new(r, g, b, None)` is `Rgb::new(r, g, b)`,
  `Some(a)` is `Rgb::new(r, g, b).with_alpha(a)`. Likewise `Hsl`, `Cmyk`.
- `Rgb::from_hex_str` is removed: `"#ff8000".parse::<Rgb>()` accepts hex
  (`#` optional, surrounding whitespace ignored) as well as `rgb()` / `rgba()`.
- Only arrays convert into colors: `Rgb` from `[u8; 3]`, `[u8; 4]`,
  `[f64; 3]`, `[f64; 4]`; `Hsl` from `[f64; 3]`, `[f64; 4]`; `Cmyk` from
  `[f64; 4]`. Tuples, other number types, slices and `&mut` are removed.
  Colors no longer convert into tuples and arrays: use `to_u8()`,
  `to_u8_alpha()`, `to_array()`, `to_array_alpha()`. `ColorTuple` and
  `ColorTupleA` are removed.
- `RgbRatio`, `HslRatio`, `CmykRatio` and `ratio_converters` are removed: use
  `from_ratio`, `from_ratio_alpha`, `to_ratio`, `to_ratio_alpha`. A hue ratio
  wraps around (`1.25` is `90°`).
- `Cmyk::as_rgb` and `Ansi256::as_rgb` are removed: use `Rgb::from(..)`.
- `Ansi256` is a newtype, `Ansi256(154)`, `ansi.0`: `new`, `code` and
  `set_code` are removed.

Traits replaced by methods, nothing to import:
- `ColorTransform` and `prelude` are removed. Transformations are methods of
  `Rgb`, `Hsl` and `Cmyk` that return a new color:
  `rgb = rgb.lighten(10.0).rotate_hue(30.0)`. Renamed: `adjust_hue` is
  `rotate_hue`, `saturate(SaturationInSpace::Hsl(x))` is `saturate(x)`,
  `grayscale_simple()` is `grayscale()`, `Rgb::grayscale(method)` is
  `grayscale_with(method)`.
- `ColorAlpha` is removed: `alpha()`, `set_alpha()`, `opacify()` are methods.
  `opacify` returns a new color too; `set_*` still change the color in place,
  the new `with_*` return a new one.
- `ApproxEq` and `DEFAULT_APPROX_EQ_PRECISION` are removed: `approx_eq()` and
  `approx_eq_eps()` (was `approx_eq_clarify`) compare colors of the same
  model, convert first: `rgb.approx_eq(&Rgb::from(hsl))`.
- `Add`, `Sub`, `AddAssign`, `SubAssign` are removed: they clamped each unit
  and took alpha from the left operand only. Use transformations or `set_*`.
- `iter()`, `IntoIterator`, `ColorUnitsIter` and `AsRef<Self>` are removed:
  use `to_array()`; colors are `Copy`.
- Deprecated `get_*` getters are removed: use `red()`, `hue()`, `alpha()`, etc.

Other:
- `ParseError` is a `#[non_exhaustive]` enum (`UnknownFormat`, `InvalidHex`,
  `InvalidRgb`, `InvalidHsl`) instead of a struct with `message`: use
  `err.to_string()`. It is not serializable and implements `Error` without
  `std` too.
- `GrayScaleMethod::Luminance` is `Rec601`, `AverageProminent` is
  `HslLightness`, in serde too. `GrayScaleMethod` is `#[non_exhaustive]`.
- `SaturationInSpace` is removed, and HSV saturation with it: CSS has no HSV.
- New serde format: `{"r": 1.0, "g": 2.0, "b": 3.0, "a": 1.0}`, likewise
  `Hsl` and `Cmyk`; `a` is optional. Old data cannot be read. Values out of
  range are clamped on input.
- `Debug` shows the fields: `Rgb { r: 1.0, g: 2.0, b: 3.0, a: 1.0 }`.

### Behavior changes
- `to_u8()` rounds instead of truncating, as hex and CSS strings do: `12.7`
  is `13`.
- `rgb()` / `hsl()` parsing is strict about spaces and `%`: `"rgb(1 0,2,3)"`
  and `"hsl(120%,50%,50%)"` are errors. Numbers out of range are clamped
  instead of being errors; `inf` and `NaN` are still errors.
- `Ansi256::from(&Rgb)` picks the nearest of the color cube and the grayscale
  ramp: `[128,128,128]` is `244` instead of `102`. Every code `16..=255`
  converts to `Rgb` and back to itself.

### Fixed
- `Ansi256::from(&Rgb)`: channels `48..=74` map to `95` instead of `0`.
- `"rgb(nan,...)"` is an error instead of `0`.
- No `-0` in CSS strings; a tiny negative hue is `0`, not `360`.
- `Hsl::approx_eq` compares hue as an angle: `359.9999999999` and `0` match
  (a near-red color from `Rgb` gets such a hue).
- `approx_eq` treats a color without alpha as opaque; `approx_eq_eps` with
  precision `0.0` is `true` for equal colors.

### Added
- `Copy` for `Rgb`, `Hsl`, `Cmyk`.
- `with_*` for every unit (`with_red`, `with_hue`, `with_key`, `with_alpha`,
  etc.): the same color with one unit changed, for chains like
  `rgb.with_red(0.0).lighten(10.0)`.
- `to_u8()`, `to_u8_alpha()`, `to_array()`, `to_array_alpha()`.
- `Rgb` from `[u8; 4]`: alpha `0..=255` as in `#rrggbbaa`, the same as
  `to_u8_alpha()` gives.
- `From` between every pair of `Rgb`, `Hsl`, `Cmyk` and `Ansi256`.
- `Display` for `Rgb`, `Hsl`, `Cmyk`, same as `to_css_string()`;
  `Cmyk::to_css_string()` gives `device-cmyk(10% 20% 30% 40%)`.
- The `serde` feature works without `std`.
- `const fn` constructors, getters, setters, `with_*`, `opacify`, `to_array*`,
  `to_u8*`, `Rgb::invert` and the transformations of `Hsl`, so colors can be
  constants: `const OVERLAY: Rgb = Rgb::new(0.0, 0.0, 0.0).with_alpha(0.5);`.
- `#[must_use]` on constructors, getters, conversions and transformations.

### Other
- `Rgb` and `Hsl` take 32 bytes instead of 88; conversions and
  transformations are 1.5–2.8x faster.
- Every public item is documented.

## 0.8.0

### Behavior changes
- Alpha is clamped to `0.0..=1.0` everywhere; `rgba()` with alpha over `1` is
  an error.
- Hue wraps around instead of being clamped, in parsing too:
  `"hsl(-90, 50%, 50%)"` has hue `270`.
- `NaN` units and infinite hue become `0.0`.
- `Rgb::grayscale` with `Luminance`, `Rec709`, `Rec2100` gives gray: each
  channel used to be scaled by its own factor.
- `Hsl::invert` mirrors lightness too, so it matches `Rgb::invert`.
- `#` is accepted only at the start of a hex string.

### Fixed
- `adjust_hue` with a huge or infinite value no longer hangs.
- Black converted to `Cmyk` is `[0, 0, 0, 100]` instead of `NaN`.

### Added
- `SaturationInSpace::Hsv` (it used to panic).
- `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Hash` where missing on
  `HslRatio`, `SaturationInSpace`, `GrayScaleMethod`, `Ansi256`.

### Other
- Minimum supported Rust version is 1.88.
