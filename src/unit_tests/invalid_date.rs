//! Port of the PHP test `tests/Unit/InvalidDateTest.php`: invalid date combinations in
//! identity numbers.

use crate::{Validity, luhn_id_validate};

/// The PHP data provider `provideInvalidDateNumbers`: label and ID number.
const INVALID_DATE_NUMBERS: [(&str, &str); 14] = [
    // Invalid months.
    ("month 00", "8700015800085"),
    ("month 13", "8713015800085"),
    ("month 20", "8720015800085"),
    ("month 99", "8799015800085"),
    // Invalid days.
    ("day 00", "8701005800085"),
    ("day 32", "8701325800085"),
    ("day 40", "8701405800085"),
    ("day 99", "8701995800085"),
    // Invalid month and day combinations.
    ("April 31", "8704315800085"),
    ("June 31", "8706315800085"),
    ("September 31", "8709315800085"),
    ("November 31", "8711315800085"),
    ("February 30", "8702305800085"),
    ("February 31", "8702315800085"),
];

/// Tests that invalid date combinations are rejected.
#[test]
fn invalid_dates() {
    for (label, id_number) in INVALID_DATE_NUMBERS {
        assert_eq!(
            luhn_id_validate(id_number),
            Validity::Invalid,
            "{label}: Invalid date should be rejected: {id_number}"
        );
    }
}

/// Tests edge cases for valid dates.
#[test]
fn valid_date_edge_cases() {
    let valid_dates = [
        // 10 January.
        "8701105800085",
        // 29 February (leap year check).
        "3202295029085",
        // 1 June.
        "4806010046080",
        // 1 June.
        "3206015052087",
        // 1 September.
        "0809015019080",
    ];

    for valid_date in valid_dates {
        assert_eq!(
            luhn_id_validate(valid_date),
            Validity::Valid,
            "Valid date should be accepted: {valid_date}"
        );
    }
}

/// Tests an all-zero date.
#[test]
fn all_zero_date() {
    assert_eq!(
        luhn_id_validate("0000005800085"),
        Validity::Invalid,
        "All zero date should be invalid"
    );
}

/// Tests boundary month values.
#[test]
fn boundary_months() {
    let base_id = "8701105800085";

    assert_eq!(
        luhn_id_validate(base_id),
        Validity::Valid,
        "January (01) should be valid"
    );

    let invalid_month13 = base_id.replace("8701", "8713");
    assert_eq!(
        luhn_id_validate(&invalid_month13),
        Validity::Invalid,
        "Month 13 should be invalid"
    );
}

/// Tests specific invalid date patterns.
#[test]
fn specific_invalid_patterns() {
    let patterns = [
        // Invalid month 13.
        "9913315800085",
        // Invalid day 32.
        "8732105800085",
        // Invalid month 00.
        "8700105800085",
        // Invalid day 00.
        "8701005800085",
    ];

    for pattern in patterns {
        assert_ne!(
            luhn_id_validate(pattern),
            Validity::Valid,
            "Invalid date pattern should not be valid: {pattern}"
        );
    }
}
