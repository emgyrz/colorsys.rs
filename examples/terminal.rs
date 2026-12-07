//! A terminal theme defined as `const` colors. Prints each color on the
//! background in 24-bit and in the closest of the 256 ANSI colors (codes
//! `16..=255`), with its contrast to the background.
//!
//! ```sh
//! cargo run --example terminal
//! ```

use colorsys::{Ansi256, Rgb};

const BG: Rgb = Rgb::from_hex_const("#1e1e2e");
const FG: Rgb = Rgb::from_hex_const("#cdd6f4");
const ACCENT: Rgb = Rgb::from_hex_const("#ff8000");
const OK: Rgb = Rgb::from_hex_const("#2ecc71");
const ERROR: Rgb = Rgb::from_hex_const("#e74c3c");

/// WCAG AA for normal text.
const MIN_CONTRAST: f64 = 4.5;

fn truecolor(color: Rgb, text: &str) -> String {
  let [r, g, b] = color.to_u8();
  let [br, bg, bb] = BG.to_u8();
  format!("\x1b[48;2;{br};{bg};{bb}m\x1b[38;2;{r};{g};{b}m{text}\x1b[0m")
}

fn ansi(code: u8, text: &str) -> String {
  let bg = Ansi256::from(BG).0;
  format!("\x1b[48;5;{bg}m\x1b[38;5;{code}m{text}\x1b[0m")
}

fn main() {
  println!(
    "{:<10} {:<10} {:<10} {:<5} contrast",
    "", "24-bit", "256 colors", "code"
  );
  for (name, color) in [
    ("text", FG),
    ("accent", ACCENT),
    ("dimmed", ACCENT.saturate(-60.0).lighten(-10.0)),
    ("ok", OK),
    ("error", ERROR),
    ("disabled", FG.grayscale().lighten(-40.0)),
  ] {
    let code = Ansi256::from(color).0;
    let contrast = color.contrast_ratio(&BG);
    let verdict = if contrast >= MIN_CONTRAST { "ok" } else { "too low" };
    println!(
      "{name:<10} {} {} {code:<5} {contrast:>4.1} {verdict}",
      truecolor(color, &format!("{:<10}", color.to_hex_string())),
      ansi(code, "  Sample  "),
    );
  }
}
