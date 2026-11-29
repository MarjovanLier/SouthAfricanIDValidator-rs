//! Ports the PHP `ConsistencyValidationTest`: `extract_info` agrees with the separate extraction
//! functions.
//!
//! A bug in one extraction path could go undetected if only one function were tested, so these
//! tests check that every public function agrees on the same input.

use south_african_id_validator::{
    Citizenship, Gender, IdValidationResult, ModernIndicator, RaceIndicator, Validity,
    batch_validate, convert_legacy_to_modern, extract_citizenship, extract_date_components,
    extract_gender, extract_info, is_legacy_id, luhn_id_validate, would_be_duplicates,
};

/// `extract_info` agrees with the separate functions for a modern male South African citizen.
#[test]
fn modern_male_citizen_consistency() {
    // Date of birth 87-01-10, sequence 5800 (male), citizenship 0 (citizen), race 8 (modern)
    let id_number = "8701105800085";

    let id_validation_result = extract_info(id_number);
    let date_components = extract_date_components(id_number);
    let gender = extract_gender(id_number);
    let citizenship = extract_citizenship(id_number);
    let is_legacy = is_legacy_id(id_number);

    assert!(
        id_validation_result.valid(),
        "extractInfo should mark this ID as valid"
    );
    assert_eq!(
        luhn_id_validate(id_number),
        Validity::Valid,
        "luhnIDValidate should agree with extractInfo"
    );

    let result_gender = id_validation_result
        .gender()
        .expect("Valid ID must have gender");
    assert_eq!(
        gender.map(Gender::value),
        Some(result_gender.value()),
        "extractInfo().gender must match extractGender()"
    );
    assert!(
        id_validation_result.is_male(),
        "isMale() must be true for male sequence"
    );
    assert!(
        !id_validation_result.is_female(),
        "isFemale() must be false for male sequence"
    );

    let result_citizenship = id_validation_result
        .citizenship()
        .expect("Valid ID must have citizenship");
    assert_eq!(
        citizenship.map(Citizenship::value),
        Some(result_citizenship.value()),
        "extractInfo().citizenship must match extractCitizenship()"
    );
    assert!(
        id_validation_result.is_south_african_citizen(),
        "isSouthAfricanCitizen() must be true for citizenship digit 0"
    );

    assert!(
        date_components.is_some(),
        "extractDateComponents should return data"
    );
    let result_date = id_validation_result
        .date_components()
        .expect("extractInfo should include date components");
    assert_eq!(
        date_components.as_ref(),
        Some(result_date),
        "extractInfo().dateComponents must match extractDateComponents()"
    );

    assert_eq!(
        is_legacy,
        id_validation_result.is_legacy(),
        "extractInfo().isLegacy must match isLegacyID()"
    );
    assert!(!is_legacy, "Race indicator 8 is modern, not legacy");
}

/// `extract_info` agrees with the separate functions for a legacy female permanent resident.
#[test]
fn legacy_female_permanent_resident_consistency() {
    // Date of birth 50-01-01, sequence 0001 (female), citizenship 1 (permanent resident), race 0
    // (legacy White)
    let id_number = "5001010001108";

    let id_validation_result = extract_info(id_number);
    let gender = extract_gender(id_number);
    let citizenship = extract_citizenship(id_number);
    let is_legacy = is_legacy_id(id_number);

    assert!(id_validation_result.valid(), "ID must be valid");
    let result_gender = id_validation_result
        .gender()
        .expect("Valid ID must have gender");
    assert_eq!(gender.map(Gender::value), Some(result_gender.value()));
    assert!(
        id_validation_result.is_female(),
        "Sequence < 5000 must be female"
    );
    let result_citizenship = id_validation_result
        .citizenship()
        .expect("Valid ID must have citizenship");
    assert_eq!(
        citizenship.map(Citizenship::value),
        Some(result_citizenship.value())
    );
    assert_eq!(
        citizenship.map(Citizenship::value),
        Some("permanent_resident")
    );
    assert!(
        !id_validation_result.is_south_african_citizen(),
        "Permanent resident is not SA citizen"
    );
    assert_eq!(is_legacy, id_validation_result.is_legacy());
    assert!(is_legacy, "Race indicator 0 is legacy");
}

/// `extract_info` agrees with `extract_citizenship` for a refugee.
#[test]
fn refugee_consistency() {
    // Date of birth 80-01-01, sequence 5002 (male), citizenship 2 (refugee), race 8 (modern)
    let id_number = "8001015002280";

    let id_validation_result = extract_info(id_number);
    let citizenship = extract_citizenship(id_number);

    assert!(id_validation_result.valid(), "ID must be valid");
    let result_citizenship = id_validation_result
        .citizenship()
        .expect("Valid ID must have citizenship");
    assert_eq!(
        citizenship.map(Citizenship::value),
        Some(result_citizenship.value())
    );
    assert_eq!(citizenship.map(Citizenship::value), Some("refugee"));
    assert!(
        !id_validation_result.is_south_african_citizen(),
        "Refugee is not SA citizen"
    );
    assert_eq!(result_citizenship, Citizenship::Refugee);
}

