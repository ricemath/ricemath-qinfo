// Given indexed number forms, coverage and checked conversions must hold.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import test from 'node:test';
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
