//! The same functions as the crate root, for bytes.
//!
//! PHP strings are bytes, so PHP accepts input that is not valid UTF-8. These functions do too,
//! and give PHP's result for it byte for byte; the functions at the crate root call them.

use std::borrow::Cow;
use std::collections::HashSet;
use std::hash::Hash;

use crate::date_of_birth;
use crate::digit::Digit;
use crate::enums::{Citizenship, Gender, ModernIndicator, RaceIndicator};
use crate::identity_number::IdentityNumber;
use crate::luhn;
use crate::result::{DateComponents, IdValidationResult, Validity};

/// Checks an identity number: 13 digits once every other byte is removed, a citizenship digit
/// of 0, 1 or 2, a valid date of birth and a valid Luhn checksum.
///
/// ```
/// use south_african_id_validator::{Validity, bytes};
///
/// assert_eq!(bytes::luhn_id_validate(b"800101 5009 087"), Validity::Valid);
/// assert_eq!(bytes::luhn_id_validate(b"8001015009\xFF087"), Validity::Valid);
/// ```
#[must_use]
pub fn luhn_id_validate(number: &[u8]) -> Validity {
    IdentityNumber::from_input(number).map_or(Validity::Invalid, IdentityNumber::validate)
}

/// Checks whether a YYMMDD string is a date in the 1800s, 1900s or 2000s.
#[must_use]
pub fn is_valid_id_date(date: &[u8]) -> bool {
    date_of_birth::is_valid(date)
}

/// Converts a valid legacy number (race indicator 0 to 7) to the modern format.
///
/// The check digit is recalculated; a valid modern number comes back unchanged and borrowed,
/// and an invalid one gives `None`. The race indicator is read at byte 12 of the raw input and the first 11 raw bytes are
/// copied, as PHP does, so formatting characters there change the result. See the crate
/// documentation for examples.
#[must_use]
pub fn convert_legacy_to_modern(
    legacy_id: &[u8],
    modern_indicator: ModernIndicator,
) -> Option<Cow<'_, [u8]>> {
    if !luhn_id_validate(legacy_id).is_valid() {
        return None;
    }

    let is_legacy = legacy_id
        .get(11)
        .and_then(|&byte| Digit::from_ascii(byte))
        .is_some_and(|digit| RaceIndicator::from_digit_value(digit).is_legacy());
    if !is_legacy {
        return Some(Cow::Borrowed(legacy_id));
    }

    // A valid number has 13 digits, so the raw input has at least 13 bytes.
    let mut modern = legacy_id.get(..11)?.to_vec();
    modern.push(modern_indicator.ascii());
    let check = luhn::check_digit(&modern);
    modern.push(b'0' + check);

    Some(Cow::Owned(modern))
}

/// Decodes a valid number into all its fields; any number that is not valid gives
/// [`IdValidationResult::invalid`].
#[must_use]
pub fn extract_info(id_number: &[u8]) -> IdValidationResult {
    let Some(number) = IdentityNumber::from_input(id_number) else {
        return IdValidationResult::invalid();
    };

    if !number.validate().is_valid() {
        return IdValidationResult::invalid();
    }

    IdValidationResult::new(
        true,
        number.date_components(),
        Some(number.gender()),
        number.citizenship(),
        Some(number.race_indicator()),
    )
}

/// The year, month and day digits of a 13-digit number, when they form a valid date. The
/// rest of the number is not validated.
#[must_use]
pub fn extract_date_components(id_number: &[u8]) -> Option<DateComponents> {
    IdentityNumber::from_input(id_number).and_then(IdentityNumber::date_components)
}

/// The gender of a 13-digit number. The number is not validated.
#[must_use]
pub fn extract_gender(id_number: &[u8]) -> Option<Gender> {
    IdentityNumber::from_input(id_number).map(IdentityNumber::gender)
}

/// The citizenship status of a 13-digit number, or `None` for digits 3 to 9. The number is
/// not validated.
#[must_use]
pub fn extract_citizenship(id_number: &[u8]) -> Option<Citizenship> {
    IdentityNumber::from_input(id_number).and_then(IdentityNumber::citizenship)
}

