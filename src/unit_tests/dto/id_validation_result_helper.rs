//! Port of the PHP test `tests/Unit/DTO/IDValidationResultHelperTest.php`: the citizenship and
//! gender helpers of `IdValidationResult`.

use crate::{Citizenship, DateComponents, Gender, IdValidationResult, RaceIndicator};

/// A result for 15 January 1980 with the given validity, gender and citizenship, and race
/// indicator 8.
fn result_with(valid: bool, gender: Gender, citizenship: Citizenship) -> IdValidationResult {
    IdValidationResult::new(
        valid,
        Some(DateComponents::new("80", "01", "15")),
        Some(gender),
        Some(citizenship),
        Some(RaceIndicator::Unspecified),
    )
}

/// Only a valid citizen result is a South African citizen.
#[test]
fn is_south_african_citizen() {
    assert!(
        result_with(true, Gender::Male, Citizenship::SouthAfricanCitizen)
            .is_south_african_citizen()
    );
    assert!(
        !result_with(true, Gender::Male, Citizenship::PermanentResident).is_south_african_citizen()
    );
    assert!(!IdValidationResult::invalid().is_south_african_citizen());
}

/// Only a valid male result is male.
#[test]
fn is_male() {
    assert!(result_with(true, Gender::Male, Citizenship::SouthAfricanCitizen).is_male());
    assert!(!result_with(true, Gender::Female, Citizenship::SouthAfricanCitizen).is_male());
    assert!(!IdValidationResult::invalid().is_male());
}

/// Only a valid female result is female.
#[test]
fn is_female() {
    assert!(result_with(true, Gender::Female, Citizenship::SouthAfricanCitizen).is_female());
    assert!(!result_with(true, Gender::Male, Citizenship::SouthAfricanCitizen).is_female());
    assert!(!IdValidationResult::invalid().is_female());
}

/// A refugee is not a South African citizen.
#[test]
fn is_south_african_citizen_with_refugee() {
    assert!(!result_with(true, Gender::Male, Citizenship::Refugee).is_south_african_citizen());
}

/// The gender helpers are false for an invalid result, whatever its gender.
#[test]
fn gender_helpers_require_valid_true() {
    let invalid_male = result_with(false, Gender::Male, Citizenship::SouthAfricanCitizen);
    assert!(!invalid_male.is_male());
    assert!(!invalid_male.is_female());

    let invalid_female = result_with(false, Gender::Female, Citizenship::SouthAfricanCitizen);
    assert!(!invalid_female.is_female());
    assert!(!invalid_female.is_male());
}

/// The citizen helper is false for an invalid result, whatever its citizenship.
#[test]
fn is_south_african_citizen_requires_valid_true() {
    assert!(
        !result_with(false, Gender::Male, Citizenship::SouthAfricanCitizen)
            .is_south_african_citizen()
    );
}
