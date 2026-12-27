#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$HOME/.local/rlang/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
# A missing program is an error in the gate, not a skip (see tests/tool_present/mod.rs).
export RICEMATH_REPO_TESTS=1
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
require_tool() { command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"; }
require_target() {
  local installed target
  installed=$(rustup target list --installed) || fail "cannot list installed Rust targets"
  while IFS= read -r target; do
    if [ "$target" = "$1" ]; then return 0; fi
  done <<< "$installed"
  fail "required Rust target $1 is not installed (rustup target add $1)"
}

for tool in c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt goimports golangci-lint \
  mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy podchecker \
  prove python3 R Rscript ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc eslint prettier; do
  require_tool "$tool"
done
for target in thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu; do
  require_target "$target"
done
perl -MFFI::Platypus -e1 >/dev/null 2>&1 || fail "required Perl module FFI::Platypus is missing"
perl -MTest2::V0 -e1 >/dev/null 2>&1 || fail "required Perl module Test2::V0 is missing"
python3 -c 'import pytest' >/dev/null 2>&1 || fail "required Python module pytest is missing"
if ! Rscript -e 'library(testthat)' >/dev/null 2>&1 && [ -x "$HOME/.local/rlang/bin/Rscript" ]; then
  # the R in $HOME/.local/rlang has testthat: put only R and Rscript first, not its compilers
  R_SHIM="$(mktemp -d)"
  ln -s "$HOME/.local/rlang/bin/R" "$R_SHIM/R"
  ln -s "$HOME/.local/rlang/bin/Rscript" "$R_SHIM/Rscript"
  export PATH="$R_SHIM:$PATH"
fi
Rscript -e 'library(testthat)' >/dev/null 2>&1 || fail "required R package testthat is missing"
cargo fmt --version >/dev/null 2>&1 || fail "required Rust component rustfmt is not installed"
cargo clippy --version >/dev/null 2>&1 || fail "required Rust component clippy is not installed"
for package in @types/node typescript-eslint; do
  [ -d "$JS_TOOLS/node_modules/$package" ] || fail "required JavaScript package $package is missing"
done

# ARM64 tools are mandatory, including for hosts that run the tests through QEMU.
for tool in aarch64-linux-gnu-gcc qemu-aarch64; do
  require_tool "$tool"
done
for target in aarch64-unknown-linux-gnu; do
  require_target "$target"
done

# Java tools are checked separately so each prerequisite group can be tested in isolation.
for tool in javac java jar; do
  require_tool "$tool"
done

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs tests/gate-neon.mjs tests/gate-java.mjs

step "workflow actions are pinned by full commit hash"
node --input-type=module <<'WORKFLOW_PINS'
import { existsSync, readdirSync, readFileSync } from 'node:fs';
const folder = '.github/workflows';
let bad = false;
for (const name of existsSync(folder) ? readdirSync(folder).filter((name) => name.endsWith('.yml')) : []) {
  const path = `${folder}/${name}`;
  for (const [index, line] of readFileSync(path, 'utf8').split('\n').entries()) {
    if (!/^\s*(?:-\s*)?uses:/.test(line)) continue;
    if (!/^\s*(?:-\s*)?uses: [\w.-]+\/[\w.-]+(?:\/[\w./-]+)?@[a-fA-F0-9]{40} # \S.*$/.test(line)) {
      console.error(`gate: ERROR: ${path}:${index + 1}: workflow action must use a full commit hash and # TAG`);
      bad = true;
    }
  }
}
if (bad) process.exit(1);
WORKFLOW_PINS

step "npm workflow: npm-v* tag, publish only on a tag in environment npm, dry run on manual run, version check, pins"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "wheels workflow: py-v* trigger, publish needs wheels, id-token only on publish, version check, pins"
python3 -I tools/check_wheels_workflow.py
python3 -I tools/check_wheels_workflow.py --self-test

step "versions: python/pyproject.toml has the version of the root Cargo.toml"
python3 -I tools/check_versions.py
python3 -I tools/check_versions.py --self-test

step "third-party notices: NOTICE holds the licence texts of the compiled crates (--check)"
python3 -I tools/third_party_notices.py --check

step "licence files: npm package and C archive carry NOTICE like the root"
python3 -I - <<'NPM_C_NOTICE'
import json
from pathlib import Path

package = json.loads(Path("wasm/js/package.json").read_text(encoding="utf-8"))
assert "NOTICE" in package.get("files", []), "wasm/js/package.json files lacks NOTICE"
assert "cp \"$root/$f\" \"$root/wasm/js/$f\"" in Path("wasm/build-npm.sh").read_text(encoding="utf-8")
assert "NOTICE" in Path(".github/workflows/c-release.yml").read_text(encoding="utf-8")
NPM_C_NOTICE

step "release files: CITATION.cff and .zenodo.json"
python3 -I <<'RELEASE_FILES'
import json
import re
from pathlib import Path


def require(condition, message):
    if not condition:
        raise ValueError(message)


try:
    citation = Path("CITATION.cff").read_text(encoding="utf-8")
    fields = {}
    for line in citation.splitlines():
        match = re.fullmatch(r"([a-z-]+):\s*(.*)", line)
        if match:
            key, value = match.groups()
            require(key not in fields, f"duplicate citation field {key}")
            fields[key] = value.strip()
        owner = re.fullmatch(r'\s*(?:-\s*)?(orcid|doi|date-released):\s*(.*)', line)
        if owner:
            require(owner[2] == '""', f"citation {owner[1]} must be absent or an empty string")

    def scalar(key):
        value = fields.get(key, "")
        return json.loads(value) if value.startswith('"') else value

    require(scalar("cff-version") == "1.2.0", "citation cff-version must be 1.2.0")
    title = scalar("title")
    require(isinstance(title, str) and bool(title.strip()), "citation title is required")
    require(fields.get("license") == '"MIT OR Apache-2.0"', "citation license must be MIT OR Apache-2.0")
    zenodo = json.loads(Path(".zenodo.json").read_text(encoding="utf-8"))
    require(isinstance(zenodo, dict), "Zenodo metadata must be an object")
    require(zenodo.get("title") == title, "release titles must match")
    require(zenodo.get("license") == "MIT OR Apache-2.0", "Zenodo license must be MIT OR Apache-2.0")
    for key in ("doi", "publication_date"):
        require(zenodo.get(key) == "", f"Zenodo {key} must be an empty string")
    creators = zenodo.get("creators")
    require(isinstance(creators, list) and bool(creators), "Zenodo creators are required")
    for creator in creators:
        require(isinstance(creator, dict) and creator.get("orcid") == "", "creator orcid must be an empty string")
except (OSError, ValueError, TypeError) as error:
    raise SystemExit(f"gate: ERROR: release files: {error}") from error
RELEASE_FILES

step "crates.io package: file list and size"
python3 -I <<'CRATE_PACKAGE'
import os
import subprocess
import tarfile
import tempfile
from pathlib import Path

ALLOWED = (
    "Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
    "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff",
)
PREFIXES = ("src/", "tests/", "examples/")
# Extra paths of the Cargo.toml include list; the unit test of src/lib.rs reads each.
EXTRA = ("docs/validation-report.json", "docs/release-checklist-0.1.md")
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5_000_000


def allowed(path):
    return (
        path in ALLOWED
        or path.startswith(PREFIXES)
        or any(path == extra or (extra.endswith("/") and path.startswith(extra)) for extra in EXTRA)
    )


try:
    result = subprocess.run(
        ["cargo", "package", "--list", "--allow-dirty", "--offline"],
        capture_output=True, text=True, check=False,
    )
except OSError as error:
    raise SystemExit(f"gate: ERROR: crates.io package: cargo package --list failed: {error}") from error
if result.returncode != 0:
    raise SystemExit(f"gate: ERROR: crates.io package: cargo package --list failed:\n{result.stderr}")
paths = [line.strip() for line in result.stdout.splitlines() if line.strip()]
for path in paths:
    if not allowed(path):
        raise SystemExit(f"gate: ERROR: crates.io package: path not allowed in the package: {path}")
for path in REQUIRED:
    if path not in paths:
        raise SystemExit(f"gate: ERROR: crates.io package: required file missing from the package: {path}")
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in paths:
            if Path(path).is_file():
                tar.add(path)
    size = Path(archive).stat().st_size
finally:
    Path(archive).unlink()
if size > LIMIT:
    raise SystemExit(f"gate: ERROR: crates.io package: archive is {size} bytes, more than {LIMIT}")
print(f"crates.io package: {len(paths)} files, archive {size} bytes")
CRATE_PACKAGE

step "crates.io package: unpack the .crate file and run its tests with no python3, node or git"
python3 -I <<'PACKAGE_TEST'
import os
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

repo = Path.cwd()
target = repo / "target" / "package-test"
# A reused target folder can hold a test binary built from an earlier unpacked copy: the
# fixture path is baked in with env!("CARGO_MANIFEST_DIR") and the unpacked files keep their
# archive mtimes, so cargo does not rebuild it. Start from a clean folder every run.
shutil.rmtree(target, ignore_errors=True)
tmp = Path(tempfile.mkdtemp(prefix="qinfo-package-test-"))


def fail(message):
    raise SystemExit(f"gate: ERROR: package test: {message}")


try:
    packed = subprocess.run(
        ["cargo", "package", "--no-verify", "--allow-dirty", "--offline"],
        capture_output=True, text=True, check=False,
    )
    if packed.returncode != 0:
        fail(f"cargo package failed:\n{packed.stderr}")
    crates = sorted((repo / "target" / "package").glob("ricemath-qinfo-*.crate"))
    if len(crates) != 1:
        fail(f"expected exactly one .crate file, found {len(crates)}")
    unpack = tmp / "unpacked"
    unpack.mkdir()
    shutil.unpack_archive(str(crates[0]), str(unpack), "gztar")
    dirs = [d for d in unpack.iterdir() if d.is_dir()]
    if len(dirs) != 1:
        fail("the .crate file does not hold one folder")
    # PATH with links to the build tools and stubs for the tools that the package must not need.
    bin_dir = tmp / "bin"
    bin_dir.mkdir()
    for name in ("cargo", "rustc", "cc", "gcc", "ld", "as", "ar"):
        found = shutil.which(name)
        if found:
            (bin_dir / name).symlink_to(found)
    for name in ("python3", "node", "git"):
        stub = bin_dir / name
        stub.write_text(f"#!/bin/sh\necho '{name} is not available in the package test' >&2\nexit 127\n")
        stub.chmod(0o755)
    env = dict(os.environ, PATH=str(bin_dir), CARGO_TARGET_DIR=str(target))
    env["RUSTUP_HOME"] = env.get("RUSTUP_HOME", str(Path.home() / ".rustup"))
    env["CARGO_HOME"] = env.get("CARGO_HOME", str(Path.home() / ".cargo"))
    result = subprocess.run(
        ["cargo", "test", "--offline"], cwd=dirs[0], env=env,
        capture_output=True, text=True, check=False,
    )
    if result.returncode != 0:
        sys.stdout.write(result.stdout)
        sys.stderr.write(result.stderr)
        fail("cargo test failed in the unpacked package")
    total = sum(int(n) for n in re.findall(r"test result: ok\. (\d+) passed", result.stdout))
    print(f"package test: {total} tests passed in the unpacked package")
    if total == 0:
        fail("no test ran in the unpacked package")
finally:
    shutil.rmtree(tmp, ignore_errors=True)
PACKAGE_TEST

step "user pages: plain words, Languages line, footer, no banned text (standard-library check)"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py
python3 -I tools/bibliography.py --check

step "public function rustdoc sections (standard-library check)"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
for f in $(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true); do node --check "$f"; done
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null || true)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "batch benchmark document and README checks"
cargo test --offline --locked $J --bench batch

