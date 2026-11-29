//! Ports the PHP `RealWorldValidationBatchTest`: scenarios that validate many identity numbers in
//! one run, such as imports, stored records and repeated checks.

use std::collections::HashMap;
use std::time::Instant;

use south_african_id_validator::{Validity, luhn_id_validate};

/// A batch as a CSV import might hold it: each number with whether it is valid.
const BATCH: [(&str, bool); 10] = [
    ("8701105800085", true),
    ("3202295029085", true),
    ("4806010046080", true),
    ("3206015052087", true),
    ("0809015019080", true),
    ("1234567890123", false),
    ("ABCDEFGHIJKLM", false),
    // Invalid checksum
    ("8701105800086", false),
    ("", false),
    // Too short
    ("870110580008", false),
];

/// Valid numbers whose citizenship digit is 0.
const CITIZEN_IDS: [&str; 5] = [
    "8701105800085",
    "3202295029085",
    "4806010046080",
    "3206015052087",
    "0809015019080",
];

/// Database records: the key, the identity number (`None` for SQL `NULL`) and the name.
const DB_RECORDS: [(u32, Option<&str>, &str); 5] = [
    (1, Some("8701105800085"), "Test User 1"),
    (2, Some("3202295029085"), "Test User 2"),
    (3, Some("INVALID123456"), "Test User 3"),
    (4, None, "Test User 4"),
    (5, Some(""), "Test User 5"),
];

/// The stored result for an identity number, or `None` when it has no entry.
fn result_for(results: &HashMap<&str, Validity>, id_number: &str) -> Option<Validity> {
    results.get(id_number).copied()
}

/// Each number in the batch gives its expected result.
#[test]
fn batch_validation() {
    let results: HashMap<&str, Validity> = BATCH
        .iter()
        .map(|&(id, _)| (id, luhn_id_validate(id)))
        .collect();

    for (id, expected) in BATCH {
        assert!(results.contains_key(id), "Result must exist for ID: {id}");

        let actual_result = result_for(&results, id);
        let expected_result = if expected {
            Validity::Valid
        } else {
            Validity::Invalid
        };
        let received = match actual_result {
            Some(Validity::Valid) => "valid",
            Some(Validity::Invalid) => "invalid",
            Some(Validity::InvalidCitizenship) | None => "null",
        };
        assert_eq!(
            actual_result,
            Some(expected_result),
            "Batch validation failed for ID: {id} - Expected {} but received {received}",
            if expected { "valid" } else { "invalid" }
        );
    }
}

/// Citizen numbers validate and a citizenship digit of 3 does not.
#[test]
fn citizenship_status_validation() {
    for citizen_id in CITIZEN_IDS {
        assert_eq!(
            luhn_id_validate(citizen_id),
            Validity::Valid,
            "South African citizen ID must validate correctly: {citizen_id} to verify citizenship digit handling"
        );
    }

    // Citizenship digit 3 is invalid
    assert_ne!(
        luhn_id_validate("8701105003085"),
        Validity::Valid,
        "Invalid citizenship digit (3) must cause validation failure to ensure proper citizenship validation"
    );
}

/// 1,000 validations of the same number all succeed, at under 1 ms each on average.
#[test]
fn repeated_validations() {
    let id_number = "8701105800085";
    let iterations: u32 = 1000;

    let start_time = Instant::now();
    for _ in 0..iterations {
        assert_eq!(
            luhn_id_validate(id_number),
            Validity::Valid,
            "ID must validate consistently across multiple iterations to demonstrate performance"
        );
    }
    let total_time = start_time.elapsed().as_secs_f64();
    let avg_time = total_time / f64::from(iterations);

    assert!(
        avg_time < 0.001,
        "Average validation time exceeds performance threshold: {avg_time:.6} seconds (must be under 1ms per validation)"
    );
}

/// Two records are valid and three, the empty and missing numbers included, are not.
#[test]
fn database_storage_scenario() {
    let mut valid_records = Vec::new();
    let mut invalid_records = Vec::new();

    for db_record in DB_RECORDS {
        let (_, id_number, _) = db_record;
        let Some(id_number) = id_number.filter(|id| !id.is_empty()) else {
            invalid_records.push(db_record);
            continue;
        };

        if luhn_id_validate(id_number) == Validity::Valid {
            valid_records.push(db_record);
            continue;
        }

        invalid_records.push(db_record);
    }

    assert_eq!(
        valid_records.len(),
        2,
        "Database simulation must identify exactly 2 valid ID records from test dataset"
    );
    assert_eq!(
        invalid_records.len(),
        3,
        "Database simulation must identify exactly 3 invalid records (including null and empty values)"
    );
}
