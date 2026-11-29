//! End to end: generated inputs go to the PHP library through `tools/oracle.php`, and both Rust
//! APIs must give PHP's result for every one.
//!
//! The test needs PHP and a checkout of the PHP library with `composer install` run. Set
//! `SOUTH_AFRICAN_ID_VALIDATOR_PHP` to the checkout; without it the test reports that it did not
//! run and passes. CI sets it. `SOUTH_AFRICAN_ID_VALIDATOR_SEED` picks the inputs.

use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

use serde_json::{Value, json};
use south_african_id_validator::{
    Citizenship, Gender, IdValidationResult, ModernIndicator, RaceIndicator, Validity, bytes, luhn,
};

/// Generated inputs per function.
const CALLS: usize = 2000;

/// Characters that formatting, copying or bad input put into an identity number.
const NOISE: &[&[u8]] = &[
    b" ",
    b"  ",
    b"-",
    b".",
    b"/",
    b"\t",
    b"\n",
    b"\0",
    b"a",
    b"Z",
    b"+",
    b"#",
    b"\xFF",
    b"\xC3",
    "\u{e9}".as_bytes(),
    "\u{20AC}".as_bytes(),
    "\u{200B}".as_bytes(),
    "\u{FF18}".as_bytes(),
];

/// A small deterministic generator (`SplitMix64`), so a failure repeats.
struct Random(u64);

impl Random {
    /// The next 64 random bits.
    const fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        mixed ^ (mixed >> 31)
    }

    /// A number below `bound`.
    fn below(&mut self, bound: usize) -> usize {
        usize::try_from(self.next() % u64::try_from(bound).unwrap()).unwrap()
    }

    /// One of `items`.
    fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len())]
    }

    /// `width` digits of a number below `bound`, zero padded.
    fn digits(&mut self, width: usize, bound: usize) -> String {
        format!("{:0width$}", self.below(bound))
    }

    /// A date of birth: a real date most of the time, near a boundary or impossible otherwise.
    fn date(&mut self) -> String {
        let year = self.digits(2, 100);
        let month = self
            .pick(&["01", "02", "06", "09", "12", "00", "13"])
            .to_owned();
        let day = self
            .pick(&["01", "15", "28", "29", "30", "31", "00", "32"])
            .to_owned();
        format!("{year}{month}{day}")
    }

    /// An identity number: 13 digits with a correct check digit most of the time, then often
    /// with noise inserted, digits removed or digits added.
    fn identity_number(&mut self) -> Vec<u8> {
        let mut payload = format!(
            "{}{}{}{}",
            self.date(),
            self.digits(4, 10_000),
            self.below(10),
            self.below(10)
        );
        let check = if self.below(5) == 0 {
            u8::try_from(self.below(10)).unwrap()
        } else {
            luhn::check_digit(&payload)
        };
        payload.push(char::from(b'0' + check));

        let mut number = payload.into_bytes();
        for _ in 0..self.below(4) {
            match self.below(4) {
                0 if !number.is_empty() => {
                    let at = self.below(number.len());
                    let _ = number.remove(at);
                }
                1 => number.push(*self.pick(b"0123456789")),
                _ => {
                    let at = self.below(number.len() + 1);
                    let noise = self.pick(NOISE).to_vec();
                    let _ = number.splice(at..at, noise);
                }
            }
        }

        number
    }

    /// Any short byte string: digits and noise.
    fn junk(&mut self) -> Vec<u8> {
        (0..self.below(8))
            .flat_map(|_| {
                if self.below(2) == 0 {
                    vec![*self.pick(b"0123456789")]
                } else {
                    self.pick(NOISE).to_vec()
                }
            })
            .collect()
    }
}

/// A string as the oracle encodes it.
fn hex(bytes: &[u8]) -> Value {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let text: String = bytes
        .iter()
        .flat_map(|&byte| {
            [
                DIGITS[usize::from(byte >> 4)],
                DIGITS[usize::from(byte & 15)],
            ]
        })
        .map(char::from)
        .collect();

    json!({ "hex": text })
}

/// A PHP array as the oracle encodes it: a list of `[key, value]` pairs.
fn pairs(entries: Vec<(&[u8], Value)>) -> Value {
    Value::Array(
        entries
            .into_iter()
            .map(|(key, value)| json!([hex(key), value]))
            .collect(),
    )
}

/// PHP's `true`, `false` and `null` for a validity.
const fn validity(validity: Validity) -> Value {
    match validity {
        Validity::Valid => Value::Bool(true),
        Validity::Invalid => Value::Bool(false),
        Validity::InvalidCitizenship => Value::Null,
    }
}

/// An enum case as the oracle encodes it, its backing value as plain text, or `null`.
fn enum_case(value: Option<&str>) -> Value {
    value.map_or(Value::Null, |text| json!(text))
}

/// A backing value inside an array or returned as a string, or `null`.
fn backing(value: Option<&str>) -> Value {
    value.map_or(Value::Null, |text| hex(text.as_bytes()))
}