step "SIMD: AVX2 and forced scalar, plus no_std fallback"
cargo clippy --offline --locked $J --all-targets --features simd -- -D warnings
cargo test --offline --locked $J --features simd
RICEMATH_QINFO_FORCE_SCALAR=1 cargo test --offline --locked $J --features simd --test batch
cargo test --offline --locked $J --no-default-features --features simd --test batch

step "SIMD: ARM64 NEON clippy and batch tests under QEMU"
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc
NEON_LIBC=$(aarch64-linux-gnu-gcc -print-file-name=libc.so.6)
NEON_SYSROOT=$(dirname "$(dirname "$NEON_LIBC")")
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="qemu-aarch64 -L $NEON_SYSROOT"
cargo clippy --offline --locked $J --target aarch64-unknown-linux-gnu --all-targets --features simd -- -D warnings
cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --features simd --test batch
RICEMATH_QINFO_FORCE_SCALAR=1 cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --features simd --test batch
cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --no-default-features --features simd --test batch

step "validation report is current"
cargo run --offline --locked $J --example validation_report | diff - docs/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

step "C library: header is generated"
python3 -I tools/gen_capi.py --check
step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-qinfo-capi
mkdir -p target/capi
step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_qinfo_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke
step "C library: no_std static library for thumbv7em-none-eabihf"
cargo rustc --offline --locked $J --release -p ricemath-qinfo-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
test -s target/thumbv7em-none-eabihf/release/libricemath_qinfo_capi.a

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_qinfo_capi.a -ldl -lpthread -lm -o target/capi/example
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_qinfo_capi -lm -o target/capi/example-shared
awk '
  $0 == "<!-- expected output of capi/examples/example.c -->" { marked = 1; next }
  marked && $0 == "```text" { block = 1; marked = 0; next }
  block && $0 == "```" { exit }
  block { print }
