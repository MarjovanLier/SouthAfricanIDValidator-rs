//! Port of the PHP test `tests/Unit/EscapedMutationTargetingTest.php`: kills escaped return
//! removals in the date length check, the century check and number sanitisation.

use crate::{is_valid_id_date, sanitise};

/// Leap dates that are valid in the 1800s must be valid.
#[test]
fn valid_eighteen_hundreds_leap_dates() {
    for leap_date in ["880229", "920229", "960229"] {
        assert!(
            is_valid_id_date(leap_date),
            "Date {leap_date} should be valid (1800s interpretation: 18{leap_date})"
        );
    }
}

/// Clean digit strings come back from `sanitise` unchanged.
#[test]
fn sanitize_number_early_return_for_clean_digits() {
    let clean_digit_strings = [
        "0",
        "123456789",
        "0000000000000",
        "9876543210123",
        "1357924680135",
    ];

    for clean in clean_digit_strings {
        assert_eq!(
            sanitise(clean),
            clean,
            "Clean number '{clean}' should be returned unchanged via early return"
        );
    }

    assert_eq!(sanitise(""), "", "Empty string should be handled correctly");
}

/// Wrong-length dates are rejected in the 1800s and 1900s date check.
#[test]
fn eighteen_hundreds_date_length_validation() {
    let invalid_length_dates = [
        "",
        "1",
        "12",
        "123",
        "1234",
        "12345",
        "1234567",
        "12345678",
        "123456789",
    ];

    for date in invalid_length_dates {
        assert!(
            !is_valid_id_date(date),
            "Date '{date}' (length {}) should return false due to invalid length",
            date.len()
        );
    }

    assert!(
        is_valid_id_date("880101"),
        "Valid length date 880101 should work for 1800s validation"
    );
}

/// Wrong-length dates are rejected in the 2000s date check.
#[test]
fn two_thousands_date_length_validation() {
    let invalid_length_dates = [
        "",
        "0",
        "00",
        "000",
        "0000",
        "00000",
        "0000000",
        "00000000",
        "000000000",
    ];

    for date in invalid_length_dates {
        assert!(
            !is_valid_id_date(date),
            "Date '{date}' (length {}) should return false due to invalid length",
            date.len()
        );
    }

    assert!(
        is_valid_id_date("000101"),
        "Valid length date 000101 should work for 2000s validation"
    );
}

/// Every length other than 6 is rejected at once.
#[test]
fn id_date_length_validation_comprehensive() {
    let length_tests = [
        ("", 0),
        ("1", 1),
        ("12", 2),
        ("123", 3),
        ("1234", 4),
        ("12345", 5),
        ("1234567", 7),
        ("12345678", 8),
        ("123456789", 9),
        ("1234567890", 10),
    ];

    for (input, length) in length_tests {
        assert_eq!(input.len(), length, "{input}");
        assert!(
            !is_valid_id_date(input),
            "Input '{input}' (length {length}) should be rejected by length validation"
        );
    }

    assert!(
        is_valid_id_date("880101"),
        "Valid 6-character date should pass length validation"
    );
}
