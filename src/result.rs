//! The values the validator returns: the three-way validity, the date of birth digits and the
//! decoded identity number.

use crate::enums::{Citizenship, Gender, RaceIndicator};

/// The outcome of [`luhn_id_validate`](crate::luhn_id_validate). PHP returns `true`, `false`
/// and `null` for these.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Validity {
    /// 13 digits with a valid citizenship digit, date of birth and checksum. PHP `true`.
    Valid,
    /// Not 13 digits, or a valid citizenship digit with an invalid date or checksum. PHP `false`.
    Invalid,
    /// 13 digits whose citizenship digit is not 0, 1 or 2; the date and checksum are not
    /// checked. PHP `null`.
    InvalidCitizenship,
}

impl Validity {
    /// Whether the number is valid.
    #[must_use]
    pub const fn is_valid(self) -> bool {
        matches!(self, Self::Valid)
    }
}

/// The two-digit year, month and day of an identity number's date of birth.
///
/// The century is not part of an identity number, so the year has two digits. The fields are
/// strings, as in PHP, and [`DateComponents::new`] takes any strings; the validator only ever
/// makes ones from a valid date.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct DateComponents {
    /// The two-digit year.
    year: String,
    /// The two-digit month.
    month: String,
    /// The two-digit day.
    day: String,
}

impl DateComponents {
    /// Holds the given year, month and day as they are.
    ///
    /// ```
    /// use south_african_id_validator::DateComponents;
    ///
    /// let date = DateComponents::new("80", "01", "15");
    /// assert_eq!((date.year(), date.month(), date.day()), ("80", "01", "15"));
    /// ```
    #[must_use]
    pub fn new(year: impl Into<String>, month: impl Into<String>, day: impl Into<String>) -> Self {
        Self {
            year: year.into(),
            month: month.into(),
            day: day.into(),
        }
    }

    /// The two-digit year.
    #[must_use]
    pub fn year(&self) -> &str {
        &self.year
    }

    /// The two-digit month.
    #[must_use]
    pub fn month(&self) -> &str {
        &self.month
    }

    /// The two-digit day.
    #[must_use]
    pub fn day(&self) -> &str {
        &self.day
    }
}

/// Everything [`extract_info`](crate::extract_info) decodes from an identity number.
///
/// For an invalid number every field is `None` and [`valid`](Self::valid) is `false`.
/// [`is_legacy`](Self::is_legacy) is derived from the race indicator, so the two cannot
/// disagree. The fields cannot change after construction.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct IdValidationResult {
    /// Whether the number is valid.
    valid: bool,
    /// The date of birth digits.
    date_components: Option<DateComponents>,
    /// The gender.
    gender: Option<Gender>,
    /// The citizenship status.
    citizenship: Option<Citizenship>,
    /// The race indicator.
    race_indicator: Option<RaceIndicator>,
}

impl IdValidationResult {
    /// A result with the given fields, as PHP's constructor takes them.
    #[must_use]
    pub const fn new(
        valid: bool,
        date_components: Option<DateComponents>,
        gender: Option<Gender>,
        citizenship: Option<Citizenship>,
        race_indicator: Option<RaceIndicator>,
    ) -> Self {
        Self {
            valid,
            date_components,
            gender,
            citizenship,
            race_indicator,
        }
    }

    /// The result for an invalid number: not valid, and every field `None`.
    #[must_use]
    pub const fn invalid() -> Self {
        Self::new(false, None, None, None, None)
    }

    /// Whether the number is valid.
    #[must_use]
    pub const fn valid(&self) -> bool {
        self.valid
    }

    /// The date of birth digits.
    #[must_use]
    pub const fn date_components(&self) -> Option<&DateComponents> {
        self.date_components.as_ref()
    }

    /// The gender.
    #[must_use]
    pub const fn gender(&self) -> Option<Gender> {
        self.gender
    }

    /// The citizenship status.
    #[must_use]
    pub const fn citizenship(&self) -> Option<Citizenship> {
        self.citizenship
    }

    /// The race indicator.
    #[must_use]
    pub const fn race_indicator(&self) -> Option<RaceIndicator> {
        self.race_indicator
    }

    /// Whether the race indicator is a legacy one (0 to 7); `false` without one.
    #[must_use]
    pub const fn is_legacy(&self) -> bool {
        match self.race_indicator {
            Some(indicator) => indicator.is_legacy(),
            None => false,
        }
    }

    /// Whether the number is valid and belongs to a South African citizen.
    #[must_use]
    pub fn is_south_african_citizen(&self) -> bool {
        self.valid && self.citizenship == Some(Citizenship::SouthAfricanCitizen)
    }

    /// Whether the number is valid and male.
    #[must_use]
    pub fn is_male(&self) -> bool {
        self.valid && self.gender == Some(Gender::Male)
    }

    /// Whether the number is valid and female.
    #[must_use]
    pub fn is_female(&self) -> bool {
        self.valid && self.gender == Some(Gender::Female)
    }
}
