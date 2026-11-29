//! Ports the PHP `BulkValidationChunkedTest`: bulk validation that processes identity numbers in
//! separate chunks.

use south_african_id_validator::{Validity, luhn_id_validate};

/// The chunks, as a parallel import might split them.
const CHUNKS: [[&str; 3]; 3] = [
    ["8701105800085", "3202295029085", "4806010046080"],
    ["3206015052087", "0809015019080", "1234567890123"],
    ["INVALID123456", "", "8701105800086"],
];

/// Every chunk is processed, and the totals over all chunks are 5 valid and 4 invalid.
#[test]
fn parallel_validation_simulation() {
    let all_results: Vec<(String, Vec<(&str, Validity)>)> = CHUNKS
        .iter()
        .enumerate()
        .map(|(chunk_index, chunk)| {
            let chunk_results = chunk.iter().map(|&id| (id, luhn_id_validate(id))).collect();

            (format!("chunk_{chunk_index}"), chunk_results)
        })
        .collect();

    assert_eq!(all_results.len(), 3, "Should have 3 chunks");

    let mut total_valid = 0;
    let mut total_invalid = 0;
    for (_, chunk_results) in &all_results {
        for &(_, result) in chunk_results {
            if result == Validity::Valid {
                total_valid += 1;
                continue;
            }

            total_invalid += 1;
        }
    }

    assert_eq!(total_valid, 5, "Should have 5 valid IDs total");
    assert_eq!(total_invalid, 4, "Should have 4 invalid IDs total");
}
