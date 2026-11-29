//! Throughput of each public function on a plain, a formatted and an invalid number.

use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use south_african_id_validator::{
    ModernIndicator, batch_validate, convert_legacy_to_modern, extract_info, is_legacy_id,
    is_valid_id_date, luhn_id_validate, would_be_duplicates,
};

/// One benchmark per public function, on inputs that take its main paths.
fn functions(criterion: &mut Criterion) {
    let batch: Vec<String> = (0..1000_u32)
        .map(|index| format!("80010150{:05}", index % 100_000))
        .collect();

    let _ = criterion.bench_function("luhn_id_validate/plain", |bench| {
        bench.iter(|| luhn_id_validate(black_box("8001015009087")));
    });
    let _ = criterion.bench_function("luhn_id_validate/formatted", |bench| {
        bench.iter(|| luhn_id_validate(black_box("800101 5009 087")));
    });
    let _ = criterion.bench_function("luhn_id_validate/invalid", |bench| {
        bench.iter(|| luhn_id_validate(black_box("1234567890123")));
    });
    let _ = criterion.bench_function("is_valid_id_date", |bench| {
        bench.iter(|| is_valid_id_date(black_box("000229")));
    });
    let _ = criterion.bench_function("extract_info", |bench| {
        bench.iter(|| extract_info(black_box("8001015009087")));
    });
    let _ = criterion.bench_function("convert_legacy_to_modern", |bench| {
        bench.iter(|| {
            convert_legacy_to_modern(black_box("8001015009004"), ModernIndicator::Unspecified)
        });
    });
    let _ = criterion.bench_function("is_legacy_id", |bench| {
        bench.iter(|| is_legacy_id(black_box("8001015009004")));
    });
    let _ = criterion.bench_function("would_be_duplicates", |bench| {
        bench.iter(|| would_be_duplicates(black_box("8001015009087"), black_box("8001015009095")));
    });
    let _ = criterion.bench_function("batch_validate/1000", |bench| {
        bench.iter(|| batch_validate(black_box(&batch).iter().map(String::as_str)));
    });
}

criterion_group!(benches, functions);
criterion_main!(benches);
