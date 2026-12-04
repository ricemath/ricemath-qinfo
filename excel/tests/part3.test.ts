import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/qinfo.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits } from "./lib/fixtures.ts";

type Value = number | number[][];
const bound = functions as unknown as Record<string, (...args: Value[]) => Value>;
const path = process.env.RICEMATH_QINFO_WASM;
assert.ok(path);
const q = await load(await readFile(path));
setEngine(q);
const names =
  "fidelity trace_distance bures_distance hilbert_schmidt_distance jensen_shannon_divergence haar_state haar_unitary partial_transpose negativity log_negativity realign ccnr_norm superoperator_from_choi choi_from_superoperator trace_preserving_defect unital_defect choi_from_kraus superoperator_from_kraus ptm_from_kraus kraus_from_choi stinespring_from_kraus kraus_from_stinespring complementary_channel density_from_ket purity".split(
    " ",
  );
await test("Given two valid inputs per function, when bound, then wrapper bits and result shapes agree", (): void => {
  for (const p of [0.25, 0.75]) {
    const ket = [1, 0, p, -p],
      rho = q.f64.densityFromKet(2, ket);
    const k = [1, 0, 0, 0, 0, 0, p, 0],
      choi = q.f64.choiFromKraus(2, k);
    for (const name of names) {
      const camel = name.replace(/_([a-z])/g, (_: string, c: string): string => c.toUpperCase());
      const wrapper = (q.f64 as unknown as Record<string, unknown>)[camel] as (
        ...args: (number | string | number[])[]
      ) => number | ArrayLike<number> | { count: number; operators: Float64Array };
      let args: (number | string | number[])[] = [2, Array.from(rho)];
      if (name.includes("distance") || ["fidelity", "jensen_shannon_divergence"].includes(name))
        args.push(Array.from(rho));
      if (
        ["partial_transpose", "negativity", "log_negativity", "realign", "ccnr_norm"].includes(name)
      )
        args = [1, 2, Array.from(rho)];
      if (name === "partial_transpose") args.splice(2, 0, "B");
      if (name.includes("kraus")) args = [2, k];
      if (name === "ptm_from_kraus") args[0] = 1;
      if (name.includes("choi") && name !== "choi_from_kraus") args = [2, Array.from(choi)];
      if (name === "choi_from_superoperator")
        args = [2, Array.from(q.f64.superoperatorFromKraus(2, k))];
      if (name.endsWith("defect")) args = [2, Array.from(choi)];
      if (name === "kraus_from_stinespring") args = [2, 1, k];
      if (name === "complementary_channel") args.push(Array.from(rho));
      if (["density_from_ket", "haar_state"].includes(name)) args = [2, ket];
      if (name === "haar_unitary") args = [2, k];
      const fn = bound[name];
      assert.ok(fn, `missing custom function ${camel}`);
      const expected = wrapper(...args);
      const actual = fn(...args.map(excelArgument));
      const flat = outputValues(expected);
      assert.deepEqual(
        bits(typeof actual === "number" ? [actual] : actual.flat()),
        bits(flat),
        name,
      );
      if (typeof actual !== "number")
        assert.equal(actual.length, name === "kraus_from_choi" ? 1 : flat.length, name);
    }
  }
});
await test("Given invalid inputs in each module, when called, then Excel returns NUM", (): void => {
  for (const name of ["fidelity", "haar_state", "negativity", "choi_from_kraus", "purity"]) {
    const fn = bound[name];
    assert.ok(fn, name);
    assert.throws((): unknown => fn(0, [[]], [[]]), /#NUM!:/, name);
  }
  for (const name of ["ptm_from_kraus", "kraus_from_stinespring", "partial_transpose"]) {
    const fn = bound[name];
    assert.ok(fn);
    assert.throws((): unknown => fn(1.5, 1.5, [[0]]), /#NUM!:/, name);
  }
});

function excelArgument(a: number | string | number[]): Value {
  return typeof a === "string" ? 1 : typeof a === "number" ? a : [a.slice(0, 2), a.slice(2)];
}
function outputValues(
  value: number | ArrayLike<number> | { count: number; operators: Float64Array },
): number[] {
  return typeof value === "number"
    ? [value]
    : "count" in value
      ? [value.count, ...value.operators]
      : Array.from(value);
}
