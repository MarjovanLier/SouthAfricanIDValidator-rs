//! Port of the PHP test class `tests/Unit/WouldBeDuplicatesTest.php`: `would_be_duplicates`.

use crate::would_be_duplicates;

/// Numbers that share the first 11 digits are duplicates.
#[test]
fn duplicates_when_first_eleven_digits_match() {
    // The same first 11 digits, with different race indicators and checksums.
    let id1 = "8001015009087";
    let id2 = "8001015009095";
    let result = would_be_duplicates(id1, id2);
    assert!(result, "IDs with same first 11 digits should be duplicates");
}

/// Numbers with different dates are not duplicates.
#[test]
fn would_be_duplicates_with_different_dates() {
    let id1 = "8001015009087";
    let id2 = "8001025009085";
    let result = would_be_duplicates(id1, id2);
    assert!(!result, "IDs with different dates should not be duplicates");
}

/// Numbers with different sequence numbers are not duplicates.
#[test]
fn would_be_duplicates_with_different_sequence() {
    let id1 = "8001015009087";
    let id2 = "8001015010084";
    let result = would_be_duplicates(id1, id2);
    assert!(
        !result,
        "IDs with different sequence numbers should not be duplicates"
    );
}

/// Numbers with different citizenship digits are not duplicates.
#[test]
fn would_be_duplicates_with_other_citizenship() {
    let id1 = "8001015009087";
    let id2 = "8001015009186";
    let result = would_be_duplicates(id1, id2);
    assert!(
        !result,
        "IDs with different citizenship should not be duplicates"
    );
}

/// A number is a duplicate of itself.
#[test]
fn would_be_duplicates_with_identical_ids() {
    let id_number = "8001015009087";
    let result = would_be_duplicates(id_number, id_number);
    assert!(result, "Identical IDs should be considered duplicates");
}

/// A number that is not 13 digits is never a duplicate.
#[test]
fn would_be_duplicates_with_invalid_length() {
    // Too short.
    let id1 = "800101500908";
    let id2 = "8001015009087";
    let result = would_be_duplicates(id1, id2);
    assert!(
        !result,
        "Should return false when any ID has invalid length"
    );

    // Both too short.
    let both_result = would_be_duplicates("123", "456");
    assert!(
        !both_result,
        "Should return false when both IDs have invalid length"
    );
}

/// Only the digits are compared; the numbers are not validated.
#[test]
fn would_be_duplicates_does_not_validate() {
    assert!(would_be_duplicates("0000000000000", "0000000000001"));
    assert!(!would_be_duplicates("0000000000000", "0000000000100"));
}

/// Formatting characters are ignored.
#[test]
fn would_be_duplicates_with_formatted_ids() {
    let id1 = "80-01-01 5009-087";
    // Unformatted, with the same first 11 digits.
    let id2 = "8001015009095";
    let result = would_be_duplicates(id1, id2);
    assert!(result, "Should handle formatted IDs correctly");
}

/// A legacy and a modern number with the same first 11 digits are duplicates.
#[test]
fn would_be_duplicates_with_legacy_and_modern() {
    // Race indicator 0.
    let legacy_id = "8001015009004";
    // Race indicator 8.
    let modern_id = "8001015009087";
    let result = would_be_duplicates(legacy_id, modern_id);
    assert!(
        result,
        "Legacy and modern IDs with same first 11 digits should be duplicates"
    );
}

/// Two people who would need race indicators 8 and 9 to be told apart.
#[test]
fn would_be_duplicates_real_use_case() {
    // Uses digit 8.
    let person1 = "8001015009087";
    // Would need digit 9.
    let person2 = "8001015009095";
    let result = would_be_duplicates(person1, person2);
    assert!(
        result,
        "These IDs would be duplicates without different race indicators"
    );

    assert_eq!(
        person1.get(..11),
        person2.get(..11),
        "First 11 digits should match"
    );
}
