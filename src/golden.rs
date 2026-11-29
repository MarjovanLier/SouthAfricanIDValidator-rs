//! Replays every call in the PHP library's golden files (`tests/golden/**/*.json`) through the
//! byte API and, where every string argument is valid UTF-8, through the `&str` API as well.
//!
//! A golden case names a PHP test and data set and lists each library call it made: the class,
//! the method or property, the receiver (`target`), the arguments and the result or thrown
//! exception. Values use the PHP library's `GoldenEncoder` form: JSON scalars and lists stand for
//! themselves, and a tagged object stands for invalid UTF-8 (`bytes`), a PHP array with keys
//! (`map`), an enum case (`enum`) or an object (`object`). Each Rust result is encoded the same
//! way and compared with the recorded one.
//!
//! [`INEXPRESSIBLE`] lists the PHP calls that Rust's types cannot make, why, and the Rust test
//! that checks the same behaviour instead. Every recorded call is either replayed or matched by
//! that list, and every entry of the list must match a recorded call.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};

use crate::{
    Citizenship, DateComponents, Gender, IdValidationResult, ModernIndicator, RaceIndicator,
    Validity, bytes, luhn,
};

/// The PHP library's namespace, before each class name.
const NAMESPACE: &str = "MarjovanLier\\SouthAfricanIDValidator\\";

/// A PHP call that Rust's types cannot express.
struct Inexpressible {
    /// The PHP class, without the namespace.
    class: &'static str,
    /// The PHP method.
    method: &'static str,
    /// Whether the entry covers a call with these arguments.
    applies: fn(&[Value]) -> bool,
    /// Why Rust cannot make the call.
    reason: &'static str,
    /// The Rust test that checks the same behaviour instead.
    rust_test: &'static str,
}

/// The PHP field names that `offsetGet()` accepts on each class.
const fn field_names(class: &str) -> &'static [&'static str] {
    match class.as_bytes() {
        b"DTO\\DateComponents" => &["year", "month", "day"],
        _ => &[
            "valid",
            "date_components",
            "gender",
            "citizenship",
            "is_legacy",
            "race_indicator",
        ],
    }
}

/// Whether the first argument is not a field name of either class.
fn unknown_field(arguments: &[Value]) -> bool {
    !matches!(arguments.first(), Some(Value::String(name)) if is_field_name(name))
}

/// Whether `name` is a field name of `IDValidationResult` or `DateComponents`.
fn is_field_name(name: &str) -> bool {
    field_names("DTO\\IDValidationResult")
        .iter()
        .chain(field_names("DTO\\DateComponents"))
        .any(|field| *field == name)
}

/// Every call.
const fn always(_: &[Value]) -> bool {
    true
}

/// A batch with an item that is not a string.
fn has_non_string_item(arguments: &[Value]) -> bool {
    arguments
        .first()
        .and_then(Value::as_array)
        .is_some_and(|items| items.iter().any(|item| !item.is_string()))
}

