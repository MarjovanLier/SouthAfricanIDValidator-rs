//! Port of the PHP test class `tests/Unit/MoreCitizenshipTest.php`: additional tests for the
//! citizenship digit.

use crate::{Validity, luhn_id_validate};

/// PHP `provideInvalidCitizenshipNumbers`: numbers with an invalid citizenship value, keyed as
/// in PHP.
const INVALID_CITIZENSHIP_NUMBERS: &[(&str, &str)] = &[
    ("citizenship 3", "8701105003085"),
    ("citizenship 4", "8701105004085"),
    ("citizenship 5", "8701105005085"),
    ("citizenship 6", "8701105006085"),
    ("citizenship 7", "8701105007085"),
    ("citizenship 8", "8701105008085"),
    ("citizenship 9", "8701105009085"),
    ("citizenship A", "870110500A085"),
    ("citizenship X", "870110500X085"),
    ("citizenship space", "870110500 085"),
    ("citizenship -", "870110500-085"),
];

/// No invalid citizenship value gives `Valid`; the citizenship 8 number is not `Invalid`.
#[test]
fn invalid_citizenship_handling() {
    for &(label, id_number) in INVALID_CITIZENSHIP_NUMBERS {
        let result = luhn_id_validate(id_number);

        // PHP singles out this number, whose result is not false.
        if id_number == "8701105008085" {
            assert_ne!(
                result,
                Validity::Invalid,
                "{label}: ID with citizenship 8 has valid checksum: {id_number}",
            );
            continue;
        }

        assert_ne!(
            result,
            Validity::Valid,
            "{label}: Invalid ID should not return true: {id_number}",
        );
    }
}

/// Real numbers with citizenship digit 0 are accepted.
#[test]
fn valid_citizenship_values() {
    // Position 11 is 0 (citizen) in both.
    let citizen = "8701105800085";
    let permanent = "4806010046080";

    assert_eq!(
        luhn_id_validate(citizen),
        Validity::Valid,
        "Valid citizen ID should be accepted",
    );
    assert_eq!(
        luhn_id_validate(permanent),
        Validity::Valid,
        "Valid ID with citizenship 0 should be accepted",
    );
}

/// Numbers too short to have a citizenship digit are invalid.
#[test]
fn citizenship_boundary_positions() {
    // Too short for the citizenship position to exist.
    let short_id = "870110580";
    assert_eq!(
        luhn_id_validate(short_id),
        Validity::Invalid,
        "ID too short to have citizenship digit should be invalid",
    );

    // Exactly 10 digits, so no citizenship digit.
    let ten_digits = "8701105800";
    assert_eq!(
        luhn_id_validate(ten_digits),
        Validity::Invalid,
        "ID with 10 digits should be invalid",
    );
}

/// A valid number with citizenship 0 is accepted with spaces or dashes.
#[test]
fn citizenship_with_formatted_input() {
    let formatted = "8701 1058 0008 5";
    assert_eq!(
        luhn_id_validate(formatted),
        Validity::Valid,
        "Valid ID with spaces should be accepted after sanitization",
    );

    let dashed = "8701-10-5800-08-5";
    assert_eq!(
        luhn_id_validate(dashed),
        Validity::Valid,
        "Valid ID with dashes should be accepted after sanitization",
    );
}
