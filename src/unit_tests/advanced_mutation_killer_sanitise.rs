//! Port of the PHP test `tests/Unit/AdvancedMutationKillerSanitiseTest.php`: the sanitiser's
//! all-digit fast path returns its input unchanged.

use crate::sanitise;

/// Digit strings that the fast path returns unchanged.
const CONSISTENCY_CASES: &[&str] = &[
    "0",
    "123456789",
    "0000000000000",
    "1234567890123",
    "999999999999999999999999999999",
];

/// Boundary inputs, with PHP's description of each.
const EDGE_CASES: &[(&str, &str)] = &[
    ("", "empty string (should NOT use optimization)"),
    ("0", "single zero (should use optimization)"),
];

/// Large, normal and boundary digit strings come back unchanged.
#[test]
fn line168_mutation_via_optimisation_bypass() {
    // PHP also asserted each large call took under 50 ms; that clock check is left out, as
    // the port has no clock-dependent assertions.
    for performance_case in ["1234567890".repeat(1000), "9876543210".repeat(2000)] {
        assert_eq!(
            sanitise(&performance_case),
            performance_case,
            "Large digit string must be returned unchanged"
        );
    }

    for &case in CONSISTENCY_CASES {
        assert_eq!(
            sanitise(case),
            case,
            "Digit string '{case}' should be returned unchanged"
        );
        assert!(
            case.bytes().all(|byte| byte.is_ascii_digit()),
            "Test case must be all digits to test optimization"
        );
    }

    for &(input, description) in EDGE_CASES {
        assert_eq!(
            sanitise(input),
            input,
            "Edge case: {description} - result must be unchanged"
        );
    }
}
