// Bell reduction, Werner entanglement, a channel and module error details.
import { readFileSync } from "node:fs";
import { load, QinfoError } from "./qinfo.js";

const m = await load(readFileSync(process.argv[2]));
const bell = new Float64Array(32);
for (const i of [0, 3, 12, 15]) bell[2 * i] = 0.5;
const mixed = [0.5, 0, 0, 0, 0, 0, 0.5, 0];
const werner = new Float64Array(32);
for (let i = 0; i < 16; i++) {
  werner[2 * i] = 0.7 * bell[2 * i] + (i % 5 === 0 ? 0.075 : 0);
}
const format = (v) => String(Number(v.toPrecision(15)));
const reduced = m.f64.partialTrace(2, 2, "A", bell);
console.log(`partialTrace: ${Array.from(reduced).filter((_, i) => i % 2 === 0).map(format).join(" ")}`);
console.log(`vonNeumannEntropy (bits): ${format(m.f64.vonNeumannEntropy(2, reduced))}`);
console.log(`concurrence: ${format(m.f64.concurrence(werner))}`);
console.log(`negativity: ${format(m.f64.negativity(2, 2, werner))}`);
console.log(`fidelity: ${format(m.f64.fidelity(2, reduced, mixed))}`);
console.log(`depolarizing Kraus count: ${m.f64.qubitChannelKraus("Depolarizing", 0.3).count}`);
console.log(`concurrence_f32: ${m.f32.concurrence(werner).toPrecision(6)}`);
try {
  m.f64.purity(0, reduced);
  throw new Error("Expected purity to reject dimension zero");
} catch (error) {
  if (!(error instanceof QinfoError)) throw error;
  console.log(`purity error: code=${error.code} kind=${error.kind} kindName=${error.kindName} position=${error.position} field=${error.field} reason=${error.reason}`);
}
