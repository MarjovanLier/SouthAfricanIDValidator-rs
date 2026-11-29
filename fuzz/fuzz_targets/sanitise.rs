//! `sanitise`: never panics, both APIs agree, and the output is the input's ASCII digits, in order.
#![no_main]

use libfuzzer_sys::fuzz_target;
use south_african_id_validator::bytes;

fuzz_target!(|data: &[u8]| {
    let digits = bytes::sanitise(data);
    assert!(digits.bytes().all(|byte| byte.is_ascii_digit()));
    let expected: Vec<u8> = data.iter().copied().filter(u8::is_ascii_digit).collect();
    assert_eq!(digits.as_bytes(), expected);
    if let Ok(text) = str::from_utf8(data) {
        assert_eq!(south_african_id_validator::sanitise(text), digits);
    }
});
