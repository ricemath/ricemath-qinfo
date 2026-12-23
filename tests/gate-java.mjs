// Exercise the gate's Java checks without changing repository sources.
import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { spawnSync } from 'node:child_process';
import test from 'node:test';

const source = readFileSync('tools/gate.sh', 'utf8');
const helpers = source.slice(source.indexOf('fail()'), source.indexOf('\nfor tool'));
const start = source.indexOf('for tool in javac java; do');
assert.ok(start >= 0, 'Java tools must be required');
const checks = source.slice(start, source.indexOf('\nstep ', start));

for (const missing of ['javac', 'java']) {
  test(`Given missing ${missing}, when Java prerequisites run, then the gate fails by name`, () => {
    const result = spawnSync('/bin/bash', ['-c', `set -euo pipefail
${helpers}
command() { [ "$2" != "$MISSING" ]; }
${checks}
echo prerequisites-ready`], {
      encoding: 'utf8', timeout: 1000, env: { MISSING: missing },
    });
    assert.equal(result.error, undefined);
    assert.equal(result.status, 1);
    assert.match(result.stderr, new RegExp(`required tool ${missing} is not installed`));
    assert.doesNotMatch(result.stdout, /prerequisites-ready/);
  });
}

const compileStart = source.indexOf('step "Java: compile');
assert.ok(compileStart >= 0, 'the gate must compile Java');
const compile = source.slice(compileStart, source.indexOf('\nstep ', compileStart + 1));

function compileFixture(body) {
  const cwd = mkdtempSync(join(tmpdir(), 'qinfo-gate-java-'));
  const main = join(cwd, 'java/src/main/java/com/ricemath/qinfo');
  const tests = join(cwd, 'java/src/test/java/com/ricemath/qinfo');
  mkdirSync(main, { recursive: true });
  mkdirSync(tests, { recursive: true });
  writeFileSync(join(main, 'Example.java'), `package com.ricemath.qinfo;\n${body}\n`);
  for (const name of ['CoverageTest', 'ReplayTest', 'ErrorTest']) {
    writeFileSync(join(tests, `${name}.java`), `package com.ricemath.qinfo;
public final class ${name} {
    private ${name}() { }
    public static void main(String[] args) { System.out.println("${name} ran"); }
}
`);
  }
  return spawnSync('/bin/bash', ['-c', `set -euo pipefail\nstep() { :; }\n${compile}`], {
    cwd, encoding: 'utf8', timeout: 20000,
  });
}

test('Given valid Java, when the gate compiles it, then all three test programs run', () => {
  const result = compileFixture('public final class Example { private Example() { } }');
  assert.equal(result.error, undefined);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  for (const name of ['CoverageTest', 'ReplayTest', 'ErrorTest']) {
    assert.match(result.stdout, new RegExp(`${name} ran`));
  }
});

for (const [kind, body, diagnostic] of [
  ['error', 'public final class Example { deliberate error }', /error:/],
  ['warning', 'public final class Example { private Example() { } java.util.List raw; }', /warnings found and -Werror specified/],
]) {
  test(`Given a Java ${kind}, when the gate compiles it, then it fails before tests`, () => {
    const result = compileFixture(body);
    assert.equal(result.error, undefined);
    assert.notEqual(result.status, 0, result.stdout + result.stderr);
    assert.match(result.stderr, diagnostic);
    assert.doesNotMatch(result.stdout, /Test ran/);
  });
}
