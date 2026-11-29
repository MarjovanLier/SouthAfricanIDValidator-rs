//! Port of the PHP test class `tests/Unit/KillMutationsTest.php`: tests that kill mutations of
//! the Luhn checksum arithmetic (integer digits, addition instead of subtraction).

use crate::{ModernIndicator, Validity, convert_legacy_to_modern, luhn, luhn_id_validate};

/// The Luhn checksum adds digits; a subtraction mutation would make these valid numbers fail.
#[test]
fn luhn_uses_addition_not_subtraction() {
    let valid_ids = [
        // Well-formed, known-valid SA IDs used throughout the suite.
        "8001015009087",
        "8801235111088",
        "9912310001083",
        // Many zeros to exercise doubling and subtraction-of-9 logic.
        "0001010000089",
    ];

    for valid_id in valid_ids {
        assert_eq!(
            luhn_id_validate(valid_id),
            Validity::Valid,
            "Valid SA ID {valid_id} should pass Luhn with addition; subtraction mutation would break it.",
        );
    }

    // A minimal Luhn-positive case on the checksum itself makes the arithmetic direction plain.
    assert!(
        luhn::is_valid("26"),
        "Minimal Luhn '26' must be valid using addition, not subtraction."
    );
}

/// The conversion recalculates the check digit from integer digits.
#[test]
fn conversion_checksum_uses_integer_digits() {
    // A valid legacy ID (race indicator 0) with a known modern conversion outcome.
    let legacy_id = "8001015009004";
    let converted = convert_legacy_to_modern(legacy_id, ModernIndicator::Unspecified);

    assert_eq!(
        converted.as_deref(),
        Some("8001015009087"),
        "Conversion must compute checksum arithmetically using integer digits.",
    );
}

/// The Luhn checksum treats the digits of a real ID as integers.
#[test]
fn luhn_treats_digits_as_integers_for_real_id() {
    let id_number = "8001015009087";

    assert!(
        luhn::is_valid(id_number),
        "Digits must be treated as integers in checksum calculation for real IDs."
    );
}