' docs/c-api.md > target/capi/example.expected
test -s target/capi/example.expected
target/capi/example > target/capi/example.actual
diff -u target/capi/example.expected target/capi/example.actual
LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.actual
diff -u target/capi/example.expected target/capi/example-shared.actual

step "Java: compile with warnings as errors, then CoverageTest, ReplayTest and ErrorTest (4 threads) over the C library"
mkdir -p target/java
JAVA_CLASSES=$(mktemp -d "$PWD/target/java/classes-XXXXXX")
mkdir -p "$JAVA_CLASSES/main" "$JAVA_CLASSES/test"
# -restricted is off: the binding must call the native linker (the run uses --enable-native-access)
javac -Xlint:all,-restricted -Werror --release 22 -d "$JAVA_CLASSES/main" $(find java/src/main -name '*.java')
javac -Xlint:all,-restricted -Werror --release 22 -cp "$JAVA_CLASSES/main" -d "$JAVA_CLASSES/test" $(find java/src/test -name '*.java')
for java_test in CoverageTest ReplayTest ErrorTest; do
  timeout 60 java --enable-native-access=ALL-UNNAMED -Dricemath.qinfo.lib="$PWD/target/release/libricemath_qinfo_capi.so" \
    -cp "$JAVA_CLASSES/main:$JAVA_CLASSES/test" "com.ricemath.qinfo.$java_test"
done

step "Java: POM metadata and version match Cargo.toml"
python3 -I <<'JAVA_POM'
import pathlib
import tomllib
import xml.etree.ElementTree as ET

pom = ET.parse('java/pom.xml').getroot()
ns = {'m': 'http://maven.apache.org/POM/4.0.0'}
def value(path):
    return (pom.findtext('/'.join('m:' + part for part in path.split('/')), namespaces=ns) or '').strip()
version = tomllib.loads(pathlib.Path('Cargo.toml').read_text())['package']['version']
for field, expected in [('modelVersion', '4.0.0'), ('groupId', 'com.ricemath'),
                        ('artifactId', 'ricemath-qinfo'), ('version', version),
                        ('url', 'https://ricemath.com'), ('packaging', 'jar')]:
    assert value(field) == expected, f'POM {field} must be {expected}'
for field in ['name', 'description', 'developers/developer/name', 'developers/developer/id',
              'scm/connection', 'scm/developerConnection', 'scm/url']:
    assert value(field), f'POM missing {field}'
