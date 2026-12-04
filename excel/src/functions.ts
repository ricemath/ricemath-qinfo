import { KIND, QinfoError } from "../../wasm/js/qinfo.js";
import { call, column, engine, integer } from "./engine.ts";
const channels = Object.freeze(
  "BitFlip PhaseFlip BitPhaseFlip Depolarizing AmplitudeDamping PhaseDamping".split(" "),
);

/** Return the three Bloch coordinates of a qubit matrix.
 * @customfunction BLOCH_VECTOR
 * @param rho Dimensionless finite Hermitian 2 by 2 matrix, interleaved real/imaginary entries.
 * @returns Dimensionless coordinates (x, y, z) as a column; trace is not normalized. */
export const bloch_vector = bind("blochVector", "v");
/** Build a qubit matrix from Cartesian Bloch coordinates.
 * @customfunction DENSITY_FROM_BLOCH
 * @param r Three finite dimensionless coordinates (x, y, z); norm is not restricted.
 * @returns Dimensionless row-major matrix as a column of interleaved real/imaginary entries. */
export const density_from_bloch = bind("densityFromBloch", "t");
/** Return the expectation of a Pauli string, first entry most significant.
 * @customfunction PAULI_EXPECTATION
 * @param paulis One to six dimensionless enum codes: I=0, X=1, Y=2, Z=3.
 * @param rho Dimensionless finite Hermitian 2^n by 2^n matrix, interleaved real/imaginary entries.
 * @returns Dimensionless real expectation; positivity and unit trace are not checked. */
export const pauli_expectation = bind("pauliExpectation", "ev");
/** Return generalized Bloch coordinates in symmetric, antisymmetric, then diagonal order.
 * @customfunction GELL_MANN_VECTOR
 * @param d Dimensionless integer dimension, 2 through 64 inclusive.
 * @param rho Dimensionless finite Hermitian d by d matrix, interleaved real/imaginary entries.
 * @returns Dimensionless d*d-1 coordinates as a column; at d=2 the order is (X, Y, Z). */
export const gell_mann_vector = bind("gellMannVector", "gv");

type Range = number[][];
type Inputs<T> = { [P in keyof T]: T[P] extends number ? number : Range };
type Methods = ReturnType<typeof engine>["f64"];
type Args<K extends keyof Methods> = Inputs<Parameters<Methods[K]>>;
type Value = number | string | (number | boolean)[];
type Output<K extends keyof Methods> = ReturnType<Methods[K]> extends number ? number : Range;
function bind<K extends keyof Methods>(name: K, kinds: string): (...args: Args<K>) => Output<K> {
  return (...args: Args<K>): Output<K> =>
    call((): number | Range => {
      const values = args.map((v: number | Range, i: number): Value => {
        const kind = kinds.charAt(i);
        if (typeof v === "number") {
          if (kind === "q") return integer(v, "n_qubits", 1, 3);
          if (kind === "g") return integer(v, "d", 2, 64);
          if (kind === "c") return channels[integer(v, "channel", 0, 5)] ?? "BitFlip";
          if (kind === "s") return integer(v, "keep", 0, 1) === 0 ? "A" : "B";
          return kind === "d" ? integer(v, "dimension", 1, 64) : v;
        }
        const flat = v.flat();
        if (kind === "t" && flat.length !== 3)
          throw new QinfoError(KIND.INVALID_INPUT, "invalid_input", "r", "three entries");
        if (kind === "e")
          return flat
            .map((n: number): string => "IXYZ".charAt(integer(n, "paulis", 0, 3)))
            .join("");
        return flat.map((n: number): number | boolean => {
          if (kind === "b") return integer(n, "keep", 0, 1) === 1;
          if (kind === "l") return integer(n, "dims", 1, 64);
          if (kind === "p") return integer(n, "perm", 0, (args[0] as Range).flat().length - 1);
          return n;
        });
      });
      const fn = engine().f64[name] as (...p: typeof values) => ReturnType<Methods[keyof Methods]>;
      const value = fn(...values);
      if (typeof value === "number") return value;
      if ("count" in value) return [[value.count, ...Array.from(value.operators)]];
      if ("vectors" in value) return [[...Array.from(value.values), ...Array.from(value.vectors)]];
      return column(value);
    }) as Output<K>;
}
/** Build a matrix from generalized Bloch coordinates.
 * @customfunction DENSITY_FROM_GELL_MANN
 * @param args d Dimensionless integer 2 through 64; dimension products at most 64.; r Exactly d*d-1 finite dimensionless coordinates; norm unrestricted.
 * @returns Dimensionless entries as a column, row-major interleaved real/imaginary for complex results. */