/// `IDValidationResult::toArray()`.
fn result_array(result: &IdValidationResult) -> Value {
    pairs(vec![
        (b"valid", json!(result.valid())),
        (
            b"date_components",
            result.date_components().map_or(Value::Null, |date| {
                pairs(vec![
                    (b"year", hex(date.year().as_bytes())),
                    (b"month", hex(date.month().as_bytes())),
                    (b"day", hex(date.day().as_bytes())),
                ])
            }),
        ),
        (b"gender", backing(result.gender().map(Gender::value))),
        (
            b"citizenship",
            backing(result.citizenship().map(Citizenship::value)),
        ),
        (b"is_legacy", json!(result.is_legacy())),
        (
            b"race_indicator",
            backing(result.race_indicator().map(RaceIndicator::value)),
        ),
    ])
}

/// One call: what goes to PHP, and what the byte and `&str` APIs answered.
struct Case {
    /// The call as the oracle reads it.
    call: Value,
    /// The byte API's answer, in the oracle's encoding.
    bytes: Value,
    /// The `&str` API's answer, when every input is valid UTF-8.
    text: Option<Value>,
}

impl Case {
    /// A call to `SouthAfricanIDValidator::<method>()`.
    fn validator(method: &str, arguments: &[Value], bytes: Value, text: Option<Value>) -> Self {
        Self {
            call: json!({ "class": "SouthAfricanIDValidator", "method": method, "arguments": arguments }),
            bytes,
            text,
        }
    }
}

/// The date components as `toArray()` gives them, or `null`.
fn date_array(date: Option<south_african_id_validator::DateComponents>) -> Value {
    date.map_or(Value::Null, |date| {
        pairs(vec![
            (b"year", hex(date.year().as_bytes())),
            (b"month", hex(date.month().as_bytes())),
            (b"day", hex(date.day().as_bytes())),
        ])
    })
}

/// The validation and conversion cases for one generated input.
fn validation_cases(input: &[u8], random: &mut Random) -> Vec<Case> {
    let text = str::from_utf8(input).ok();
    let indicator = *random.pick(&[8_i64, 9, 7, 0, 10]);
    let modern = ModernIndicator::try_from(indicator).ok();
    let converted = |value: Option<&[u8]>| value.map_or(Value::Null, hex);

    vec![
        Case::validator(
            "luhnIDValidate",
            &[hex(input)],
            validity(bytes::luhn_id_validate(input)),
            text.map(|value| validity(south_african_id_validator::luhn_id_validate(value))),
        ),
        Case::validator(
            "isValidIDDate",
            &[hex(input)],
            json!(bytes::is_valid_id_date(input)),
            text.map(|value| json!(south_african_id_validator::is_valid_id_date(value))),
        ),
        Case::validator(
            "convertLegacyToModern",
            &[hex(input), json!(indicator)],
            modern.map_or(Value::Null, |modern| {
                converted(bytes::convert_legacy_to_modern(input, modern).as_deref())
            }),
            text.map(|value| {
                modern.map_or(Value::Null, |modern| {
                    converted(
                        south_african_id_validator::convert_legacy_to_modern(value, modern)
                            .as_deref()
                            .map(str::as_bytes),
                    )
                })
            }),
        ),
        Case::validator(
            "extractInfo",
            &[hex(input)],
            result_array(&bytes::extract_info(input)),
            text.map(|value| result_array(&south_african_id_validator::extract_info(value))),
        ),
        Case::validator(
            "batchValidate",
            &[json!([hex(input), hex(input)])],
            pairs(
                bytes::batch_validate([input, input])
                    .into_iter()
                    .map(|(key, result)| (key, validity(result)))
                    .collect(),
            ),
            None,
        ),
    ]
}

/// The extraction cases for one generated input, and the comparison with `other`.
fn extraction_cases(input: &[u8], other: &[u8]) -> Vec<Case> {
    let text = str::from_utf8(input).ok();

    vec![
        Case::validator(
            "extractDateComponents",
            &[hex(input)],
            date_array(bytes::extract_date_components(input)),
            text.map(|value| {
                date_array(south_african_id_validator::extract_date_components(value))
            }),
        ),
        Case::validator(
            "extractGender",
            &[hex(input)],
            backing(bytes::extract_gender(input).map(Gender::value)),
            text.map(|value| {
                backing(south_african_id_validator::extract_gender(value).map(Gender::value))
            }),
        ),
        Case::validator(
            "extractCitizenship",
            &[hex(input)],
            backing(bytes::extract_citizenship(input).map(Citizenship::value)),
            text.map(|value| {
                backing(
                    south_african_id_validator::extract_citizenship(value).map(Citizenship::value),
                )
            }),
        ),
        Case::validator(
            "isLegacyID",
            &[hex(input)],
            json!(bytes::is_legacy_id(input)),
            text.map(|value| json!(south_african_id_validator::is_legacy_id(value))),
        ),
        Case::validator(
            "wouldBeDuplicates",
            &[hex(input), hex(other)],
            json!(bytes::would_be_duplicates(input, other)),
            text.zip(str::from_utf8(other).ok()).map(|(first, second)| {
                json!(south_african_id_validator::would_be_duplicates(
                    first, second
                ))
            }),
        ),
        Case::validator(
            "batchValidate",
            &[json!([hex(input), hex(other), hex(input)])],
            pairs(
                bytes::batch_validate([input, other, input])
                    .into_iter()
                    .map(|(key, result)| (key, validity(result)))
                    .collect(),
            ),
            None,
        ),
        Case {
            call: json!({ "class": "Internal\\IdentityNumber", "method": "sanitise", "arguments": [hex(input)] }),
            bytes: hex(bytes::sanitise(input).as_bytes()),
            text: text.map(|value| hex(south_african_id_validator::sanitise(value).as_bytes())),
        },
        Case {
            call: json!({ "class": "Internal\\Luhn", "method": "isValid", "arguments": [hex(input)] }),
            bytes: json!(luhn::is_valid(input)),
            text: None,
        },
        Case {
            call: json!({ "class": "Internal\\Luhn", "method": "checkDigit", "arguments": [hex(input)] }),
            bytes: json!(luhn::check_digit(input)),
            text: None,
        },
    ]
}