licenses = pom.findall('m:licenses/m:license', ns)
assert {item.findtext('m:name', namespaces=ns) for item in licenses} == {'MIT', 'Apache-2.0'}
assert all(item.findtext('m:url', namespaces=ns) for item in licenses)
assert not pom.findall('.//m:dependency', ns), 'Java binding must contain no dependency'
plugins = {item.findtext('m:artifactId', namespaces=ns): item for item in pom.findall('m:build/m:plugins/m:plugin', ns)}
for plugin, goal in [('maven-source-plugin', 'jar-no-fork'), ('maven-javadoc-plugin', 'jar')]:
    assert plugin in plugins, f'POM missing {plugin}'
    assert goal in [item.text for item in plugins[plugin].findall('.//m:goal', ns)]
print('Java POM metadata and version ok')
JAVA_POM

step "Java: jar bundles this platform; replay without library overrides; cleanup at process exit"
JAVA_PLATFORM=$(uname -m)
case "$JAVA_PLATFORM" in
  x86_64|amd64) JAVA_PLATFORM=linux-x86_64 ;;
  aarch64|arm64) JAVA_PLATFORM=linux-aarch64 ;;
  *) fail "unsupported gate Java platform $JAVA_PLATFORM" ;;
esac
mkdir -p "$JAVA_CLASSES/resources/native/$JAVA_PLATFORM" "$JAVA_CLASSES/tmp"
cp target/release/libricemath_qinfo_capi.so "$JAVA_CLASSES/resources/native/$JAVA_PLATFORM/"
jar --create --file "$JAVA_CLASSES/ricemath-qinfo.jar" -C "$JAVA_CLASSES/main" . -C "$JAVA_CLASSES/resources" .
for java_test in CoverageTest ReplayTest ErrorTest; do
  env -u RICEMATH_QINFO_LIB -u JAVA_TOOL_OPTIONS -u JDK_JAVA_OPTIONS -u _JAVA_OPTIONS -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH \
    timeout 60 java --enable-native-access=ALL-UNNAMED -Djava.library.path= -Djava.io.tmpdir="$JAVA_CLASSES/tmp" \
    -cp "$JAVA_CLASSES/ricemath-qinfo.jar:$JAVA_CLASSES/test" "com.ricemath.qinfo.$java_test"
done
env -u RICEMATH_QINFO_LIB -u JAVA_TOOL_OPTIONS -u JDK_JAVA_OPTIONS -u _JAVA_OPTIONS \
  timeout 60 java --enable-native-access=ALL-UNNAMED -Djava.library.path= \
  -cp "$JAVA_CLASSES/ricemath-qinfo.jar:$JAVA_CLASSES/test" com.ricemath.qinfo.ErrorTest missing-platform
test -z "$(find "$JAVA_CLASSES/tmp" -mindepth 1 -print -quit)" || fail "Java native extraction was not cleaned"

step "C#: build with warnings as errors and no package source, format check, then the console tests (replay, errors, 4 threads) over the C library"
require_tool dotnet
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1
mkdir -p target/csharp/no-package-source
for csharp_project in csharp/src/RiceMath.Qinfo.csproj csharp/tests/RiceMath.Qinfo.Tests.csproj; do
  dotnet build "$csharp_project" -c Release --nologo -warnaserror "-p:RestoreSources=$PWD/target/csharp/no-package-source"
  dotnet format "$csharp_project" --verify-no-changes --no-restore
done
RICEMATH_QINFO_LIB="$PWD/target/release/libricemath_qinfo_capi.so" \
  timeout 60 dotnet target/csharp/bin/RiceMath.Qinfo.Tests/RiceMath.Qinfo.Tests.dll

step "C#: NuGet package for this platform, then the replay built and run against that package from a local folder, no library variable"
case "$(uname -m)" in
  aarch64|arm64) NUGET_RID=linux-arm64 ;;
  *) NUGET_RID=linux-x64 ;;
esac
CARGO_VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
NUGET_DIR="$PWD/target/csharp/nupkg"
rm -rf "$NUGET_DIR" target/csharp/native target/csharp/packages target/csharp/bin/RiceMath.Qinfo.PackageTest target/csharp/obj/RiceMath.Qinfo.PackageTest
mkdir -p "$NUGET_DIR" "target/csharp/native/$NUGET_RID/native"
cp target/release/libricemath_qinfo_capi.so "target/csharp/native/$NUGET_RID/native/"
dotnet pack csharp/src/RiceMath.Qinfo.csproj -c Release --nologo -warnaserror -o "$NUGET_DIR" "-p:QinfoNativeRoot=$PWD/target/csharp/native" "-p:RestoreSources=$PWD/target/csharp/no-package-source"
NUPKG="$NUGET_DIR/RiceMath.Qinfo.$CARGO_VERSION.nupkg"
test -f "$NUPKG" || fail "the package version is not the version of Cargo.toml ($CARGO_VERSION)"
python3 - "$NUPKG" "$CARGO_VERSION" "$NUGET_RID" <<'NUGET_CHECK'
import re, sys, zipfile
path, version, rid = sys.argv[1:4]
z = zipfile.ZipFile(path)
names = z.namelist()
nuspec = z.read(next(n for n in names if n.endswith(".nuspec"))).decode()
def field(tag):
    m = re.search(rf"<{tag}(?: [^>]*)?>([^<]*)</{tag}>", nuspec)
    return m.group(1) if m else None
