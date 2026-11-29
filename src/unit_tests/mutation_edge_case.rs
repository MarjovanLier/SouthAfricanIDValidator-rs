//! Port of the PHP test class `tests/Unit/MutationEdgeCaseTest.php`: edge case and negative
//! tests that kill mutation escapes.

use crate::{Validity, is_valid_id_date, luhn_id_validate};

/// A date and a number whose year 00 is ambiguous between centuries are valid.
#[test]
fn century_array_requires_eighteen_hundreds() {
    let result = is_valid_id_date("000229");
    assert!(result, "000229 is valid as 1900-02-29 or 2000-02-29");

    // A full number, so the whole path is exercised.
    let id_number = "0002290001086";
    let id_result = luhn_id_validate(id_number);
    assert_eq!(
        id_result,
        Validity::Valid,
        "ID with ambiguous century should validate"
    );
}

/// The checksum adds digits; subtraction would make these valid numbers fail.
#[test]
fn luhn_addition_is_essential() {
    // High digits everywhere.
    let id_number = "9909099999081";
    let result = luhn_id_validate(id_number);
    assert_eq!(
        result,
        Validity::Valid,
        "High digit ID requires addition not subtraction"
    );

    // Alternating 1s and 2s.
    let id2 = "1212121212120";
    let result2 = luhn_id_validate(id2);
    assert_eq!(
        result2,
        Validity::Valid,
        "Alternating pattern requires addition"
    );
}

/// Only the check digit that makes the total divisible by 10 passes.
#[test]
fn modulo_must_be_exactly_zero() {
    let valid_id = "8001015009087";
    assert_eq!(
        luhn_id_validate(valid_id),
        Validity::Valid,
        "Valid ID has total % 10 exactly 0",
    );

    // Every other remainder fails; only 7 gives a valid checksum.
    let base_id = "800101500908";
    for digit in 0..=9_u8 {
        let test_id = format!("{base_id}{digit}");
        let passes = digit == 7;
        let expected = if passes {
            Validity::Valid
        } else {
            Validity::Invalid
        };
        let result = luhn_id_validate(&test_id);
        assert_eq!(
            result,
            expected,
            "ID ending in {digit} should {}",
            if passes { "pass" } else { "fail" },
        );
    }
}

/// The checksum does integer arithmetic on the digits.
#[test]
fn luhn_needs_integer_cast() {
    // The digit 9 doubles to 18, which must reduce to 1 + 8 = 9.
    let id_number = "9901019999002";
    let result = luhn_id_validate(id_number);
    assert_eq!(
        result,
        Validity::Valid,
        "Luhn needs integer math for digit reduction"
    );

    // Mostly zeros with a valid checksum.
    let id2 = "0001010000006";
    let result2 = luhn_id_validate(id2);
    assert_eq!(result2, Validity::Valid, "Zeros need integer casting");
}

/// Only exactly 13 digits pass the length check.
#[test]
fn strict_length_validation() {
    let valid13 = "8001015009087";
    assert_eq!(
        luhn_id_validate(valid13),
        Validity::Valid,
        "Exactly 13 chars passes"
    );

    // 13 characters, none of them digits.
    let invalid13 = "ABCDEFGHIJKLM";
    assert_eq!(
        luhn_id_validate(invalid13),
        Validity::Invalid,
        "13 non-numeric chars fails",
    );

    let too_short = "800101500908";
    assert_eq!(
        luhn_id_validate(too_short),
        Validity::Invalid,
        "12 chars fails"
    );

    let too_long = "80010150090877";
    assert_eq!(
        luhn_id_validate(too_long),
        Validity::Invalid,
        "14 chars fails"
    );
}

/// Only a 6-digit date can be valid.
#[test]
fn date_length_validation() {
    assert!(is_valid_id_date("800101"), "Exactly 6 chars can be valid");
    assert!(!is_valid_id_date("80010"), "5 chars is invalid");
    assert!(!is_valid_id_date("8001011"), "7 chars is invalid");
    assert!(
        !is_valid_id_date("ABCDEF"),
        "6 non-numeric chars is invalid"
    );
}