/// The PHP calls Rust's types cannot make, each with the Rust test that covers it instead.
const INEXPRESSIBLE: &[Inexpressible] = &[
    Inexpressible {
        class: "SouthAfricanIDValidator",
        method: "__construct",
        applies: always,
        reason: "The Rust API is free functions, so there is no validator object to construct.",
        rust_test: "tests/feature/api.rs: functions_need_no_instance",
    },
    Inexpressible {
        class: "DTO\\IDValidationResult",
        method: "offsetExists",
        applies: always,
        reason: "Rust has no ArrayAccess: each field is a method, so a field name either compiles or does not.",
        rust_test: "src/lib.rs: compile_fail doctest `info[\"gender\"]`",
    },
    Inexpressible {
        class: "DTO\\DateComponents",
        method: "offsetExists",
        applies: always,
        reason: "Rust has no ArrayAccess: each field is a method, so a field name either compiles or does not.",
        rust_test: "src/lib.rs: compile_fail doctest `info[\"gender\"]`",
    },
    Inexpressible {
        class: "DTO\\IDValidationResult",
        method: "offsetGet",
        applies: unknown_field,
        reason: "PHP throws InvalidArgumentException for an unknown or non-string field name; in Rust such a field access does not compile.",
        rust_test: "src/lib.rs: compile_fail doctest `info[\"gender\"]`",
    },
    Inexpressible {
        class: "DTO\\DateComponents",
        method: "offsetGet",
        applies: unknown_field,
        reason: "PHP throws InvalidArgumentException for an unknown or non-string field name; in Rust such a field access does not compile.",
        rust_test: "src/lib.rs: compile_fail doctest `info[\"gender\"]`",
    },
    Inexpressible {
        class: "DTO\\IDValidationResult",
        method: "offsetSet",
        applies: always,
        reason: "PHP throws BadMethodCallException because the result is immutable; the Rust fields are private with no setter.",
        rust_test: "src/lib.rs: compile_fail doctest `info.valid = false`",
    },
    Inexpressible {
        class: "DTO\\IDValidationResult",
        method: "offsetUnset",
        applies: always,
        reason: "PHP throws BadMethodCallException because the result is immutable; a Rust field cannot be removed.",
        rust_test: "src/lib.rs: compile_fail doctest `info.valid = false`",
    },
    Inexpressible {
        class: "DTO\\DateComponents",
        method: "offsetSet",
        applies: always,
        reason: "PHP throws BadMethodCallException because the date is immutable; the Rust fields are private with no setter.",
        rust_test: "src/lib.rs: compile_fail doctest `info.valid = false`",
    },
    Inexpressible {
        class: "DTO\\DateComponents",
        method: "offsetUnset",
        applies: always,
        reason: "PHP throws BadMethodCallException because the date is immutable; a Rust field cannot be removed.",
        rust_test: "src/lib.rs: compile_fail doctest `info.valid = false`",
    },
    Inexpressible {
        class: "SouthAfricanIDValidator",
        method: "batchValidate",
        applies: has_non_string_item,
        reason: "A Rust batch holds strings only. PHP skips any item that is not a string, so the replay also runs the batch without those items and compares the whole result.",
        rust_test: "tests/feature/api.rs: batch_validate_takes_strings_only",
    },
];

/// A decoded golden argument.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Php {
    /// `null`.
    Null,
    /// A boolean.
    Bool(bool),
    /// An integer.
    Int(i64),
    /// A string, as bytes.
    Bytes(Vec<u8>),
    /// A list.
    List(Vec<Self>),
    /// An array with keys, in order.
    Map(Vec<(Value, Self)>),
    /// A gender case.
    Gender(Gender),
    /// A citizenship case.
    Citizenship(Citizenship),
    /// A race indicator case.
    RaceIndicator(RaceIndicator),
    /// A date.
    Date(DateComponents),
    /// A validation result.
    Result(IdValidationResult),
    /// Any other object, which only an `offset*()` call receives.
    Object,
}

impl Php {
    /// Decodes a golden value.
    fn decode(value: &Value) -> Self {
        match value {
            Value::Null => Self::Null,
            Value::Bool(flag) => Self::Bool(*flag),
            Value::Number(number) => Self::Int(number.as_i64().unwrap()),
            Value::String(text) => Self::Bytes(text.clone().into_bytes()),
            Value::Array(items) => Self::List(items.iter().map(Self::decode).collect()),
            Value::Object(object) => Self::decode_object(object),
        }
    }

    /// Decodes a tagged golden value.
    fn decode_object(object: &Map<String, Value>) -> Self {
        if let Some(hex) = object.get("bytes") {
            return Self::Bytes(decode_hex(hex.as_str().unwrap()));
        }

        if let Some(entries) = object.get("map") {
            return Self::Map(
                entries
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|entry| (entry["key"].clone(), Self::decode(&entry["value"])))
                    .collect(),
            );
        }

        if let Some(class) = object.get("enum") {
            let case = object["case"].as_str().unwrap();
            return match short_class(class.as_str().unwrap()) {
                "Enum\\Gender" => Self::Gender(
                    *[Gender::Female, Gender::Male]
                        .iter()
                        .find(|gender| format!("{gender:?}") == case)
                        .unwrap(),
                ),
                "Enum\\Citizenship" => Self::Citizenship(
                    *[
                        Citizenship::SouthAfricanCitizen,
                        Citizenship::PermanentResident,
                        Citizenship::Refugee,
                    ]
                    .iter()
                    .find(|citizenship| format!("{citizenship:?}") == case)
                    .unwrap(),
                ),
                "Enum\\RaceIndicator" => Self::RaceIndicator(
                    *RaceIndicator::ALL
                        .iter()
                        .find(|indicator| format!("{indicator:?}") == case)
                        .unwrap(),
                ),
                other => panic!("unknown enum {other}"),
            };
        }

