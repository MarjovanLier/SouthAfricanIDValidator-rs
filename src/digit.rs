//! One ASCII decimal digit, as a type with exactly ten values.
//!
//! An identity number is held as thirteen of these, so every lookup by digit (citizenship, race
//! indicator) is an exhaustive `match` with no fallback arm that could never run.

/// One of the ASCII digits `0` to `9`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Digit {
    /// `0`.
    Zero,
    /// `1`.
    One,
    /// `2`.
    Two,
    /// `3`.
    Three,
    /// `4`.
    Four,
    /// `5`.
    Five,
    /// `6`.
    Six,
    /// `7`.
    Seven,
    /// `8`.
    Eight,
    /// `9`.
    Nine,
}

impl Digit {
    /// The digit an ASCII byte holds, or `None` for any other byte (multibyte UTF-8 bytes
    /// included, so a non-ASCII character never yields a digit).
    pub(crate) const fn from_ascii(byte: u8) -> Option<Self> {
        match byte {
            b'0' => Some(Self::Zero),
            b'1' => Some(Self::One),
            b'2' => Some(Self::Two),
            b'3' => Some(Self::Three),
            b'4' => Some(Self::Four),
            b'5' => Some(Self::Five),
            b'6' => Some(Self::Six),
            b'7' => Some(Self::Seven),
            b'8' => Some(Self::Eight),
            b'9' => Some(Self::Nine),
            _ => None,
        }
    }

    /// The numeric value, 0 to 9.
    pub(crate) const fn value(self) -> u8 {
        match self {
            Self::Zero => 0,
            Self::One => 1,
            Self::Two => 2,
            Self::Three => 3,
            Self::Four => 4,
            Self::Five => 5,
            Self::Six => 6,
            Self::Seven => 7,
            Self::Eight => 8,
            Self::Nine => 9,
        }
    }

    /// The ASCII byte, `b'0'` to `b'9'`.
    pub(crate) const fn ascii(self) -> u8 {
        match self {
            Self::Zero => b'0',
            Self::One => b'1',
            Self::Two => b'2',
            Self::Three => b'3',
            Self::Four => b'4',
            Self::Five => b'5',
            Self::Six => b'6',
            Self::Seven => b'7',
            Self::Eight => b'8',
            Self::Nine => b'9',
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Digit;

    /// Every ASCII digit maps to the digit with its value and back to the same byte.
    #[test]
    fn every_ascii_digit_round_trips() {
        for byte in b'0'..=b'9' {
            let digit = Digit::from_ascii(byte).unwrap();
            assert_eq!(digit.ascii(), byte);
            assert_eq!(digit.value(), byte - b'0');
        }
    }

    /// No other byte is a digit, including the bytes of multibyte characters.
    #[test]
    fn no_other_byte_is_a_digit() {
        for byte in (0..=u8::MAX).filter(|byte| !byte.is_ascii_digit()) {
            assert_eq!(Digit::from_ascii(byte), None, "byte {byte:#04x}");
        }
    }
}

#[cfg(kani)]
mod proofs {
    use super::Digit;

    /// `from_ascii` accepts exactly the ten ASCII digits, and `ascii` and `value` invert it.
    #[kani::proof]
    fn from_ascii_accepts_exactly_the_digits() {
        let byte: u8 = kani::any();
        match Digit::from_ascii(byte) {
            Some(digit) => {
                assert!(byte.is_ascii_digit());
                assert_eq!(digit.ascii(), byte);
                assert_eq!(digit.value(), byte - b'0');
            }
            None => assert!(!byte.is_ascii_digit()),
        }
    }
}
