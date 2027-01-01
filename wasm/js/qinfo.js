// @generated number-form sections by tools/gen_wasm_number_forms.py; other code is maintained here.

/** Error kinds of the module. */
export const KIND = Object.freeze({ OK: 0, INVALID_INPUT: 1, NO_VALUE: 2, NULL_POINTER: 3, PANIC: 4, UNKNOWN_ERROR: 5, BAD_CALL: 100 });

/** Error of a failed call. */
export class QinfoError extends Error {
  /**
   * @param {number} code status code
   * @param {string} kindName text of the kind
   * @param {string} field name of the argument, may be empty
   * @param {string} reason text of the reason, may be empty
   */
  constructor(code, kindName, field, reason) {
    let message = `${kindName} (code ${code})`;
    if (field !== "" || reason !== "") message += `: ${field}${field !== "" && reason !== "" ? " " : ""}${reason}`;
    super(message);
    this.name = "QinfoError";
    this.code = code;
    this.kind = code & 255;
    this.kindName = kindName;
    this.position = (code >> 8) - 1;
    this.field = field;
    this.reason = reason;
  }
}

const CHANNELS = ["BitFlip", "PhaseFlip", "BitPhaseFlip", "Depolarizing", "AmplitudeDamping", "PhaseDamping"];

// Argument kinds: i integer, v list of floats, f float, s subsystem "A"/"B", c channel name, p Pauli string.
// Result kinds: n number, a Float64Array, b three numbers, e eigen pair, k Kraus operators.
const TABLE = [
  ["hilbertSchmidtDistance", "hilbert_schmidt_distance", "ivv", "n"],
  ["jensenShannonDivergence", "jensen_shannon_divergence", "ivv", "n"],
  ["realign", "realign", "iiv", "a"],
  ["ccnrNorm", "ccnr_norm", "iiv", "n"],
  ["superoperatorFromChoi", "superoperator_from_choi", "iv", "a"],
  ["choiFromSuperoperator", "choi_from_superoperator", "iv", "a"],
  ["tracePreservingDefect", "trace_preserving_defect", "iv", "n"],
  ["unitalDefect", "unital_defect", "iv", "n"],
  ["stinespringFromKraus", "stinespring_from_kraus", "iv", "a"],
  ["krausFromStinespring", "kraus_from_stinespring", "iiv", "a"],
  ["complementaryChannel", "complementary_channel", "ikv", "a"],

  ["densityFromGellMann", "density_from_gell_mann", "iv", "a"],
  ["pauliChannelKraus", "pauli_channel_kraus", "fff", "k"],
  ["generalizedAmplitudeDampingKraus", "generalized_amplitude_damping_kraus", "ff", "k"],
  ["processFidelity", "process_fidelity", "ikv", "n"],
  ["averageGateFidelity", "average_gate_fidelity", "ikv", "n"],
  ["partialTraceMulti", "partial_trace_multi", "llv", "a"],
  ["permuteSubsystems", "permute_subsystems", "llv", "a"],
  ["concurrencePure", "concurrence_pure", "v", "n"],
  ["iConcurrence", "i_concurrence", "iiv", "n"],
  ["conditionalEntropy", "conditional_entropy", "iiv", "n"],
  ["mutualInformation", "mutual_information", "iiv", "n"],

  ["hermitianEigenvalues", "hermitian_eigenvalues", "iv", "a"],
  ["hermitianEigen", "hermitian_eigen", "iv", "e"],
  ["psdSqrt", "psd_sqrt", "iv", "a"],
  ["densityFromKet", "density_from_ket", "iv", "a"],
  ["purity", "purity", "iv", "n"],
  ["kron", "kron", "iviv", "a"],
  ["partialTrace", "partial_trace", "iisv", "a"],
  ["partialTranspose", "partial_transpose", "iisv", "a"],
  ["negativity", "negativity", "iiv", "n"],
  ["logNegativity", "log_negativity", "iiv", "n"],
  ["shannonEntropy", "shannon_entropy", "v", "n"],
  ["vonNeumannEntropy", "von_neumann_entropy", "iv", "n"],
  ["renyiEntropy", "renyi_entropy", "ifv", "n"],
  ["relativeEntropy", "relative_entropy", "ivv", "n"],
  ["fidelity", "fidelity", "ivv", "n"],
  ["traceDistance", "trace_distance", "ivv", "n"],
  ["buresDistance", "bures_distance", "ivv", "n"],
  ["concurrence", "concurrence", "v", "n"],
  ["entanglementOfFormation", "entanglement_of_formation", "v", "n"],
  ["blochVector", "bloch_vector", "v", "b"],
  ["densityFromBloch", "density_from_bloch", "v", "a"],
  ["pauliExpectation", "pauli_expectation", "pv", "n"],
  ["qubitChannelKraus", "qubit_channel_kraus", "cf", "k"],
  ["applyKraus", "apply_kraus", "ivv", "a"],
  ["depolarize", "depolarize", "ifv", "a"],
  ["choiFromKraus", "choi_from_kraus", "iv", "a"],
  ["superoperatorFromKraus", "superoperator_from_kraus", "iv", "a"],
  ["ptmFromKraus", "ptm_from_kraus", "iv", "a"],
  ["krausFromChoi", "kraus_from_choi", "iv", "k"],
  ["haarState", "haar_state", "iv", "a"],
  ["haarUnitary", "haar_unitary", "iv", "a"],
  ["gellMannVector", "gell_mann_vector", "iv", "a"],
];

