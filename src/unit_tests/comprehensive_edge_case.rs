//! Port of the PHP test `tests/Unit/ComprehensiveEdgeCaseTest.php`: date boundary conditions
//! of complete identity numbers.

use crate::{Validity, luhn_id_validate};

/// Century boundary prefixes, each valid once its check digit is added.
const CENTURY_BOUNDARY_CASES: &[(&str, &str)] = &[
    (
        "991231500000",
        "ID with year 99 on 31 December must validate (could be 1899 or 1999)",
    ),
    (
        "990101500000",
        "ID with year 99 on 1 January must validate (could be 1899 or 1999)",
    ),
    (
        "000101000000",
        "ID with year 00 on 1 January must validate (could be 1900 or 2000)",
    ),
    (
        "001231000000",
        "ID with year 00 on 31 December must validate (could be 1900 or 2000)",
    ),
    // A fixed year (2026), not the clock, as in PHP.
    ("260101500000", "ID with year 26 on 1 January must validate"),
    (
        "261231500000",
        "ID with year 26 on 31 December must validate",
    ),
];

/// Leap day prefixes, with the expected result once the check digit is added.
const LEAP_YEAR_CASES: &[(&str, Validity, &str)] = &[
    (
        "000229500000",
        Validity::Valid,
        "ID with 29 February 2000 must validate (leap year divisible by 400)",
    ),
    (
        "960229500000",
        Validity::Valid,
        "ID with 29 February 1996 must validate (regular leap year)",
    ),
    (
        "040229500000",
        Validity::Valid,
        "ID with 29 February 2004 must validate (regular leap year)",
    ),
    (
        "200229500000",
        Validity::Valid,
        "ID with 29 February 2020 must validate (regular leap year)",
    ),
    (
        "010229500000",
        Validity::Invalid,
        "ID with 29 February 2001 must fail validation (not a leap year)",
    ),
    (
        "030229500000",
        Validity::Invalid,
        "ID with 29 February 2003 must fail validation (not a leap year)",
    ),
];

/// Month boundary prefixes, with the expected result once the check digit is added.
const MONTH_BOUNDARY_CASES: &[(&str, Validity, &str)] = &[
    (
        "900131500000",
        Validity::Valid,
        "ID with 31 January must be recognised as valid date",
    ),
    (
        "900331500000",
        Validity::Valid,
        "ID with 31 March must be recognised as valid date",
    ),
    (
        "900531500000",
        Validity::Valid,
        "ID with 31 May must be recognised as valid date",
    ),
    (
        "900731500000",
        Validity::Valid,
        "ID with 31 July must be recognised as valid date",
    ),
    (
        "900831500000",
        Validity::Valid,
        "ID with 31 August must be recognised as valid date",
    ),
    (
        "901031500000",
        Validity::Valid,
        "ID with 31 October must be recognised as valid date",
    ),
    (
        "901231500000",
        Validity::Valid,
        "ID with 31 December must be recognised as valid date",
    ),
    (
        "900430500000",
        Validity::Valid,
        "ID with 30 April must be recognised as valid date",
    ),
    (
        "900630500000",
        Validity::Valid,
        "ID with 30 June must be recognised as valid date",
    ),
    (
        "900930500000",
        Validity::Valid,
        "ID with 30 September must be recognised as valid date",
    ),
    (
        "901130500000",
        Validity::Valid,
        "ID with 30 November must be recognised as valid date",
    ),
    (
        "900431500000",
        Validity::Invalid,
        "ID with 31 April must fail validation as April only has 30 days",
    ),
    (
        "900631500000",
        Validity::Invalid,
        "ID with 31 June must fail validation as June only has 30 days",
    ),
    (
        "900931500000",
        Validity::Invalid,
        "ID with 31 September must fail validation as September only has 30 days",
    ),
    (
        "901131500000",
        Validity::Invalid,
        "ID with 31 November must fail validation as November only has 30 days",
    ),
];