checks = {
    "id": "RiceMath.Qinfo",
    "version": version,
    "readme": "README.md",
    "projectUrl": "https://ricemath.com/",
}
bad = [f"{k}: {field(k)!r}, want {v!r}" for k, v in checks.items() if field(k) != v]
if 'type="expression">MIT OR Apache-2.0<' not in nuspec:
    bad.append("license expression")
if not re.search(r'<repository [^>]*url="https://github.com/ricemath/ricemath-qinfo"', nuspec):
    bad.append("repository url")
if "<dependency " in nuspec:
    bad.append("package dependency")
for need in ("README.md", "lib/net10.0/RiceMath.Qinfo.dll", "lib/net10.0/RiceMath.Qinfo.xml"):
    if need not in names:
        bad.append("missing file " + need)
if not any(n.startswith(f"runtimes/{rid}/native/") for n in names):
    bad.append("missing native library for " + rid)
if bad:
    print("package check failed: " + "; ".join(bad))
    sys.exit(1)
NUGET_CHECK
python3 - <<'NUGET_WORKFLOW'
import re, sys
text = open(".github/workflows/nuget.yml", encoding="utf-8").read()
bad = []
if "tags: ['v*']" not in text or text.count("tags:") != 1:
    bad.append("only a v* tag may start a publish")
if "workflow_dispatch:" not in text:
    bad.append("no manual start")
if not re.search(r"publish:\n(?:.*\n)*?    if: github.event_name == 'push' && github.ref_type == 'tag' && startsWith\(github.ref, 'refs/tags/v'\)", text):
    bad.append("publish job is not limited to a v* tag")
if "environment: nuget\n" not in text:
    bad.append("publish job needs environment nuget")
for line in re.findall(r"^\s*-?\s*uses:\s*(\S+)", text, re.M):
    if not re.fullmatch(r"[\w.-]+/[\w./-]+@[0-9a-f]{40}", line) or line.startswith("ricemath/"):
        bad.append("action without a full commit id or from the project owner: " + line)
if "uses: ricemath/" in text or "uses: ./" in text:
    bad.append("a uses: line names a workflow of another repository")
if "NUGET_API_KEY" not in text or "--skip-duplicate" not in text or "already on NuGet" not in text:
    bad.append("publish job lacks the secret check or the already-published check")
if bad:
    print("nuget.yml check failed: " + "; ".join(bad))
    sys.exit(1)
NUGET_WORKFLOW
dotnet build csharp/package-test/RiceMath.Qinfo.PackageTest.csproj -c Release --nologo -warnaserror "-p:QinfoPackageVersion=$CARGO_VERSION" "-p:RestoreSources=$NUGET_DIR" "-p:RestorePackagesPath=$PWD/target/csharp/packages"
env -u RICEMATH_QINFO_LIB timeout 60 dotnet target/csharp/bin/RiceMath.Qinfo.PackageTest/RiceMath.Qinfo.PackageTest.dll

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build (f64 and f32)"
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-qinfo-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_qinfo_wasm.wasm target/wasm/ricemath_qinfo_wasm.wasm
node wasm/tests/check-types.mjs target/wasm/ricemath_qinfo_wasm.wasm
cargo run --offline --locked $J --quiet -p ricemath-qinfo-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs target/wasm/ricemath_qinfo_wasm.wasm < target/wasm/fixture_results.tsv
RICEMATH_QINFO_WASM=target/wasm/ricemath_qinfo_wasm.wasm node --test wasm/tests/readme.mjs

step "WebAssembly: example of docs/wasm.md, output as in the document"
node wasm/js/example.mjs target/wasm/ricemath_qinfo_wasm.wasm > target/wasm/example.actual
awk '
  $0 == "<!-- expected output of wasm/js/example.mjs -->" { marked = 1; next }
  marked && $0 == "```text" { block = 1; marked = 0; next }
  block && $0 == "```" { exit }
  block { print }
' docs/wasm.md > target/wasm/example.expected
test -s target/wasm/example.expected
diff -u target/wasm/example.expected target/wasm/example.actual

step "Python: package name prefix is pyrmath"
a='py''rm'
b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then
  fail "old Python name prefix: rename to pyrmath"
fi

