//! Port of the PHP test `tests/Unit/ExtractInfoTest.php`: `extract_info`.

use crate::luhn::check_digit;
use crate::{Citizenship, Gender, IdValidationResult, RaceIndicator, extract_info};

/// The PHP data provider `provideRaceDigits`: label, race digit, race indicator value and
/// legacy flag.
const RACE_DIGITS: [(&str, &str, &str, bool); 10] = [
    ("digit 0 is white", "0", "white", true),
    ("digit 1 is cape coloured", "1", "cape_coloured", true),
    ("digit 2 is malay", "2", "malay", true),
    ("digit 3 is griqua", "3", "griqua", true),
    ("digit 4 is chinese", "4", "chinese", true),
    ("digit 5 is indian", "5", "indian", true),
    ("digit 6 is other asian", "6", "other_asian", true),
    ("digit 7 is other coloured", "7", "other_coloured", true),
    ("digit 8 is unspecified", "8", "unspecified", false),
    ("digit 9 is unknown", "9", "unknown", false),
];

/// PHP's `$result['gender']`.
fn gender(result: &IdValidationResult) -> Option<&'static str> {
    result.gender().map(Gender::value)
}

/// PHP's `$result['citizenship']`.
fn citizenship(result: &IdValidationResult) -> Option<&'static str> {
    result.citizenship().map(Citizenship::value)
}

/// PHP's `$result['race_indicator']`.
fn race_indicator(result: &IdValidationResult) -> Option<&'static str> {
    result.race_indicator().map(RaceIndicator::value)
}

/// `prefix` with its Luhn check digit appended.
fn with_check_digit(prefix: &str) -> String {
    format!("{prefix}{}", check_digit(prefix))
}

/// Tests `extract_info` with a valid modern male South African citizen ID.
#[test]
fn extract_info_with_valid_modern_male_id() {
    let result = extract_info("8001015009087");

    assert!(result.valid(), "ID should be valid");
    let date_components = result
        .date_components()
        .expect("Date components should be an array");
    assert_eq!(date_components.year(), "80", "Year should be 80");
    assert_eq!(date_components.month(), "01", "Month should be 01");
    assert_eq!(date_components.day(), "01", "Day should be 01");
    assert_eq!(gender(&result), Some("male"), "Gender should be male");
    assert_eq!(
        citizenship(&result),
        Some("south_african_citizen"),
        "Should be SA citizen"
    );
    assert!(!result.is_legacy(), "Should not be legacy format");
    assert_eq!(
        race_indicator(&result),
        Some("unspecified"),
        "Race indicator should be unspecified (modern format)"
    );
}

/// Tests `extract_info` with a valid legacy female permanent resident ID.
#[test]
fn extract_info_with_valid_legacy_female_id() {
    // Female (4999), permanent resident (1), legacy (0).
    let result = extract_info(&with_check_digit("800101499910"));

    assert!(result.valid(), "ID should be valid");
    assert_eq!(gender(&result), Some("female"), "Gender should be female");
    assert_eq!(
        citizenship(&result),
        Some("permanent_resident"),
        "Should be permanent resident"
    );
    assert!(result.is_legacy(), "Should be legacy format");
    assert_eq!(
        race_indicator(&result),
        Some("white"),
        "Race indicator should be white (legacy apartheid classification)"
    );
}

/// Tests `extract_info` with an invalid ID number.
#[test]
fn extract_info_with_invalid_id() {
    let result = extract_info("1234567890123");

    assert!(!result.valid(), "ID should be invalid");
    assert_eq!(
        result.date_components(),
        None,
        "Date components should be null"
    );
    assert_eq!(gender(&result), None, "Gender should be null");
    assert_eq!(citizenship(&result), None, "Citizenship should be null");
    assert!(!result.is_legacy(), "Should not be legacy format");
    assert_eq!(
        race_indicator(&result),
        None,
        "Race indicator should be null"
    );
}

/// Tests `extract_info` with a refugee ID.
#[test]
fn extract_info_with_refugee_id() {
    // Male (5009), refugee (2), modern (8).
    let result = extract_info("8001015009285");

    assert!(result.valid(), "ID should be valid");
    assert_eq!(citizenship(&result), Some("refugee"), "Should be refugee");
    assert_eq!(gender(&result), Some("male"), "Gender should be male");
}

/// Tests `extract_info` with an ID containing non-numeric characters.
#[test]
fn extract_info_with_non_numeric_characters() {
    let result = extract_info("80-01-01 5009-087");

    assert!(result.valid(), "ID should be valid after sanitisation");
    let date_components = result
        .date_components()
        .expect("Date components should not be null");
    assert_eq!(
        date_components.year(),
        "80",
        "Year should be extracted correctly"
    );
    assert_eq!(
        gender(&result),
        Some("male"),
        "Gender should be extracted correctly"
    );
}

/// Tests `extract_info` with a too short ID.
#[test]
fn extract_info_with_too_short_id() {
    let result = extract_info("80010150090");

    assert!(!result.valid(), "ID should be invalid");
    assert_eq!(
        result.date_components(),
        None,
        "Date components should be null"
    );
    assert_eq!(gender(&result), None, "Gender should be null");
}

/// Tests the race indicator and legacy flag that `extract_info` reports for each race digit.
#[test]
fn extract_info_reports_each_race_digit() {
    for (label, digit, expected_indicator, expected_legacy) in RACE_DIGITS {
        let result = extract_info(&with_check_digit(&format!("80010150090{digit}")));

        assert!(result.valid(), "{label}: ID should be valid");
        assert_eq!(race_indicator(&result), Some(expected_indicator), "{label}");
        assert_eq!(result.is_legacy(), expected_legacy, "{label}");
    }
}
