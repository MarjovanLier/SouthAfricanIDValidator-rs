//! Ports the PHP `DateBoundaryValidationSpecialCaseTest`: date boundaries for leap years,
//! centuries, malformed dates and dates inside full identity numbers.

use south_african_id_validator::{
    Validity, extract_date_components, is_valid_id_date, luhn_id_validate,
};

/// The PHP `centuryBoundaryProvider` rows: label, date, whether it is valid, and description.
const CENTURY_BOUNDARIES: &[(&str, &str, bool, &str)] = &[
    (
        "year 00 Jan 01",
        "000101",
        true,
        "Year 00 is valid in 1800, 1900, and 2000",
    ),
    (
        "year 50 Jun 15",
        "500615",
        true,
        "Year 50 mid-century should be valid",
    ),
    (
        "year 99 Dec 31",
        "991231",
        true,
        "Year 99 end of year should be valid",
    ),
    (
        "year 99 Jan 01",
        "990101",
        true,
        "Year 99 start of year should be valid",
    ),
];

/// February 29 of year 00 is valid because 2000 is a leap year, although 1800 and 1900 are not.
#[test]
fn leap_year_february_boundaries() {
    assert!(
        is_valid_id_date("000229"),
        "Year 00 Feb 29 should be valid (2000 is a leap year)"
    );
    assert!(
        is_valid_id_date("040229"),
        "Year 04 Feb 29 should be valid (divisible by 4 is leap)"
    );
    assert!(
        !is_valid_id_date("010229"),
        "Year 01 Feb 29 should be invalid (not a leap year)"
    );
    assert!(
        is_valid_id_date("010228"),
        "Year 01 Feb 28 should always be valid"
    );
    assert!(
        !is_valid_id_date("000230"),
        "Feb 30 should never be valid, even in leap years"
    );
}

/// Each century boundary year gives the expected validity.
#[test]
fn century_boundaries() {
    for &(label, date, valid, description) in CENTURY_BOUNDARIES {
        assert_eq!(is_valid_id_date(date), valid, "{label}: {description}");
    }
}

/// A full identity number with an invalid date fails validation.
#[test]
fn date_validation_in_full_id_context() {
    assert_eq!(
        luhn_id_validate("9513015000080"),
        Validity::Invalid,
        "Full ID validation must reject IDs with invalid dates"
    );
    assert_eq!(
        luhn_id_validate("9502305000080"),
        Validity::Invalid,
        "Full ID validation must reject Feb 30"
    );
}

/// Date extraction gives `None` for a month or day of 00.
#[test]
fn date_extraction_for_invalid_dates() {
    assert_eq!(
        extract_date_components("9500015000080"),
        None,
        "extractDateComponents should return null for month 00"
    );
    assert_eq!(
        extract_date_components("9501005000080"),
        None,
        "extractDateComponents should return null for day 00"
    );
}

/// Dates that are too short, too long, empty or not all digits are invalid.
#[test]
fn malformed_date_strings() {
    for date in ["95011", "9501011", "", "95ab01", " 95011"] {
        assert!(!is_valid_id_date(date), "{date:?} must be invalid");
    }
}
