//! A sanitised 13-digit identity number (YYMMDDSSSSCAZ) and the fields it encodes.

use crate::date_of_birth;
use crate::digit::Digit;
use crate::enums::{Citizenship, Gender, RaceIndicator};
use crate::luhn;
use crate::result::{DateComponents, Validity};

/// The 13 digits of an identity number: date of birth (6), sequence (4), citizenship (1),
/// race indicator (1) and check digit (1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct IdentityNumber([Digit; 13]);

impl IdentityNumber {
    /// The digits of `input` with every other byte removed, when exactly 13 remain.
    pub(crate) fn from_input(input: &[u8]) -> Option<Self> {
        let mut digits = [Digit::Zero; 13];
        let mut count = 0;
        for digit in input.iter().copied().filter_map(Digit::from_ascii) {
            // A 14th digit has no slot, so the input is not an identity number.
            *digits.get_mut(count)? = digit;
            count += 1;
        }

        (count == 13).then_some(Self(digits))
    }

    /// The 13 digits as ASCII.
    fn ascii(self) -> [u8; 13] {
        self.0.map(Digit::ascii)
    }

    /// The YYMMDD digits as ASCII.
    const fn date(self) -> [u8; 6] {
        let [
            year_tens,
            year_units,
            month_tens,
            month_units,
            day_tens,
            day_units,
            ..,
        ] = self.0;

        [
            year_tens.ascii(),
            year_units.ascii(),
            month_tens.ascii(),
            month_units.ascii(),
            day_tens.ascii(),
            day_units.ascii(),
        ]
    }

    /// Checks the citizenship digit, then the date of birth and the Luhn checksum.
    ///
    /// An invalid citizenship digit is its own outcome (PHP `null`), and the date and checksum
    /// are not checked then.
    pub(crate) fn validate(self) -> Validity {
        if self.citizenship().is_none() {
            return Validity::InvalidCitizenship;
        }

        if date_of_birth::is_valid(&self.date()) && luhn::is_valid(self.ascii()) {
            Validity::Valid
        } else {
            Validity::Invalid
        }
    }

    /// The year, month and day digits, when they form a valid date.
    pub(crate) fn date_components(self) -> Option<DateComponents> {
        let [
            year_tens,
            year_units,
            month_tens,
            month_units,
            day_tens,
            day_units,
        ] = self.date();
        let pair = |tens: u8, units: u8| String::from_iter([char::from(tens), char::from(units)]);

        date_of_birth::is_valid(&self.date()).then(|| {
            DateComponents::new(
                pair(year_tens, year_units),
                pair(month_tens, month_units),
                pair(day_tens, day_units),
            )
        })
    }

    /// The gender that the sequence number (digits 7 to 10) encodes.
    pub(crate) fn gender(self) -> Gender {
        let [.., first, second, third, fourth, _, _, _] = self.0;
        let sequence_number = [first, second, third, fourth]
            .into_iter()
            .fold(0_u16, |number, digit| {
                number * 10 + u16::from(digit.value())
            });

        Gender::from_sequence_number(i64::from(sequence_number))
    }

    /// The citizenship status that the 11th digit encodes, or `None` for digits 3 to 9.
    pub(crate) const fn citizenship(self) -> Option<Citizenship> {
        let [.., citizenship, _, _] = self.0;

        Citizenship::from_digit_value(citizenship)
    }

    /// The race indicator that the 12th digit encodes; every digit has one.
    pub(crate) const fn race_indicator(self) -> RaceIndicator {
        let [.., race_indicator, _] = self.0;

        RaceIndicator::from_digit_value(race_indicator)
    }

    /// Whether both numbers have the same first 11 digits (date, sequence and citizenship).
    pub(crate) fn shares_first_eleven_digits_with(self, other: Self) -> bool {
        self.0
            .iter()
            .zip(other.0.iter())
            .take(11)
            .all(|(digit, other_digit)| digit == other_digit)
    }
}

#[cfg(test)]
mod tests {
    use super::IdentityNumber;
    use crate::enums::{Citizenship, Gender, RaceIndicator};
    use crate::result::Validity;

    /// Every byte that is not an ASCII digit is dropped; exactly 13 digits must remain.
    #[test]
    fn keeps_only_ascii_digits() {
        assert!(IdentityNumber::from_input(b"800101 5009 087").is_some());
        assert!(IdentityNumber::from_input("8\u{FF10}001015009087".as_bytes()).is_some());
        assert!(IdentityNumber::from_input(b"800101500908").is_none());
        assert!(IdentityNumber::from_input(b"80010150090870").is_none());
    }

    /// The fields of a known number.
    #[test]
    fn decodes_the_fields() {
        let number = IdentityNumber::from_input(b"8001015009087").unwrap();
        assert_eq!(number.validate(), Validity::Valid);
        assert_eq!(number.gender(), Gender::Male);
        assert_eq!(number.citizenship(), Some(Citizenship::SouthAfricanCitizen));
        assert_eq!(number.race_indicator(), RaceIndicator::Unspecified);
        let date = number.date_components().unwrap();
        assert_eq!((date.year(), date.month(), date.day()), ("80", "01", "01"));
    }

    /// Sequence 4999 is female and 5000 male, whatever the digits after the first.
    #[test]
    fn sequence_boundary() {
        assert_eq!(
            IdentityNumber::from_input(b"8001014999087")
                .unwrap()
                .gender(),
            Gender::Female
        );
        assert_eq!(
            IdentityNumber::from_input(b"8001015000087")
                .unwrap()
                .gender(),
            Gender::Male
        );
    }

    /// Only the first 11 digits count for a possible duplicate.
    #[test]
    fn compares_the_first_eleven_digits() {
        let number = IdentityNumber::from_input(b"8001015009087").unwrap();
        let modern = IdentityNumber::from_input(b"8001015009095").unwrap();
        let other = IdentityNumber::from_input(b"8001015009187").unwrap();
        assert!(number.shares_first_eleven_digits_with(modern));
        assert!(!number.shares_first_eleven_digits_with(other));
    }
}

#[cfg(kani)]
mod proofs {
    use super::IdentityNumber;
    use crate::enums::Gender;

    /// For any 14 bytes, parsing never panics, and a parsed number's fields are consistent: the
    /// gender follows the first sequence digit. A fixed length keeps the digit `Vec` concrete in
    /// size; the conversion and extraction proofs in `bytes` cover 12 and 13 bytes as well.
    #[kani::proof]
    #[kani::unwind(16)]
    #[kani::solver(kissat)]
    fn parsing_never_panics() {
        let input: [u8; 14] = kani::any();

        if let Some(number) = IdentityNumber::from_input(&input) {
            let first_sequence_digit = number.ascii()[6];
            assert_eq!(
                number.gender() == Gender::Male,
                first_sequence_digit >= b'5'
            );
            let _ = number.citizenship();
            let _ = number.race_indicator();
        }
    }
}
