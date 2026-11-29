//! Ports the PHP `SecurityValidationInputHandlingTest`: oversized, encoded, noisy and
//! timing-sensitive input.

use std::hint::black_box;
use std::time::Instant;

use south_african_id_validator::{Validity, luhn_id_validate};

/// Encodings of a valid number that must not validate.
const ENCODING_ATTEMPTS: [&str; 4] = [
    // Full-width digits
    "\u{ff18}\u{ff10}\u{ff10}\u{ff11}\u{ff10}\u{ff11}\u{ff15}\u{ff10}\u{ff10}\u{ff19}\u{ff10}\u{ff18}\u{ff17}",
    // URL encoding
    "%38%30%30%31%30%31%35%30%30%39%30%38%37",
    // HTML entities
    "&#56;&#48;&#48;&#49;&#48;&#49;&#53;&#48;&#48;&#57;&#48;&#56;&#55;",
    // Mixed encoding
    "80\u{ff10}1\u{ff10}15009087",
];

/// Invalid numbers whose validation time is compared with a valid one's.
const TIMING_INVALID_IDS: [&str; 3] = [
    // Wrong checksum
    "8001015009088",
    // Too long
    "80010150090877",
    // Non-numeric
    "abcdefghijklm",
];

/// Literal text that other languages use for missing or special values.
const SAFE_ERROR_CASES: [&str; 10] = [
    // Empty string
    "",
    // String literal
    "null",
    // Array notation
    "[]",
    // Object notation
    "{}",
    // Boolean literal
    "true",
    // Boolean literal
    "false",
    // JavaScript undefined
    "undefined",
    // Not a number
    "NaN",
    // Infinity
    "Infinity",
    // Negative infinity
    "-Infinity",
];

/// A valid number with separators that sanitising removes.
const VALID_ID_WITH_NOISE: [&str; 6] = [
    // Spaces
    "  8001015009087  ",
    // Hyphens
    "8-0-0-1-0-1-5-0-0-9-0-8-7",
    // Dots
    "8.0.0.1.0.1.5.0.0.9.0.8.7",
    // Slashes
    "8/0/0/1/0/1/5/0/0/9/0/8/7",
    // Telephone number style
    "(800)101-5009-087",
    // Grouped
    "800 101 5009 087",
];

/// Letters mixed with a valid number.
const PATTERNS_WITH_ID: [&str; 2] = [
    // Letters at the start and end
    "abc8001015009087xyz",
    // Letters in the middle
    "80abc01015009087",
];

/// A long run of digits fails, and a valid number inside long text or after a null byte is read.
#[test]
fn buffer_overflow_protection() {
    assert_eq!(luhn_id_validate(&"8".repeat(10_000)), Validity::Invalid);

    let embedded_id = format!("{}8001015009087{}", "A".repeat(1000), "B".repeat(1000));
    assert_eq!(
        luhn_id_validate(&embedded_id),
        Validity::Valid,
        "Should extract valid ID from long string"
    );

    assert_eq!(
        luhn_id_validate("8001015009087\0additional data"),
        Validity::Valid,
        "Should sanitise null bytes"
    );
}

/// Encoded digits do not validate, and zero-width spaces and soft hyphens are removed.
#[test]
fn encoding_attacks() {
    for encoding_attempt in ENCODING_ATTEMPTS {
        assert_eq!(
            luhn_id_validate(encoding_attempt),
            Validity::Invalid,
            "Encoding attack should fail: {encoding_attempt}"
        );
    }

    assert_eq!(
        luhn_id_validate("8\u{200b}0\u{200b}0\u{200b}1015009087"),
        Validity::Valid,
        "Zero-width spaces should be sanitised"
    );
    assert_eq!(
        luhn_id_validate("8\u{ad}001015009087"),
        Validity::Valid,
        "Soft hyphens should be sanitised"
    );
}

/// Validation of invalid numbers takes between 1/100 and 100 times as long as a valid one.
#[test]
fn timing_attack_resilience() {
    let valid_id = "8001015009087";

    let valid_start = Instant::now();
    for _ in 0..1000 {
        let _ = black_box(luhn_id_validate(black_box(valid_id)));
    }
    let valid_time = valid_start.elapsed().as_secs_f64();

    for invalid_id in TIMING_INVALID_IDS {
        let invalid_start = Instant::now();
        for _ in 0..1000 {
            let _ = black_box(luhn_id_validate(black_box(invalid_id)));
        }
        let invalid_time = invalid_start.elapsed().as_secs_f64();

        // Very fast failures are expected to be much faster, so they are skipped.
        if invalid_time < 0.0001 {
            continue;
        }

        let ratio = valid_time / invalid_time;
        assert!(ratio > 0.01, "Timing attack possible with: {invalid_id}");
        assert!(ratio < 100.0, "Timing attack possible with: {invalid_id}");
    }
}

/// Literal names of special values give false.
#[test]
fn safe_error_handling() {
    for test_case in SAFE_ERROR_CASES {
        // PHP asserts a boolean result, then false; `Invalid` is PHP's false.
        assert_eq!(
            luhn_id_validate(test_case),
            Validity::Invalid,
            "Should return false for: {test_case}"
        );
    }
}

/// Separators and letters around a valid number are removed, and letters alone fail.
#[test]
fn input_sanitization() {
    for noisy_id in VALID_ID_WITH_NOISE {
        assert_eq!(
            luhn_id_validate(noisy_id),
            Validity::Valid,
            "Should handle sanitizable input: {noisy_id}"
        );
    }

    for pattern_with_id in PATTERNS_WITH_ID {
        assert_eq!(
            luhn_id_validate(pattern_with_id),
            Validity::Valid,
            "Should extract valid ID from: {pattern_with_id}"
        );
    }

    // Digits broken up by letters still give the valid number.
    let extractable_pattern = "8x0x0x1x0x1x5x0x0x9x0x8x7";
    assert_eq!(
        luhn_id_validate(extractable_pattern),
        Validity::Valid,
        "Should extract valid ID from broken pattern: {extractable_pattern}"
    );

    let invalid_pattern = "abcdefghijklm";
    assert_eq!(
        luhn_id_validate(invalid_pattern),
        Validity::Invalid,
        "Should not validate pattern without digits: {invalid_pattern}"
    );
}
