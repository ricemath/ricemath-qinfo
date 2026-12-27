#!/usr/bin/env bash
# Kotlin package gate: generator check, build, tests and the example of the page.
set -euo pipefail
cd "$(dirname "$0")/.."

command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
for tool in javac java python3; do
  command -v "$tool" >/dev/null 2>&1 || { echo "kotlin gate: ERROR: $tool is not installed" >&2; exit 1; }
done
KOTLIN_BIN=$(dirname "$(readlink -f "$(command -v kotlinc)")")
STDLIB="$KOTLIN_BIN/../lib/kotlin-stdlib.jar"
[ -f "$STDLIB" ] || { echo "kotlin gate: ERROR: kotlin-stdlib.jar is not in $KOTLIN_BIN/../lib" >&2; exit 1; }

echo "== Kotlin: generator check"
python3 -I tools/gen_kotlin.py --check

echo "== Kotlin: build the C library"
cargo build --release --offline --locked -p ricemath-qinfo-capi
LIB="$PWD/target/release/libricemath_qinfo_capi.so"
[ -f "$LIB" ] || { echo "kotlin gate: ERROR: $LIB was not built" >&2; exit 1; }

OUT=target/kotlin
rm -rf "$OUT"
mkdir -p "$OUT/java" "$OUT/main" "$OUT/test" "$OUT/example"

echo "== Kotlin: compile"
javac --release 22 -d "$OUT/java" $(find java/src/main/java -name '*.java')
kotlinc -Werror -jvm-target 22 -cp "$OUT/java" -d "$OUT/main" $(find kotlin/src/main/kotlin -name '*.kt')
kotlinc -Werror -jvm-target 22 -cp "$OUT/java:$OUT/main" -d "$OUT/test" $(find kotlin/src/test/kotlin -name '*.kt')

CP="$OUT/java:$OUT/main:$OUT/test:$STDLIB"
for name in coverage replay errors page; do
  echo "== Kotlin: test $name"
  timeout 120 java --enable-native-access=ALL-UNNAMED -Dricemath.qinfo.lib="$LIB" -cp "$CP" TestMainKt "$name"
done

echo "== Kotlin: example of the page"
python3 -I - "$OUT/example" <<'PY'
import pathlib
import re
import sys

page = pathlib.Path("kotlin/README.md").read_text()
code = re.search(r"## Quick start\n\n```kotlin\n(.*?)```\n\nOutput:\n\n```\n(.*?)```", page, re.S)
if code is None:
    sys.exit("kotlin gate: ERROR: the page has no example with its output")
folder = pathlib.Path(sys.argv[1])
(folder / "Example.kt").write_text(code.group(1))
(folder / "expected.txt").write_text(code.group(2))
PY
kotlinc -Werror -jvm-target 22 -cp "$OUT/java:$OUT/main" -d "$OUT/example/classes" "$OUT/example/Example.kt"
java --enable-native-access=ALL-UNNAMED -Dricemath.qinfo.lib="$LIB" -cp "$OUT/java:$OUT/main:$OUT/example/classes:$STDLIB" ExampleKt > "$OUT/example/actual.txt"
diff -u "$OUT/example/expected.txt" "$OUT/example/actual.txt"
echo "Kotlin gate ok"
