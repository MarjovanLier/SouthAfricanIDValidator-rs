//! Port of the PHP test `tests/Unit/DateConcatenationMutationTest.php`: a YYMMDD date is
//! checked with a century prefix.

use crate::is_valid_id_date;

/// Leap days valid in every century the validator tries.
const LEAP_YEAR_DATES: &[&str] = &[
    "000229", "040229", "080229", "120229", "160229", "200229", "240229",
];

/// 29 February in years that are not leap years in any of those centuries.
const NON_LEAP_DATES: &[&str] = &["010229", "020229", "030229"];

/// A 1800s date validates with its century prefix.
#[test]
fn removing_eighteen_prefix_breaks_validation() {
    assert!(
        is_valid_id_date("850315"),
        "Expected 850315 to be valid when prefixed with century"
    );
}

/// A 1900s date validates with its century prefix.
#[test]
fn removing_nineteen_prefix_breaks_validation() {
    assert!(
        is_valid_id_date("900315"),
        "Expected 900315 to be valid when prefixed with century"
    );
}

/// An eight-character date fails the length check, and the six-character form validates.
#[test]
fn date_without_century_prefix_is_invalid() {
    assert!(
        !is_valid_id_date("19850315"),
        "Expected 8-character date to fail validation"
    );
    assert!(
        is_valid_id_date("850315"),
        "Expected 6-digit date to be valid with century prefix"
    );
}

/// A six-character date validates.
#[test]
fn date_only_valid_in_eighteenth_century() {
    assert!(
        is_valid_id_date("850315"),
        "Expected 6-character date string to be valid"
    );
}

/// Leap days validate and 29 February of other years does not.
#[test]
fn leap_year_dates_across_centuries() {
    for &date in LEAP_YEAR_DATES {
        assert!(
            is_valid_id_date(date),
            "Expected leap year date {date} to be valid"
        );
    }

    for &date in NON_LEAP_DATES {
        assert!(
            !is_valid_id_date(date),
            "Expected non-leap year date {date} to be invalid"
        );
    }
}
