import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load, KIND, QinfoError } from "../../wasm/js/qinfo.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import {
  bloch_vector,
  density_from_bloch,
  pauli_expectation,
  gell_mann_vector,
} from "../src/functions.ts";

await test("Given no engine, when requested, then initialization fails", (): void => {
  assert.throws((): unknown => engine(), /engine/i);
});
const path = process.env.RICEMATH_QINFO_WASM;
assert.ok(path, "RICEMATH_QINFO_WASM must name the wasm module");
const q = await load(await readFile(path));
setEngine(q);
const r = [[0.25, -0.5, 0.125]];
const rho = q.f64.densityFromBloch(r.flat());
const range = [Array.from(rho)];
const bits = (values: ArrayLike<number>): bigint[] =>
  Array.from(values, (value: number): bigint => {
    const view = new DataView(new ArrayBuffer(8));
    view.setFloat64(0, value);
    return view.getBigUint64(0);
  });
await test("Given ranges, when dispatched, then all four functions equal wrapper bits", (): void => {
  assert.deepEqual(bits(bloch_vector(range).flat()), bits(q.f64.blochVector(rho)));
  assert.deepEqual(bits(density_from_bloch(r).flat()), bits(rho));
  assert.deepEqual(
    bits([pauli_expectation([[2]], range)]),
    bits([q.f64.pauliExpectation("Y", rho)]),
  );
  assert.deepEqual(bits(gell_mann_vector(2, range).flat()), bits(q.f64.gellMannVector(2, rho)));
});
await test("Given invalid inputs, when called, then NUM errors name the input", (): void => {
  for (const fn of [
    (): unknown => bloch_vector([[NaN]]),
    (): unknown => density_from_bloch([[1, 2]]),
    (): unknown => pauli_expectation([[1.5]], range),
    (): unknown => gell_mann_vector(2.5, range),
  ]) {
    assert.throws(fn, /#NUM!.*(rho|r|paulis|d)/);
  }
});
await test("Given error kinds, when mapped, then factory receives Excel codes", (): void => {
  setErrorFactory((code: string, message: string): Error => new Error(`${code}: ${message}`));
  for (const [kind, code] of [
    [KIND.INVALID_INPUT, "#NUM!"],
    [KIND.NO_VALUE, "#NUM!"],
    [KIND.BAD_CALL, "#VALUE!"],
  ] as const) {
    assert.throws(
      (): unknown =>
        call((): never => {
          throw new QinfoError(kind, "kind", "rho", "reason");
        }),
      new RegExp(`${code.replaceAll("!", "!")}.*rho`),
    );
  }
  const other = new Error("other");
  assert.throws(
    (): unknown =>
      call((): never => {
        throw other;
      }),
    (error: unknown): boolean => error === other,
  );
});
