//! Compact, `#![no_std]` representation of all 24 official SI unit prefixes (`10^-30` `q` through `10^30` `Q`),
//! with `const fn` numeric conversions, unit-string splitting, engineering-notation auto-scaling, and
//! optional `serde` support.
//!
//! ## Quick Start
//!
//! ```rust
//! use si_unit_prefix::SiUnitPrefix;
//!
//! // Exact parsing (`FromStr`) vs. prefix + base-unit splitting
//! assert_eq!("G".parse::<SiUnitPrefix>(), Ok(SiUnitPrefix::G));
//! assert_eq!("µ".parse::<SiUnitPrefix>(), Ok(SiUnitPrefix::u)); // U+00B5 MICRO SIGN
//! assert_eq!("giga".parse::<SiUnitPrefix>(), Ok(SiUnitPrefix::G));
//! assert!("Pa".parse::<SiUnitPrefix>().is_err()); // "Pa" (Pascal) is not a bare prefix
//!
//! assert_eq!(SiUnitPrefix::split_from_str("kHz"), Some((SiUnitPrefix::k, "Hz")));
//! assert_eq!(SiUnitPrefix::split_from_str("dam"), Some((SiUnitPrefix::da, "m")));
//!
//! // Exact power-of-10 conversion & engineering notation
//! assert_eq!(SiUnitPrefix::convert(12_300.0, None, Some(SiUnitPrefix::k)), 12.3);
//! assert_eq!(SiUnitPrefix::engineering(0.000_047), (Some(SiUnitPrefix::u), 47.0));
//!
//! // Full English alias constants
//! assert_eq!(SiUnitPrefix::GIGA.as_exp(), 9);
//! assert_eq!(SiUnitPrefix::MICRO.as_str(), "μ");
//! assert_eq!(SiUnitPrefix::MICRO.as_ascii_str(), "u");
//! ```

#![no_std]
#![forbid(unsafe_code)]
#![cfg_attr(docsrs, feature(doc_cfg))]

use core::{
	fmt::{self, Display, Formatter},
	str::FromStr,
};

/// Error returned when parsing an [`SiUnitPrefix`] fails or encounters an unsupported exponent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ParseSiUnitPrefixError;

impl Display for ParseSiUnitPrefixError {
	fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
		f.write_str("unrecognized SI unit prefix")
	}
}

impl core::error::Error for ParseSiUnitPrefixError {}

/// Official SI unit prefixes from `quecto` (`10^-30`) to `quetta` (`10^30`), stored in 1 byte (`#[repr(i8)]`)
/// whose discriminant equals the base-10 exponent.
#[repr(i8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[allow(non_camel_case_types)]
pub enum SiUnitPrefix {
	/// Quetta (`Q`, `10^30`)
	Q = 30,
	/// Ronna (`R`, `10^27`)
	R = 27,
	/// Yotta (`Y`, `10^24`)
	Y = 24,
	/// Zetta (`Z`, `10^21`)
	Z = 21,
	/// Exa (`E`, `10^18`)
	E = 18,
	/// Peta (`P`, `10^15`)
	P = 15,
	/// Tera (`T`, `10^12`)
	T = 12,
	/// Giga (`G`, `10^9`)
	G = 9,
	/// Mega (`M`, `10^6`)
	M = 6,
	/// Kilo (`k`, `10^3`)
	k = 3,
	/// Hecto (`h`, `10^2`)
	h = 2,
	/// Deca (`da`, `10^1`)
	da = 1,
	/// Deci (`d`, `10^-1`)
	d = -1,
	/// Centi (`c`, `10^-2`)
	c = -2,
	/// Milli (`m`, `10^-3`)
	m = -3,
	/// Micro (`μ` / `µ` / `u`, `10^-6`)
	u = -6,
	/// Nano (`n`, `10^-9`)
	n = -9,
	/// Pico (`p`, `10^-12`)
	p = -12,
	/// Femto (`f`, `10^-15`)
	f = -15,
	/// Atto (`a`, `10^-18`)
	a = -18,
	/// Zepto (`z`, `10^-21`)
	z = -21,
	/// Yocto (`y`, `10^-24`)
	y = -24,
	/// Ronto (`r`, `10^-27`)
	r = -27,
	/// Quecto (`q`, `10^-30`)
	q = -30,
}