export const density_from_gell_mann = bind("densityFromGellMann", "dv");
/** Build the four Pauli channel operators.
 * @customfunction PAULI_CHANNEL_KRAUS
 * @param args px Dimensionless finite probabilities in [0,1]; Pauli probabilities sum to at most 1.; py Dimensionless finite probabilities in [0,1]; Pauli probabilities sum to at most 1.; pz Dimensionless finite probabilities in [0,1]; Pauli probabilities sum to at most 1.
 * @returns Dimensionless row: count, then consecutive row-major interleaved real/imaginary operators. */
export const pauli_channel_kraus = bind("pauliChannelKraus", "fff");
/** Build the four generalized amplitude damping operators.
 * @customfunction GENERALIZED_AMPLITUDE_DAMPING_KRAUS
 * @param args gamma Dimensionless finite probability in [0,1].; p Dimensionless finite probability in [0,1].
 * @returns Dimensionless row: count, then consecutive row-major interleaved real/imaginary operators. */
export const generalized_amplitude_damping_kraus = bind("generalizedAmplitudeDampingKraus", "ff");
/** Build the operators of a qubit channel.
 * @customfunction QUBIT_CHANNEL_KRAUS
 * @param args channel Dimensionless code: BitFlip=0, PhaseFlip=1, BitPhaseFlip=2, Depolarizing=3, AmplitudeDamping=4, PhaseDamping=5.; p Dimensionless finite probability in [0,1].
 * @returns Dimensionless row: count, then consecutive row-major interleaved real/imaginary operators. */
export const qubit_channel_kraus = bind("qubitChannelKraus", "cf");
/** Apply consecutive Kraus operator blocks.
 * @customfunction APPLY_KRAUS
 * @param args d Dimensionless integer 1 through 64; dimension products at most 64.; kraus Dimensionless finite row-major interleaved real/imaginary entries.; rho Dimensionless finite row-major interleaved real/imaginary entries.
 * @returns Dimensionless entries as a column, row-major interleaved real/imaginary for complex results. */
export const apply_kraus = bind("applyKraus", "dvv");
/** Mix a matrix with its trace times the identity.
 * @customfunction DEPOLARIZE
 * @param args d Dimensionless integer 1 through 64; dimension products at most 64.; p Dimensionless finite probability in [0,1].; rho Dimensionless finite row-major interleaved real/imaginary entries.
 * @returns Dimensionless entries as a column, row-major interleaved real/imaginary for complex results. */
export const depolarize = bind("depolarize", "dfv");
/** Return process fidelity against a target gate.
 * @customfunction PROCESS_FIDELITY
 * @param args d Dimensionless integer 1 through 64; dimension products at most 64.; kraus Dimensionless finite row-major interleaved real/imaginary entries.; target Dimensionless finite row-major interleaved real/imaginary entries.
 * @returns Dimensionless value. */
export const process_fidelity = bind("processFidelity", "dvv");
/** Return average gate fidelity against a target gate.
 * @customfunction AVERAGE_GATE_FIDELITY
 * @param args d Dimensionless integer 1 through 64; dimension products at most 64.; kraus Dimensionless finite row-major interleaved real/imaginary entries.; target Dimensionless finite row-major interleaved real/imaginary entries.
 * @returns Dimensionless value. */
export const average_gate_fidelity = bind("averageGateFidelity", "dvv");
/** Return the Kronecker product.
 * @customfunction KRON
 * @param args da Dimensionless integer 1 through 64; dimension products at most 64.; a Dimensionless finite row-major interleaved real/imaginary entries.; db Dimensionless integer 1 through 64; dimension products at most 64.; b Dimensionless finite row-major interleaved real/imaginary entries.
 * @returns Dimensionless entries as a column, row-major interleaved real/imaginary for complex results. */
