//! Port of the PHP test class `tests/Unit/LuhnIDValidateTest.php`: `luhn_id_validate` against
//! data sets of valid, invalid and wrongly formatted ID numbers.

use crate::{Validity, luhn_id_validate};

/// PHP `provideValidIDNumbers`: valid ID numbers (unkeyed, so labelled by index).
const VALID_ID_NUMBERS: &[&str] = &[
    "8701105800085",
    "3202295029085",
    "4806010046080",
    "3206015052087",
    "0809015019080",
];

/// PHP `provideInvalidIDNumbers`: invalid ID numbers (unkeyed, so labelled by index).
const INVALID_ID_NUMBERS: &[&str] = &["1234567890129", "9876543210186"];

/// PHP `provideInvalidFormatIDNumbers`: numbers with an all-zero date and an invalid
/// citizenship digit (unkeyed, so labelled by index; PHP lists each row twice).
const INVALID_FORMAT_ID_NUMBERS: &[&str] = &[
    "0000000000380",
    "0000000000480",
    "0000000000580",
    "0000000000680",
    "0000000000780",
    "0000000000880",
    "0000000000980",
    "0000000000380",
    "0000000000480",
    "0000000000580",
    "0000000000680",
    "0000000000780",
    "0000000000880",
    "0000000000980",
];

/// Valid ID numbers give `Valid`.
#[test]
fn valid_id_numbers() {
    for (index, id_number) in VALID_ID_NUMBERS.iter().enumerate() {
        assert_eq!(
            luhn_id_validate(id_number),
            Validity::Valid,
            "data set #{index}: ID number {id_number} should be valid as it conforms to all South African ID requirements",
        );
    }
}

/// Invalid ID numbers give `Invalid`.
#[test]
fn invalid_id_numbers() {
    for (index, id_number) in INVALID_ID_NUMBERS.iter().enumerate() {
        assert_eq!(
            luhn_id_validate(id_number),
            Validity::Invalid,
            "data set #{index}: ID number {id_number} should be invalid due to incorrect format or failed validation rules",
        );
    }
}

/// Numbers whose citizenship digit is 3 to 9 give `InvalidCitizenship` (PHP `null`).
#[test]
fn invalid_format_id_numbers() {
    for (index, id_number) in INVALID_FORMAT_ID_NUMBERS.iter().enumerate() {
        assert_eq!(
            luhn_id_validate(id_number),
            Validity::InvalidCitizenship,
            "data set #{index}: ID number {id_number} should return null due to invalid date format (all zeros)",
        );
    }
}
