//! Port of the PHP test `tests/Unit/ConvertLegacyToModernFormattingTest.php`: conversion
//! validates the sanitised digits but reads and copies raw characters.

use std::borrow::Cow;

use crate::{ModernIndicator, Validity, convert_legacy_to_modern, luhn_id_validate};

/// Converts with the default indicator 8.
fn convert(legacy_id: &str) -> Option<String> {
    convert_legacy_to_modern(legacy_id, ModernIndicator::Unspecified).map(Cow::into_owned)
}

/// A space at the race indicator position is not a legacy indicator, so the input comes back
/// unchanged.
#[test]
fn separator_at_race_position_is_unchanged() {
    assert_eq!(
        convert("800101 5009 004").as_deref(),
        Some("800101 5009 004")
    );
}

/// A separator in the first 11 characters is copied, and counts as 0 in the check digit, so
/// the result does not validate.
#[test]
fn separator_in_first_eleven_is_kept() {
    let result = convert("8001-015009004").unwrap();

    assert_eq!(result, "8001-01500982");
    assert_eq!(luhn_id_validate(&result), Validity::Invalid);
}

/// A leading space or multibyte character shifts the raw positions and is copied, while a
/// trailing space is dropped.
#[test]
fn surrounding_characters_shift_raw_positions() {
    assert_eq!(convert(" 8001015009004").as_deref(), Some(" 800101500984"));
    assert_eq!(convert("8001015009004 ").as_deref(), Some("8001015009087"));
    assert_eq!(
        convert("\u{200B}8001015009004").as_deref(),
        Some("\u{200B}8001015083")
    );
}

/// A fullwidth digit is not a digit, so the input is too short and gives PHP's `null`.
#[test]
fn fullwidth_digit_returns_null() {
    assert_eq!(convert("\u{FF18}001015009004"), None);
}