impl SiUnitPrefix {
	/// Alias for [`SiUnitPrefix::Q`] (`10^30`).
	pub const QUETTA: Self = Self::Q;
	/// Alias for [`SiUnitPrefix::R`] (`10^27`).
	pub const RONNA: Self = Self::R;
	/// Alias for [`SiUnitPrefix::Y`] (`10^24`).
	pub const YOTTA: Self = Self::Y;
	/// Alias for [`SiUnitPrefix::Z`] (`10^21`).
	pub const ZETTA: Self = Self::Z;
	/// Alias for [`SiUnitPrefix::E`] (`10^18`).
	pub const EXA: Self = Self::E;
	/// Alias for [`SiUnitPrefix::P`] (`10^15`).
	pub const PETA: Self = Self::P;
	/// Alias for [`SiUnitPrefix::T`] (`10^12`).
	pub const TERA: Self = Self::T;
	/// Alias for [`SiUnitPrefix::G`] (`10^9`).
	pub const GIGA: Self = Self::G;
	/// Alias for [`SiUnitPrefix::M`] (`10^6`).
	pub const MEGA: Self = Self::M;
	/// Alias for [`SiUnitPrefix::k`] (`10^3`).
	pub const KILO: Self = Self::k;
	/// Alias for [`SiUnitPrefix::h`] (`10^2`).
	pub const HECTO: Self = Self::h;
	/// Alias for [`SiUnitPrefix::da`] (`10^1`).
	pub const DECA: Self = Self::da;
	/// Alias for [`SiUnitPrefix::d`] (`10^-1`).
	pub const DECI: Self = Self::d;
	/// Alias for [`SiUnitPrefix::c`] (`10^-2`).
	pub const CENTI: Self = Self::c;
	/// Alias for [`SiUnitPrefix::m`] (`10^-3`).
	pub const MILLI: Self = Self::m;
	/// Alias for [`SiUnitPrefix::u`] (`10^-6`).
	pub const MICRO: Self = Self::u;
	/// Alias for [`SiUnitPrefix::n`] (`10^-9`).
	pub const NANO: Self = Self::n;
	/// Alias for [`SiUnitPrefix::p`] (`10^-12`).
	pub const PICO: Self = Self::p;
	/// Alias for [`SiUnitPrefix::f`] (`10^-15`).
	pub const FEMTO: Self = Self::f;
	/// Alias for [`SiUnitPrefix::a`] (`10^-18`).
	pub const ATTO: Self = Self::a;
	/// Alias for [`SiUnitPrefix::z`] (`10^-21`).
	pub const ZEPTO: Self = Self::z;
	/// Alias for [`SiUnitPrefix::y`] (`10^-24`).
	pub const YOCTO: Self = Self::y;
	/// Alias for [`SiUnitPrefix::r`] (`10^-27`).
	pub const RONTO: Self = Self::r;
	/// Alias for [`SiUnitPrefix::q`] (`10^-30`).
	pub const QUECTO: Self = Self::q;

	/// All 24 official SI unit prefixes ordered from smallest (`q`, `10^-30`) to largest (`Q`, `10^30`).
	pub const ALL: [Self; 24] = [
		Self::q,
		Self::r,
		Self::y,
		Self::z,
		Self::a,
		Self::f,
		Self::p,
		Self::n,
		Self::u,
		Self::m,
		Self::c,
		Self::d,
		Self::da,
		Self::h,
		Self::k,
		Self::M,
		Self::G,
		Self::T,
		Self::P,
		Self::E,
		Self::Z,
		Self::Y,
		Self::R,
		Self::Q,
	];

	/// The 20 engineering SI prefixes (`10^(3n)`, excluding `c`, `d`, `da`, `h`) ordered from smallest to largest.
	pub const ENGINEERING: [Self; 20] = [
		Self::q,
		Self::r,
		Self::y,
		Self::z,
		Self::a,
		Self::f,
		Self::p,
		Self::n,
		Self::u,
		Self::m,
		Self::k,
		Self::M,
		Self::G,
		Self::T,
		Self::P,
		Self::E,
		Self::Z,
		Self::Y,
		Self::R,
		Self::Q,
	];

	/// Returns the base-10 exponent of this prefix (`-30..=30`).
	#[inline]
	#[must_use]
	pub const fn as_exp(self) -> i8 {
		self as i8
	}

