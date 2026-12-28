#!/usr/bin/env bash
# Swift package gate: generator check, build, XCTest tests and the example of the page.
set -euo pipefail
cd "$(dirname "$0")/.."

command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }
for tool in cargo python3; do
  command -v "$tool" >/dev/null 2>&1 || { echo "swift gate: ERROR: $tool is not installed" >&2; exit 1; }
done

echo "== Swift: generator check"
python3 -I tools/gen_swift.py --check

echo "== Swift: build the C library"
cargo build --release --offline --locked -p ricemath-qinfo-capi
LIBDIR="$PWD/target/release"
[ -f "$LIBDIR/libricemath_qinfo_capi.so" ] || { echo "swift gate: ERROR: the C library was not built" >&2; exit 1; }

OUT="$PWD/target/swift"
mkdir -p "$OUT/example"
LINK=(-Xlinker -L"$LIBDIR" -Xlinker -rpath -Xlinker "$LIBDIR")

echo "== Swift: tests (warnings are errors)"
swift test --package-path swift --scratch-path "$OUT" -Xswiftc -warnings-as-errors "${LINK[@]}" 2>&1 | tee "$OUT/test.log"
if grep -qiE "skipped|XCTSkip" "$OUT/test.log"; then
  echo "swift gate: ERROR: a test was skipped" >&2
  exit 1
fi
COUNT=$(grep -E "Executed [0-9]+ tests?," "$OUT/test.log" | tail -n 1 | sed -E 's/.*Executed ([0-9]+) tests?,.*/\1/')
if [ -z "$COUNT" ] || [ "$COUNT" -lt 1 ]; then
  echo "swift gate: ERROR: no XCTest test was executed" >&2
  exit 1
fi
if ! grep -qE "Executed [0-9]+ tests?, with 0 failures" "$OUT/test.log"; then
  echo "swift gate: ERROR: a test failed" >&2
  exit 1
fi
echo "Swift tests executed: $COUNT"

echo "== Swift: example of the page"
python3 -I - "$OUT/example" <<'PY'
import pathlib
import re
import sys

page = pathlib.Path("swift/README.md").read_text()
found = re.search(r"## Quick start\n\n```swift\n(.*?)```\n\nOutput:\n\n```\n(.*?)```", page, re.S)
if found is None:
    sys.exit("swift gate: ERROR: the page has no example with its output")
folder = pathlib.Path(sys.argv[1])
(folder / "main.swift").write_text(found.group(1))
(folder / "expected.txt").write_text(found.group(2))
PY
diff -u "$OUT/example/main.swift" swift/Sources/RiceMathQinfoExample/main.swift
swift build --package-path swift --scratch-path "$OUT" -Xswiftc -warnings-as-errors "${LINK[@]}" --product RiceMathQinfoExample
"$OUT/debug/RiceMathQinfoExample" > "$OUT/example/actual.txt"
diff -u "$OUT/example/expected.txt" "$OUT/example/actual.txt"
echo "Swift gate ok"
