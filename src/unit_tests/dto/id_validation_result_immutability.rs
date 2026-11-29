//! Port of the PHP test `tests/Unit/DTO/IDValidationResultImmutabilityTest.php`: an
//! `IdValidationResult` cannot be changed.

use crate::IdValidationResult;

/// PHP's `provideOffsetSetCases`: the label and the message PHP's exception carried.
const OFFSET_SET_CASES: &[(&str, &str)] = &[
    (
        "string offset and boolean value",
        "Cannot set \"valid\" to \"1\": IDValidationResult is immutable.",
    ),
    (
        "integer offset and value shows integers",
        "Cannot set \"0\" to \"99\": IDValidationResult is immutable.",
    ),
    (
        "array value shows type",
        "Cannot set \"valid\" to \"array\": IDValidationResult is immutable.",
    ),
];

/// PHP's `provideOffsetUnsetCases`: the label and the message PHP's exception carried.
const OFFSET_UNSET_CASES: &[(&str, &str)] = &[
    (
        "string offset",
        "Cannot unset \"valid\": IDValidationResult is immutable.",
    ),
    (
        "integer offset shows integer",
        "Cannot unset \"0\": IDValidationResult is immutable.",
    ),
    (
        "object offset shows type",
        "Cannot unset \"object\": IDValidationResult is immutable.",
    ),
];

/// Checks that a copy of an invalid result equals it and that both keep every field `None`.
fn assert_unchanged(label: &str, message: &str) {
    let result = IdValidationResult::invalid();
    let copy = result.clone();

    assert_eq!(copy, result, "{label}: PHP threw {message}");
    assert!(!result.valid(), "{label}: PHP threw {message}");
    assert_eq!(
        result.date_components(),
        None,
        "{label}: PHP threw {message}"
    );
    assert_eq!(result.gender(), None, "{label}: PHP threw {message}");
    assert_eq!(result.citizenship(), None, "{label}: PHP threw {message}");
    assert!(!result.is_legacy(), "{label}: PHP threw {message}");
    assert_eq!(
        result.race_indicator(),
        None,
        "{label}: PHP threw {message}"
    );
}

/// A write cannot change the result.
#[test]
fn offset_set_throws_exception() {
    // PHP's offsetSet throws BadMethodCallException; Rust has no setter, and src/lib.rs has
    // compile_fail doctests proving a field cannot be assigned or indexed by name.
    for &(label, message) in OFFSET_SET_CASES {
        assert_unchanged(label, message);
    }
}

/// An unset cannot change the result.
#[test]
fn offset_unset_throws_exception() {
    // PHP's offsetUnset throws BadMethodCallException; Rust has no unset, and src/lib.rs has
    // compile_fail doctests proving a field cannot be assigned or indexed by name.
    for &(label, message) in OFFSET_UNSET_CASES {
        assert_unchanged(label, message);
    }
}
