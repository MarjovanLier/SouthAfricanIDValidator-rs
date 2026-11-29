//! `is_valid_id_date`: never panics, the `&str` and byte APIs agree, and a valid date is six ASCII
//! digits with a month from 01 to 12 and a day from 01 to 31.
#![no_main]

use libfuzzer_sys::fuzz_target;
use south_african_id_validator::bytes;

fuzz_target!(|data: &[u8]| {
    let valid = bytes::is_valid_id_date(data);
    if let Ok(text) = str::from_utf8(data) {
        assert_eq!(south_african_id_validator::is_valid_id_date(text), valid);
    }

    if valid {
        assert_eq!(data.len(), 6);
        assert!(data.iter().all(u8::is_ascii_digit));
        let month = &data[2..4];
        let day = &data[4..6];
        assert!((b"01".as_slice()..=b"12".as_slice()).contains(&month));
        assert!((b"01".as_slice()..=b"31".as_slice()).contains(&day));
    }
});
