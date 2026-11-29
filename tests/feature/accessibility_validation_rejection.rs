//! Ports the PHP `AccessibilityValidationRejectionTest`: input from assistive technology without
//! a usable identity number is rejected.

use south_african_id_validator::{Validity, luhn_id_validate};

/// Patterns that voice input might produce; none is numeric.
const VOICE_PATTERNS: &[&str] = &[
    "eight zero zero one zero one five zero zero nine zero eight seven",
    "eight double zero one zero one five double zero nine zero eight seven",
    "eight hundred and one zero one five thousand and nine zero eight seven",
];

/// Input errors that are more likely in high contrast mode.
const HIGH_CONTRAST_ERRORS: &[&str] = &[
    // O instead of 0
    "8OO1O15OO9O87",
    // B/8 and T/7 confusion
    "B00101500908T",
    // S/5 confusion
    "S001015009087",
];

/// Paste buffers with metadata around a valid number, which sanitising removes.
const PASTE_BUFFER_FORMATS: &[&str] = &[
    "ID: 8001015009087",
    "South African ID: 8001015009087",
    "[8001015009087]",
    "(8001015009087)",
    "Copy of 8001015009087",
];

/// Paste buffers without a valid number.
const INVALID_PASTE_FORMATS: &[&str] = &[
    "ID: ",
    "South African ID: none",
    "[invalid]",
    "()",
    "Copy of nothing",
];

/// Common errors that must be clearly invalid.
const ACCESSIBILITY_ERRORS: &[&str] = &[
    // Empty
    "",
    // Too short
    "123",
    // Too long
    "80010150090871234567",
    // Letters
    "ABCDEFGHIJKLM",
    // Special character
    "800101500908!",
];

/// Spoken numbers in words do not validate.
#[test]
fn voice_input_patterns() {
    for voice_pattern in VOICE_PATTERNS {
        assert_eq!(
            luhn_id_validate(voice_pattern),
            Validity::Invalid,
            "Should not validate voice pattern: {voice_pattern}"
        );
    }
}

/// The plain number validates and Braille number cells do not.
#[test]
fn braille_display_compatibility() {
    assert_eq!(luhn_id_validate("8001015009087"), Validity::Valid);
    assert_eq!(
        luhn_id_validate(
            "\u{283c}\u{2813}\u{281a}\u{281a}\u{2801}\u{281a}\u{2801}\u{2811}\u{281a}\u{281a}\u{280a}\u{281a}\u{2813}\u{281b}"
        ),
        Validity::Invalid
    );
}

/// Letters that look like digits do not validate.
#[test]
fn high_contrast_mode_input() {
    for high_contrast_error in HIGH_CONTRAST_ERRORS {
        assert_eq!(
            luhn_id_validate(high_contrast_error),
            Validity::Invalid,
            "Should not validate high contrast error: {high_contrast_error}"
        );
    }
}

/// A valid number is read from a paste buffer with metadata, and a buffer without one fails.
#[test]
fn assistive_tech_paste_buffers() {
    for paste_buffer_format in PASTE_BUFFER_FORMATS {
        assert_eq!(
            luhn_id_validate(paste_buffer_format),
            Validity::Valid,
            "Should extract ID from paste buffer format: {paste_buffer_format}"
        );
    }

    for invalid_format in INVALID_PASTE_FORMATS {
        assert_eq!(
            luhn_id_validate(invalid_format),
            Validity::Invalid,
            "Should not validate without valid ID: {invalid_format}"
        );
    }
}

/// Empty, short, long, alphabetic and punctuated input is clearly rejected.
#[test]
fn accessible_error_recovery() {
    for accessibility_error in ACCESSIBILITY_ERRORS {
        assert_eq!(
            luhn_id_validate(accessibility_error),
            Validity::Invalid,
            "Must clearly reject: '{accessibility_error}'"
        );
    }
}
