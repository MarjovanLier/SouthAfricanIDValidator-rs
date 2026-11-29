//! Port of the PHP test class `tests/Unit/LuhnIDValidateDateTest.php`: `luhn_id_validate`
//! rejects numbers with an invalid date before it checks the checksum.

use crate::{Validity, luhn_id_validate};

/// An invalid date gives `Invalid` without the checksum deciding the result.
#[test]
fn invalid_date_causes_early_return_false() {
    // An invalid date (30 February) with a structure that might pass Luhn if the date check
    // were bypassed.
    let invalid_date_id = "8702305800085";
    assert_eq!(luhn_id_validate(invalid_date_id), Validity::Invalid);

    // One digit removed from the date (12 characters), so the length check rejects it first.
    let shortened_date_id = "870115800085";
    assert_eq!(luhn_id_validate(shortened_date_id), Validity::Invalid);
}

/// The date check in `luhn_id_validate` cannot be bypassed.
#[test]
fn date_validation_in_luhn_validate() {
    // Date 999999 (invalid), gender 5, citizenship 0, race 0, and a checksum that would pass
    // if the date check were bypassed.
    let invalid_date_id = "9999995000080";
    assert_eq!(luhn_id_validate(invalid_date_id), Validity::Invalid);
}

/// Invalid dates with Luhn-valid checksums still give `Invalid`.
#[test]
fn mutation_line106_date_validation_early_return() {
    // 30 February 1987 with a Luhn-valid checksum.
    let invalid_date1 = "8702305800083";
    assert_eq!(
        luhn_id_validate(invalid_date1),
        Validity::Invalid,
        "Invalid date Feb 30th must cause early return false, not proceed to Luhn validation",
    );

    // Month 13 with a Luhn-valid structure.
    let invalid_date2 = "8713015800080";
    assert_eq!(
        luhn_id_validate(invalid_date2),
        Validity::Invalid,
        "Invalid month 13 must cause early return false, not proceed to Luhn validation",
    );

    // Day 32 of January.
    let invalid_date3 = "8701325800084";
    assert_eq!(
        luhn_id_validate(invalid_date3),
        Validity::Invalid,
        "Invalid day 32 must cause early return false",
    );

    // 29 February 1987, which is not a leap year.
    let invalid_leap_date = "8702295800081";
    assert_eq!(
        luhn_id_validate(invalid_leap_date),
        Validity::Invalid,
        "Feb 29 in non-leap year must cause early return false",
    );

    // Valid dates still pass.
    assert_eq!(
        luhn_id_validate("8701105800085"),
        Validity::Valid,
        "Valid dates should still pass normally",
    );
}

/// Numbers with a valid citizenship digit and an invalid date give `Invalid`.
#[test]
fn invalid_date_valid_citizenship_sequence() {
    // Each has 13 digits, a valid citizenship digit, an invalid date and a checksum that may
    // be valid.
    let test_cases = [
        "9999990000089", // Invalid date 999999, citizenship 0
        "9999991000086", // Invalid date 999999, citizenship 1
        "9999992000083", // Invalid date 999999, citizenship 2
        "8713000000082", // Invalid month 13, citizenship 0
        "8700000000084", // Invalid day 00, citizenship 0
    ];

    for test_case in test_cases {
        assert_eq!(
            luhn_id_validate(test_case),
            Validity::Invalid,
            "ID '{test_case}' with invalid date must return false despite valid citizenship",
        );
    }
}
