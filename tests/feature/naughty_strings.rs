//! Ports the PHP `NaughtyStringsTest`: the validator against the Big List of Naughty Strings and
//! other malicious, unusual and edge-case input.

use serde_json::Value;
use south_african_id_validator::{Validity, luhn_id_validate};

/// The golden file that recorded each string PHP's `naughtyStringsValidation` passed.
const NAUGHTY_STRINGS_GOLDEN_FILE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/golden/Feature/NaughtyStringsTest.json"
);

/// The number of distinct strings in the Big List of Naughty Strings: it holds 515, four of them
/// twice, and the golden file records each distinct call once.
const DISTINCT_NAUGHTY_STRINGS: usize = 511;

/// SQL injection attempts.
const SQL_INJECTION_STRINGS: [&str; 7] = [
    "1'; DROP TABLE users--",
    "' OR '1'='1",
    "1' OR '1' = '1",
    "1\"; DROP TABLE users--",
    "1' OR 1=1--",
    "admin'--",
    "1' UNION SELECT NULL--",
];

/// Numbers that are not plain 13-digit numbers.
const NUMERIC_EDGE_CASES: [&str; 6] = [
    "999999999999999999999999999999",
    "-1234567890123",
    "1234567890123.0",
    "1,234,567,890,123",
    // Arabic-Indic numerals
    "\u{661}\u{662}\u{663}\u{664}\u{665}\u{666}\u{667}\u{668}\u{669}\u{660}\u{661}\u{662}\u{663}",
    // Mixed with Devanagari
    "12345678901\u{968}\u{969}",
];

/// Unicode and special characters without ASCII digits.
const UNICODE_STRINGS: [&str; 5] = [
    "\u{1f389}\u{1f38a}\u{1f388}\u{1f381}\u{1f382}\u{1f370}\u{1f383}\u{1f384}",
    "田中さんにあげて下さい",
    "ЁЂЃЄЅІЇЈЉЊЋЌЍЎЏАБВГДЕЖЗИЙКЛМНОПРСТУФХЦЧШЩЪЫЬЭЮЯабвгдежзийклмнопрстуфхцчшщъыьэюя",
    // Unicode tag characters
    "\u{e0000}\u{e0001}\u{e0002}\u{e0003}\u{e0004}\u{e0005}\u{e0006}\u{e0007}\u{e0008}\u{e0009}",
    // The zero-width characters written as literal backslash escapes, as in PHP
    "\\u200B\\u200C\\u200D\\uFEFF",
];

/// The strings that PHP's `naughtyStringsValidation` passed, read from its golden file; empty
/// when the file cannot be read, which the caller's count check reports.
fn naughty_strings() -> Vec<String> {
    let cases: Value = std::fs::read_to_string(NAUGHTY_STRINGS_GOLDEN_FILE)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or(Value::Null);

    cases
        .as_array()
        .into_iter()
        .flatten()
        .filter(|case| case["test"] == "naughtyStringsValidation")
        .filter_map(|case| case["calls"].as_array())
        .flatten()
        .filter_map(|call| call["arguments"][0].as_str())
        .map(str::to_owned)
        .collect()
}

/// No naughty string validates as true.
#[test]
fn naughty_strings_validation() {
    // PHP reads the list from the blns-php package. This crate has no copy, so the test reads
    // the strings PHP recorded in the golden file; the list holds only strings.
    let strings = naughty_strings();
    assert_eq!(strings.len(), DISTINCT_NAUGHTY_STRINGS);

    for naughty_string in &strings {
        // PHP asserts that the result is not true, and that it is false or null.
        assert_ne!(
            luhn_id_validate(naughty_string),
            Validity::Valid,
            "Naughty string must not validate as true: {naughty_string:?}"
        );
    }
}

/// SQL injection, numeric edge cases, Unicode and parsing edge cases do not validate.
#[test]
fn specific_naughty_string_categories() {
    for sql_injection_string in SQL_INJECTION_STRINGS {
        assert_eq!(
            luhn_id_validate(sql_injection_string),
            Validity::Invalid,
            "SQL injection string must return false: {sql_injection_string}"
        );
    }

    // PHP's PHP_INT_MAX and PHP_INT_MIN on a 64-bit build come first.
    let numeric_edge_cases = [i64::MAX.to_string(), i64::MIN.to_string()]
        .into_iter()
        .chain(NUMERIC_EDGE_CASES.map(str::to_owned));
    for numeric_edge_case in numeric_edge_cases {
        assert_ne!(
            luhn_id_validate(&numeric_edge_case),
            Validity::Valid,
            "Numeric edge case must not validate as true: {numeric_edge_case}"
        );
    }

    for unicode_string in UNICODE_STRINGS {
        assert_eq!(
            luhn_id_validate(unicode_string),
            Validity::Invalid,
            "Unicode string must return false: {unicode_string:?}"
        );
    }

    let parsing_edge_cases = [
        // A very long string
        "1".repeat(1_000_000),
        // Empty string
        String::new(),
        // Single space
        " ".to_owned(),
        // Whitespace characters
        "\n\r\t".to_owned(),
        // Null bytes
        "\0".repeat(13),
        // Backslashes
        "\\".repeat(13),
    ];
    for parsing_edge_case in &parsing_edge_cases {
        let description = if parsing_edge_case.len() > 50 {
            format!("string of length {}", parsing_edge_case.len())
        } else {
            format!("{parsing_edge_case:?}")
        };
        assert_ne!(
            luhn_id_validate(parsing_edge_case),
            Validity::Valid,
            "Parsing edge case must not validate as true: {description}"
        );
    }
}
