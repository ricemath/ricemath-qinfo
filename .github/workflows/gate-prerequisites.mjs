import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, readFileSync, writeFileSync, chmodSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import test from 'node:test';

const gate = resolve('tools/gate.sh');
const tools = 'R Rscript c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt goimports golangci-lint mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy podchecker prove python3 ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc'.split(' ');
const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'x86_64-pc-windows-gnu'];
const root = mkdtempSync(join(tmpdir(), 'qinfo-gate-'));
const executable = (path, body) => {
  writeFileSync(path, `#!/bin/bash\n${body}\n`);
  chmodSync(path, 0o755);
};

function runPrerequisites({ missingTool, missingTarget, failure } = {}) {
  const home = mkdtempSync(join(root, 'case-'));
  const bin = join(home, 'bin');
  mkdirSync(bin);
  const js = join(home, 'js');
  for (const name of ['@types/node', 'typescript-eslint']) {
    if (failure !== name) mkdirSync(join(js, 'node_modules', name), { recursive: true });
  }
  executable(join(bin, 'dirname'), 'printf "%s\\n" "${1%/*}"');
  for (const tool of [...tools, 'eslint', 'prettier']) {
    if (tool === missingTool) continue;
    let body = 'exit 0';
    if (tool === 'cargo') body = `
case "$*" in
  'fmt --version') ${failure === 'rustfmt' ? 'exit 9' : 'exit 0'} ;;
  'clippy --version') ${failure === 'clippy' ? 'exit 9' : 'exit 0'} ;;
esac
echo 'unexpected cargo invocation' >&2
exit 73`;
    if (tool === 'rustup') body = failure === 'rustup' ? 'exit 9' : `printf '%s\\n' ${targets.filter((target) => target !== missingTarget).join(' ')}`;
    if (tool === 'perl' && failure?.startsWith('Perl module')) body = `case "$*" in *${failure.slice(12)}*) exit 9 ;; esac`;
    if (tool === 'python3' && failure === 'pytest') body = 'exit 9';
    if (tool === 'Rscript' && failure === 'testthat') body = 'exit 9';
    executable(join(bin, tool), body);
  }
  return spawnSync('/bin/bash', [gate], {
    encoding: 'utf8', timeout: 5000,
    env: { HOME: home, PATH: bin, RICEMATH_JS_TOOLS: js },
  });
}

function failedBeforeBuild(result, message) {
  assert.equal(result.error, undefined);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.ok(result.stderr.includes(`gate: ERROR: ${message}`), result.stderr);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
}

for (const tool of [...tools, 'eslint', 'prettier']) {
  test(`missing tool ${tool} fails before builds`, () => {
    failedBeforeBuild(runPrerequisites({ missingTool: tool }), `required tool ${tool} is not installed`);
  });
}
for (const target of targets) {
  test(`missing target ${target} fails before builds`, () => {
    failedBeforeBuild(runPrerequisites({ missingTarget: target }), `required Rust target ${target} is not installed (rustup target add ${target})`);
  });
}
for (const [failure, message] of [
  ['rustup', 'cannot list installed Rust targets'],
  ['Perl module FFI::Platypus', 'required Perl module FFI::Platypus is missing'],
  ['Perl module Test2::V0', 'required Perl module Test2::V0 is missing'],
  ['pytest', 'required Python module pytest is missing'],
  ['testthat', 'required R package testthat is missing'],
  ['rustfmt', 'required Rust component rustfmt is not installed'],
  ['clippy', 'required Rust component clippy is not installed'],
  ['@types/node', 'required JavaScript package @types/node is missing'],
  ['typescript-eslint', 'required JavaScript package typescript-eslint is missing'],
]) {
  test(`unavailable ${failure} fails before builds`, () => {
    failedBeforeBuild(runPrerequisites({ failure }), message);
  });
}

