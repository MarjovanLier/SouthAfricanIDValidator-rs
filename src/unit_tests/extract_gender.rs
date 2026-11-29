//! Port of the PHP test `tests/Unit/ExtractGenderTest.php`: `extract_gender`.

use crate::luhn::check_digit;
use crate::{Gender, extract_gender};

/// The PHP data provider `femaleSequenceProvider`.
const FEMALE_SEQUENCES: [&str; 6] = ["0000", "0001", "1234", "2500", "4998", "4999"];

/// The PHP data provider `maleSequenceProvider`.
const MALE_SEQUENCES: [&str; 6] = ["5000", "5001", "6789", "7500", "9998", "9999"];

/// The gender backing value that PHP's `extractGender` returns, or `None`.
fn gender_value(id_number: &str) -> Option<&'static str> {
    extract_gender(id_number).map(Gender::value)
}

/// The ID `800101{sequence}08` with its Luhn check digit appended.
fn id_with_sequence(sequence_number: &str) -> String {
    let base_id = format!("800101{sequence_number}08");
    format!("{base_id}{}", check_digit(&base_id))
}

/// Tests `extract_gender` with various female sequence numbers.
#[test]
fn extract_gender_with_female_sequences() {
    for (data_set, sequence_number) in FEMALE_SEQUENCES.into_iter().enumerate() {
        assert_eq!(
            gender_value(&id_with_sequence(sequence_number)),
            Some("female"),
            "data set #{data_set}: Sequence {sequence_number} should indicate female"
        );
    }
}

/// Tests `extract_gender` with various male sequence numbers.
#[test]
fn extract_gender_with_male_sequences() {
    for (data_set, sequence_number) in MALE_SEQUENCES.into_iter().enumerate() {
        assert_eq!(
            gender_value(&id_with_sequence(sequence_number)),
            Some("male"),
            "data set #{data_set}: Sequence {sequence_number} should indicate male"
        );
    }
}

/// Tests `extract_gender` with an invalid ID length.
#[test]
fn extract_gender_with_invalid_length() {
    assert_eq!(
        gender_value("123456789"),
        None,
        "Should return null for invalid length"
    );
}

/// Tests `extract_gender` with non-numeric characters.
#[test]
fn extract_gender_with_non_numeric_characters() {
    assert_eq!(
        gender_value("80-01-01 5009-087"),
        Some("male"),
        "Should extract gender after sanitisation"
    );
}

/// Tests `extract_gender` at the boundary (4999/5000).
#[test]
fn extract_gender_at_boundary() {
    assert_eq!(
        gender_value("8001014999087"),
        Some("female"),
        "4999 should be female"
    );
    assert_eq!(
        gender_value("8001015000087"),
        Some("male"),
        "5000 should be male"
    );
}

/// Tests that `extract_gender` reads only the sequence number and does not validate the ID: an
/// invalid citizenship digit or checksum still gives a gender.
#[test]
fn extract_gender_does_not_validate() {
    assert_eq!(
        gender_value("8001015009387"),
        Some("male"),
        "Citizenship digit 3"
    );
    assert_eq!(
        gender_value("8001014999000"),
        Some("female"),
        "Bad checksum"
    );
}

/// Tests that a fullwidth digit is not read as a digit, so the input is too short.
#[test]
fn extract_gender_with_fullwidth_digit() {
    assert_eq!(gender_value("\u{FF18}001015009087"), None);
}
