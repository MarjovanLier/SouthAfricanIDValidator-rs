//! Port of the PHP test `tests/Unit/ConvertLegacyToModernNonLegacyTest.php`: modern numbers
//! come back unchanged and invalid input gives `None` (PHP `null`).

use std::borrow::Cow;

use crate::{ModernIndicator, convert_legacy_to_modern};

/// Converts with an int indicator, as PHP's `$modernIndicator` argument takes it; an indicator
/// other than 8 or 9 is rejected by `ModernIndicator::try_from`, which stands for PHP's `null`.
fn convert_with(legacy_id: &str, modern_indicator: i64) -> Option<String> {
    ModernIndicator::try_from(modern_indicator)
        .ok()
        .and_then(|indicator| convert_legacy_to_modern(legacy_id, indicator))
        .map(Cow::into_owned)
}

/// Indicators 7, 10, 0 and -8 give `None`.
#[test]
fn invalid_modern_indicator_returns_null() {
    let legacy_id = "8001015009004";

    for indicator in [7, 10, 0, -8] {
        assert!(
            ModernIndicator::try_from(indicator).is_err(),
            "Invalid modern indicator {indicator} should be rejected"
        );
        assert_eq!(
            convert_with(legacy_id, indicator),
            None,
            "Invalid modern indicator {indicator} should return null"
        );
    }
}

/// A valid number with race indicator 8 comes back unchanged.
#[test]
fn modern_id_with_indicator_eight_unchanged() {
    let modern_id = "8001015009087";

    assert_eq!(
        convert_legacy_to_modern(modern_id, ModernIndicator::Unspecified).as_deref(),
        Some(modern_id),
        "Modern ID with race indicator 8 should remain unchanged"
    );
}

/// A valid number with race indicator 9 comes back unchanged.
#[test]
fn modern_id_with_indicator_nine_unchanged() {
    let modern_id = "8001015009095";

    assert_eq!(
        convert_legacy_to_modern(modern_id, ModernIndicator::Unspecified).as_deref(),
        Some(modern_id),
        "Modern ID with race indicator 9 should remain unchanged"
    );
}

/// An invalid number gives `None`.
#[test]
fn invalid_id_returns_null() {
    assert_eq!(
        convert_legacy_to_modern("1234567890123", ModernIndicator::Unspecified),
        None,
        "Invalid ID should return null"
    );
}

/// A number that is too short gives `None`.
#[test]
fn invalid_length_returns_null() {
    assert_eq!(
        convert_legacy_to_modern("800101500908", ModernIndicator::Unspecified),
        None,
        "ID with invalid length should return null"
    );
}

/// An invalid citizenship digit gives `None`.
#[test]
fn invalid_citizenship_returns_null() {
    assert_eq!(
        convert_legacy_to_modern("8001015009307", ModernIndicator::Unspecified),
        None,
        "ID with invalid citizenship digit should return null"
    );
}
