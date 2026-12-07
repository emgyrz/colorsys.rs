//! Colors for tests.

use crate::Rgb;

/// Colors of `Rgb` with every `step`-th value of each channel, from `0`.
/// Black and white are included when `step` divides `255` (`5`, `15`, ...).
pub(crate) fn rgb_grid(step: usize) -> impl Iterator<Item = Rgb> {
  let values = move || (0..=255u8).step_by(step);
  values().flat_map(move |r| {
    values().flat_map(move |g| values().map(move |b| Rgb::from([r, g, b])))
  })
}

#[test]
fn grid_has_black_white_and_colors_between() {
  assert_eq!(rgb_grid(15).count(), 18 * 18 * 18);
  assert_eq!(rgb_grid(15).next(), Some(Rgb::from([0, 0, 0])));
  assert_eq!(rgb_grid(15).last(), Some(Rgb::from([255, 255, 255])));
  assert!(rgb_grid(15).any(|c| c == Rgb::from([15, 240, 135])));
}
