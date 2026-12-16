#!/usr/bin/env bash
# Quality checks for the model project, from fastest to slowest.
# The same script runs locally and in CI: the CI job just calls it.
# Stops at the first check that fails (non-zero exit code).
set -euo pipefail
cd "$(dirname "$0")/.."

# Read before any cargo command: the build rewrites the header.
header=c-calls-rust/rust/include/api_c.h
before=$(cat "$header")

echo "== Formatting"
cargo fmt --check

echo "== Lints"
cargo clippy --locked --all-targets -- -D warnings

echo "== Tests (unit, integration and doctests: the examples in the /// comments)"
cargo test --locked

echo "== Documentation (fails on a broken link in a /// comment)"
RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps

echo "== Coverage (for information: no threshold)"
cargo llvm-cov --locked --workspace

echo "== Dependencies (vulnerabilities, licenses, sources)"
# Without a network, checks against the last downloaded database.
timeout 60 cargo deny fetch db 2>/dev/null \
    || echo "   advisory database not refreshed (no network?)"
cargo deny --offline check

echo "== Generated C header (fails if it no longer matches the Rust code)"
[ "$before" = "$(cat "$header")" ] || { echo "$header was out of date: the build rewrote it, commit it."; exit 1; }

echo "== C and C++ applications that call the Rust module"
make -C c-calls-rust run

echo "== All green"
