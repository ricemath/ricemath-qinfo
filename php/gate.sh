#!/usr/bin/env bash
# Gate of the PHP package: generator check, build of the C library, lint, tests, page example.
set -euo pipefail
HERE="${BASH_SOURCE[0]%/*}"
cd "$HERE/.."

command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }

fail() { echo "PHP gate: $*" >&2; exit 1; }

php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || fail "PHP is older than 8.2: $(php -r 'echo PHP_VERSION;')"
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' || fail 'the PHP extension ffi is not loaded'

python3 -I tools/gen_php.py --check || fail 'generated files are stale: run python3 -I tools/gen_php.py'

cargo build --release --offline --locked -p ricemath-qinfo-capi
LIB="$PWD/target/release/libricemath_qinfo_capi.so"
[ -f "$LIB" ] || fail "the library $LIB was not built"
export RICEMATH_QINFO_LIB="$LIB"

# The replay data is the committed table tests/fixtures/values.tsv (and values_f32.tsv); no earlier step writes it.
[ -f tests/fixtures/values.tsv ] || fail 'tests/fixtures/values.tsv is missing'

for f in php/src/*.php php/tests/*.php; do
  php -l "$f" >/dev/null || fail "syntax error in $f"
done

PHP_RUN=(php -d ffi.enable=1 -d error_reporting=-1 -d display_errors=stderr)
for t in coverage loader errors replay smoke page; do
  "${PHP_RUN[@]}" "php/tests/$t.php"
done

# The example of the page: take the code and its output from the page, run it, compare.
mkdir -p target/php/vendor
printf '<?php\nrequire "%s/php/src/autoload.php";\n' "$PWD" > target/php/vendor/autoload.php
python3 -I - <<'PY'
import re
from pathlib import Path

page = Path("php/README.md").read_text()
m = re.search(r"## Quick start\s+```php\n(.*?)```\s+Output:\s+```\n(.*?)```", page, re.DOTALL)
if not m:
    raise SystemExit("PHP gate: the page has no example with its output")
Path("target/php/example.php").write_text(m.group(1))
Path("target/php/example.expected").write_text(m.group(2))
PY
(cd target/php && "${PHP_RUN[@]}" example.php > example.actual)
diff -u target/php/example.expected target/php/example.actual || fail 'the output of the example differs from the page'

echo "PHP gate ok"
