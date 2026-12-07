//! The images of README.md are made by the crate itself. This test builds
//! them again and checks that the files in `assets/readme` and the hex
//! values in README.md are up to date.
//!
//! To rewrite the files: `UPDATE_README_IMAGES=1 cargo test --test readme_images`.
//! The images use Oklab and Oklch, so the test needs float math.
#![cfg(any(feature = "std", feature = "libm"))]

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use colorsys::{Oklab, Oklch, Rgb};

const DIR: &str = "assets/readme";

/// The colors of the "Transformations" table of README.md: the code shown
/// there and the color it gives.
fn showcase() -> Vec<(&'static str, Rgb)> {
  let accent: Rgb = "#ff8000".parse().unwrap();
  vec![
    ("accent", accent),
    ("accent.lighten(20.0)", accent.lighten(20.0)),
    ("accent.lighten(-20.0)", accent.lighten(-20.0)),
    ("accent.saturate(-50.0)", accent.saturate(-50.0)),
    ("accent.rotate_hue(120.0)", accent.rotate_hue(120.0)),
    ("accent.grayscale()", accent.grayscale()),
    ("accent.invert()", accent.invert()),
    (
      "accent.rotate_hue(180.0).lighten(30.0).saturate(-40.0)",
      accent.rotate_hue(180.0).lighten(30.0).saturate(-40.0),
    ),
  ]
}

/// A strip of `colors`, one cell each, 720 pixels wide.
fn strip(colors: &[Rgb]) -> String {
  const WIDTH: usize = 720;
  const HEIGHT: usize = 24;
  let cell = WIDTH / colors.len();
  let width = cell * colors.len();
  let mut svg = format!(
    "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{HEIGHT}\" \
     viewBox=\"0 0 {width} {HEIGHT}\">\n\
     <clipPath id=\"r\"><rect width=\"{width}\" height=\"{HEIGHT}\" rx=\"6\"/></clipPath>\n\
     <g clip-path=\"url(#r)\" shape-rendering=\"crispEdges\">\n"
  );
  for (i, color) in colors.iter().enumerate() {
    let color = color.to_hex_string();
    let x = i * cell;
    svg += &format!(
      "<rect x=\"{x}\" width=\"{cell}\" height=\"{HEIGHT}\" fill=\"{color}\"/>\n"
    );
  }
  svg += "</g>\n</svg>\n";
  svg
}

/// The strip under the title: `orange.rotate_hue(deg)` in steps of 5 degrees.
fn hue_strip() -> String {
  let orange: Rgb = "#ff8000".parse().unwrap();
  let colors: Vec<Rgb> =
    (0..72).map(|i| orange.rotate_hue(f64::from(i) * 5.0)).collect();
  strip(&colors)
}

/// The same in Oklch: lightness stays even.
fn hue_oklch_strip() -> String {
  let orange = Oklch::from(Rgb::from([255, 128, 0]));
  let colors: Vec<Rgb> =
    (0..72).map(|i| Rgb::from(orange.rotate_hue(f64::from(i) * 5.0))).collect();
  strip(&colors)
}

/// Red to green with `mix`, in sRGB or in Oklab.
fn gradient(oklab: bool) -> String {
  let red = Rgb::from([255, 0, 0]);
  let green = Rgb::from([0, 255, 0]);
  let colors: Vec<Rgb> = (0..36)
    .map(|i| {
      let t = f64::from(i) / 35.0;
      if oklab {
        Rgb::from(Oklab::from(red).mix(Oklab::from(green), t))
      } else {
        red.mix(green, t)
      }
    })
    .collect();
  strip(&colors)
}

/// A square of one color. The thin gray border keeps white visible on a
/// light page and black on a dark one.
fn swatch(hex: &str) -> String {
  format!(
    "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"32\" height=\"32\" viewBox=\"0 0 32 32\">\n\
     <rect x=\"0.5\" y=\"0.5\" width=\"31\" height=\"31\" rx=\"6\" fill=\"{hex}\" \
     stroke=\"#808080\" stroke-opacity=\"0.4\"/>\n\
     </svg>\n"
  )
}

fn images() -> BTreeMap<String, String> {
  let mut files = BTreeMap::new();
  files.insert("hue.svg".to_string(), hue_strip());
  files.insert("hue-oklch.svg".to_string(), hue_oklch_strip());
  files.insert("mix-srgb.svg".to_string(), gradient(false));
  files.insert("mix-oklab.svg".to_string(), gradient(true));
  for (_, color) in showcase() {
    let hex = color.to_hex_string();
    files.insert(format!("swatch-{}.svg", &hex[1..]), swatch(&hex));
  }
  files
}

#[test]
fn readme_images_are_up_to_date() {
  let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(DIR);
  let files = images();

  if std::env::var_os("UPDATE_README_IMAGES").is_some() {
    if dir.exists() {
      fs::remove_dir_all(&dir).unwrap();
    }
    fs::create_dir_all(&dir).unwrap();
    for (name, svg) in &files {
      fs::write(dir.join(name), svg).unwrap();
    }
  }

  let mut on_disk: Vec<String> = fs::read_dir(&dir)
    .unwrap_or_else(|_| panic!("no {DIR}: run with UPDATE_README_IMAGES=1"))
    .map(|e| e.unwrap().file_name().into_string().unwrap())
    .collect();
  on_disk.sort();
  let expected: Vec<String> = files.keys().cloned().collect();
  assert_eq!(
    on_disk, expected,
    "files in {DIR} differ: run with UPDATE_README_IMAGES=1"
  );

  for (name, svg) in &files {
    let actual = fs::read_to_string(dir.join(name)).unwrap();
    assert_eq!(
      &actual, svg,
      "{DIR}/{name} is outdated: run with UPDATE_README_IMAGES=1"
    );
  }
}

#[test]
fn readme_shows_the_computed_colors() {
  let readme =
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("README.md"))
      .unwrap();
  for (code, color) in showcase() {
    let hex = color.to_hex_string();
    let row = format!("swatch-{}.svg) | `{code}` | `{hex}` |", &hex[1..]);
    assert!(readme.contains(&row), "README.md has no row:\n{row}");
  }
}
