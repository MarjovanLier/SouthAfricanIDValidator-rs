//! Port of the PHP test class `tests/Unit/MutationKillerTestsEarlyReturnTest.php`: tests that
//! fail if the early returns of the date check are removed.

use crate::{Validity, is_valid_id_date, luhn_id_validate};

/// Every date that is not 6 characters long fails the length check.
#[test]
fn line138_length_validation_mutation_killer() {
    let invalid_lengths = [
        "",          // 0 chars
        "1",         // 1 char
        "12",        // 2 chars
        "123",       // 3 chars
        "1234",      // 4 chars
        "12345",     // 5 chars
        "1234567",   // 7 chars
        "12345678",  // 8 chars
        "123456789", // 9 chars
    ];

    for invalid_length in invalid_lengths {
        let result = is_valid_id_date(invalid_length);
        // PHP's message has the literal text `{strlen(...)}`, which sprintf does not expand.
        assert!(
            !result,
            "Length {{strlen({invalid_length})}} input '{invalid_length}' must fail length validation",
        );
    }

    // 5 characters fail before they are processed as a date.
    assert!(
        !is_valid_id_date("01010"),
        "Length 5 input should fail before being processed as a potential date",
    );
}

/// Dates valid in the 1800s or 1900s pass.
#[test]
fn line143_early_return_eighteen_hundreds_killer() {
    let historical_dates = ["880101", "960229", "990101"];

    for historical_date in historical_dates {
        assert!(
            is_valid_id_date(historical_date),
            "Date {historical_date} must be valid via 1800s early return path",
        );
    }

    // Dates at century boundaries; PHP asserts only on 991231.
    let century_boundary_dates = ["991231", "000101"];

    for century_boundary_date in century_boundary_dates {
        let result = is_valid_id_date(century_boundary_date);
        if century_boundary_date == "991231" {
            assert!(
                result,
                "Date 991231 (1999-12-31) should be valid via 1800s path early return"
            );
        }
    }

    let stress_test_dates = ["850315", "920229", "970630", "991225"];

    for stress_test_date in stress_test_dates {
        assert!(
            is_valid_id_date(stress_test_date),
            "Stress test: Date {stress_test_date} must pass via 1800s early return",
        );
    }
}

/// The length check, a 1800s date and a full number all give the expected result.
#[test]
fn integration_mutation_resistance() {
    assert!(
        !is_valid_id_date("12345"),
        "Length validation must work correctly"
    );

    assert!(
        is_valid_id_date("880101"),
        "1800s early return optimization must work correctly"
    );

    assert_eq!(
        luhn_id_validate("8701105800085"),
        Validity::Valid,
        "Full ID validation should work with sanitiser optimisation",
    );
}
