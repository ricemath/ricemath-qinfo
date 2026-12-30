#!/usr/bin/env bash
# Visual Basic gate: build the example and the tests over the C# assembly, run them, and check the page.
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/.."

command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }

export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1
cargo build --release --offline --locked -p ricemath-qinfo-capi
LIB="$PWD/target/release/libricemath_qinfo_capi.so"
test -f "$LIB"

# The replay data is the committed table that the C# step replays; it is copied, not read from an earlier step.
mkdir -p target/vb/nosrc target/vb/data
cp tests/fixtures/values.tsv target/vb/data/values.tsv

for project in vb/example/Example.vbproj vb/tests/RiceMath.Qinfo.Vb.Tests.vbproj; do
  dotnet build "$project" -c Release --nologo -warnaserror "-p:RestoreSources=$PWD/target/vb/nosrc"
done

RICEMATH_QINFO_LIB="$LIB" timeout 60 dotnet target/vb/bin/RiceMath.Qinfo.Vb.Tests/RiceMath.Qinfo.Vb.Tests.dll \
  target/vb/data/values.tsv vb/README.md

# The example and its output come from the page.
python3 -I - <<'PY'
import re
from pathlib import Path

page = Path("vb/README.md").read_text()
code = re.search(r"```vb\n(.*?)```\n\s*Output:\n\s*```\n(.*?)```", page, re.DOTALL)
assert code, "page has no vb example with its output"
Path("target/vb/page-example.vb").write_text(code.group(1))
Path("target/vb/page-output.txt").write_text(code.group(2))
assert code.group(1) == Path("vb/example/Program.vb").read_text(), "vb/example/Program.vb differs from the page"
PY
RICEMATH_QINFO_LIB="$LIB" timeout 60 dotnet target/vb/bin/Example/Example.dll > target/vb/example-output.txt
diff target/vb/page-output.txt target/vb/example-output.txt
echo "Visual Basic: tests and example passed"
