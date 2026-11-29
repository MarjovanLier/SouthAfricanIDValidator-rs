//! Port of the PHP test `tests/Unit/Enum/CitizenshipTest.php`: the `Citizenship` enum.

use crate::Citizenship;

/// Tests that the enum has the correct values.
#[test]
fn enum_values() {
    assert_eq!(
        Citizenship::SouthAfricanCitizen.value(),
        "south_african_citizen"
    );
    assert_eq!(Citizenship::PermanentResident.value(), "permanent_resident");
    assert_eq!(Citizenship::Refugee.value(), "refugee");
}

/// Tests `from_digit` with valid digits.
#[test]
fn from_digit_valid() {
    assert_eq!(
        Citizenship::from_digit("0"),
        Some(Citizenship::SouthAfricanCitizen)
    );
    assert_eq!(
        Citizenship::from_digit("1"),
        Some(Citizenship::PermanentResident)
    );
    assert_eq!(Citizenship::from_digit("2"), Some(Citizenship::Refugee));
}

/// Tests `from_digit` with invalid digits returns `None`.
#[test]
fn from_digit_invalid() {
    for digit in ["3", "4", "5", "6", "7", "8", "9"] {
        assert_eq!(Citizenship::from_digit(digit), None, "{digit}");
    }
}

/// Tests `from_digit` with non-digit characters.
#[test]
fn from_digit_non_digit() {
    for digit in ["a", "", "00", "-1"] {
        assert_eq!(Citizenship::from_digit(digit), None, "{digit:?}");
    }
}
