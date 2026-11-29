# south-african-id-validator

A Rust port of the PHP library
[marjovanlier/south-african-id-validator](https://github.com/MarjovanLier/SouthAfricanIDValidator):
validates and decodes 13-digit South African identity numbers (YYMMDDSSSSCAZ) with the same
results as PHP, quirks included.

- No `unsafe`. One runtime dependency, [`stringmanipulation`](https://crates.io/crates/stringmanipulation),
  the Rust port of the PHP library's own dependency, for the date check.
- The library code cannot panic: Clippy denies `unwrap`, `expect`, `panic` and indexing.
- Two APIs: `&str` functions at the crate root, and the same functions for bytes in
  `south_african_id_validator::bytes`, which also accept invalid UTF-8 as PHP does.
- Tested against the PHP library with the same golden files, a differential test against live
  PHP, mutation testing and full line coverage, and checked further with fuzz tests and formal
  proofs (Kani and Verus).

```rust
use south_african_id_validator::{
    Gender, ModernIndicator, Validity, convert_legacy_to_modern, extract_info, luhn_id_validate,
};

assert_eq!(luhn_id_validate("800101 5009 087"), Validity::Valid);
assert_eq!(luhn_id_validate("8001015009387"), Validity::InvalidCitizenship);

let info = extract_info("8001015009087");
assert!(info.valid());
assert_eq!(info.gender(), Some(Gender::Male));

let modern = convert_legacy_to_modern("8001015009004", ModernIndicator::Unspecified);
assert_eq!(modern.as_deref(), Some("8001015009087"));
```

## Functions

| PHP (`SouthAfricanIDValidator::`) | Rust | Returns |
|---|---|---|
| `luhnIDValidate()` | `luhn_id_validate(&str)` | `Validity` (`Valid`, `Invalid`, `InvalidCitizenship` for PHP `true`, `false`, `null`) |
| `isValidIDDate()` | `is_valid_id_date(&str)` | `bool` |
| `convertLegacyToModern($id, $indicator)` | `convert_legacy_to_modern(&str, ModernIndicator)` | `Option<Cow<str>>` |
| `extractInfo()` | `extract_info(&str)` | `IdValidationResult` |
| `extractDateComponents()` | `extract_date_components(&str)` | `Option<DateComponents>` |
| `extractGender()` | `extract_gender(&str)` | `Option<Gender>` |
| `extractCitizenship()` | `extract_citizenship(&str)` | `Option<Citizenship>` |
| `isLegacyID()` | `is_legacy_id(&str)` | `bool` |
| `batchValidate()` | `batch_validate(impl IntoIterator<Item = &str>)` | `Vec<(&str, Validity)>` |
| `wouldBeDuplicates()` | `would_be_duplicates(&str, &str)` | `bool` |
| `IdentityNumber::sanitise()` (internal in PHP) | `sanitise(&str)` | `String` |
| `Luhn::isValid()`, `Luhn::checkDigit()` (internal in PHP) | `luhn::is_valid`, `luhn::check_digit` | `bool`, `u8` |
| `Gender::fromSequenceNumber()` | `Gender::from_sequence_number(i64)` | `Gender` |
| `Citizenship::fromDigit()`, `RaceIndicator::fromDigit()` | `from_digit(&str)` | `Option<Self>` |
| `RaceIndicator::cases()`, `description()`, `isLegacy()` | `RaceIndicator::ALL`, `description()`, `is_legacy()` | |
| `->value` on an enum | `value()` | `&'static str`, PHP's backing value |
| `IDValidationResult`, `DateComponents` | `IdValidationResult`, `DateComponents` | accessor methods |

## Where the Rust API differs from PHP

| PHP | Rust | Reason |
|---|---|---|
| `null` and non-string inputs | `&str` or `&[u8]` parameters | The type system rules them out. PHP's `batchValidate()` skips non-string items; a Rust batch holds strings only, which gives the same result. |
| `luhnIDValidate()` returns `true`, `false` or `null` | `Validity` | The three outcomes get names. |
| `extractGender()` and `extractCitizenship()` return strings | enums | `value()` gives PHP's string. |
| `convertLegacyToModern($id, $int)` returns `null` for an indicator other than 8 or 9 | `ModernIndicator` (8 or 9); `ModernIndicator::try_from(i64)` returns `InvalidModernIndicator` | An invalid indicator is an error you see before the call. |
| `IDValidationResult` and `DateComponents` implement `ArrayAccess` and throw on `offsetSet()`, `offsetUnset()` and unknown offsets | private fields with accessor methods | Assigning a field or reading one by name does not compile, so the exceptions cannot happen. |
| `new SouthAfricanIDValidator()` | free functions | There is no state to construct. |

Behaviour that PHP's tests pin, and this crate keeps, as both libraries replay the same golden
files: `convert_legacy_to_modern` validates the digits but copies the raw input's first 11
bytes and reads the race indicator at raw byte 12, so formatting characters there change the
result; the extract functions and `is_legacy_id` read the digits of any 13-digit number without
validating it; `batch_validate` keys its result by the raw input, one entry per distinct input.

## How it is tested

```text
PHP unit and feature tests ──record──> golden files ──replay──> PHP GoldenFileTest
                                           │  (byte for byte the same in both repositories)
                                           └─────────replay──> Rust golden test (both APIs)

PHP unit and feature tests ──port──> Rust unit tests (src/unit_tests) and feature tests (tests/feature)

generated inputs ──> tools/oracle.php (PHP library) ──┐
        └──────────> Rust (both APIs) ────────────────┴──> e2e_php_parity: every result equal
```

- **Unit tests**: every PHP unit test class (`tests/Unit`) is a Rust module in
  `src/unit_tests/` with the same tests, data sets and expected values, and each source module
  tests its own parts (the Luhn arithmetic, the digit type, the date check).
- **Feature tests**: every PHP feature test class (`tests/Feature`) is a module in
  `tests/feature/`, through the public API. `tests/feature/api.rs` covers the Rust contract the
  PHP tests cannot express: types, borrowing, errors, and the `&str` and byte APIs agreeing.
- **Golden files**: `tests/golden/` is a byte-for-byte copy of the PHP library's
  `tests/Golden/fixtures`: every library call each PHP test and data set makes, with its result.
  `src/golden.rs` replays all of them through both Rust APIs and compares each result in the
  PHP encoding. The few calls Rust's types cannot make (ArrayAccess, non-string batch items,
  constructing the validator) are listed in the replay with the reason and the Rust test that
  covers them instead, and the replay fails on any other call it cannot run. CI fails when the
  copy differs from the PHP library at the pinned commit.
- **End to end**: `tests/e2e_php_parity.rs` generates 34,000 calls per seed from identity
  numbers with noise (separators, multibyte characters, invalid UTF-8, NUL bytes, missing and
  extra digits) and compares both Rust APIs with the PHP library through `tools/oracle.php`.
  Set `SOUTH_AFRICAN_ID_VALIDATOR_PHP` to a checkout of the PHP library with `composer install`
  run; CI runs it on PHP 8.4, 8.5 and 8.6 with four seeds.
- **Coverage**: CI fails below 100% line coverage of the library (`cargo llvm-cov`).
- **Mutation testing**: CI runs `cargo mutants` and fails when a mutant survives. Code whose
  only surviving mutants are equivalent is reshaped rather than excluded: digits are a
  ten-variant type, so every lookup by digit is an exhaustive match with no unreachable arm.
- **Fuzzing**: `fuzz/` holds cargo-fuzz targets for every public function, outside the
  published crate. Each checks that the function does not panic, that both APIs agree, and the
  properties that must hold (a valid number has a valid date, citizenship digit and checksum; a
  payload with its check digit is valid and with any other last digit is not; sanitised output
  is ASCII digits only). `scripts/seed-corpus.sh` seeds every target with the golden inputs, and
  CI fuzzes each target for 30 seconds.
- **Formal proofs**: Kani proofs sit in a `#[cfg(kani)] mod proofs` beside each module's tests:
  the check digit is the one valid last digit of every 12-digit payload, every digit maps to a
  race indicator (0 to 7 legacy) and 0 to 2 to a citizenship, the gender boundary is 5000 for
  every `i64`, parsing (and the gender, citizenship and race indicator it gives) never panics
  for any 14 bytes, and validation and conversion never panic for any input of 12 to 14 bytes,
  whatever the date check answers. Verus proves the Luhn doubling and check
  digit arithmetic for every input in `verus/luhn.rs`, as checked copies:
  `tests/verus_copies.rs` fails when a copy differs from `src/luhn.rs`. CI runs both; locally,
  `scripts/prove.sh kani` and `scripts/prove.sh verus` cap solver memory and time.
- **Benchmarks**: `cargo bench` runs criterion benchmarks of every public function.

### Keeping the golden files in step

The PHP library is the source of the golden files. A bug, a gap or a fix that the Rust work
finds (a fuzz finding, a proof counterexample, a surviving mutant, an untested case) goes into
the PHP library first, as a unit or feature test with its golden case recorded by
`composer golden:record`. The fixtures are then copied here unchanged, `PHP_LIBRARY_REF` in
`.github/workflows/ci.yml` moves to that PHP commit, and the Rust test is ported, so both
golden suites stay identical.

## Licence

MIT or Apache 2.0, at your option.
