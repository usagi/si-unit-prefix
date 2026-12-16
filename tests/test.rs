use std::collections::HashSet;

use si_unit_prefix::{ParseSiUnitPrefixError, SiUnitPrefix};

#[test]
fn layout_and_constants() {
	assert_eq!(core::mem::size_of::<SiUnitPrefix>(), 1);
	assert_eq!(SiUnitPrefix::ALL.len(), 24);
	assert_eq!(SiUnitPrefix::ENGINEERING.len(), 20);

	// Ordering in ALL is strictly increasing
	for pair in SiUnitPrefix::ALL.windows(2) {
		assert!(pair[0] < pair[1]);
		assert!(pair[0].as_exp() < pair[1].as_exp());
	}

	// English alias constants match variants
	assert_eq!(SiUnitPrefix::QUETTA, SiUnitPrefix::Q);
	assert_eq!(SiUnitPrefix::RONNA, SiUnitPrefix::R);
	assert_eq!(SiUnitPrefix::YOTTA, SiUnitPrefix::Y);
	assert_eq!(SiUnitPrefix::ZETTA, SiUnitPrefix::Z);
	assert_eq!(SiUnitPrefix::EXA, SiUnitPrefix::E);
	assert_eq!(SiUnitPrefix::PETA, SiUnitPrefix::P);
	assert_eq!(SiUnitPrefix::TERA, SiUnitPrefix::T);
	assert_eq!(SiUnitPrefix::GIGA, SiUnitPrefix::G);
	assert_eq!(SiUnitPrefix::MEGA, SiUnitPrefix::M);
	assert_eq!(SiUnitPrefix::KILO, SiUnitPrefix::k);
	assert_eq!(SiUnitPrefix::HECTO, SiUnitPrefix::h);
	assert_eq!(SiUnitPrefix::DECA, SiUnitPrefix::da);
	assert_eq!(SiUnitPrefix::DECI, SiUnitPrefix::d);
	assert_eq!(SiUnitPrefix::CENTI, SiUnitPrefix::c);
	assert_eq!(SiUnitPrefix::MILLI, SiUnitPrefix::m);
	assert_eq!(SiUnitPrefix::MICRO, SiUnitPrefix::u);
	assert_eq!(SiUnitPrefix::NANO, SiUnitPrefix::n);
	assert_eq!(SiUnitPrefix::PICO, SiUnitPrefix::p);
	assert_eq!(SiUnitPrefix::FEMTO, SiUnitPrefix::f);
	assert_eq!(SiUnitPrefix::ATTO, SiUnitPrefix::a);
	assert_eq!(SiUnitPrefix::ZEPTO, SiUnitPrefix::z);
	assert_eq!(SiUnitPrefix::YOCTO, SiUnitPrefix::y);
	assert_eq!(SiUnitPrefix::RONTO, SiUnitPrefix::r);
	assert_eq!(SiUnitPrefix::QUECTO, SiUnitPrefix::q);
}

#[test]
fn parse_split_and_exact_from_str() {
	// Leading prefix extraction & unit splitting
	assert_eq!(SiUnitPrefix::split_from_str("QHz"), Some((SiUnitPrefix::Q, "Hz")));
	assert_eq!(SiUnitPrefix::split_from_str("dam"), Some((SiUnitPrefix::da, "m")));
	assert_eq!(SiUnitPrefix::split_from_str("dm"), Some((SiUnitPrefix::d, "m")));
	assert_eq!(SiUnitPrefix::split_from_str("µs"), Some((SiUnitPrefix::u, "s"))); // U+00B5 MICRO SIGN
	assert_eq!(SiUnitPrefix::split_from_str("μs"), Some((SiUnitPrefix::u, "s"))); // U+03BC GREEK SMALL LETTER MU
	assert_eq!(SiUnitPrefix::split_from_str("us"), Some((SiUnitPrefix::u, "s")));
	assert_eq!(SiUnitPrefix::split_from_str("㍲m"), Some((SiUnitPrefix::da, "m"))); // U+3372 SQUARE DA
	assert_eq!(SiUnitPrefix::split_from_str(""), None);

	// Kumimoji round-trip
	for (s, expected) in [
		("㌐", SiUnitPrefix::G),
		("㍋", SiUnitPrefix::M),
		("㌔", SiUnitPrefix::k),
		("㍲", SiUnitPrefix::da),
		("㌥", SiUnitPrefix::d),
		("㌢", SiUnitPrefix::c),
		("㍉", SiUnitPrefix::m),
		("㍃", SiUnitPrefix::u),
		("㌨", SiUnitPrefix::n),
		("㌰", SiUnitPrefix::p),
	] {
		assert_eq!(SiUnitPrefix::parse_from_str(s), Some(expected));
		assert_eq!(s.parse::<SiUnitPrefix>(), Ok(expected));
	}

	// Exact FromStr accepts official symbols, ASCII symbols, English names, and Japanese names
	for prefix in SiUnitPrefix::ALL {
		assert_eq!(prefix.as_str().parse::<SiUnitPrefix>(), Ok(prefix));
		assert_eq!(prefix.as_ascii_str().parse::<SiUnitPrefix>(), Ok(prefix));
		assert_eq!(prefix.name_en().parse::<SiUnitPrefix>(), Ok(prefix));
		assert_eq!(prefix.name_ja().parse::<SiUnitPrefix>(), Ok(prefix));
		assert_eq!(prefix.to_string(), prefix.as_str());
	}
	assert_eq!("deka".parse::<SiUnitPrefix>(), Ok(SiUnitPrefix::da));

	// Exact FromStr rejects compound unit names like "Pa", "Hz", "min", "mol"
	assert_eq!("Pa".parse::<SiUnitPrefix>(), Err(ParseSiUnitPrefixError));
	assert_eq!("min".parse::<SiUnitPrefix>(), Err(ParseSiUnitPrefixError));
	assert_eq!("kHz".parse::<SiUnitPrefix>(), Err(ParseSiUnitPrefixError));
	assert_eq!(ParseSiUnitPrefixError.to_string(), "unrecognized SI unit prefix");
}

