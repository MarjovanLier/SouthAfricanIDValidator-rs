//! `extract_info`: never panics, the `&str` and byte APIs agree, a result is valid exactly when
//! `luhn_id_validate` says so, and a valid result has every field.
#![no_main]

use libfuzzer_sys::fuzz_target;
use south_african_id_validator::{IdValidationResult, Validity, bytes};

fuzz_target!(|data: &[u8]| {
    let info = bytes::extract_info(data);
    if let Ok(text) = str::from_utf8(data) {
        assert_eq!(south_african_id_validator::extract_info(text), info);
    }

    assert_eq!(info.valid(), bytes::luhn_id_validate(data) == Validity::Valid);
    if info.valid() {
        assert!(info.date_components().is_some());
        assert_eq!(info.gender(), bytes::extract_gender(data));
        assert_eq!(info.citizenship(), bytes::extract_citizenship(data));
        assert_eq!(info.is_legacy(), bytes::is_legacy_id(data));
        assert_eq!(info.is_male(), !info.is_female());
    } else {
        assert_eq!(info, IdValidationResult::invalid());
    }
});
