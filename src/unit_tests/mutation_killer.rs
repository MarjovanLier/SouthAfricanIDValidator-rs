//! Port of the PHP test class `tests/Unit/MutationKillerTest.php`: tests that kill mutation
//! escapes around type coercion and boundary conditions.

use crate::{Validity, is_valid_id_date, luhn, luhn_id_validate};

/// Only exactly 13 digits pass the length check.
#[test]
fn strict_length_comparison_for_thirteen_chars() {
    let valid_case = "8801235111088";
    let result = luhn_id_validate(valid_case);
    assert_eq!(
        result,
        Validity::Valid,
        r#"Expected validation to pass for valid ID "{valid_case}" with length {}"#,
        valid_case.len(),
    );

    let invalid_cases = [
        "880123511108",   // 12 chars
        "88012351110888", // 14 chars
    ];

    for invalid_case in invalid_cases {
        let invalid_result = luhn_id_validate(invalid_case);
        assert_eq!(
            invalid_result,
            Validity::Invalid,
            r#"Expected validation to fail for input "{invalid_case}" with length {}"#,
            invalid_case.len(),
        );
    }
}

/// Only a 6-character date can be valid.
#[test]
fn strict_length_comparison_for_six_char_date() {
    // Each row is (input, expected), as PHP's `input` and `expected` keys.
    let test_cases = [
        ("6", false),       // numeric 6, length 1
        ("06", false),      // numeric 6, length 2
        ("006", false),     // numeric 6, length 3
        ("0006", false),    // numeric 6, length 4
        ("00006", false),   // numeric 6, length 5
        ("850101", true),   // valid date, length 6
        ("0000006", false), // length 7
        ("123456", false),  // length 6 but invalid date
    ];

    for (input, expected) in test_cases {
        let result = is_valid_id_date(input);
        assert_eq!(
            result,
            expected,
            r#"Expected isValidIDDate("{input}") to return {expected} for length {}, but got {result}"#,
            input.len(),
        );
    }
}

/// A date valid in at least one century passes.
#[test]
fn date_concatenation_for_eighteen_hundreds() {
    // Valid as 1885-03-15, 1985-03-15 or 2085-03-15.
    let test_date = "850315";
    let result = is_valid_id_date(test_date);
    assert!(
        result,
        "Expected 850315 to be valid in at least one century"
    );
}

/// A date valid only in the 1900s passes.
#[test]
fn date_concatenation_for_nineteen_hundreds() {
    // Valid as 1980-02-29 (a leap year), but not in 1880 or 2080.
    let result = is_valid_id_date("800229");
    assert!(
        result,
        "Expected 800229 to be valid as 1980-02-29 (leap year), but validation failed"
    );
}

/// Dates valid in only one century pass, so the century checks are joined by OR.
#[test]
fn logical_or_cannot_be_mutated_to_and() {
    assert!(
        is_valid_id_date("000229"),
        "Expected 000229 to be valid as 2000-02-29, but validation failed"
    );
    assert!(
        is_valid_id_date("040229"),
        "Expected 040229 to be valid as 2004-02-29, but validation failed"
    );
    assert!(
        is_valid_id_date("960229"),
        "Expected 960229 to be valid as 1996-02-29, but validation failed"
    );
}

/// Only a total of exactly 0 modulo 10 passes the Luhn check.
#[test]
fn modulo_strict_comparison() {
    let valid_luhn = "8801235111088";
    assert!(
        luhn::is_valid(valid_luhn),
        "Expected valid Luhn checksum (total % 10 === 0) to pass validation"
    );

    let invalid_cases = [
        "8801235111081", // total % 10 = 1
        "8801235111082", // total % 10 = 2
        "8801235111083", // total % 10 = 3
        "8801235111084", // total % 10 = 4
        "8801235111085", // total % 10 = 5
        "8801235111086", // total % 10 = 6
        "8801235111087", // total % 10 = 7
        "8801235111089", // total % 10 = 9
    ];

    for invalid_case in invalid_cases {
        assert!(
            !luhn::is_valid(invalid_case),
            r#"Expected invalid Luhn checksum "{invalid_case}" to fail validation"#,
        );
    }
}

/// A valid number passes and 13 non-digits fail.
#[test]
fn complete_id_validation_with_edge_cases() {
    // Born 1988-01-23, SA citizen.
    let valid_id = "8801235111088";
    assert_eq!(
        luhn_id_validate(valid_id),
        Validity::Valid,
        "Expected valid ID to pass all validation checks",
    );

    // 13 characters, none of them digits.
    let invalid_id = "ABCDEFGHIJKLM";
    assert_eq!(
        luhn_id_validate(invalid_id),
        Validity::Invalid,
        "Expected non-numeric 13-character string to fail validation",
    );
}