/// Each `batch_validate` result matches `luhn_id_validate` for the same number.
#[test]
fn batch_validate_matches_individual() {
    let ids = [
        // Valid
        "8701105800085",
        // Invalid (bad checksum)
        "1234567890123",
        // Invalid (invalid date)
        "0000000000000",
        // Valid
        "8001015009087",
    ];

    let batch_results = batch_validate(ids);

    assert_eq!(
        batch_results.len(),
        ids.len(),
        "Batch should return one result per input"
    );

    for (id_number, batch_result) in batch_results {
        assert_eq!(
            luhn_id_validate(id_number),
            batch_result,
            "batchValidate result must match luhnIDValidate for ID {id_number}"
        );
    }
}

/// A legacy number and its modern conversion share the first 11 digits, and both are valid.
#[test]
fn legacy_modern_pairs_are_duplicates() {
    let legacy_id = "5001010001108";

    let modern_id = convert_legacy_to_modern(legacy_id, ModernIndicator::Unspecified)
        .expect("Conversion should succeed for valid legacy ID");

    assert!(
        would_be_duplicates(legacy_id, &modern_id),
        "Legacy and modern versions must share the same first 11 digits"
    );
    assert_eq!(
        luhn_id_validate(&modern_id),
        Validity::Valid,
        "Converted modern ID must pass validation"
    );
}

/// The fields of a result rebuild the same result.
#[test]
fn extract_info_to_array_consistency() {
    let id_validation_result = extract_info("8701105800085");

    assert!(
        id_validation_result.valid(),
        "ID must be valid for this test"
    );
    let result_gender = id_validation_result
        .gender()
        .expect("Valid ID must have gender");
    let result_citizenship = id_validation_result
        .citizenship()
        .expect("Valid ID must have citizenship");
    let result_race = id_validation_result
        .race_indicator()
        .expect("Valid ID must have race indicator");
    let result_date = id_validation_result
        .date_components()
        .expect("Valid ID must have date components");

    // PHP compares toArray() with an array built from the properties. Rust has no toArray(), so
    // the nearest check is that a result built from the same fields equals the original, and
    // that is_legacy agrees with the race indicator it is derived from.
    let rebuilt = IdValidationResult::new(
        id_validation_result.valid(),
        Some(result_date.clone()),
        Some(result_gender),
        Some(result_citizenship),
        Some(result_race),
    );
    assert_eq!(
        rebuilt, id_validation_result,
        "toArray() must match DTO properties"
    );
    assert_eq!(id_validation_result.is_legacy(), result_race.is_legacy());
}

/// Each field read by name gives the same value as the property.
#[test]
fn array_access_consistency_with_properties() {
    let id_validation_result = extract_info("8701105800085");

    let result_gender = id_validation_result
        .gender()
        .expect("Valid ID must have gender");
    let result_citizenship = id_validation_result
        .citizenship()
        .expect("Valid ID must have citizenship");
    let result_race = id_validation_result
        .race_indicator()
        .expect("Valid ID must have race indicator");

    // PHP reads each field through offsetGet('name'). Rust has no ArrayAccess, so each field has
    // one accessor, and the values are compared through PHP's backing strings.
    assert!(id_validation_result.valid());
    assert_eq!(
        id_validation_result.gender().map(Gender::value),
        Some(result_gender.value())
    );
    assert_eq!(
        id_validation_result.citizenship().map(Citizenship::value),
        Some(result_citizenship.value())
    );
    assert_eq!(id_validation_result.is_legacy(), result_race.is_legacy());
    assert_eq!(
        id_validation_result
            .race_indicator()
            .map(RaceIndicator::value),
        Some(result_race.value())
    );
}

/// An invalid number has no fields in `extract_info`, while the extract functions read digits
/// without validating.
#[test]
fn invalid_id_consistency_across_methods() {
    let invalid_id = "0000000000000";

    let id_validation_result = extract_info(invalid_id);
    let date_components = extract_date_components(invalid_id);
    let gender = extract_gender(invalid_id);
    let citizenship = extract_citizenship(invalid_id);

    assert!(
        !id_validation_result.valid(),
        "extractInfo must mark invalid ID as invalid"
    );
    assert_eq!(
        id_validation_result.date_components(),
        None,
        "Invalid ID should have no date components in extractInfo"
    );
    assert_eq!(
        id_validation_result.gender(),
        None,
        "Invalid ID should have no gender in extractInfo"
    );
    assert_eq!(
        id_validation_result.citizenship(),
        None,
        "Invalid ID should have no citizenship in extractInfo"
    );
    assert_eq!(
        date_components, None,
        "extractDateComponents should return null for invalid date"
    );
    assert_eq!(
        gender.map(Gender::value),
        Some("female"),
        "extractGender only checks length, not validity"
    );
    assert_eq!(
        citizenship.map(Citizenship::value),
        Some("south_african_citizen"),
        "extractCitizenship only checks length and digit"
    );
}

/// The gender of a result matches `extract_gender` for a female and a male number.
#[test]
fn gender_enum_matches_string_method() {
    let female_id = "8701104000083";

    let id_validation_result = extract_info(female_id);
    assert!(id_validation_result.valid(), "Female ID must be valid");
    let female_gender = id_validation_result
        .gender()
        .expect("Valid ID must have gender");
    assert_eq!(female_gender, Gender::Female);
    assert_eq!(female_gender.value(), "female");
    assert_eq!(extract_gender(female_id).map(Gender::value), Some("female"));

    let male_id = "8701105800085";
    let info_male = extract_info(male_id);
    let male_gender = info_male.gender().expect("Valid ID must have gender");
    assert_eq!(male_gender, Gender::Male);
    assert_eq!(male_gender.value(), "male");
    assert_eq!(extract_gender(male_id).map(Gender::value), Some("male"));
}
