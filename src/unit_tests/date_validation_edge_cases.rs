//! Port of the PHP test `tests/Unit/DateValidationEdgeCasesTest.php`: the length checks and
//! the century paths of the date validation.

use crate::is_valid_id_date;

/// Dates valid in the 1800s or 1900s.
const VALID_HISTORIC_DATES: &[&str] = &["880101", "960229", "991231"];

/// Leap days valid in the 2000s.
const VALID_MODERN_ONLY: &[&str] = &["000229", "040229", "200229"];

/// Dates invalid in every century.
const INVALID_BOTH_CENTURIES: &[&str] = &["990230", "001301", "000000"];

/// Wrong-length inputs that would reach the 1800s and 1900s check without the length check.
const INVALID_LENGTH_DATES: &[&str] = &["", "1", "12", "123", "1234", "12345", "1234567"];

/// Wrong-length inputs that would reach the 2000s check without the length check.
const INVALID_LENGTHS: &[&str] = &["", "0", "00", "000", "0000", "00000", "0000000"];

/// Inputs that fail the length check before any century is tried.
const PUBLIC_LENGTH_FAILURES: &[&str] = &["", "1", "12345", "1234567"];

/// Every length other than six fails, and six-digit 1800s and 1900s dates validate.
#[test]
fn private_method_eighteen_hundreds_date_length() {
    for date in ["", "1", "12", "123", "1234", "12345", "1234567", "12345678"] {
        assert!(!is_valid_id_date(date), "{date}");
    }

    assert!(is_valid_id_date("880101"));
    assert!(is_valid_id_date("991231"));
}

/// Six-digit 2000s dates validate, and every other length fails.
#[test]
fn private_method_two_thousands_date_length() {
    assert!(is_valid_id_date("000101"));
    assert!(is_valid_id_date("200229"));

    for date in ["", "0", "00", "000", "0000", "00000", "0000000"] {
        assert!(!is_valid_id_date(date), "{date}");
    }
}

/// Historic and modern dates validate, and dates invalid in every century fail.
#[test]
fn century_validation_flow() {
    for &date in VALID_HISTORIC_DATES {
        assert!(
            is_valid_id_date(date),
            "Date {date} should be valid (1800s interpretation)"
        );
    }

    for &date in VALID_MODERN_ONLY {
        assert!(
            is_valid_id_date(date),
            "Date {date} should be valid (2000s interpretation)"
        );
    }

    for &date in INVALID_BOTH_CENTURIES {
        assert!(
            !is_valid_id_date(date),
            "Date {date} should be invalid in all centuries"
        );
    }
}

/// Empty, one-character and long inputs fail the length check.
#[test]
fn mutation_impact_on_private_methods() {
    assert!(
        !is_valid_id_date(""),
        "Empty string should fail length validation"
    );
    assert!(
        !is_valid_id_date("8"),
        "Single character should fail length validation"
    );
    assert!(
        !is_valid_id_date("88010112345678"),
        "Long string should fail length validation"
    );
}

/// Wrong-length inputs fail rather than reach the 1800s and 1900s check.
#[test]
fn mutation_line249_eighteen_hundreds_length() {
    for &date in INVALID_LENGTH_DATES {
        assert!(
            !is_valid_id_date(date),
            "Date '{date}' with invalid length must fail validation (targeting line 249 mutation)"
        );
    }

    assert!(
        !is_valid_id_date("1234"),
        "Length-4 input must fail, not become valid 1800s date 181234 if mutations are applied"
    );
}

/// Wrong-length inputs fail rather than reach the 2000s check.
#[test]
fn mutation_line275_two_thousands_length() {
    assert!(
        is_valid_id_date("000229"),
        "Test assumption: 000229 should be valid via 2000s path"
    );
    assert!(
        is_valid_id_date("040229"),
        "Test assumption: 040229 should be valid via 2000s path"
    );

    for &date in INVALID_LENGTHS {
        assert!(
            !is_valid_id_date(date),
            "Date '{date}' must fail 2000s validation length check (targeting line 275 mutation)"
        );
    }

    assert!(
        !is_valid_id_date("0000"),
        "Four zeros must fail, not become 200000 date if length validation is bypassed"
    );
}

/// The length check and both century paths work together.
#[test]
fn private_method_mutation_detection() {
    for &date in PUBLIC_LENGTH_FAILURES {
        assert!(
            !is_valid_id_date(date),
            "Date '{date}' should fail public length check before reaching private methods"
        );
    }

    assert!(
        is_valid_id_date("800101"),
        "Valid 1800s date should pass both public and private validations"
    );
    assert!(
        is_valid_id_date("050101"),
        "Valid 2000s date should pass both public and private validations"
    );
    assert!(
        !is_valid_id_date("801301"),
        "Invalid 1800s date should fail StringManipulation validation"
    );
    assert!(
        !is_valid_id_date("051301"),
        "Invalid 2000s date should fail StringManipulation validation"
    );
}
