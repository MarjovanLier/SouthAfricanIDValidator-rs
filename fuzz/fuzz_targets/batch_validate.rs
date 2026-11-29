//! `batch_validate` on the input split at newlines: never panics, both APIs agree, there is one
//! entry per distinct item in first-seen order, and each entry is `luhn_id_validate`'s result.
#![no_main]

use std::collections::HashSet;

use libfuzzer_sys::fuzz_target;
use south_african_id_validator::bytes;

fuzz_target!(|data: &[u8]| {
    let items: Vec<&[u8]> = data.split(|&byte| byte == b'\n').collect();
    let results = bytes::batch_validate(items.iter().copied());

    let mut seen = HashSet::new();
    let distinct: Vec<&[u8]> = items.iter().copied().filter(|item| seen.insert(*item)).collect();
    assert_eq!(
        results.iter().map(|(item, _)| *item).collect::<Vec<_>>(),
        distinct
    );
    for (item, validity) in &results {
        assert_eq!(*validity, bytes::luhn_id_validate(item));
    }

    if let Ok(text) = str::from_utf8(data) {
        let text_results = south_african_id_validator::batch_validate(text.split('\n'));
        assert_eq!(text_results.len(), results.len());
        for ((text_item, text_validity), (item, validity)) in text_results.iter().zip(&results) {
            assert_eq!(text_item.as_bytes(), *item);
            assert_eq!(text_validity, validity);
        }
    }
});