export const kron = bind("kron", "dvdv");
/** Trace out one bipartite subsystem.
 * @customfunction PARTIAL_TRACE
 * @param args da Dimensionless integer 1 through 64; dimension products at most 64.; db Dimensionless integer 1 through 64; dimension products at most 64.; keep Dimensionless subsystem code A=0, B=1.; rho Dimensionless finite row-major interleaved real/imaginary entries.
 * @returns Dimensionless entries as a column, row-major interleaved real/imaginary for complex results. */
export const partial_trace = bind("partialTrace", "ddsv");
/** Trace out the subsystems whose keep flags are zero.
 * @customfunction PARTIAL_TRACE_MULTI
 * @param args dims Dimensionless positive integer dimensions, product at most 64.; keep Dimensionless flags 0=trace out, 1=keep.; rho Dimensionless finite row-major interleaved real/imaginary entries.
 * @returns Dimensionless entries as a column, row-major interleaved real/imaginary for complex results. */
export const partial_trace_multi = bind("partialTraceMulti", "lbv");
/** Reorder subsystems with output s taken from input perm[s].
 * @customfunction PERMUTE_SUBSYSTEMS
 * @param args dims Dimensionless positive integer dimensions, product at most 64.; perm Dimensionless permutation of 0 through dims.length-1.; rho Dimensionless finite row-major interleaved real/imaginary entries.
 * @returns Dimensionless entries as a column, row-major interleaved real/imaginary for complex results. */
export const permute_subsystems = bind("permuteSubsystems", "lpv");
/** Return ascending Hermitian eigenvalues.
 * @customfunction HERMITIAN_EIGENVALUES
 * @param args d Dimensionless integer 1 through 64; dimension products at most 64.; a Dimensionless finite Hermitian d by d matrix; trace unchecked.
 * @returns Ascending dimensionless eigenvalues as a column. */
export const hermitian_eigenvalues = bind("hermitianEigenvalues", "dv");
/** Return ascending eigenvalues followed by column eigenvectors.
 * @customfunction HERMITIAN_EIGEN
 * @param args d Dimensionless integer 1 through 64; dimension products at most 64.; a Dimensionless finite Hermitian d by d matrix; trace unchecked.
 * @returns Dimensionless row: eigenvalues, then row-major interleaved real/imaginary eigenvectors (columns). */
export const hermitian_eigen = bind("hermitianEigen", "dv");
/** Return the positive semidefinite matrix square root.
 * @customfunction PSD_SQRT
 * @param args d Dimensionless integer 1 through 64; dimension products at most 64.; a Dimensionless finite Hermitian PSD d by d matrix; trace unchecked.
 * @returns Dimensionless entries as a column, row-major interleaved real/imaginary for complex results. */
export const psd_sqrt = bind("psdSqrt", "dv");
/** Return pure two-qubit concurrence with automatic normalization.
 * @customfunction CONCURRENCE_PURE
 * @param args psi Finite dimensionless ket with positive norm; four complex entries for two qubits.
 * @returns Dimensionless value. */
export const concurrence_pure = bind("concurrencePure", "v");
/** Return pure bipartite I-concurrence with automatic normalization.
 * @customfunction I_CONCURRENCE
 * @param args da Dimensionless integer 1 through 64; dimension products at most 64.; db Dimensionless integer 1 through 64; dimension products at most 64.; psi Exactly da*db finite dimensionless complex amplitudes with positive norm.
 * @returns Dimensionless value. */
export const i_concurrence = bind("iConcurrence", "ddv");
/** Return mixed two-qubit concurrence.
 * @customfunction CONCURRENCE
 * @param args rho Dimensionless finite Hermitian PSD 4 by 4 state; trace unchecked.
 * @returns Dimensionless value. */
export const concurrence = bind("concurrence", "v");
/** Return two-qubit entanglement of formation.
 * @customfunction ENTANGLEMENT_OF_FORMATION
 * @param args rho Dimensionless finite Hermitian PSD 4 by 4 state; trace unchecked.
 * @returns Bits. */
