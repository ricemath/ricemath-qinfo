mkdir -p target/language-gate-tools/bin
for name in bash dirname readlink; do
  ln -sf "$(command -v "$name")" "target/language-gate-tools/bin/$name"
done
restricted_path="$PWD/target/language-gate-tools/bin"
for pair in "kotlin kotlinc" "php php" "swift swift" "vb dotnet"; do
  set -- $pair
  script="$1/gate.sh"
  tool="$2"
  status=0
  output=$(PATH="$restricted_path" bash "$PWD/$script" 2>&1) || status=$?
  if [ "$status" -ne 1 ] || ! printf '%s\n' "$output" | grep -Fxq "MISSING TOOL: $tool"; then
    echo "language gate tool check failed: $script (status $status)" >&2
    printf '%s\n' "$output" >&2
    exit 1
  fi
done
if grep -nE 'S[K]IPPED' kotlin/gate.sh php/gate.sh swift/gate.sh vb/gate.sh; then
  echo "language gate tool check failed: found a skipped-tool line" >&2
  exit 1
fi
echo "language gate tool checks passed"