/**
 * @param {string} kinds argument kinds
 * @param {unknown[]} values JavaScript arguments
 * @returns {{ints: number[], args: number[]} | null} the lists, or null when a value is bad
 */
function shape(kinds, values) {
  /** @type {number[]} */ const ints = [];
  /** @type {number[]} */ let args = [];
  for (let n = 0; n < kinds.length; n++) {
    const k = kinds[n];
    const v = values[n];
    if (k === "i") ints.push(/** @type {number} */ (v));
    else if (k === "k") {
      const list = Array.from(/** @type {ArrayLike<number>} */ (v));
      ints.push(Math.floor(list.length / 2));
      args = args.concat(list);
    }
    else if (k === "l") {
      const list = Array.from(/** @type {ArrayLike<number>} */ (v));
      if (n === 0) ints.push(list.length);
      ints.push(...list);
    }
    else if (k === "f") args.push(/** @type {number} */ (v));
    else if (k === "v") args = args.concat(Array.from(/** @type {ArrayLike<number>} */ (v)));
    else if (k === "s") {
      if (v !== "A" && v !== "B") return null;
      ints.push(v === "A" ? 0 : 1);
    } else if (k === "c") {
      const at = CHANNELS.indexOf(/** @type {string} */ (v));
      if (at < 0) return null;
      ints.push(at);
    } else if (k === "p") {
      if (typeof v !== "string") return null;
      for (const ch of v) {
        const at = "IXYZ".indexOf(ch);
        if (at < 0) return null;
        ints.push(at);
      }
    }
  }
  return { ints, args };
}

/** @param {string} reason */
function numberError(reason) {
  return new QinfoError(KIND.INVALID_INPUT, "invalid_input", "number", reason);
}

/** Convert a signed 64-bit integer or ratio, rounding a nonintegral ratio once.
 * @param {unknown} value
 * @returns {number}
 */
function ratioNumber(value) {
  const ratio = /** @type {{num?: unknown, den?: unknown} | null} */ (value);
  let num = typeof value === "bigint" ? value : ratio?.num;
  let den = typeof value === "bigint" ? 1n : ratio?.den;
  const fits = (/** @type {unknown} */ part) => typeof part === "bigint" && part >= -(1n << 63n) && part < (1n << 63n);
  if (!fits(num) || !fits(den) || den === 0n) throw numberError("expected signed 64-bit bigint parts and a nonzero denominator");
  let n = /** @type {bigint} */ (num), d = /** @type {bigint} */ (den);
  const negative = (n < 0n) !== (d < 0n);
  n = n < 0n ? -n : n;
  d = d < 0n ? -d : d;
  if (n === 0n) return 0;
  if (n % d === 0n) {
    const integer = n / d;
    if (BigInt(Number(integer)) !== integer) throw numberError("integer cannot be represented as double precision");
    return negative ? -Number(integer) : Number(integer);
  }
  // Scale the quotient to 53 significant bits, then round ties to even using integers.
  let exponent = n.toString(2).length - d.toString(2).length;
  if (exponent >= 0 ? n < (d << BigInt(exponent)) : (n << BigInt(-exponent)) < d) exponent--;
  const shift = 52 - exponent;
  const numerator = shift >= 0 ? n << BigInt(shift) : n;
  const denominator = shift >= 0 ? d : d << BigInt(-shift);
  let rounded = numerator / denominator;
  const twice = 2n * (numerator % denominator);
  if (twice > denominator || (twice === denominator && rounded % 2n !== 0n)) rounded++;
  const result = Number(rounded) * 2 ** (exponent - 52);
  return negative ? -result : result;
}

/** @param {unknown} value @returns {number} */
function singleNumber(value) {
  if (typeof value !== "number" || !Number.isFinite(value) || !Number.isFinite(Math.fround(value))) {
    throw numberError("number must fit finite single precision");
  }
  return Math.fround(value);
}