function workflowCheck(content) {
  const cwd = mkdtempSync(join(root, 'workflow-'));
  if (content !== undefined) {
    mkdirSync(join(cwd, '.github/workflows'), { recursive: true });
    writeFileSync(join(cwd, '.github/workflows/ci.yml'), content);
  }
  const source = readFileSync(gate, 'utf8');
  const start = source.indexOf('step "workflow actions are pinned by full commit hash"');
  assert.ok(start >= 0, 'gate must check workflow pins');
  const end = source.indexOf('\nstep ', start + 1);
  const script = `set -euo pipefail\nstep() { :; }\nfail() { echo "gate: ERROR: $*" >&2; exit 1; }\n${source.slice(start, end < 0 ? undefined : end)}`;
  return spawnSync('/bin/bash', ['-c', script], { cwd, encoding: 'utf8', timeout: 5000 });
}

test('workflow check accepts no workflows', () => assert.equal(workflowCheck().status, 0));
test('workflow check rejects an unpinned action', () => {
  const result = workflowCheck('steps:\n  - uses: actions/checkout@v4\n');
  assert.equal(result.status, 1, result.stdout + result.stderr);
});
test('workflow check accepts a full hash with a tag comment', () => {
  const result = workflowCheck(`steps:\n  - uses: actions/checkout@${'a'.repeat(40)} # v4\n`);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

test('only repository file guards may skip a gate check', () => {
  const source = readFileSync(gate, 'utf8');
  assert.doesNotMatch(source, /\bhave(?:_go)?\b|xll_ready|CGO_ENABLED=0 go test/);
  for (const line of source.split('\n').filter((line) => line.includes('SKIPPED:'))) {
    assert.match(line, /SKIPPED: (?:no C files|excel\/(?:tools\/addin\.mjs|manifest\.xml) is not present)/);
  }
});

test('XLL link embeds libgcc so wine can load the add-in', () => {
  const source = readFileSync(gate, 'utf8');
  assert.match(source, /-static-libgcc -shared excel-xll\/src\/xll\.c/);
  assert.match(source, /-static-libgcc excel-xll\/tests\/harness\.c/);
});

for (const lintStatus of [0, 7]) {
  test(`Go lint waits for another runner and preserves lint status ${lintStatus}`, () => {
    const cwd = mkdtempSync(join(root, 'go-lint-'));
    const bin = join(cwd, 'bin');
    mkdirSync(bin);
    mkdirSync(join(cwd, 'go'));
    executable(join(bin, 'staticcheck'), 'exit 0');
    // Model the shared lock: only a runner that requests serialization may proceed.
    executable(join(bin, 'golangci-lint'), `
if [ "$*" != 'run --build-tags ricemath_capi --allow-serial-runners ./...' ]; then
  echo 'parallel golangci-lint is running' >&2
  exit 3
fi
exit ${lintStatus}`);
    const source = readFileSync(gate, 'utf8');
    const start = source.indexOf('step "Go: staticcheck and golangci-lint"');
    assert.ok(start >= 0);
    const end = source.indexOf('\nstep ', start + 1);
    const result = spawnSync('/bin/bash', ['-c', `set -euo pipefail\nstep() { :; }\n${source.slice(start, end)}`], {
      cwd, encoding: 'utf8', timeout: 5000, env: { PATH: bin },
    });
    assert.equal(result.error, undefined);
    assert.equal(result.status, lintStatus, result.stdout + result.stderr);
  });
}

test('Go lint retries when the shared lock answers 3', () => {
  const cwd = mkdtempSync(join(root, 'go-lint-retry-'));
  const bin = join(cwd, 'bin');
  mkdirSync(bin);
  mkdirSync(join(cwd, 'go'));
  const count = join(cwd, 'count');
  writeFileSync(count, '0');
  executable(join(bin, 'staticcheck'), 'exit 0');
  executable(join(bin, 'golangci-lint'), `
if [ "$*" != 'run --build-tags ricemath_capi --allow-serial-runners ./...' ]; then
  echo 'parallel golangci-lint is running' >&2
  exit 3
fi
seen=$(cat ${JSON.stringify(count)})
if [ "$seen" = 0 ]; then
  printf '1\\n' > ${JSON.stringify(count)}
  echo 'parallel golangci-lint is running' >&2
  exit 3
fi
exit 0`);
  const source = readFileSync(gate, 'utf8');
  const start = source.indexOf('step "Go: staticcheck and golangci-lint"');
  const end = source.indexOf('\nstep ', start + 1);
  const result = spawnSync('/bin/bash', ['-c', `set -euo pipefail\nstep() { :; }\n${source.slice(start, end)}`], {
    cwd, encoding: 'utf8', timeout: 15000, env: { PATH: `${bin}:/usr/bin:/bin` },
  });
  assert.equal(result.error, undefined);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.equal(readFileSync(count, 'utf8').trim(), '1');
});

function releaseCheck({ citation = readFileSync('CITATION.cff', 'utf8'), zenodo = readFileSync('.zenodo.json', 'utf8') } = {}) {
  const cwd = mkdtempSync(join(root, 'release-'));
  writeFileSync(join(cwd, 'CITATION.cff'), citation);
  writeFileSync(join(cwd, '.zenodo.json'), zenodo);
  const source = readFileSync(gate, 'utf8');
  const start = source.indexOf('step "release files: CITATION.cff and .zenodo.json"');
  assert.ok(start >= 0, 'gate must validate release files');
  const end = source.indexOf('\nstep ', start + 1);
  return spawnSync('/bin/bash', ['-c', `set -euo pipefail\nstep() { :; }\n${source.slice(start, end < 0 ? undefined : end)}`], {
    cwd, encoding: 'utf8', timeout: 5000,
  });
}

test('release files pass with empty owner fields', () => {
  const result = releaseCheck();
  assert.equal(result.error, undefined);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

test('release files reject a filled DOI in CITATION.cff', () => {
  const result = releaseCheck({ citation: `${readFileSync('CITATION.cff', 'utf8')}\ndoi: "10.0000/example"\n` });
  assert.equal(result.status, 1, result.stdout + result.stderr);
});

test('release files reject a filled DOI in .zenodo.json', () => {
  const zenodo = JSON.parse(readFileSync('.zenodo.json', 'utf8'));
  zenodo.doi = '10.0000/example';
  const result = releaseCheck({ zenodo: JSON.stringify(zenodo) });
  assert.equal(result.status, 1, result.stdout + result.stderr);
});

for (const [label, change] of [
  ['title mismatch', (value) => { value.title = 'other'; }],
  ['wrong license', (value) => { value.license = 'MIT'; }],
  ['filled publication date', (value) => { value.publication_date = '2026-01-01'; }],
  ['missing DOI', (value) => { delete value.doi; }],
  ['filled creator ORCID', (value) => { value.creators[0].orcid = 'example'; }],
  ['filled second creator ORCID', (value) => { value.creators.push({ name: 'Example', orcid: 'example' }); }],
  ['missing creators', (value) => { delete value.creators; }],
  ['empty creators', (value) => { value.creators = []; }],
]) {
  test(`release files reject Zenodo ${label}`, () => {
    const value = JSON.parse(readFileSync('.zenodo.json', 'utf8'));
    change(value);
    const result = releaseCheck({ zenodo: JSON.stringify(value) });
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, /gate: ERROR: release files:/);
  });
}
for (const [label, change] of [
  ['wrong CFF version', (value) => value.replace('cff-version: 1.2.0', 'cff-version: 1.1.0')],
  ['missing title', (value) => value.replace(/^title:.*\n/m, '')],
  ['wrong license', (value) => value.replace('MIT OR Apache-2.0', 'MIT')],
  ['filled release date', (value) => `${value}\ndate-released: "2026-01-01"\n`],
  ['filled author ORCID', (value) => value.replace('authors:', 'authors:\n  - orcid: "example"')],
]) {
  test(`release files reject citation ${label}`, () => {
    const result = releaseCheck({ citation: change(readFileSync('CITATION.cff', 'utf8')) });
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, /gate: ERROR: release files:/);
  });
}

test('release files accept explicitly empty citation owner fields', () => {
  const citation = `${readFileSync('CITATION.cff', 'utf8')}\norcid: ""\ndoi: ""\ndate-released: ""\n`;
  const result = releaseCheck({ citation });
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

test('release files reject malformed Zenodo JSON', () => {
  const result = releaseCheck({ zenodo: '{' });
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /gate: ERROR: release files:/);
});

test('CI gate job runs in the shared image by its sha256 digest', () => {
  const workflow = readFileSync('.github/workflows/ci.yml', 'utf8');
  assert.match(workflow, /^name: gate$/m);
  assert.match(workflow, /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:\nconcurrency:\n  group: gate-\$\{\{ github\.ref \}\}\n/m);
  assert.match(workflow, /^permissions:\n  contents: read$/m);
  assert.match(workflow, /^  gate:\n    runs-on: ubuntu-24\.04\n    container:\n      image: ghcr\.io\/ricemath\/ricemath-gate@sha256:[a-f0-9]{64}\n/m);
  assert.match(workflow, /image: ghcr\.io\/ricemath\/ricemath-gate@sha256:a4e8213b5523a5cd964912e30b0a91e267bc463c813272a43bc2542c72945046\n/);
  assert.doesNotMatch(workflow, /ricemath-gate:(?!\S*@sha256)/);
  assert.match(workflow, /run: nice -n 10 tools\/gate\.sh\n?$/m);
  assert.match(workflow, /run: bash \.github\/workflows\/gate-setup\.sh\n\s+- run: node --test \.github\/workflows\/gate-prerequisites\.mjs\n\s+- run: nice -n 10 tools\/gate\.sh/);
  const result = workflowCheck(workflow);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

test('CI checkout is a full clone and the workspace is a safe git directory', () => {
  const workflow = readFileSync('.github/workflows/ci.yml', 'utf8');
  assert.match(workflow, /uses: actions\/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7\.0\.1\n\s+with:\n\s+fetch-depth: 0\n/);
  assert.match(workflow, /- run: git config --global --add safe\.directory "\$GITHUB_WORKSPACE"\n/);
  assert.doesNotMatch(workflow, /fetch-depth: [1-9]/);
});

test('CI setup installs no tool, language or runtime', () => {
  const workflow = readFileSync('.github/workflows/ci.yml', 'utf8');
  assert.doesNotMatch(workflow, /rustup|setup-node|setup-go|setup-python|dtolnay|apt-get|npm install|go install/);
  const setup = setupText();
  for (const pattern of [/\bapt(?:-get)?\b/, /\bsudo\b/, /\brustup\b/, /\bnpm (?:install|i)\b/, /\bpip3? install\b/, /\bgo install\b/, /\bgem install\b/, /\bcpanm?\b/, /\bcurl\b/, /\bwget\b/]) {
    assert.doesNotMatch(setup, pattern);
  }
  const result = spawnSync('/bin/bash', [resolve('.github/workflows/gate-setup.sh')], {
    encoding: 'utf8', timeout: 5000, env: { PATH: '/nonexistent' },
  });
  assert.doesNotMatch(result.stderr, /not found|command not found/);
});

test('CI setup fetches the crates of each Cargo.lock offline-ready and stops on failure', () => {
  const home = mkdtempSync(join(root, 'setup-'));
  const bin = join(home, 'bin');
  mkdirSync(bin);
  executable(join(bin, 'cargo'), `printf '%s\\n' "cargo $*"\nexit ${0}`);
  const result = spawnSync('/bin/bash', [resolve('.github/workflows/gate-setup.sh')], {
    encoding: 'utf8', timeout: 5000, env: { HOME: home, PATH: `${bin}:/usr/bin:/bin` },
  });
  assert.equal(result.error, undefined);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stdout, /^cargo fetch --locked --manifest-path \S*Cargo\.toml$/m);
  executable(join(bin, 'cargo'), 'exit 7');
  const failed = spawnSync('/bin/bash', [resolve('.github/workflows/gate-setup.sh')], {
    encoding: 'utf8', timeout: 5000, env: { HOME: home, PATH: `${bin}:/usr/bin:/bin` },
  });
  assert.equal(failed.status, 7, failed.stdout + failed.stderr);
});

const repositoryPackageList = () => {
  const result = spawnSync('cargo', ['package', '--list', '--allow-dirty', '--offline'], { encoding: 'utf8', timeout: 30000 });
  assert.equal(result.status, 0, result.stderr);
  return result.stdout;
};

function packageCheck({ list = repositoryPackageList(), status = 0 } = {}) {
  const cwd = mkdtempSync(join(root, 'package-'));
  const bin = join(cwd, 'bin');
  mkdirSync(bin);
  writeFileSync(join(cwd, 'list.txt'), list);
  executable(join(bin, 'cargo'), `cat "${join(cwd, 'list.txt')}"\nexit ${status}`);
  const source = readFileSync(gate, 'utf8');
  const start = source.indexOf('step "crates.io package: file list and size"');
  assert.ok(start >= 0, 'gate must check the crates.io package');
  const end = source.indexOf('\nstep ', start + 1);
  return spawnSync('/bin/bash', ['-c', `set -euo pipefail\nstep() { :; }\n${source.slice(start, end < 0 ? undefined : end)}`], {
    cwd, encoding: 'utf8', timeout: 5000, env: { PATH: `${bin}:/usr/bin:/bin` },
  });
}

test('crates.io package list of this repository passes', () => {
  const result = packageCheck();
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stdout, /^crates\.io package: \d+ files, archive \d+ bytes$/m);
});

test('crates.io package rejects an extra path and names it', () => {
  const result = packageCheck({ list: `${repositoryPackageList()}tools/gate.sh\n` });
  assert.notEqual(result.status, 0);
  assert.match(result.stderr, /gate: ERROR: crates\.io package: path not allowed in the package: tools\/gate\.sh/);
});

test('crates.io package rejects a list without LICENSE-MIT', () => {
  const list = repositoryPackageList().split('\n').filter((line) => line !== 'LICENSE-MIT').join('\n');
  const result = packageCheck({ list });
  assert.notEqual(result.status, 0);
  assert.match(result.stderr, /required file missing from the package: LICENSE-MIT/);
});

test('crates.io package fails when cargo fails', () => {
  const result = packageCheck({ list: '', status: 1 });
  assert.notEqual(result.status, 0);
  assert.match(result.stderr, /gate: ERROR: crates\.io package: cargo package --list failed/);
});

// The release contract: trusted publishing with no stored token, a light check job, and
// id-token: write only in publish-crate, which runs for a pushed v* tag in environment crates-io.
const releaseTrustedOk = (text) => {
  if (/secrets\./.test(text)) return false;
  const parts = text.split(/^  (?=check:|publish-crate:)/m);
  if (parts.length !== 3) return false;
  const [, check, publish] = parts;
  return /^on:\n  push:\n    tags: \["v\*"\]\n  workflow_dispatch:\n\npermissions:\n  contents: read\n/m.test(text)
    && !/id-token|gate\.sh|crates-io/.test(check)
    && /^    needs: check\n    if: startsWith\(github\.ref, 'refs\/tags\/v'\)\n    runs-on: ubuntu-24\.04\n    environment: crates-io\n    permissions:\n      contents: read\n      id-token: write\n/m.test(publish)
    && /CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}\n$/.test(publish)
    && text.match(/steps\.auth\.outputs\.token/g).length === 1
    && text.match(/cargo publish --locked/g).length === 1;
};

test('release workflow publishes a v* tag with trusted publishing and no stored token', () => {
  const workflow = readFileSync('.github/workflows/release.yml', 'utf8');
  assert.match(workflow, /^name: release$/m);
  assert.doesNotMatch(workflow, /secrets\./);
  assert.doesNotMatch(workflow, /CARGO_REGISTRY_TOKEN: \$\{\{ secrets/);
  assert.ok(releaseTrustedOk(workflow));
  const [, check, publish] = workflow.split(/^  (?=check:|publish-crate:)/m);
  assert.match(check, /^check:\n    runs-on: ubuntu-24\.04\n/);
  assert.doesNotMatch(check, /id-token|crates-io|gate\.sh/);
  assert.match(check, /run: cargo package --locked/);
  assert.match(publish, /uses: rust-lang\/crates-io-auth-action@[a-f0-9]{40} # v1\.0\.6\n/);
  assert.match(publish, /- run: cargo publish --locked\n\s+if: steps\.exists\.outputs\.found == 'false'\n\s+env:\n\s+CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}\n$/);
  for (const line of workflow.split('\n').filter((text) => /^\s*(?:-\s*)?uses:/.test(text))) {
    assert.match(line, /@[a-f0-9]{40} # \S+$/, line);
  }
  const result = workflowCheck(workflow);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

test('release workflow with a stored token, id-token in check, gate in check or no environment fails the check', () => {
  const workflow = readFileSync('.github/workflows/release.yml', 'utf8');
  assert.ok(releaseTrustedOk(workflow));
  const secretToken = workflow.replace('CARGO_REGISTRY_TOKEN: ${{ steps.auth.outputs.token }}', 'CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}');
  assert.notEqual(secretToken, workflow);
  assert.ok(!releaseTrustedOk(secretToken));
  const jobLevel = workflow.replace('    environment: crates-io\n', '    environment: crates-io\n    env:\n      CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n');
  assert.notEqual(jobLevel, workflow);
  assert.ok(!releaseTrustedOk(jobLevel));
  const idInCheck = workflow.replace('  check:\n    runs-on: ubuntu-24.04\n', '  check:\n    runs-on: ubuntu-24.04\n    permissions:\n      id-token: write\n');
  assert.notEqual(idInCheck, workflow);
  assert.ok(!releaseTrustedOk(idInCheck));
  const idRemoved = workflow.replace('      id-token: write\n', '');
  assert.notEqual(idRemoved, workflow);
  assert.ok(!releaseTrustedOk(idRemoved));
  const noEnvironment = workflow.replace('    environment: crates-io\n', '');
  assert.notEqual(noEnvironment, workflow);
  assert.ok(!releaseTrustedOk(noEnvironment));
  const checkRunsGate = workflow.replace('      - run: cargo fetch --locked\n', '      - run: tools/gate.sh\n');
  assert.notEqual(checkRunsGate, workflow);
  assert.ok(!releaseTrustedOk(checkRunsGate));
});

// Each tool that the gate needs and the runner image lacks must be named in the setup.
const setupText = () => readFileSync('.github/workflows/gate-setup.sh', 'utf8');
const installed = { maturin: 'maturin==', ruff: 'ruff==', pytest: 'pytest==', tsc: 'typescript@', gofumpt: 'gofumpt@', goimports: 'goimports@', staticcheck: 'staticcheck@', 'golangci-lint': 'golangci-lint@', mh_lint: 'miss_hit==', 'clang-tidy': 'clang-tidy', cppcheck: 'cppcheck', wine: 'wine', octave: 'octave', perltidy: 'perltidy', perlcritic: 'libperl-critic-perl', 'x86_64-w64-mingw32-gcc': 'gcc-mingw-w64-x86-64', eslint: 'eslint@', prettier: 'prettier@' };

for (const [tool, marker] of Object.entries(installed)) {
  test(`setup installs ${tool}`, () => {
    assert.ok(setupText().includes(marker), `gate-setup.sh does not install ${tool}`);
  });
}

test('setup fetches every Cargo.lock of the repository', () => {
  const list = spawnSync('git', ['ls-files', '--', 'Cargo.lock', '**/Cargo.lock'], { encoding: 'utf8' });
  assert.equal(list.status, 0, list.stderr);
  for (const lock of list.stdout.split('\n').filter(Boolean)) {
    const dir = lock.replace(/Cargo\.lock$/, '');
    const wanted = dir === '' ? 'cargo fetch --locked\n' : `--manifest-path ${dir}Cargo.toml`;
    assert.ok(setupText().includes(wanted), `gate-setup.sh does not fetch ${lock}`);
  }
});
