//! Port of the PHP test `tests/Unit/IsValidCitizenshipDigitTest.php`: only `'0'`, `'1'` and
//! `'2'` in the 11th position are accepted as a citizenship digit.

use crate::Citizenship;

/// Characters that must never be accepted as a citizenship digit.
const INVALID_CHARACTERS: [&str; 10] = ["3", "4", "5", "6", "7", "8", "9", "A", "B", "Z"];

/// PHP's `$number[10]`: the 11th character of an ASCII string.
fn eleventh_character(number: &str) -> &str {
    number
        .get(10..11)
        .expect("the number has an 11th character")
}

/// Tests that `'0'`, `'1'` and `'2'` in the 11th position are accepted.
#[test]
fn valid_eleventh_character() {
    for character in ["0", "1", "2"] {
        let number = format!("1234567890{character}");

        // PHP asserts an instance of Citizenship; Rust has the same as `Some`.
        assert!(
            Citizenship::from_digit(eleventh_character(&number)).is_some(),
            "Expected {character} to be a valid eleventh character"
        );
    }
}

/// Tests that any other digit or letter in the 11th position is rejected.
#[test]
fn invalid_eleventh_character() {
    for character in INVALID_CHARACTERS {
        let test_number = format!("1234567890{character}23");

        assert_eq!(
            Citizenship::from_digit(eleventh_character(&test_number)),
            None,
            "Expected {character} to be an invalid eleventh character"
        );
    }
}

/// Tests that the check works correctly with exactly 13 digits.
#[test]
fn valid_length_id_number() {
    assert_eq!(
        Citizenship::from_digit(eleventh_character("1234567890923")),
        None,
        "Expected ID with invalid citizenship digit (9) to be invalid"
    );
    assert!(
        Citizenship::from_digit(eleventh_character("1234567890023")).is_some(),
        "Expected ID with valid citizenship digit (0) to be valid"
    );
}

/// Tests that only the 11th character is read, not the 10th.
#[test]
fn distinguish_tenth_from_eleventh_character() {
    assert!(
        Citizenship::from_digit(eleventh_character("123456789X0")).is_some(),
        "Valid citizenship digit '0' at position 11 must pass: 123456789X0"
    );
}
