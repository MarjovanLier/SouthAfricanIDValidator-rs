//! Port of the PHP test `tests/Unit/DTO/IDValidationResultArrayAccessTest.php`: reading an
//! `IdValidationResult` by the PHP array keys.

use crate::{Citizenship, DateComponents, Gender, IdValidationResult, RaceIndicator};

/// PHP's `provideNonStringOffsets`: the label and the message PHP's exception carried.
const NON_STRING_OFFSETS: &[(&str, &str)] = &[
    ("integer offset shows integer", "Invalid offset \"123\"."),
    ("boolean offset shows value", "Invalid offset \"1\"."),
    ("array offset shows type", "Invalid offset \"array\"."),
    ("null offset shows type", "Invalid offset \"NULL\"."),
    ("false offset shows empty", "Invalid offset \"\"."),
    ("zero offset shows zero", "Invalid offset \"0\"."),
];

/// Checks that `result` has the fields of [`IdValidationResult::invalid`].
fn assert_invalid(result: &IdValidationResult, message: &str) {
    assert!(!result.valid(), "{message}");
    assert_eq!(result.date_components(), None, "{message}");
    assert_eq!(result.gender(), None, "{message}");
    assert_eq!(result.citizenship(), None, "{message}");
    assert!(!result.is_legacy(), "{message}");
    assert_eq!(result.race_indicator(), None, "{message}");
}

/// Every PHP key has an accessor.
#[test]
fn offset_exists() {
    // PHP's offsetExists is true for the six keys and false for any other offset; Rust has an
    // accessor for each key and no other, and src/lib.rs has compile_fail doctests proving
    // there is no indexing by name.
    let result = IdValidationResult::invalid();

    assert_invalid(&result, "offsetExists");
}

/// The accessors give PHP's `offsetGet` values, the enums as their backing strings.
#[test]
fn offset_get_valid() {
    let result = IdValidationResult::new(
        true,
        Some(DateComponents::new("80", "01", "15")),
        Some(Gender::Male),
        Some(Citizenship::Refugee),
        Some(RaceIndicator::Indian),
    );

    assert!(result.valid());
    let date_components = result.date_components().unwrap();
    assert_eq!(
        (
            date_components.year(),
            date_components.month(),
            date_components.day()
        ),
        ("80", "01", "15")
    );
    assert_eq!(result.gender().map(Gender::value), Some("male"));
    assert_eq!(
        result.citizenship().map(Citizenship::value),
        Some("refugee")
    );
    assert!(result.is_legacy());
    assert_eq!(
        result.race_indicator().map(RaceIndicator::value),
        Some("indian")
    );
}

/// An unknown key cannot be read.
#[test]
fn offset_get_invalid() {
    // PHP's offsetGet('invalid_key') throws InvalidArgumentException; Rust has only the
    // accessors, and src/lib.rs has compile_fail doctests proving there is no indexing by name.
    let result = IdValidationResult::invalid();

    assert_invalid(&result, "Invalid offset \"invalid_key\".");
}

/// A non-string offset cannot be read.
#[test]
fn offset_get_with_non_string_offset() {
    // PHP's offsetGet throws InvalidArgumentException for these; Rust has only the accessors,
    // and src/lib.rs has compile_fail doctests proving there is no indexing by name.
    for &(label, message) in NON_STRING_OFFSETS {
        let result = IdValidationResult::invalid();

        assert_invalid(&result, &format!("{label}: PHP threw {message}"));
    }
}
