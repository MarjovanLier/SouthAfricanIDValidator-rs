//! Port of the PHP test `tests/Unit/BatchValidateKeysTest.php`: `batch_validate` keys its
//! results by each identity number exactly as given.

use crate::{Validity, batch_validate};

/// The input keys are dropped and each result is keyed by its identity number.
#[test]
fn input_keys_are_replaced_by_id_numbers() {
    // PHP passed the keys 'first' and 'second' and got int keys back; a Rust iterator has no
    // keys, and the result key is the input string.
    let results = batch_validate(["8001015009087", "8001015009088"]);

    assert_eq!(
        results,
        [
            ("8001015009087", Validity::Valid),
            ("8001015009088", Validity::Invalid),
        ]
    );
}

/// The same number in two formats gives two entries, because the key is the raw input.
#[test]
fn formatted_duplicates_give_separate_entries() {
    let results = batch_validate(["8001015009087", "800101 5009 087"]);

    assert_eq!(
        results,
        [
            ("8001015009087", Validity::Valid),
            ("800101 5009 087", Validity::Valid),
        ]
    );
}

/// A valid number given as an int is skipped, because only strings are validated.
#[test]
fn valid_id_as_int_is_skipped() {
    // PHP also passed the int 8001015009087, which it skips; Rust cannot pass a non-string,
    // so only the string is given.
    let results = batch_validate(["8001015009095"]);

    assert_eq!(results, [("8001015009095", Validity::Valid)]);
}
