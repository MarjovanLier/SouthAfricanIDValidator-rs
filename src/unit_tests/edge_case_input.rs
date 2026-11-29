//! Port of the PHP test `tests/Unit/EdgeCaseInputTest.php`: edge case inputs to
//! `luhn_id_validate`.

use crate::{Validity, luhn_id_validate};

/// A valid identity number that the tests wrap, split and alter.
const VALID_ID: &str = "8701105800085";

/// The PHP data provider `provideEdgeCaseInputs`: label, input and expected result.
fn provide_edge_case_inputs() -> Vec<(&'static str, String, Validity)> {
    vec![
        ("empty string", String::new(), Validity::Invalid),
        ("single space", " ".to_owned(), Validity::Invalid),
        ("multiple spaces", "     ".to_owned(), Validity::Invalid),
        ("tab character", "\t".to_owned(), Validity::Invalid),
        ("newline", "\n".to_owned(), Validity::Invalid),
        ("mixed whitespace", " \t\n\r ".to_owned(), Validity::Invalid),
        ("single digit", "1".to_owned(), Validity::Invalid),
        ("two digits", "12".to_owned(), Validity::Invalid),
        (
            "twelve digits",
            "123456789012".to_owned(),
            Validity::Invalid,
        ),
        (
            "fourteen digits",
            "12345678901234".to_owned(),
            Validity::Invalid,
        ),
        ("very long number", "1".repeat(100), Validity::Invalid),
        ("zero string", "0".to_owned(), Validity::Invalid),
        (
            "thirteen zeros",
            "0000000000000".to_owned(),
            Validity::Invalid,
        ),
        (
            "thirteen spaces",
            "             ".to_owned(),
            Validity::Invalid,
        ),
        (
            "special chars only",
            "!@#$%^&*()_+-=".to_owned(),
            Validity::Invalid,
        ),
        // Myanmar digits.
        (
            "unicode digits",
            "႑႒႓႔႕႖႗႘႙႐႑႒႓".to_owned(),
            Validity::Invalid,
        ),
        (
            "mixed unicode",
            "1234567890ñ23".to_owned(),
            Validity::Invalid,
        ),
        ("null character", "\0".to_owned(), Validity::Invalid),
        ("all null chars", "\0".repeat(13), Validity::Invalid),
    ]
}

/// Tests that edge case inputs are handled correctly.
#[test]
fn edge_case_inputs() {
    for (label, input, expected) in provide_edge_case_inputs() {
        // Debug formatting keeps whitespace and control bytes readable, as PHP's hex does.
        assert_eq!(
            luhn_id_validate(&input),
            expected,
            "{label}: edge case input should be handled: {input:?}"
        );
    }
}

/// Tests whitespace handling with valid IDs.
#[test]
fn whitespace_with_valid_id() {
    assert_eq!(
        luhn_id_validate(&format!("   {VALID_ID}")),
        Validity::Valid,
        "Valid ID with leading whitespace should be accepted after sanitisation"
    );
    assert_eq!(
        luhn_id_validate(&format!("{VALID_ID}   ")),
        Validity::Valid,
        "Valid ID with trailing whitespace should be accepted after sanitisation"
    );
    assert_eq!(
        luhn_id_validate(&format!("  {VALID_ID}  ")),
        Validity::Valid,
        "Valid ID with surrounding whitespace should be accepted after sanitisation"
    );
    assert_eq!(
        luhn_id_validate("8701 1058 0008 5"),
        Validity::Valid,
        "Valid ID with spaces should be accepted after sanitisation"
    );
}

/// Tests extremely long inputs.
#[test]
fn extremely_long_inputs() {
    let long_input = format!("{}{VALID_ID}{}", "9".repeat(1000), "0".repeat(1000));
    assert_eq!(
        luhn_id_validate(&long_input),
        Validity::Invalid,
        "Extremely long input should be invalid"
    );

    assert_eq!(
        luhn_id_validate(&format!("abc{VALID_ID}xyz")),
        Validity::Valid,
        "Valid ID within non-numeric characters should be extracted and validated"
    );
}

/// Tests inputs with only non-numeric characters.
#[test]
fn non_numeric_only() {
    let inputs = [
        "abcdefghijklm",
        "ABCDEFGHIJKLM",
        "!@#$%^&*()_+-",
        "Hello World!!",
        ".............",
        "-------------",
    ];

    for input in inputs {
        assert_eq!(
            luhn_id_validate(input),
            Validity::Invalid,
            "Non-numeric input should be invalid: {input}"
        );
    }
}

/// Tests boundary length cases.
#[test]
fn boundary_lengths() {
    for length in (0..=20).filter(|&length| length != 13) {
        assert_eq!(
            luhn_id_validate(&"1".repeat(length)),
            Validity::Invalid,
            "Length {length} should be invalid"
        );
    }
}

/// Tests mixed valid and invalid characters.
#[test]
fn mixed_characters() {
    for position in 0..13 {
        let mut mixed = VALID_ID.as_bytes().to_vec();
        mixed[position] = b'X';
        assert_eq!(
            crate::bytes::luhn_id_validate(&mixed),
            Validity::Invalid,
            "ID with letter at position {position} should be invalid"
        );
    }
}
