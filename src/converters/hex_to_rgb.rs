/// `[r, g, b, a]` of `#rgb`, `#rgba`, `#rrggbb` or `#rrggbbaa`; `#` is
/// optional, case is ignored, alpha is `255` if not given. `None` for
/// anything else, whitespace included. `const`, for
/// [`Rgb::from_hex_const`](crate::Rgb::from_hex_const).
pub(crate) const fn hex_to_rgba(s: &str) -> Option<[u8; 4]> {
  let digits = match s.as_bytes() {
    [b'#', rest @ ..] => rest,
    all => all,
  };
  // `#f80` is `#ff8800`: one digit per unit, written twice
  let short = match digits.len() {
    3 | 4 => true,
    6 | 8 => false,
    _ => return None,
  };
  let mut rgba = [u8::MAX; 4];
  let mut i = 0;
  let mut unit = 0;
  while i < digits.len() {
    let (hi, lo) =
      if short { (digits[i], digits[i]) } else { (digits[i], digits[i + 1]) };
    let (Some(hi), Some(lo)) = (nibble(hi), nibble(lo)) else {
      return None;
    };
    rgba[unit] = hi << 4 | lo;
    unit += 1;
    i += if short { 1 } else { 2 };
  }
  Some(rgba)
}

/// Value of an ASCII hex digit.
const fn nibble(digit: u8) -> Option<u8> {
  match digit {
    b'0'..=b'9' => Some(digit - b'0'),
    b'a'..=b'f' => Some(digit - b'a' + 10),
    b'A'..=b'F' => Some(digit - b'A' + 10),
    _ => None,
  }
}

#[cfg(test)]
mod test {
  use super::hex_to_rgba;

  #[test]
  fn valid() {
    for (s, rgba) in [
      ("000", [0, 0, 0, 255]),
      ("0000", [0, 0, 0, 0]),
      ("#000", [0, 0, 0, 255]),
      ("#000000", [0, 0, 0, 255]),
      ("fFf", [255, 255, 255, 255]),
      ("#ffFfff", [255, 255, 255, 255]),
      ("#777", [119, 119, 119, 255]),
      ("F7b3aA", [247, 179, 170, 255]),
      ("0003", [0, 0, 0, 0x33]),
      ("#1473", [0x11, 0x44, 0x77, 0x33]),
      ("#11447733", [0x11, 0x44, 0x77, 0x33]),
      ("#0000f221", [0, 0, 242, 0x21]),
      ("#3E8ED0ab", [62, 142, 208, 0xab]),
    ] {
      assert_eq!(hex_to_rgba(s), Some(rgba), "{s}");
    }
  }

  #[test]
  fn invalid() {
    for s in [
      "#000000a", "тест", "#00", "ffccfg", "ffccf", "", "Magenta", "f#f#f",
      "##fff", "fff#", "#", " fff", "ff ff", "+fff", "fff\n",
    ] {
      assert_eq!(hex_to_rgba(s), None, "{s:?}");
    }
  }
}
