#![macro_use]

/// Deserializes `$name` through `$raw` (same fields, alpha optional) and
/// `new`, so out-of-range values are brought into range.
macro_rules! serde_def {
  ($name: ident, $raw: ident, $len: literal, [$($field: ident),+]) => {
    #[cfg(feature = "serde")]
    #[derive(serde::Deserialize)]
    struct $raw {
      $($field: f64,)+
      #[serde(default = "crate::common::opaque")]
      a: f64,
    }

    #[cfg(feature = "serde")]
    impl From<$raw> for $name {
      #[inline]
      fn from(raw: $raw) -> Self {
        $name::new($(raw.$field),+).with_alpha(raw.a)
      }
    }
  };
}

/// Generates `from_ratio`, `from_ratio_alpha`, `to_ratio` and `to_ratio_alpha`:
/// units as values from `0.0` to `1.0` (the unit divided by `$max`).
/// `$len_a` is `$len + 1` (units and alpha).
macro_rules! ratio_def {
  ($name: ident, $len: literal, $len_a: literal, [$($max: expr),+], $example: literal) => {
    impl $name {
      #[doc = concat!(
        "Creates an opaque color from units as ratios, from `0.0` to `1.0`.\n",
        "Values out of range are handled as in [`new`](Self::new).\n\n",
        "```\n", $example, "\n```"
      )]
      #[must_use]
      pub fn from_ratio(ratio: [f64; $len]) -> Self {
        Self::from_ratio_alpha_opt(ratio, 1.0)
      }

      /// Like [`from_ratio`](Self::from_ratio), the last value is alpha.
      #[must_use]
      pub fn from_ratio_alpha(ratio: [f64; $len_a]) -> Self {
        let mut units = [0.0; $len];
        units.copy_from_slice(&ratio[..$len]);
        Self::from_ratio_alpha_opt(units, ratio[$len])
      }

      /// Units as ratios, from `0.0` to `1.0`.
      #[must_use]
      pub fn to_ratio(&self) -> [f64; $len] {
        let mut ratio = self.to_array();
        for (r, m) in ratio.iter_mut().zip([$($max),+]) {
          *r /= m;
        }
        ratio
      }

      /// Like [`to_ratio`](Self::to_ratio), followed by alpha.
      #[must_use]
      pub fn to_ratio_alpha(&self) -> [f64; $len_a] {
        let mut ratio = [self.a; $len_a];
        ratio[..$len].copy_from_slice(&self.to_ratio());
        ratio
      }

      fn from_ratio_alpha_opt(ratio: [f64; $len], alpha: f64) -> Self {
        let mut units = ratio;
        for (u, m) in units.iter_mut().zip([$($max),+]) {
          *u *= m;
        }
        Self::from(units).with_alpha(alpha)
      }
    }
  };
}
