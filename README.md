[![github]](https://github.com/usagi/si-unit-prefix)&ensp;[![crates-io]](https://crates.io/crates/si-unit-prefix)&ensp;[![docs-rs]](https://docs.rs/si-unit-prefix)&ensp;[![ci]](https://github.com/usagi/si-unit-prefix/actions/workflows/ci.yml)

[github]: https://img.shields.io/badge/github-8da0cb?style=for-the-badge&labelColor=555555&logo=github
[crates-io]: https://img.shields.io/badge/crates.io-fc8d62?style=for-the-badge&labelColor=555555&logo=rust
[docs-rs]: https://img.shields.io/badge/docs.rs-66c2a5?style=for-the-badge&labelColor=555555&logo=docs.rs
[ci]: https://img.shields.io/github/actions/workflow/status/usagi/si-unit-prefix/ci.yml?style=for-the-badge&labelColor=555555&logo=githubactions&label=CI

# si-unit-prefix

Compact (`1`-byte `#[repr(i8)]`), pure `#![no_std]` Rust representation of all 24 official SI unit prefixes (`10^-30` `q` through `10^30` `Q`), with `const fn` conversions, unit-string splitting, engineering-notation auto-scaling, and optional `serde` support.

## Features

- **All 24 official SI prefixes** (including 2022 CGPM `Q`, `R`, `r`, `q`), stored as a 1-byte `#[repr(i8)]` enum whose discriminant equals the base-10 exponent (`-30..=30`), plus full English alias constants (`SiUnitPrefix::GIGA`, `MICRO`, `QUETTA`, etc.).
- **Pure `#![no_std]` (`core`-only) & `#![forbid(unsafe_code)]`**: Optional `serde` support (enabled by default, also `no_std`-clean). Disable default features (`default-features = false`) for zero external dependencies.
- **Unicode & Japanese kumimoji parsing**:
  - Official symbols (`"Q"`..`"q"`, `"da"`, `"μ"` `U+03BC`), ASCII `"u"`, Unicode Micro Sign **`"µ"` (`U+00B5`)**, and CJK square kumimoji (`"㌐"`, `"㍋"`, `"㌔"`, `"㍲"`, `"㌥"`, `"㌢"`, `"㍉"`, `"㍃"`, `"㌨"`, `"㌰"`).
  - **`FromStr` / `from_exact_str`**: Exact prefix parsing (also accepts English names `"giga"`, `"micro"`, `"deca"`/`"deka"` and Japanese names `"ギガ"`, `"マイクロ"`, etc., while rejecting non-prefix unit strings like `"Pa"` or `"min"`).
  - **`split_from_str`**: Splits `"kHz"` → `Some((SiUnitPrefix::k, "Hz"))`, `"dam"` → `Some((SiUnitPrefix::da, "m"))`.
- **`const fn` scaling & engineering notation**:
  - `convert(value, from, to)`, `to_base(value)`, `from_base(value)` using exact positive powers of 10 to avoid IEEE-754 artifacts like `12.300000000000001`.
  - `engineering(value)` returning `(Option<SiUnitPrefix>, scaled_value)` in `[1.0, 1000.0)`.

## Usage

```rust
use si_unit_prefix::SiUnitPrefix;

// 1. Exact parsing vs. unit splitting
assert_eq!("G".parse::<SiUnitPrefix>(), Ok(SiUnitPrefix::G));
assert_eq!("µ".parse::<SiUnitPrefix>(), Ok(SiUnitPrefix::u));
assert_eq!("giga".parse::<SiUnitPrefix>(), Ok(SiUnitPrefix::GIGA));
assert!("Pa".parse::<SiUnitPrefix>().is_err());

assert_eq!(SiUnitPrefix::split_from_str("kHz"), Some((SiUnitPrefix::k, "Hz")));
assert_eq!(SiUnitPrefix::split_from_str("dam"), Some((SiUnitPrefix::da, "m")));

// 2. Scaling & engineering notation
assert_eq!(SiUnitPrefix::convert(12_300.0, None, Some(SiUnitPrefix::k)), 12.3);
assert_eq!(SiUnitPrefix::engineering(0.000_047), (Some(SiUnitPrefix::u), 47.0));

// 3. Metadata & exponent lookup
assert_eq!(SiUnitPrefix::from_exp(-6), Some(SiUnitPrefix::MICRO));
assert_eq!(SiUnitPrefix::MICRO.as_str(), "μ");
assert_eq!(SiUnitPrefix::MICRO.as_ascii_str(), "u");
assert_eq!(SiUnitPrefix::MICRO.name_en(), "micro");
assert_eq!(SiUnitPrefix::MICRO.name_ja(), "マイクロ");
```

### `#![no_std]` without `serde`

```toml
[dependencies]
si-unit-prefix = { version = "2", default-features = false }
```

## Migrating from `1.x` to `2.0`

- `SiUnitPrefix` now uses `#[repr(i8)]` (1 byte instead of `isize`), implements `Hash`, `Display`, `FromStr`, `TryFrom<i8>`, and `From<SiUnitPrefix> for i8 / f64 / f32`, and all methods (`as_f64`, `as_f32`, `as_exp`, `parse_from_str`, etc.) are now `const fn` taking `self` by value (`Copy`).
- Added `"µ"` (`U+00B5`) and `"㍲"` (`U+3372`) support, `split_from_str`, `from_exact_str`, `from_exp`, `convert`, `to_base`, `from_base`, `engineering`, `ALL`, `ENGINEERING`, and uppercase English alias constants.
- Requires Rust `1.100.1+` (Edition 2024).

## License

- [MIT](LICENSE.md)

## Author

- [Usagi Ito / USAGI.NETWORK](https://usagi.network/)
