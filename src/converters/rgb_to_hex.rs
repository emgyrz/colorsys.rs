#[cfg(not(feature = "std"))]
use alloc::string::String;

use crate::Rgb;
use crate::common::f64_round;
use crate::consts::RGB_UNIT_MAX;

fn to_hex(n: f64) -> String {
  let s = format!("{:x}", f64_round(n) as u32);
  if s.len() == 1 { String::from("0") + &s } else { s }
}

pub fn rgb_to_hex(rgb: &Rgb) -> String {
  let Rgb { r, g, b, .. } = *rgb;

  format!("#{}{}{}", to_hex(r), to_hex(g), to_hex(b))
}

pub fn rgb_to_hexa(rgb: &Rgb) -> String {
  let Rgb { r, g, b, a } = *rgb;

  format!(
    "#{}{}{}{}",
    to_hex(r),
    to_hex(g),
    to_hex(b),
    to_hex(a * RGB_UNIT_MAX)
  )
}