        let properties = &object["properties"];
        match short_class(object["object"].as_str().unwrap()) {
            "DTO\\DateComponents" => Self::Date(date(properties)),
            "DTO\\IDValidationResult" => Self::Result(validation_result(properties)),
            _ => Self::Object,
        }
    }

    /// The bytes of a string argument.
    fn bytes(&self) -> &[u8] {
        self.as_bytes()
            .unwrap_or_else(|| panic!("expected a string, got {self:?}"))
    }

    /// The bytes of a string, or `None` for any other value.
    fn as_bytes(&self) -> Option<&[u8]> {
        if let Self::Bytes(bytes) = self {
            Some(bytes)
        } else {
            None
        }
    }

    /// The date, or `None` for any other value.
    fn as_date(&self) -> Option<DateComponents> {
        if let Self::Date(date) = self {
            Some(date.clone())
        } else {
            None
        }
    }

    /// The gender, or `None` for any other value.
    const fn as_gender(&self) -> Option<Gender> {
        if let Self::Gender(gender) = self {
            Some(*gender)
        } else {
            None
        }
    }

    /// The citizenship status, or `None` for any other value.
    const fn as_citizenship(&self) -> Option<Citizenship> {
        if let Self::Citizenship(citizenship) = self {
            Some(*citizenship)
        } else {
            None
        }
    }

    /// The race indicator, or `None` for any other value.
    const fn as_race_indicator(&self) -> Option<RaceIndicator> {
        if let Self::RaceIndicator(indicator) = self {
            Some(*indicator)
        } else {
            None
        }
    }

    /// The text of a string argument, when it is valid UTF-8.
    fn text(&self) -> Option<&str> {
        str::from_utf8(self.bytes()).ok()
    }
}

/// The class name after the namespace.
fn short_class(class: &str) -> &str {
    class.strip_prefix(NAMESPACE).unwrap_or(class)
}

