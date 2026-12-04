import { KIND, QinfoError } from "../../wasm/js/qinfo.js";
import { call, column, engine, integer } from "./engine.ts";
const channels = Object.freeze([
  "BitFlip",
  "PhaseFlip",
  "BitPhaseFlip",
  "Depolarizing",
  "AmplitudeDamping",
  "PhaseDamping",
] as const);

/**
 * Return the three Bloch coordinates of a qubit matrix.
 * @customfunction BLOCH_VECTOR
 *
 * @param rho Dimensionless finite Hermitian 2 by 2 matrix, interleaved real/imaginary entries.
 *
 * @returns Dimensionless coordinates (x, y, z) as a column; trace is not normalized.

 */
export function bloch_vector(rho: number[][]): number[][] {
  return call((): number[][] => column(engine().f64.blochVector(rho.flat())));
}
/**
 * Build a qubit matrix from Cartesian Bloch coordinates.
 * @customfunction DENSITY_FROM_BLOCH
 *
 * @param r Three finite dimensionless coordinates (x, y, z); norm is not restricted.
 *
 * @returns Dimensionless row-major matrix as a column of interleaved real/imaginary entries.

 */
export function density_from_bloch(r: number[][]): number[][] {
  return call((): number[][] => {
    const values = r.flat();
    if (values.length !== 3)
      throw new QinfoError(KIND.INVALID_INPUT, "invalid_input", "r", "must have three entries");
    return column(engine().f64.densityFromBloch(values));
  });
}
/**
 * Return the expectation of a Pauli string, first entry most significant.
 * @customfunction PAULI_EXPECTATION
 *
 * @param paulis One to six dimensionless enum codes: I=0, X=1, Y=2, Z=3.
 *
 * @param rho Dimensionless finite Hermitian 2^n by 2^n matrix, interleaved real/imaginary entries.
 *
 * @returns Dimensionless real expectation; positivity and unit trace are not checked.

 */
export function pauli_expectation(paulis: number[][], rho: number[][]): number {
  return call((): number => {
    const text = paulis
      .flat()
      .map((p: number): string => "IXYZ".charAt(integer(p, "paulis", 0, 3)))
      .join("");
    return engine().f64.pauliExpectation(text, rho.flat());
  });
}
/**
 * Return generalized Bloch coordinates in symmetric, antisymmetric, then diagonal order.
 * @customfunction GELL_MANN_VECTOR
 *
 * @param d Dimensionless integer dimension, 2 through 64 inclusive.
 *
 * @param rho Dimensionless finite Hermitian d by d matrix, interleaved real/imaginary entries.
 *
 * @returns Dimensionless d*d-1 coordinates as a column; at d=2 the order is (X, Y, Z).

 */
export function gell_mann_vector(d: number, rho: number[][]): number[][] {
  return call((): number[][] =>
    column(engine().f64.gellMannVector(integer(d, "d", 2, 64), rho.flat())),
  );
}

