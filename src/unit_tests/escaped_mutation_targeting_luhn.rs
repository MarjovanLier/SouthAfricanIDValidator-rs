//! Port of the PHP test `tests/Unit/EscapedMutationTargetingLuhnTest.php`: kills the escaped
//! removal of the early return when `luhn_id_validate` finds an invalid date.

use crate::luhn::check_digit;
use crate::{Validity, luhn_id_validate};

/// IDs with invalid dates and an otherwise valid structure must be invalid.
#[test]
fn invalid_date_with_valid_checksum_structure() {
    let invalid_date_ids = [
        // Invalid date: 30 February 1999.
        "9902305000083",
        // Invalid date: 13th month.
        "9913015000087",
        // Invalid date: day 32.
        "9901325000086",
        // Invalid date: month 00.
        "9900015000089",
    ];

    for id in invalid_date_ids {
        assert_eq!(
            luhn_id_validate(id),
            Validity::Invalid,
            "ID {id} should return false due to invalid date, even if other validations would pass"
        );
    }
}

/// IDs built from invalid dates with a valid Luhn check digit appended must be invalid.
#[test]
fn early_return_on_date_failure_comprehensive() {
    let test_cases = [
        ("990001", "month 00"),
        ("991301", "month 13"),
        ("991401", "month 14"),
        ("990100", "day 00"),
        ("990132", "day 32"),
        ("990230", "Feb 30"),
        ("990431", "Apr 31"),
        ("000229", "1800-02-29 (non-leap year for 1800)"),
    ];

    for (date, description) in test_cases {
        // As in PHP: the date, then the sequence 5000, then the check digit.
        let base_id = format!("{date}5000");
        let full_id = format!("{base_id}{}", check_digit(&base_id));

        assert_eq!(
            luhn_id_validate(&full_id),
            Validity::Invalid,
            "ID {full_id} should return false due to invalid date ({description}), even though Luhn checksum is valid"
        );
    }
}
