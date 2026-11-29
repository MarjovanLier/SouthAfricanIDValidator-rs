//! Port of the PHP test `tests/Unit/ConvertLegacyToModernTest.php`: legacy numbers (race
//! indicator 0 to 7) convert to the modern format with a recalculated check digit.

use crate::{ModernIndicator, Validity, convert_legacy_to_modern, luhn_id_validate};

/// The Luhn check digit for `number`, computed here without the library so the tests do not
/// trust the code under test. As PHP's `(int)` cast does, a character that is not a digit
/// counts as 0.
pub(super) fn calculate_luhn_checksum(number: &str) -> u32 {
    let mut sum = 0;
    // The first digit from the right is doubled, as the check digit will follow it.
    let mut double = true;
    for character in number.chars().rev() {
        let mut digit = character.to_digit(10).unwrap_or(0);
        if double {
            digit *= 2;
            if digit > 9 {
                digit -= 9;
            }
        }

        sum += digit;
        double = !double;
    }

    (10 - (sum % 10)) % 10
}

/// Converts with the default indicator and returns the owned result, failing when PHP would
/// return `null`.
fn convert(legacy_id: &str, message: &str) -> String {
    convert_legacy_to_modern(legacy_id, ModernIndicator::Unspecified)
        .expect(message)
        .into_owned()
}

/// The 12th character (the race indicator) of a converted number.
fn race_indicator_of(result: &str) -> &str {
    result.get(11..12).unwrap()
}

/// Race indicator 0 (White) becomes 8 with a new check digit.
#[test]
fn convert_legacy_white_indicator() {
    let result = convert(
        "8001015009004",
        "convertLegacyToModern should return a string for valid legacy ID with race indicator 0",
    );

    assert!(
        result.starts_with("80010150090"),
        "The first 11 digits should remain unchanged"
    );
    assert_eq!(
        race_indicator_of(&result),
        "8",
        "Race indicator should be changed to 8 by default"
    );
    assert_eq!(result.len(), 13, "Result should be exactly 13 digits");
    assert_eq!(
        result, "8001015009087",
        "The complete converted ID should match expected"
    );
    assert_eq!(
        luhn_id_validate(&result),
        Validity::Valid,
        "The converted ID should pass Luhn validation"
    );
}

/// Race indicator 1 (Cape Coloured) becomes 8 with a new check digit.
#[test]
fn convert_legacy_cape_coloured_indicator() {
    let result = convert(
        "8001015009012",
        "convertLegacyToModern should return a string for valid legacy ID with race indicator 1",
    );

    assert!(
        result.starts_with("80010150090"),
        "The first 11 digits should remain unchanged"
    );
    assert_eq!(
        race_indicator_of(&result),
        "8",
        "Race indicator should be changed to 8 by default"
    );
    assert_eq!(
        result, "8001015009087",
        "The complete converted ID should match expected"
    );
    assert_eq!(
        luhn_id_validate(&result),
        Validity::Valid,
        "The converted ID should pass Luhn validation"
    );
}

/// The modern indicator 9 is written when it is asked for.
#[test]
fn convert_legacy_with_indicator9() {
    let result = convert_legacy_to_modern("8001015009004", ModernIndicator::Unknown)
        .expect("convertLegacyToModern should return a string when using indicator 9")
        .into_owned();

    assert!(
        result.starts_with("80010150090"),
        "The first 11 digits should remain unchanged"
    );
    assert_eq!(
        race_indicator_of(&result),
        "9",
        "Race indicator should be changed to 9 when specified"
    );
    assert_eq!(
        result, "8001015009095",
        "The complete converted ID with indicator 9 should match expected"
    );
    assert_eq!(
        luhn_id_validate(&result),
        Validity::Valid,
        "The converted ID with indicator 9 should pass Luhn validation"
    );
}

/// A female sequence number (0000 to 4999) converts.
#[test]
fn convert_female_sequence_number() {
    let base_id = "800101499901";
    let female_id = format!("{base_id}{}", calculate_luhn_checksum(base_id));
    let result = convert(
        &female_id,
        "convertLegacyToModern should return a string for valid female ID",
    );

    assert!(
        result.starts_with("80010149990"),
        "The first 11 digits should remain unchanged"
    );
    assert_eq!(
        race_indicator_of(&result),
        "8",
        "Race indicator should be changed to 8"
    );
    assert_eq!(
        luhn_id_validate(&result),
        Validity::Valid,
        "The converted female ID should pass Luhn validation"
    );
}

/// A male sequence number (5000 to 9999) converts.
#[test]
fn convert_male_sequence_number() {
    let base_id = "800101500000";
    let male_id = format!("{base_id}{}", calculate_luhn_checksum(base_id));
    let result = convert(
        &male_id,
        "convertLegacyToModern should return a string for valid male ID",
    );

    assert!(
        result.starts_with("80010150000"),
        "The first 11 digits should remain unchanged"
    );
    assert_eq!(
        race_indicator_of(&result),
        "8",
        "Race indicator should be changed to 8"
    );
    assert_eq!(
        luhn_id_validate(&result),
        Validity::Valid,
        "The converted male ID should pass Luhn validation"
    );
}

/// The recalculated check digit makes the converted number valid.
#[test]
fn checksum_recalculation_accuracy() {
    let result = convert("8001015009004", "Result should be a string");

    assert!(
        result.starts_with("800101500908"),
        "Base ID should match expected"
    );
    assert_eq!(
        luhn_id_validate(&result),
        Validity::Valid,
        "The recalculated ID should pass Luhn validation"
    );
    assert_eq!(
        result, "8001015009087",
        "The complete ID should match expected result"
    );
}
