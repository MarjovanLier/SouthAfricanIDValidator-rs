//! Port of the PHP test `tests/Unit/IsValidLuhnChecksumTest.php`: the Luhn checksum validation
//! (`luhn::is_valid`).

use crate::luhn::is_valid;

/// The PHP data provider `provideValidLuhnNumbers`.
const VALID_LUHN_NUMBERS: [&str; 19] = [
    "1234567812345670",
    "26",
    "34",
    "42",
    "59",
    "67",
    "75",
    "83",
    "91",
    "109",
    "117",
    "125",
    "133",
    "141",
    "158",
    "166",
    "174",
    "182",
    "190",
];

/// The PHP data provider `provideInvalidLuhnNumbers`.
const INVALID_LUHN_NUMBERS: [&str; 37] = [
    "1234567812345678",
    "0a027398714",
    "79927a398714",
    "a123456781234567",
    "123456781234567a",
    "25",
    "1",
    "2",
    "3",
    "4",
    "5",
    "6",
    "7",
    "8",
    "9",
    "10",
    "11",
    "12",
    "13",
    "14",
    "15",
    "16",
    "17",
    "19",
    "20",
    "21",
    "191",
    "192",
    "193",
    "194",
    "195",
    "196",
    "197",
    "198",
    "199",
    "241",
    "242",
];

/// The PHP data provider `provideDescribedValidNumbers`: number and description.
const DESCRIBED_VALID_NUMBERS: [(&str, &str); 5] = [
    ("1234567812345670", "Valid Luhn number with even digits"),
    // Edge cases and specific tests.
    ("0", "Minimum valid Luhn number"),
    ("18", "Valid Luhn number, testing edge case"),
    ("79927398713", "Testing PlusEqual mutation"),
    ("091", "Testing ExactDoublingToNine mutation"),
];

/// The PHP data provider `provideDescribedInvalidNumbers`: number and description.
const DESCRIBED_INVALID_NUMBERS: [(&str, &str); 4] = [
    // Invalid Luhn numbers.
    ("79927398714", "Classic invalid Luhn number"),
    ("1234567812345678", "Invalid Luhn number with even digits"),
    // Other specific cases.
    ("123abc", "Non-numeric string expected to fail"),
    ("4561231231234", "Invalid number expected to fail"),
];

/// Tests the Luhn validation with valid Luhn numbers.
#[test]
fn valid_luhn_numbers() {
    for (data_set, number) in VALID_LUHN_NUMBERS.into_iter().enumerate() {
        assert!(
            is_valid(number),
            "data set #{data_set}: Number '{number}' must pass Luhn checksum validation as it is a valid Luhn number"
        );
    }
}

/// Tests the Luhn validation with invalid Luhn numbers.
#[test]
fn invalid_luhn_numbers() {
    for (data_set, number) in INVALID_LUHN_NUMBERS.into_iter().enumerate() {
        assert!(
            !is_valid(number),
            "data set #{data_set}: Number '{number}' must fail Luhn checksum validation as it is an invalid Luhn number"
        );
    }
}

/// Tests the Luhn validation with valid Luhn numbers, to catch a mutation of PHP's integer cast.
#[test]
fn valid_luhn_numbers_with_cast_int_mutation() {
    for (data_set, number) in VALID_LUHN_NUMBERS.into_iter().enumerate() {
        assert!(
            is_valid(number),
            "data set #{data_set}: Number '{number}' must be valid. Failure may indicate issues with integer casting."
        );
    }
}

/// Tests a number where string concatenation instead of arithmetic addition would fail the
/// Luhn check: a valid Visa credit card number.
#[test]
fn string_digits_are_summed_as_integers() {
    assert!(
        is_valid("4111111111111111"),
        "Failed to handle string digits as integers correctly."
    );
}

/// Tests the Luhn validation with described numbers that must pass.
#[test]
fn described_valid_number() {
    for (number, description) in DESCRIBED_VALID_NUMBERS {
        assert!(
            is_valid(number),
            "Test case '{description}' failed. Expected 'true'."
        );
    }
}

/// Tests the Luhn validation with described numbers that must fail.
#[test]
fn described_invalid_number() {
    for (number, description) in DESCRIBED_INVALID_NUMBERS {
        assert!(
            !is_valid(number),
            "Test case '{description}' failed. Expected 'false'."
        );
    }
}
