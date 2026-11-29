//! Ports the PHP `BulkValidationTest`: the accuracy of validating many identity numbers, as batch
//! imports and data migrations do.

use std::collections::HashMap;

use south_african_id_validator::{Validity, luhn_id_validate};

/// A mix of valid and invalid numbers.
const TEST_IDS: [&str; 6] = [
    // Valid
    "8701105800085",
    // Valid
    "3202295029085",
    // Valid
    "4806010046080",
    // Invalid: contains letters
    "INVALID123456",
    // Invalid: empty
    "",
    // Invalid: too short
    "870110580008",
];

/// Numbers with three repeats.
const DUPLICATED_IDS: [&str; 7] = [
    "8701105800085",
    "3202295029085",
    // Duplicate
    "8701105800085",
    "4806010046080",
    // Duplicate
    "3202295029085",
    "3206015052087",
    // Duplicate
    "8701105800085",
];

/// A dataset with records that are not strings. Rust cannot put PHP's `null`, `false` and `[]`
/// into a string list, so each of those records is an `Err` holding PHP's `gettype()` name.
const DATASET: [Result<&str, &str>; 9] = [
    Ok("8701105800085"),
    // Null value
    Err("NULL"),
    Ok("3202295029085"),
    // Empty string
    Ok(""),
    Ok("4806010046080"),
    // Boolean
    Err("boolean"),
    Ok("3206015052087"),
    // Array
    Err("array"),
    Ok("0809015019080"),
];

/// Three valid and three invalid numbers are counted, with an error message for each invalid one.
#[test]
fn bulk_id_validation() {
    let mut valid_count = 0;
    let mut invalid_count = 0;
    let mut errors = Vec::new();

    for (index, id_number) in TEST_IDS.iter().enumerate() {
        if id_number.is_empty() {
            invalid_count += 1;
            errors.push(format!("Index {index}: Empty ID number"));
            continue;
        }

        if luhn_id_validate(id_number) == Validity::Valid {
            valid_count += 1;
            continue;
        }

        invalid_count += 1;
        errors.push(format!("Index {index}: Invalid ID number \"{id_number}\""));
    }

    assert_eq!(valid_count, 3, "Must have 3 valid IDs");
    assert_eq!(invalid_count, 3, "Must have 3 invalid IDs");
    assert_eq!(errors.len(), 3, "Must have 3 error messages");
}

/// Each distinct number is validated once and every repeat is recorded as a duplicate.
#[test]
fn duplicate_detection() {
    let mut validated = HashMap::new();
    let mut duplicates = Vec::new();

    for id in DUPLICATED_IDS {
        if validated.contains_key(id) {
            duplicates.push(id);
            continue;
        }

        let _ = validated.insert(id, luhn_id_validate(id));
    }

    assert_eq!(validated.len(), 4, "Should have 4 unique IDs");
    assert_eq!(duplicates.len(), 3, "Should have 3 duplicates");
    assert_eq!(
        duplicates,
        ["8701105800085", "3202295029085", "8701105800085"]
    );
}

/// A record that is not a string is recorded as an error and the run carries on.
#[test]
fn error_recovery_during_bulk_validation() {
    let mut results = Vec::new();
    let mut errors = HashMap::new();

    for (index, record) in DATASET.iter().enumerate() {
        match record {
            Ok(id) => results.push(luhn_id_validate(id)),
            Err(php_type) => {
                let _ = errors.insert(
                    index,
                    format!("ID must be string, {php_type} given at index {index}"),
                );
                results.push(Validity::Invalid);
            }
        }
    }

    assert_eq!(results.len(), 9, "Should process all records");
    assert_eq!(errors.len(), 3, "Should catch 3 type errors");

    let valid_count = results
        .iter()
        .enumerate()
        .filter(|&(index, &result)| result == Validity::Valid && !errors.contains_key(&index))
        .count();

    assert_eq!(valid_count, 5, "Should have 5 valid IDs");
}