	/// Looks up an [`SiUnitPrefix`] by its exact base-10 exponent (`-30..=30`).
	#[inline]
	#[must_use]
	pub const fn from_exp(exp: i8) -> Option<Self> {
		match exp {
			30 => Some(Self::Q),
			27 => Some(Self::R),
			24 => Some(Self::Y),
			21 => Some(Self::Z),
			18 => Some(Self::E),
			15 => Some(Self::P),
			12 => Some(Self::T),
			9 => Some(Self::G),
			6 => Some(Self::M),
			3 => Some(Self::k),
			2 => Some(Self::h),
			1 => Some(Self::da),
			-1 => Some(Self::d),
			-2 => Some(Self::c),
			-3 => Some(Self::m),
			-6 => Some(Self::u),
			-9 => Some(Self::n),
			-12 => Some(Self::p),
			-15 => Some(Self::f),
			-18 => Some(Self::a),
			-21 => Some(Self::z),
			-24 => Some(Self::y),
			-27 => Some(Self::r),
			-30 => Some(Self::q),
			_ => None,
		}
	}

	/// Returns the multiplier as `f64` (`1e-30` to `1e30`).
	#[inline]
	#[must_use]
	pub const fn as_f64(self) -> f64 {
		match self {
			Self::Q => 1e+30_f64,
			Self::R => 1e+27_f64,
			Self::Y => 1e+24_f64,
			Self::Z => 1e+21_f64,
			Self::E => 1e+18_f64,
			Self::P => 1e+15_f64,
			Self::T => 1e+12_f64,
			Self::G => 1e+9_f64,
			Self::M => 1e+6_f64,
			Self::k => 1e+3_f64,
			Self::h => 1e+2_f64,
			Self::da => 1e+1_f64,
			Self::d => 1e-1_f64,
			Self::c => 1e-2_f64,
			Self::m => 1e-3_f64,
			Self::u => 1e-6_f64,
			Self::n => 1e-9_f64,
			Self::p => 1e-12_f64,
			Self::f => 1e-15_f64,
			Self::a => 1e-18_f64,
			Self::z => 1e-21_f64,
			Self::y => 1e-24_f64,
			Self::r => 1e-27_f64,
			Self::q => 1e-30_f64,
		}
	}

	/// Returns the multiplier as `f32` (`1e-30` to `1e30`).
	#[inline]
	#[must_use]
	pub const fn as_f32(self) -> f32 {
		match self {
			Self::Q => 1e+30_f32,
			Self::R => 1e+27_f32,
			Self::Y => 1e+24_f32,
			Self::Z => 1e+21_f32,
			Self::E => 1e+18_f32,
			Self::P => 1e+15_f32,
			Self::T => 1e+12_f32,
			Self::G => 1e+9_f32,
			Self::M => 1e+6_f32,
			Self::k => 1e+3_f32,
			Self::h => 1e+2_f32,
			Self::da => 1e+1_f32,
			Self::d => 1e-1_f32,
			Self::c => 1e-2_f32,
			Self::m => 1e-3_f32,
			Self::u => 1e-6_f32,
			Self::n => 1e-9_f32,
			Self::p => 1e-12_f32,
			Self::f => 1e-15_f32,
			Self::a => 1e-18_f32,
			Self::z => 1e-21_f32,
			Self::y => 1e-24_f32,
			Self::r => 1e-27_f32,
			Self::q => 1e-30_f32,
		}
	}

