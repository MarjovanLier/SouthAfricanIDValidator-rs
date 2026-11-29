//! `convert_legacy_to_modern`: never panics, the `&str` and byte APIs agree, only a valid number
//! converts, and a plain 13-digit legacy number converts to a valid modern one with the same first
//! 11 digits.
#![no_main]

use std::borrow::Cow;

use libfuzzer_sys::fuzz_target;
use south_african_id_validator::{ModernIndicator, Validity, bytes, is_legacy_id};

fuzz_target!(|data: &[u8]| {
    let Some((&choice, input)) = data.split_first() else {
        return;
    };
    let indicator = if choice % 2 == 0 {
        ModernIndicator::Unspecified
    } else {
        ModernIndicator::Unknown
    };

    let converted = bytes::convert_legacy_to_modern(input, indicator);
    if let Ok(text) = str::from_utf8(input) {
        assert_eq!(
            south_african_id_validator::convert_legacy_to_modern(text, indicator)
                .as_deref()
                .map(str::as_bytes),
            converted.as_deref()
        );
    }

    let valid = bytes::luhn_id_validate(input) == Validity::Valid;
    assert_eq!(converted.is_some(), valid);

    let plain = input.len() == 13 && input.iter().all(u8::is_ascii_digit);
    if let Some(modern) = converted
        && plain
    {
        if is_legacy_id(str::from_utf8(input).unwrap()) {
            let Cow::Owned(modern) = modern else {
                panic!("a legacy number converts to a new one");
            };
            assert_eq!(bytes::luhn_id_validate(&modern), Validity::Valid);
            assert_eq!(&modern[..11], &input[..11]);
            assert!(!bytes::is_legacy_id(&modern));
        } else {
            assert!(matches!(modern, Cow::Borrowed(same) if same == input));
        }
    }
});
