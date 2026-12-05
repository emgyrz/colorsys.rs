//! Builds a palette from one color and prints it as swatches.
//!
//! ```sh
//! cargo run --example palette
//! cargo run --example palette -- "#3b82f6"
//! cargo run --example palette -- "hsl(160, 70%, 40%)"
//! ```
//!
//! Needs a terminal with 24-bit color. Alpha is ignored.

use colorsys::{Hsl, Rgb};

fn swatch(label: &str, color: Rgb) {
  let [r, g, b] = color.to_u8();
  println!(
    "\x1b[48;2;{r};{g};{b}m        \x1b[0m  {} {label}",
    color.to_hex_string()
  );
}

fn main() {
  let input = std::env::args().nth(1).unwrap_or_else(|| "#ff8000".into());
  let parsed =
    input.parse::<Rgb>().or_else(|_| input.parse::<Hsl>().map(Rgb::from));
  let base = match parsed {
    Ok(color) => color,
    Err(err) => {
      eprintln!("cannot parse {input:?}: {err}");
      std::process::exit(1);
    }
  };

  println!("Shades and tints");
  for amt in [30.0, 20.0, 10.0] {
    swatch(&format!("lighten({amt})"), base.lighten(amt));
  }
  swatch("base", base);
  for amt in [-10.0, -20.0, -30.0] {
    swatch(&format!("lighten({amt})"), base.lighten(amt));
  }

  println!("\nHarmonies");
  swatch("base", base);
  swatch("complement", base.rotate_hue(180.0));
  swatch("triad", base.rotate_hue(120.0));
  swatch("triad", base.rotate_hue(240.0));
  swatch("analogous", base.rotate_hue(-30.0));
  swatch("analogous", base.rotate_hue(30.0));

  println!("\nMuted");
  for amt in [-20.0, -40.0, -60.0] {
    swatch(&format!("saturate({amt})"), base.saturate(amt));
  }
  swatch("grayscale", base.grayscale());
}
