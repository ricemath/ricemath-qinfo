// Given native dispatcher/core results, the WASM export layer must produce identical bits.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { readFile } from 'node:fs/promises';
import { load, QinfoError } from '../js/qinfo.js';
const module = await WebAssembly.compile(await readFile(process.argv[2]));
assert.deepEqual(WebAssembly.Module.imports(module), [], 'module imports');
const m = await load(module), x = m.exports;
const buffer = new ArrayBuffer(8), view = new DataView(buffer);
const fromBits = hex => { view.setBigUint64(0, BigInt(`0x${hex}`), true); return view.getFloat64(0, true); };
const bits = value => { view.setFloat64(0, value, true); return view.getBigUint64(0, true).toString(16).padStart(16, '0'); };
const list = s => s === '-' ? [] : s.split(',');
let input = '';
for await (const chunk of process.stdin) input += chunk;
if (input.trimEnd().endsWith('END 1010')) {
  const binary = fileURLToPath(new URL('../../target/debug/examples/fixture_results', import.meta.url));
  const extra = execFileSync(binary, ['--extended'], { encoding: 'utf8', timeout: 30000, maxBuffer: 16 * 1024 * 1024 }).trimEnd().split('\n');
  assert.equal(extra.pop(), 'END 2098');
  const original = input.trimEnd().split('\n');
  assert.equal(original.pop(), 'END 1010'); assert.equal(original.length, 1010);
  input = [...original, ...extra.filter(line => !/\tvalues(?:_f32)?\.tsv:/.test(line)), 'END 2098'].join('\n');
}
const counts = { f64: 0, f32: 0 }, seen = new Set(), differences = [];
let end;
for (const line of input.trimEnd().split('\n')) {
  if (line.startsWith('END ')) { assert.equal(end, undefined, 'duplicate END'); end = Number(line.slice(4)); continue; }
  assert.equal(end, undefined, 'row after END');
  const [tag, precision, name, id, intsText, argsText, codeText, resultsText, field, ...extra] = line.split('\t');
  assert.equal(tag, 'R'); assert.equal(extra.length, 0); assert.ok(Object.hasOwn(counts, precision));
  counts[precision]++; seen.add(`${precision}:${name}`);
  const number = m.functionNames.indexOf(name);
  assert.ok(number >= 0, `unknown function ${name}`);
  const ints = list(intsText).map(Number), args = list(argsText).map(fromBits);
  const ia = x.rm_qinfo_wasm_ints(ints.length), aa = x.rm_qinfo_wasm_args(args.length);
  new Int32Array(x.memory.buffer, ia, ints.length).set(ints);
  new Float64Array(x.memory.buffer, aa, args.length).set(args);
  const code = x[precision === 'f64' ? 'rm_qinfo_wasm_call' : 'rm_qinfo_wasm_call_f32'](number);
  const fail = what => differences.push(`${precision} ${name} ${id}: ${what}`);
  if (code !== Number(codeText)) fail(`code ${code} != ${codeText}`);
  if (code === 0) {
    const values = new Float64Array(x.memory.buffer, x.rm_qinfo_wasm_result_ptr(), x.rm_qinfo_wasm_result_len());
    if (Array.from(values, bits).join(',') !== list(resultsText).join(',')) fail('result count or bits');
  } else {
    const bytes = new Uint8Array(x.memory.buffer, x.rm_qinfo_wasm_detail_ptr() + 48, 32);
    const actual = new TextDecoder().decode(bytes.subarray(0, bytes.indexOf(0)));
    if (actual !== (field === '-' ? '' : field)) fail(`field ${actual} != ${field}`);
  }
}
assert.equal(counts.f64 + counts.f32, end, 'END count');
const extended = seen.has('f64:conditional_entropy');
assert.equal(end, extended ? 2098 : 1010, 'total rows');
assert.equal(counts.f64, extended ? 1049 : 505); assert.equal(counts.f32, counts.f64);
for (const precision of Object.keys(counts)) for (const name of extended ? m.functionNames : m.functionNames.slice(0, 31)) assert.ok(seen.has(`${precision}:${name}`), `missing ${precision} ${name}`);
if (differences.length) { console.error(differences.slice(0, 20).join('\n')); process.exit(1); }
// Inputs and printed concurrence from capi/examples/example.c.
const bell = Array(32).fill(0);
for (const i of [0, 3, 12, 15]) bell[2 * i] = 0.5;
const mixed = [0.5, 0, 0, 0, 0, 0, 0.5, 0];
const werner = bell.map((v, i) => i % 2 === 0 ? 0.7 * v + (i % 10 === 0 ? 0.075 : 0) : 0);
// Every function is covered by native core/dispatcher and wasm bit comparisons.
assert.deepEqual(m.f64.gellMannVector(2, mixed), m.f64.call('gell_mann_vector', [2], mixed));
let checks = 0;
for (const f of [m.f64, m.f32]) {
  const reduced = f.partialTrace(2, 2, 'A', bell);
  const cases = [
    [reduced, f.call('partial_trace', [2, 2, 0], bell)],
    [f.vonNeumannEntropy(2, reduced), f.call('von_neumann_entropy', [2], reduced)[0]],
    [f.concurrence(werner), f.call('concurrence', [], werner)[0]],
    [f.negativity(2, 2, werner), f.call('negativity', [2, 2], werner)[0]],
    [f.fidelity(2, reduced, mixed), f.call('fidelity', [2], [...reduced, ...mixed])[0]],
  ];
  const kraus = f.qubitChannelKraus('Depolarizing', 0.3), raw = f.call('qubit_channel_kraus', [3], [0.3]);
  cases.push([kraus, { count: raw[0], operators: raw.slice(1) }]);
  for (const [actual, expected] of cases) { assert.deepEqual(actual, expected); checks++; }
}
assert.equal(m.f64.concurrence(werner).toPrecision(15), '0.550000000000000'); checks++;
assert.throws(() => m.f64.purity(0, mixed), e => e instanceof QinfoError && e.code === 257 && e.kindName === 'invalid_input' && e.field === 'd'); checks++;
const cargo = await readFile(new URL('../../Cargo.toml', import.meta.url), 'utf8');
assert.equal(m.version, cargo.match(/^version\s*=\s*"([^"]+)"/m)[1]); checks++;
console.log(`wasm replay: ${end} fixture rows with equal bits (f64 ${counts.f64}, f32 ${counts.f32}), ${checks} wrapper checks`);