step "Python: ruff check and ruff format --check (python/)"
ruff check --config tools/lint/ruff.toml --select ALL python && ruff format --config tools/lint/ruff.toml --check python
step "Python: pyo3 module (python/pyo3, its own workspace): fmt, clippy -D warnings, build"
PYO3_ARGS="--offline --locked $J --manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3"
cargo fmt --manifest-path python/pyo3/Cargo.toml --check
PYO3_PYTHON=python3 cargo clippy $PYO3_ARGS --all-targets -- -D warnings
PYO3_PYTHON=python3 cargo build $PYO3_ARGS
mkdir -p target/pyo3/module
cp target/pyo3/debug/libpyrmathqinfo_native_pyo3.so target/pyo3/module/_native_pyo3.abi3.so
step "Python: package tests under pytest (ctypes over the C library, pyo3 errors)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-qinfo-wasm --example fixture_results > target/python/fixture_results.tsv
RICEMATH_QINFO_PYO3="$PWD/target/pyo3/module/_native_pyo3.abi3.so" PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_QINFO_LIB="$PWD/target/release/libricemath_qinfo_capi.so" RICEMATH_QINFO_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests
step "Python: wheel build (maturin, pyo3 abi3 + ctypes layer), install and replay"
command -v maturin >/dev/null 2>&1 || fail "the wheel step needs maturin (pip install --user maturin)"
{
  mkdir -p target/wheels target/wheel-run python/pyrmathqinfo/_lib
  find target/wheels -maxdepth 1 -name 'pyrmathqinfo-*.whl' -delete
  # The ctypes layer: the C library that the gate built above, in the package folder (git ignores it).
  cp target/release/libricemath_qinfo_capi.so python/pyrmathqinfo/_lib/
  bash tools/python/stage_licences.sh
  # maturin reads python/pyproject.toml in its working folder (manifest-path: python/pyo3).
  (cd python && PYO3_PYTHON=python3 maturin build --quiet --release --offline --locked -i python3 \
    --target-dir ../target/maturin -o ../target/wheels) \
    || fail "maturin could not build the wheel"
  find python/pyrmathqinfo/_lib -maxdepth 1 -type f -delete
  WHEELS=(target/wheels/pyrmathqinfo-0.2.0-cp311-abi3-*.whl)
  [ "${#WHEELS[@]}" -eq 1 ] && [ -f "${WHEELS[0]}" ] || fail "expected exactly one pyrmathqinfo-0.2.0-cp311-abi3-*.whl"
  WHEEL="${WHEELS[0]}"
  python3 -I -c 'import sys, zipfile; names = zipfile.ZipFile(sys.argv[1]).namelist(); sys.exit(not any(n.startswith("pyrmathqinfo/_lib/") and "ricemath_qinfo_capi" in n for n in names) or not any(n.startswith("pyrmathqinfo/_native_pyo3.") for n in names))' "$WHEEL" \
    || fail "the wheel $WHEEL does not hold both the pyo3 module and the C library in pyrmathqinfo/_lib/"
  python3 -I -c 'import os, sys, zipfile
z = zipfile.ZipFile(sys.argv[1])
for path in sys.argv[2:]:
    name = os.path.basename(path)
    data = open(path, "rb").read()
    if not any(m.endswith(".dist-info/licenses/" + name) and z.read(m) == data for m in z.namelist()):
        sys.exit("wheel lacks " + name + " equal to the root file")' "$WHEEL" "$PWD/LICENSE-MIT" "$PWD/LICENSE-APACHE" "$PWD/NOTICE"
  python3 -I tools/python/check_wheel_licences.py target/wheels
  python3 -m venv --clear --system-site-packages target/wheel-venv
  target/wheel-venv/bin/python -m pip install -q --no-deps --no-index "$WHEEL"
  (
    cd target/wheel-run
    unset RICEMATH_QINFO_LIB PYTHONPATH
    VENV_PYTHON="$OLDPWD/target/wheel-venv/bin/python"
    "$VENV_PYTHON" -c 'import pathlib, sys, pyrmathqinfo; sys.exit(pathlib.Path(sys.prefix).resolve() not in pathlib.Path(pyrmathqinfo.__file__).resolve().parents)' \
      || fail "pyrmathqinfo is not imported from the wheel virtual environment"
    PYTHONDONTWRITEBYTECODE=1 RICEMATH_QINFO_WHEEL="$OLDPWD/$WHEEL" RICEMATH_QINFO_RESULTS="$OLDPWD/target/python/fixture_results.tsv" \
      "$VENV_PYTHON" -m pytest -q -p no:cacheprovider "$OLDPWD/python/tests/test_replay.py" "$OLDPWD/python/pyo3/tests/test_wheel.py"
  )
}

step "Python: pyright --verifytypes: every public name of pyrmathqinfo has a complete type"
require_tool pyright
PYTHONPATH=python pyright --verifytypes pyrmathqinfo --ignoreexternal

