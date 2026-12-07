use super::{CONSTANTS, TABLE, find};
use crate::Rgb;
use crate::named;

#[test]
fn table_is_sorted_uppercase_and_complete() {
  // 148 named colors of CSS Color 4 and `transparent`
  assert_eq!(TABLE.len(), 149);
  for pair in TABLE.windows(2) {
    assert!(pair[0].0 < pair[1].0, "{} >= {}", pair[0].0, pair[1].0);
  }
  for (name, _) in TABLE {
    assert!(name.bytes().all(|b| b.is_ascii_uppercase()), "{name}");
  }
}

#[test]
fn no_name_looks_like_hex() {
  // `parse` tries hex first: a name of hex digits only would never be found
  for (name, _) in TABLE {
    assert!(!name.bytes().all(|b| b.is_ascii_hexdigit()), "{name}");
  }
}

#[test]
fn every_entry_is_found_and_equals_its_constant() {
  assert_eq!(TABLE.len(), CONSTANTS.len());
  for (&(name, _), &constant) in TABLE.iter().zip(CONSTANTS) {
    assert_eq!(find(name), Some(constant), "{name}");
    assert_eq!(find(&name.to_ascii_lowercase()), Some(constant), "{name}");
  }
}

#[test]
fn reference_values() {
  for (color, hex) in [
    (named::ALICEBLUE, "#f0f8ff"),
    (named::BLACK, "#000000"),
    (named::GRAY, "#808080"),
    (named::GREEN, "#008000"),
    (named::LIME, "#00ff00"),
    (named::MAROON, "#800000"),
    (named::PURPLE, "#800080"),
    (named::REBECCAPURPLE, "#663399"),
    (named::WHITE, "#ffffff"),
    (named::YELLOWGREEN, "#9acd32"),
  ] {
    assert_eq!(color.to_hex_string(), hex);
    assert_eq!(color.alpha(), 1.0);
  }
  assert_eq!(named::TRANSPARENT.to_u8_alpha(), [0, 0, 0, 0]);
}

#[test]
fn synonyms() {
  assert_eq!(named::GRAY, named::GREY);
  assert_eq!(named::DARKSLATEGRAY, named::DARKSLATEGREY);
  assert_eq!(named::AQUA, named::CYAN);
  assert_eq!(named::FUCHSIA, named::MAGENTA);
}

#[test]
fn not_found() {
  for s in [
    "",
    "orange1",
    "rebecca purple",
    " red",
    "red ",
    "currentcolor",
    "canvas",
    "zzz",
    "ŕed",
    "a",
  ] {
    assert_eq!(find(s), None, "{s:?}");
  }
  assert_eq!(find("ReD"), Some(Rgb::from([255, 0, 0])));
}
