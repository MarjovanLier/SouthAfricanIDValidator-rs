#!/usr/bin/env bash
# Seeds every fuzz target's corpus (fuzz/corpus/<target>/) with each distinct string argument in
# the golden files, so fuzzing starts from the inputs the PHP tests chose. A `{"bytes": hex}`
# argument is written as its raw bytes. Needs jq and xxd.
#
# Use: scripts/seed-corpus.sh
set -euo pipefail

cd "$(dirname "$0")/.."
seeds=$(mktemp -d)
trap 'rm -rf "$seeds"' EXIT

find tests/golden -name '*.json' -print0 |
    xargs -0 jq -r '.[].calls[].arguments[] | if type == "string" then ("s" + (. | @base64)) elif type == "object" and has("bytes") then ("h" + .bytes) else empty end' |
    sort -u |
    while IFS= read -r line; do
        file="$seeds/$(printf '%s' "$line" | shasum | cut -c1-16)"
        case "$line" in
        s*) printf '%s' "${line#s}" | base64 --decode >"$file" ;;
        h*) printf '%s' "${line#h}" | xxd -r -p >"$file" ;;
        esac
    done

for target in $(cd fuzz && cargo +nightly fuzz list); do
    mkdir -p "fuzz/corpus/$target"
    cp "$seeds"/* "fuzz/corpus/$target/"
done

echo "seeded $(find "$seeds" -type f | wc -l | tr -d ' ') inputs into each fuzz target"
