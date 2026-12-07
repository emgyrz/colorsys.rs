//! Builds a palette from one color and prints it as swatches, made in two
//! ways side by side: in the perceptual Oklch and Oklab, and in HSL and sRGB.
//! The colors of the first column keep how light they look.
//!
//! ```sh
//! cargo run --example palette
//! cargo run --example palette -- "#3b82f6"
//! cargo run --example palette -- "hsl(160, 70%, 40%)"
//! cargo run --example palette -- rebeccapurple
//! ```
//!
//! Needs a terminal with 24-bit color. Alpha is ignored.

use colorsys::{Oklab, Oklch, Rgb};

const WHITE: Rgb = Rgb::from_hex_const("#fff");
const BLACK: Rgb = Rgb::from_hex_const("#000");

fn swatch(color: Rgb) -> String {
  let [r, g, b] = color.to_u8();
  format!("\x1b[48;2;{r};{g};{b}m      \x1b[0m {}", color.to_hex_string())
}

fn row(label: &str, hsl: Rgb, oklch: impl Into<Rgb>) {
  println!("{label:<14} {}   {}", swatch(oklch.into()), swatch(hsl));
}

fn main() {
  let input = std::env::args().nth(1).unwrap_or_else(|| "#ff8000".into());
  let base = match input.parse::<Rgb>() {
    Ok(color) => color,
    Err(err) => {
      eprintln!("cannot parse {input:?}: {err}");
      std::process::exit(1);
    }
  };
  let ok = Oklch::from(base);

  println!("{:<14} {:<17}HSL, sRGB", "", "Oklch, Oklab");

  println!("\nShades and tints");
  for step in [3, 2, 1, 0, -1, -2, -3] {
    let label =
      if step == 0 { "base".into() } else { format!("lighten {step:+}") };
    let step = f64::from(step);
    row(&label, base.lighten(step * 10.0), ok.lighten(step * 0.07));
  }

  println!("\nHarmonies");
  for (label, deg) in [
    ("base", 0.0),
    ("analogous", -30.0),
    ("analogous", 30.0),
    ("triad", 120.0),
    ("triad", 240.0),
    ("complement", 180.0),
  ] {
    row(label, base.rotate_hue(deg), ok.rotate_hue(deg));
  }

  println!("\nGradient to the complement");
  let (from, to) = (Oklab::from(ok), Oklab::from(ok.rotate_hue(180.0)));
  let complement = base.rotate_hue(180.0);
  for i in 0..=6 {
    let t = f64::from(i) / 6.0;
    row(&format!("mix {t:.2}"), base.mix(complement, t), from.mix(to, t));
  }

  println!("\nMuted");
  for step in [1.0, 2.0, 3.0] {
    let label = format!("muted {step}");
    row(&label, base.saturate(-20.0 * step), ok.saturate(-0.04 * step));
  }
  row("grayscale", base.grayscale(), ok.grayscale());

  println!("\nText on base");
  let text = if base.is_light() { BLACK } else { WHITE };
  let ([r, g, b], [tr, tg, tb]) = (base.to_u8(), text.to_u8());
  println!(
    "\x1b[48;2;{r};{g};{b}m\x1b[38;2;{tr};{tg};{tb}m  Readable text  \x1b[0m {} on {}, contrast {:.1}",
    text.to_hex_string(),
    base.to_hex_string(),
    text.contrast_ratio(&base),
  );
}
