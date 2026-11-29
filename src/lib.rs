//! Validates and decodes 13-digit South African identity numbers (YYMMDDSSSSCAZ), with the same
//! results as the PHP library
//! [`marjovanlier/south-african-id-validator`](https://github.com/MarjovanLier/SouthAfricanIDValidator).
//!
//! An identity number holds the date of birth (YYMMDD), a sequence number whose first digit
//! gives the gender (SSSS), a citizenship digit (C), a race indicator (A) and a Luhn check
//! digit (Z). Formatting such as spaces and hyphens is removed before a number is read.
//!
//! ```
//! use south_african_id_validator::{Gender, Validity, extract_info, luhn_id_validate};
//!
//! assert_eq!(luhn_id_validate("800101 5009 087"), Validity::Valid);
//! assert_eq!(luhn_id_validate("8001015009088"), Validity::Invalid);
//! // A citizenship digit other than 0, 1 or 2 is its own outcome, as PHP's `null` is.
//! assert_eq!(luhn_id_validate("8001015009387"), Validity::InvalidCitizenship);
//!
//! let info = extract_info("8001015009087");
//! assert!(info.valid());
//! assert_eq!(info.gender(), Some(Gender::Male));
//! assert!(!info.is_legacy());
//! ```
//!
//! The functions at the crate root take `&str`. The [`bytes`] module has the same functions for
//! bytes, which also accept invalid UTF-8 and give PHP's result for it.
//!
//! The behaviour is PHP's, quirks included, because both libraries replay the same golden
//! files. Three of them can surprise:
//!
//! ```
//! use south_african_id_validator::{
//!     ModernIndicator, batch_validate, convert_legacy_to_modern, is_legacy_id,
//! };
//!
//! // convert_legacy_to_modern validates the digits but copies raw bytes, separators included.
//! let converted = convert_legacy_to_modern("8001-015009004", ModernIndicator::Unspecified);
//! assert_eq!(converted.as_deref(), Some("8001-01500982"));
//! // The extract functions and is_legacy_id read digits without validating the number.
//! assert!(is_legacy_id("1234567890123"));
//! // batch_validate keeps one entry per distinct input, keyed by the raw input.
//! assert_eq!(batch_validate(["8001015009087", "800101 5009 087"]).len(), 2);
//! ```
//!
//! A result cannot be changed after it is made, and there is no field access by name, so the
//! PHP `ArrayAccess` errors cannot happen:
//!
//! ```compile_fail
//! let mut info = south_african_id_validator::extract_info("8001015009087");
//! info.valid = false; // the fields are private
//! ```
//!
//! ```compile_fail
//! let info = south_african_id_validator::extract_info("8001015009087");
//! let _ = info["gender"]; // no indexing by field name
//! ```

pub mod bytes;
mod date_of_birth;
mod digit;
mod enums;
#[cfg(test)]
mod golden;
mod identity_number;
pub mod luhn;
mod result;
#[cfg(test)]
mod unit_tests;

use std::borrow::Cow;

pub use crate::enums::{
    Citizenship, Gender, InvalidModernIndicator, ModernIndicator, RaceIndicator,
};
pub use crate::result::{DateComponents, IdValidationResult, Validity};

/// Checks an identity number: 13 digits once every other character is removed, a citizenship
/// digit of 0, 1 or 2, a valid date of birth and a valid Luhn checksum.
///
/// PHP's `luhnIDValidate()` returns `true`, `false` and `null`; [`Validity`] names the three.
#[must_use]
pub fn luhn_id_validate(number: &str) -> Validity {
    bytes::luhn_id_validate(number.as_bytes())
}

/// Checks whether a YYMMDD string is a date in the 1800s, 1900s or 2000s.
///
/// ```
/// use south_african_id_validator::is_valid_id_date;
///
/// assert!(is_valid_id_date("000229"));
/// assert!(!is_valid_id_date("010229"));
/// ```
#[must_use]
pub fn is_valid_id_date(date: &str) -> bool {
    bytes::is_valid_id_date(date.as_bytes())
}

/// Converts a valid legacy number (race indicator 0 to 7) to the modern format.
///
/// The result has the given indicator and a recalculated check digit; a valid modern number
/// comes back unchanged and borrowed, and an invalid one gives `None`. The race indicator is read at position 12 of the raw input and the first 11 raw characters
/// are copied, as PHP does.
///
/// ```
/// use south_african_id_validator::{ModernIndicator, convert_legacy_to_modern};
///
/// let modern = convert_legacy_to_modern("8001015009004", ModernIndicator::Unknown);
/// assert_eq!(modern.as_deref(), Some("8001015009095"));
/// ```
#[must_use]
pub fn convert_legacy_to_modern(
    legacy_id: &str,
    modern_indicator: ModernIndicator,
) -> Option<Cow<'_, str>> {
    match bytes::convert_legacy_to_modern(legacy_id.as_bytes(), modern_indicator)? {
        Cow::Borrowed(_) => Some(Cow::Borrowed(legacy_id)),
        // The copied prefix ends before byte 12, which holds an ASCII digit, so it never cuts a
        // character in half and the bytes are UTF-8.
        Cow::Owned(modern) => String::from_utf8(modern).ok().map(Cow::Owned),
    }
}

/// Decodes a valid number into all its fields; any number that is not valid gives
/// [`IdValidationResult::invalid`].
#[must_use]
pub fn extract_info(id_number: &str) -> IdValidationResult {
    bytes::extract_info(id_number.as_bytes())
}

/// The year, month and day digits of a 13-digit number, when they form a valid date. The rest
/// of the number is not validated.
#[must_use]
pub fn extract_date_components(id_number: &str) -> Option<DateComponents> {
    bytes::extract_date_components(id_number.as_bytes())
}

/// The gender of a 13-digit number. The number is not validated.
#[must_use]
pub fn extract_gender(id_number: &str) -> Option<Gender> {
    bytes::extract_gender(id_number.as_bytes())
}

/// The citizenship status of a 13-digit number, or `None` for digits 3 to 9. The number is not
/// validated.
#[must_use]
pub fn extract_citizenship(id_number: &str) -> Option<Citizenship> {
    bytes::extract_citizenship(id_number.as_bytes())
}

/// Whether a 13-digit number has a legacy race indicator (0 to 7). The number is not validated.
#[must_use]
pub fn is_legacy_id(id_number: &str) -> bool {
    bytes::is_legacy_id(id_number.as_bytes())
}

/// Validates many numbers. The result has one entry per distinct input, in the order each first
/// appears, as PHP's array keyed by the input does.
///
/// ```
/// use south_african_id_validator::{Validity, batch_validate};
///
/// let results = batch_validate(["8001015009087", "1234567890123", "8001015009087"]);
/// assert_eq!(results, [("8001015009087", Validity::Valid), ("1234567890123", Validity::Invalid)]);
/// ```
#[must_use]
pub fn batch_validate<'a>(
    id_numbers: impl IntoIterator<Item = &'a str>,
) -> Vec<(&'a str, Validity)> {
    bytes::validate_distinct(id_numbers)
}

/// Whether two 13-digit numbers share the first 11 digits (date, sequence and citizenship). Two
/// such numbers need race indicators 8 and 9 to be told apart. Neither is validated.
#[must_use]
pub fn would_be_duplicates(first_id: &str, second_id: &str) -> bool {
    bytes::would_be_duplicates(first_id.as_bytes(), second_id.as_bytes())
}

/// The ASCII digits of `input`, in order; every other character is dropped.
#[must_use]
pub fn sanitise(input: &str) -> String {
    bytes::sanitise(input.as_bytes())
}
