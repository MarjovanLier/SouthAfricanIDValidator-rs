//! Port of the PHP test `tests/Unit/EdgeCaseCoverageTest.php`: sanitising and validating
//! unusual inputs.

use crate::{Validity, luhn_id_validate, sanitise};

/// Sanitiser inputs, the expected digits and PHP's message.
const SANITISE_CASES: &[(&str, &str, &str)] = &[
    ("123abc456", "123456", "Expected non-digits to be removed"),
    ("", "", "Expected empty string to remain empty"),
    (
        "abcdef",
        "",
        "Expected string with no digits to return empty string",
    ),
    (
        "1234567890",
        "1234567890",
        "Expected all-digit string to be returned unchanged",
    ),
    (
        "!@#$%^&*()123",
        "123",
        "Expected special characters to be removed",
    ),
    (
        "123\u{3B1}\u{3B2}\u{3B3}456",
        "123456",
        "Expected unicode characters to be removed",
    ),
    // PHP's "\0456" is the octal escape \045 ('%') followed by '6'.
    (
        "123\x256",
        "1236",
        "Expected non-digit characters to be removed including null byte effects",
    ),
];

/// Inputs that never form 13 digits.
const INVALID_INPUTS: &[&str] = &[
    "abcdefghijklm",
    "!@#$%^&*()_+-=",
    "a1b2c3d4e5f6g",
    "\u{3B1}\u{3B2}\u{3B3}\u{3B4}\u{3B5}\u{3B6}\u{3B7}\u{3B8}\u{3B9}\u{3BA}\u{3BB}\u{3BC}",
    "             ",
    "\t\n\r\t\n\r\t\n\r\t\n\r",
];

/// Sanitising keeps only the ASCII digits, for short, empty, Unicode and long inputs.
#[test]
fn sanitise_number_with_edge_cases() {
    for &(input, expected, message) in SANITISE_CASES {
        assert_eq!(sanitise(input), expected, "{message}");
    }

    assert_eq!(
        sanitise(&"a1b2c3".repeat(1000)),
        "123".repeat(1000),
        "Expected long string to be processed correctly"
    );
}

/// Inputs without 13 digits fail validation.
#[test]
fn uncovered_validator_paths() {
    for &input in INVALID_INPUTS {
        assert_eq!(
            luhn_id_validate(input),
            Validity::Invalid,
            "Expected validation to fail for input: {input}"
        );
    }
}
