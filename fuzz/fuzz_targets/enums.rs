//! The enum constructors: `from_digit` accepts exactly one ASCII digit (0 to 2 for citizenship),
//! and `from_sequence_number` is female below 5000 and male from 5000, for any number.
#![no_main]

use libfuzzer_sys::fuzz_target;
use south_african_id_validator::{Citizenship, Gender, RaceIndicator};

fuzz_target!(|data: &[u8]| {
    if let Ok(text) = str::from_utf8(data) {
        let digit = match text.as_bytes() {
            [byte] if byte.is_ascii_digit() => Some(*byte),
            _ => None,
        };
        assert_eq!(RaceIndicator::from_digit(text).is_some(), digit.is_some());
        assert_eq!(
            Citizenship::from_digit(text).is_some(),
            digit.is_some_and(|byte| byte <= b'2')
        );
        if let Some(indicator) = RaceIndicator::from_digit(text) {
            assert_eq!(indicator.is_legacy(), digit < Some(b'8'));
            assert!(!indicator.value().is_empty() && !indicator.description().is_empty());
        }
    }

    let mut eight = [0_u8; 8];
    for (slot, byte) in eight.iter_mut().zip(data) {
        *slot = *byte;
    }
    let number = i64::from_le_bytes(eight);
    let gender = Gender::from_sequence_number(number);
    assert_eq!(gender == Gender::Female, number < 5000);
});
