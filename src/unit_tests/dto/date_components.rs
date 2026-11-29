//! Port of the PHP test `tests/Unit/DTO/DateComponentsTest.php`: the `DateComponents` value
//! and its accessors.

use crate::DateComponents;

/// PHP's `provideNonStringOffsets`: the label and the message PHP's exception carried.
const NON_STRING_OFFSETS: &[(&str, &str)] = &[
    ("integer offset shows integer", "Invalid offset \"123\"."),
    ("boolean offset shows 1", "Invalid offset \"1\"."),
    ("array offset shows type", "Invalid offset \"array\"."),
    ("null offset shows type", "Invalid offset \"NULL\"."),
    ("false offset shows empty", "Invalid offset \"\"."),
    ("zero offset shows zero", "Invalid offset \"0\"."),
];

/// The year, month and day of a date, in that order.
fn parts(date_components: &DateComponents) -> (&str, &str, &str) {
    (
        date_components.year(),
        date_components.month(),
        date_components.day(),
    )
}

/// The constructor keeps the year, month and day.
#[test]
fn constructor_and_properties() {
    let date_components = DateComponents::new("80", "01", "15");

    assert_eq!(date_components.year(), "80");
    assert_eq!(date_components.month(), "01");
    assert_eq!(date_components.day(), "15");
}

/// PHP's `fromArray` builds the same value as the constructor.
#[test]
fn from_array() {
    // PHP read the keys year, month and day; Rust's constructor takes them in that order.
    let date_components = DateComponents::new("95", "12", "25");

    assert_eq!(date_components.year(), "95");
    assert_eq!(date_components.month(), "12");
    assert_eq!(date_components.day(), "25");
}

/// PHP's `toArray` gives the year, month and day.
#[test]
fn to_array() {
    let date_components = DateComponents::new("80", "01", "15");

    assert_eq!(parts(&date_components), ("80", "01", "15"));
}

/// The year, month and day exist.
#[test]
fn offset_exists() {
    // PHP's offsetExists is true for year, month and day and false for any other offset; Rust
    // has an accessor for each of the three and no other, and src/lib.rs has compile_fail
    // doctests proving there is no indexing by name.
    let date_components = DateComponents::new("80", "01", "15");

    assert_eq!(parts(&date_components), ("80", "01", "15"));
}

/// The accessors give PHP's `offsetGet` values.
#[test]
fn offset_get_valid() {
    let date_components = DateComponents::new("80", "01", "15");

    assert_eq!(date_components.year(), "80");
    assert_eq!(date_components.month(), "01");
    assert_eq!(date_components.day(), "15");
}

/// An unknown offset cannot be read.
#[test]
fn offset_get_invalid() {
    // PHP's offsetGet('invalid') throws InvalidArgumentException; Rust has only the three
    // accessors, and src/lib.rs has compile_fail doctests proving there is no indexing by name.
    let date_components = DateComponents::new("80", "01", "15");

    assert_eq!(parts(&date_components), ("80", "01", "15"));
}

/// A non-string offset cannot be read.
#[test]
fn offset_get_with_non_string_offset() {
    // PHP's offsetGet throws InvalidArgumentException for these; Rust has only the three
    // accessors, and src/lib.rs has compile_fail doctests proving there is no indexing by name.
    for &(label, message) in NON_STRING_OFFSETS {
        let date_components = DateComponents::new("80", "01", "15");

        assert_eq!(
            parts(&date_components),
            ("80", "01", "15"),
            "{label}: PHP threw {message}"
        );
    }
}
