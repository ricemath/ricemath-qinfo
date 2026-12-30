#!/usr/bin/env bash
# Install the Python source package into a new virtual environment with NO built C library,
# check that the ctypes layer loaded the pyo3 module file, then run the replay test.
# Usage: tools/python/sdist_install_check.sh <folder with the .tar.gz> <results file>
set -euo pipefail

[ "$#" -eq 2 ] || { echo "usage: $0 <folder with the .tar.gz> <results file>" >&2; exit 2; }
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
SDIST_DIR="$(cd "$1" && pwd)"
RESULTS="$(cd "$(dirname "$2")" && pwd)/$(basename "$2")"
[ -f "$RESULTS" ] || { echo "no results file: $RESULTS" >&2; exit 2; }
shopt -s nullglob
ARCHIVES=("$SDIST_DIR"/pyrmathqinfo-*.tar.gz)
[ "${#ARCHIVES[@]}" -eq 1 ] || { echo "expected one pyrmathqinfo-*.tar.gz in $SDIST_DIR" >&2; exit 2; }

WORK="$(mktemp -d "${TMPDIR:-/tmp}/qinfo-sdist.XXXXXX")"
trap 'chmod -R u+w "$WORK" 2>/dev/null; rm -rf "$WORK"' EXIT
unset RICEMATH_QINFO_LIB PYTHONPATH
python3 -m venv --system-site-packages "$WORK/venv"
if [ -x "$WORK/venv/bin/python" ]; then PY="$WORK/venv/bin/python"; else PY="$WORK/venv/Scripts/python.exe"; fi

if python3 -c 'import maturin' >/dev/null 2>&1; then
  "$PY" -m pip install --quiet --no-deps --no-build-isolation "${ARCHIVES[0]}"
else
  # maturin is only a program: unpack, build the wheel offline, install it.
  mkdir "$WORK/unpacked" "$WORK/wheel"
  tar -xzf "${ARCHIVES[0]}" -C "$WORK/unpacked"
  UNPACKED=("$WORK"/unpacked/*/)
  (cd "${UNPACKED[0]}" && PYO3_PYTHON="$PY" maturin build --release --offline -i "$PY" --out "$WORK/wheel")
  "$PY" -m pip install --quiet --no-deps --no-index "$WORK"/wheel/*.whl
fi

mkdir "$WORK/run"
cd "$WORK/run"
"$PY" -I - <<'PY'
import importlib.util, pathlib, sys
spec = importlib.util.find_spec("pyrmathqinfo")
folder = pathlib.Path(spec.origin).resolve().parent
if (folder / "_lib").exists():
    sys.exit(f"the install has {folder / '_lib'}")
if pathlib.Path(sys.prefix).resolve() not in folder.parents:
    sys.exit(f"pyrmathqinfo is not installed in the virtual environment: {folder}")
import pyrmathqinfo._native as native
loaded = native.module_file()
if loaded is None or not pathlib.Path(loaded).is_file():
    sys.exit("the pyo3 module file was not found")
if not hasattr(native.LIB, "rm_qinfo_version"):
    sys.exit("the module file does not export the C functions")
print("ctypes layer loaded:", loaded)
PY
PYTHONDONTWRITEBYTECODE=1 RICEMATH_QINFO_RESULTS="$RESULTS" \
  "$PY" -m pytest -q -p no:cacheprovider "$ROOT/python/tests/test_replay.py"
