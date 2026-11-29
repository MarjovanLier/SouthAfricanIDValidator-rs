//! Port of the PHP test class `tests/Unit/MutationEdgeCaseConversionTest.php`: edge cases that
//! kill mutation escapes in the legacy to modern conversion.

use crate::{ModernIndicator, Validity, convert_legacy_to_modern, luhn_id_validate};

/// Only a number that validates as exactly `Valid` is converted or returned.
#[test]
fn convert_legacy_validation_strictness() {
    // An invalid checksum: luhn_id_validate gives Invalid.
    let invalid_checksum = "8001015009000";
    let result = convert_legacy_to_modern(invalid_checksum, ModernIndicator::Unspecified);
    assert_eq!(result, None, "Invalid checksum returns null");

    // Citizenship 3: luhn_id_validate gives InvalidCitizenship.
    let invalid_citizen = "8001015009304";
    let result2 = convert_legacy_to_modern(invalid_citizen, ModernIndicator::Unspecified);
    assert_eq!(result2, None, "Invalid citizenship returns null");

    // A modern number (race indicator 8) comes back unchanged.
    let modern_id = "8001015009087";
    let result3 = convert_legacy_to_modern(modern_id, ModernIndicator::Unspecified);
    assert_eq!(
        result3.as_deref(),
        Some(modern_id),
        "Modern ID returns unchanged"
    );

    // A valid legacy number (race indicator 0) is converted.
    let legacy_id = "8001015009004";
    let result4 = convert_legacy_to_modern(legacy_id, ModernIndicator::Unspecified);
    assert!(result4.is_some(), "Valid legacy converts");
    assert_eq!(
        result4.as_deref(),
        Some("8001015009087"),
        "Conversion is correct"
    );
}

/// The recalculated check digit makes every converted number valid.
#[test]
fn convert_legacy_bit_shift_logic() {
    // A valid legacy number with race 0.
    let legacy_id = "8001015009004";
    let result = convert_legacy_to_modern(legacy_id, ModernIndicator::Unspecified);
    assert!(result.is_some(), "Conversion succeeds");

    // The checksum was recalculated correctly.
    let is_valid = luhn_id_validate(result.as_deref().unwrap());
    assert_eq!(is_valid, Validity::Valid, "Converted ID has valid checksum");

    // Different race indicators, keyed by the legacy number as in PHP.
    let legacy_ids = [
        ("8001015009012", "1"),
        ("8001015009020", "2"),
        ("8001015009038", "3"),
    ];

    for (legacy, race) in legacy_ids {
        if let Some(converted) = convert_legacy_to_modern(legacy, ModernIndicator::Unspecified) {
            assert_eq!(
                luhn_id_validate(&converted),
                Validity::Valid,
                "Converted ID from race {race} is valid",
            );
        }
    }
}

/// Indicators 8 and 9 are written as their digits.
#[test]
fn convert_legacy_string_casting() {
    let legacy_id = "8001015009004";

    let result8 = convert_legacy_to_modern(legacy_id, ModernIndicator::Unspecified);
    assert!(result8.is_some(), "Returns string");
    assert_eq!(
        result8.as_deref(),
        Some("8001015009087"),
        "Casts 8 to string correctly"
    );

    let result9 = convert_legacy_to_modern(legacy_id, ModernIndicator::Unknown);
    assert!(result9.is_some(), "Returns string");
    assert_eq!(
        result9.as_deref(),
        Some("8001015009095"),
        "Casts 9 to string correctly"
    );
}