/// The cases for every function, from `SOUTH_AFRICAN_ID_VALIDATOR_SEED` when it is set.
fn cases() -> Vec<Case> {
    let seed = std::env::var("SOUTH_AFRICAN_ID_VALIDATOR_SEED")
        .ok()
        .and_then(|seed| seed.parse().ok())
        .unwrap_or(0x5EED);
    let mut random = Random(seed);
    let mut cases = Vec::new();
    for _ in 0..CALLS {
        let input = if random.below(10) == 0 {
            random.junk()
        } else {
            random.identity_number()
        };
        let other = random.identity_number();
        cases.extend(validation_cases(&input, &mut random));
        cases.extend(extraction_cases(&input, &other));

        let digit = random.junk();
        let sequence = i64::try_from(random.below(20_000)).unwrap() - 5000;
        cases.extend([
            Case {
                call: json!({ "class": "Enum\\Citizenship", "method": "fromDigit", "arguments": [hex(&digit)] }),
                bytes: enum_case(
                    str::from_utf8(&digit)
                        .ok()
                        .and_then(Citizenship::from_digit)
                        .map(Citizenship::value),
                ),
                text: None,
            },
            Case {
                call: json!({ "class": "Enum\\RaceIndicator", "method": "fromDigit", "arguments": [hex(&digit)] }),
                bytes: enum_case(
                    str::from_utf8(&digit)
                        .ok()
                        .and_then(RaceIndicator::from_digit)
                        .map(RaceIndicator::value),
                ),
                text: None,
            },
            Case {
                call: json!({ "class": "Enum\\Gender", "method": "fromSequenceNumber", "arguments": [sequence] }),
                bytes: enum_case(Some(Gender::from_sequence_number(sequence).value())),
                text: None,
            },
        ]);
    }

    cases
}

/// Every generated call gives PHP's result through the byte API and the `&str` API.
#[test]
fn rust_gives_php_results_for_generated_inputs() {
    let Ok(library) = std::env::var("SOUTH_AFRICAN_ID_VALIDATOR_PHP") else {
        eprintln!("SOUTH_AFRICAN_ID_VALIDATOR_PHP is not set: the PHP parity test did not run");
        return;
    };

    let cases = cases();
    let oracle = concat!(env!("CARGO_MANIFEST_DIR"), "/tools/oracle.php");
    let binary =
        std::env::var("SOUTH_AFRICAN_ID_VALIDATOR_PHP_BINARY").unwrap_or_else(|_| "php".to_owned());
    let mut php = Command::new(binary)
        .args(["-d", "display_errors=stderr", "-d", "xdebug.mode=off"])
        .args([oracle, &library])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("PHP runs");

    let mut stdin = php.stdin.take().unwrap();
    let calls: Vec<String> = cases.iter().map(|case| case.call.to_string()).collect();
    let writer = std::thread::spawn(move || {
        for call in calls {
            writeln!(stdin, "{call}").unwrap();
        }
    });

    let answers: Vec<Value> = BufReader::new(php.stdout.take().unwrap())
        .lines()
        .map(|line| {
            let answer: Value = serde_json::from_str(&line.unwrap()).unwrap();
            answer["result"].clone()
        })
        .collect();
    writer.join().unwrap();
    assert!(php.wait().unwrap().success(), "the oracle failed");
    assert_eq!(answers.len(), cases.len(), "the oracle answered every call");

    let mut failures = Vec::new();
    for (case, php_result) in cases.iter().zip(&answers) {
        if &case.bytes != php_result {
            failures.push(format!(
                "bytes {}: rust {} php {php_result}",
                case.call, case.bytes
            ));
        }

        if let Some(text) = &case.text
            && text != php_result
        {
            failures.push(format!("str {}: rust {text} php {php_result}", case.call));
        }
    }

    assert!(
        failures.is_empty(),
        "{} of {} calls differ from PHP:\n{}",
        failures.len(),
        cases.len(),
        failures.join("\n")
    );
    eprintln!("{} generated calls match PHP", cases.len());
}
