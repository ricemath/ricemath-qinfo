import { KIND, QinfoError } from "../../wasm/js/qinfo.js";
import { call, column, engine, integer } from "./engine.ts";

/**
 * Return the three Bloch coordinates of a qubit matrix.
 * @customfunction BLOCH_VECTOR
 * @param rho Dimensionless finite Hermitian 2 by 2 matrix, interleaved real/imaginary entries.
 * @returns Dimensionless coordinates (x, y, z) as a column; trace is not normalized.
 */
export function bloch_vector(rho: number[][]): number[][] {
  return call((): number[][] => column(engine().f64.blochVector(rho.flat())));
}
/**
 * Build a qubit matrix from Cartesian Bloch coordinates.
 * @customfunction DENSITY_FROM_BLOCH
 * @param r Three finite dimensionless coordinates (x, y, z); norm is not restricted.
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
 * @param paulis One to six dimensionless enum codes: I=0, X=1, Y=2, Z=3.
 * @param rho Dimensionless finite Hermitian 2^n by 2^n matrix, interleaved real/imaginary entries.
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
 * @param d Dimensionless integer dimension, 2 through 64 inclusive.
 * @param rho Dimensionless finite Hermitian d by d matrix, interleaved real/imaginary entries.
 * @returns Dimensionless d*d-1 coordinates as a column; at d=2 the order is (X, Y, Z).
 */
export function gell_mann_vector(d: number, rho: number[][]): number[][] {
  return call((): number[][] =>
    column(engine().f64.gellMannVector(integer(d, "d", 2, 64), rho.flat())),
  );
}

/**
 * Build a matrix from generalized Bloch coordinates.
 * @customfunction DENSITY_FROM_GELL_MANN
 * @param d Dimensionless integer 2 through 64; dimension products at most 64.
 * @param r Exactly d*d-1 finite dimensionless coordinates; norm unrestricted.
 * @returns Dimensionless entries as a column, row-major interleaved real/imaginary for complex results.
 */
export function density_from_gell_mann(d: number, r: number[][]): number[][] {
  return call((): number[][] =>
    column(engine().f64.densityFromGellMann(integer(d, "d", 2, 64), r.flat())),
  );
}

/**
 * Build the four Pauli channel operators.
 * @customfunction PAULI_CHANNEL_KRAUS
 * @param px Dimensionless finite probabilities in [0,1]; Pauli probabilities sum to at most 1.
 * @param py Dimensionless finite probabilities in [0,1]; Pauli probabilities sum to at most 1.
 * @param pz Dimensionless finite probabilities in [0,1]; Pauli probabilities sum to at most 1.
 * @returns Dimensionless entries as a column, row-major interleaved real/imaginary for complex results.
 */
export function pauli_channel_kraus(px: number, py: number, pz: number): number[][] {
  return call((): number[][] => {
    const value = engine().f64.pauliChannelKraus(px, py, pz);
    return [[value.count, ...value.operators]];
  });
}

/**
 * Build the four generalized amplitude damping operators.
 * @customfunction GENERALIZED_AMPLITUDE_DAMPING_KRAUS
 * @param gamma Dimensionless finite probability in [0,1].
 * @param p Dimensionless finite probability in [0,1].
 * @returns Dimensionless entries as a column, row-major interleaved real/imaginary for complex results.
 */
export function generalized_amplitude_damping_kraus(gamma: number, p: number): number[][] {
  return call((): number[][] => {
    const value = engine().f64.generalizedAmplitudeDampingKraus(gamma, p);
    return [[value.count, ...value.operators]];
  });
}

/**
 * Build the operators of a qubit channel.
 * @customfunction QUBIT_CHANNEL_KRAUS
 * @param channel Dimensionless code: BitFlip=0, PhaseFlip=1, BitPhaseFlip=2, Depolarizing=3, AmplitudeDamping=4, PhaseDamping=5.
 * @param p Dimensionless finite probability in [0,1].
 * @returns One row: count, then consecutive row-major interleaved real/imaginary operators.
 */
export function qubit_channel_kraus(channel: number, p: number): number[][] {
  return call((): number[][] => {
    const value = engine().f64.qubitChannelKraus(
      (
        [
          "BitFlip",
          "PhaseFlip",
          "BitPhaseFlip",
          "Depolarizing",
          "AmplitudeDamping",
          "PhaseDamping",
        ] as const
      )[integer(channel, "channel", 0, 5)] ?? "BitFlip",
      p,
    );
    return [[value.count, ...value.operators]];
  });
}

