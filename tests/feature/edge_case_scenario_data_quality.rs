//! Ports the PHP `EdgeCaseScenarioDataQualityTest`: identity numbers that reach the validator
//! through mistyped, re-encoded, migrated or corrupted data.

use south_african_id_validator::{Validity, luhn_id_validate};

/// The characters that PHP's `trim()` removes by default.
const PHP_TRIM_CHARACTERS: [char; 6] = [' ', '\t', '\n', '\r', '\0', '\u{b}'];

/// Common OCR and typing mistakes.
const AMBIGUOUS_INPUTS: [&str; 4] = [
    // O instead of 0
    "87O11O58OOO85",
    // l instead of 1, S instead of 5
    "870ll0580008S",
    // Full-width 5
    "870110580008\u{ff15}",
    // Full-width digits
    "\u{ff18}\u{ff17}\u{ff10}\u{ff11}\u{ff11}\u{ff10}\u{ff15}\u{ff18}\u{ff10}\u{ff10}\u{ff10}\u{ff18}\u{ff15}",
];

/// Common data entry errors.
const ERROR_PATTERNS: [&str; 6] = [
    // Double-typed digit: an extra 8 at the start
    "88701105800085",
    // Skipped digit: the first digit missing
    "801105800085",
    // Skipped digit: a 0 missing in the date
    "870115800085",
    // Transposition: 87 became 78
    "7801105800085",
    // Transposition: 01 became 10
    "8710105800085",
    // Transposition: 80 became 08
    "8701105080085",
];

/// Records from a legacy system, with their format names. As in PHP, the escapes are literal
/// backslashes followed by a letter, not control characters.
const LEGACY_DATA: [(&str, &str); 5] = [
    ("8701105800085", "clean"),
    (" 8701105800085 ", "padded"),
    ("8701105800085\\n", "with_newline"),
    ("\\t8701105800085", "with_tab"),
    ("8701105800085\\r\\n", "windows_line_ending"),
];

/// Corrupted database values.
const CORRUPTED_DATA: [&str; 3] = [
    // Corrupted last digit
    "870110580008?",
    // Several corrupted digits
    "8701105800???",
    // Hex encoded (partial)
    "\\x38373031313035",
];

/// Letters and full-width digits that look like digits do not validate.
#[test]
fn visually_ambiguous_characters() {
    for ambiguous_input in AMBIGUOUS_INPUTS {
        assert_eq!(
            luhn_id_validate(ambiguous_input),
            Validity::Invalid,
            "Visually ambiguous input should fail: {ambiguous_input}"
        );
    }
}

/// Extra, missing and transposed digits do not validate.
#[test]
fn data_entry_error_patterns() {
    for error_pattern in ERROR_PATTERNS {
        assert_ne!(
            luhn_id_validate(error_pattern),
            Validity::Valid,
            "Data entry error should not validate: {error_pattern}"
        );
    }
}

/// ASCII digits are the same bytes in UTF-8, ASCII and ISO-8859-1, so each encoding validates.
#[test]
fn encoding_issues() {
    let valid_id = "8701105800085";
    let encodings = [
        ("UTF-8", valid_id),
        ("ASCII", valid_id),
        ("ISO-8859-1", valid_id),
    ];

    for (encoding, id) in encodings {
        assert_eq!(
            luhn_id_validate(id),
            Validity::Valid,
            "Should validate correctly with encoding: {encoding}"
        );
    }
}

/// Each legacy record validates after trimming.
#[test]
fn legacy_system_migration() {
    for (id, format) in LEGACY_DATA {
        let cleaned = id.trim_matches(PHP_TRIM_CHARACTERS);
        assert_eq!(
            luhn_id_validate(cleaned),
            Validity::Valid,
            "Legacy format \"{format}\" should validate after cleaning"
        );
    }
}

/// Corrupted values do not validate.
#[test]
fn database_corruption_recovery() {
    for corrupted in CORRUPTED_DATA {
        assert_eq!(
            luhn_id_validate(corrupted),
            Validity::Invalid,
            "Corrupted data should not validate: {corrupted}"
        );
    }
}
