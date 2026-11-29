//! Ports the PHP `ComplianceValidationLocaleTest`: the validator behaves the same in every
//! locale.

use south_african_id_validator::{Validity, luhn_id_validate};

/// The locales that the PHP test switches to.
const LOCALES: [&str; 6] = ["en_US", "en_GB", "af_ZA", "zu_ZA", "fr_FR", "de_DE"];

/// A valid number validates under the current locale and under each listed locale.
#[test]
fn cross_border_compliance() {
    let valid_id = "8001015009087";

    assert_eq!(
        luhn_id_validate(valid_id),
        Validity::Valid,
        "Validator must accept a valid ID under the current locale"
    );

    // PHP calls setlocale() before each validation. The Rust standard library has no locale
    // setting and the validator reads none, so each label repeats the validation only.
    for locale in LOCALES {
        assert_eq!(
            luhn_id_validate(valid_id),
            Validity::Valid,
            "Validator must function consistently in locale: {locale} to ensure cross-border compliance"
        );
    }
}