type Range = number[][];
type Inputs<T> = { [P in keyof T]: T[P] extends number ? number : Range };
type Methods = ReturnType<typeof engine>["f64"];
type Output<K extends keyof Methods> = ReturnType<Methods[K]> extends number ? number : Range;
function bind<K extends keyof Methods>(
  name: K,
  kinds: string,
): (...args: Inputs<Parameters<Methods[K]>>) => Output<K> {
  return (...args: Inputs<Parameters<Methods[K]>>): Output<K> =>
    call((): number | Range => {
      const values = args.map((v: number | Range, i: number): number | string | (number | boolean)[] => {
        const kind = kinds.charAt(i);
        if (typeof v === "number") {
          if (kind === "c") return channels[integer(v, "channel", 0, 5)] ?? "BitFlip";
          if (kind === "s") return integer(v, "keep", 0, 1) === 0 ? "A" : "B";
          return kind === "d" ? integer(v, "dimension", 1, 64) : v;
        }
        return v.flat().map((n: number): number | boolean => {
          if (kind === "b") return integer(n, "keep", 0, 1) === 1;
          if (kind === "l") return integer(n, "dims", 1, 64);
          if (kind === "p") return integer(n, "perm", 0, (args[0] as Range).flat().length - 1);
          return n;
        });
      });
      const fn = engine().f64[name] as (...parameters: typeof values) =>
        number | ArrayLike<number> | { count: number; operators: ArrayLike<number> } |
        { values: ArrayLike<number>; vectors: ArrayLike<number> };
      const value = fn(...values);
      if (typeof value === "number") return value;
      if ("count" in value) return [[value.count, ...Array.from(value.operators)]];
      if ("vectors" in value) return [[...Array.from(value.values), ...Array.from(value.vectors)]];
      return column(value);
    }) as Output<K>;
}
/** Build a matrix from generalized Bloch coordinates.
 * @customfunction DENSITY_FROM_GELL_MANN
 * @param d Dimensionless integer 2 through 64; dimension products at most 64.
 * @param r Exactly d*d-1 finite dimensionless coordinates; norm unrestricted.
 * @returns Dimensionless entries as a column, row-major interleaved real/imaginary for complex results.
 */
export const density_from_gell_mann = bind("densityFromGellMann", "dv");
/** Build the four Pauli channel operators.
 * @customfunction PAULI_CHANNEL_KRAUS
 * @param px Dimensionless finite probabilities in [0,1]; Pauli probabilities sum to at most 1.
 * @param py Dimensionless finite probabilities in [0,1]; Pauli probabilities sum to at most 1.
 * @param pz Dimensionless finite probabilities in [0,1]; Pauli probabilities sum to at most 1.
 * @returns Dimensionless row: count, then consecutive row-major interleaved real/imaginary operators.
 */
export const pauli_channel_kraus = bind("pauliChannelKraus", "fff");
/** Build the four generalized amplitude damping operators.
 * @customfunction GENERALIZED_AMPLITUDE_DAMPING_KRAUS
 * @param gamma Dimensionless finite probability in [0,1].
 * @param p Dimensionless finite probability in [0,1].
 * @returns Dimensionless row: count, then consecutive row-major interleaved real/imaginary operators.
 */
export const generalized_amplitude_damping_kraus = bind("generalizedAmplitudeDampingKraus", "ff");
/** Build the operators of a qubit channel.
 * @customfunction QUBIT_CHANNEL_KRAUS
 * @param channel Dimensionless code: BitFlip=0, PhaseFlip=1, BitPhaseFlip=2, Depolarizing=3, AmplitudeDamping=4, PhaseDamping=5.
 * @param p Dimensionless finite probability in [0,1].
 * @returns Dimensionless row: count, then consecutive row-major interleaved real/imaginary operators.
 */
export const qubit_channel_kraus = bind("qubitChannelKraus", "cf");
/** Apply consecutive Kraus operator blocks.
 * @customfunction APPLY_KRAUS
 * @param d Dimensionless integer 1 through 64; dimension products at most 64.
 * @param kraus Dimensionless finite row-major interleaved real/imaginary entries.
 * @param rho Dimensionless finite row-major interleaved real/imaginary entries.
 * @returns Dimensionless entries as a column, row-major interleaved real/imaginary for complex results.
 */
export const apply_kraus = bind("applyKraus", "dvv");
/** Mix a matrix with its trace times the identity.
 * @customfunction DEPOLARIZE
 * @param d Dimensionless integer 1 through 64; dimension products at most 64.
 * @param p Dimensionless finite probability in [0,1].
 * @param rho Dimensionless finite row-major interleaved real/imaginary entries.
 * @returns Dimensionless entries as a column, row-major interleaved real/imaginary for complex results.
 */
export const depolarize = bind("depolarize", "dfv");
/** Return process fidelity against a target gate.
 * @customfunction PROCESS_FIDELITY
 * @param d Dimensionless integer 1 through 64; dimension products at most 64.
 * @param kraus Dimensionless finite row-major interleaved real/imaginary entries.
 * @param target Dimensionless finite row-major interleaved real/imaginary entries.
 * @returns Dimensionless value.
 */