/// The bytes of a hex string.
fn decode_hex(hex: &str) -> Vec<u8> {
    hex.as_bytes()
        .chunks(2)
        .map(|pair| u8::from_str_radix(str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}

/// A `DateComponents` from its recorded properties.
fn date(properties: &Value) -> DateComponents {
    let field = |name: &str| properties[name].as_str().unwrap().to_owned();
    DateComponents::new(field("year"), field("month"), field("day"))
}

/// An `IdValidationResult` rebuilt from its recorded properties. Rust derives `is_legacy` again,
/// and the recorded value must agree.
fn validation_result(properties: &Value) -> IdValidationResult {
    let field = |name: &str| Php::decode(&properties[name]);
    let result = IdValidationResult::new(
        properties["valid"].as_bool().unwrap(),
        field("dateComponents").as_date(),
        field("gender").as_gender(),
        field("citizenship").as_citizenship(),
        field("raceIndicator").as_race_indicator(),
    );
    assert_eq!(
        Value::Bool(result.is_legacy()),
        properties["isLegacy"],
        "a recorded isLegacy disagrees with its race indicator"
    );

    result
}

/// A PHP string: plain when it is valid UTF-8, `{"bytes": hex}` otherwise.
fn encode_bytes(bytes: &[u8]) -> Value {
    str::from_utf8(bytes).map_or_else(
        |_| {
            let hex = bytes.iter().fold(String::new(), |mut hex, byte| {
                write!(hex, "{byte:02x}").unwrap();
                hex
            });
            json!({ "bytes": hex })
        },
        |text| Value::String(text.to_owned()),
    )
}

/// The fully qualified PHP class name.
fn class_name(short: &str) -> String {
    format!("{NAMESPACE}{short}")
}

/// A gender case.
fn encode_gender(gender: Gender) -> Value {
    json!({ "enum": class_name("Enum\\Gender"), "case": format!("{gender:?}"), "value": gender.value() })
}

/// A citizenship case.
fn encode_citizenship(citizenship: Citizenship) -> Value {
    json!({ "enum": class_name("Enum\\Citizenship"), "case": format!("{citizenship:?}"), "value": citizenship.value() })
}

/// A race indicator case.
fn encode_race_indicator(indicator: RaceIndicator) -> Value {
    json!({ "enum": class_name("Enum\\RaceIndicator"), "case": format!("{indicator:?}"), "value": indicator.value() })
}

/// A `DateComponents` object.
fn encode_date(date: &DateComponents) -> Value {
    json!({
        "object": class_name("DTO\\DateComponents"),
        "properties": { "year": date.year(), "month": date.month(), "day": date.day() },
    })
}

/// A PHP array with keys. An empty PHP array is a list, so it encodes as `[]`.
fn encode_map(entries: Vec<(Value, Value)>) -> Value {
    if entries.is_empty() {
        return json!([]);
    }

    json!({
        "map": entries
            .into_iter()
            .map(|(key, value)| json!({ "key": key, "value": value }))
            .collect::<Vec<_>>(),
    })
}

/// `DateComponents::toArray()`.
fn date_array(date: &DateComponents) -> Value {
    encode_map(vec![
        (json!("year"), json!(date.year())),
        (json!("month"), json!(date.month())),
        (json!("day"), json!(date.day())),
    ])
}

/// An `IDValidationResult` object.
fn encode_result(result: &IdValidationResult) -> Value {
    json!({
        "object": class_name("DTO\\IDValidationResult"),
        "properties": {
            "isLegacy": result.is_legacy(),
            "valid": result.valid(),
            "dateComponents": result.date_components().map_or(Value::Null, encode_date),
            "gender": result.gender().map_or(Value::Null, encode_gender),
            "citizenship": result.citizenship().map_or(Value::Null, encode_citizenship),
            "raceIndicator": result.race_indicator().map_or(Value::Null, encode_race_indicator),
        },
    })
}

/// One field of `IDValidationResult::toArray()`, by its PHP array key.
fn result_field(result: &IdValidationResult, name: &str) -> Value {
    match name {
        "valid" => json!(result.valid()),
        "date_components" => result.date_components().map_or(Value::Null, date_array),
        "gender" => result
            .gender()
            .map_or(Value::Null, |gender| json!(gender.value())),
        "citizenship" => result
            .citizenship()
            .map_or(Value::Null, |citizenship| json!(citizenship.value())),
        "is_legacy" => json!(result.is_legacy()),
        "race_indicator" => result
            .race_indicator()
            .map_or(Value::Null, |indicator| json!(indicator.value())),
        other => panic!("no field {other}"),
    }
}

/// One field of `DateComponents::toArray()`.
fn date_field(date: &DateComponents, name: &str) -> Value {
    json!(match name {
        "year" => date.year(),
        "month" => date.month(),
        "day" => date.day(),
        other => panic!("no field {other}"),
    })
}

/// PHP's `true`, `false` and `null` for a validity.
const fn encode_validity(validity: Validity) -> Value {
    match validity {
        Validity::Valid => Value::Bool(true),
        Validity::Invalid => Value::Bool(false),
        Validity::InvalidCitizenship => Value::Null,
    }
}

/// The key PHP stores for a string array key: an integer for a canonical decimal integer, the
/// string otherwise.
fn php_key(key: &[u8]) -> Value {
    let Ok(text) = str::from_utf8(key) else {
        return encode_bytes(key);
    };
    let digits = text.strip_prefix('-').unwrap_or(text);
    let canonical = text != "-0"
        && !digits.is_empty()
        && digits.bytes().all(|byte| byte.is_ascii_digit())
        && (digits == "0" || !digits.starts_with('0'));

    match text.parse::<i64>() {
        Ok(number) if canonical => json!(number),
        _ => json!(text),
    }
}

/// The result of a batch, as PHP's array keyed by the input.
fn encode_batch<'a>(results: impl IntoIterator<Item = (&'a [u8], Validity)>) -> Value {
    encode_map(
        results
            .into_iter()
            .map(|(key, validity)| (php_key(key), encode_validity(validity)))
            .collect(),
    )
}

/// The string items of a batch argument, list or map, in order.
fn batch_items(argument: &Php) -> Vec<&[u8]> {
    let values: Vec<&Php> = if let Php::List(items) = argument {
        items.iter().collect()
    } else if let Php::Map(entries) = argument {
        entries.iter().map(|(_, value)| value).collect()
    } else {
        panic!("batchValidate takes an array, got {argument:?}")
    };

    values.into_iter().filter_map(Php::as_bytes).collect()
}

