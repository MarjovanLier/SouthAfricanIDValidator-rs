//! Feature tests of the Rust contract that the PHP tests cannot express: types, borrowing,
//! errors, and the `&str` and byte APIs agreeing. The golden replay's list of inexpressible PHP
//! calls points here.

use std::borrow::Cow;
use std::collections::HashSet;
use std::error::Error;

use south_african_id_validator::{
    Citizenship, DateComponents, Gender, IdValidationResult, InvalidModernIndicator,
    ModernIndicator, RaceIndicator, Validity, batch_validate, bytes, convert_legacy_to_modern,
    extract_citizenship, extract_date_components, extract_gender, extract_info, is_legacy_id,
    is_valid_id_date, luhn, luhn_id_validate, sanitise, would_be_duplicates,
};

/// Inputs that reach every branch: valid, invalid, formatted, legacy, multibyte and short.
const INPUTS: &[&str] = &[
    "8001015009087",
    "8001015009004",
    "800101 5009 087",
    "8001-015009004",
    " 8001015009004",
    "8001015009387",
    "8001015009088",
    "1234567890123",
    "800101500908",
    "80010150090870",
    "\u{200B}8001015009004",
    "\u{FF18}001015009087",
    "",
];

/// Every public type can cross threads and lives without borrowing.
#[test]
fn public_types_are_send_sync_and_static() {
    const fn assert_traits<T: Send + Sync + 'static>() {}
    assert_traits::<Validity>();
    assert_traits::<Gender>();
    assert_traits::<Citizenship>();
    assert_traits::<RaceIndicator>();
    assert_traits::<ModernIndicator>();
    assert_traits::<InvalidModernIndicator>();
    assert_traits::<DateComponents>();
    assert_traits::<IdValidationResult>();
}

/// PHP's `new SouthAfricanIDValidator()` makes an object with no state. The Rust API is free
/// functions, so each call stands alone and gives the same result every time.
#[test]
fn functions_need_no_instance() {
    let first = luhn_id_validate("8001015009087");
    let second = luhn_id_validate("8001015009087");
    assert_eq!(first, Validity::Valid);
    assert_eq!(first, second);
}

/// PHP's `batchValidate()` skips any item that is not a string. A Rust batch holds strings
/// only, so the strings alone give PHP's result: here PHP's `[id, 123, other]` keeps two keys.
#[test]
fn batch_validate_takes_strings_only() {
    let results = batch_validate(["8001015009087", "8001015009095"]);
    assert_eq!(
        results,
        [
            ("8001015009087", Validity::Valid),
            ("8001015009095", Validity::Valid)
        ]
    );
}

/// The `&str` API gives the same result as the byte API for every input.
#[test]
fn str_and_byte_apis_agree() {
    for input in INPUTS {
        let raw = input.as_bytes();
        assert_eq!(
            luhn_id_validate(input),
            bytes::luhn_id_validate(raw),
            "{input:?}"
        );
        assert_eq!(
            is_valid_id_date(input),
            bytes::is_valid_id_date(raw),
            "{input:?}"
        );
        assert_eq!(extract_info(input), bytes::extract_info(raw), "{input:?}");
        assert_eq!(
            extract_date_components(input),
            bytes::extract_date_components(raw),
            "{input:?}"
        );
        assert_eq!(
            extract_gender(input),
            bytes::extract_gender(raw),
            "{input:?}"
        );
        assert_eq!(
            extract_citizenship(input),
            bytes::extract_citizenship(raw),
            "{input:?}"
        );
        assert_eq!(is_legacy_id(input), bytes::is_legacy_id(raw), "{input:?}");
        assert_eq!(sanitise(input), bytes::sanitise(raw), "{input:?}");
        assert_eq!(
            would_be_duplicates(input, "8001015009095"),
            bytes::would_be_duplicates(raw, b"8001015009095"),
            "{input:?}"
        );
        for indicator in [ModernIndicator::Unspecified, ModernIndicator::Unknown] {
            assert_eq!(
                convert_legacy_to_modern(input, indicator).map(Cow::into_owned),
                bytes::convert_legacy_to_modern(raw, indicator)
                    .map(|modern| String::from_utf8(modern.into_owned()).unwrap()),
                "{input:?}"
            );
        }
    }
}

/// The byte API takes input that is not valid UTF-8, as PHP does, and ignores those bytes.
#[test]
fn byte_api_accepts_invalid_utf8() {
    assert_eq!(
        bytes::luhn_id_validate(b"8001015009\xFF087"),
        Validity::Valid
    );
    assert_eq!(bytes::sanitise(b"\xC380\xFF01"), "8001");
}

/// A valid modern number comes back borrowed, and a converted legacy one is a new string.
#[test]
fn conversion_borrows_a_modern_number() {
    assert!(matches!(
        convert_legacy_to_modern("8001015009087", ModernIndicator::default()),
        Some(Cow::Borrowed("8001015009087"))
    ));
    assert!(matches!(
        convert_legacy_to_modern("8001015009004", ModernIndicator::default()),
        Some(Cow::Owned(modern)) if modern == "8001015009087"
    ));
    assert!(matches!(
        bytes::convert_legacy_to_modern(b"8001015009087", ModernIndicator::Unknown),
        Some(Cow::Borrowed(b"8001015009087"))
    ));
    assert_eq!(
        convert_legacy_to_modern("1234567890123", ModernIndicator::Unknown),
        None
    );
}

/// An indicator other than 8 or 9 is an error that names the value, as PHP's `null` result.
#[test]
fn invalid_modern_indicator_is_an_error() {
    let error = ModernIndicator::try_from(7).unwrap_err();
    assert_eq!(error, InvalidModernIndicator { value: 7 });
    assert_eq!(
        error.to_string(),
        "the modern race indicator 7 is not 8 or 9"
    );
    assert!(error.source().is_none());
    assert_eq!(
        ModernIndicator::try_from(9).unwrap(),
        ModernIndicator::Unknown
    );
}

/// Only `Validity::Valid` is valid.
#[test]
fn validity_is_valid() {
    assert!(Validity::Valid.is_valid());
    assert!(!Validity::Invalid.is_valid());
    assert!(!Validity::InvalidCitizenship.is_valid());
}

/// An invalid result has no fields, and equal results hash the same.
#[test]
fn results_compare_and_hash_by_value() {
    let invalid = IdValidationResult::invalid();
    assert!(!invalid.valid());
    assert_eq!(invalid.date_components(), None);
    assert_eq!(invalid.gender(), None);
    assert_eq!(invalid.citizenship(), None);
    assert_eq!(invalid.race_indicator(), None);
    assert!(!invalid.is_legacy());

    let set: HashSet<IdValidationResult> = [
        extract_info("8001015009087"),
        extract_info("800101 5009 087"),
        invalid,
    ]
    .into_iter()
    .collect();
    assert_eq!(set.len(), 2);
}

/// The Luhn functions are public, with the check digit counting a non-digit as 0.
#[test]
fn luhn_module_is_public() {
    assert!(luhn::is_valid("8001015009087"));
    assert_eq!(luhn::check_digit("800101500908"), 7);
    assert_eq!(
        luhn::check_digit("8001-0150090"),
        luhn::check_digit("800100150090")
    );
}
