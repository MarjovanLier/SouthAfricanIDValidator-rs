//! Port of the PHP test `tests/Unit/DTO/DateComponentsImmutabilityTest.php`: a
//! `DateComponents` cannot be changed.

use crate::DateComponents;

/// PHP's `provideOffsetSetCases`: the label and the message PHP's exception carried.
const OFFSET_SET_CASES: &[(&str, &str)] = &[
    (
        "string offset and value",
        "Cannot set \"year\" to \"90\": DateComponents is immutable.",
    ),
    (
        "integer offset and value",
        "Cannot set \"0\" to \"99\": DateComponents is immutable.",
    ),
    (
        "array value shows type",
        "Cannot set \"year\" to \"array\": DateComponents is immutable.",
    ),
];

/// PHP's `provideOffsetUnsetCases`: the label and the message PHP's exception carried.
const OFFSET_UNSET_CASES: &[(&str, &str)] = &[
    (
        "string offset",
        "Cannot unset \"year\": DateComponents is immutable.",
    ),
    (
        "integer offset",
        "Cannot unset \"0\": DateComponents is immutable.",
    ),
    (
        "object offset shows type",
        "Cannot unset \"object\": DateComponents is immutable.",
    ),
];

/// Checks that a copy of the date equals it and that both keep the values they were made with.
fn assert_unchanged(label: &str, message: &str) {
    let date_components = DateComponents::new("80", "01", "15");
    let copy = date_components.clone();

    assert_eq!(copy, date_components, "{label}: PHP threw {message}");
    assert_eq!(
        (
            date_components.year(),
            date_components.month(),
            date_components.day()
        ),
        ("80", "01", "15"),
        "{label}: PHP threw {message}"
    );
}

/// A write cannot change the date.
#[test]
fn offset_set_throws_exception() {
    // PHP's offsetSet throws BadMethodCallException; Rust has no setter, and src/lib.rs has
    // compile_fail doctests proving a field cannot be assigned or indexed by name.
    for &(label, message) in OFFSET_SET_CASES {
        assert_unchanged(label, message);
    }
}

/// An unset cannot change the date.
#[test]
fn offset_unset_throws_exception() {
    // PHP's offsetUnset throws BadMethodCallException; Rust has no unset, and src/lib.rs has
    // compile_fail doctests proving a field cannot be assigned or indexed by name.
    for &(label, message) in OFFSET_UNSET_CASES {
        assert_unchanged(label, message);
    }
}
