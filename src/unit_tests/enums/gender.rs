//! Port of the PHP test `tests/Unit/Enum/GenderTest.php`: the `Gender` enum.

use crate::Gender;

/// Tests that the enum has the correct values.
#[test]
fn enum_values() {
    assert_eq!(Gender::Female.value(), "female");
    assert_eq!(Gender::Male.value(), "male");
}

/// Tests `from_sequence_number` with the female range (0-4999).
#[test]
fn from_sequence_number_female() {
    // Boundary: minimum female value.
    assert_eq!(Gender::from_sequence_number(0), Gender::Female);
    // Middle of the female range.
    assert_eq!(Gender::from_sequence_number(2500), Gender::Female);
    // Boundary: maximum female value.
    assert_eq!(Gender::from_sequence_number(4999), Gender::Female);
}

/// Tests `from_sequence_number` with the male range (5000-9999).
#[test]
fn from_sequence_number_male() {
    // Boundary: minimum male value.
    assert_eq!(Gender::from_sequence_number(5000), Gender::Male);
    // Middle of the male range.
    assert_eq!(Gender::from_sequence_number(7500), Gender::Male);
    // Boundary: maximum male value.
    assert_eq!(Gender::from_sequence_number(9999), Gender::Male);
}

/// Tests the boundary between female and male.
#[test]
fn from_sequence_number_boundary() {
    assert_eq!(Gender::from_sequence_number(4999), Gender::Female);
    assert_eq!(Gender::from_sequence_number(5000), Gender::Male);
}

/// Tests numbers outside 0000-9999, which an ID cannot hold but the method accepts.
#[test]
fn from_sequence_number_out_of_range() {
    assert_eq!(Gender::from_sequence_number(-1), Gender::Female);
    assert_eq!(Gender::from_sequence_number(10_000), Gender::Male);
}
