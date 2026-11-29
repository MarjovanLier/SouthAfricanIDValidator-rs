//! Port of the PHP test class `tests/Unit/SanitiseNumberTest.php`: sanitising keeps the digits
//! of an input and drops every other byte.

use std::fmt::Write as _;

use crate::sanitise;

/// The bytes of `input` as lowercase hexadecimal, as PHP's `bin2hex()` gives them.
fn bin2hex(input: &str) -> String {
    input.bytes().fold(String::new(), |mut hex, byte| {
        let _ = write!(hex, "{byte:02x}");
        hex
    })
}

/// Hyphens and letters are removed and a clean number stays unchanged.
#[test]
fn sanitise_number() {
    assert_eq!(
        sanitise("123-456"),
        "123456",
        "Must remove hyphens from '123-456' and return '123456'",
    );
    assert_eq!(
        sanitise("abc123"),
        "123",
        "Must remove letters from 'abc123' and return only digits '123'",
    );

    // An already clean number (all digits).
    assert_eq!(
        sanitise("123456"),
        "123456",
        "Already clean number '123456' must remain unchanged",
    );
}

/// Invisible Unicode characters are removed.
#[test]
fn sanitise_invisible_unicode_characters() {
    // Keyed by the input as in PHP.
    let test_cases = [
        // Zero-width space, ZWNJ and ZWJ.
        ("8701\u{200B}105\u{200C}800\u{200D}085", "8701105800085"),
        // Left-to-right embedding and right-to-left embedding.
        ("8701\u{202A}105\u{202B}800085", "8701105800085"),
        // A combining acute accent.
        ("870110\u{0301}5800085", "8701105800085"),
        // Only invisible characters.
        ("\u{200B}\u{200C}\u{200D}", ""),
    ];

    for (input, expected) in test_cases {
        // The hex shows the invisible bytes that the raw input would hide in the message.
        assert_eq!(
            sanitise(input),
            expected,
            "Failed to sanitise input with bytes 0x{}",
            bin2hex(input),
        );
    }
}

/// Input with no digits gives the empty string.
#[test]
fn sanitise_number_all_noise() {
    let all_noise_inputs = ["!!!", "ABCDEF", "---***", "   ", ""];

    for all_noise_input in all_noise_inputs {
        assert_eq!(
            sanitise(all_noise_input),
            "",
            r#"All-noise input "{all_noise_input}" should return empty string"#,
        );
    }
}
