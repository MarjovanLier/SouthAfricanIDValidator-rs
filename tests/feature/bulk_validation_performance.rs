//! Ports the PHP `BulkValidationPerformanceTest`: the speed, memory use and progress reporting of
//! bulk validation.

use std::cmp::Ordering;
use std::hint::black_box;
use std::time::Instant;

use south_african_id_validator::{Validity, luhn_id_validate};

/// The valid numbers that the large dataset is built from.
const VALID_IDS: [&str; 5] = [
    "8701105800085",
    "3202295029085",
    "4806010046080",
    "3206015052087",
    "0809015019080",
];

/// The progress checkpoints by record index, with the name and percentage each must report.
const EXPECTED_CHECKPOINTS: [(u32, &str, f64); 4] = [
    (24, "First", 25.0),
    (49, "Second", 50.0),
    (74, "Third", 75.0),
    (99, "Final", 100.0),
];

/// 10,000 records, a third of them valid, validate in under a second with the expected counts.
#[test]
fn large_dataset_performance() {
    // 2,000 rounds over the 5 valid numbers, so each record uses the valid number at its index
    // modulo 5.
    let mut dataset = Vec::with_capacity(10_000);
    let mut record_index: u32 = 0;
    for _ in 0..2_000 {
        for valid_id in VALID_IDS {
            dataset.push(match record_index % 3 {
                // A valid number
                0 => valid_id.to_owned(),
                // A wrong check digit
                1 => format!("{}9", valid_id.get(..12).expect("13 digits")),
                // A number that is not valid at all
                _ => format!("{record_index:013}"),
            });
            record_index += 1;
        }
    }

    let start_time = Instant::now();
    let results: Vec<Validity> = dataset.iter().map(|id| luhn_id_validate(id)).collect();
    let total_time = start_time.elapsed().as_secs_f64();

    let valid_count = results
        .iter()
        .filter(|&&result| result == Validity::Valid)
        .count();
    let invalid_count = results.len() - valid_count;

    assert!(
        total_time < 1.0,
        "Validation of 10,000 IDs took too long: {total_time:.3} seconds"
    );
    assert!(valid_count > 3000, "Should have ~3,333 valid IDs");
    assert!(valid_count < 3500, "Should have ~3,333 valid IDs");
    assert!(invalid_count > 6500, "Should have ~6,667 invalid IDs");
    assert!(invalid_count < 7000, "Should have ~6,667 invalid IDs");
}

/// 1,000 validations keep no state between calls.
#[test]
fn memory_usage_during_bulk_validation() {
    // A fixed spread of 13-digit numbers, not random ones.
    let id_numbers: Vec<String> = (0_i64..1000)
        .map(|index| {
            format!(
                "{:013}",
                1_000_000_000_000 + ((index * 7_777_777_777_777) % 9_000_000_000_000)
            )
        })
        .collect();

    // PHP asserts that memory_get_usage() grows by less than 1 MB. Safe Rust has no memory
    // counter, so the nearest check is that the validator holds nothing between calls: a second
    // pass gives the same results as the first.
    let first_pass: Vec<Validity> = id_numbers.iter().map(|id| luhn_id_validate(id)).collect();
    let second_pass: Vec<Validity> = id_numbers.iter().map(|id| luhn_id_validate(id)).collect();

    assert_eq!(first_pass.len(), 1000);
    assert_eq!(first_pass, second_pass);
}

/// Progress reported at four checkpoints is at 25, 50, 75 and 100 percent.
#[test]
fn validation_with_progress_tracking() {
    let total_records: u32 = 100;
    // A valid number is used for every third record.
    let valid_id = "8701105800085";

    // Each entry holds the percentage, the records processed and the valid records so far.
    let mut progress: Vec<(f64, u32, u32)> = Vec::new();
    let mut valid_so_far: u32 = 0;
    for index in 0..total_records {
        let mut id_number = format!("INVALID{index}");
        if index % 3 == 0 {
            valid_id.clone_into(&mut id_number);
            valid_so_far += 1;
        }

        let _ = black_box(luhn_id_validate(&id_number));

        if EXPECTED_CHECKPOINTS
            .iter()
            .any(|&(checkpoint, _, _)| checkpoint == index)
        {
            let processed = index + 1;
            progress.push((
                (f64::from(processed) / f64::from(total_records)) * 100.0,
                processed,
                valid_so_far,
            ));
        }
    }

    for (index, &(_, checkpoint_name, expected_percentage)) in
        EXPECTED_CHECKPOINTS.iter().enumerate()
    {
        let &(percentage, _, _) = progress
            .get(index)
            .unwrap_or_else(|| panic!("Progress entry {index} must exist"));
        assert_eq!(
            percentage.total_cmp(&expected_percentage),
            Ordering::Equal,
            "{checkpoint_name} checkpoint must be at {expected_percentage}%"
        );
    }

    assert_eq!(progress.len(), 4, "Must have 4 progress checkpoints");
}