step "Python: source package (keep.rs current, contents, install with no C library, free-threaded check)"
python3 -I tools/gen_keep.py --check
{
  SDIST_OUT=target/sdist-out
  mkdir -p "$SDIST_OUT" && find "$SDIST_OUT" -maxdepth 1 -name 'pyrmathqinfo-*.tar.gz' -delete
  python3 -I -c 'from pathlib import Path
for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
    path = Path("python") / name
    if path.is_file() and path.read_bytes() == Path(name).read_bytes():
        path.unlink()'
  (cd python && maturin sdist --out "../$SDIST_OUT" >/dev/null 2>&1) || fail "maturin could not build the source package"
  python3 -I - "$SDIST_OUT" <<'SDIST_CHECK'
import pathlib, sys, tarfile
archives = sorted(pathlib.Path(sys.argv[1]).glob("pyrmathqinfo-*.tar.gz"))
if len(archives) != 1:
    sys.exit(f"expected one source package, found {archives}")
with tarfile.open(archives[0]) as archive:
    names = archive.getnames()
for suffix in (".so", ".dylib", ".dll", ".a", ".lib", ".pyd"):
    bad = [n for n in names if n.endswith(suffix)]
    if bad:
        sys.exit(f"the source package holds a built file: {bad}")
for part in ("src/lib.rs", "capi/src/lib.rs", "python/pyo3/src/lib.rs", "python/pyo3/src/keep.rs",
             "Cargo.lock", "python/pyo3/Cargo.lock", "LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
    if not any(n.endswith("/" + part) for n in names):
        sys.exit(f"the source package misses {part}")
SDIST_CHECK
  SDIST_START=$SECONDS
  bash tools/python/sdist_install_check.sh "$SDIST_OUT" target/python/fixture_results.tsv \
    || fail "the source package does not install and replay without a C library"
  [ $((SECONDS - SDIST_START)) -lt 120 ] || fail "the source package check took 120 s or more"
  PYO3_PYTHON=python3 cargo check --offline --locked --quiet --manifest-path python/pyo3/Cargo.toml \
    --target-dir target/pyo3 --no-default-features --features free-threaded \
    || fail "python/pyo3 does not check with the free-threaded feature"
}

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
# Keep Go tool caches in the workspace. A shared home cache is not always
# writable, and golangci-lint's lock lives there, so two gates exit 3.
export GOCACHE="$PWD/target/go-build"
export STATICCHECK_CACHE="$PWD/target/staticcheck"
export GOLANGCI_LINT_CACHE="$PWD/target/golangci-lint"
mkdir -p "$GOCACHE" "$STATICCHECK_CACHE" "$GOLANGCI_LINT_CACHE"
step "Fortran: fpm build and tests over the C library (fpm, gfortran required)"
require_tool fpm
require_tool gfortran
bash fortran/test.sh

step "COBOL: cobc build and tests over the C library (cobc 3 or later required)"
require_tool cobc
bash cobol/test.sh

step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod
(cd go && go build ./... && go vet -tags ricemath_capi ./...)
for fx in go/testdata/fixtures/*; do
  base=$(basename "$fx")
  cmp -s "$fx" "tests/fixtures/$base" || fail "fixture copy differs: $fx and tests/fixtures/$base"
done
step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done
step "Go: staticcheck and golangci-lint"
(cd go && staticcheck -tags ricemath_capi ./...)
# Another gate may hold the linter lock and exit 3. The serial flag waits inside
# one process; if that process still loses the race, wait and try again.
gcl_status=3
for _gcl_attempt in 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24; do
  set +e
  (cd go && golangci-lint run --build-tags ricemath_capi --allow-serial-runners ./...)
  gcl_status=$?
  set -e
  if [ "$gcl_status" -ne 3 ]; then
    break
  fi
  read -r -t 2 <> <(:) || true
done
if [ "$gcl_status" -ne 0 ]; then
  exit "$gcl_status"
fi
step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -tags ricemath_capi -race -count=1 ./... && CGO_ENABLED=1 go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./...)
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
step "Go: the module alone (a copy of go/ outside the repository)"
go_tmp=$(mktemp -d)
git archive --format=tar HEAD go > "$go_tmp/go.tar"
tar -xf "$go_tmp/go.tar" -C "$go_tmp"
(
  cd "$go_tmp/go"
  unset RICEMATH_REPO_TESTS
  export CGO_ENABLED=0
  test "$(go list -m)" = ricemath.com/qinfo
  go build ./...
  go vet ./...
  go test -count=1 ./...
  go mod tidy -diff
)
rm -rf "$go_tmp"

perl_files() { find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort; }
step "Perl: perl -c and podchecker (perl/)"
for f in $(perl_files); do
  perl -Iperl/lib -c "$f"
done
for f in $(perl_files | grep '\.pm$'); do
  out=$(podchecker -warnings -warnings "$f" 2>&1) || { printf '%s\n' "$out"; exit 1; }
  case "$out" in *WARNING*|*ERROR*) printf '%s\n' "$out"; exit 1 ;; esac
done
step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
for f in $(perl_files); do perlcritic --profile perl/.perlcriticrc "$f"; done
bad=$(grep -nE '##[[:space:]]*no critic' $(perl_files) 2>/dev/null | grep -vE '##[[:space:]]*no critic \([A-Za-z:]+\) -- .+' || true)
if [ -n "$bad" ]; then printf '%s\n' "$bad"; exit 1; fi
step "Perl: perltidy -st shows no change"
for f in $(perl_files); do perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -; done
step "Perl: tests under prove"
cargo build --offline --locked $J --release -p ricemath-qinfo-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-qinfo-wasm --example fixture_results > target/perl/fixture_results.tsv
RICEMATH_QINFO_LIB="$PWD/target/release/libricemath_qinfo_capi.so" RICEMATH_QINFO_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t
step "Perl: standalone CPAN tarball builds and tests outside the repository"
cpan_lib="$PWD/target/release/libricemath_qinfo_capi.so"
[ "$(uname -s)" = Darwin ] && cpan_lib="$PWD/target/release/libricemath_qinfo_capi.dylib"
cpan_src=$(mktemp -d)
cpan_out=$(mktemp -d)
cp -R perl/. "$cpan_src/"
(cd "$cpan_src" && perl Makefile.PL && make distcheck && make dist) || fail "CPAN tarball build failed"
tar -xzf "$cpan_src/Math-RiceMath-Qinfo-v0.2.0.tar.gz" -C "$cpan_out"
(cd "$cpan_out/Math-RiceMath-Qinfo-v0.2.0" && perl Makefile.PL && RICEMATH_QINFO_LIB="$cpan_lib" make test) \
  || fail "standalone CPAN tarball test failed"

step "R: install the package from a copy of r/ and run its testthat tests (r/)"
cargo build --offline --locked $J --release -p ricemath-qinfo-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-qinfo-wasm --example fixture_results > target/perl/fixture_results.tsv
r_src=$(mktemp -d)
r_lib=$(mktemp -d)
cp -R r/. "$r_src/"
rm -f "$r_src"/src/*.o "$r_src"/src/*.so
RICEMATH_QINFO_LIBDIR="$PWD/target/release" RICEMATH_QINFO_INCLUDE="$PWD/capi/include" \
  R CMD INSTALL --no-test-load -l "$r_lib" "$r_src" || fail "R package install failed"
R_LIBS="$r_lib" RICEMATH_QINFO_RESULTS="$PWD/target/perl/fixture_results.tsv" \
  Rscript -e 'library(testthat); library(ricemathqinfo); test_dir("r/tests/testthat", reporter = "summary", stop_on_failure = TRUE)' \
  || fail "R tests failed"

step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check

step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
python3 -I - <<'MATLAB_LINT'
import pathlib
import re
import sys
bad = False
for path in sorted(pathlib.Path("matlab").rglob("*.m")):
    for number, line in enumerate(path.read_text().splitlines(), 1):
        style = "mh:ignore_style" in line
        metric = "pragma Justify" in line
        if (style and not re.fullmatch(r"\s*% mh:ignore_style -- \S.*", line)) or (
            metric and not re.fullmatch(
                r'\s*%\| pragma Justify\(mh_metric, "[^"\n]+", "[^"\s][^"\n]*"\);', line
            )
        ):
            print(f"{path}:{number}: a lint exception needs a reason")
            bad = True
if bad:
    sys.exit(1)
MATLAB_LINT
for t in mh_style mh_lint mh_metric; do
  # --single avoids a process pool. A pool needs a semaphore the sandbox may deny.
  if "$t" --help | grep -- '--ci' >/dev/null; then
    "$t" --single --ci matlab
  else
    "$t" --single matlab
  fi
done

step "MATLAB: MEX gateway C lint"
M_SYS="$(mkoctfile -p OCTINCLUDEDIR)"
M_INC="-Icapi/include -Imatlab/src -Imatlab/generated"
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $M_INC -isystem "$M_SYS" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $M_INC -isystem "$M_SYS"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --language=c -U__cplusplus --quiet $M_INC -I "$M_SYS" matlab/src/mex_core.c

step "MATLAB: mkoctfile --mex build and Octave tests"
M_START=$SECONDS
cargo build --offline --locked $J --release -p ricemath-qinfo-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_qinfo_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_qinfo_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-qinfo-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_QINFO_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
echo "MATLAB steps: $((SECONDS - M_START)) s"

E_START=$SECONDS
step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs functions-json --check
else
  echo "SKIPPED: excel/tools/addin.mjs is not present"
fi
step "Excel: tsc --strict --noEmit"
tsc -p excel/tsconfig.json --noEmit
tsc --strict --noEmit --target ES2023 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts

step "Excel: eslint (typescript-eslint strict) and prettier --check"
python3 -I - <<'EXCEL_LINT'
import pathlib
import re
import sys
bad = False
for path in sorted(pathlib.Path("excel").rglob("*")):
    if path.suffix not in (".ts", ".js", ".mjs"):
        continue
    for number, line in enumerate(path.read_text().splitlines(), 1):
        if "eslint-disable" in line and not re.fullmatch(
            r"\s*// eslint-disable-next-line [@\w/-]+(?:,\s*[@\w/-]+)* -- \S.*", line
        ):
            print(f"{path}:{number}: lint exception needs named rules and -- <reason>")
            bad = True
