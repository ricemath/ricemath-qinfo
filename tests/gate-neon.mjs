// ARM64 gate prerequisites must fail before builds when a tool or target is absent.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import test from "node:test";

const source = readFileSync("tools/gate.sh", "utf8");
const helpers = source.slice(
  source.indexOf("fail()"),
  source.indexOf("\nfor tool"),
);
const start = source.indexOf("# ARM64 tools are mandatory");
assert.ok(start >= 0);
const checks = source.slice(
  start,
  source.indexOf('step "gate prerequisite regression tests"', start),
);

function prerequisites(missing = "") {
  return spawnSync(
    "/bin/bash",
    [
      "-c",
      `set -euo pipefail
${helpers}
command() { [ "$2" != "$MISSING" ]; }
rustup() {
  if [ "$MISSING" != aarch64-unknown-linux-gnu ]; then
    echo aarch64-unknown-linux-gnu
  fi
}
${checks}
echo prerequisites-ready`,
    ],
    { encoding: "utf8", timeout: 1000, env: { MISSING: missing } },
  );
}

for (const tool of ["aarch64-linux-gnu-gcc", "qemu-aarch64"]) {
  test(`Given no ${tool}, when the gate checks tools, then it fails by name`, () => {
    const result = prerequisites(tool);
    assert.equal(result.error, undefined);
    assert.equal(result.status, 1);
    assert.ok(result.stderr.includes(`required tool ${tool} is not installed`));
    assert.doesNotMatch(result.stdout, /SKIPPED|prerequisites-ready/);
  });
}

test("Given no ARM64 target, when the gate checks targets, then it fails by name", () => {
  const result = prerequisites("aarch64-unknown-linux-gnu");
  assert.equal(result.status, 1);
  assert.match(
    result.stderr,
    /required Rust target aarch64-unknown-linux-gnu is not installed/,
  );
  assert.doesNotMatch(result.stdout, /SKIPPED|prerequisites-ready/);
});

test("Given ARM64 tools and target, when the gate checks them, then it proceeds", () => {
  const result = prerequisites();
  assert.equal(result.status, 0, result.stderr);
  assert.match(result.stdout, /prerequisites-ready/);
});
