#!/bin/sh
# Build the claim validator from source and run it against the
# bundled sample: a full check, then the built-in self-test.
# Needs only rustc (edition 2021) and a temporary directory.
set -e
cd "$(dirname "$0")"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
rustc --edition 2021 claim-validator.rs -o "$work/claim-validator"
"$work/claim-validator" check sample/refs sample/ledger.tsv sample/sources
"$work/claim-validator" self-test sample/refs sample/ledger.tsv sample/sources "$work/self-test"
echo "sample check and self-test: PASS"
