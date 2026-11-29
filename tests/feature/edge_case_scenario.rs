//! Ports the PHP `EdgeCaseScenarioTest`: unusual but important scenarios that occur in
//! production.

use south_african_id_validator::{Validity, luhn_id_validate};

/// Valid numbers from several decades.
const KNOWN_VALID_IDS: [&str; 5] = [
    "8701105800085",
    "3202295029085",
    "4806010046080",
    "3206015052087",
    "0809015019080",
];

/// The locales that the PHP test switches to.
const LOCALES: [&str; 3] = ["en_US.UTF-8", "af_ZA.UTF-8", "zu_ZA.UTF-8"];

/// The time zones that the PHP test switches to.
const TIMEZONES: [&str; 3] = ["UTC", "Africa/Johannesburg", "America/New_York"];

/// A number from 1932 validates, and a number whose century is ambiguous gives true or false.
#[test]
fn elderly_citizens() {
    // Born in 1932
    assert_eq!(
        luhn_id_validate("3202295029085"),
        Validity::Valid,
        "ID from 1932 must be valid for elderly citizen"
    );

    // Born in 1920 or 2020
    assert_ne!(
        luhn_id_validate("2001015029085"),
        Validity::InvalidCitizenship,
        "Century-ambiguous ID must return boolean"
    );
}

/// A known number for a young person validates.
#[test]
fn newborn_validation() {
    // Born in 2008
    assert_eq!(
        luhn_id_validate("0809015019080"),
        Validity::Valid,
        "ID for young person must be valid"
    );
}

/// Validation does not depend on the current date.
#[test]
fn system_date_change_scenario() {
    let results: Vec<Validity> = KNOWN_VALID_IDS
        .iter()
        .take(3)
        .map(|id| luhn_id_validate(id))
        .collect();

    assert_eq!(
        results,
        [Validity::Valid, Validity::Valid, Validity::Valid],
        "Validation must be consistent"
    );
}

/// A valid number validates under each locale and time zone label.
#[test]
fn locale_and_timezone_independence() {
    let id_number = "8701105800085";

    // PHP calls setlocale() and date_default_timezone_set() before each validation. The Rust
    // standard library has neither setting and the validator reads no clock or locale, so each
    // label repeats the validation only.
    for locale in LOCALES {
        assert_eq!(
            luhn_id_validate(id_number),
            Validity::Valid,
            "Must validate correctly with locale: {locale}"
        );
    }

    for timezone in TIMEZONES {
        assert_eq!(
            luhn_id_validate(id_number),
            Validity::Valid,
            "Should validate correctly with timezone: {timezone}"
        );
    }
}

/// A number validates within a low memory budget.
#[test]
fn low_memory_scenario() {
    // PHP also asserts that memory_get_usage() grows by less than 2 MB. Safe Rust has no memory
    // counter; the validation itself is the part that can be checked.
    assert_eq!(
        luhn_id_validate("8701105800085"),
        Validity::Valid,
        "Should validate even with low memory"
    );
}

/// 100 validations in 20 rounds over five numbers all succeed.
#[test]
fn concurrent_access_scenario() {
    let mut results = Vec::new();
    let mut iteration = 0;
    for _ in 0..20 {
        for id in KNOWN_VALID_IDS {
            results.push((id, luhn_id_validate(id), iteration));
            iteration += 1;
        }
    }

    for (id, result, result_iteration) in results {
        assert_eq!(
            result,
            Validity::Valid,
            "Concurrent validation {result_iteration} failed for ID: {id}"
        );
    }
}

/// A known citizen number validates.
#[test]
fn special_citizenship_cases() {
    // Citizenship digit 0
    assert_eq!(
        luhn_id_validate("8701105800085"),
        Validity::Valid,
        "Known citizen ID should be valid"
    );
}
