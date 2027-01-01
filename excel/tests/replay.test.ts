import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/qinfo.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits, fixture, fromBits, list, results } from "./lib/fixtures.ts";

type Binding = (...args: (number | number[][])[]) => number | number[][];
const bound = functions as unknown as Record<string, Binding>;
const range = (a: number[]): number[][] => [a];
function argumentsFor(name: string, i: number[], a: number[]): (number | number[][])[] {
  const d = Number(i[0]),
    db = Number(i[1]),
    size = 2 * d * d;
  const split = (n: number): number[][][] => [range(a.slice(0, n)), range(a.slice(n))];
  const special: Record<string, (number | number[][])[]> = {
    kron: [d, range(a.slice(0, size)), db, range(a.slice(size))],
    partial_trace: [d, db, Number(i[2]), range(a)],
    partial_transpose: [d, db, Number(i[2]), range(a)],
    pauli_expectation: [range(i), range(a)],
    partial_trace_multi: [range(i.slice(1, 1 + d)), range(i.slice(1 + d)), range(a)],
    permute_subsystems: [range(i.slice(1, 1 + d)), range(i.slice(1 + d)), range(a)],
    qubit_channel_kraus: [d, Number(a[0])],
    pauli_channel_kraus: a,
    generalized_amplitude_damping_kraus: a,
    renyi_entropy: [d, Number(a[0]), range(a.slice(1))],
    depolarize: [d, Number(a[0]), range(a.slice(1))],
    process_fidelity: [d, ...split(2 * db)],
    average_gate_fidelity: [d, ...split(2 * db)],
    apply_kraus: [d, ...split(a.length - size)],
    relative_entropy: [d, ...split(size)],
    fidelity: [d, ...split(size)],
    trace_distance: [d, ...split(size)],
    bures_distance: [d, ...split(size)],
    hilbert_schmidt_distance: [d, ...split(size)],
    jensen_shannon_divergence: [d, ...split(size)],
    negativity: [d, db, range(a)],
    log_negativity: [d, db, range(a)],
    realign: [d, db, range(a)],
    ccnr_norm: [d, db, range(a)],
    kraus_from_stinespring: [d, db, range(a)],
    complementary_channel: [d, ...split(2 * db)],
    conditional_entropy: [d, db, range(a)],
    mutual_information: [d, db, range(a)],
    i_concurrence: [d, db, range(a)],
  };
  return special[name] ?? (i.length ? [d, range(a)] : [range(a)]);
}
await test("Given native results, when replayed through custom functions, then bits and Excel errors agree", async (): Promise<void> => {
  const rows = await results();
  const path = process.env.RICEMATH_QINFO_WASM;
  assert.ok(path, "RICEMATH_QINFO_WASM must name the wasm module");
  const q = await load(await readFile(path));
  setEngine(q);
  requireBindings(Object.keys(q.f64), bound);
  const source = await readFile(new URL("../src/functions.ts", import.meta.url), "utf8");
  const ids = Array.from(
    source.matchAll(/@customfunction (\w+)/g),
    (m: RegExpExecArray): string => m[1] ?? "",
  );
  assert.deepEqual(
    ids.sort(),
    Object.keys(bound)
      .map((name: string): string => name.toUpperCase())
      .sort(),
  );
  let replayed = 0;
  const seen = new Set<string>();
  for (const row of rows) {
    const [, , name = "", id = "", ints = "-", args = "-", code = "0", output = "-"] = row;
    const fn = bound[name];
    assert.ok(fn, `missing custom function ${name}`);
    assert.equal(await fixture(id), name, id);
    const invoke = (): number | number[][] =>
      fn(...argumentsFor(name, list(ints).map(Number), list(args).map(fromBits)));
    if (Number(code)) {
      assert.throws(invoke, [1, 2].includes(Number(code) & 255) ? /#NUM!:/ : /#VALUE!:/, id);
    } else {
      const value = invoke();
      if (typeof value !== "number") {
        if (
          [
            "qubit_channel_kraus",
            "pauli_channel_kraus",
            "generalized_amplitude_damping_kraus",
            "kraus_from_choi",
            "hermitian_eigen",
          ].includes(name)
        )
          assert.equal(value.length, 1, id);
        else for (const column of value) assert.equal(column.length, 1, id);
      }
      assert.deepEqual(bits(typeof value === "number" ? [value] : value.flat()), list(output), id);
    }
    seen.add(name);
    replayed++;
  }
  for (const name of Object.keys(functions)) assert.ok(seen.has(name), `missing replay ${name}`);
  assert.equal(replayed, rows.length);
  console.log(`Excel replay: ${String(replayed)} f64 lines; all members bound`);
});
await test("Given invalid integers and enums, when called, then Excel reports NUM", (): void => {
  for (const [name, args] of [
    ["qubit_channel_kraus", [-1, 0.5]],
    ["qubit_channel_kraus", [6, 0.5]],
    ["density_from_gell_mann", [2.5, [[]]]],
    ["partial_trace", [2, 2, 0.5, [[]]]],
    ["partial_trace_multi", [[[2, NaN]], [[1, 0]], [[]]]],
    ["partial_trace_multi", [[[2, 2]], [[1, 2]], [[]]]],
    ["permute_subsystems", [[[2, 2]], [[0, 1.5]], [[]]]],
    ["hermitian_eigen", [Infinity, [[]]]],
  ] satisfies [string, (number | number[][])[]][]) {
    const fn = bound[name];
    assert.ok(fn);
    assert.throws((): unknown => fn(...args), /#NUM!:/);
  }
});

function requireBindings(members: string[], bindings: Record<string, Binding>): void {
  for (const member of members.filter((name: string): boolean => name !== "call")) {
    // Excel ranges hold numbers, so bigint ratio inputs and explicit f32 forms have no custom function.
    const base = member.replace(/(?:F32|Ratio)$/, "");
    const baseName = base.replace(/[A-Z]/g, (c: string): string => `_${c.toLowerCase()}`);
    if (base !== member && members.includes(base) && Object.hasOwn(bindings, baseName)) continue;
    const name = member.replace(/[A-Z]/g, (c: string): string => `_${c.toLowerCase()}`);
    assert.ok(Object.hasOwn(bindings, name), `missing custom function ${member}`);
  }
}
await test("Given an unbound wrapper member, when coverage is checked, then its name is reported", (): void => {
  assert.throws((): void => {
    requireBindings(["call", "traceDistance"], {});
  }, /missing custom function traceDistance/);
});

await test("Given number forms, when coverage is checked, then only a bound base excuses them", (): void => {
  requireBindings(["traceDistance", "traceDistanceF32", "traceDistanceRatio"], {
    trace_distance: (): number => 0,
  });
  assert.throws(
    (): void => requireBindings(["unknownF32"], {}),
    /missing custom function unknownF32/,
  );
});
