//! Ports the PHP `ComplianceValidationGeneratedIdTest`: compliance tests that generate their own
//! identity numbers with an independently calculated check digit.

use south_african_id_validator::{Validity, luhn_id_validate};

/// A fixed year, not the clock, so the data does not change with the calendar.
const REFERENCE_YEAR: u32 = 2026;

/// The check digit that the PHP test calculates on its own: Luhn over the first 12 characters,
/// doubling the digit at position 11 and every second one before it.
fn independent_check_digit(number: &str) -> u32 {
    let mut sum = 0;
    let mut double = true;
    for byte in number.bytes().take(12).rev() {
        let mut digit = char::from(byte).to_digit(10).unwrap_or(0);
        if double {
            digit *= 2;
            if digit >= 10 {
                digit -= 9;
            }
        }

        sum += digit;
        double = !double;
    }

    (10 - (sum % 10)) % 10
}

/// The PHP `provideMinorIds` rows: one generated number per birth year of a person under 18,
/// labelled by age.
///
/// As in PHP, the 13-character base gets a 14th character, so the numbers are 14 digits long.
fn provide_minor_ids() -> Vec<(String, String)> {
    (0..18)
        .map(|age| {
            let minor_birth_year = (REFERENCE_YEAR - age) % 100;
            let minor_id = format!("{minor_birth_year:02}01015000008");
            let checksum = independent_check_digit(&minor_id);

            (format!("age {age}"), format!("{minor_id}{checksum}"))
        })
        .collect()
}

/// The validator gives a minor's number a true or false result, as for an adult.
#[test]
fn minor_data_protection() {
    let minor_ids = provide_minor_ids();
    assert_eq!(minor_ids.len(), 18);

    for (label, minor_id) in &minor_ids {
        assert_ne!(
            luhn_id_validate(minor_id),
            Validity::InvalidCitizenship,
            "{label}: Should handle minor ID appropriately"
        );
    }
}

/// Each number validates, once its check digit is corrected where needed, and the validator
/// keeps nothing between calls.
#[test]
fn right_to_erasure() {
    let ids = ["8001015009087", "8501015009083", "9001015009088"];

    for id in ids {
        let mut id_number = id.to_owned();
        let mut result = luhn_id_validate(&id_number);
        if result != Validity::Valid {
            let prefix = id.get(..12).expect("the number has 13 digits");
            id_number = format!("{prefix}{}", independent_check_digit(prefix));
            result = luhn_id_validate(&id_number);
        }

        assert_eq!(result, Validity::Valid, "Should validate ID: {id_number}");
    }

    // PHP also asserts that the class has no static properties. The Rust API is free functions
    // with no state, so the nearest check is that a repeated call gives the same result.
    assert_eq!(luhn_id_validate(ids[0]), Validity::Valid);
}
