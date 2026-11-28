#!/usr/bin/env bash
# Contrôles qualité du projet modèle, du plus rapide au plus long.
# Le même script tourne en local et en CI : le job de CI ne fait que l'appeler.
# S'arrête au premier contrôle qui échoue (code de retour non nul).
set -euo pipefail
cd "$(dirname "$0")/.."

echo "== Formatage"
cargo fmt --check

echo "== Lints"
cargo clippy --locked --all-targets -- -D warnings

echo "== Tests"
cargo test --locked

echo "== Couverture (seuil de départ : 80 % des lignes)"
cargo llvm-cov --locked --workspace --fail-under-lines 80

echo "== Dépendances (vulnérabilités, licences, sources)"
cargo deny check

echo "== Application C qui appelle le module Rust"
make -C c-appelle-rust run

echo "== Tout est vert"
