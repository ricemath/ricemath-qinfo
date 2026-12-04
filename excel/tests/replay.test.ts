import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/qinfo.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits, fixture, fromBits, list, results } from "./lib/fixtures.ts";

const required =
  "density_from_gell_mann pauli_channel_kraus generalized_amplitude_damping_kraus qubit_channel_kraus apply_kraus depolarize process_fidelity average_gate_fidelity kron partial_trace partial_trace_multi permute_subsystems hermitian_eigenvalues hermitian_eigen psd_sqrt concurrence_pure i_concurrence concurrence entanglement_of_formation shannon_entropy von_neumann_entropy renyi_entropy relative_entropy conditional_entropy mutual_information".split(
    " ",
  );
type Binding = (...args: (number | number[][])[]) => number | number[][];
const bound = functions as unknown as Record<string, Binding>;
const range = (a: number[]): number[][] => [a];
function argumentsFor(name: string, i: number[], a: number[]): (number | number[][])[] {
  const d = Number(i[0]),
    db = Number(i[1]),
    size = 2 * d * d;
  switch (name) {
    case "kron":
      return [d, range(a.slice(0, size)), db, range(a.slice(size))];
    case "partial_trace":
      return [d, db, Number(i[2]), range(a)];
    case "pauli_expectation":
      return [range(i), range(a)];
    case "partial_trace_multi":
    case "permute_subsystems":
      return [range(i.slice(1, 1 + d)), range(i.slice(1 + d)), range(a)];
    case "qubit_channel_kraus":
      return [d, Number(a[0])];
    case "pauli_channel_kraus":
    case "generalized_amplitude_damping_kraus":
      return a;
    case "renyi_entropy":
    case "depolarize":
      return [d, Number(a[0]), range(a.slice(1))];
    case "process_fidelity":
    case "average_gate_fidelity":
      return [d, range(a.slice(0, 2 * db)), range(a.slice(2 * db))];
    case "apply_kraus":
      return [d, range(a.slice(0, -size)), range(a.slice(-size))];
    case "relative_entropy":
      return [d, range(a.slice(0, size)), range(a.slice(size))];
    case "conditional_entropy":
    case "mutual_information":
    case "i_concurrence":
      return [d, db, range(a)];
    default:
      return i.length ? [d, range(a)] : [range(a)];
  }
}
await test("Given the part 2 API, when inspected, then all 25 functions exist", (): void => {
  for (const name of required) assert.equal(typeof bound[name], "function", name);
});
await test("Given native results, when replayed through custom functions, then bits and Excel errors agree", async (): Promise<void> => {
  const rows = await results();
  const path = process.env.RICEMATH_QINFO_WASM;
  assert.ok(path, "RICEMATH_QINFO_WASM must name the wasm module");
  setEngine(await load(await readFile(path)));
  let replayed = 0,
    unbound = 0;
  const seen = new Set<string>();
  for (const row of rows) {
    const [, , name = "", id = "", ints = "-", args = "-", code = "0", output = "-"] = row;
    const fn = bound[name];
    if (!fn) {
      unbound++;
      continue;
    }
    const source = await fixture(id);
    assert.equal(source.function, name, id);
    const invoke = (): number | number[][] =>
      fn(...argumentsFor(name, list(ints).map(Number), list(args).map(fromBits)));
    if (Number(code)) {
      const kind = Number(code) & 255;
      const expected = kind === 1 || kind === 2 ? /#NUM!:/ : /#VALUE!:/;
      assert.throws(invoke, expected, id);
    } else {
      const value = invoke();
      if (typeof value !== "number") {
        if ((name.endsWith("_kraus") && name !== "apply_kraus") || name === "hermitian_eigen")
          assert.equal(value.length, 1, id);
        else for (const column of value) assert.equal(column.length, 1, id);
      }
      assert.deepEqual(bits(typeof value === "number" ? [value] : value.flat()), list(output), id);
    }
    seen.add(name);
    replayed++;
  }
  for (const name of [
    ...required,
    "bloch_vector",
    "density_from_bloch",
    "pauli_expectation",
    "gell_mann_vector",
  ])
    assert.ok(seen.has(name), `missing replay ${name}`);
  console.log(`Excel replay: ${String(replayed)} f64 lines; ${String(unbound)} unbound lines`);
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

await test("Given custom function help, when read, then each JSDoc tag has its own line", async (): Promise<void> => {
  const source = await readFile(new URL("../src/functions.ts", import.meta.url), "utf8");
  for (const line of source.split("\n")) {
    assert.ok((line.match(/@(customfunction|param|returns)\b/g)?.length ?? 0) <= 1, line);
  }
});

await test("Given empty lists and IEEE bits, when decoded, then missing values stay empty and bits survive", (): void => {
  assert.deepEqual(list("-"), []);
  const patterns = bits([0, -0, Number.MIN_VALUE, Number.MAX_VALUE, Infinity, -Infinity]);
  assert.deepEqual(bits(patterns.map(fromBits)), patterns);
});
