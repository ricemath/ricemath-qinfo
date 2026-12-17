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
link="-L$lib -lricemath_qinfo_capi -Wl,-rpath,$lib"
cd fortran
fpm build --flag "$flags" --link-flag "$link"
fpm test --flag "$flags" --link-flag "$link" -- "$root/tests/fixtures/values.tsv"
fpm run --example --all --flag "$flags" --link-flag "$link"
