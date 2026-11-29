//! Port of the PHP test class `tests/Unit/StrictMutationKillerTest.php`: tests that kill strict
//! comparison and casting mutations.

use crate::{
    Gender, ModernIndicator, Validity, convert_legacy_to_modern, extract_gender, extract_info,
    is_valid_id_date, luhn_id_validate, would_be_duplicates,
};

/// A date valid in all three centuries passes.
#[test]
fn date_requiring_eighteen_hundreds_century() {
    let result = is_valid_id_date("850101");
    assert!(result, "Date should be valid in at least one century");
}

/// A converted legacy number is valid.
#[test]
fn convert_legacy_requires_int_cast_for_bit_shift() {
    // A valid legacy number with race indicator 0.
    let legacy_id = "8001015009004";
    let result = convert_legacy_to_modern(legacy_id, ModernIndicator::Unspecified);

    assert!(result.is_some(), "Conversion should return a string");
    assert_eq!(
        luhn_id_validate(result.as_deref().unwrap()),
        Validity::Valid,
        "Converted ID should be valid, requiring integer arithmetic",
    );
}

/// A converted legacy number has a valid check digit.
#[test]
fn doubled_digit_nine_not_reduced() {
    // Contains digits that exceed 9 when doubled.
    let legacy_id = "8001015009004";
    let result = convert_legacy_to_modern(legacy_id, ModernIndicator::Unspecified);

    assert!(result.is_some(), "Should convert legacy ID");
    assert_eq!(
        luhn_id_validate(result.as_deref().unwrap()),
        Validity::Valid,
        "Converted ID should have valid checksum using correct reduction logic",
    );
}

/// Whether `text` is exactly 13 ASCII digits, as PHP's `/^\d{13}$/` checks.
fn is_thirteen_digits(text: &str) -> bool {
    text.len() == 13 && text.bytes().all(|byte| byte.is_ascii_digit())
}

/// The converted number is 13 digits for both indicators.
#[test]
fn checksum_must_be_cast_to_string() {
    let legacy_id = "8001015009004";

    let result8 = convert_legacy_to_modern(legacy_id, ModernIndicator::Unspecified);
    assert!(result8.is_some(), "Result should be string");
    assert!(
        is_thirteen_digits(result8.as_deref().unwrap()),
        "Should be 13 digits"
    );

    let result9 = convert_legacy_to_modern(legacy_id, ModernIndicator::Unknown);
    assert!(result9.is_some(), "Result should be string");
    assert!(
        is_thirteen_digits(result9.as_deref().unwrap()),
        "Should be 13 digits"
    );
}

/// The sequence numbers at the gender boundaries give the right gender.
#[test]
fn gender_string_versus_int_comparison() {
    // Sequence 0999.
    let female_id1 = "8001010999084";
    let gender1 = extract_gender(female_id1);
    assert_eq!(
        gender1.map(Gender::value),
        Some("female"),
        "Sequence 0999 should be female"
    );

    // Sequence 4999.
    let female_id2 = "8001014999089";
    let gender2 = extract_gender(female_id2);
    assert_eq!(
        gender2.map(Gender::value),
        Some("female"),
        "Sequence 4999 should be female"
    );

    // Sequence 5000.
    let male_id1 = "8001015000083";
    let gender3 = extract_gender(male_id1);
    assert_eq!(
        gender3.map(Gender::value),
        Some("male"),
        "Sequence 5000 should be male"
    );

    // Sequence 9999.
    let male_id2 = "8001019999089";
    let gender4 = extract_gender(male_id2);
    assert_eq!(
        gender4.map(Gender::value),
        Some("male"),
        "Sequence 9999 should be male"
    );
}

/// Only numbers with the same first 11 digits are duplicates.
#[test]
fn duplicates_requires_strict_string_comparison() {
    let id1 = "8001015009087";
    // The same first 11 digits.
    let id2 = "8001015009095";
    assert!(
        would_be_duplicates(id1, id2),
        "IDs with same first 11 digits should be duplicates",
    );

    // A different day.
    let id3 = "8001025009084";
    assert!(
        !would_be_duplicates(id1, id3),
        "IDs with different first 11 digits should not be duplicates",
    );
}

/// Only a number that validates as `Valid` gives a valid result with date components.
#[test]
fn extract_info_requires_strict_comparisons() {
    let valid_id = "8001015009087";
    let id_validation_result = extract_info(valid_id);
    assert!(
        id_validation_result.valid(),
        "Valid ID should have valid=true"
    );
    assert!(
        id_validation_result.date_components().is_some(),
        "Should have date components",
    );

    // A wrong checksum: luhn_id_validate gives Invalid.
    let invalid_checksum = "8001015009088";
    let info2 = extract_info(invalid_checksum);
    assert!(!info2.valid(), "Invalid checksum should have valid=false");
    assert!(
        info2.date_components().is_none(),
        "Should have null date components"
    );

    // Citizenship 3: luhn_id_validate gives InvalidCitizenship.
    let invalid_citizen = "8001015009387";
    let info3 = extract_info(invalid_citizen);
    assert!(
        !info3.valid(),
        "Invalid citizenship should have valid=false"
    );

    // 12 characters.
    let too_short = "800101500908";
    let info4 = extract_info(too_short);
    assert!(!info4.valid(), "Too short should have valid=false");
}

/// Only exactly 13 digits and exactly 6 date characters pass.
#[test]
fn all_length_checks_must_be_strict() {
    let valid13 = "8001015009087";
    assert_eq!(
        luhn_id_validate(valid13),
        Validity::Valid,
        "Exactly 13 chars should pass"
    );

    let invalid12 = "800101500908";
    assert_eq!(
        luhn_id_validate(invalid12),
        Validity::Invalid,
        "12 chars should fail"
    );

    let invalid14 = "80010150090877";
    assert_eq!(
        luhn_id_validate(invalid14),
        Validity::Invalid,
        "14 chars should fail"
    );

    let valid6 = "800101";
    assert!(
        is_valid_id_date(valid6),
        "Exactly 6 chars should pass date validation"
    );

    let invalid5 = "80010";
    assert!(
        !is_valid_id_date(invalid5),
        "5 chars should fail date validation"
    );

    let invalid7 = "8001011";
    assert!(
        !is_valid_id_date(invalid7),
        "7 chars should fail date validation"
    );
}
