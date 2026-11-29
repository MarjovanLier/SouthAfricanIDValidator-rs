//! `luhn_id_validate`: never panics, the `&str` and byte APIs agree, and a valid number has 13
//! digits with a valid date, citizenship digit and checksum.
#![no_main]

use libfuzzer_sys::fuzz_target;
use south_african_id_validator::{Citizenship, Validity, bytes, is_valid_id_date, luhn};

fuzz_target!(|data: &[u8]| {
    let validity = bytes::luhn_id_validate(data);
    if let Ok(text) = str::from_utf8(data) {
        assert_eq!(south_african_id_validator::luhn_id_validate(text), validity);
    }

    let digits = bytes::sanitise(data);
    match validity {
        Validity::Valid => {
            assert_eq!(digits.len(), 13);
            assert!(luhn::is_valid(&digits));
            assert!(is_valid_id_date(&digits[..6]));
            assert!(Citizenship::from_digit(&digits[10..11]).is_some());
        }
        Validity::InvalidCitizenship => {
            assert_eq!(digits.len(), 13);
            assert!(Citizenship::from_digit(&digits[10..11]).is_none());
        }
        Validity::Invalid => {}
    }
});
