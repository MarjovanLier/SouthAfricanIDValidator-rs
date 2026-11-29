//! Port of the PHP test `tests/Unit/ConvertLegacyToModernDigitsTest.php`: conversion for every
//! legacy race indicator and every citizenship digit.

use super::convert_legacy_to_modern::calculate_luhn_checksum;
use crate::{ModernIndicator, Validity, convert_legacy_to_modern, luhn_id_validate};

/// PHP's `legacyRaceIndicatorProvider`: the label, the first 11 digits and the race indicator.
const LEGACY_RACE_INDICATORS: &[(&str, &str, &str)] = &[
    ("White", "80010150090", "0"),
    ("Cape Coloured", "80010150090", "1"),
    ("Malay", "80010150090", "2"),
    ("Griqua", "80010150090", "3"),
    ("Chinese", "80010150090", "4"),
    ("Indian", "80010150090", "5"),
    ("Other Asian", "80010150090", "6"),
    ("Other Coloured", "80010150090", "7"),
];

/// PHP's `citizenshipProvider`: the label and the citizenship digit.
const CITIZENSHIPS: &[(&str, &str)] = &[
    ("South African citizen", "0"),
    ("Permanent resident", "1"),
    ("Refugee", "2"),
];

/// Each legacy race indicator becomes 8 and the result validates.
#[test]
fn convert_all_legacy_race_indicators() {
    for &(label, base_id, race_indicator) in LEGACY_RACE_INDICATORS {
        let id_without_checksum = format!("{base_id}{race_indicator}");
        let legacy_id = format!(
            "{id_without_checksum}{}",
            calculate_luhn_checksum(&id_without_checksum)
        );

        let result = convert_legacy_to_modern(&legacy_id, ModernIndicator::Unspecified)
            .unwrap_or_else(|| {
                panic!(
                    "{label}: convertLegacyToModern should return a string for valid legacy ID with race indicator {race_indicator}"
                )
            });

        assert!(
            result.starts_with(base_id),
            "{label}: The first 11 digits should remain unchanged"
        );
        assert_eq!(
            result.get(11..12),
            Some("8"),
            "{label}: Race indicator {race_indicator} should be changed to 8"
        );
        assert_eq!(
            luhn_id_validate(&result),
            Validity::Valid,
            "{label}: The converted ID with original race indicator {race_indicator} should pass Luhn validation"
        );
    }
}

/// The citizenship digit is kept, the race indicator becomes 8 and the result validates.
#[test]
fn convert_with_different_citizenship_statuses() {
    for &(label, citizenship) in CITIZENSHIPS {
        let base_id = format!("8001015009{citizenship}0");
        let legacy_id = format!("{base_id}{}", calculate_luhn_checksum(&base_id));

        let result = convert_legacy_to_modern(&legacy_id, ModernIndicator::Unspecified)
            .unwrap_or_else(|| {
                panic!(
                    "{label}: convertLegacyToModern should return a string for ID with citizenship {citizenship}"
                )
            });

        assert_eq!(
            result.get(10..11),
            Some(citizenship),
            "{label}: Citizenship digit should remain unchanged"
        );
        assert_eq!(
            result.get(11..12),
            Some("8"),
            "{label}: Race indicator should be changed to 8"
        );
        assert_eq!(
            luhn_id_validate(&result),
            Validity::Valid,
            "{label}: The converted ID with citizenship {citizenship} should pass Luhn validation"
        );
    }
}
