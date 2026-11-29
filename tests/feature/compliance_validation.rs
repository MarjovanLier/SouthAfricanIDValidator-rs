//! Ports the PHP `ComplianceValidationTest`: compliance with data protection regulations and
//! best practice.

use south_african_id_validator::{Validity, luhn_id_validate};

/// Invalid numbers, one for each reason a number can fail.
const INVALID_IDS: [&str; 4] = [
    // Invalid checksum
    "8001015009088",
    // Invalid month
    "8013015009087",
    // Invalid day
    "8001325009087",
    // Invalid citizenship
    "8001015009387",
];

/// Partly masked numbers.
const ANONYMISED_PATTERNS: [&str; 5] = [
    // Middle masked
    "800101****087",
    // Start masked
    "******5009087",
    // End masked
    "800101500****",
    // All but the check digit masked
    "XXXXXXXXXXXX7",
    // Check digit masked
    "8001015009***",
];

/// Validating a second number does not change the result for the first.
#[test]
fn no_data_persistence() {
    let test_id = "8001015009087";
    // A known valid number for 1985
    let test_id_2 = "8501015009086";

    let result_1 = luhn_id_validate(test_id);
    let result_2 = luhn_id_validate(test_id_2);
    let result_3 = luhn_id_validate(test_id);

    assert_eq!(
        result_1,
        Validity::Valid,
        "First ID validation must succeed to verify validator functionality"
    );
    assert_eq!(
        result_2,
        Validity::Valid,
        "Second ID validation must succeed to verify validator handles multiple IDs"
    );
    assert_eq!(
        result_3,
        Validity::Valid,
        "Re-validation of first ID must succeed, confirming no data persistence between validations"
    );

    // PHP also reflects on a `new SouthAfricanIDValidator()` to assert it has no static
    // properties. Rust has no validator object and no reflection; the API is free functions.
}

/// The result for an invalid number never holds the number itself.
#[test]
fn gdpr_compliant_error_messages() {
    for invalid_id in INVALID_IDS {
        // PHP asserts that the result is not the number and is true, false or null, and that any
        // exception message leaves the number out. The Rust function cannot throw and returns a
        // `Validity`, so the nearest check is that the result's text leaves the number out.
        let result = luhn_id_validate(invalid_id);
        assert!(
            !format!("{result:?}").contains(invalid_id),
            "Validator must not return the ID itself as a result, ensuring no PII leakage"
        );
    }
}

/// Validation returns only the validity.
#[test]
fn data_minimization() {
    assert_eq!(
        luhn_id_validate("8001015009087"),
        Validity::Valid,
        "Validator must only process minimum required data and return boolean result"
    );
}

/// A valid number validates, and the validator has no logging methods.
#[test]
fn audit_trail_compatibility() {
    assert_eq!(
        luhn_id_validate("8001015009087"),
        Validity::Valid,
        "Valid ID must validate successfully for audit trail compatibility testing"
    );

    // PHP also reflects on the class to assert that no method name contains "log", "audit",
    // "record" or "trace". Rust has no reflection; the public functions are listed in lib.rs.
}

/// A valid number validates, and the validator has no extraction methods that could be misused.
#[test]
fn purpose_limitation() {
    assert_eq!(
        luhn_id_validate("8001015009087"),
        Validity::Valid,
        "Validator must successfully validate ID whilst adhering to purpose limitation principle"
    );

    // PHP also asserts with method_exists() that methods such as getBirthDate() and getGender()
    // do not exist. Rust cannot test for a missing function at run time: a call to one does not
    // compile.
}

/// Partly masked numbers are rejected.
#[test]
fn anonymization_support() {
    for anonymised_pattern in ANONYMISED_PATTERNS {
        assert_eq!(
            luhn_id_validate(anonymised_pattern),
            Validity::Invalid,
            "Validator must reject anonymised ID pattern: {anonymised_pattern} to maintain data integrity"
        );
    }
}
