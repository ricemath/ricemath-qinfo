#!/usr/bin/env bash
# Builds the C library, then builds and runs the COBOL tests with cobc (GnuCOBOL 3 or later).
# Run from anywhere: cobol/test.sh
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
command -v cobc >/dev/null 2>&1 || { echo "cobol/test.sh: cobc (GnuCOBOL 3 or later) is not installed" >&2; exit 1; }
major="$(cobc --version | sed -n '1s/.*) \([0-9]*\)\..*/\1/p')"
[ "${major:-0}" -ge 3 ] || { echo "cobol/test.sh: cobc must be GnuCOBOL 3 or later" >&2; exit 1; }
cargo build --offline --locked --release -p ricemath-qinfo-capi
lib="$root/target/release"
out="$root/target/cobol"
mkdir -p "$out"
python3 -I cobol/tests/flatten.py tests/fixtures/values.tsv "$out/values.flat"
cobc -x -free -I cobol/copy -o "$out/replay" cobol/tests/replay.cob -L"$lib" -lricemath_qinfo_capi -Q "-Wl,-rpath,$lib" -fstatic-call
"$out/replay" "$out/values.flat"
cobc -x -free -I cobol/copy -o "$out/example" cobol/examples/example.cob -L"$lib" -lricemath_qinfo_capi -Q "-Wl,-rpath,$lib" -fstatic-call
"$out/example" | tee "$out/example.actual"
# The program of the page must compile, run, and print the output block of the page.
python3 -I cobol/tests/page_check.py extract cobol/README.md "$out/page.cob" "$out/page.expected"
cobc -x -fstatic-call -I cobol/copy -o "$out/page" "$out/page.cob" -L"$lib" -lricemath_qinfo_capi -Q "-Wl,-rpath,$lib"
"$out/page" > "$out/page.actual"
python3 -I cobol/tests/page_check.py compare "$out/page.expected" "$out/page.actual"
for data in "$root"/tests/data/*.tsv; do
  name="$(basename "$data" .tsv)"
  case "$name" in *_f32 | plain_api) continue ;; esac
  python3 -I cobol/tests/flatten.py "$data" "$out/$name.flat"
  "$out/replay" "$out/$name.flat"
done
