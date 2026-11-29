//! `would_be_duplicates` on the input split at the first newline: never panics, both APIs agree,
//! it is symmetric, and it holds exactly when both have 13 digits and the first 11 match.
#![no_main]

use libfuzzer_sys::fuzz_target;
use south_african_id_validator::bytes;

fuzz_target!(|data: &[u8]| {
    let (first, second) = data
        .iter()
        .position(|&byte| byte == b'\n')
        .map_or((data, &b""[..]), |at| (&data[..at], &data[at + 1..]));

    let duplicates = bytes::would_be_duplicates(first, second);
    assert_eq!(bytes::would_be_duplicates(second, first), duplicates);
    if let (Ok(first_text), Ok(second_text)) = (str::from_utf8(first), str::from_utf8(second)) {
        assert_eq!(
            south_african_id_validator::would_be_duplicates(first_text, second_text),
            duplicates
        );
    }

    let (first_digits, second_digits) = (bytes::sanitise(first), bytes::sanitise(second));
    let expected = first_digits.len() == 13
        && second_digits.len() == 13
        && first_digits[..11] == second_digits[..11];
    assert_eq!(duplicates, expected);
});