	/// Returns the official SI symbol string (using `"μ"`, `U+03BC`, for micro).
	#[inline]
	#[must_use]
	pub const fn as_str(self) -> &'static str {
		match self {
			Self::Q => "Q",
			Self::R => "R",
			Self::Y => "Y",
			Self::Z => "Z",
			Self::E => "E",
			Self::P => "P",
			Self::T => "T",
			Self::G => "G",
			Self::M => "M",
			Self::k => "k",
			Self::h => "h",
			Self::da => "da",
			Self::d => "d",
			Self::c => "c",
			Self::m => "m",
			Self::u => "μ",
			Self::n => "n",
			Self::p => "p",
			Self::f => "f",
			Self::a => "a",
			Self::z => "z",
			Self::y => "y",
			Self::r => "r",
			Self::q => "q",
		}
	}

	/// Returns the pure-ASCII SI symbol string (using `"u"` for micro).
	#[inline]
	#[must_use]
	pub const fn as_ascii_str(self) -> &'static str {
		match self {
			Self::u => "u",
			other => other.as_str(),
		}
	}

	/// Returns the lowercase English SI prefix name (e.g. `"giga"`, `"micro"`).
	#[inline]
	#[must_use]
	pub const fn name_en(self) -> &'static str {
		match self {
			Self::Q => "quetta",
			Self::R => "ronna",
			Self::Y => "yotta",
			Self::Z => "zetta",
			Self::E => "exa",
			Self::P => "peta",
			Self::T => "tera",
			Self::G => "giga",
			Self::M => "mega",
			Self::k => "kilo",
			Self::h => "hecto",
			Self::da => "deca",
			Self::d => "deci",
			Self::c => "centi",
			Self::m => "milli",
			Self::u => "micro",
			Self::n => "nano",
			Self::p => "pico",
			Self::f => "femto",
			Self::a => "atto",
			Self::z => "zepto",
			Self::y => "yocto",
			Self::r => "ronto",
			Self::q => "quecto",
		}
	}

	/// Returns the Japanese katakana SI prefix name (e.g. `"ギガ"`, `"マイクロ"`).
	#[inline]
	#[must_use]
	pub const fn name_ja(self) -> &'static str {
		match self {
			Self::Q => "クエタ",
			Self::R => "ロナ",
			Self::Y => "ヨタ",
			Self::Z => "ゼタ",
			Self::E => "エクサ",
			Self::P => "ペタ",
			Self::T => "テラ",
			Self::G => "ギガ",
			Self::M => "メガ",
			Self::k => "キロ",
			Self::h => "ヘクト",
			Self::da => "デカ",
			Self::d => "デシ",
			Self::c => "センチ",
			Self::m => "ミリ",
			Self::u => "マイクロ",
			Self::n => "ナノ",
			Self::p => "ピコ",
			Self::f => "フェムト",
			Self::a => "アト",
			Self::z => "ゼプト",
			Self::y => "ヨクト",
			Self::r => "ロント",
			Self::q => "クエクト",
		}
	}

	/// Splits a leading SI prefix symbol from `unit_str`, returning `(prefix, remaining_base_unit)`.
	///
	/// Accepts official SI symbols, ASCII `"u"`, both Unicode micro code points (`"μ"` `U+03BC` and
	/// `"µ"` `U+00B5`), and Japanese CJK compatibility square kumimoji (`"㌐"`, `"㍋"`, `"㌔"`, `"㍲"`,
	/// `"㌥"`, `"㌢"`, `"㍉"`, `"㍃"`, `"㌨"`, `"㌰"`).
	#[inline]
	#[must_use]
	pub const fn split_from_str(unit_str: &str) -> Option<(Self, &str)> {
		let (prefix, len) = match unit_str.as_bytes() {
			[b'Q', ..] => (Self::Q, 1),
			[b'R', ..] => (Self::R, 1),
			[b'Y', ..] => (Self::Y, 1),
			[b'Z', ..] => (Self::Z, 1),
			[b'E', ..] => (Self::E, 1),
			[b'P', ..] => (Self::P, 1),
			[b'T', ..] => (Self::T, 1),
			[b'G', ..] => (Self::G, 1),
			[0xE3, 0x8C, 0x90, ..] => (Self::G, 3), // ㌐ (U+3310)
			[b'M', ..] => (Self::M, 1),
			[0xE3, 0x8D, 0x8B, ..] => (Self::M, 3), // ㍋ (U+334B)
			[b'k', ..] => (Self::k, 1),
			[0xE3, 0x8C, 0x94, ..] => (Self::k, 3), // ㌔ (U+3314)
			[b'h', ..] => (Self::h, 1),
			[b'd', b'a', ..] => (Self::da, 2),
			[0xE3, 0x8D, 0xB2, ..] => (Self::da, 3), // ㍲ (U+3372 SQUARE DA)
			[b'd', ..] => (Self::d, 1),
			[0xE3, 0x8C, 0xA5, ..] => (Self::d, 3), // ㌥ (U+3325)
			[b'c', ..] => (Self::c, 1),
			[0xE3, 0x8C, 0xA2, ..] => (Self::c, 3), // ㌢ (U+3322)
			[b'm', ..] => (Self::m, 1),
			[0xE3, 0x8D, 0x89, ..] => (Self::m, 3), // ㍉ (U+3349)
			[b'u', ..] => (Self::u, 1),
			[0xC2, 0xB5, ..] | [0xCE, 0xBC, ..] => (Self::u, 2), // µ (U+00B5) | μ (U+03BC)
			[0xE3, 0x8D, 0x83, ..] => (Self::u, 3),              // ㍃ (U+3343)
			[b'n', ..] => (Self::n, 1),
			[0xE3, 0x8C, 0xA8, ..] => (Self::n, 3), // ㌨ (U+3328)
			[b'p', ..] => (Self::p, 1),
			[0xE3, 0x8C, 0xB0, ..] => (Self::p, 3), // ㌰ (U+3330)
			[b'f', ..] => (Self::f, 1),
			[b'a', ..] => (Self::a, 1),
			[b'z', ..] => (Self::z, 1),
			[b'y', ..] => (Self::y, 1),
			[b'r', ..] => (Self::r, 1),
			[b'q', ..] => (Self::q, 1),
			_ => return None,
		};

		match unit_str.split_at_checked(len) {
			Some((_, rest)) => Some((prefix, rest)),
			None => None,
		}
	}

	/// Extracts a leading SI prefix symbol from `unit_str` (ignoring any trailing base unit text).
	///
	/// Use [`SiUnitPrefix::split_from_str`] when you also need the remaining base-unit suffix, or
	/// [`FromStr`] / [`SiUnitPrefix::from_exact_str`] when `unit_str` must match a prefix with no trailing characters.
	#[inline]
	#[must_use]
	pub const fn parse_from_str(unit_str: &str) -> Option<Self> {
		match Self::split_from_str(unit_str) {
			Some((prefix, _)) => Some(prefix),
			None => None,
		}
	}

	/// Parses an exact SI prefix symbol, kumimoji, English name (lowercase, e.g. `"giga"`, `"deca"`/`"deka"`),
	/// or Japanese katakana name (e.g. `"ギガ"`) with no trailing characters.
	#[inline]
	#[must_use]
	pub const fn from_exact_str(s: &str) -> Option<Self> {
		if let Some((prefix, rest)) = Self::split_from_str(s)
			&& rest.is_empty()
		{
			return Some(prefix);
		}
		match s.as_bytes() {
			b"quetta" => Some(Self::Q),
			b"ronna" => Some(Self::R),
			b"yotta" => Some(Self::Y),
			b"zetta" => Some(Self::Z),
			b"exa" => Some(Self::E),
			b"peta" => Some(Self::P),
			b"tera" => Some(Self::T),
			b"giga" => Some(Self::G),
			b"mega" => Some(Self::M),
			b"kilo" => Some(Self::k),
			b"hecto" => Some(Self::h),
			b"deca" | b"deka" => Some(Self::da),
			b"deci" => Some(Self::d),
			b"centi" => Some(Self::c),
			b"milli" => Some(Self::m),
			b"micro" => Some(Self::u),
			b"nano" => Some(Self::n),
			b"pico" => Some(Self::p),
			b"femto" => Some(Self::f),
			b"atto" => Some(Self::a),
			b"zepto" => Some(Self::z),
			b"yocto" => Some(Self::y),
			b"ronto" => Some(Self::r),
			b"quecto" => Some(Self::q),
			_ => {
				let mut i = 0;
				while i < Self::ALL.len() {
					let candidate = Self::ALL[i];
					if const_str_eq(s, candidate.name_ja()) {
						return Some(candidate);
					}
					i += 1;
				}
				None
			}
		}
	}

	/// Converts `value` expressed in `from` prefix (`None` = base unit `10^0`) into `to` prefix
	/// (`None` = base unit `10^0`), using exact positive power-of-10 multiplication/division
	/// to minimize IEEE-754 rounding error.
	#[inline]
	#[must_use]
	pub const fn convert(value: f64, from: Option<Self>, to: Option<Self>) -> f64 {
		let from_exp = match from {
			Some(prefix) => prefix.as_exp(),
			None => 0,
		};
		let to_exp = match to {
			Some(prefix) => prefix.as_exp(),
			None => 0,
		};
		let diff = from_exp - to_exp;
		if diff == 0 {
			value
		} else if diff > 0 {
			value * pow10_pos(diff.unsigned_abs())
		} else {
			value / pow10_pos(diff.unsigned_abs())
		}
	}

	/// Converts `value` written in `self` prefix into base units (`value * 10^exp`).
	#[inline]
	#[must_use]
	pub const fn to_base(self, value: f64) -> f64 {
		Self::convert(value, Some(self), None)
	}

	/// Expresses a base-unit `value` in terms of `self` prefix (`value / 10^exp`).
	#[inline]
	#[must_use]
	pub const fn from_base(self, value: f64) -> f64 {
		Self::convert(value, None, Some(self))
	}

	/// Selects the engineering SI prefix (`10^(3n)`) that scales a base-unit `value` into `[1.0, 1000.0)`
	/// (clamped to [`SiUnitPrefix::q`]..=[`SiUnitPrefix::Q`]), returning `(prefix, scaled_value)`.
	///
	/// Returns `(None, value)` when `|value|` is already in `[1.0, 1000.0)`, `0.0`, `NaN`, or infinite.
	#[must_use]
	pub const fn engineering(value: f64) -> (Option<Self>, f64) {
		if !value.is_finite() || value == 0.0 {
			return (None, value);
		}
		let abs = value.abs();
		if abs >= 1.0 && abs < 1e3 {
			return (None, value);
		}

		if abs >= 1e3 {
			let high = [
				Self::Q,
				Self::R,
				Self::Y,
				Self::Z,
				Self::E,
				Self::P,
				Self::T,
				Self::G,
				Self::M,
				Self::k,
			];
			let mut i = 0;
			while i < high.len() {
				let prefix = high[i];
				if abs >= prefix.as_f64() {
					return (Some(prefix), Self::convert(value, None, Some(prefix)));
				}
				i += 1;
			}
			(None, value)
		} else {
			let low = [
				Self::m,
				Self::u,
				Self::n,
				Self::p,
				Self::f,
				Self::a,
				Self::z,
				Self::y,
				Self::r,
				Self::q,
			];
			let mut i = 0;
			while i < low.len() {
				let prefix = low[i];
				if abs >= prefix.as_f64() {
					return (Some(prefix), Self::convert(value, None, Some(prefix)));
				}
				i += 1;
			}
			(Some(Self::q), Self::convert(value, None, Some(Self::q)))
		}
	}
}

