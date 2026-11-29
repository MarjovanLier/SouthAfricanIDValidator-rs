//! Port of the PHP test `tests/Unit/BatchValidateTest.php`: `batch_validate` gives one result
//! per distinct input, keyed by the input.

use crate::{Validity, batch_validate};

/// The validity stored under `id_number` in `results`, as PHP's `$results[$id]` reads it.
fn result_for(results: &[(&str, Validity)], id_number: &str) -> Option<Validity> {
    results
        .iter()
        .find(|&&(key, _)| key == id_number)
        .map(|&(_, validity)| validity)
}

/// Three valid numbers give three valid results.
#[test]
fn batch_validate_with_all_valid_ids() {
    let results = batch_validate(["8001015009087", "8001015009095", "8001015009004"]);

    assert_eq!(results.len(), 3, "Should return 3 results");
    assert_eq!(
        result_for(&results, "8001015009087"),
        Some(Validity::Valid),
        "First ID should be valid"
    );
    assert_eq!(
        result_for(&results, "8001015009095"),
        Some(Validity::Valid),
        "Second ID should be valid"
    );
    assert_eq!(
        result_for(&results, "8001015009004"),
        Some(Validity::Valid),
        "Third ID should be valid"
    );
}

/// Valid and invalid numbers each get their own result.
#[test]
fn batch_validate_with_mixed_ids() {
    let results = batch_validate([
        "8001015009087",
        "1234567890123",
        "800101500908",
        "8001015009095",
    ]);

    assert_eq!(results.len(), 4, "Should return 4 results");
    assert_eq!(
        result_for(&results, "8001015009087"),
        Some(Validity::Valid),
        "First ID should be valid"
    );
    assert_eq!(
        result_for(&results, "1234567890123"),
        Some(Validity::Invalid),
        "Second ID should be invalid"
    );
    assert_eq!(
        result_for(&results, "800101500908"),
        Some(Validity::Invalid),
        "Third ID should be invalid"
    );
    assert_eq!(
        result_for(&results, "8001015009095"),
        Some(Validity::Valid),
        "Fourth ID should be valid"
    );
}

/// An invalid citizenship digit gives PHP's `null` result.
#[test]
fn batch_validate_with_invalid_citizenship() {
    let results = batch_validate(["8001015009087", "8001015009387"]);

    assert_eq!(
        result_for(&results, "8001015009087"),
        Some(Validity::Valid),
        "Valid citizenship ID should pass"
    );
    assert_eq!(
        result_for(&results, "8001015009387"),
        Some(Validity::InvalidCitizenship),
        "Invalid citizenship should return null"
    );
}

/// No input gives no results.
#[test]
fn batch_validate_with_empty_array() {
    let results = batch_validate([]);

    assert_eq!(results.len(), 0, "Should have no results");
}

/// A duplicate input is validated once.
#[test]
fn batch_validate_with_duplicate_ids() {
    let results = batch_validate(["8001015009087", "8001015009087", "8001015009095"]);

    assert_eq!(results.len(), 2, "Should have 2 unique results");
    assert_eq!(
        result_for(&results, "8001015009087"),
        Some(Validity::Valid),
        "Duplicate ID should be validated once"
    );
    assert_eq!(
        result_for(&results, "8001015009095"),
        Some(Validity::Valid),
        "Other ID should be validated"
    );
}

/// A list of strings only gives a result for each.
#[test]
fn batch_validate_with_non_string_values() {
    let results = batch_validate(["8001015009087", "8001015009095"]);

    assert_eq!(results.len(), 2, "Should process both valid IDs");
    assert!(
        result_for(&results, "8001015009087").is_some(),
        "First ID should be processed"
    );
    assert!(
        result_for(&results, "8001015009095").is_some(),
        "Second ID should be processed"
    );
}

/// Only the string inputs are validated.
#[test]
fn batch_validate_handles_mixed_types_internally() {
    // PHP also passed the int 123, which it skips; Rust cannot pass a non-string, so only the
    // strings are given.
    let results = batch_validate(["8001015009087", "8001015009095"]);

    assert_eq!(results.len(), 2, "Should only process string values");
    assert!(
        result_for(&results, "8001015009087").is_some(),
        "First string should be processed"
    );
    assert!(
        result_for(&results, "8001015009095").is_some(),
        "Second string should be processed"
    );
}

/// A formatted input keeps its formatting in the key.
#[test]
fn batch_validate_preserves_original_format() {
    let results = batch_validate(["80-01-01 5009-087", "8001015009095"]);

    assert_eq!(
        result_for(&results, "80-01-01 5009-087"),
        Some(Validity::Valid),
        "Formatted ID should be valid"
    );
    assert_eq!(
        result_for(&results, "8001015009095"),
        Some(Validity::Valid),
        "Unformatted ID should be valid"
    );
}

/// Numbers that all have an invalid citizenship digit all give PHP's `null` result.
#[test]
fn batch_validate_all_null_returns() {
    let results = batch_validate(["8001015009381", "8701105800383", "9012315000385"]);

    assert_eq!(results.len(), 3, "Should have 3 results");
    for &(key, result) in &results {
        assert_eq!(
            result,
            Validity::InvalidCitizenship,
            "ID {key} with invalid citizenship should return null"
        );
    }
}

/// Numbers that are all invalid all give `Invalid`.
#[test]
fn batch_validate_all_invalid() {
    let results = batch_validate(["1234567890123", "800101500908", "NOTANID", "1111111111111"]);

    assert_eq!(results.len(), 4, "Should have 4 results");
    for &(key, result) in &results {
        assert_eq!(result, Validity::Invalid, "ID {key} should return false");
    }
}