/** Round real result entries while retaining the present result shape.
 * @param {any} value
 * @returns {any}
 */
function singleResult(value) {
  if (typeof value === "number") return Number.isFinite(value) ? singleNumber(value) : value;
  if (value instanceof Float64Array) return value.map(singleNumber);
  if (Array.isArray(value)) return value.map(singleNumber);
  if ("operators" in value) return { count: value.count, operators: singleResult(value.operators) };
  return { values: singleResult(value.values), vectors: singleResult(value.vectors) };
}

/** @param {Record<string, any>} f64 @param {Record<string, any>} f32 */
function addNumberForms(f64, f32) {
  for (const [member, suffix, kinds] of NUMBER_FORMS) {
    if (member === undefined || suffix === undefined || kinds === undefined) throw numberError("invalid generated form");
    const single = suffix === "F32";
    const convert = single ? singleNumber : ratioNumber;
    const call = (/** @type {unknown[]} */ ...values) => {
      const args = values.map((value, i) => {
        const kind = kinds[i];
        if (kind === "f") return convert(value);
        if (kind === "v" || (single && kind === "k")) return Array.from(/** @type {ArrayLike<unknown>} */ (value), convert);
        return value;
      });
      const result = (single ? f32 : f64)[member](...args);
      return single ? singleResult(result) : result;
    };
    f64[member + suffix] = call;
    f32[member + suffix] = call;
  }
}

/** File name of the module packaged next to this file. */
const WASM_FILE = "qinfo.wasm";

/**
 * Read the packaged module: node:fs in Node, fetch in a browser.
 * @returns {Promise<BufferSource>} the module bytes
 */
async function packagedBytes() {
  const url = new URL(WASM_FILE, import.meta.url);
  const proc = /** @type {any} */ (globalThis).process;
  if (proc && proc.versions && proc.versions.node && url.protocol === "file:") {
    // Variable specifiers keep browser bundlers and the type check away from the Node modules.
    const fsName = "node:fs/promises", urlName = "node:url";
    const { readFile } = /** @type {any} */ (await import(fsName));
    const { fileURLToPath } = /** @type {any} */ (await import(urlName));
    return await readFile(fileURLToPath(url));
  }
  const response = await fetch(url);
  if (!response.ok) throw new Error(`cannot fetch ${url.href}: ${response.status}`);
  return await response.arrayBuffer();
}

/**
 * Instantiate the module.
 * @param {BufferSource | WebAssembly.Module} [source] module bytes or compiled module; with none, the packaged qinfo.wasm
 * @returns {Promise<any>} the wrapper
 */
export async function load(source) {
  if (source === undefined) source = await packagedBytes();
  /** @type {WebAssembly.Instance} */
  let instance;
  if (source instanceof WebAssembly.Module) instance = await WebAssembly.instantiate(source, {});
  else instance = (await WebAssembly.instantiate(source, {})).instance;
  const x = /** @type {any} */ (instance.exports);
  const text = (/** @type {number} */ address, /** @type {number} */ max) => {
    const bytes = new Uint8Array(x.memory.buffer, address, max);
    const end = bytes.indexOf(0);
    return new TextDecoder().decode(end < 0 ? bytes : bytes.subarray(0, end));
  };
  /** @type {string[]} */
  const names = [];
  for (let n = 0; n < x.rm_qinfo_wasm_function_count(); n++) names.push(text(x.rm_qinfo_wasm_function_name(n), 64));
  const kindName = (/** @type {number} */ kind) => text(x.rm_qinfo_wasm_kind_name(kind), 64);

  /** @param {string} callExport */
  const make = (callExport) => {
    /**
     * @param {string} name function name
     * @param {number[]} ints integer inputs
     * @param {number[]} args float inputs
     */
    const call = (name, ints, args) => {
      const number = names.indexOf(name);
      if (number < 0) throw new QinfoError(KIND.BAD_CALL, kindName(KIND.BAD_CALL), "", "unknown function");
      const ia = x.rm_qinfo_wasm_ints(ints.length);
      new Int32Array(x.memory.buffer, ia, ints.length).set(ints);
      const at = x.rm_qinfo_wasm_args(args.length);
      new Float64Array(x.memory.buffer, at, args.length).set(args);
      const code = x[callExport](number);
      if (code === 0) {
        const ra = x.rm_qinfo_wasm_result_ptr();
        const len = x.rm_qinfo_wasm_result_len();
        return new Float64Array(new Float64Array(x.memory.buffer, ra, len));
      }
      const d = x.rm_qinfo_wasm_detail_ptr();
      throw new QinfoError(code, kindName(code & 255), text(d + 48, 32), text(d + 80, 128));
    };
    /** @type {Record<string, any>} */ const f = { call };
    for (const [member, name, kinds, result] of TABLE) {
      f[member] = (/** @type {unknown[]} */ ...values) => {
        const s = shape(kinds, values);
        if (s === null) throw new QinfoError(KIND.BAD_CALL, kindName(KIND.BAD_CALL), "", "bad argument");
        const r = call(name, s.ints, s.args);
        if (result === "n") return /** @type {number} */ (r[0]);
        if (result === "b") return [r[0], r[1], r[2]];
        if (result === "e") {
          const d = s.ints[0] ?? 0;
          return { values: r.slice(0, d), vectors: r.slice(d) };
        }
        if (result === "k") return { count: r[0], operators: r.slice(1) };
        return r;
      };
    }
    return f;
  };
  const f64 = make("rm_qinfo_wasm_call"), f32 = make("rm_qinfo_wasm_call_f32");
  addNumberForms(f64, f32);
  return {
    version: text(x.rm_qinfo_wasm_version(), 64),
    exports: x,
    functionNames: Object.freeze(names),
    f64: Object.freeze(f64),
    f32: Object.freeze(f32),
  };
}

