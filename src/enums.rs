//! The fields an identity number encodes: gender, citizenship and race indicator.
//!
//! Each `value()` is the PHP enum's backing string, so a result serialises the same in both
//! libraries.

use std::fmt;

use crate::digit::Digit;

/// The gender that the sequence number (digits 7 to 10) encodes: 0000-4999 female, 5000-9999
/// male.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Gender {
    /// Sequence numbers below 5000.
    Female,
    /// Sequence numbers from 5000.
    Male,
}

impl Gender {
    /// The gender for a sequence number. Every number below 5000 is female, negative ones
    /// included, and every other number is male, as in PHP.
    ///
    /// ```
    /// use south_african_id_validator::Gender;
    ///
    /// assert_eq!(Gender::from_sequence_number(4999), Gender::Female);
    /// assert_eq!(Gender::from_sequence_number(5000), Gender::Male);
    /// ```
    #[must_use]
    pub const fn from_sequence_number(sequence_number: i64) -> Self {
        if sequence_number < 5000 {
            Self::Female
        } else {
            Self::Male
        }
    }

    /// The PHP enum's backing value: `"female"` or `"male"`.
    #[must_use]
    pub const fn value(self) -> &'static str {
        match self {
            Self::Female => "female",
            Self::Male => "male",
        }
    }
}

/// The citizenship status that the 11th digit encodes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Citizenship {
    /// Digit 0.
    SouthAfricanCitizen,
    /// Digit 1.
    PermanentResident,
    /// Digit 2.
    Refugee,
}

impl Citizenship {
    /// The status for a one-character digit string, or `None` for any other string (digits 3
    /// to 9, letters, `"00"`, `""`).
    ///
    /// ```
    /// use south_african_id_validator::Citizenship;
    ///
    /// assert_eq!(Citizenship::from_digit("1"), Some(Citizenship::PermanentResident));
    /// assert_eq!(Citizenship::from_digit("3"), None);
    /// ```
    #[must_use]
    pub fn from_digit(digit: &str) -> Option<Self> {
        single_digit(digit).and_then(Self::from_digit_value)
    }

    /// The status for a digit of an identity number.
    pub(crate) const fn from_digit_value(digit: Digit) -> Option<Self> {
        match digit {
            Digit::Zero => Some(Self::SouthAfricanCitizen),
            Digit::One => Some(Self::PermanentResident),
            Digit::Two => Some(Self::Refugee),
            Digit::Three
            | Digit::Four
            | Digit::Five
            | Digit::Six
            | Digit::Seven
            | Digit::Eight
            | Digit::Nine => None,
        }
    }

    /// The PHP enum's backing value, such as `"south_african_citizen"`.
    #[must_use]
    pub const fn value(self) -> &'static str {
        match self {
            Self::SouthAfricanCitizen => "south_african_citizen",
            Self::PermanentResident => "permanent_resident",
            Self::Refugee => "refugee",
        }
    }
}

/// The race indicator that the 12th digit encodes: 0 to 7 in the legacy format, 8 or 9 since
/// 1994.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RaceIndicator {
    /// Digit 0.
    White,
    /// Digit 1.
    CapeColoured,
    /// Digit 2.
    Malay,
    /// Digit 3.
    Griqua,
    /// Digit 4.
    Chinese,
    /// Digit 5.
    Indian,
    /// Digit 6.
    OtherAsian,
    /// Digit 7.
    OtherColoured,
    /// Digit 8, the modern default.
    Unspecified,
    /// Digit 9.
    Unknown,
}

impl RaceIndicator {
    /// Every indicator, in digit order, as PHP's `RaceIndicator::cases()`.
    pub const ALL: [Self; 10] = [
        Self::White,
        Self::CapeColoured,
        Self::Malay,
        Self::Griqua,
        Self::Chinese,
        Self::Indian,
        Self::OtherAsian,
        Self::OtherColoured,
        Self::Unspecified,
        Self::Unknown,
    ];

    /// The indicator for a one-character digit string, or `None` for any other string.
    ///
    /// ```
    /// use south_african_id_validator::RaceIndicator;
    ///
    /// assert_eq!(RaceIndicator::from_digit("8"), Some(RaceIndicator::Unspecified));
    /// assert_eq!(RaceIndicator::from_digit("10"), None);
    /// ```
    #[must_use]
    pub fn from_digit(digit: &str) -> Option<Self> {
        single_digit(digit).map(Self::from_digit_value)
    }

    /// The indicator for a digit of an identity number; every digit has one.
    pub(crate) const fn from_digit_value(digit: Digit) -> Self {
        match digit {
            Digit::Zero => Self::White,
            Digit::One => Self::CapeColoured,
            Digit::Two => Self::Malay,
            Digit::Three => Self::Griqua,
            Digit::Four => Self::Chinese,
            Digit::Five => Self::Indian,
            Digit::Six => Self::OtherAsian,
            Digit::Seven => Self::OtherColoured,
            Digit::Eight => Self::Unspecified,
            Digit::Nine => Self::Unknown,
        }
    }

