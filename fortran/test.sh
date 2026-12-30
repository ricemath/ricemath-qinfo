#!/usr/bin/env bash
# Builds the C library (if needed), then builds and tests the Fortran package with fpm.
# Run from anywhere: fortran/test.sh
set -euo pipefail
export PATH="$HOME/.local/rlang/bin:$PATH"
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
cargo build --offline --locked --release -p ricemath-qinfo-capi
lib="$root/target/release"
flags="-std=f2018 -Wall -Wextra -Werror -ffree-line-length-none"
export LIBRARY_PATH="$lib${LIBRARY_PATH:+:$LIBRARY_PATH}"
export LD_LIBRARY_PATH="$lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
export RICEMATH_FIXTURES="$root/tests/fixtures"
cd fortran
fpm build --flag "$flags"
fpm test --flag "$flags" -- "$root/tests/fixtures/values.tsv"
fpm run --example --all --flag "$flags"