#[test]
fn numeric_conversions_and_const_eval() {
	const G_EXP: i8 = SiUnitPrefix::G.as_exp();
	const FROM_9: Option<SiUnitPrefix> = SiUnitPrefix::from_exp(9);
	const KHZ_TO_HZ: f64 = SiUnitPrefix::k.to_base(2.5);
	const SPLIT_CONST: Option<(SiUnitPrefix, &str)> = SiUnitPrefix::split_from_str("mV");
	const {
		assert!(G_EXP == 9);
		assert!(matches!(FROM_9, Some(SiUnitPrefix::G)));
		assert!(matches!(SPLIT_CONST, Some((SiUnitPrefix::m, s)) if matches!(s.as_bytes(), b"V")));
	}
	assert!((KHZ_TO_HZ - 2500.0).abs() < f64::EPSILON);

	for prefix in SiUnitPrefix::ALL {
		let exp = prefix.as_exp();
		assert_eq!(SiUnitPrefix::from_exp(exp), Some(prefix));
		assert_eq!(SiUnitPrefix::try_from(exp), Ok(prefix));
		assert_eq!(i8::from(prefix), exp);
		assert!(f64::from(prefix) > 0.0);
		assert!(f32::from(prefix) > 0.0);
	}
	assert_eq!(SiUnitPrefix::try_from(0i8), Err(ParseSiUnitPrefixError));
	assert_eq!(SiUnitPrefix::try_from(4i8), Err(ParseSiUnitPrefixError));

	// Precision check: exact positive power-of-10 division avoids `12.300000000000001` (bit-for-bit exact!)
	assert_eq!(
		SiUnitPrefix::convert(12_300.0, None, Some(SiUnitPrefix::k)).to_bits(),
		12.3_f64.to_bits()
	);
	assert_eq!(SiUnitPrefix::k.from_base(12_300.0).to_bits(), 12.3_f64.to_bits());
	assert_eq!(
		SiUnitPrefix::convert(5.0, Some(SiUnitPrefix::M), Some(SiUnitPrefix::k)).to_bits(),
		5000.0_f64.to_bits()
	);

	// Extreme range conversion `Q` -> `q` (diff = 60)
	assert!((SiUnitPrefix::convert(1.0, Some(SiUnitPrefix::Q), Some(SiUnitPrefix::q)) - 1e60).abs() < 1e45);
}

#[test]
fn engineering_scaling_and_hash() {
	assert_eq!(SiUnitPrefix::engineering(0.0), (None, 0.0));
	assert_eq!(SiUnitPrefix::engineering(42.0), (None, 42.0));
	assert_eq!(SiUnitPrefix::engineering(12_300.0), (Some(SiUnitPrefix::k), 12.3));
	assert_eq!(SiUnitPrefix::engineering(-12_300.0), (Some(SiUnitPrefix::k), -12.3));
	assert_eq!(SiUnitPrefix::engineering(0.5), (Some(SiUnitPrefix::m), 500.0));
	assert_eq!(SiUnitPrefix::engineering(0.000_047), (Some(SiUnitPrefix::u), 47.0));
	assert!(SiUnitPrefix::engineering(f64::NAN).1.is_nan());
	assert_eq!(SiUnitPrefix::engineering(f64::INFINITY), (None, f64::INFINITY));

	let set: HashSet<SiUnitPrefix> = SiUnitPrefix::ALL.into_iter().collect();
	assert_eq!(set.len(), 24);
}

#[cfg(feature = "serde")]
#[test]
fn serde_roundtrip() {
	for prefix in SiUnitPrefix::ALL {
		let json = serde_json::to_string(&prefix).unwrap();
		let back: SiUnitPrefix = serde_json::from_str(&json).unwrap();
		assert_eq!(prefix, back);
	}
}
