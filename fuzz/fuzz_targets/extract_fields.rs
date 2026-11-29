//! `extract_date_components`, `extract_gender`, `extract_citizenship` and `is_legacy_id`: never
//! panic, the `&str` and byte APIs agree, and each reads its digits of the sanitised number.
#![no_main]

use libfuzzer_sys::fuzz_target;
use south_african_id_validator::{Citizenship, Gender, RaceIndicator, bytes, is_valid_id_date};

fuzz_target!(|data: &[u8]| {
    let date = bytes::extract_date_components(data);
    let gender = bytes::extract_gender(data);
    let citizenship = bytes::extract_citizenship(data);
    let legacy = bytes::is_legacy_id(data);
    if let Ok(text) = str::from_utf8(data) {
        assert_eq!(south_african_id_validator::extract_date_components(text), date);
        assert_eq!(south_african_id_validator::extract_gender(text), gender);
        assert_eq!(south_african_id_validator::extract_citizenship(text), citizenship);
        assert_eq!(south_african_id_validator::is_legacy_id(text), legacy);
    }

    let digits = bytes::sanitise(data);
    if digits.len() != 13 {
        assert_eq!((date, gender, citizenship, legacy), (None, None, None, false));
        return;
    }

    assert_eq!(date.is_some(), is_valid_id_date(&digits[..6]));
    if let Some(date) = date {
        assert_eq!(
            [date.year(), date.month(), date.day()].concat(),
            &digits[..6]
        );
    }
    let expected_gender = if digits.as_bytes()[6] < b'5' {
        Gender::Female
    } else {
        Gender::Male
    };
    assert_eq!(gender, Some(expected_gender));
    assert_eq!(citizenship, Citizenship::from_digit(&digits[10..11]));
    assert_eq!(
        Some(legacy),
        RaceIndicator::from_digit(&digits[11..12]).map(RaceIndicator::is_legacy)
    );
});