export const entanglement_of_formation = bind("entanglementOfFormation", "v");
/** Return Shannon entropy without checking normalization.
 * @customfunction SHANNON_ENTROPY
 * @param args p Nonempty finite nonnegative dimensionless probabilities; sum unchecked.
 * @returns Bits. */
export const shannon_entropy = bind("shannonEntropy", "v");
/** Return von Neumann entropy with the eigenvalue cutoff.
 * @customfunction VON_NEUMANN_ENTROPY
 * @param args d Dimensionless integer 1 through 64; dimension products at most 64.; rho Dimensionless finite Hermitian PSD d by d matrix; trace unchecked.
 * @returns Bits. */
export const von_neumann_entropy = bind("vonNeumannEntropy", "dv");
/** Return Renyi entropy with the eigenvalue cutoff.
 * @customfunction RENYI_ENTROPY
 * @param args d Dimensionless integer 1 through 64; dimension products at most 64.; alpha Dimensionless finite positive order; 1 selects von Neumann entropy.; rho Dimensionless finite Hermitian PSD d by d matrix; trace unchecked.
 * @returns Bits. */
export const renyi_entropy = bind("renyiEntropy", "dfv");
/** Return directed relative entropy in bits.
 * @customfunction RELATIVE_ENTROPY
 * @param args d Dimensionless integer 1 through 64; dimension products at most 64.; rho Dimensionless finite Hermitian PSD d by d matrix; trace unchecked.; sigma Dimensionless finite Hermitian PSD d by d matrix; trace unchecked.
 * @returns Bits. */
export const relative_entropy = bind("relativeEntropy", "dvv");
/** Return S(AB) minus S(B).
 * @customfunction CONDITIONAL_ENTROPY
 * @param args da Dimensionless integer 1 through 64; dimension products at most 64.; db Dimensionless integer 1 through 64; dimension products at most 64.; rho Dimensionless finite Hermitian PSD (da*db) by (da*db) matrix; trace unchecked.
 * @returns Bits. */
export const conditional_entropy = bind("conditionalEntropy", "ddv");
/** Return S(A) plus S(B) minus S(AB).
 * @customfunction MUTUAL_INFORMATION
 * @param args da Dimensionless integer 1 through 64; dimension products at most 64.; db Dimensionless integer 1 through 64; dimension products at most 64.; rho Dimensionless finite Hermitian PSD (da*db) by (da*db) matrix; trace unchecked.
 * @returns Bits. */
export const mutual_information = bind("mutualInformation", "ddv");

/** Return squared quantum fidelity.
 * @customfunction FIDELITY
 * @param args Dimensionless inputs; d Integer 1..64; rho, sigma Finite Hermitian PSD d by d states; traces unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts.
 * @returns Dimensionless value. */
export const fidelity = bind("fidelity", "dvv");

/** Return half the trace norm of the difference.
 * @customfunction TRACE_DISTANCE
 * @param args Dimensionless inputs; d Integer 1..64; rho, sigma Finite Hermitian d by d matrices; traces unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts.
 * @returns Dimensionless value. */
export const trace_distance = bind("traceDistance", "dvv");

/** Return the Bures distance.
 * @customfunction BURES_DISTANCE
 * @param args Dimensionless inputs; d Integer 1..64; rho, sigma Finite Hermitian PSD d by d states; traces unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts.
 * @returns Dimensionless value. */
export const bures_distance = bind("buresDistance", "dvv");

/** Return the Hilbert-Schmidt distance.
 * @customfunction HILBERT_SCHMIDT_DISTANCE
 * @param args Dimensionless inputs; d Integer 1..64; rho, sigma Finite Hermitian d by d matrices; positivity and traces unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts.
 * @returns Dimensionless value. */
export const hilbert_schmidt_distance = bind("hilbertSchmidtDistance", "dvv");

/** Return quantum Jensen-Shannon divergence.
 * @customfunction JENSEN_SHANNON_DIVERGENCE
 * @param args Dimensionless inputs; d Integer 1..64; rho, sigma Finite Hermitian PSD d by d states; traces unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts.
 * @returns Bits. */
