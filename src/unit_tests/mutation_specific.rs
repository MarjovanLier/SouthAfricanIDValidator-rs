//! Port of the PHP test class `tests/Unit/MutationSpecificTest.php`: tests that kill specific
//! mutation escapes that Infection identified.

use crate::{
    ModernIndicator, Validity, convert_legacy_to_modern, is_valid_id_date, luhn_id_validate,
};

/// The Luhn checksum adds digits.
#[test]
fn luhn_requires_addition_not_subtraction() {
    let id_number = "8001015009087";
    let result = luhn_id_validate(id_number);
    assert_eq!(result, Validity::Valid, "Luhn should work with addition");

    let id2 = "9912310001083";
    let result2 = luhn_id_validate(id2);
    assert_eq!(
        result2,
        Validity::Valid,
        "Luhn should work with addition for 1899 ID"
    );
}

/// Valid legacy numbers convert to the modern format.
#[test]
fn doubled_digit_exactly_nine() {
    // A valid legacy number with race indicator 0.
    let legacy_id = "8001015009004";
    let result = convert_legacy_to_modern(legacy_id, ModernIndicator::Unspecified);
    assert!(result.is_some(), "Should convert valid legacy ID");

    // The converted number keeps the first 11 digits.
    assert!(result.as_deref().unwrap().starts_with("80010150090"));

    // A valid legacy number with race indicator 1.
    let legacy_id2 = "8001015009012";
    let result2 = convert_legacy_to_modern(legacy_id2, ModernIndicator::Unspecified);
    assert!(
        result2.is_some(),
        "Should convert valid legacy ID with indicator 1"
    );
}

/// The checksum does integer arithmetic on the digits.
#[test]
fn luhn_requires_integer_casting() {
    // Many zeros, with a valid checksum.
    let id_number = "0001010000089";
    let result = luhn_id_validate(id_number);
    assert_eq!(
        result,
        Validity::Valid,
        "Should handle zeros with proper int casting"
    );

    let id2 = "1234567890123";
    let result2 = luhn_id_validate(id2);
    assert_eq!(
        result2,
        Validity::Invalid,
        "Invalid ID should fail even with all digits"
    );
}

/// Dates valid in at least one century pass.
#[test]
fn century_array_needs_all_three_centuries() {
    let result = is_valid_id_date("850101");
    assert!(result, "Date should be valid in at least one century");

    let result2 = is_valid_id_date("991231");
    assert!(result2, "Date 991231 should be valid (could be 1899)");
}

/// Only exactly 13 digits and exactly 6 date characters pass.
#[test]
fn strict_equality_in_validation() {
    let id13 = "8001015009087";
    assert_eq!(
        luhn_id_validate(id13),
        Validity::Valid,
        "Exactly 13 chars should pass"
    );

    let id12 = "800101500908";
    assert_eq!(
        luhn_id_validate(id12),
        Validity::Invalid,
        "12 chars should fail"
    );

    let date6 = "800101";
    assert!(
        is_valid_id_date(date6),
        "Exactly 6 chars should pass date validation"
    );

    let date5 = "80010";
    assert!(
        !is_valid_id_date(date5),
        "5 chars should fail date validation"
    );
}

/// Every check digit other than the valid one fails.
#[test]
fn luhn_modulo_requires_strict_zero() {
    let valid_id = "8001015009087";
    assert_eq!(
        luhn_id_validate(valid_id),
        Validity::Valid,
        "Valid checksum (mod 10 === 0) should pass",
    );

    for i in 1..=9_u8 {
        let invalid_id = format!("800101500908{i}");
        // Skip the valid one.
        if invalid_id == "8001015009087" {
            continue;
        }

        assert_eq!(
            luhn_id_validate(&invalid_id),
            Validity::Invalid,
            "Checksum ending in {i} (mod 10 !== 0) should fail",
        );
    }
}

/// Indicators 8 and 9 are written as their digits.
#[test]
fn convert_legacy_requires_string_cast() {
    // A valid legacy number with race indicator 0.
    let legacy_id = "8001015009004";

    let result = convert_legacy_to_modern(legacy_id, ModernIndicator::Unspecified);
    assert!(result.is_some(), "Should return string");
    assert_eq!(
        result.as_deref(),
        Some("8001015009087"),
        "Should cast 8 to string"
    );

    let result2 = convert_legacy_to_modern(legacy_id, ModernIndicator::Unknown);
    assert!(result2.is_some(), "Should return string");
    assert_eq!(
        result2.as_deref(),
        Some("8001015009095"),
        "Should cast 9 to string"
    );
}

/// An invalid number gives `None` and a valid legacy number converts.
#[test]
fn convert_legacy_strict_validation() {
    // A wrong checksum.
    let invalid_id = "8001015009086";
    let result = convert_legacy_to_modern(invalid_id, ModernIndicator::Unspecified);
    assert_eq!(result, None, "Invalid ID should return null");

    // A valid legacy number with race indicator 0.
    let valid_legacy = "8001015009004";
    let result2 = convert_legacy_to_modern(valid_legacy, ModernIndicator::Unspecified);
    assert!(result2.is_some(), "Valid legacy should convert");
}
