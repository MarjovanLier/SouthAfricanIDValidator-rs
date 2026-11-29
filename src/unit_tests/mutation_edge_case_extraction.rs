//! Port of the PHP test class `tests/Unit/MutationEdgeCaseExtractionTest.php`: edge cases that
//! kill mutation escapes in the extraction and duplicate detection functions.

use crate::{
    Gender, extract_citizenship, extract_date_components, extract_gender, extract_info,
    is_legacy_id, would_be_duplicates,
};

/// The gender boundary compares the sequence as an integer, not as a string.
#[test]
fn gender_needs_integer_comparison() {
    // Sequence 4999, just under the boundary.
    let female_id = "8001014999089";
    let gender = extract_gender(female_id);
    assert_eq!(
        gender.map(Gender::value),
        Some("female"),
        "Int 4999 < 5000 so female"
    );

    // Sequence 5000, exactly at the boundary.
    let male_id = "8001015000083";
    let gender2 = extract_gender(male_id);
    assert_eq!(
        gender2.map(Gender::value),
        Some("male"),
        "Int 5000 >= 5000 so male"
    );

    // Sequence "0999": greater than "5000" as a string, but 999 < 5000 as an integer.
    let female_id_with_zero = "8001010999084";
    let gender3 = extract_gender(female_id_with_zero);
    assert_eq!(
        gender3.map(Gender::value),
        Some("female"),
        r#"String "0999" > "5000" but int 999 < 5000"#,
    );
}

/// Only a number that validates as `Valid` gives a valid result with date components.
#[test]
fn extract_info_validation_states() {
    // luhn_id_validate gives Valid.
    let valid_id = "8001015009087";
    let id_validation_result = extract_info(valid_id);
    assert!(id_validation_result.valid(), "Valid ID has valid=true");
    assert!(
        id_validation_result.date_components().is_some(),
        "Has date components"
    );

    // An invalid checksum: luhn_id_validate gives Invalid.
    let invalid_checksum = "8001015009088";
    let info2 = extract_info(invalid_checksum);
    assert!(!info2.valid(), "Invalid checksum has valid=false");
    assert!(info2.date_components().is_none(), "No date components");

    // An invalid citizenship digit: luhn_id_validate gives InvalidCitizenship.
    let invalid_citizen = "8001015009387";
    let info3 = extract_info(invalid_citizen);
    assert!(!info3.valid(), "Invalid citizenship has valid=false");
    assert!(info3.date_components().is_none(), "No date components");

    // Too short to pass the length check.
    let too_short = "800101500908";
    let info4 = extract_info(too_short);
    assert!(!info4.valid(), "Too short has valid=false");
}

/// Only numbers with the same first 11 digits, both 13 digits long, are duplicates.
#[test]
fn duplicates_strict_comparison() {
    // The same first 11 digits with a different checksum.
    let valid_id = "8001015009087";
    let same_first_eleven_id = "8001015009095";
    assert!(
        would_be_duplicates(valid_id, same_first_eleven_id),
        "Same first 11 digits are duplicates",
    );

    // A different day.
    let different_day_id = "8001025009084";
    assert!(
        !would_be_duplicates(valid_id, different_day_id),
        "Different first 11 digits are not duplicates",
    );

    // 12 characters.
    let short_id = "800101500908";
    assert!(
        !would_be_duplicates(valid_id, short_id),
        "Short ID cannot be duplicate",
    );
    assert!(
        !would_be_duplicates(short_id, valid_id),
        "Short ID cannot be duplicate (reversed)",
    );
}

/// Every extraction function rejects input that is not 13 digits.
#[test]
fn extraction_methods_length_validation() {
    let too_short = "800101500908";
    let too_long = "80010150090877";

    assert_eq!(
        extract_date_components(too_short),
        None,
        "extractDateComponents rejects 12 chars",
    );
    assert_eq!(
        extract_date_components(too_long),
        None,
        "extractDateComponents rejects 14 chars",
    );

    assert_eq!(
        extract_gender(too_short),
        None,
        "extractGender rejects 12 chars"
    );
    assert_eq!(
        extract_gender(too_long),
        None,
        "extractGender rejects 14 chars"
    );

    assert_eq!(
        extract_citizenship(too_short),
        None,
        "extractCitizenship rejects 12 chars",
    );
    assert_eq!(
        extract_citizenship(too_long),
        None,
        "extractCitizenship rejects 14 chars",
    );

    assert!(!is_legacy_id(too_short), "isLegacyID rejects 12 chars");
    assert!(!is_legacy_id(too_long), "isLegacyID rejects 14 chars");
}
