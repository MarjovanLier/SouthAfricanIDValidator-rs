//! Ports the PHP `DateBoundaryValidationTest`: every month's last valid day, the day and month
//! boundaries, and the first of every month.

use south_african_id_validator::is_valid_id_date;

/// The PHP `validMaxDayPerMonthProvider` rows: label and date.
const VALID_MAX_DAY_PER_MONTH: [(&str, &str); 12] = [
    ("January max day 31", "950131"),
    ("February max day 28 (non-leap)", "950228"),
    ("March max day 31", "950331"),
    ("April max day 30", "950430"),
    ("May max day 31", "950531"),
    ("June max day 30", "950630"),
    ("July max day 31", "950731"),
    ("August max day 31", "950831"),
    ("September max day 30", "950930"),
    ("October max day 31", "951031"),
    ("November max day 30", "951130"),
    ("December max day 31", "951231"),
];

/// The PHP `invalidDayExceedsMonthProvider` rows: label and date.
const INVALID_DAY_EXCEEDS_MONTH: [(&str, &str); 12] = [
    ("January day 32", "950132"),
    ("February day 30 (non-leap)", "950230"),
    ("March day 32", "950332"),
    ("April day 31", "950431"),
    ("May day 32", "950532"),
    ("June day 31", "950631"),
    ("July day 32", "950732"),
    ("August day 32", "950832"),
    ("September day 31", "950931"),
    ("October day 32", "951032"),
    ("November day 31", "951131"),
    ("December day 32", "951232"),
];

/// Every month accepts its last day.
#[test]
fn valid_max_day_per_month() {
    for (label, date) in VALID_MAX_DAY_PER_MONTH {
        assert!(
            is_valid_id_date(date),
            "{label}: Date {date} should be valid (max day for month)"
        );
    }
}

/// Every month rejects the day after its last day.
#[test]
fn invalid_day_exceeds_month() {
    for (label, date) in INVALID_DAY_EXCEEDS_MONTH {
        assert!(
            !is_valid_id_date(date),
            "{label}: Date {date} should be invalid (day exceeds max for month)"
        );
    }
}

/// Months 00, 13 and 99 are invalid.
#[test]
fn invalid_month_boundaries() {
    assert!(!is_valid_id_date("950001"), "Month 00 should be invalid");
    assert!(!is_valid_id_date("951301"), "Month 13 should be invalid");
    assert!(!is_valid_id_date("959901"), "Month 99 should be invalid");
}

/// Day 00 is invalid and day 01 is valid in every month.
#[test]
fn day_boundaries() {
    assert!(!is_valid_id_date("950100"), "Day 00 should be invalid");
    assert!(
        is_valid_id_date("950101"),
        "Day 01 should be valid for January"
    );

    for month in 1..=12 {
        let date = format!("95{month:02}01");
        assert!(
            is_valid_id_date(&date),
            "Day 01 should be valid for month {month:02}"
        );
    }
}

/// The first of every month is valid.
#[test]
fn first_of_month_across_all_months() {
    let months = [
        "01", "02", "03", "04", "05", "06", "07", "08", "09", "10", "11", "12",
    ];

    for month in months {
        // Year 95 is a representative year that is not an edge case.
        let date = format!("95{month}01");
        assert!(
            is_valid_id_date(&date),
            "First of month {month} should be valid"
        );
    }
}
