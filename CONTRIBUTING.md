# Contributing

Bug reports, ideas and pull requests are welcome. For a bigger change, open
an issue first to agree on the API.

## Checks

CI runs the checks listed in
[`.github/workflows/tests.yml`](.github/workflows/tests.yml): formatting,
tests and clippy with different features, docs, a build for a target
without `std` and the minimum Rust version. The quick ones to run before a
pull request:

```sh
cargo fmt --check
cargo test --all-features
cargo clippy --all-targets --all-features -- -D warnings
```

README.md is tested too: its Rust examples run as doctests, and the colors
of its images are checked by `tests/readme_images.rs`. After changing those
colors, rewrite the images with
`UPDATE_README_IMAGES=1 cargo test --test readme_images`.

## Rules of the crate

- **No required dependencies.** Optional ones go behind a Cargo feature.
- **Works without `std`.** Only `core` and `alloc`. Float functions that
  `core` lacks (`powf`, `cbrt`, ...) come from `src/common/mod.rs`: from
  `std`, or from the optional `libm` without it. Code that needs them is
  built only with `std` or `libm`. CI builds for a target that has no `std`.
- **Minimum Rust version is 1.85.** It is `rust-version` in Cargo.toml and the
  `msrv` job in CI; change both together.
- **Values never fail.** A unit out of range is brought into range as its
  type documents: clamped, hue wraps around, `NaN` becomes `0.0`. Only
  strings return errors.
- **No `unsafe`.** The crate forbids it (`#![forbid(unsafe_code)]`).
- **Public items are documented**, methods with an example: examples are
  doctests and keep the docs true.
- **Changes go to CHANGELOG.md**, under `Unreleased`.

Formatting is set by `rustfmt.toml`: 2 spaces, lines up to 80 characters.
