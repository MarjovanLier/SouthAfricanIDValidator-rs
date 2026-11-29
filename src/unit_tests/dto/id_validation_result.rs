//! Port of the PHP test `tests/Unit/DTO/IDValidationResultTest.php`: the `IdValidationResult`
//! value, its `invalid()` factory and its PHP array form.

use crate::{Citizenship, DateComponents, Gender, IdValidationResult, RaceIndicator};

/// The year, month and day of a date, in that order.
fn parts(date_components: &DateComponents) -> (&str, &str, &str) {
    (
        date_components.year(),
        date_components.month(),
        date_components.day(),
    )
}

/// The constructor keeps every field, and race indicator 8 is not legacy.
#[test]
fn constructor_with_valid_result() {
    let date_components = DateComponents::new("80", "01", "15");
    let result = IdValidationResult::new(
        true,
        Some(date_components.clone()),
        Some(Gender::Male),
        Some(Citizenship::SouthAfricanCitizen),
        Some(RaceIndicator::Unspecified),
    );

    assert!(result.valid());
    assert_eq!(result.date_components(), Some(&date_components));
    assert_eq!(result.gender(), Some(Gender::Male));
    assert_eq!(result.citizenship(), Some(Citizenship::SouthAfricanCitizen));
    assert!(!result.is_legacy());
    assert_eq!(result.race_indicator(), Some(RaceIndicator::Unspecified));
}

/// The invalid result is not valid, not legacy, and has every field `None`.
#[test]
fn invalid_factory() {
    let result = IdValidationResult::invalid();

    assert!(!result.valid());
    assert_eq!(result.date_components(), None);
    assert_eq!(result.gender(), None);
    assert_eq!(result.citizenship(), None);
    assert!(!result.is_legacy());
    assert_eq!(result.race_indicator(), None);
}

/// Every race indicator except 8 and 9 is legacy.
#[test]
fn is_legacy_follows_race_indicator() {
    for race_indicator in RaceIndicator::ALL {
        let result = IdValidationResult::new(true, None, None, None, Some(race_indicator));
        let is_modern = matches!(
            race_indicator,
            RaceIndicator::Unspecified | RaceIndicator::Unknown
        );

        assert_eq!(result.is_legacy(), !is_modern, "{race_indicator:?}");
    }
}

/// PHP's `toArray` values: the date parts and the enums as their backing strings.
#[test]
fn to_array() {
    let result = IdValidationResult::new(
        true,
        Some(DateComponents::new("80", "01", "15")),
        Some(Gender::Female),
        Some(Citizenship::PermanentResident),
        Some(RaceIndicator::White),
    );

    assert!(result.valid());
    assert_eq!(
        result.date_components().map(parts),
        Some(("80", "01", "15"))
    );
    assert_eq!(result.gender().map(Gender::value), Some("female"));
    assert_eq!(
        result.citizenship().map(Citizenship::value),
        Some("permanent_resident")
    );
    assert!(result.is_legacy());
    assert_eq!(
        result.race_indicator().map(RaceIndicator::value),
        Some("white")
    );
}

/// PHP's `toArray` values for an invalid result: `false` and `None`.
#[test]
fn to_array_with_nulls() {
    let result = IdValidationResult::invalid();

    assert!(!result.valid());
    assert_eq!(result.date_components().map(parts), None);
    assert_eq!(result.gender().map(Gender::value), None);
    assert_eq!(result.citizenship().map(Citizenship::value), None);
    assert!(!result.is_legacy());
    assert_eq!(result.race_indicator().map(RaceIndicator::value), None);
}

/// The values PHP's `offsetGet` gave existing callers.
#[test]
fn backwards_compatibility() {
    let result = IdValidationResult::new(
        true,
        Some(DateComponents::new("80", "01", "01")),
        Some(Gender::Male),
        Some(Citizenship::SouthAfricanCitizen),
        Some(RaceIndicator::Unspecified),
    );

    assert!(result.valid(), "ID should be valid");
    let date_parts = result
        .date_components()
        .expect("Date components should be an array");
    assert_eq!(date_parts.year(), "80", "Year should be 80");
    assert_eq!(
        result.gender().map(Gender::value),
        Some("male"),
        "Gender should be male"
    );
    assert_eq!(
        result.citizenship().map(Citizenship::value),
        Some("south_african_citizen"),
        "Should be SA citizen"
    );
    assert!(!result.is_legacy(), "Should not be legacy format");
}
