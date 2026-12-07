#![macro_use]

/// Deserializes `$name` through `$raw` (same fields, alpha `$alpha` optional)
/// and `new`, so out-of-range values are brought into range.
macro_rules! serde_def {
  ($name: ident, $raw: ident, [$($field: ident),+], $alpha: ident) => {
    #[cfg(feature = "serde")]
    #[derive(serde::Deserialize)]
    struct $raw {
      $($field: f64,)+
      #[serde(default = "crate::common::opaque")]
      $alpha: f64,
    }

    #[cfg(feature = "serde")]
    impl From<$raw> for $name {
      #[inline]
      fn from(raw: $raw) -> Self {
        $name::new($(raw.$field),+).with_alpha(raw.$alpha)
      }
    }
  };
}

/// Generates `from_ratio`, `from_ratio_alpha`, `to_ratio` and `to_ratio_alpha`:
/// units as values from `0.0` to `1.0` (the unit divided by its maximum in `$max`).
macro_rules! ratio_def {
  ($name: ident, $len: literal, $max: expr, $example: literal) => {
    impl $name {
      const RATIO_MAX: [f64; $len] = $max;

      #[doc = concat!(
        "Creates an opaque color from units as ratios, from `0.0` to `1.0`.\n",
        "Values out of range are handled as in [`new`](Self::new).\n\n",
        "```\n", $example, "\n```"
      )]
      #[must_use]
      #[inline]
      pub fn from_ratio(ratio: [f64; $len]) -> Self {
        let units: [f64; $len] = core::array::from_fn(|i| ratio[i] * Self::RATIO_MAX[i]);
        Self::from(units)
      }

      /// Like [`from_ratio`](Self::from_ratio), the last value is alpha.
      #[must_use]
      #[inline]
      pub fn from_ratio_alpha(ratio: [f64; $len + 1]) -> Self {
        Self::from_ratio(core::array::from_fn(|i| ratio[i])).with_alpha(ratio[$len])
      }

      /// Units as ratios, from `0.0` to `1.0`.
      #[must_use]
      #[inline]
      pub fn to_ratio(&self) -> [f64; $len] {
        let units = self.to_array();
        core::array::from_fn(|i| units[i] / Self::RATIO_MAX[i])
      }

      /// Like [`to_ratio`](Self::to_ratio), followed by alpha.
      #[must_use]
      #[inline]
      pub fn to_ratio_alpha(&self) -> [f64; $len + 1] {
        let mut ratio = [self.a; $len + 1];
        ratio[..$len].copy_from_slice(&self.to_ratio());
        ratio
      }
    }
  };
}

/// Generates `alpha`, `set_alpha`, `with_alpha` and `opacify`; `$field`
/// holds alpha.
macro_rules! alpha_def {
  ($name: ident, $field: ident) => {
    impl $name {
      /// Alpha channel, from `0.0` (transparent) to `1.0` (opaque).
      #[inline]
      #[must_use]
      pub const fn alpha(&self) -> f64 {
        self.$field
      }

      #[doc = concat!(
        "Sets alpha. Values out of `0.0..=1.0` are clamped, `NaN` becomes `0.0`.\n",
        "```\n",
        "use colorsys::", stringify!($name), ";\n",
        "let mut c = ", stringify!($name), "::default();\n",
        "c.set_alpha(0.45);\n",
        "assert_eq!(c.alpha(), 0.45);\n",
        "c.set_alpha(123.0);\n",
        "assert_eq!(c.alpha(), 1.0);\n",
        "```"
      )]
      #[inline]
      pub const fn set_alpha(&mut self, a: f64) {
        self.$field = crate::normalize::normalize_ratio(a);
      }

      /// The same color with alpha `a`, clamped like in
      /// [`set_alpha`](Self::set_alpha).
      #[must_use]
      #[inline]
      pub const fn with_alpha(mut self, a: f64) -> Self {
        self.set_alpha(a);
        self
      }

      #[doc = concat!(
        "Adds `amt` to alpha (negative makes the color more transparent).\n",
        "The result is clamped like in [`set_alpha`](Self::set_alpha).\n",
        "```\n",
        "use colorsys::", stringify!($name), ";\n",
        "let c = ", stringify!($name), "::default().opacify(-0.3);\n",
        "assert!((c.alpha() - 0.7).abs() < 1e-12);\n",
        "```"
      )]
      #[must_use]
      #[inline]
      pub const fn opacify(self, amt: f64) -> Self {
        let a = self.$field + amt;
        self.with_alpha(a)
      }
    }
  };
}

/// Generates `to_array`, `to_array_alpha` and `From` for arrays of the units
/// (`$fields`, opaque) and of the units followed by alpha (`$alpha`).
/// `$units` names the units in the docs.
macro_rules! array_def {
  (
    $name: ident, $len: literal, [$($field: ident),+], $alpha: ident,
    $units: literal $(, $example: literal)?
  ) => {
    #[doc = concat!($units, "; opaque.")]
    impl From<[f64; $len]> for $name {
      #[inline]
      fn from([$($field),+]: [f64; $len]) -> Self {
        Self::new($($field),+)
      }
    }

    /// The last value is alpha.
    impl From<[f64; $len + 1]> for $name {
      #[inline]
      fn from([$($field,)+ $alpha]: [f64; $len + 1]) -> Self {
        Self::new($($field),+).with_alpha($alpha)
      }
    }

    impl $name {
      #[doc = concat!($units, "." $(, "\n```\n", $example, "\n```")?)]
      #[inline]
      #[must_use]
      pub const fn to_array(&self) -> [f64; $len] {
        [$(self.$field),+]
      }

      /// Like [`to_array`](Self::to_array), followed by alpha.
      #[inline]
      #[must_use]
      pub const fn to_array_alpha(&self) -> [f64; $len + 1] {
        [$(self.$field,)+ self.$alpha]
      }
    }
  };
}

/// `From<$from> for $to` by value, through `From<&$from> for $to`, which
/// holds the conversion and its docs.
macro_rules! from_owned {
  ($($from: ident => $to: ident),+ $(,)?) => {
    $(
      impl From<$from> for $to {
        #[inline]
        fn from(color: $from) -> Self {
          Self::from(&color)
        }
      }
    )+
  };
}
