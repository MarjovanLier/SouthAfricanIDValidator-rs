//! Port of the PHP test class `tests/Unit/LuhnIDValidateChecksumTest.php`: the Luhn checksum
//! arithmetic that `luhn_id_validate` applies to ID numbers.

use crate::{Validity, luhn_id_validate};

/// A valid ID number with one digit altered so that the checksum no longer matches.
const ALTERED_ID_NUMBER: &str = "8701105022186";

/// The result matches a reference Luhn calculation done without the library.
#[test]
fn parity_and_digit_logic() {
    let id_number = "8701105025086";
    // Here the 10th digit is 5, which when doubled gives 10.
    let parity = id_number.len() % 2;
    let mut total = 0_u32;

    for (key, character) in id_number.chars().enumerate() {
        let mut digit = character.to_digit(10).unwrap();

        if key % 2 == parity {
            digit *= 2;
        }

        if digit >= 10 {
            // Equivalent to splitting the digits and summing them.
            digit -= 9;
        }

        total += digit;
    }

    let expected = if total.is_multiple_of(10) {
        Validity::Valid
    } else {
        Validity::Invalid
    };

    assert_eq!(
        luhn_id_validate(id_number),
        expected,
        "ID number {id_number} should match the expected Luhn checksum validation result",
    );
}

/// A valid number passes and a number altered where parity matters fails.
#[test]
fn parity_logic() {
    let id_number = "8701105800085";
    assert_eq!(
        luhn_id_validate(id_number),
        Validity::Valid,
        "Valid ID should pass parity check: {id_number}",
    );

    // Change a number that would affect the parity calculation.
    let id_number_altered = "8701105022186";
    assert_eq!(
        luhn_id_validate(id_number_altered),
        Validity::Invalid,
        "Altered ID should fail parity check: {id_number_altered}",
    );
}

/// A number containing the digit five with an invalid checksum fails.
#[test]
fn number_having_five() {
    let id_number = "8701155022086";
    assert_eq!(
        luhn_id_validate(id_number),
        Validity::Invalid,
        "ID with invalid checksum should fail: {id_number}",
    );
}

/// Altering the check digit of a valid number makes it invalid.
#[test]
fn total_increment_decrement_logic() {
    let id_number = "8701105800085";
    assert_eq!(
        luhn_id_validate(id_number),
        Validity::Valid,
        "Original valid ID should pass: {id_number}",
    );

    // Altering the last digit should make the ID invalid.
    let id_number_altered = "8701105022087";
    assert_eq!(
        luhn_id_validate(id_number_altered),
        Validity::Invalid,
        "ID with altered checksum digit should fail: {id_number_altered} (last digit changed)",
    );
}

/// A number with an incorrect Luhn checksum fails.
#[test]
fn luhn_parity_logic() {
    let id_number = "8701105025086";
    assert_eq!(
        luhn_id_validate(id_number),
        Validity::Invalid,
        "ID with incorrect Luhn checksum should fail: {id_number}",
    );
}

/// A digit that doubles to more than 9 has its two digits added.
#[test]
fn luhn_double_digit_split() {
    // The 10th character doubled becomes 12, which should be treated as 1 + 2.
    let id_number = "8701105026086";
    assert_eq!(
        luhn_id_validate(id_number),
        Validity::Invalid,
        "ID with digit that doubles to >9 should be handled correctly: {id_number} (10th digit '6' doubles to 12 -> 1+2=3)",
    );
}

/// Altering a single digit makes the number invalid.
#[test]
fn alteration_makes_id_invalid() {
    assert_eq!(
        luhn_id_validate(ALTERED_ID_NUMBER),
        Validity::Invalid,
        "Altered ID constant should fail validation: {ALTERED_ID_NUMBER}",
    );
}

/// One valid and two invalid numbers whose checksum sums exercise the modulus check.
#[test]
fn luhn_id_validate_with_mod5_true() {
    assert_eq!(
        luhn_id_validate("8809260027087"),
        Validity::Valid,
        "Valid ID 8809260027087 should pass validation",
    );
    assert_eq!(
        luhn_id_validate("6804045679085"),
        Validity::Invalid,
        "Invalid ID 6804045679085 should fail validation",
    );
    assert_eq!(
        luhn_id_validate("8806087993185"),
        Validity::Invalid,
        "Invalid ID 8806087993185 should fail validation",
    );
}
