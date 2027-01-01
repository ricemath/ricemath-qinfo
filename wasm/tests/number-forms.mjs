// Given indexed number forms, coverage and checked conversions must hold.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import test from 'node:test';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { load, QinfoError } from '../js/qinfo.js';

const path = process.env.RICEMATH_QINFO_WASM ?? 'target/wasm32-unknown-unknown/release/ricemath_qinfo_wasm.wasm';
const q = await load(await readFile(path));
test('Given rounded ratio inputs, when precision or range is lost, then an error is raised', () => {
  for (const input of [9007199254740993n, { num: 1n, den: 0n }, 1n << 63n, -(1n << 63n) - 1n]) {
    assert.throws(() => q.f64.qubitChannelKrausRatio('BitFlip', input), QinfoError);
  }
});
test('Given finite input beyond f32, when narrowed, then an error is raised', () => {
  assert.throws(() => q.f64.qubitChannelKrausF32('BitFlip', 2 ** 128), QinfoError);
});

const source = await readFile(new URL('../js/qinfo.js', import.meta.url), 'utf8');
const table = [...source.matchAll(/\["(\w+)", "(\w+)", "(\w+)", "(\w+)"\]/g)];
const index = (await readFile(new URL('../../docs/number-forms.tsv', import.meta.url), 'utf8')).trim().split('\n').slice(1).map(line => {
  const [module, name, f64, f32, uncertain, ratio, integer, formula, example, reason] = line.split('\t');
  return { module, name, f64, f32, uncertain, ratio, integer, formula, example, reason };
});
let recording = process.env.RICEMATH_QINFO_RESULTS ? await readFile(process.env.RICEMATH_QINFO_RESULTS, 'utf8') : '';
if (!recording || recording.trimEnd().endsWith('END 1010')) {
  recording = execFileSync(fileURLToPath(new URL('../../target/debug/examples/fixture_results', import.meta.url)), ['--extended'],
    { encoding: 'utf8', timeout: 30000, maxBuffer: 16 * 1024 * 1024 });
}
const recorded = recording.split('\n').map(line => line.split('\t'));
const view = new DataView(new ArrayBuffer(8));
const fromBits = hex => { view.setBigUint64(0, BigInt(`0x${hex}`), true); return view.getFloat64(0, true); };
const list = text => text === '-' ? [] : text.split(',');

function argumentsFor(name, i, a) {
  const [d, db] = i, size = 2 * d * d;
  const split = n => [a.slice(0, n), a.slice(n)];
  const special = {
    kron: [d, a.slice(0, size), db, a.slice(size)],
    partial_trace: [d, db, i[2] === 0 ? 'A' : 'B', a],
    partial_transpose: [d, db, i[2] === 0 ? 'A' : 'B', a],
    pauli_expectation: [i.map(n => 'IXYZ'[n]).join(''), a],
    partial_trace_multi: [i.slice(1, 1 + d), i.slice(1 + d), a],
    permute_subsystems: [i.slice(1, 1 + d), i.slice(1 + d), a],
    qubit_channel_kraus: [['BitFlip', 'PhaseFlip', 'BitPhaseFlip', 'Depolarizing', 'AmplitudeDamping', 'PhaseDamping'][d], a[0]],
    pauli_channel_kraus: a,
    generalized_amplitude_damping_kraus: a,
    renyi_entropy: [d, a[0], a.slice(1)],
    depolarize: [d, a[0], a.slice(1)],
    process_fidelity: [d, ...split(2 * db)],
    average_gate_fidelity: [d, ...split(2 * db)],
    apply_kraus: [d, ...split(a.length - size)],
    relative_entropy: [d, ...split(size)],
    fidelity: [d, ...split(size)],
    trace_distance: [d, ...split(size)],
    bures_distance: [d, ...split(size)],
    hilbert_schmidt_distance: [d, ...split(size)],
    jensen_shannon_divergence: [d, ...split(size)],
    negativity: [d, db, a], log_negativity: [d, db, a],
    realign: [d, db, a], ccnr_norm: [d, db, a],
    kraus_from_stinespring: [d, db, a], complementary_channel: [d, ...split(2 * db)],
    conditional_entropy: [d, db, a], mutual_information: [d, db, a], i_concurrence: [d, db, a],
  };
  return special[name] ?? (i.length ? [d, a] : [a]);
}

for (const [, member, name] of table) {
  const row = index.find(row => row.name === name);
  assert.ok(row, `missing shared index row: ${name}`);
  for (const [column, suffix] of [['f32', 'F32'], ['ratio', 'Ratio']]) {
    assert.equal(typeof q.f64[member + suffix], row[column] === '-' ? 'undefined' : 'function', `${member}${suffix} coverage`);
  }
  if (row.f32 !== '-') test(`Given ${name} inputs, when F32 runs, then native single precision agrees`, () => {
    const fixture = recorded.find(r => r[0] === 'R' && r[1] === 'f32' && r[2] === name && r[6] === '0');
    assert.ok(fixture, `successful f32 fixture for ${name}`);
    const args = argumentsFor(name, list(fixture[4]).map(Number), list(fixture[5]).map(fromBits));
    const expected = q.f32[member](...args);
    assert.deepEqual(q.f64[member + 'F32'](...args), expected);
    assert.deepEqual(q.f32[member + 'F32'](...args), expected);
  });
}

