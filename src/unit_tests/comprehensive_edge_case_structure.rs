//! Port of the PHP test `tests/Unit/ComprehensiveEdgeCaseStructureTest.php`: gender,
//! citizenship, race indicator, length, formatting and checksum edge cases.

use super::comprehensive_edge_case::complete;
use crate::{Validity, luhn_id_validate};

/// Gender boundary prefixes, each valid once its check digit is added.
const GENDER_BOUNDARY_CASES: &[(&str, &str)] = &[
    (
        "900101000000",
        "ID with minimum female gender code (0000) must be recognised as valid",
    ),
    (
        "900101499900",
        "ID with maximum female gender code (4999) must be recognised as valid",
    ),
    (
        "900101500000",
        "ID with minimum male gender code (5000) must be recognised as valid",
    ),
    (
        "900101999900",
        "ID with maximum male gender code (9999) must be recognised as valid",
    ),
];

/// Citizenship prefixes, with the expected result once the check digit is added.
const CITIZENSHIP_CASES: &[(&str, Validity, &str)] = &[
    (
        "900101500000",
        Validity::Valid,
        "ID with citizenship digit 0 (South African citizen) must be recognised as valid",
    ),
    (
        "900101500010",
        Validity::Valid,
        "ID with citizenship digit 1 (permanent resident) must be recognised as valid",
    ),
    (
        "900101500020",
        Validity::Valid,
        "ID with citizenship digit 2 (refugee) must be recognised as valid",
    ),
    (
        "900101500030",
        Validity::InvalidCitizenship,
        "ID with invalid citizenship digit 3 must return null to indicate constraint violation",
    ),
    (
        "900101500040",
        Validity::InvalidCitizenship,
        "ID with invalid citizenship digit 4 must return null to indicate constraint violation",
    ),
];

/// Formatted and unformatted forms of one valid number.
const SANITISATION_CASES: &[(&str, &str)] = &[
    (
        "800101-5009 087",
        "ID with hyphens and spaces must be sanitised and recognised as valid",
    ),
    (
        "8001015009087",
        "Same ID without formatting must be recognised as valid",
    ),
    (
        "80 01 01 5009 087",
        "ID with spaces between groups must be sanitised and recognised as valid",
    ),
    (
        "80-01-01-5009-087",
        "ID with hyphens between all groups must be sanitised and recognised as valid",
    ),
];

/// Numbers of 12, 14 and 13 digits, with the expected result.
const LENGTH_CASES: &[(&str, Validity, &str)] = &[
    (
        "800101500908",
        Validity::Invalid,
        "ID with 12 digits must fail validation as South African IDs require exactly 13 digits",
    ),
    (
        "80010150090877",
        Validity::Invalid,
        "ID with 14 digits must fail validation as South African IDs require exactly 13 digits",
    ),
    (
        "8001015009087",
        Validity::Valid,
        "ID with exactly 13 digits must be recognised as having the correct length",
    ),
];

/// The lowest and highest female and male sequence numbers validate.
#[test]
fn gender_boundaries() {
    for &(prefix, message) in GENDER_BOUNDARY_CASES {
        assert_eq!(
            luhn_id_validate(&complete(prefix)),
            Validity::Valid,
            "{message}"
        );
    }
}

/// Citizenship digits 0 to 2 validate, and 3 and 4 give PHP's `null` result.
#[test]
fn citizenship_values() {
    for &(prefix, expected, message) in CITIZENSHIP_CASES {
        assert_eq!(luhn_id_validate(&complete(prefix)), expected, "{message}");
    }
}

/// Every race indicator from 0 to 9 validates.
#[test]
fn race_indicator_values() {
    for race in 0..=9 {
        let id_number = complete(&format!("90010150000{race}"));
        assert_eq!(
            luhn_id_validate(&id_number),
            Validity::Valid,
            "Failed for race indicator: {race}, ID: {id_number}"
        );
    }
}

/// Spaces and hyphens are removed before validation.
#[test]
fn input_sanitization() {
    for &(input, message) in SANITISATION_CASES {
        assert_eq!(luhn_id_validate(input), Validity::Valid, "{message}");
    }
}

/// Only 13 digits validate.
#[test]
fn length_validation() {
    for &(input, expected, message) in LENGTH_CASES {
        assert_eq!(luhn_id_validate(input), expected, "{message}");
    }
}

/// A check digit of 0 validates, and the two next check digits fail.
#[test]
fn luhn_checksum_edge_cases() {
    assert_eq!(
        luhn_id_validate(&complete("800101500000")),
        Validity::Valid,
        "ID with checksum digit 0 must be recognised as valid when Luhn algorithm produces 0"
    );

    let valid_id = complete("800101500908");
    let last_digit = valid_id
        .chars()
        .last()
        .and_then(|character| character.to_digit(10))
        .unwrap();
    let payload = valid_id.get(..12).unwrap();
    for wrong_checksum in [(last_digit + 1) % 10, (last_digit + 2) % 10] {
        assert_eq!(
            luhn_id_validate(&format!("{payload}{wrong_checksum}")),
            Validity::Invalid,
            "ID with incorrect checksum digit {wrong_checksum} must fail Luhn validation"
        );
    }
}