// @generated number forms: begin
const NUMBER_FORMS = [
  ["hilbertSchmidtDistance", "F32", "ivv"],
  ["jensenShannonDivergence", "F32", "ivv"],
  ["realign", "F32", "iiv"],
  ["ccnrNorm", "F32", "iiv"],
  ["superoperatorFromChoi", "F32", "iv"],
  ["choiFromSuperoperator", "F32", "iv"],
  ["tracePreservingDefect", "F32", "iv"],
  ["unitalDefect", "F32", "iv"],
  ["stinespringFromKraus", "F32", "iv"],
  ["krausFromStinespring", "F32", "iiv"],
  ["complementaryChannel", "F32", "ikv"],
  ["densityFromGellMann", "F32", "iv"],
  ["densityFromGellMann", "Ratio", "iv"],
  ["pauliChannelKraus", "F32", "fff"],
  ["pauliChannelKraus", "Ratio", "fff"],
  ["generalizedAmplitudeDampingKraus", "F32", "ff"],
  ["generalizedAmplitudeDampingKraus", "Ratio", "ff"],
  ["processFidelity", "F32", "ikv"],
  ["averageGateFidelity", "F32", "ikv"],
  ["partialTraceMulti", "F32", "llv"],
  ["permuteSubsystems", "F32", "llv"],
  ["concurrencePure", "F32", "v"],
  ["iConcurrence", "F32", "iiv"],
  ["conditionalEntropy", "F32", "iiv"],
  ["mutualInformation", "F32", "iiv"],
  ["hermitianEigenvalues", "F32", "iv"],
  ["hermitianEigen", "F32", "iv"],
  ["psdSqrt", "F32", "iv"],
  ["densityFromKet", "F32", "iv"],
  ["purity", "F32", "iv"],
  ["kron", "F32", "iviv"],
  ["partialTrace", "F32", "iisv"],
  ["partialTranspose", "F32", "iisv"],
  ["negativity", "F32", "iiv"],
  ["logNegativity", "F32", "iiv"],
  ["shannonEntropy", "F32", "v"],
  ["shannonEntropy", "Ratio", "v"],
  ["vonNeumannEntropy", "F32", "iv"],
  ["renyiEntropy", "F32", "ifv"],
  ["renyiEntropy", "Ratio", "ifv"],
  ["relativeEntropy", "F32", "ivv"],
  ["fidelity", "F32", "ivv"],
  ["traceDistance", "F32", "ivv"],
  ["buresDistance", "F32", "ivv"],
  ["concurrence", "F32", "v"],
  ["entanglementOfFormation", "F32", "v"],
  ["blochVector", "F32", "v"],
  ["densityFromBloch", "F32", "v"],
  ["pauliExpectation", "F32", "pv"],
  ["qubitChannelKraus", "F32", "cf"],
  ["qubitChannelKraus", "Ratio", "cf"],
  ["applyKraus", "F32", "ivv"],
  ["depolarize", "F32", "ifv"],
  ["depolarize", "Ratio", "ifv"],
  ["choiFromKraus", "F32", "iv"],
  ["superoperatorFromKraus", "F32", "iv"],
  ["ptmFromKraus", "F32", "iv"],
  ["krausFromChoi", "F32", "iv"],
  ["haarState", "F32", "iv"],
  ["haarState", "Ratio", "iv"],
  ["haarUnitary", "F32", "iv"],
  ["haarUnitary", "Ratio", "iv"],
  ["gellMannVector", "F32", "iv"],
];
// @generated number forms: end
