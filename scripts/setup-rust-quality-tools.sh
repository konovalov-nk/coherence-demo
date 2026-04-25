#!/usr/bin/env bash
set -euo pipefail

echo "Installing rustup components..."
rustup component add rustfmt clippy

tools=(
  cargo-nextest
  cargo-deny
  cargo-audit
  cargo-llvm-cov
  cargo-machete
  cargo-semver-checks
  cargo-msrv
)

for tool in "${tools[@]}"; do
  echo "Installing ${tool}..."
  cargo install "${tool}" --locked
done

echo "Done. Run 'make rust-ci' to execute the quality pipeline."