/**
 * Apply consecutive Kraus operator blocks.
 * @customfunction APPLY_KRAUS
 * @param d Dimensionless integer 1 through 64; dimension products at most 64.
 * @param kraus Dimensionless finite row-major interleaved real/imaginary entries.
 * @param rho Dimensionless finite row-major interleaved real/imaginary entries.
 * @returns Dimensionless entries as a column, row-major interleaved real/imaginary for complex results.
 */
export function apply_kraus(d: number, kraus: number[][], rho: number[][]): number[][] {
  return call((): number[][] =>
    column(engine().f64.applyKraus(integer(d, "d", 1, 64), kraus.flat(), rho.flat())),
  );
}

/**
 * Mix a matrix with its trace times the identity.
 * @customfunction DEPOLARIZE
 * @param d Dimensionless integer 1 through 64; dimension products at most 64.
 * @param p Dimensionless finite probability in [0,1].
 * @param rho Dimensionless finite row-major interleaved real/imaginary entries.
 * @returns Dimensionless entries as a column, row-major interleaved real/imaginary for complex results.
 */
export function depolarize(d: number, p: number, rho: number[][]): number[][] {
  return call((): number[][] =>
    column(engine().f64.depolarize(integer(d, "d", 1, 64), p, rho.flat())),
  );
}

/**
 * Return process fidelity against a target gate.
 * @customfunction PROCESS_FIDELITY
 * @param d Dimensionless integer 1 through 64; dimension products at most 64.
 * @param kraus Dimensionless finite row-major interleaved real/imaginary entries.
 * @param target Dimensionless finite row-major interleaved real/imaginary entries.
 * @returns Dimensionless value.
 */
export function process_fidelity(d: number, kraus: number[][], target: number[][]): number {
  return call((): number =>
    engine().f64.processFidelity(integer(d, "d", 1, 64), kraus.flat(), target.flat()),
  );
}

/**
 * Return average gate fidelity against a target gate.
 * @customfunction AVERAGE_GATE_FIDELITY
 * @param d Dimensionless integer 1 through 64; dimension products at most 64.
 * @param kraus Dimensionless finite row-major interleaved real/imaginary entries.
 * @param target Dimensionless finite row-major interleaved real/imaginary entries.
 * @returns Dimensionless value.
 */
export function average_gate_fidelity(d: number, kraus: number[][], target: number[][]): number {
  return call((): number =>
    engine().f64.averageGateFidelity(integer(d, "d", 1, 64), kraus.flat(), target.flat()),
  );
}

/**
 * Return the Kronecker product.
 * @customfunction KRON
 * @param da Dimensionless integer 1 through 64; dimension products at most 64.
 * @param a Dimensionless finite row-major interleaved real/imaginary entries.
 * @param db Dimensionless integer 1 through 64; dimension products at most 64.
 * @param b Dimensionless finite row-major interleaved real/imaginary entries.
 * @returns Dimensionless entries as a column, row-major interleaved real/imaginary for complex results.
 */
export function kron(da: number, a: number[][], db: number, b: number[][]): number[][] {
  return call((): number[][] =>
    column(
      engine().f64.kron(integer(da, "da", 1, 64), a.flat(), integer(db, "db", 1, 64), b.flat()),
    ),
  );
}

/**
 * Trace out one bipartite subsystem.
 * @customfunction PARTIAL_TRACE
 * @param da Dimensionless integer 1 through 64; dimension products at most 64.
 * @param db Dimensionless integer 1 through 64; dimension products at most 64.
 * @param keep Dimensionless subsystem code A=0, B=1.
 * @param rho Dimensionless finite row-major interleaved real/imaginary entries.
 * @returns Dimensionless entries as a column, row-major interleaved real/imaginary for complex results.
 */
export function partial_trace(da: number, db: number, keep: number, rho: number[][]): number[][] {
  return call((): number[][] =>
    column(
      engine().f64.partialTrace(
        integer(da, "da", 1, 64),
        integer(db, "db", 1, 64),
        integer(keep, "keep", 0, 1) === 0 ? "A" : "B",
        rho.flat(),
      ),
    ),
  );
}