export const jensen_shannon_divergence = bind("jensenShannonDivergence", "dvv");

/** Normalize caller-supplied standard normal samples into a ket.
 * @customfunction HAAR_STATE
 * @param args Dimensionless inputs; d Integer 1..64; normals Exactly 2*d finite independent standard normals with nonzero norm. Ranges flatten row by row; complex entries interleave real/imaginary parts.
 * @returns Dimensionless complex ket column. */
export const haar_state = bind("haarState", "dv");

/** Build a Haar unitary from caller-supplied standard normals.
 * @customfunction HAAR_UNITARY
 * @param args Dimensionless inputs; d Integer 1..64; normals Exactly 2*d*d finite independent standard normals; columns independent. Ranges flatten row by row; complex entries interleave real/imaginary parts.
 * @returns Dimensionless complex matrix column. */
export const haar_unitary = bind("haarUnitary", "dv");

/** Transpose one bipartite subsystem.
 * @customfunction PARTIAL_TRANSPOSE
 * @param args Dimensionless inputs; da, db Positive integer dimensions with da*db<=64; which Enum A=0, B=1; rho Finite (da*db) squared complex entries. Ranges flatten row by row; complex entries interleave real/imaginary parts.
 * @returns Dimensionless complex matrix column. */
export const partial_transpose = bind("partialTranspose", "ddsv");

/** Return the sum of negative partial-transpose eigenvalue magnitudes.
 * @customfunction NEGATIVITY
 * @param args Dimensionless inputs; da, db Positive integer dimensions with da*db<=64; rho Finite Hermitian bipartite matrix; trace unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts.
 * @returns Dimensionless value. */
export const negativity = bind("negativity", "ddv");

/** Return the base-two logarithm of the partial-transpose trace norm.
 * @customfunction LOG_NEGATIVITY
 * @param args Dimensionless inputs; da, db Positive integer dimensions with da*db<=64; rho Finite Hermitian bipartite matrix with nonzero trace norm. Ranges flatten row by row; complex entries interleave real/imaginary parts.
 * @returns Bits. */
export const log_negativity = bind("logNegativity", "ddv");

/** Realign a bipartite Hermitian matrix.
 * @customfunction REALIGN
 * @param args Dimensionless inputs; da, db Positive integers with da*db<=64 and da*da<=64; rho Finite Hermitian bipartite matrix. Ranges flatten row by row; complex entries interleave real/imaginary parts.
 * @returns Dimensionless complex matrix column, da*da by db*db. */
export const realign = bind("realign", "ddv");

/** Return the trace norm of the realigned matrix.
 * @customfunction CCNR_NORM
 * @param args Dimensionless inputs; da, db Positive integers with da*db<=64 and da*da<=64; rho Finite Hermitian bipartite matrix; positivity and trace unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts.
 * @returns Dimensionless value. */
export const ccnr_norm = bind("ccnrNorm", "ddv");

/** Reshuffle Choi into a column-stacking superoperator.
 * @customfunction SUPEROPERATOR_FROM_CHOI
 * @param args Dimensionless inputs; d Integer 1..8; choi Exactly d^4 finite complex entries. Ranges flatten row by row; complex entries interleave real/imaginary parts.
 * @returns Dimensionless complex matrix column. */
export const superoperator_from_choi = bind("superoperatorFromChoi", "dv");

/** Reshuffle a column-stacking superoperator into Choi.
 * @customfunction CHOI_FROM_SUPEROPERATOR
 * @param args Dimensionless inputs; d Integer 1..8; superop Exactly d^4 finite complex entries. Ranges flatten row by row; complex entries interleave real/imaginary parts.
 * @returns Dimensionless complex matrix column. */
export const choi_from_superoperator = bind("choiFromSuperoperator", "dv");

/** Return the maximum entry magnitude of output partial trace minus identity.
 * @customfunction TRACE_PRESERVING_DEFECT
 * @param args Dimensionless inputs; d Integer 1..8; choi Exactly d^4 finite complex entries; positivity unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts.
 * @returns Dimensionless value. */