// These inputs are the examples in docs/number-forms.tsv, not fixture values.
const examples = {
  densityFromGellMann: [3, Array(8).fill(0)],
  pauliChannelKraus: [0.25, 0.125, 0.125],
  generalizedAmplitudeDampingKraus: [0.25, 0.5],
  qubitChannelKraus: ['BitFlip', 0.25],
  depolarize: [2, 0.25, [1, 0, 0, 0, 0, 0, 0, 0]],
  shannonEntropy: [[0.5, 0.5]],
  renyiEntropy: [2, 2, [0.5, 0, 0, 0, 0, 0, 0.5, 0]],
  haarState: [2, [0, 0, 4, 0]],
  haarUnitary: [2, [1, 0, 0, 0, 0, 0, 1, 0]],
};
const exact = n => Number.isInteger(n) ? BigInt(n) : { num: BigInt(n * 8), den: 8n };
for (const [, member, name, kinds] of table) {
  if (index.find(row => row.name === name).ratio === '-') continue;
  test(`Given the indexed ${name} example, when Ratio runs, then the plain result agrees`, () => {
    const args = examples[member];
    assert.ok(args, `missing indexed example ${member}`);
    assert.deepEqual(q.f64[member + 'F32'](...args), q.f32[member](...args));
    const ratioArgs = args.map((value, n) => kinds[n] === 'f' ? exact(value) : kinds[n] === 'v' ? value.map(exact) : value);
    for (const functions of [q.f64, q.f32]) assert.deepEqual(functions[member + 'Ratio'](...ratioArgs), q.f64[member](...args));
    const integers = args.map((value, n) => kinds[n] === 'f' ? Math.trunc(value) : kinds[n] === 'v' ? value.map(Math.trunc) : value);
    if (member === 'shannonEntropy') integers[0] = [1, 0];
    const wholeArgs = integers.map((value, n) => kinds[n] === 'f' ? BigInt(value) : kinds[n] === 'v' ? value.map(BigInt) : value);
    assert.deepEqual(q.f64[member + 'Ratio'](...wholeArgs), q.f64[member](...integers));

  });
}

test('Given mixed bigint and ratio inputs, when called, then inputs stay exact until conversion', () => {
  assert.deepEqual(q.f64.pauliChannelKrausRatio(0n, { num: 1n, den: 4n }, 0n), q.f64.pauliChannelKraus(0, 0.25, 0));
  assert.deepEqual(q.f64.qubitChannelKrausRatio('BitFlip', { num: -1n, den: -3n }), q.f64.qubitChannelKraus('BitFlip', 1 / 3));
  // Rounded integer ratios must not evade the same check as bigint inputs.
  assert.throws(() => q.f64.renyiEntropyRatio(2, { num: 9007199254740993n, den: 1n }, examples.renyiEntropy[2]), QinfoError);
  assert.throws(() => q.f64.shannonEntropyRatio([{ num: 1n, den: 0n }]), QinfoError);
  assert.throws(() => q.f64.shannonEntropyF32([2 ** 128]), QinfoError);
});

test('Given the shared index, when coverage runs, then no available form is omitted', async () => {
  const page = await readFile(new URL('../js/README.md', import.meta.url), 'utf8');
  const omissions = page.split('<!-- number forms: begin -->')[1]?.split('<!-- number forms: end -->')[0] ?? '';
  for (const row of index) {
    if (row.f32 === '-' && row.ratio === '-') continue;
    const binding = table.find(item => item[2] === row.name);
    assert.ok(binding, `indexed function needs a binding or documented omission: ${row.name}`);
    const member = binding[1];
    for (const [column, suffix] of [['f32', 'F32'], ['ratio', 'Ratio']]) {
      if (row[column] !== '-') assert.equal(typeof q.f64[member + suffix], 'function', `${member}${suffix}`);
      else assert.ok(omissions.includes('`' + member + '`'), `omission needs a reason: ${member}${suffix}`);
    }
  }
});

test('Given nonintegral fractions, when converted, then rounding occurs once', () => {
  const n = (1n << 53n) + 2n, d = n + 1n;
  assert.deepEqual(q.f64.qubitChannelKrausRatio('BitFlip', { num: n, den: d }), q.f64.qubitChannelKraus('BitFlip', 1 - 2 ** -53));
  assert.deepEqual(q.f64.qubitChannelKrausRatio('BitFlip', { num: -1n, den: -(1n << 63n) }), q.f64.qubitChannelKraus('BitFlip', 2 ** -63));
  assert.deepEqual(q.f64.haarStateRatio(2, [-(1n << 63n), 0n, 0n, 0n]), q.f64.haarState(2, [-(2 ** 63), 0, 0, 0]));
});

test('Given double precision inputs, when F32 runs, then all real entries are narrowed', () => {
  const a = [0.1, 0.2, 0.3];
  assert.deepEqual(q.f64.densityFromBlochF32(a), q.f32.densityFromBloch(a.map(Math.fround)));
  assert.deepEqual(q.f64.pauliChannelKrausF32(...a), q.f32.pauliChannelKraus(...a.map(Math.fround)));
});
