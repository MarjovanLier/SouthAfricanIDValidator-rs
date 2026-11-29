//! Port of the PHP test class `tests/Unit/LuhnIDValidateInputTest.php`: how `luhn_id_validate`
//! treats non-numeric characters and formatted input.

use crate::{Validity, luhn_id_validate};

/// A non-numeric character at the 11th position makes the number invalid.
#[test]
fn non_numeric_eleventh_character() {
    // X at the 11th position.
    let id_number = "8701105022X86";
    assert_eq!(
        luhn_id_validate(id_number),
        Validity::Invalid,
        "ID number {id_number} should be invalid due to non-numeric character 'X' at position 11",
    );
}

/// A number given as a string of digits is validated.
#[test]
fn string_number_input() {
    let id_number = "8701105800085";
    assert_eq!(
        luhn_id_validate(id_number),
        Validity::Valid,
        "String number input should be validated correctly: {id_number}",
    );
}

/// A non-numeric character in the number makes it invalid.
#[test]
fn non_integer_values() {
    let id_number = "87011X5022086";
    assert_eq!(
        luhn_id_validate(id_number),
        Validity::Invalid,
        "ID with non-numeric character 'X' at position 6 should fail: {id_number}",
    );
}

/// Formatting characters are removed before validation, and too few digits fail.
#[test]
fn id_numbers_with_non_numeric_characters() {
    // A valid ID with spaces is sanitised and validated.
    assert_eq!(
        luhn_id_validate("8701 1058 0008 5"),
        Validity::Valid,
        "ID with spaces should be sanitised and validated: '8701 1058 0008 5'",
    );

    // A valid ID with dashes is sanitised and validated.
    assert_eq!(
        luhn_id_validate("8701-10-5800-08-5"),
        Validity::Valid,
        "ID with dashes should be sanitised and validated: '8701-10-5800-08-5'",
    );

    // A valid ID with mixed special characters is sanitised and validated.
    assert_eq!(
        luhn_id_validate("8701.10(5800)085"),
        Validity::Valid,
        "ID with mixed special characters should be sanitised: '8701.10(5800)085'",
    );

    // Letters mixed in leave too few digits after sanitisation.
    assert_eq!(
        luhn_id_validate("ABC123DEF456"),
        Validity::Invalid,
        "ID with letters mixed in should fail: 'ABC123DEF456' (only extracts: 123456)",
    );

    // Only letters leave nothing after sanitisation.
    assert_eq!(
        luhn_id_validate("ABCDEFGHIJKLM"),
        Validity::Invalid,
        "ID with only letters should fail: 'ABCDEFGHIJKLM' (no digits to extract)",
    );

    assert_eq!(
        luhn_id_validate(""),
        Validity::Invalid,
        "Empty string should fail validation",
    );

    // Only special characters leave nothing after sanitisation.
    assert_eq!(
        luhn_id_validate("!@#$%^&*()_+-="),
        Validity::Invalid,
        "String with only special characters should fail: '!@#$%^&*()_+-=' (no digits)",
    );
}
