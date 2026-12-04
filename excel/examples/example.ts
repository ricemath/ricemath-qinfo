import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/qinfo.js";
import { call, engine, setEngine } from "../src/engine.ts";
import { bloch_vector, depolarize, fidelity, purity, shannon_entropy } from "../src/functions.ts";

const path = process.argv[2];
if (!path)
  throw new Error("Usage: node --experimental-strip-types excel/examples/example.ts <module.wasm>");
setEngine(await load(await readFile(path)));
const rho = [[0.5, 0, 0, 0, 0, 0, 0.5, 0]];
function cell(formula: string, calculate: () => number | number[][]): void {
  try {
    const value = calculate();
    const rows = typeof value === "number" ? [[value]] : value;
    const text = rows
      .map((row: number[]): string => row.map((n: number): string => n.toPrecision(12)).join(", "))
      .join("; ");
    console.log(`${formula} | ${text}`);
  } catch (error: unknown) {
    if (!(error instanceof Error)) throw error;
    console.log(`${formula} | ${error.message}`);
  }
}
console.log("Formula | Cell result (spilled rows separated by semicolons)");
cell("=QINFO.PURITY(2,{0.5,0,0,0,0,0,0.5,0})", (): number => purity(2, rho));
cell("=QINFO.SHANNON_ENTROPY({0.5,0.5})", (): number => shannon_entropy([[0.5, 0.5]]));
cell("=QINFO.BLOCH_VECTOR({0.5,0,0,0,0,0,0.5,0})", (): number[][] => bloch_vector(rho));
cell("=QINFO.FIDELITY(2,{0.5,0,0,0,0,0,0.5,0},{0.5,0,0,0,0,0,0.5,0})", (): number =>
  fidelity(2, rho, rho),
);
cell("=QINFO.DEPOLARIZE(2,0.25,{0.5,0,0,0,0,0,0.5,0})", (): number[][] => depolarize(2, 0.25, rho));
cell("=QINFO.PURITY(0,{0.5,0,0,0,0,0,0.5,0})", (): number => purity(0, rho));
// Exercise the error mapper with an unknown dispatcher function.
cell("Engine bad-call mapping (not a worksheet formula)", (): number[][] =>
  call((): number[][] => [Array.from(engine().f64.call("unknown", [], []))]),
);
