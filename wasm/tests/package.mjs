// Given the output of wasm/build-npm.sh, the npm pack tarball must install and load() its own module.
// Run: node --test wasm/tests/package.mjs (after wasm/build-npm.sh). Optional: RICEMATH_QINFO_RESULTS=<tsv>.
import assert from 'node:assert/strict';
import test from 'node:test';
import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import { mkdir, mkdtemp, readFile, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const jsDir = join(root, 'wasm', 'js');
const pkg = JSON.parse(await readFile(join(jsDir, 'package.json'), 'utf8'));
const npm = process.platform === 'win32' ? 'npm.cmd' : 'npm';

/** Recorded fixture results: the file named by RICEMATH_QINFO_RESULTS, the gate copy, or the example output. */
async function recordedResults() {
  const named = process.env.RICEMATH_QINFO_RESULTS;
  const gateCopy = join(root, 'target', 'wasm', 'fixture_results.tsv');
  if (named) return readFile(named, 'utf8');
  if (existsSync(gateCopy)) return readFile(gateCopy, 'utf8');
  return execFileSync('cargo', ['run', '--locked', '--quiet', '-p', 'ricemath-qinfo-wasm', '--example', 'fixture_results'],
    { cwd: root, encoding: 'utf8', timeout: 50000, maxBuffer: 16 * 1024 * 1024 });
}

const view = new DataView(new ArrayBuffer(8));
const fromBits = hex => { view.setBigUint64(0, BigInt(`0x${hex}`), true); return view.getFloat64(0, true); };
const bits = value => { view.setFloat64(0, value, true); return view.getBigUint64(0, true).toString(16).padStart(16, '0'); };
const list = s => (s === '-' ? [] : s.split(','));

test('package.json is publishable', () => {
  assert.ok(!Object.hasOwn(pkg, 'private'), 'no private key');
  const cargo = cargoVersion();
  assert.equal(pkg.version, cargo, 'version equals the root Cargo.toml version');
  for (const f of ['qinfo.js', 'qinfo.d.ts', 'qinfo.wasm', 'README.md', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) assert.ok(pkg.files.includes(f), `files lists ${f}`);
  assert.equal(pkg.name, '@ricemath/qinfo');
  assert.deepEqual(pkg.publishConfig, { access: 'public' });
  assert.equal(pkg.repository.directory, 'wasm/js');
});

test('package.json repository, homepage, bugs, keywords and version match the root Cargo.toml', () => {
  const repo = cargoField('repository');
  assert.ok(repo, 'root Cargo.toml repository');
  assert.equal(pkg.repository?.url, `git+${repo}.git`, 'field repository.url must be "git+" + Cargo.toml repository + ".git"');
  assert.ok(String(pkg.homepage ?? '').startsWith(repo), 'field homepage must start with the Cargo.toml repository');
  assert.ok(String(pkg.bugs?.url ?? '').startsWith(repo), 'field bugs.url must start with the Cargo.toml repository');
  assert.ok(Array.isArray(pkg.keywords) && pkg.keywords.length > 0, 'field keywords must be a non-empty list');
  assert.equal(pkg.version, cargoVersion(), 'field version must equal the root Cargo.toml version');
});

function cargoVersion() {
  const match = cargoText().match(/^version\s*=\s*"([^"]+)"/m);
  assert.ok(match, 'root Cargo.toml version');
  return match[1];
}

function cargoField(name) {
  const match = cargoText().match(new RegExp(`^${name}\\s*=\\s*"([^"]+)"`, 'm'));
  return match ? match[1] : null;
}

function cargoText() {
  return readFileSync(join(root, 'Cargo.toml'), 'utf8');
}

test('npm pack tarball installs and load() works with and without bytes', async () => {
  for (const f of ['qinfo.wasm', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) assert.ok(existsSync(join(jsDir, f)), `wasm/build-npm.sh output ${f}`);
  const work = await mkdtemp(join(tmpdir(), 'qinfo-npm-'));
  const packed = JSON.parse(execFileSync(npm, ['pack', '--json', '--pack-destination', work], { cwd: jsDir, encoding: 'utf8', timeout: 30000 }));
  const files = packed[0].files.map(f => f.path).sort();
  console.log(`npm pack files: ${files.join(' ')}`);
  assert.ok(files.includes('qinfo.wasm'), 'tarball lists qinfo.wasm');
  const allowed = new Set([...pkg.files, 'package.json']);
  for (const f of files) assert.ok(allowed.has(f), `file outside the "files" list: ${f}`);
  const tarball = join(work, packed[0].filename);
  const app = join(work, 'app');
  await mkdir(app);
  await writeFile(join(app, 'package.json'), JSON.stringify({ name: 'qinfo-package-test', private: true, type: 'module' }));
  execFileSync(npm, ['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock', tarball], { cwd: app, encoding: 'utf8', timeout: 30000 });
  const installed = join(app, 'node_modules', '@ricemath', 'qinfo');
  for (const f of files) {
    if (f === 'qinfo.wasm') continue;
    const text = readFileSync(join(installed, f), 'utf8');
    assert.ok(!text.includes('ricemath-qinfo-rust'), `tarball file ${f} must not name the old repository ricemath-qinfo-rust`);
  }
  // Import by package name from inside the temporary project, as a user does.
  const probe = join(app, 'probe.mjs');
  await writeFile(probe, "export * from '@ricemath/qinfo';\n");
  const js = await import(pathToFileURL(probe).href);

  const row = (await recordedResults()).split('\n').map(l => l.split('\t')).find(c => c[0] === 'R' && c[1] === 'f64' && c[6] === '0' && c[7] !== '-');
  assert.ok(row, 'a recorded f64 row with a value');
  const [, , name, id, intsText, argsText, , resultsText] = row;
  const ints = list(intsText).map(Number), args = list(argsText).map(fromBits);

  const noArg = await js.load();
  assert.equal(Array.from(noArg.f64.call(name, ints, args), bits).join(','), list(resultsText).join(','), `load() ${name} ${id}`);
  const withBytes = await js.load(await readFile(join(installed, 'qinfo.wasm')));
  assert.equal(Array.from(withBytes.f64.call(name, ints, args), bits).join(','), list(resultsText).join(','), `load(bytes) ${name} ${id}`);
});
