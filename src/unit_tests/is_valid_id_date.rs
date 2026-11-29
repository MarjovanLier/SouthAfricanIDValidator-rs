//! Port of the PHP test `tests/Unit/IsValidIDDateTest.php`: `is_valid_id_date` with valid and
//! invalid YYMMDD date portions.

use crate::is_valid_id_date;

/// The PHP data provider `provideValidIDDates`.
const VALID_ID_DATES: [&str; 6] = ["880101", "990101", "000229", "010101", "181229", "200229"];

/// The PHP data provider `provideInvalidIDDates`. The last two hold a NUL byte, on which PHP's
/// date parser throws, so they must be rejected before it runs.
const INVALID_ID_DATES: [&str; 13] = [
    "870230",
    "990230",
    "000230",
    "010299",
    "01013",
    "0110111",
    "170229",
    "180229",
    "190229",
    // Contains a non-digit character.
    "87023a",
    "a80101",
    "80\x0001",
    "800101\x00",
];

/// PHP's `substr($date, $offset, 2)`: up to two characters from `offset`.
fn part(date: &str, offset: usize) -> String {
    date.chars().skip(offset).take(2).collect()
}

/// Tests that every valid date portion passes validation.
#[test]
fn valid_id_dates() {
    for (data_set, date) in VALID_ID_DATES.into_iter().enumerate() {
        assert!(
            is_valid_id_date(date),
            "data set #{data_set}: Valid date must pass validation: {date} (YY={}, MM={}, DD={})",
            part(date, 0),
            part(date, 2),
            part(date, 4)
        );
    }
}

/// Tests that every invalid date portion fails validation.
#[test]
fn invalid_id_dates() {
    for (data_set, date) in INVALID_ID_DATES.into_iter().enumerate() {
        assert!(
            !is_valid_id_date(date),
            "data set #{data_set}: Invalid date must fail validation: {date:?} (YY={:?}, MM={:?}, DD={:?})",
            part(date, 0),
            part(date, 2),
            part(date, 4)
        );
    }
}
