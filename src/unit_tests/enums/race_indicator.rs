//! Port of the PHP test `tests/Unit/Enum/RaceIndicatorTest.php`: the `RaceIndicator` enum.

use crate::RaceIndicator;

/// Tests that all enum cases have the correct values.
#[test]
fn enum_values() {
    let expected = [
        (RaceIndicator::White, "white"),
        (RaceIndicator::CapeColoured, "cape_coloured"),
        (RaceIndicator::Malay, "malay"),
        (RaceIndicator::Griqua, "griqua"),
        (RaceIndicator::Chinese, "chinese"),
        (RaceIndicator::Indian, "indian"),
        (RaceIndicator::OtherAsian, "other_asian"),
        (RaceIndicator::OtherColoured, "other_coloured"),
        (RaceIndicator::Unspecified, "unspecified"),
        (RaceIndicator::Unknown, "unknown"),
    ];

    for (indicator, value) in expected {
        assert_eq!(indicator.value(), value, "{indicator:?}");
    }
}

/// Tests `from_digit` for all valid legacy apartheid-era digits (0-7).
#[test]
fn from_digit_legacy() {
    let expected = [
        ("0", RaceIndicator::White),
        ("1", RaceIndicator::CapeColoured),
        ("2", RaceIndicator::Malay),
        ("3", RaceIndicator::Griqua),
        ("4", RaceIndicator::Chinese),
        ("5", RaceIndicator::Indian),
        ("6", RaceIndicator::OtherAsian),
        ("7", RaceIndicator::OtherColoured),
    ];

    for (digit, indicator) in expected {
        assert_eq!(RaceIndicator::from_digit(digit), Some(indicator), "{digit}");
    }
}

/// Tests `from_digit` for modern digits (8-9).
#[test]
fn from_digit_modern() {
    assert_eq!(
        RaceIndicator::from_digit("8"),
        Some(RaceIndicator::Unspecified)
    );
    assert_eq!(RaceIndicator::from_digit("9"), Some(RaceIndicator::Unknown));
}

/// Tests `from_digit` with invalid characters returns `None`.
#[test]
fn from_digit_invalid() {
    for digit in ["a", "", "10", "-1"] {
        assert_eq!(RaceIndicator::from_digit(digit), None, "{digit:?}");
    }
}

/// Tests the description method for all cases.
#[test]
fn description() {
    let expected = [
        (RaceIndicator::White, "White"),
        (RaceIndicator::CapeColoured, "Cape Coloured"),
        (RaceIndicator::Malay, "Malay"),
        (RaceIndicator::Griqua, "Griqua"),
        (RaceIndicator::Chinese, "Chinese"),
        (RaceIndicator::Indian, "Indian"),
        (RaceIndicator::OtherAsian, "Other Asian"),
        (RaceIndicator::OtherColoured, "Other Coloured"),
        (RaceIndicator::Unspecified, "Unspecified (post-1994)"),
        (RaceIndicator::Unknown, "Unknown/Not documented"),
    ];

    for (indicator, description) in expected {
        assert_eq!(indicator.description(), description, "{indicator:?}");
    }
}

/// Tests `is_legacy` for legacy indicators (0-7).
#[test]
fn is_legacy_true() {
    for indicator in [
        RaceIndicator::White,
        RaceIndicator::CapeColoured,
        RaceIndicator::Malay,
        RaceIndicator::Griqua,
        RaceIndicator::Chinese,
        RaceIndicator::Indian,
        RaceIndicator::OtherAsian,
        RaceIndicator::OtherColoured,
    ] {
        assert!(indicator.is_legacy(), "{indicator:?}");
    }
}

/// Tests `is_legacy` for modern indicators (8-9).
#[test]
fn is_legacy_false() {
    assert!(!RaceIndicator::Unspecified.is_legacy());
    assert!(!RaceIndicator::Unknown.is_legacy());
}
