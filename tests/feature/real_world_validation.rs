//! Ports the PHP `RealWorldValidationTest`: real-world scenarios from a user's point of view.

use south_african_id_validator::{Validity, luhn_id_validate};

/// Numbers from the 1930s, 1940s, 1980s and 2000s validate.
#[test]
fn validation_across_decades() {
    assert_eq!(
        luhn_id_validate("3202295029085"),
        Validity::Valid,
        "ID from 1930s must validate correctly to demonstrate decade-spanning functionality"
    );
    assert_eq!(
        luhn_id_validate("4806010046080"),
        Validity::Valid,
        "ID from 1940s must validate correctly to ensure historical ID support"
    );
    assert_eq!(
        luhn_id_validate("8701105800085"),
        Validity::Valid,
        "ID from 1980s must validate correctly to confirm modern ID handling"
    );
    assert_eq!(
        luhn_id_validate("0809015019080"),
        Validity::Valid,
        "ID from 2000s must validate correctly to verify millennium transition support"
    );
}

/// The numbers in both gender groups of the PHP test validate.
#[test]
fn gender_validation() {
    // The PHP test lists these as female, although two of the sequences are 5000 or above.
    let female_ids = [
        // Sequence 5029
        "3202295029085",
        // Sequence 0046
        "4806010046080",
        // Sequence 5052
        "3206015052087",
    ];
    for female_id in female_ids {
        assert_eq!(
            luhn_id_validate(female_id),
            Validity::Valid,
            "Female ID should be valid: {female_id}"
        );
    }

    let male_ids = [
        // Sequence 5800
        "8701105800085",
        // Sequence 5019
        "0809015019080",
    ];
    for male_id in male_ids {
        assert_eq!(
            luhn_id_validate(male_id),
            Validity::Valid,
            "Male ID should be valid: {male_id}"
        );
    }
}

/// Spaces, hyphens, dots and parentheses that users type are removed.
#[test]
fn user_input_formatting() {
    assert_eq!(
        luhn_id_validate("8701 1058 0008 5"),
        Validity::Valid,
        "ID with spaces must be validated after sanitisation to handle common user input formatting"
    );
    assert_eq!(
        luhn_id_validate("870110-5800-08-5"),
        Validity::Valid,
        "ID with dashes must be validated after sanitisation to support alternative formatting styles"
    );
    assert_eq!(
        luhn_id_validate(" 8701.10.5800.085 "),
        Validity::Valid,
        "ID with mixed formatting must be validated after sanitisation to ensure robust input handling"
    );
    assert_eq!(
        luhn_id_validate("870110(5800)085"),
        Validity::Valid,
        "ID with parentheses must be validated after sanitisation to accommodate various grouping conventions"
    );
}

/// Transposed, missing, extra and mistyped digits fail validation.
#[test]
fn common_data_entry_errors() {
    // 8701 became 8710
    assert_eq!(
        luhn_id_validate("8710105800085"),
        Validity::Invalid,
        "ID with transposed digits must fail validation to detect common typing errors"
    );
    // A 0 missing from the sequence
    assert_eq!(
        luhn_id_validate("870110580085"),
        Validity::Invalid,
        "ID with missing digit must fail validation to ensure length requirements are enforced"
    );
    // An extra 5 at the end
    assert_eq!(
        luhn_id_validate("87011058000855"),
        Validity::Invalid,
        "ID with extra digit must fail validation to prevent acceptance of malformed IDs"
    );
    // O instead of 0
    assert_eq!(
        luhn_id_validate("87O1105800085"),
        Validity::Invalid,
        "ID with letter must fail validation to catch OCR errors and ensure numeric-only input"
    );
}

/// Numbers with special birth dates give true or false.
#[test]
fn special_dates() {
    assert_ne!(
        luhn_id_validate("8701015800085"),
        Validity::InvalidCitizenship,
        "New Year's Day ID must be handled correctly to validate special calendar dates"
    );
    assert_ne!(
        luhn_id_validate("8712255800085"),
        Validity::InvalidCitizenship,
        "Christmas Day ID must be handled correctly to ensure all valid dates are accepted"
    );
    assert_ne!(
        luhn_id_validate("8802295800085"),
        Validity::InvalidCitizenship,
        "Leap day ID must be handled correctly to verify proper leap year date validation"
    );
}

/// Year 00 gives true or false, whichever century it is read in.
#[test]
fn century_ambiguity() {
    assert_ne!(
        luhn_id_validate("0001015019080"),
        Validity::InvalidCitizenship,
        "Century ambiguous date must return consistent boolean result regardless of century interpretation"
    );
}

/// Valid, wrong-checksum, invalid-citizenship, empty and short input give their results.
#[test]
fn library_validation_scenarios() {
    assert_eq!(
        luhn_id_validate("8701105800085"),
        Validity::Valid,
        "Valid ID must return true to confirm core validation functionality"
    );
    assert_eq!(
        luhn_id_validate("8701105800086"),
        Validity::Invalid,
        "Invalid checksum must return false to ensure Luhn algorithm implementation is correct"
    );
    assert_ne!(
        luhn_id_validate("8701105003085"),
        Validity::Valid,
        "Invalid citizenship digit must not return true to verify citizenship validation logic"
    );
    assert_eq!(
        luhn_id_validate(""),
        Validity::Invalid,
        "Empty string must return false to handle edge case of missing input"
    );
    assert_eq!(
        luhn_id_validate("123"),
        Validity::Invalid,
        "Short ID must return false to enforce 13-digit length requirement"
    );
}
