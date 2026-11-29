//! Port of the PHP test `tests/Unit/FormattedInputExtractionTest.php`: the extraction functions
//! read the digits of formatted input and ignore every other byte.

use crate::{
    Citizenship, extract_citizenship, extract_date_components, extract_info, would_be_duplicates,
};

/// The PHP data provider `provideFormattedIds`: the valid ID 8001015009087 with bytes around it
/// that are not digits.
const FORMATTED_IDS: [(&str, &str); 4] = [
    ("trailing NUL byte", "8001015009087\0"),
    ("surrounding spaces", " 8001015009087 "),
    ("trailing tab and newline", "8001015009087\t\n"),
    ("leading zero-width space", "\u{200B}8001015009087"),
];

/// Tests that every extraction function gives the same answer as for the plain ID.
#[test]
fn extraction_ignores_formatting() {
    for (label, id_number) in FORMATTED_IDS {
        assert!(extract_info(id_number).valid(), "{label}");
        let date_components = extract_date_components(id_number).expect(label);
        assert_eq!(
            (
                date_components.year(),
                date_components.month(),
                date_components.day()
            ),
            ("80", "01", "01"),
            "{label}"
        );
        assert_eq!(
            extract_citizenship(id_number).map(Citizenship::value),
            Some("south_african_citizen"),
            "{label}"
        );
        assert!(would_be_duplicates(id_number, "8001015009095"), "{label}");
    }
}

/// Tests that a fullwidth digit is not read as a digit, so the input has only 12 digits.
#[test]
fn fullwidth_digit_is_not_read() {
    let id_number = "\u{FF18}001015009087";

    assert!(!extract_info(id_number).valid());
    assert_eq!(extract_date_components(id_number), None);
    assert_eq!(extract_citizenship(id_number), None);
    assert!(!would_be_duplicates(id_number, "8001015009095"));
}
