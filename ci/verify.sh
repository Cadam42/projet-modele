#!/usr/bin/env bash
# Quality checks for the model project, from fastest to slowest.
# The same script runs locally and in CI: the CI job just calls it.
# Stops at the first check that fails (non-zero exit code).
set -euo pipefail
cd "$(dirname "$0")/.."

echo "== Formatting"
cargo fmt --check

echo "== Lints"
cargo clippy --locked --all-targets -- -D warnings

echo "== Tests (unit, integration and doctests: the examples in the /// comments)"
cargo test --locked

echo "== Documentation (fails on a broken link in a /// comment)"
RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps

echo "== Coverage (starting threshold: 80 % of lines)"
cargo llvm-cov --locked --workspace --fail-under-lines 80

echo "== Dependencies (vulnerabilities, licenses, sources)"
cargo deny check

echo "== C application that calls the Rust module"
make -C c-calls-rust run

echo "== All green"
