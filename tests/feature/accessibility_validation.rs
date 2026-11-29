//! Ports the PHP `AccessibilityValidationTest`: accessibility and internationalisation scenarios.

use south_african_id_validator::{Validity, luhn_id_validate};

/// Formats that screen readers might produce.
const SCREEN_READER_FORMATS: &[&str] = &[
    // Spaces between each digit
    "8 0 0 1 0 1 5 0 0 9 0 8 7",
    // Grouped with hyphens
    "800-101-5009-087",
    // Grouped with spaces
    "800 101 5009 087",
    // Normal format
    "8001015009087",
];

/// Artefacts that copying and pasting can add.
const COPY_PASTE_VARIANTS: &[&str] = &[
    // Leading tab
    "\t8001015009087",
    // Trailing newline
    "8001015009087\n",
    // Windows line endings
    "\r\n8001015009087\r\n",
    // Leading and trailing spaces
    " 8001015009087 ",
    // Zero-width spaces
    "\u{200b}8001015009087\u{200b}",
    // LTR and RTL marks
    "\u{200e}8001015009087\u{200f}",
];

/// Numbers that users might enter in chunks.
const CHUNKED_ENTRIES: &[&str] = &[
    "800101-5009087",
    "8001-01-5009087",
    "80-01-01-50-09-087",
    "8001015009087",
];

/// Patterns that alternative input devices might produce.
const ALTERNATIVE_INPUTS: &[&str] = &[
    // Standard keyboard
    "8001015009087",
    // Switch device (might add spaces)
    " 8001015009087",
    // Eye tracking (might add a trailing space)
    "8001015009087 ",
    // Head tracking (might have gaps)
    "8 001015009087",
];

/// Spaced and grouped screen reader formats validate.
#[test]
fn screen_reader_formatted_input() {
    for screen_reader_format in SCREEN_READER_FORMATS {
        assert_eq!(
            luhn_id_validate(screen_reader_format),
            Validity::Valid,
            "Should handle screen reader format: {screen_reader_format}"
        );
    }
}

/// Only the standard digits validate; full-width digits and look-alike letters do not.
#[test]
fn international_keyboard_layouts() {
    // Standard
    assert_eq!(luhn_id_validate("8001015009087"), Validity::Valid);
    // Japanese full-width
    assert_eq!(
        luhn_id_validate(
            "\u{ff18}\u{ff10}\u{ff10}\u{ff11}\u{ff10}\u{ff11}\u{ff15}\u{ff10}\u{ff10}\u{ff19}\u{ff10}\u{ff18}\u{ff17}"
        ),
        Validity::Invalid
    );
    // Common OCR or typing confusion (O for 0)
    assert_eq!(luhn_id_validate("8OO1O15OO9O87"), Validity::Invalid);
    // Common confusion (l for 1)
    assert_eq!(luhn_id_validate("800l0l5009087"), Validity::Invalid);
}

/// Whitespace and invisible characters from copying and pasting are removed.
#[test]
fn copy_paste_artifacts() {
    for copy_paste_variant in COPY_PASTE_VARIANTS {
        assert_eq!(
            luhn_id_validate(copy_paste_variant),
            Validity::Valid,
            "Should handle copy-paste artifacts"
        );
    }
}

/// Right-to-left override and mark characters are removed.
#[test]
fn rtl_language_context() {
    assert_eq!(luhn_id_validate("8001015009087"), Validity::Valid);
    assert_eq!(
        luhn_id_validate("\u{202e}8001015009087\u{202c}"),
        Validity::Valid,
        "RTL override might be sanitised"
    );
    assert_eq!(
        luhn_id_validate("\u{200f}8001015009087"),
        Validity::Valid,
        "RTL mark might be sanitised"
    );
}

/// Numbers that mobile devices format like telephone numbers validate.
#[test]
fn mobile_accessibility_features() {
    // Standard
    assert_eq!(luhn_id_validate("8001015009087"), Validity::Valid);
    // Auto-formatted like a telephone number
    assert_eq!(luhn_id_validate("800-101-500-9087"), Validity::Valid);
    // Dot separated
    assert_eq!(luhn_id_validate("800.101.500.9087"), Validity::Valid);
    // Voice-to-text spacing
    assert_eq!(luhn_id_validate("800 101 500 9 087"), Validity::Valid);
}

/// Numbers entered in chunks validate.
#[test]
fn cognitive_accessibility_patterns() {
    for chunked_entry in CHUNKED_ENTRIES {
        assert_eq!(
            luhn_id_validate(chunked_entry),
            Validity::Valid,
            "Should handle chunked entry: {chunked_entry}"
        );
    }
}

/// Spaces that alternative input devices add are removed.
#[test]
fn alternative_input_devices() {
    for alternative_input in ALTERNATIVE_INPUTS {
        assert_eq!(
            luhn_id_validate(alternative_input),
            Validity::Valid,
            "Should handle alternative input: '{alternative_input}'"
        );
    }
}
