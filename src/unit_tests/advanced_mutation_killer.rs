//! Port of the PHP test `tests/Unit/AdvancedMutationKillerTest.php`: the early returns in the
//! date validation (length check, 1800s and 1900s path).

use crate::{Validity, is_valid_id_date, luhn_id_validate};

/// Inputs shorter than six characters, which the length check must reject.
const PROBLEMATIC_LENGTHS: &[&str] = &["", "1", "12", "123", "1234", "12345"];

/// Historical leap days valid through the 1800s early return.
const HISTORICAL_LEAP_DATES: &[&str] = &["960229"];

/// Dates at the century boundary that take the 1800s or 1900s path.
const CENTURY_BOUNDARY_DATES: &[&str] = &["880101", "991231"];

/// Dates that must take the 1800s or 1900s path.
const EIGHTEEN_HUNDRED_DATES: &[&str] = &["850101", "920229", "970630", "991225"];

/// Every input shorter than six characters fails the length check.
#[test]
fn line138_mutation_detection_via_length_bypass() {
    for &input in PROBLEMATIC_LENGTHS {
        assert!(
            !is_valid_id_date(input),
            "Input '{input}' (length {}) MUST fail due to length validation at line 138",
            input.len()
        );
    }

    assert!(
        !is_valid_id_date("1234"),
        "Input \"1234\" should fail length check, not become valid date \"181234\""
    );
}

/// Dates valid in the 1800s or 1900s return early as valid.
#[test]
fn line143_mutation_via_path_divergence() {
    for &date in HISTORICAL_LEAP_DATES {
        assert!(
            is_valid_id_date(date),
            "Date {date} should be valid via 1800s early return"
        );
    }

    for &date in CENTURY_BOUNDARY_DATES {
        assert!(
            is_valid_id_date(date),
            "Date {date} must be valid via 1800s path early return"
        );
    }

    for &date in EIGHTEEN_HUNDRED_DATES {
        assert!(
            is_valid_id_date(date),
            "Date {date} must be valid - tests 1800s path functionality"
        );
    }
}

/// The length check, the 1800s early return and a full validation work together.
#[test]
fn integrated_mutation_detection() {
    assert!(
        !is_valid_id_date("12345"),
        "Integration: Length validation must work (Line 138)"
    );
    assert!(
        is_valid_id_date("880101"),
        "Integration: 1800s early return must work (Line 143)"
    );
    assert_ne!(
        luhn_id_validate("8701105800085"),
        Validity::InvalidCitizenship,
        "Integration: Sanitizer optimization should work in full validation context (Line 168)"
    );

    let result = luhn_id_validate("8701105800085");
    assert!(
        matches!(result, Validity::Valid | Validity::Invalid),
        "Integration test: Full ID validation should complete successfully with all optimizations"
    );
}
