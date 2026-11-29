//! The YYMMDD date of birth in an identity number.

use std::sync::LazyLock;

use stringmanipulation::{DateFormat, DateFormatError, bytes};

/// PHP's `'Ymd'`, read once.
static YEAR_MONTH_DAY: LazyLock<Result<DateFormat, DateFormatError>> =
    LazyLock::new(|| DateFormat::new("Ymd"));

/// The centuries a two-digit year can belong to. The 13-digit system was introduced in 1980
/// and also covered people born in the 1800s.
const CENTURIES: [&[u8]; 3] = [b"18", b"19", b"20"];

/// Checks whether a YYMMDD string is a calendar date in at least one possible century.
///
/// PHP checks `ctype_digit()` first, because its date parser throws on a NUL byte. The Rust
/// date check returns `false` for one, and its round trip already requires the century plus the
/// date to be exactly eight digits, so no guard is needed here.
pub(crate) fn is_valid(date: &[u8]) -> bool {
    YEAR_MONTH_DAY.as_ref().is_ok_and(|format| {
        CENTURIES.iter().any(|century| {
            let mut full = century.to_vec();
            full.extend_from_slice(date);
            bytes::is_valid_date(&full, format)
        })
    })
}

#[cfg(test)]
mod tests {
    use super::is_valid;

    /// A date is valid when any of the three centuries makes it a calendar date.
    #[test]
    fn accepts_a_date_in_any_century() {
        // 29 February 96 is a leap day in 1896 and 1996; 00 is one in 2000, though not in 1800
        // or 1900; 01 is one in no century.
        assert!(is_valid(b"960229"));
        assert!(is_valid(b"000229"));
        assert!(!is_valid(b"010229"));
        // 31 December 1899, 1999 and 2099 all exist.
        assert!(is_valid(b"991231"));
    }

    /// Anything but six digits forming a date is rejected, a NUL byte included.
    #[test]
    fn rejects_non_dates() {
        for date in [
            &b""[..],
            b"8001",
            b"8001011",
            b"800132",
            b"801301",
            b"80\x000101",
            b"a80101",
        ] {
            assert!(!is_valid(date), "{date:?}");
        }
    }
}