    /// The PHP enum's backing value, such as `"cape_coloured"`.
    #[must_use]
    pub const fn value(self) -> &'static str {
        match self {
            Self::White => "white",
            Self::CapeColoured => "cape_coloured",
            Self::Malay => "malay",
            Self::Griqua => "griqua",
            Self::Chinese => "chinese",
            Self::Indian => "indian",
            Self::OtherAsian => "other_asian",
            Self::OtherColoured => "other_coloured",
            Self::Unspecified => "unspecified",
            Self::Unknown => "unknown",
        }
    }

    /// A description for display, such as `"Cape Coloured"` or `"Unspecified (post-1994)"`.
    #[must_use]
    pub const fn description(self) -> &'static str {
        match self {
            Self::White => "White",
            Self::CapeColoured => "Cape Coloured",
            Self::Malay => "Malay",
            Self::Griqua => "Griqua",
            Self::Chinese => "Chinese",
            Self::Indian => "Indian",
            Self::OtherAsian => "Other Asian",
            Self::OtherColoured => "Other Coloured",
            Self::Unspecified => "Unspecified (post-1994)",
            Self::Unknown => "Unknown/Not documented",
        }
    }

    /// Whether this is a legacy indicator (digits 0 to 7) rather than a modern one (8 or 9).
    #[must_use]
    pub const fn is_legacy(self) -> bool {
        match self {
            Self::White
            | Self::CapeColoured
            | Self::Malay
            | Self::Griqua
            | Self::Chinese
            | Self::Indian
            | Self::OtherAsian
            | Self::OtherColoured => true,
            Self::Unspecified | Self::Unknown => false,
        }
    }
}

/// The modern race indicator that [`convert_legacy_to_modern`](crate::convert_legacy_to_modern)
/// writes: 8 by default, or 9, which is used administratively to keep two numbers apart.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ModernIndicator {
    /// Digit 8.
    #[default]
    Unspecified,
    /// Digit 9.
    Unknown,
}

impl ModernIndicator {
    /// The ASCII digit this indicator writes.
    pub(crate) const fn ascii(self) -> u8 {
        match self {
            Self::Unspecified => b'8',
            Self::Unknown => b'9',
        }
    }
}

/// The error for a modern indicator that is not 8 or 9; PHP returns `null` for one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct InvalidModernIndicator {
    /// The rejected value.
    pub value: i64,
}

impl fmt::Display for InvalidModernIndicator {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "the modern race indicator {} is not 8 or 9",
            self.value
        )
    }
}

impl std::error::Error for InvalidModernIndicator {}

impl TryFrom<i64> for ModernIndicator {
    type Error = InvalidModernIndicator;

    /// Reads PHP's `$modernIndicator` argument: 8 or 9.
    ///
    /// ```
    /// use south_african_id_validator::{InvalidModernIndicator, ModernIndicator};
    ///
    /// assert_eq!(ModernIndicator::try_from(9), Ok(ModernIndicator::Unknown));
    /// assert_eq!(ModernIndicator::try_from(7), Err(InvalidModernIndicator { value: 7 }));
    /// ```
    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            8 => Ok(Self::Unspecified),
            9 => Ok(Self::Unknown),
            _ => Err(InvalidModernIndicator { value }),
        }
    }
}

/// The digit in a string of exactly one ASCII digit.
const fn single_digit(text: &str) -> Option<Digit> {
    match *text.as_bytes() {
        [byte] => Digit::from_ascii(byte),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{Citizenship, Gender, InvalidModernIndicator, ModernIndicator, RaceIndicator};

    /// `ALL` is in digit order, and each digit string maps to its indicator.
    #[test]
    fn race_indicators_are_in_digit_order() {
        for (digit, indicator) in ('0'..='9').zip(RaceIndicator::ALL) {
            assert_eq!(
                RaceIndicator::from_digit(&digit.to_string()),
                Some(indicator)
            );
        }
    }

    /// The modern indicators write 8 and 9, and 8 is the default.
    #[test]
    fn modern_indicators() {
        assert_eq!(ModernIndicator::default(), ModernIndicator::Unspecified);
        assert_eq!(ModernIndicator::Unspecified.ascii(), b'8');
        assert_eq!(ModernIndicator::Unknown.ascii(), b'9');
        assert_eq!(
            ModernIndicator::try_from(8),
            Ok(ModernIndicator::Unspecified)
        );
        assert_eq!(
            ModernIndicator::try_from(-8),
            Err(InvalidModernIndicator { value: -8 })
        );
        assert_eq!(
            InvalidModernIndicator { value: 10 }.to_string(),
            "the modern race indicator 10 is not 8 or 9"
        );
    }

    /// The backing values are PHP's.
    #[test]
    fn values_are_php_backing_values() {
        assert_eq!(Gender::Female.value(), "female");
        assert_eq!(Gender::Male.value(), "male");
        assert_eq!(Citizenship::Refugee.value(), "refugee");
        assert_eq!(RaceIndicator::OtherAsian.value(), "other_asian");
    }
}

#[cfg(kani)]
mod proofs {
    use super::{Citizenship, Gender, RaceIndicator};
    use crate::digit::Digit;

    /// Every sequence number below 5000 is female and every other one male.
    #[kani::proof]
    fn gender_boundary_is_5000() {
        let sequence_number: i64 = kani::any();
        assert_eq!(
            Gender::from_sequence_number(sequence_number) == Gender::Female,
            sequence_number < 5000
        );
    }

    /// Every ASCII digit has a race indicator, digits 0 to 7 are legacy and 8 and 9 modern;
    /// digits 0 to 2 have a citizenship and 3 to 9 none.
    #[kani::proof]
    fn every_digit_maps_to_an_indicator() {
        let byte: u8 = kani::any();
        kani::assume(byte.is_ascii_digit());
        let Some(digit) = Digit::from_ascii(byte) else {
            panic!("an ASCII digit is a Digit");
        };

        let indicator = RaceIndicator::from_digit_value(digit);
        assert_eq!(indicator.is_legacy(), byte <= b'7');
        assert_eq!(Citizenship::from_digit_value(digit).is_some(), byte <= b'2');
    }
}
