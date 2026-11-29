//! Port of the PHP test `tests/Unit/EquivalentMutationBreakerTest.php`: edge cases where
//! apparently equivalent mutations of the date length check, the 1800s early return and the
//! sanitiser shortcut would behave differently.

use std::time::Instant;

use crate::{is_valid_id_date, sanitise};

/// Line 138: removing the length check would let wrong-length strings reach the century checks.
#[test]
fn line138_length_validation_critical_path() {
    let cases = [
        (
            "",
            "Empty string MUST fail length check. If passes, Line 138 mutation escaped!",
        ),
        (
            "12345",
            "Five-char string MUST fail length check. If passes, Line 138 mutation escaped!",
        ),
        (
            "1234567",
            "Seven-char string MUST fail length check. If passes, Line 138 mutation escaped!",
        ),
        (
            "0101",
            "CRITICAL: Four-char \"0101\" MUST fail length check. If passes as valid date, Line 138 mutation definitely escaped!",
        ),
        (
            "1212",
            "CRITICAL: Four-char \"1212\" MUST fail length check. If passes as valid date, Line 138 mutation definitely escaped!",
        ),
    ];

    for (date, message) in cases {
        assert!(!is_valid_id_date(date), "{message}");
    }
}

/// Line 143: removing the 1800s early return would send valid historical dates on to the 2000s
/// check.
#[test]
fn line143_early_return_removal_detection() {
    // 1888-01-01, 1896-02-29 (leap year) and 1999-12-31.
    for date in ["880101", "960229", "991231"] {
        assert!(
            is_valid_id_date(date),
            "Date {date} MUST be valid via 1800s path. If fails, Line 143 early return may have been bypassed and date rejected by 2000s validation!"
        );
    }

    assert!(
        is_valid_id_date("880101"),
        "MUTATION INDICATOR: 880101 should be valid. Test ensures 1800s path is working."
    );
}

/// Line 168: removing the all-digit shortcut in the sanitiser must not change any result.
#[test]
fn line168_sanitiser_optimisation_removal() {
    // 100,000 characters.
    let large_digit_string = "1234567890".repeat(10_000);

    let start = Instant::now();
    let result = sanitise(&large_digit_string);
    let execution_time = start.elapsed().as_secs_f64();

    assert_eq!(
        result, large_digit_string,
        "Large string should be unchanged"
    );
    assert!(
        execution_time < 1.0,
        "PERFORMANCE INDICATOR: Execution took {execution_time}s. If significantly slow, Line 168 optimization may have been bypassed. Note: This may vary by system performance."
    );

    for edge_case in ["", "0", "00000000000000000000000000000"] {
        assert_eq!(
            sanitise(edge_case),
            edge_case,
            "Edge case '{edge_case}' should be handled identically by both paths"
        );
    }

    for all_digit_input in ["123", "456789", "0000", "1234567890123"] {
        assert_eq!(
            sanitise(all_digit_input),
            all_digit_input,
            "All-digit input '{all_digit_input}' MUST be returned unchanged. Any modification suggests unexpected behaviour from Line 168 mutation."
        );
    }
}

/// Meta-test: verifies the known behaviours the mutations above rely on.
#[test]
fn mutation_behaviour_verification() {
    assert!(
        is_valid_id_date("880101"),
        "Baseline: Valid 6-char date should work"
    );
    assert!(
        !is_valid_id_date("12345"),
        "Baseline: Invalid length should fail"
    );
    assert_eq!(
        sanitise("123456"),
        "123456",
        "Baseline: Clean digits should remain unchanged"
    );
}