export const trace_preserving_defect = bind("tracePreservingDefect", "dv");

/** Return the maximum entry magnitude of input partial trace minus identity.
 * @customfunction UNITAL_DEFECT
 * @param args Dimensionless inputs; d Integer 1..8; choi Exactly d^4 finite complex entries; positivity unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts.
 * @returns Dimensionless value. */
export const unital_defect = bind("unitalDefect", "dv");

/** Build the unnormalized Choi matrix.
 * @customfunction CHOI_FROM_KRAUS
 * @param args Dimensionless inputs; d Integer 1..8; kraus Nonempty finite complex d*d blocks; trace preservation unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts.
 * @returns Dimensionless complex matrix column. */
export const choi_from_kraus = bind("choiFromKraus", "dv");

/** Build the column-stacking superoperator.
 * @customfunction SUPEROPERATOR_FROM_KRAUS
 * @param args Dimensionless inputs; d Integer 1..8; kraus Nonempty finite complex d*d blocks; trace preservation unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts.
 * @returns Dimensionless complex matrix column. */
export const superoperator_from_kraus = bind("superoperatorFromKraus", "dv");

/** Build the Pauli transfer matrix in I, X, Y, Z order.
 * @customfunction PTM_FROM_KRAUS
 * @param args Dimensionless inputs; n_qubits Integer 1..3; kraus Nonempty finite complex (2^n_qubits) squared blocks. Ranges flatten row by row; complex entries interleave real/imaginary parts.
 * @returns Dimensionless real matrix column. */
export const ptm_from_kraus = bind("ptmFromKraus", "qv");

/** Recover Kraus blocks from a Hermitian PSD Choi matrix.
 * @customfunction KRAUS_FROM_CHOI
 * @param args Dimensionless inputs; d Integer 1..8; choi Exactly d^4 finite Hermitian PSD complex entries; trace preservation unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts.
 * @returns Dimensionless row: count, operators in consecutive row-major complex blocks. */
export const kraus_from_choi = bind("krausFromChoi", "dv");

/** Pack Kraus blocks into a system-major dilation matrix.
 * @customfunction STINESPRING_FROM_KRAUS
 * @param args Dimensionless inputs; d Integer 1..64; kraus n nonempty finite d*d blocks with d*n<=64; isometry unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts.
 * @returns Dimensionless complex dilation column, (d*n) by d. */
export const stinespring_from_kraus = bind("stinespringFromKraus", "dv");

/** Extract Kraus blocks from a system-major dilation.
 * @customfunction KRAUS_FROM_STINESPRING
 * @param args Dimensionless inputs; d, n Positive integers with d*n<=64; v Exactly n*d*d finite complex entries; isometry unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts.
 * @returns Dimensionless column of consecutive complex Kraus blocks. */
export const kraus_from_stinespring = bind("krausFromStinespring", "ddv");

/** Compute the environment output for supplied Kraus blocks.
 * @customfunction COMPLEMENTARY_CHANNEL
 * @param args Dimensionless inputs; d Integer 1..64; kraus n nonempty finite d*d blocks with d*n<=64; rho Exactly d*d finite complex entries. Ranges flatten row by row; complex entries interleave real/imaginary parts.
 * @returns Dimensionless complex environment matrix column, n by n. */
export const complementary_channel = bind("complementaryChannel", "dvv");

/** Form the outer product of a ket without normalization.
 * @customfunction DENSITY_FROM_KET
 * @param args Dimensionless inputs; d Integer 1..64; ket Exactly d finite complex amplitudes; zero is accepted. Ranges flatten row by row; complex entries interleave real/imaginary parts.
 * @returns Dimensionless complex density matrix column. */
export const density_from_ket = bind("densityFromKet", "dv");

/** Return Tr(rho squared) without checking trace or positivity.
 * @customfunction PURITY
 * @param args Dimensionless inputs; d Integer 1..64; rho Exactly d*d finite Hermitian complex entries. Ranges flatten row by row; complex entries interleave real/imaginary parts.
 * @returns Dimensionless value. */
export const purity = bind("purity", "dv");
