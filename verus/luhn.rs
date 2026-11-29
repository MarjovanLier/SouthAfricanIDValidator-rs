//! Source: src/luhn.rs
//!
//! Verus proofs of the Luhn arithmetic: `doubled` gives the digit sum of twice a digit, and
//! `complement` gives the one digit that makes a weighted sum divisible by 10. The Kani proofs
//! cover whole numbers up to a stated length; these state the two steps for every input they
//! take. Verus cannot build the crate, and adding `vstd` would give the crate a dependency, so
//! this file holds copies: each function body is the source body line for line, under a Verus
//! signature with `requires` and `ensures`. The cargo test `verus_copies_match_the_source`
//! fails when a copied body differs from `src/luhn.rs`.
//!
//! Run with `scripts/prove.sh verus`, which caps memory and time.

use vstd::prelude::*;

verus! {

/// The sum of the decimal digits of a number below 100.
pub open spec fn digit_sum(number: int) -> int {
    number / 10 + number % 10
}

/// Doubling a digit and adding the digits of the result, which Luhn does for every second
/// digit: the result is the digit sum of twice the digit, and is itself a digit.
fn doubled(digit: u8) -> (result: u8)
    requires
        digit <= 9,
    ensures
        result == digit_sum(2 * digit as int),
        result <= 9,
{
    if digit >= 5 {
        (digit * 2) - 9
    } else {
        digit * 2
    }
}

/// The check digit for a weighted sum: a digit, and the only one that makes the sum plus the
/// digit divisible by 10.
fn complement(sum: u8) -> (check: u8)
    requires
        sum <= 9,
    ensures
        check <= 9,
        (sum + check) % 10 == 0,
        forall|other: int| 0 <= other <= 9 && #[trigger] ((sum + other) % 10) == 0 ==> other == check,
{
    (10 - sum) % 10
}

} // verus!
