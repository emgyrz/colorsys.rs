//! A terminal theme defined as `const` colors.
//! Prints each color in 24-bit and in the closest of the 256 ANSI colors.
//!
//! ```sh
//! cargo run --example terminal
//! ```

use colorsys::{Ansi256, Rgb};

const ACCENT: Rgb = Rgb::new(255.0, 128.0, 0.0);
const OK: Rgb = Rgb::new(46.0, 204.0, 113.0);
const ERROR: Rgb = Rgb::new(231.0, 76.0, 60.0);

fn truecolor(color: Rgb, text: &str) -> String {
  let [r, g, b] = color.to_u8();
  format!("\x1b[38;2;{r};{g};{b}m{text}\x1b[0m")
}

fn main() {
  println!("{:<10} {:<12} {:<12} code", "", "24-bit", "256 colors");
  for (name, color) in [
    ("accent", ACCENT),
    ("dimmed", ACCENT.saturate(-60.0).lighten(-10.0)),
    ("ok", OK),
    ("error", ERROR),
    ("muted", ERROR.grayscale()),
  ] {
    let code = Ansi256::from(color).0;
    println!(
      "{name:<10} {} \x1b[38;5;{code}m{:<12}\x1b[0m {code}",
      truecolor(color, &format!("{:<12}", color.to_hex_string())),
      "████████",
    );
  }
}
