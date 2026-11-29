//! `luhn::is_valid` and `luhn::check_digit`: never panic, the check digit is 0 to 9, a digit
//! payload with its check digit is valid and with any other last digit is not, and a non-digit
//! counts as 0 in the check digit.
#![no_main]

use libfuzzer_sys::fuzz_target;
use south_african_id_validator::luhn;

fuzz_target!(|data: &[u8]| {
    let check = luhn::check_digit(data);
    assert!(check <= 9);
    let _ = luhn::is_valid(data);

    let zeroed: Vec<u8> = data
        .iter()
        .map(|&byte| if byte.is_ascii_digit() { byte } else { b'0' })
        .collect();
    assert_eq!(luhn::check_digit(&zeroed), check);

    for last in 0..=9 {
        let mut number = zeroed.clone();
        number.push(b'0' + last);
        assert_eq!(luhn::is_valid(&number), last == check);
    }
});
