//! Port of the PHP test `tests/Unit/IsLegacyIDTest.php`: `is_legacy_id`.

use crate::is_legacy_id;
use crate::luhn::check_digit;

/// The PHP data provider `legacyIndicatorProvider`: White, Cape Coloured, Malay, Griqua,
/// Chinese, Indian, Other Asian and Other Coloured.
const LEGACY_INDICATORS: [&str; 8] = ["0", "1", "2", "3", "4", "5", "6", "7"];

/// The PHP data provider `modernIndicatorProvider`.
const MODERN_INDICATORS: [&str; 2] = ["8", "9"];

/// The ID `80010150090{race_indicator}` with its Luhn check digit appended.
fn id_with_race_indicator(race_indicator: &str) -> String {
    let base_id = format!("80010150090{race_indicator}");
    format!("{base_id}{}", check_digit(&base_id))
}

/// Tests `is_legacy_id` with legacy race indicators (0-7).
#[test]
fn is_legacy_id_with_legacy_indicators() {
    for (data_set, race_indicator) in LEGACY_INDICATORS.into_iter().enumerate() {
        assert!(
            is_legacy_id(&id_with_race_indicator(race_indicator)),
            "data set #{data_set}: Race indicator {race_indicator} should indicate legacy ID"
        );
    }
}

/// Tests `is_legacy_id` with modern race indicators (8-9).
#[test]
fn is_legacy_id_with_modern_indicators() {
    for (data_set, race_indicator) in MODERN_INDICATORS.into_iter().enumerate() {
        assert!(
            !is_legacy_id(&id_with_race_indicator(race_indicator)),
            "data set #{data_set}: Race indicator {race_indicator} should indicate modern ID"
        );
    }
}

/// Tests `is_legacy_id` with an invalid ID length.
#[test]
fn is_legacy_id_with_invalid_length() {
    assert!(
        !is_legacy_id("123456789"),
        "Should return false for invalid length"
    );
}

/// Tests `is_legacy_id` with non-numeric characters in a legacy ID.
#[test]
fn is_legacy_id_with_non_numeric_characters_legacy() {
    assert!(
        is_legacy_id("80-01-01 5009-004"),
        "Should identify legacy ID after sanitisation"
    );
}

/// Tests `is_legacy_id` with non-numeric characters in a modern ID.
#[test]
fn is_legacy_id_with_non_numeric_characters_modern() {
    assert!(
        !is_legacy_id("80-01-01 5009-087"),
        "Should identify modern ID after sanitisation"
    );
}

/// Tests `is_legacy_id` with the empty string.
#[test]
fn is_legacy_id_with_empty_string() {
    assert!(!is_legacy_id(""), "Should return false for empty string");
}

/// Tests that `is_legacy_id` reads only the race digit and does not validate the ID: a 13-digit
/// number with a bad date, citizenship digit or checksum is still reported by its race digit.
#[test]
fn is_legacy_id_does_not_validate() {
    assert!(is_legacy_id("1234567890123"), "Bad date, race digit 2");
    assert!(is_legacy_id("8001015009000"), "Bad checksum, race digit 0");
    assert!(is_legacy_id("8001015009307"), "Citizenship 3, race digit 0");
    assert!(!is_legacy_id("8001015009080"), "Bad checksum, race digit 8");
}
