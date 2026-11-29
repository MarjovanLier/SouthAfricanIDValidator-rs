//! The Luhn checksum (modulus 10) that the last digit of a South African identity number holds.
//!
//! See <https://en.wikipedia.org/wiki/Luhn_algorithm>: every second digit from the right is
//! doubled, 9 is subtracted from a doubled value of 10 or more, and the total must be divisible
//! by 10.

use crate::digit::Digit;

/// Checks whether `number` is one or more ASCII digits that pass the Luhn checksum, its last
/// digit being the check digit.
///
/// An empty string or any byte that is not an ASCII digit gives `false`, as PHP's
/// `ctype_digit()` guard does.
///
/// ```
/// use south_african_id_validator::luhn;
///
/// assert!(luhn::is_valid("8001015009087"));
/// assert!(!luhn::is_valid("8001015009088"));
/// assert!(!luhn::is_valid("8001-015009087"));
/// ```
#[must_use]
pub fn is_valid(number: impl AsRef<[u8]>) -> bool {
    let number = number.as_ref();

    !number.is_empty() && number.iter().all(u8::is_ascii_digit) && weighted_sum(number, 1) == 0
}

/// Calculates the Luhn check digit (0 to 9) for the digits that precede it.
///
/// As PHP's `(int)` cast does, a byte that is not an ASCII digit counts as 0. The legacy to modern
/// conversion relies on this, because it copies the raw input, separators included.
///
/// ```
/// use south_african_id_validator::luhn;
///
/// assert_eq!(luhn::check_digit("800101500908"), 7);
/// ```
#[must_use]
pub fn check_digit(payload: impl AsRef<[u8]>) -> u8 {
    // The check digit will take the rightmost position, so the last payload digit is doubled.
    complement(weighted_sum(payload.as_ref(), 0))
}

/// The digit (0 to 9) that makes a weighted sum (0 to 9) divisible by 10.
const fn complement(sum: u8) -> u8 {
    (10 - sum) % 10
}

/// The sum, modulo 10, of the digits from right to left, doubling each one whose position has
/// the remainder `doubled_parity` modulo 2. Keeping the sum below 10 means no input length can
/// overflow it.
fn weighted_sum(digits: &[u8], doubled_parity: usize) -> u8 {
    digits
        .iter()
        .rev()
        .enumerate()
        .fold(0, |sum, (position, &byte)| {
            let digit = Digit::from_ascii(byte).map_or(0, Digit::value);
            let weighted = if position % 2 == doubled_parity {
                doubled(digit)
            } else {
                digit
            };

            (sum + weighted) % 10
        })
}

/// A doubled digit with its two digits added together: doubling 5 or more gives two digits,
/// and their sum is the doubled value minus 9.
const fn doubled(digit: u8) -> u8 {
    if digit >= 5 {
        (digit * 2) - 9
    } else {
        digit * 2
    }
}

#[cfg(test)]
mod tests {
    use super::{check_digit, doubled, is_valid};

    /// The doubled value of each digit, with its digits added: 0 2 4 6 8 1 3 5 7 9.
    #[test]
    fn doubles_each_digit_as_luhn_does() {
        let doubled_digits: Vec<u8> = (0..=9).map(doubled).collect();
        assert_eq!(doubled_digits, [0, 2, 4, 6, 8, 1, 3, 5, 7, 9]);
    }

    /// The empty string has no check digit, so it is not valid.
    #[test]
    fn empty_is_not_valid() {
        assert!(!is_valid(""));
    }

    /// A single zero passes (the sum is 0) and any other single digit fails.
    #[test]
    fn single_digits() {
        assert!(is_valid("0"));
        for digit in 1..=9_u8 {
            assert!(!is_valid([b'0' + digit]), "{digit}");
        }
    }

    /// Appending the check digit to any payload gives a valid number.
    #[test]
    fn check_digit_completes_a_valid_number() {
        for payload in [
            "",
            "0",
            "7992739871",
            "800101500908",
            "999999999999",
            "123456789012",
        ] {
            let mut number = payload.as_bytes().to_vec();
            number.push(b'0' + check_digit(payload));
            assert!(is_valid(&number), "{payload}");
        }
    }

    /// A non-digit counts as 0 in the check digit, and makes `is_valid` false.
    #[test]
    fn non_digits_count_as_zero_in_the_check_digit() {
        assert_eq!(check_digit("8001-0150090"), check_digit("800100150090"));
        assert!(!is_valid("8001015009 87"));
    }
}

#[cfg(kani)]
mod proofs {
    use super::{check_digit, is_valid};

    /// For every payload of 12 ASCII digits, the payload with its check digit appended is
    /// valid, and every other last digit is not.
    #[kani::proof]
    #[kani::unwind(15)]
    fn the_check_digit_is_the_only_valid_last_digit() {
        let mut number: [u8; 13] = kani::any();
        for byte in &number {
            kani::assume(byte.is_ascii_digit());
        }

        let check = check_digit(&number[..12]);
        assert!(check <= 9);
        number[12] = b'0' + check;
        assert!(is_valid(number));

        let other: u8 = kani::any();
        kani::assume(other <= 9 && other != check);
        number[12] = b'0' + other;
        assert!(!is_valid(number));
    }

    /// For any bytes up to 14 long, neither function panics, and `check_digit` stays in 0-9.
    #[kani::proof]
    #[kani::unwind(16)]
    fn never_panics() {
        let buffer: [u8; 14] = kani::any();
        let length: usize = kani::any();
        kani::assume(length <= 14);
        let bytes = &buffer[..length];

        assert!(check_digit(bytes) <= 9);
        let _ = is_valid(bytes);
    }
}
