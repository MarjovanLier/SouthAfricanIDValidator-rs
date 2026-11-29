//! Port of the PHP test `tests/Unit/IntegrationTest.php`: how `convert_legacy_to_modern`,
//! `extract_info` and `luhn_id_validate` work together.

use crate::{
    Citizenship, Gender, ModernIndicator, RaceIndicator, Validity, convert_legacy_to_modern,
    extract_info, luhn_id_validate,
};

/// A valid legacy ID with race indicator 0.
const LEGACY_ID: &str = "8001015009004";

/// Tests that `extract_info` reads an ID converted from the legacy to the modern format, with
/// all its data preserved.
#[test]
fn extract_info_after_convert_legacy_to_modern() {
    let modern_id = convert_legacy_to_modern(LEGACY_ID, ModernIndicator::Unspecified)
        .expect("Converted ID should be a string");

    let result = extract_info(&modern_id);

    assert!(result.valid(), "Converted ID should be valid");
    assert!(
        !result.is_legacy(),
        "Converted ID should be modern, not legacy"
    );
    let race_indicator = result.race_indicator().map(RaceIndicator::value);
    assert!(
        matches!(race_indicator, Some("unspecified" | "unknown")),
        "Race indicator should be modern (unspecified or unknown)"
    );
    let date_components = result.date_components().expect("Date should be preserved");
    assert_eq!(
        (
            date_components.year(),
            date_components.month(),
            date_components.day()
        ),
        ("80", "01", "01"),
        "Date should be preserved"
    );
    assert_eq!(
        result.gender().map(Gender::value),
        Some("male"),
        "Gender should be preserved"
    );
    assert_eq!(
        result.citizenship().map(Citizenship::value),
        Some("south_african_citizen"),
        "Citizenship should be preserved"
    );
}

/// Tests that a legacy ID converted to the modern format passes full validation and keeps its
/// data.
#[test]
fn round_trip_conversion_validation() {
    assert_eq!(
        luhn_id_validate(LEGACY_ID),
        Validity::Valid,
        "Legacy ID should be valid before conversion"
    );

    let modern_id = convert_legacy_to_modern(LEGACY_ID, ModernIndicator::Unspecified)
        .expect("Conversion should return string");

    assert_eq!(
        luhn_id_validate(&modern_id),
        Validity::Valid,
        "Converted modern ID should pass full validation"
    );

    let legacy_info = extract_info(LEGACY_ID);
    let modern_info = extract_info(&modern_id);

    assert_eq!(
        legacy_info.date_components(),
        modern_info.date_components(),
        "Date must be preserved"
    );
    assert_eq!(
        legacy_info.gender(),
        modern_info.gender(),
        "Gender must be preserved"
    );
    assert_eq!(
        legacy_info.citizenship(),
        modern_info.citizenship(),
        "Citizenship must be preserved"
    );
}

/// Tests `extract_info` with an invalid citizenship digit, for which `luhn_id_validate` gives
/// `InvalidCitizenship` (PHP `null`).
#[test]
fn extract_info_with_invalid_citizenship() {
    let result = extract_info("8001015009381");

    assert!(
        !result.valid(),
        "ID with invalid citizenship should have valid=false"
    );
    assert_eq!(
        result.date_components(),
        None,
        "Date components should be null for invalid ID"
    );
    assert_eq!(
        result.gender(),
        None,
        "Gender should be null for invalid ID"
    );
    assert_eq!(
        result.citizenship(),
        None,
        "Citizenship should be null for invalid ID"
    );
    assert!(
        !result.is_legacy(),
        "Legacy flag should be false for invalid ID"
    );
    assert_eq!(
        result.race_indicator(),
        None,
        "Race indicator should be null for invalid ID"
    );
}

/// Tests `extract_info` with an invalid date (month 13) but a valid checksum.
#[test]
fn extract_info_with_invalid_date_valid_checksum() {
    let result = extract_info("9913015000087");

    assert!(
        !result.valid(),
        "ID with invalid date should have valid=false"
    );
    assert_eq!(
        result.date_components(),
        None,
        "Date components should be null when date is invalid"
    );
}
