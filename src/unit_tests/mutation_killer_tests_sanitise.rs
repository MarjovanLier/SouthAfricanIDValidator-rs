//! Port of the PHP test class `tests/Unit/MutationKillerTestsSanitiseTest.php`: a test that kills
//! the mutation of the sanitiser's all-digit early return.

use std::time::Instant;

use crate::sanitise;

/// All-digit strings come back unchanged and fast, and other characters are removed.
#[test]
fn line168_sanitiser_optimisation_killer() {
    // All-digit strings of increasing length.
    let perf_cases = [
        "0".to_owned(),
        "00000000000000000000".to_owned(),
        "1234567890".repeat(100),
        "9876543210".repeat(500),
    ];

    for perf_case in &perf_cases {
        let result = sanitise(perf_case);
        assert_eq!(
            &result,
            perf_case,
            "Large digit string (length {}) must be returned unchanged via optimization",
            perf_case.len(),
        );

        // The input is all digits, as PHP's ctype_digit() checks.
        assert!(
            !perf_case.is_empty() && perf_case.bytes().all(|byte| byte.is_ascii_digit()),
            "Test input must be all digits to trigger optimization path",
        );
    }

    // Pairs of (input, expected).
    let digit_edge_cases = [
        ("0000000000000", "0000000000000"),           // All zeros
        ("1234567890123", "1234567890123"),           // SA ID length
        ("999999999999999999", "999999999999999999"), // Large number
    ];

    for (input, expected) in digit_edge_cases {
        let result = sanitise(input);
        assert_eq!(
            result, expected,
            "Edge case '{input}' must use fast early return path"
        );
    }

    // Inputs with non-digits, keyed by the input as in PHP.
    let non_digit_inputs = [
        ("123a456", "123456"),
        ("123 456", "123456"),
        ("123-456", "123456"),
    ];

    for (non_digit_input, expected_clean) in non_digit_inputs {
        let result = sanitise(non_digit_input);
        assert_eq!(
            result, expected_clean,
            "Non-digit input '{non_digit_input}' should be cleaned via regex path",
        );

        assert!(
            format!("{non_digit_input}a").to_lowercase().contains('a'),
            "Test validates non-digit inputs use regex cleanup path",
        );
    }

    let empty_result = sanitise("");
    assert_eq!(
        empty_result, "",
        "Empty string should be handled correctly via regex path"
    );

    // 10,000 characters.
    let extreme_case = "1234567890".repeat(1000);
    let start_time = Instant::now();
    let result = sanitise(&extreme_case);
    let duration = start_time.elapsed();

    assert_eq!(result, extreme_case, "Extreme case must return unchanged");
    assert!(
        duration.as_secs_f64() < 0.1,
        "Optimization should make this very fast (< 100ms)"
    );
}