export const process_fidelity = bind("processFidelity", "dvv");
/** Return average gate fidelity against a target gate.
 * @customfunction AVERAGE_GATE_FIDELITY
 * @param d Dimensionless integer 1 through 64; dimension products at most 64.
 * @param kraus Dimensionless finite row-major interleaved real/imaginary entries.
 * @param target Dimensionless finite row-major interleaved real/imaginary entries.
 * @returns Dimensionless value.
 */
export const average_gate_fidelity = bind("averageGateFidelity", "dvv");
/** Return the Kronecker product.
 * @customfunction KRON
 * @param da Dimensionless integer 1 through 64; dimension products at most 64.
 * @param a Dimensionless finite row-major interleaved real/imaginary entries.
 * @param db Dimensionless integer 1 through 64; dimension products at most 64.
 * @param b Dimensionless finite row-major interleaved real/imaginary entries.
 * @returns Dimensionless entries as a column, row-major interleaved real/imaginary for complex results.
 */
export const kron = bind("kron", "dvdv");
/** Trace out one bipartite subsystem.
 * @customfunction PARTIAL_TRACE
 * @param da Dimensionless integer 1 through 64; dimension products at most 64.
 * @param db Dimensionless integer 1 through 64; dimension products at most 64.
 * @param keep Dimensionless subsystem code A=0, B=1.
 * @param rho Dimensionless finite row-major interleaved real/imaginary entries.
 * @returns Dimensionless entries as a column, row-major interleaved real/imaginary for complex results.
 */
export const partial_trace = bind("partialTrace", "ddsv");
/** Trace out the subsystems whose keep flags are zero.
 * @customfunction PARTIAL_TRACE_MULTI
 * @param dims Dimensionless positive integer dimensions, product at most 64.
 * @param keep Dimensionless flags 0=trace out, 1=keep.
 * @param rho Dimensionless finite row-major interleaved real/imaginary entries.
 * @returns Dimensionless entries as a column, row-major interleaved real/imaginary for complex results.
 */
export const partial_trace_multi = bind("partialTraceMulti", "lbv");
/** Reorder subsystems with output s taken from input perm[s].
 * @customfunction PERMUTE_SUBSYSTEMS
 * @param dims Dimensionless positive integer dimensions, product at most 64.
 * @param perm Dimensionless permutation of 0 through dims.length-1.
 * @param rho Dimensionless finite row-major interleaved real/imaginary entries.
 * @returns Dimensionless entries as a column, row-major interleaved real/imaginary for complex results.
 */
export const permute_subsystems = bind("permuteSubsystems", "lpv");
/** Return ascending Hermitian eigenvalues.
 * @customfunction HERMITIAN_EIGENVALUES
 * @param d Dimensionless integer 1 through 64; dimension products at most 64.
 * @param a Dimensionless finite Hermitian d by d matrix; trace unchecked.
 * @returns Ascending dimensionless eigenvalues as a column.
 */
export const hermitian_eigenvalues = bind("hermitianEigenvalues", "dv");
/** Return ascending eigenvalues followed by column eigenvectors.
 * @customfunction HERMITIAN_EIGEN
 * @param d Dimensionless integer 1 through 64; dimension products at most 64.
 * @param a Dimensionless finite Hermitian d by d matrix; trace unchecked.
 * @returns Dimensionless row: eigenvalues, then row-major interleaved real/imaginary eigenvectors (columns).
 */
export const hermitian_eigen = bind("hermitianEigen", "dv");
/** Return the positive semidefinite matrix square root.
 * @customfunction PSD_SQRT
 * @param d Dimensionless integer 1 through 64; dimension products at most 64.
 * @param a Dimensionless finite Hermitian PSD d by d matrix; trace unchecked.
 * @returns Dimensionless entries as a column, row-major interleaved real/imaginary for complex results.
 */