/**
 * Trace out the subsystems whose keep flags are zero.
 * @customfunction PARTIAL_TRACE_MULTI
 * @param dims Dimensionless positive integer dimensions, product at most 64.
 * @param keep Dimensionless flags 0=trace out, 1=keep.
 * @param rho Dimensionless finite row-major interleaved real/imaginary entries.
 * @returns Dimensionless entries as a column, row-major interleaved real/imaginary for complex results.
 */
export function partial_trace_multi(
  dims: number[][],
  keep: number[][],
  rho: number[][],
): number[][] {
  return call((): number[][] =>
    column(
      engine().f64.partialTraceMulti(
        dims.flat().map((v: number): number => integer(v, "dims", 1, 64)),
        keep.flat().map((v: number): boolean => integer(v, "keep", 0, 1) === 1),
        rho.flat(),
      ),
    ),
  );
}

/**
 * Reorder subsystems with output s taken from input perm[s].
 * @customfunction PERMUTE_SUBSYSTEMS
 * @param dims Dimensionless positive integer dimensions, product at most 64.
 * @param perm Dimensionless permutation of 0 through dims.length-1.
 * @param rho Dimensionless finite row-major interleaved real/imaginary entries.
 * @returns Dimensionless entries as a column, row-major interleaved real/imaginary for complex results.
 */
export function permute_subsystems(
  dims: number[][],
  perm: number[][],
  rho: number[][],
): number[][] {
  return call((): number[][] =>
    column(
      engine().f64.permuteSubsystems(
        dims.flat().map((v: number): number => integer(v, "dims", 1, 64)),
        perm.flat().map((v: number): number => integer(v, "perm", 0, dims.flat().length - 1)),
        rho.flat(),
      ),
    ),
  );
}

/**
 * Return ascending Hermitian eigenvalues.
 * @customfunction HERMITIAN_EIGENVALUES
 * @param d Dimensionless integer 1 through 64; dimension products at most 64.
 * @param a Dimensionless finite Hermitian d by d matrix; entropy and square root require PSD; trace unchecked.
 * @returns Dimensionless entries as a column, row-major interleaved real/imaginary for complex results.
 */
export function hermitian_eigenvalues(d: number, a: number[][]): number[][] {
  return call((): number[][] =>
    column(engine().f64.hermitianEigenvalues(integer(d, "d", 1, 64), a.flat())),
  );
}

/**
 * Return ascending eigenvalues followed by column eigenvectors.
 * @customfunction HERMITIAN_EIGEN
 * @param d Dimensionless integer 1 through 64; dimension products at most 64.
 * @param a Dimensionless finite Hermitian d by d matrix; entropy and square root require PSD; trace unchecked.
 * @returns One row: eigenvalues, then row-major interleaved real/imaginary eigenvectors (columns).
 */
export function hermitian_eigen(d: number, a: number[][]): number[][] {
  return call((): number[][] => {
    const value = engine().f64.hermitianEigen(integer(d, "d", 1, 64), a.flat());
    return [[...value.values, ...value.vectors]];
  });
}

/**
 * Return the positive semidefinite matrix square root.
 * @customfunction PSD_SQRT
 * @param d Dimensionless integer 1 through 64; dimension products at most 64.
 * @param a Dimensionless finite Hermitian d by d matrix; entropy and square root require PSD; trace unchecked.
 * @returns Dimensionless entries as a column, row-major interleaved real/imaginary for complex results.
 */
export function psd_sqrt(d: number, a: number[][]): number[][] {
  return call((): number[][] => column(engine().f64.psdSqrt(integer(d, "d", 1, 64), a.flat())));
}

/**
 * Return pure two-qubit concurrence with automatic normalization.
 * @customfunction CONCURRENCE_PURE
 * @param psi Finite dimensionless ket with positive norm; four complex entries for two qubits.
 * @returns Dimensionless value.
 */
export function concurrence_pure(psi: number[][]): number {
  return call((): number => engine().f64.concurrencePure(psi.flat()));
}

/**
 * Return pure bipartite I-concurrence with automatic normalization.
 * @customfunction I_CONCURRENCE
 * @param da Dimensionless integer 1 through 64; dimension products at most 64.
 * @param db Dimensionless integer 1 through 64; dimension products at most 64.
 * @param psi Finite dimensionless ket with positive norm; four complex entries for two qubits.
 * @returns Dimensionless value.
 */