if bad:
    sys.exit(1)
EXCEL_LINT
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests

prettier --config excel/package.json --check excel
step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then
  node excel/tools/addin.mjs check-manifest
else
  echo "SKIPPED: excel/manifest.xml is not present"
fi
step "Excel: custom functions under Node over the wasm module"
RICEMATH_QINFO_WASM="$PWD/target/wasm/ricemath_qinfo_wasm.wasm" RICEMATH_QINFO_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts
step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs build target/excel/dist
else
  echo "SKIPPED: excel/tools/addin.mjs is not present"
fi
echo "Excel steps: $((SECONDS - E_START)) s"

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
XLL_START=$SECONDS
step "XLL: capi static library (windows-gnu)"
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-qinfo-capi
step "XLL: cross build with -Werror"
mkdir -p target/xll
XLL_NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-qinfo-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1)
NATIVE=$(printf '%s\n' "$XLL_NATIVE" | sed -n 's/.*native-static-libs: //p' | tail -1)
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
XLL_LIB="target/$XLL_TARGET/release/libricemath_qinfo_capi.a"
# windows-gnu pulls in libgcc_s_seh-1.dll. Wine looks up that DLL beside the
# add-in, not in the compiler library directory, and LoadLibrary then returns
# 126. Link libgcc into the image so the add-in has no extra runtime DLL.
$XLL_CC $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_qinfo.xll
$XLL_CC $XLL_FLAGS -static-libgcc excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
step "XLL: clang-tidy and cppcheck"
XLL_SYS=$($XLL_CC -print-sysroot)
XLL_WIN_INC="${XLL_SYS}/usr/x86_64-w64-mingw32/include"
if [ ! -d "$XLL_WIN_INC" ]; then XLL_WIN_INC=/usr/x86_64-w64-mingw32/include; fi
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 -std=c11 -Icapi/include -Iexcel-xll/src -isystem "$XLL_WIN_INC"
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
step "XLL: UDF harness under wine"
cargo run --offline --locked $J --quiet -p ricemath-qinfo-wasm --example fixture_results > target/xll/fixture_results.tsv
XLL_WINE_START=$SECONDS
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_qinfo.xll target/xll/fixture_results.tsv tests/fixtures
echo "XLL wine harness: $((SECONDS - XLL_WINE_START)) s"
echo "XLL steps: $((SECONDS - XLL_START)) s"

step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi

step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi

step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi

step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

printf '\nGATE GREEN\n'
