//! Ports the PHP `NaughtyStringsEmbeddedIdTest`: a valid identity number surrounded or broken up
//! by naughty characters.

use south_african_id_validator::{Validity, luhn_id_validate};

/// The valid number that each case embeds.
const VALID_ID: &str = "8701105800085";

/// Each input with the expected result: non-digit characters around or inside the number are
/// removed, and extra digits make it invalid.
#[test]
fn valid_ids_with_naughty_characters() {
    // PHP's PHP_INT_MAX on a 64-bit build.
    let php_int_max = i64::MAX.to_string();

    // Non-digit prefixes are removed, so the number validates.
    let non_numeric_prefixes = [
        format!("'; DROP TABLE--{VALID_ID}"),
        format!("\0\0\0{VALID_ID}"),
        format!("\u{1f389}\u{1f38a}\u{1f388}{VALID_ID}"),
    ];
    for non_numeric_prefix in &non_numeric_prefixes {
        assert_eq!(
            luhn_id_validate(non_numeric_prefix),
            Validity::Valid,
            "Valid ID with non-numeric prefix should sanitise and validate as true: {non_numeric_prefix:?}"
        );
    }

    // Digit prefixes make the number too long.
    let numeric_prefix_tests = [
        format!("123{VALID_ID}"),
        format!("999{VALID_ID}"),
        format!("{php_int_max}{VALID_ID}"),
    ];
    for numeric_prefix_test in &numeric_prefix_tests {
        assert_eq!(
            luhn_id_validate(numeric_prefix_test),
            Validity::Invalid,
            "Valid ID with numeric prefix must return false due to length: {numeric_prefix_test}"
        );
    }

    // Non-digit suffixes are removed, so the number validates.
    let non_numeric_suffixes = [
        format!("{VALID_ID}'; DROP TABLE--"),
        format!("{VALID_ID}\0\0\0"),
        format!("{VALID_ID}\u{1f389}\u{1f38a}\u{1f388}"),
    ];
    for non_numeric_suffix in &non_numeric_suffixes {
        assert_eq!(
            luhn_id_validate(non_numeric_suffix),
            Validity::Valid,
            "Valid ID with non-numeric suffix should sanitise and validate as true: {non_numeric_suffix:?}"
        );
    }

    // Digit suffixes make the number too long.
    let numeric_suffix_tests = [
        format!("{VALID_ID}123"),
        format!("{VALID_ID}999"),
        format!("{VALID_ID}{php_int_max}"),
    ];
    for numeric_suffix_test in &numeric_suffix_tests {
        assert_eq!(
            luhn_id_validate(numeric_suffix_test),
            Validity::Invalid,
            "Valid ID with numeric suffix must return false due to length: {numeric_suffix_test}"
        );
    }

    // Non-digit characters inside the number are removed, so it validates. PHP_EOL is "\n".
    let interspersed_tests = [
        "8701\u{0}105800085",
        "8701'105800085",
        "8701\u{1f389}105800085",
        "8701\n105800085",
    ];
    for interspersed_id in interspersed_tests {
        assert_eq!(
            luhn_id_validate(interspersed_id),
            Validity::Valid,
            "Valid ID with non-numeric characters interspersed should sanitise and validate: {interspersed_id:?}"
        );
    }

    let numeric_interspersed = [
        // An extra digit makes it 14 digits
        "87011905800085",
        // Extra digits make it 15 digits
        "870199105800085",
        // An extra digit in the date corrupts the checksum
        "87001105800085",
    ];
    for interspersed_id in numeric_interspersed {
        assert_eq!(
            luhn_id_validate(interspersed_id),
            Validity::Invalid,
            "Valid ID with numeric characters interspersed must return false: {interspersed_id}"
        );
    }
}
