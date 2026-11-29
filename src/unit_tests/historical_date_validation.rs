//! Port of the PHP test `tests/Unit/HistoricalDateValidationTest.php`: `is_valid_id_date`
//! accepts dates from the 1800s, 1900s and 2000s and applies the leap year rules.

use crate::is_valid_id_date;

/// The PHP data provider `provideHistoricalDates`: date, expected result and description.
const HISTORICAL_DATES: [(&str, bool, &str); 17] = [
    // Historical cases that should be valid.
    (
        "960314",
        true,
        "1896-03-14 should be valid (90-year-old in 1986)",
    ),
    (
        "950515",
        true,
        "1895-05-15 should be valid if within 130 years",
    ),
    (
        "940101",
        true,
        "1894-01-01 should be valid if within 130 years",
    ),
    // The library does not read the clock, so these dates are fixed: a date that is valid in
    // one century is valid whatever the current year.
    (
        "960101",
        true,
        "1896-01-01 (130 years before 2026) should be valid",
    ),
    ("920101", true, "920101 should be valid as 1892 or 1992"),
    ("900101", true, "900101 should be valid as 1890 or 1990"),
    ("990101", true, "990101 should be valid as 1899 or 1999"),
    // Invalid dates.
    ("000000", false, "Month and day cannot be 0"),
    ("001301", false, "Invalid month (13)"),
    ("000231", false, "Invalid day for February"),
    // 2000s dates.
    ("000101", true, "2000-01-01 should be valid"),
    ("010101", true, "2001-01-01 should be valid"),
    ("240101", true, "2024-01-01 should be valid"),
    // Leap year handling.
    ("000229", true, "2000-02-29 is valid (leap year)"),
    ("960229", true, "1896-02-29 is valid (leap year)"),
    ("010229", false, "2001-02-29 is invalid (not a leap year)"),
    ("970229", false, "1897-02-29 is invalid (not a leap year)"),
];

/// Tests that historical dates are correctly validated. The 13-digit ID system was introduced in
/// 1980 with the green ID book for all citizens, including adults born in the 1800s.
#[test]
fn historical_date_validation() {
    for (data_set, (date, expected, description)) in HISTORICAL_DATES.into_iter().enumerate() {
        assert_eq!(
            is_valid_id_date(date),
            expected,
            "data set #{data_set}: {description}"
        );
    }
}

/// Tests a date in the 1890s, so removing the 1800s century would break validation.
#[test]
fn eighteen_hundreds_specific_date() {
    assert!(
        is_valid_id_date("951231"),
        "Expected 951231 to be valid as it could be 1895-12-31"
    );
}

/// Tests specific historical scenarios mentioned in the research.
#[test]
fn specific_historical_scenarios() {
    assert!(
        is_valid_id_date("960314"),
        "Date 960314 (could be 1896 or 1996) should be valid"
    );
    // A calendar date in any of the centuries is accepted, whatever the current year.
    assert!(
        is_valid_id_date("500101"),
        "500101 should be valid as 1850, 1950 or 2050"
    );
}

/// Tests century determination: the same YY can stand for different centuries.
#[test]
fn century_determination() {
    assert!(
        is_valid_id_date("950101"),
        "950101 should be valid as 1895, 1995 or 2095"
    );
    // 50 years before 2026, a fixed year because the library does not read the clock.
    assert!(
        is_valid_id_date("760101"),
        "Date from 50 years before 2026 should be valid"
    );
}

/// Tests 29 February 1900, which was not a leap year: 000229 is still valid as 2000-02-29,
/// because a date valid in any century is accepted.
#[test]
fn february29_in1900_non_leap_century_year() {
    assert!(
        is_valid_id_date("000229"),
        "000229 should be valid as 2000-02-29 (2000 is a leap year)"
    );
}

/// Tests that 29 February 2100 is rejected (2100 will not be a leap year).
#[test]
fn future_non_leap_century_year2100() {
    assert!(
        !is_valid_id_date("100229"),
        "100229 should be invalid (2100-02-29, 2100 is not a leap year)"
    );
}

/// Tests impossibly old dates (150+ years): the validator checks the format only and does not
/// enforce age limits.
#[test]
fn impossibly_old_dates() {
    assert!(
        is_valid_id_date("750101"),
        "750101 is accepted as 1875-01-01 (validator does not enforce age limits)"
    );
}