/// Whether a 13-digit number has a legacy race indicator (0 to 7). The number is not
/// validated.
#[must_use]
pub fn is_legacy_id(id_number: &[u8]) -> bool {
    IdentityNumber::from_input(id_number).is_some_and(|number| number.race_indicator().is_legacy())
}

/// Validates many numbers. The result has one entry per distinct input, in the order each
/// first appears, as PHP's array keyed by the input does.
#[must_use]
pub fn batch_validate<'a>(
    id_numbers: impl IntoIterator<Item = &'a [u8]>,
) -> Vec<(&'a [u8], Validity)> {
    validate_distinct(id_numbers)
}

/// Validates each distinct input once, keeping the order of first appearance; shared by both
/// `batch_validate` functions.
pub(crate) fn validate_distinct<T>(id_numbers: impl IntoIterator<Item = T>) -> Vec<(T, Validity)>
where
    T: AsRef<[u8]> + Copy + Eq + Hash,
{
    let mut seen = HashSet::new();

    id_numbers
        .into_iter()
        .filter(|id_number| seen.insert(*id_number))
        .map(|id_number| (id_number, luhn_id_validate(id_number.as_ref())))
        .collect()
}

/// Whether two 13-digit numbers share the first 11 digits (date, sequence and citizenship).
/// Two such numbers need race indicators 8 and 9 to be told apart. Neither is validated.
#[must_use]
pub fn would_be_duplicates(first_id: &[u8], second_id: &[u8]) -> bool {
    IdentityNumber::from_input(first_id)
        .zip(IdentityNumber::from_input(second_id))
        .is_some_and(|(first, second)| first.shares_first_eleven_digits_with(second))
}

/// The ASCII digits of `input`, in order; every other byte is dropped, so a non-ASCII character
/// never yields a digit.
///
/// ```
/// assert_eq!(south_african_id_validator::bytes::sanitise(b"80-01 01\xFF5"), "8001015");
/// ```
#[must_use]
pub fn sanitise(input: &[u8]) -> String {
    input
        .iter()
        .filter(|byte| byte.is_ascii_digit())
        .map(|&byte| char::from(byte))
        .collect()
}

#[cfg(kani)]
mod proofs {
    use super::convert_legacy_to_modern;
    use crate::enums::ModernIndicator;

    /// The date check, which the stringmanipulation crate proves and tests on its own, as any
    /// result: the proofs then hold whatever a date check answers.
    fn any_date(_date: &[u8]) -> bool {
        kani::any()
    }

    /// For any `N` bytes and either indicator, conversion never panics, nor the validation it
    /// runs first; a converted number is the input's first 11 bytes, the indicator and a check
    /// digit. A separate harness for the extraction functions as well ran past 900 s: it parses
    /// the same input five times, and the parsing proof in `identity_number` covers those reads.
    fn conversion_never_panics<const N: usize>() {
        let input: [u8; N] = kani::any();
        let indicator = if kani::any() {
            ModernIndicator::Unspecified
        } else {
            ModernIndicator::Unknown
        };

        if let Some(modern) = convert_legacy_to_modern(&input, indicator) {
            assert!(modern.len() >= 13);
            assert_eq!(&modern[..11], &input[..11]);
        }
    }

    /// Writes one proof per input length. A fixed length keeps every slice and `Vec` concrete
    /// in size, which a symbolic length does not: it passed 2 GB of solver memory at 15 bytes.
    macro_rules! per_length {
        ($check:ident: $($name:ident = $length:literal;)+) => {
            $(
                #[doc = concat!("`", stringify!($check), "` for ", stringify!($length), " bytes.")]
                #[kani::proof]
                #[kani::unwind(16)]
                #[kani::solver(kissat)]
                #[kani::stub(crate::date_of_birth::is_valid, any_date)]
                fn $name() {
                    $check::<$length>();
                }
            )+
        };
    }

    per_length! {
        conversion_never_panics:
        conversion_never_panics_12 = 12;
        conversion_never_panics_13 = 13;
        conversion_never_panics_14 = 14;
    }
}