export function i_concurrence(da: number, db: number, psi: number[][]): number {
  return call((): number =>
    engine().f64.iConcurrence(integer(da, "da", 1, 64), integer(db, "db", 1, 64), psi.flat()),
  );
}

/**
 * Return mixed two-qubit concurrence.
 * @customfunction CONCURRENCE
 * @param rho Dimensionless finite Hermitian PSD 4 by 4 state; trace unchecked.
 * @returns Dimensionless value.
 */
export function concurrence(rho: number[][]): number {
  return call((): number => engine().f64.concurrence(rho.flat()));
}

/**
 * Return two-qubit entanglement of formation.
 * @customfunction ENTANGLEMENT_OF_FORMATION
 * @param rho Dimensionless finite Hermitian PSD 4 by 4 state; trace unchecked.
 * @returns Bits.
 */
export function entanglement_of_formation(rho: number[][]): number {
  return call((): number => engine().f64.entanglementOfFormation(rho.flat()));
}

/**
 * Return Shannon entropy without checking normalization.
 * @customfunction SHANNON_ENTROPY
 * @param p Nonempty finite nonnegative dimensionless probabilities; sum unchecked.
 * @returns Bits.
 */
export function shannon_entropy(p: number[][]): number {
  return call((): number => engine().f64.shannonEntropy(p.flat()));
}

/**
 * Return von Neumann entropy with the eigenvalue cutoff.
 * @customfunction VON_NEUMANN_ENTROPY
 * @param d Dimensionless integer 1 through 64; dimension products at most 64.
 * @param rho Dimensionless finite Hermitian d by d matrix; entropy and square root require PSD; trace unchecked.
 * @returns Bits.
 */
export function von_neumann_entropy(d: number, rho: number[][]): number {
  return call((): number => engine().f64.vonNeumannEntropy(integer(d, "d", 1, 64), rho.flat()));
}

/**
 * Return Renyi entropy with the eigenvalue cutoff.
 * @customfunction RENYI_ENTROPY
 * @param d Dimensionless integer 1 through 64; dimension products at most 64.
 * @param alpha Dimensionless finite positive order; 1 selects von Neumann entropy.
 * @param rho Dimensionless finite Hermitian d by d matrix; entropy and square root require PSD; trace unchecked.
 * @returns Bits.
 */
export function renyi_entropy(d: number, alpha: number, rho: number[][]): number {
  return call((): number => engine().f64.renyiEntropy(integer(d, "d", 1, 64), alpha, rho.flat()));
}

/**
 * Return directed relative entropy in bits.
 * @customfunction RELATIVE_ENTROPY
 * @param d Dimensionless integer 1 through 64; dimension products at most 64.
 * @param rho Dimensionless finite Hermitian d by d matrix; entropy and square root require PSD; trace unchecked.
 * @param sigma Dimensionless finite Hermitian d by d matrix; entropy and square root require PSD; trace unchecked.
 * @returns Bits.
 */
export function relative_entropy(d: number, rho: number[][], sigma: number[][]): number {
  return call((): number =>
    engine().f64.relativeEntropy(integer(d, "d", 1, 64), rho.flat(), sigma.flat()),
  );
}

/**
 * Return S(AB) minus S(B).
 * @customfunction CONDITIONAL_ENTROPY
 * @param da Dimensionless integer 1 through 64; dimension products at most 64.
 * @param db Dimensionless integer 1 through 64; dimension products at most 64.
 * @param rho Dimensionless finite Hermitian d by d matrix; entropy and square root require PSD; trace unchecked.
 * @returns Bits.
 */
export function conditional_entropy(da: number, db: number, rho: number[][]): number {
  return call((): number =>
    engine().f64.conditionalEntropy(integer(da, "da", 1, 64), integer(db, "db", 1, 64), rho.flat()),
  );
}

/**
 * Return S(A) plus S(B) minus S(AB).
 * @customfunction MUTUAL_INFORMATION
 * @param da Dimensionless integer 1 through 64; dimension products at most 64.
 * @param db Dimensionless integer 1 through 64; dimension products at most 64.
 * @param rho Dimensionless finite Hermitian d by d matrix; entropy and square root require PSD; trace unchecked.
 * @returns Bits.
 */
export function mutual_information(da: number, db: number, rho: number[][]): number {
  return call((): number =>
    engine().f64.mutualInformation(integer(da, "da", 1, 64), integer(db, "db", 1, 64), rho.flat()),
  );
}