export const psd_sqrt = bind("psdSqrt", "dv");
/** Return pure two-qubit concurrence with automatic normalization.
 * @customfunction CONCURRENCE_PURE
 * @param psi Finite dimensionless ket with positive norm; four complex entries for two qubits.
 * @returns Dimensionless value.
 */
export const concurrence_pure = bind("concurrencePure", "v");
/** Return pure bipartite I-concurrence with automatic normalization.
 * @customfunction I_CONCURRENCE
 * @param da Dimensionless integer 1 through 64; dimension products at most 64.
 * @param db Dimensionless integer 1 through 64; dimension products at most 64.
 * @param psi Exactly da*db finite dimensionless complex amplitudes with positive norm.
 * @returns Dimensionless value.
 */
export const i_concurrence = bind("iConcurrence", "ddv");
/** Return mixed two-qubit concurrence.
 * @customfunction CONCURRENCE
 * @param rho Dimensionless finite Hermitian PSD 4 by 4 state; trace unchecked.
 * @returns Dimensionless value.
 */
export const concurrence = bind("concurrence", "v");
/** Return two-qubit entanglement of formation.
 * @customfunction ENTANGLEMENT_OF_FORMATION
 * @param rho Dimensionless finite Hermitian PSD 4 by 4 state; trace unchecked.
 * @returns Bits.
 */
export const entanglement_of_formation = bind("entanglementOfFormation", "v");
/** Return Shannon entropy without checking normalization.
 * @customfunction SHANNON_ENTROPY
 * @param p Nonempty finite nonnegative dimensionless probabilities; sum unchecked.
 * @returns Bits.
 */
export const shannon_entropy = bind("shannonEntropy", "v");
/** Return von Neumann entropy with the eigenvalue cutoff.
 * @customfunction VON_NEUMANN_ENTROPY
 * @param d Dimensionless integer 1 through 64; dimension products at most 64.
 * @param rho Dimensionless finite Hermitian PSD d by d matrix; trace unchecked.
 * @returns Bits.
 */
export const von_neumann_entropy = bind("vonNeumannEntropy", "dv");
/** Return Renyi entropy with the eigenvalue cutoff.
 * @customfunction RENYI_ENTROPY
 * @param d Dimensionless integer 1 through 64; dimension products at most 64.
 * @param alpha Dimensionless finite positive order; 1 selects von Neumann entropy.
 * @param rho Dimensionless finite Hermitian PSD d by d matrix; trace unchecked.
 * @returns Bits.
 */
export const renyi_entropy = bind("renyiEntropy", "dfv");
/** Return directed relative entropy in bits.
 * @customfunction RELATIVE_ENTROPY
 * @param d Dimensionless integer 1 through 64; dimension products at most 64.
 * @param rho Dimensionless finite Hermitian PSD d by d matrix; trace unchecked.
 * @param sigma Dimensionless finite Hermitian PSD d by d matrix; trace unchecked.
 * @returns Bits.
 */
export const relative_entropy = bind("relativeEntropy", "dvv");
/** Return S(AB) minus S(B).
 * @customfunction CONDITIONAL_ENTROPY
 * @param da Dimensionless integer 1 through 64; dimension products at most 64.
 * @param db Dimensionless integer 1 through 64; dimension products at most 64.
 * @param rho Dimensionless finite Hermitian PSD (da*db) by (da*db) matrix; trace unchecked.
 * @returns Bits.
 */
export const conditional_entropy = bind("conditionalEntropy", "ddv");
/** Return S(A) plus S(B) minus S(AB).
 * @customfunction MUTUAL_INFORMATION
 * @param da Dimensionless integer 1 through 64; dimension products at most 64.
 * @param db Dimensionless integer 1 through 64; dimension products at most 64.
 * @param rho Dimensionless finite Hermitian PSD (da*db) by (da*db) matrix; trace unchecked.
 * @returns Bits.
 */
export const mutual_information = bind("mutualInformation", "ddv");
