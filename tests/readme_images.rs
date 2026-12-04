//! The images of README.md are made by the crate itself. This test builds
//! them again and checks that the files in `assets/readme` and the hex
//! values in README.md are up to date.
//!
//! To rewrite the files: `UPDATE_README_IMAGES=1 cargo test --test readme_images`.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use colorsys::Rgb;

const DIR: &str = "assets/readme";

/// The colors of the "Transformations" table of README.md: the code shown
/// there and the color it gives.
fn showcase() -> Vec<(&'static str, Rgb)> {
  let orange: Rgb = "#ff8000".parse().unwrap();
  vec![
    ("orange", orange),
    ("orange.lighten(20.0)", orange.lighten(20.0)),
    ("orange.lighten(-20.0)", orange.lighten(-20.0)),
    ("orange.saturate(-50.0)", orange.saturate(-50.0)),
    ("orange.rotate_hue(120.0)", orange.rotate_hue(120.0)),
    ("orange.grayscale()", orange.grayscale()),
    ("orange.invert()", orange.invert()),
    (
      "orange.rotate_hue(180.0).lighten(30.0).saturate(-40.0)",
      orange.rotate_hue(180.0).lighten(30.0).saturate(-40.0),
    ),
  ]
}

/// The strip under the title: `orange.rotate_hue(deg)` in steps of 5 degrees.
fn hue_strip() -> String {
  const CELL: usize = 10;
  const COUNT: usize = 72;
  const HEIGHT: usize = 24;
  let orange: Rgb = "#ff8000".parse().unwrap();
  let width = CELL * COUNT;
  let mut svg = format!(
    "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{HEIGHT}\" \
     viewBox=\"0 0 {width} {HEIGHT}\">\n\
     <clipPath id=\"r\"><rect width=\"{width}\" height=\"{HEIGHT}\" rx=\"6\"/></clipPath>\n\
     <g clip-path=\"url(#r)\" shape-rendering=\"crispEdges\">\n"
  );
  for i in 0..COUNT {
    let color = orange.rotate_hue((i * 5) as f64).to_hex_string();
    let x = i * CELL;
    svg += &format!(
      "<rect x=\"{x}\" width=\"{CELL}\" height=\"{HEIGHT}\" fill=\"{color}\"/>\n"
    );
  }
  svg += "</g>\n</svg>\n";
  svg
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
