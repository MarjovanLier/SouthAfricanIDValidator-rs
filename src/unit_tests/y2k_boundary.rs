//! Port of the PHP test class `tests/Unit/Y2KBoundaryTest.php`: Y2K boundary cases and the
//! century of a two-digit year.

use crate::{Validity, luhn_id_validate};

/// Year 00 gives `Valid` or `Invalid`, never `InvalidCitizenship`.
#[test]
fn year00_interpretation() {
    // Modified from the valid ID 0809015019080.
    let year00 = "0001015019080";
    let result = luhn_id_validate(year00);
    // PHP's assertIsBool: true or false, not null.
    assert_ne!(
        result,
        Validity::InvalidCitizenship,
        "Year 00 should be handled by the library"
    );
}

/// Valid numbers pass whatever century their year falls in.
#[test]
fn century_boundaries_with_valid_ids() {
    let valid_ids = [
        "8701105800085", // 1987
        "3202295029085", // 1932 or 2032?
        "4806010046080", // 1948 or 2048?
        "3206015052087", // 1932 or 2032?
        "0809015019080", // 2008
    ];

    for valid_id in valid_ids {
        let year = valid_id.get(..2).unwrap();
        let result = luhn_id_validate(valid_id);
        assert_eq!(
            result,
            Validity::Valid,
            "Valid ID should be accepted regardless of century interpretation: {valid_id} (year {year})",
        );
    }
}

/// Numbers across the year range are valid.
#[test]
fn ambiguous_year_range() {
    // Keyed by the number as in PHP.
    let test_cases = [
        ("0809015019080", "Year 08 - likely 2008"),
        ("3202295029085", "Year 32 - likely 1932"),
        ("4806010046080", "Year 48 - likely 1948"),
        ("8701105800085", "Year 87 - likely 1987"),
    ];

    for (id, description) in test_cases {
        let result = luhn_id_validate(id);
        assert_eq!(
            result,
            Validity::Valid,
            "{description} should be valid: {id}"
        );
    }
}

/// 29 February in year 32 is valid (1932 was a leap year).
#[test]
fn date_validation_across_centuries() {
    let feb29 = "3202295029085";
    assert_eq!(
        luhn_id_validate(feb29),
        Validity::Valid,
        "February 29 in ambiguous year should be validated correctly",
    );
}

/// A number from 2008 is valid.
#[test]
fn y2_k_transition_period() {
    let year08 = "0809015019080";
    assert_eq!(
        luhn_id_validate(year08),
        Validity::Valid,
        "Year 08 (2008) should be valid"
    );
}

/// Years 99 and 00 give `Valid` or `Invalid`, never `InvalidCitizenship`.
#[test]
fn extreme_year_values() {
    let base_id = "8701105800085";
    let rest = base_id.get(2..).unwrap();

    // Year 99: 1899, 1999 or 2099.
    let year99 = format!("99{rest}");
    let result99 = luhn_id_validate(&year99);
    assert_ne!(
        result99,
        Validity::InvalidCitizenship,
        "Year 99 should be handled"
    );

    // Year 00: 1900, 2000 or 2100.
    let year00 = format!("00{rest}");
    let result00 = luhn_id_validate(&year00);
    assert_ne!(
        result00,
        Validity::InvalidCitizenship,
        "Year 00 should be handled"
    );
}
