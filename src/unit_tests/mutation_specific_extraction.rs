//! Port of the PHP test class `tests/Unit/MutationSpecificExtractionTest.php`: tests that kill
//! mutation escapes in the extraction and duplicate check functions.

use crate::{
    Gender, extract_citizenship, extract_date_components, extract_gender, extract_info,
    is_legacy_id, would_be_duplicates,
};

/// The sequence number is compared as an integer.
#[test]
fn gender_extraction_requires_int_cast() {
    // Sequence "0499" is 499, below 5000.
    let female_id = "8001010499088";
    let gender = extract_gender(female_id);
    assert_eq!(
        gender.map(Gender::value),
        Some("female"),
        "Sequence 0499 as int is < 5000"
    );

    // Sequence 5001, at least 5000.
    let male_id = "8001015001082";
    let gender2 = extract_gender(male_id);
    assert_eq!(
        gender2.map(Gender::value),
        Some("male"),
        "Sequence 5001 as int is >= 5000"
    );
}

/// Only a number that validates as `Valid` gives a valid result.
#[test]
fn extract_info_strict_validation() {
    let valid_id = "8001015009087";
    let id_validation_result = extract_info(valid_id);
    assert!(
        id_validation_result.valid(),
        "Valid ID should have valid=true"
    );

    // An invalid checksum: luhn_id_validate gives Invalid.
    let invalid_checksum = "8001015009086";
    let info2 = extract_info(invalid_checksum);
    assert!(!info2.valid(), "Invalid checksum should have valid=false");

    // Citizenship 3: luhn_id_validate gives InvalidCitizenship.
    let invalid_citizen = "8001015009387";
    let info3 = extract_info(invalid_citizen);
    assert!(
        !info3.valid(),
        "Invalid citizenship should have valid=false"
    );
}

/// Every extraction function rejects 12 digits.
#[test]
fn extraction_methods_length_checks() {
    let short = "123456789012";

    assert_eq!(
        extract_date_components(short),
        None,
        "extractDateComponents should return null for non-13 char input",
    );
    assert_eq!(
        extract_gender(short),
        None,
        "extractGender should return null for non-13 char input",
    );
    assert_eq!(
        extract_citizenship(short),
        None,
        "extractCitizenship should return null for non-13 char input",
    );
    assert!(
        !is_legacy_id(short),
        "isLegacyID should return false for non-13 char input",
    );
}

/// Both numbers must have 13 digits and the same first 11 digits.
#[test]
fn would_be_duplicates_strict_checks() {
    let valid_id = "8001015009087";
    let short_id = "800101500908";

    assert!(
        !would_be_duplicates(short_id, valid_id),
        "Should return false when first ID is not 13 chars",
    );
    assert!(
        !would_be_duplicates(valid_id, short_id),
        "Should return false when second ID is not 13 chars",
    );

    // The same first 11 digits.
    let id2 = "8001015009095";
    assert!(
        would_be_duplicates(valid_id, id2),
        "Should return true for same first 11 digits",
    );

    // Different first 11 digits.
    let id3 = "8001025009084";
    assert!(
        !would_be_duplicates(valid_id, id3),
        "Should return false for different first 11 digits",
    );
}