/// Prefixes with years that could be in the 1800s, each valid once its check digit is added.
const HISTORICAL_CASES: &[(&str, &str)] = &[
    (
        "950524500000",
        "ID with year 95 must be recognised as valid (could represent 1895 or 1995)",
    ),
    (
        "960101500000",
        "ID with year 96 must be recognised as valid (could represent 1896 or 1996)",
    ),
    (
        "970101500000",
        "ID with year 97 must be recognised as valid (could represent 1897 or 1997)",
    ),
];

/// Prefixes with an invalid month or day, each invalid once its check digit is added.
const INVALID_DATE_CASES: &[(&str, &str)] = &[
    (
        "900001500000",
        "ID with month 00 must fail validation as months range from 01 to 12",
    ),
    (
        "901301500000",
        "ID with month 13 must fail validation as months range from 01 to 12",
    ),
    (
        "900100500000",
        "ID with day 00 must fail validation as days start from 01",
    ),
    (
        "900132500000",
        "ID with day 32 must fail validation as no month has 32 days",
    ),
];

/// The Luhn check digit that makes a 12-digit prefix a valid number, computed here without
/// the library so the tests do not trust the code under test. As PHP's `(int)` cast does, a
/// character that is not a digit counts as 0.
///
/// # Panics
///
/// When the prefix is not 12 bytes long, where PHP throws `InvalidArgumentException`.
pub(super) fn check_digit_for(prefix: &str) -> u8 {
    assert_eq!(prefix.len(), 12, "Prefix must be exactly 12 digits");

    let mut sum = 0;
    let mut double = true;
    for character in prefix.chars().rev() {
        let mut digit = character.to_digit(10).unwrap_or(0);
        if double {
            digit *= 2;
            if digit >= 10 {
                digit -= 9;
            }
        }

        sum += digit;
        double = !double;
    }

    u8::try_from((10 - (sum % 10)) % 10).unwrap()
}

/// The prefix with its check digit appended.
pub(super) fn complete(prefix: &str) -> String {
    format!("{prefix}{}", check_digit_for(prefix))
}

/// Years 99, 00 and 26 validate on the first and last day of the year.
#[test]
fn century_boundary_validation() {
    for &(prefix, message) in CENTURY_BOUNDARY_CASES {
        assert_eq!(
            luhn_id_validate(&complete(prefix)),
            Validity::Valid,
            "{message}"
        );
    }
}

/// 29 February validates in leap years only, the century rule included.
#[test]
fn leap_year_validation() {
    for &(prefix, expected, message) in LEAP_YEAR_CASES {
        assert_eq!(luhn_id_validate(&complete(prefix)), expected, "{message}");
    }
}

/// The last day of each month validates, and day 31 of a 30-day month does not.
#[test]
fn month_boundary_dates() {
    for &(prefix, expected, message) in MONTH_BOUNDARY_CASES {
        assert_eq!(luhn_id_validate(&complete(prefix)), expected, "{message}");
    }
}

/// Years that could be in the 1800s validate.
#[test]
fn historical_dates() {
    for &(prefix, message) in HISTORICAL_CASES {
        assert_eq!(
            luhn_id_validate(&complete(prefix)),
            Validity::Valid,
            "{message}"
        );
    }
}

/// Month 00 and 13 and day 00 and 32 fail.
#[test]
fn invalid_date_components() {
    for &(prefix, message) in INVALID_DATE_CASES {
        assert_eq!(
            luhn_id_validate(&complete(prefix)),
            Validity::Invalid,
            "{message}"
        );
    }
}

/// A date after the day the PHP test was written (30 November 2026, fixed rather than read
/// from the clock) gives a valid or invalid result, never PHP's `null`.
#[test]
fn future_date_handling() {
    let year = "26";
    let month = "11";
    let day = "30";
    let prefix = format!("{year}{month}{day}500000");

    let result = luhn_id_validate(&complete(&prefix));
    assert!(
        matches!(result, Validity::Valid | Validity::Invalid),
        "ID with future date {year}{month}{day} must return boolean result, not null, as it could be interpreted as a past century date"
    );
}
