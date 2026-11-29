# south-african-id-validator (Rust)

Rust port of the PHP library `MarjovanLier/SouthAfricanIDValidator`
(`../SouthAfricanIDValidator`), built like `../stringmanipulation-rs`; compare with it when in
doubt. The PHP library is the reference: match its results exactly, quirks included.

## Rules

- `tests/golden/` must stay byte for byte the same as the PHP `tests/Golden/fixtures`. Never edit
  it here: change the PHP tests, run `composer golden:record` there, merge, then copy the
  fixtures and move `PHP_LIBRARY_REF` in `.github/workflows/ci.yml` to that PHP commit.
- Every bug, gap or fix found here (fuzz finding, proof counterexample, surviving mutant,
  untested case) goes into the PHP library first as a unit or feature test with its golden case,
  then into the Rust tests. A behaviour change needs the owner's approval and then lands in both
  libraries in the same step; until then, port PHP's behaviour as it is and report it.
- A new PHP test class is ported to `src/unit_tests/` (from `tests/Unit`) or `tests/feature/`
  (from `tests/Feature`) with the same test names in snake case, data sets and expected values.
- A PHP call Rust's types cannot make goes into `INEXPRESSIBLE` in `src/golden.rs` with the
  reason and the Rust test that covers it instead.
- 100% line coverage (`cargo llvm-cov`) and every mutant caught (`cargo mutants`). Reshape code
  that has only equivalent mutants; never exclude a mutant or a line.
- Lints are at deny (Cargo.toml `[lints]`); fix the code, never `#[allow]`. Every item has a doc
  comment, tests included.
- Do not tag, release or publish to crates.io without the owner's approval. Conventional commits
  with sign-off, on branches with pull requests; South African English, no em or en dashes.

## Commands

```bash
cargo fmt --all --check && cargo clippy --all-targets && cargo test   # the check job
cargo llvm-cov --all-targets --fail-under-lines 100 --ignore-filename-regex 'src/(golden|unit_tests)'
cargo mutants --no-shuffle                                            # every mutant caught
SOUTH_AFRICAN_ID_VALIDATOR_PHP=../SouthAfricanIDValidator cargo test --test e2e_php_parity -- --nocapture
scripts/seed-corpus.sh && (cd fuzz && cargo +nightly fuzz run luhn_id_validate -- -max_total_time=60)
scripts/prove.sh kani --harness <name> --exact                        # one Kani run at a time
scripts/prove.sh verus
```