/// The result of one call through the byte API, and through the `&str` API when it applies.
struct Replay {
    /// The byte API result, or the only result for a call with no `&str` form.
    bytes: Value,
    /// The `&str` API result, when every string argument is valid UTF-8.
    text: Option<Value>,
}

impl Replay {
    /// A call with one result.
    const fn one(value: Value) -> Self {
        Self {
            bytes: value,
            text: None,
        }
    }
}

/// Runs a `SouthAfricanIDValidator` method.
fn validator(method: &str, arguments: &[Php]) -> Replay {
    match (method, arguments) {
        ("luhnIDValidate", [number]) => Replay {
            bytes: encode_validity(bytes::luhn_id_validate(number.bytes())),
            text: number
                .text()
                .map(|text| encode_validity(crate::luhn_id_validate(text))),
        },
        ("isValidIDDate", [date]) => Replay {
            bytes: json!(bytes::is_valid_id_date(date.bytes())),
            text: date.text().map(|text| json!(crate::is_valid_id_date(text))),
        },
        ("convertLegacyToModern", [legacy, Php::Int(indicator)]) => {
            let Ok(indicator) = ModernIndicator::try_from(*indicator) else {
                return Replay {
                    bytes: Value::Null,
                    text: legacy.text().map(|_| Value::Null),
                };
            };
            Replay {
                bytes: bytes::convert_legacy_to_modern(legacy.bytes(), indicator)
                    .map_or(Value::Null, |modern| encode_bytes(&modern)),
                text: legacy.text().map(|text| {
                    crate::convert_legacy_to_modern(text, indicator)
                        .map_or(Value::Null, |modern| json!(modern))
                }),
            }
        }
        ("extractInfo", [number]) => Replay {
            bytes: encode_result(&bytes::extract_info(number.bytes())),
            text: number
                .text()
                .map(|text| encode_result(&crate::extract_info(text))),
        },
        ("extractDateComponents", [number]) => Replay {
            bytes: bytes::extract_date_components(number.bytes())
                .map_or(Value::Null, |date| date_array(&date)),
            text: number.text().map(|text| {
                crate::extract_date_components(text).map_or(Value::Null, |date| date_array(&date))
            }),
        },
        ("extractGender", [number]) => Replay {
            bytes: bytes::extract_gender(number.bytes())
                .map_or(Value::Null, |gender| json!(gender.value())),
            text: number.text().map(|text| {
                crate::extract_gender(text).map_or(Value::Null, |gender| json!(gender.value()))
            }),
        },
        ("extractCitizenship", [number]) => Replay {
            bytes: bytes::extract_citizenship(number.bytes())
                .map_or(Value::Null, |citizenship| json!(citizenship.value())),
            text: number.text().map(|text| {
                crate::extract_citizenship(text)
                    .map_or(Value::Null, |citizenship| json!(citizenship.value()))
            }),
        },
        ("isLegacyID", [number]) => Replay {
            bytes: json!(bytes::is_legacy_id(number.bytes())),
            text: number.text().map(|text| json!(crate::is_legacy_id(text))),
        },
        ("batchValidate", [batch]) => {
            let items = batch_items(batch);
            let texts: Option<Vec<&str>> =
                items.iter().map(|item| str::from_utf8(item).ok()).collect();
            Replay {
                bytes: encode_batch(bytes::batch_validate(items.iter().copied())),
                text: texts.map(|texts| {
                    encode_batch(
                        crate::batch_validate(texts)
                            .into_iter()
                            .map(|(text, validity)| (text.as_bytes(), validity)),
                    )
                }),
            }
        }
        ("wouldBeDuplicates", [first, second]) => Replay {
            bytes: json!(bytes::would_be_duplicates(first.bytes(), second.bytes())),
            text: first
                .text()
                .zip(second.text())
                .map(|(first, second)| json!(crate::would_be_duplicates(first, second))),
        },
        _ => panic!("no replay for SouthAfricanIDValidator::{method}({arguments:?})"),
    }
}

