// Exercise the gate's Java checks without changing repository sources.
import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { spawnSync } from 'node:child_process';
import test from 'node:test';

const source = readFileSync('tools/gate.sh', 'utf8');
const helpers = source.slice(source.indexOf('fail()'), source.indexOf('\nfor tool'));
const start = source.indexOf('for tool in javac java jar; do');
assert.ok(start >= 0, 'Java tools must be required');
const checks = source.slice(start, source.indexOf('\nstep ', start));

for (const missing of ['javac', 'java', 'jar']) {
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


test('Given the Maven workflow, when inspected, then publishing requires a v tag and all platform replays', () => {
  const workflow = readFileSync('.github/workflows/maven.yml', 'utf8');
  assert.match(workflow, /tags: \['v\*'\]/);
  assert.match(workflow, /workflow_dispatch:/);
  const publish = workflow.slice(workflow.indexOf('  publish:'));
  assert.match(publish, /needs: replay/);
  assert.match(publish, /if: github.event_name == 'push' && github.ref_type == 'tag' && startsWith\(github.ref, 'refs\/tags\/v'\)/);
  assert.match(publish, /environment: maven-central/);
  assert.match(publish, /Version already on Maven Central; nothing to publish/);
  assert.match(publish, /Maven Central publish requires secret/);
  assert.match(publish, /error.code != 404/);
  for (const line of workflow.split('\n').filter((line) => /^\s*(?:-\s*)?uses:/.test(line))) {
    assert.match(line, /uses: [\w.-]+\/[\w.-]+@[a-f0-9]{40} # /);
    assert.doesNotMatch(line, /uses: ricemath\/|\/.github\/workflows\//);
  }
  const matrix = (value) => [...value.matchAll(/- target: (\S+)\n\s+os: (\S+)/g)].map((match) => match.slice(1));
  // The Java jar has the baseline platforms only: no level build and no Windows on ARM64 library.
  const archives = readFileSync('.github/workflows/c-release.yml', 'utf8')
    .split('          - target: ').slice(1)
    .filter((entry) => /level: baseline/.test(entry) && !entry.startsWith('aarch64-pc-windows-msvc'))
    .map((entry) => `          - target: ${entry}`)
    .join('');
  assert.deepEqual(matrix(workflow), matrix(archives));
  assert.match(workflow, /matrix: \*platforms/);
  assert.match(workflow, /needs: jar/);
  assert.match(workflow, /-Djava.library.path= -cp/);
  assert.match(workflow, /mvn -B -ntp -f java\/pom.xml package/);
});

const pomStart = source.indexOf('step "Java: POM');
function pomCheck(pom) {
  assert.ok(pomStart >= 0, 'gate must validate the POM');
  const cwd = mkdtempSync(join(tmpdir(), 'qinfo-pom-'));
  mkdirSync(join(cwd, 'java'));
  writeFileSync(join(cwd, 'java/pom.xml'), pom);
  writeFileSync(join(cwd, 'Cargo.toml'), readFileSync('Cargo.toml'));
  const script = source.slice(pomStart, source.indexOf('\nstep ', pomStart + 1));
  return spawnSync('/bin/bash', ['-c', `set -euo pipefail\nstep() { :; }\n${script}`], {
    cwd, encoding: 'utf8', timeout: 5000,
  });
}

test('Given a complete POM, when the gate checks it, then metadata and Cargo version pass', () => {
  const result = pomCheck(readFileSync('java/pom.xml', 'utf8'));
  assert.equal(result.status, 0, result.stderr);
});

for (const [name, change] of [
  ['malformed XML', () => '<project>'],
  ['wrong version', (s) => s.replace(/<version>[^<]+/, '<version>999.0.0')],
  ['missing developer', (s) => s.replace(/<developers>[\s\S]*?<\/developers>/, '')],
  ['missing license', (s) => s.replace(/<license>.*?<\/license>/, '')],
  ['missing source jar', (s) => s.replace('jar-no-fork', 'invalid')],
  ['missing javadoc jar', (s) => s.replace('maven-javadoc-plugin', 'invalid')],
  ['runtime dependency', (s) => s.replace('</project>', '<dependencies><dependency/></dependencies></project>')],
]) {
  test(`Given POM ${name}, when the gate checks it, then it fails`, () => {
    const result = pomCheck(change(readFileSync('java/pom.xml', 'utf8')));
    assert.notEqual(result.status, 0, result.stdout + result.stderr);
  });
}


const mavenWorkflow = readFileSync('.github/workflows/maven.yml', 'utf8');
const centralScript = mavenWorkflow.match(/          python3 - <<'PY'\n([\s\S]*?)          PY/g).at(-1)
  .replace(/^          python3 - <<'PY'\n/, '').replace(/          PY$/, '')
  .replace(/^          /gm, '');
for (const [status, tag, expected] of [[200, 'correct', 'false'], [404, 'correct', 'true'], [500, 'correct', null], [404, 'v0.0.0', null]]) {
  test(`Given Central status ${status} and tag ${tag}, when checked, then publication is ${expected ?? 'rejected'}`, () => {
    const output = join(mkdtempSync(join(tmpdir(), 'qinfo-central-')), 'output');
    const result = spawnSync('python3', ['-c', `
import urllib.request, urllib.error
from unittest.mock import patch, MagicMock
response = MagicMock()
response.__enter__.return_value.status = 200
error = urllib.error.HTTPError('https://example.invalid', ${status}, 'test', None, None)
with patch('urllib.request.urlopen', return_value=response, side_effect=${status === 200 ? 'None' : 'error'}):
    exec(${JSON.stringify(centralScript)})
`], { encoding: 'utf8', timeout: 5000, env: {
      ...process.env, GITHUB_OUTPUT: output,
      TAG: tag === 'correct' ? `v${readFileSync('Cargo.toml', 'utf8').match(/^version = "([^"]+)"/m)[1]}` : tag,
    }});
    assert.equal(result.error, undefined);
    if (expected === null) assert.notEqual(result.status, 0);
    else {
      assert.equal(result.status, 0, result.stderr);
      assert.equal(readFileSync(output, 'utf8'), `publish=${expected}\n`);
    }
  });
}

const secretScript = mavenWorkflow.match(/          for name in CENTRAL_USERNAME[\s\S]*?          done/)[0]
  .replace(/^          /gm, '');
for (const missing of ['CENTRAL_USERNAME', 'CENTRAL_PASSWORD', 'SIGNING_KEY', 'SIGNING_PASSWORD']) {
  test(`Given missing ${missing}, when publication validates secrets, then it stops with the secret name`, () => {
    const env = Object.fromEntries(['CENTRAL_USERNAME', 'CENTRAL_PASSWORD', 'SIGNING_KEY', 'SIGNING_PASSWORD'].map((key) => [key, key === missing ? '' : 'test-value']));
    const result = spawnSync('/bin/bash', ['-c', secretScript], { encoding: 'utf8', timeout: 1000, env });
    assert.equal(result.status, 1);
    assert.match(result.stderr, new RegExp(`requires secret ${missing}`));
    assert.doesNotMatch(result.stderr, /test-value/);
  });
}
