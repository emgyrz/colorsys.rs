# Changelog

## 0.8.0

### Behavior changes
- Alpha is now clamped to `0.0..=1.0` everywhere (`set_alpha`, `Rgb::new`,
  `Hsl::new`, parsing). Previously the first value set could be out of range.
- `"rgba(...)"` strings with alpha greater than `1` are rejected by `FromStr`.
- `Rgb::grayscale` with `Luminance`, `Rec709` and `Rec2100` now produces gray:
  all channels are set to the weighted luma. Previously each channel was only
  scaled by its own factor.
- `Hsl::invert` also mirrors lightness (`100 - l`), so it gives the same color
  as `Rgb::invert`.
- Hue wraps around instead of being clamped: `set_hue(-10.0)` gives `350.0`,
  `Hsl::from((400.0, 50.0, 50.0))` has hue `40.0`. Parsing accepts any finite
  hue angle as CSS does: `"hsl(-90, 50%, 50%)"` gives hue `270.0`.
- `NaN` color units become `0.0`; infinite hue becomes `0.0`.
- Hex strings may contain `#` only as the first character (`"f#f#f"` is now
  an error).

### Fixed
- `adjust_hue` with a huge or infinite value no longer hangs.
- Pure black converted to `Cmyk` gives `[0, 0, 0, 100]` instead of `NaN`.

### Added
- `SaturationInSpace::Hsv` is implemented (it used to panic).
- `Debug` and `PartialEq` for `HslRatio`; `Debug`, `Clone`, `Copy`, `PartialEq`
  for `SaturationInSpace` and `GrayScaleMethod`; `PartialEq`, `Eq`, `Hash` for
  `Ansi256`.

### Other
- Minimum supported Rust version is 1.88 (`rust-version` in `Cargo.toml`).
