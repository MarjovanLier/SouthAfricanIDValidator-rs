//! Port of the PHP test `tests/Unit/ExtractDateComponentsTest.php`: `extract_date_components`.

use crate::extract_date_components;

/// Asserts that `id_number` gives the expected year, month and day.
fn assert_components(id_number: &str, year: &str, month: &str, day: &str) {
    let result = extract_date_components(id_number)
        .unwrap_or_else(|| panic!("Should return array for ID {id_number}"));

    assert_eq!(result.year(), year, "Year mismatch for ID {id_number}");
    assert_eq!(result.month(), month, "Month mismatch for ID {id_number}");
    assert_eq!(result.day(), day, "Day mismatch for ID {id_number}");
}

/// Tests `extract_date_components` with a valid ID.
#[test]
fn extract_date_components_with_valid_id() {
    assert_components("8001015009087", "80", "01", "01");
}

/// Tests `extract_date_components` with different valid dates.
#[test]
fn extract_date_components_with_various_dates() {
    let test_cases = [
        // End of year.
        ("9912315009089", "99", "12", "31"),
        // Leap year.
        ("0002295009084", "00", "02", "29"),
        // Mid-year.
        ("5006155009086", "50", "06", "15"),
    ];

    for (id_number, year, month, day) in test_cases {
        assert_components(id_number, year, month, day);
    }
}

/// Tests `extract_date_components` with an invalid date (the 32nd day).
#[test]
fn extract_date_components_with_invalid_date() {
    assert_eq!(
        extract_date_components("8001325009089"),
        None,
        "Should return null for invalid date"
    );
}

/// Tests `extract_date_components` with an invalid month.
#[test]
fn extract_date_components_with_invalid_month() {
    assert_eq!(
        extract_date_components("8013015009081"),
        None,
        "Should return null for invalid month"
    );
}

/// Tests `extract_date_components` with 29 February in a non-leap year: 1801, 1901 and 2001
/// are none of them leap years.
#[test]
fn extract_date_components_with_invalid_leap_day() {
    assert_eq!(
        extract_date_components("0102295009088"),
        None,
        "Should return null for Feb 29 in non-leap year"
    );
}

/// Tests `extract_date_components` with 29 February in a leap year: 2000 is one.
#[test]
fn extract_date_components_with_valid_leap_day() {
    assert_components("0002295009084", "00", "02", "29");
}

/// Tests `extract_date_components` with an invalid ID length.
#[test]
fn extract_date_components_with_invalid_length() {
    assert_eq!(
        extract_date_components("800101"),
        None,
        "Should return null for invalid length"
    );
}

/// Tests `extract_date_components` with non-numeric characters.
#[test]
fn extract_date_components_with_non_digits() {
    assert_components("80-01-01 5009-087", "80", "01", "01");
}

/// Tests that `extract_date_components` preserves leading zeros.
#[test]
fn extract_date_components_keeps_leading_zeros() {
    assert_components("0501055009088", "05", "01", "05");
}
