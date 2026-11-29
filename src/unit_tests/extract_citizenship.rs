//! Port of the PHP test `tests/Unit/ExtractCitizenshipTest.php`: `extract_citizenship`.

use crate::{Citizenship, extract_citizenship};

/// The citizenship backing value that PHP's `extractCitizenship` returns, or `None`.
fn citizenship_value(id_number: &str) -> Option<&'static str> {
    extract_citizenship(id_number).map(Citizenship::value)
}

/// Tests `extract_citizenship` with a South African citizen (0).
#[test]
fn extract_citizenship_for_south_african() {
    assert_eq!(
        citizenship_value("8001015009087"),
        Some("south_african_citizen"),
        "Should identify SA citizen"
    );
}

/// Tests `extract_citizenship` with a permanent resident (1).
#[test]
fn extract_citizenship_with_permanent_resident() {
    assert_eq!(
        citizenship_value("8001015009186"),
        Some("permanent_resident"),
        "Should identify permanent resident"
    );
}

/// Tests `extract_citizenship` with a refugee (2).
#[test]
fn extract_citizenship_with_refugee() {
    assert_eq!(
        citizenship_value("8001015009285"),
        Some("refugee"),
        "Should identify refugee"
    );
}

/// Tests `extract_citizenship` with an invalid citizenship digit (3).
#[test]
fn extract_citizenship_with_invalid_digit() {
    assert_eq!(
        citizenship_value("8001015009387"),
        None,
        "Should return null for invalid citizenship digit"
    );
}

/// Tests `extract_citizenship` with every other invalid citizenship digit (4-9).
#[test]
fn extract_citizenship_with_every_invalid_digit() {
    for digit in ["4", "5", "6", "7", "8", "9"] {
        assert_eq!(
            citizenship_value(&format!("8001015009{digit}87")),
            None,
            "Citizenship digit {digit} should return null"
        );
    }
}

/// Tests that `extract_citizenship` reads only the citizenship digit and does not validate the
/// ID: a bad checksum still gives the citizenship.
#[test]
fn extract_citizenship_does_not_validate() {
    assert_eq!(
        citizenship_value("8001015009180"),
        Some("permanent_resident")
    );
}

/// Tests `extract_citizenship` with an invalid ID length.
#[test]
fn extract_citizenship_with_invalid_length() {
    assert_eq!(
        citizenship_value("123456789"),
        None,
        "Should return null for invalid length"
    );
}

/// Tests `extract_citizenship` with non-numeric characters.
#[test]
fn extract_citizenship_with_non_digits() {
    assert_eq!(
        citizenship_value("80-01-01 5009-087"),
        Some("south_african_citizen"),
        "Should extract citizenship after sanitisation"
    );
}

/// Tests `extract_citizenship` with all valid citizenship values.
#[test]
fn extract_citizenship_with_all_valid_values() {
    let test_cases = [
        ("8001015009087", "south_african_citizen", "0"),
        ("8001015009186", "permanent_resident", "1"),
        ("8001015009285", "refugee", "2"),
    ];

    for (id, expected, digit) in test_cases {
        assert_eq!(
            citizenship_value(id),
            Some(expected),
            "Citizenship digit {digit} should map to {expected}"
        );
    }
}
