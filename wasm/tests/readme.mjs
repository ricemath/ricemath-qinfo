// Given wasm/js/README.md (the npm page), its sections, links and first Node example must hold.
// Run: node --test wasm/tests/readme.mjs (after a release build of the WebAssembly module).
// Optional: RICEMATH_QINFO_WASM=<module file>.
import assert from 'node:assert/strict';
import test from 'node:test';
import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import { copyFile, mkdir, mkdtemp, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const jsDir = join(root, 'wasm', 'js');
const readme = readFileSync(join(jsDir, 'README.md'), 'utf8');
const npm = process.platform === 'win32' ? 'npm.cmd' : 'npm';

const SECTIONS = ['# @ricemath/qinfo', '## Install', '## Example (Node)', '## Example (browser)', '## Functions',
  '## Errors', '## Numbers and accuracy', '## Documentation', '## Licence'];

/** Heading lines of levels 1 and 2, outside code blocks. */
function headings(text) {
  return text.replace(/^```[\s\S]*?^```/gm, '').split('\n').filter(line => /^##? /.test(line)).map(line => line.trimEnd());
}

/** Lines that name the old repository, each with its line number. */
function oldNameLines(text) {
  return text.split('\n').flatMap((line, n) => (line.includes('ricemath-qinfo-rust') ? [`line ${n + 1}: ${line}`] : []));
}

/** Targets of inline links, reference links and autolinks, and bare http URLs. */
function links(text) {
  const patterns = [/\]\(\s*([^)\s]*)/g, /^\s*\[[^\]]+\]:\s*(\S+)/gm, /<([a-z]+:\/\/[^>]*)>/gi, /\b(http:\/\/\S+)/g];
  return patterns.flatMap(pattern => Array.from(text.matchAll(pattern), match => match[1]));
}

function noOldName(text) {
  const bad = oldNameLines(text);
  assert.equal(bad.length, 0, `README names ricemath-qinfo-rust:\n${bad.join('\n')}`);
}

/** The release module of this checkout: the named file, the cargo output, or the wasm/build-npm.sh copy. */
function builtModule() {
  const named = process.env.RICEMATH_QINFO_WASM;
  if (named) return resolve(named);
  const found = [join(root, 'target', 'wasm32-unknown-unknown', 'release', 'ricemath_qinfo_wasm.wasm'), join(jsDir, 'qinfo.wasm')]
    .find(path => existsSync(path));
  assert.ok(found, 'build the module first: wasm/build-npm.sh');
  return found;
}

test('the sections are in the order of the npm page', () => {
  assert.deepEqual(headings(readme), SECTIONS);
});

test('every link starts with https://', () => {
  const found = links(readme);
  assert.ok(found.length > 0, 'the README has a link');
  for (const target of found) assert.ok(target.startsWith('https://'), `link must start with https://: ${target}`);
});

test('no line names ricemath-qinfo-rust', () => {
  noOldName(readme);
});

test('a line that names ricemath-qinfo-rust fails and is named', () => {
  const sample = '# title\nSee https://github.com/ricemath/ricemath-qinfo-rust now.\n';
  assert.throws(() => noOldName(sample), /line 2: See https:\/\/github\.com\/ricemath\/ricemath-qinfo-rust now\./);
});

test('the first Node example runs on the built package and prints the output of its comments', async () => {
  const section = readme.split(/^## Example \(Node\)$/m)[1]?.split(/^## /m)[0] ?? '';
  const code = section.match(/^```js\n([\s\S]*?)^```$/m)?.[1];
  assert.ok(code, 'a js block under ## Example (Node)');
  assert.match(code, /\bload\(\)/, 'the example calls load() with no argument');
  const expected = code.split('\n').filter(line => line.includes('console.log(')).map(line => {
    const comment = line.match(/;\s*\/\/ (.*)$/);
    assert.ok(comment, `console.log line without an expected output comment: ${line}`);
    return comment[1];
  });
  assert.ok(expected.length > 0, 'the example prints something');

  // Pack a staged copy of the package, so the source tree does not change.
  const work = await mkdtemp(join(tmpdir(), 'qinfo-readme-'));
  const stage = join(work, 'stage');
  const app = join(work, 'app');
  await mkdir(stage);
  await mkdir(app);
  for (const f of ['package.json', 'qinfo.js', 'qinfo.d.ts', 'README.md']) await copyFile(join(jsDir, f), join(stage, f));
  for (const f of ['LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) await copyFile(join(root, f), join(stage, f));
  await copyFile(builtModule(), join(stage, 'qinfo.wasm'));
  const options = { encoding: 'utf8', timeout: 30000 };
  const cache = ['--cache', join(work, 'cache')];
  const packed = JSON.parse(execFileSync(npm, ['pack', '--json', '--pack-destination', work, ...cache], { ...options, cwd: stage }));
  await writeFile(join(app, 'package.json'), JSON.stringify({ name: 'qinfo-readme-test', private: true, type: 'module' }));
  execFileSync(npm, ['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock', ...cache, join(work, packed[0].filename)],
    { ...options, cwd: app });
  await writeFile(join(app, 'example.mjs'), code);
  const output = execFileSync(process.execPath, ['example.mjs'], { ...options, cwd: app });
  assert.deepEqual(output.trimEnd().split('\n'), expected);
});