const fn const_str_eq(a: &str, b: &str) -> bool {
	let ab = a.as_bytes();
	let bb = b.as_bytes();
	if ab.len() != bb.len() {
		return false;
	}
	let mut i = 0;
	while i < ab.len() {
		if ab[i] != bb[i] {
			return false;
		}
		i += 1;
	}
	true
}

const fn pow10_pos(exp: u8) -> f64 {
	const TABLE: [f64; 61] = [
		1e0, 1e1, 1e2, 1e3, 1e4, 1e5, 1e6, 1e7, 1e8, 1e9, 1e10, 1e11, 1e12, 1e13, 1e14, 1e15, 1e16, 1e17, 1e18, 1e19, 1e20, 1e21, 1e22,
		1e23, 1e24, 1e25, 1e26, 1e27, 1e28, 1e29, 1e30, 1e31, 1e32, 1e33, 1e34, 1e35, 1e36, 1e37, 1e38, 1e39, 1e40, 1e41, 1e42, 1e43, 1e44,
		1e45, 1e46, 1e47, 1e48, 1e49, 1e50, 1e51, 1e52, 1e53, 1e54, 1e55, 1e56, 1e57, 1e58, 1e59, 1e60,
	];
	TABLE[exp as usize]
}

impl Display for SiUnitPrefix {
	#[inline]
	fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
		f.write_str(self.as_str())
	}
}

impl FromStr for SiUnitPrefix {
	type Err = ParseSiUnitPrefixError;

	#[inline]
	fn from_str(s: &str) -> Result<Self, Self::Err> {
		Self::from_exact_str(s).ok_or(ParseSiUnitPrefixError)
	}
}

impl From<SiUnitPrefix> for i8 {
	#[inline]
	fn from(prefix: SiUnitPrefix) -> Self {
		prefix.as_exp()
	}
}

impl From<SiUnitPrefix> for f64 {
	#[inline]
	fn from(prefix: SiUnitPrefix) -> Self {
		prefix.as_f64()
	}
}

impl From<SiUnitPrefix> for f32 {
	#[inline]
	fn from(prefix: SiUnitPrefix) -> Self {
		prefix.as_f32()
	}
}

impl TryFrom<i8> for SiUnitPrefix {
	type Error = ParseSiUnitPrefixError;

	#[inline]
	fn try_from(exp: i8) -> Result<Self, Self::Error> {
		Self::from_exp(exp).ok_or(ParseSiUnitPrefixError)
	}
}