/// Runs a call on the receiver `target`, or a static call when it is `None`.
fn replay(class: &str, member: &str, target: Option<&Php>, arguments: &[Php]) -> Replay {
    match (class, member, target, arguments) {
        ("SouthAfricanIDValidator", method, None, _) => validator(method, arguments),
        ("Internal\\IdentityNumber", "sanitise", None, [input]) => Replay {
            bytes: json!(bytes::sanitise(input.bytes())),
            text: input.text().map(|text| json!(crate::sanitise(text))),
        },
        ("Internal\\Luhn", "isValid", None, [number]) => {
            Replay::one(json!(luhn::is_valid(number.bytes())))
        }
        ("Enum\\Gender", "fromSequenceNumber", None, [Php::Int(number)]) => {
            Replay::one(encode_gender(Gender::from_sequence_number(*number)))
        }
        ("Enum\\Gender", "->value", Some(Php::Gender(gender)), []) => {
            Replay::one(json!(gender.value()))
        }
        ("Enum\\Citizenship", "fromDigit", None, [digit]) => Replay::one(
            digit
                .text()
                .and_then(Citizenship::from_digit)
                .map_or(Value::Null, encode_citizenship),
        ),
        ("Enum\\Citizenship", "->value", Some(Php::Citizenship(citizenship)), []) => {
            Replay::one(json!(citizenship.value()))
        }
        ("Enum\\RaceIndicator", "fromDigit", None, [digit]) => Replay::one(
            digit
                .text()
                .and_then(RaceIndicator::from_digit)
                .map_or(Value::Null, encode_race_indicator),
        ),
        ("Enum\\RaceIndicator", "cases", None, []) => Replay::one(Value::Array(
            RaceIndicator::ALL
                .into_iter()
                .map(encode_race_indicator)
                .collect(),
        )),
        ("Enum\\RaceIndicator", "description", Some(Php::RaceIndicator(indicator)), []) => {
            Replay::one(json!(indicator.description()))
        }
        ("Enum\\RaceIndicator", "isLegacy", Some(Php::RaceIndicator(indicator)), []) => {
            Replay::one(json!(indicator.is_legacy()))
        }
        ("Enum\\RaceIndicator", "->value", Some(Php::RaceIndicator(indicator)), []) => {
            Replay::one(json!(indicator.value()))
        }
        ("Enum\\RaceIndicator", "->name", Some(Php::RaceIndicator(indicator)), []) => {
            Replay::one(json!(format!("{indicator:?}")))
        }
        ("DTO\\DateComponents", "__construct", None, [year, month, day]) => {
            Replay::one(encode_date(&DateComponents::new(
                year.text().unwrap(),
                month.text().unwrap(),
                day.text().unwrap(),
            )))
        }
        ("DTO\\DateComponents", "fromArray", None, [Php::Map(entries)]) => {
            let field = |name: &str| {
                entries
                    .iter()
                    .find(|(key, _)| key == name)
                    .map(|(_, value)| value.text().unwrap())
                    .unwrap()
            };
            Replay::one(encode_date(&DateComponents::new(
                field("year"),
                field("month"),
                field("day"),
            )))
        }
        ("DTO\\DateComponents", "toArray", Some(Php::Date(date)), []) => {
            Replay::one(date_array(date))
        }
        ("DTO\\DateComponents", "offsetGet", Some(Php::Date(date)), [Php::Bytes(name)]) => {
            Replay::one(date_field(date, str::from_utf8(name).unwrap()))
        }
        ("DTO\\DateComponents", property, Some(Php::Date(date)), []) => {
            Replay::one(date_field(date, property.strip_prefix("->").unwrap()))
        }
        (
            "DTO\\IDValidationResult",
            "__construct",
            None,
            [valid, date, gender, citizenship, indicator],
        ) => Replay::one(encode_result(&IdValidationResult::new(
            *valid == Php::Bool(true),
            date.as_date(),
            gender.as_gender(),
            citizenship.as_citizenship(),
            indicator.as_race_indicator(),
        ))),
        ("DTO\\IDValidationResult", "invalid", None, []) => {
            Replay::one(encode_result(&IdValidationResult::invalid()))
        }
        ("DTO\\IDValidationResult", method, Some(Php::Result(result)), arguments) => {
            Replay::one(result_member(result, method, arguments))
        }
        _ => panic!("no replay for {class}::{member} on {target:?} with {arguments:?}"),
    }
}

/// Runs a method or property read on an `IDValidationResult`.
fn result_member(result: &IdValidationResult, member: &str, arguments: &[Php]) -> Value {
    match (member, arguments) {
        ("->valid", []) => json!(result.valid()),
        ("->dateComponents", []) => result.date_components().map_or(Value::Null, encode_date),
        ("->gender", []) => result.gender().map_or(Value::Null, encode_gender),
        ("->citizenship", []) => result.citizenship().map_or(Value::Null, encode_citizenship),
        ("->raceIndicator", []) => result
            .race_indicator()
            .map_or(Value::Null, encode_race_indicator),
        ("->isLegacy", []) => json!(result.is_legacy()),
        ("isSouthAfricanCitizen", []) => json!(result.is_south_african_citizen()),
        ("isMale", []) => json!(result.is_male()),
        ("isFemale", []) => json!(result.is_female()),
        ("toArray", []) => encode_map(
            field_names("DTO\\IDValidationResult")
                .iter()
                .map(|name| (json!(name), result_field(result, name)))
                .collect(),
        ),
        ("offsetGet", [Php::Bytes(name)]) => result_field(result, str::from_utf8(name).unwrap()),
        _ => panic!("no replay for IDValidationResult::{member}({arguments:?})"),
    }
}

/// Every golden file, sorted.
fn golden_files(directory: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for entry in std::fs::read_dir(directory).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files.extend(golden_files(&path));
        } else if path
            .extension()
            .is_some_and(|extension| extension == "json")
        {
            files.push(path);
        }
    }
    files.sort();

    files
}

/// The inexpressible entry for a call, if one applies.
fn inexpressible(class: &str, member: &str, arguments: &[Value]) -> Option<usize> {
    INEXPRESSIBLE.iter().position(|entry| {
        entry.class == class && entry.method == member && (entry.applies)(arguments)
    })
}

#[test]
fn replays_every_golden_call() {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden");
    let files = golden_files(&directory);
    assert!(
        !files.is_empty(),
        "no golden files in {}",
        directory.display()
    );

    let mut counts = (0, 0, 0, 0);
    let mut used = vec![false; INEXPRESSIBLE.len()];
    let mut failures = Vec::new();
    for file in &files {
        let cases: Value = serde_json::from_str(&std::fs::read_to_string(file).unwrap()).unwrap();
        for case in cases.as_array().unwrap() {
            counts.0 += 1;
            let label = format!(
                "{}::{}#{}",
                case["testClass"], case["test"], case["dataSet"]
            );
            let calls = case["calls"].as_array().unwrap();
            assert!(!calls.is_empty(), "{label} has no calls");
            for (index, call) in calls.iter().enumerate() {
                let class = short_class(call["class"].as_str().unwrap());
                let member = call["method"].as_str().map_or_else(
                    || format!("->{}", call["property"].as_str().unwrap()),
                    str::to_owned,
                );
                let raw_arguments = call["arguments"].as_array().unwrap();

                if let Some(entry) = inexpressible(class, &member, raw_arguments) {
                    used[entry] = true;
                    counts.3 += 1;
                    // The batch entry is replayed with the string items as well.
                    if member != "batchValidate" {
                        continue;
                    }
                }

                assert!(
                    call.get("throws").is_none(),
                    "{label}/{index}: {class}::{member} throws in PHP and no inexpressible entry covers it"
                );
                let arguments: Vec<Php> = raw_arguments.iter().map(Php::decode).collect();
                let target = call.get("target").map(Php::decode);
                let expected = &call["result"];
                let result = replay(class, &member, target.as_ref(), &arguments);

                counts.1 += 1;
                if result.bytes != *expected {
                    failures.push(format!(
                        "{label}/{index} bytes {class}::{member}{arguments:?}: {} != {expected}",
                        result.bytes
                    ));
                }

                if let Some(text) = result.text {
                    counts.2 += 1;
                    if text != *expected {
                        failures.push(format!(
                            "{label}/{index} {class}::{member}{arguments:?}: {text} != {expected}"
                        ));
                    }
                }
            }
        }
    }

    assert!(
        failures.is_empty(),
        "{} golden calls differ:\n{}",
        failures.len(),
        failures.join("\n")
    );
    for (entry, was_used) in INEXPRESSIBLE.iter().zip(used) {
        assert!(
            was_used,
            "the inexpressible entry {}::{} matches no golden call; remove it",
            entry.class, entry.method
        );
        assert!(!entry.reason.is_empty() && !entry.rust_test.is_empty());
    }
    let (cases, calls, text_calls, skipped) = counts;
    eprintln!(
        "replayed {calls} calls of {cases} golden cases in {} files ({text_calls} through the &str API as well); {skipped} calls are inexpressible in Rust",
        files.len()
    );
}
