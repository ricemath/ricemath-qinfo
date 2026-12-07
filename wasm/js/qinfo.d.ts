export type Matrix = ArrayLike<number>;
export type Subsystem = "A" | "B";
export type Channel = "BitFlip" | "PhaseFlip" | "BitPhaseFlip" | "Depolarizing" | "AmplitudeDamping" | "PhaseDamping";
export interface Eigen { values: Float64Array; vectors: Float64Array }
export interface Kraus { count: number; operators: Float64Array }
export declare const KIND: Readonly<{ OK: 0; INVALID_INPUT: 1; NO_VALUE: 2; NULL_POINTER: 3; PANIC: 4; UNKNOWN_ERROR: 5; BAD_CALL: 100 }>;
export declare class QinfoError extends Error {
  constructor(code: number, kindName: string, field: string, reason: string);
  code: number;
  kind: number;
  kindName: string;
  position: number;
  field: string;
  reason: string;
}
export interface Functions {
  hilbertSchmidtDistance(d: number, rho: Matrix, sigma: Matrix): number;
  jensenShannonDivergence(d: number, rho: Matrix, sigma: Matrix): number;
  realign(da: number, db: number, rho: Matrix): Float64Array;
  ccnrNorm(da: number, db: number, rho: Matrix): number;
  superoperatorFromChoi(d: number, choi: Matrix): Float64Array;
  choiFromSuperoperator(d: number, superop: Matrix): Float64Array;
  tracePreservingDefect(d: number, choi: Matrix): number;
  unitalDefect(d: number, choi: Matrix): number;
  stinespringFromKraus(d: number, kraus: Matrix): Float64Array;
  krausFromStinespring(d: number, n: number, v: Matrix): Float64Array;
  complementaryChannel(d: number, kraus: Matrix, rho: Matrix): Float64Array;

  densityFromGellMann(d: number, r: Matrix): Float64Array;
  pauliChannelKraus(px: number, py: number, pz: number): Kraus;
  generalizedAmplitudeDampingKraus(gamma: number, p: number): Kraus;
  processFidelity(d: number, kraus: Matrix, target: Matrix): number;
  averageGateFidelity(d: number, kraus: Matrix, target: Matrix): number;
  partialTraceMulti(dims: Matrix, keep: ArrayLike<boolean>, rho: Matrix): Float64Array;
  permuteSubsystems(dims: Matrix, perm: Matrix, rho: Matrix): Float64Array;
  concurrencePure(psi: Matrix): number;
  iConcurrence(da: number, db: number, psi: Matrix): number;
  conditionalEntropy(da: number, db: number, rho: Matrix): number;
  mutualInformation(da: number, db: number, rho: Matrix): number;
  call(name: string, ints: ArrayLike<number>, args: ArrayLike<number>): Float64Array;
  hermitianEigenvalues(d: number, a: Matrix): Float64Array;
  hermitianEigen(d: number, a: Matrix): Eigen;
  psdSqrt(d: number, a: Matrix): Float64Array;
  densityFromKet(d: number, ket: Matrix): Float64Array;
  purity(d: number, rho: Matrix): number;
  kron(da: number, a: Matrix, db: number, b: Matrix): Float64Array;
  partialTrace(da: number, db: number, keep: Subsystem, rho: Matrix): Float64Array;
  partialTranspose(da: number, db: number, which: Subsystem, rho: Matrix): Float64Array;
  negativity(da: number, db: number, rho: Matrix): number;
  logNegativity(da: number, db: number, rho: Matrix): number;
  shannonEntropy(p: Matrix): number;
  vonNeumannEntropy(d: number, rho: Matrix): number;
  renyiEntropy(d: number, alpha: number, rho: Matrix): number;
  relativeEntropy(d: number, rho: Matrix, sigma: Matrix): number;
  fidelity(d: number, rho: Matrix, sigma: Matrix): number;
  traceDistance(d: number, rho: Matrix, sigma: Matrix): number;
  buresDistance(d: number, rho: Matrix, sigma: Matrix): number;
  concurrence(rho: Matrix): number;
  entanglementOfFormation(rho: Matrix): number;
  blochVector(rho: Matrix): number[];
  densityFromBloch(r: Matrix): Float64Array;
  pauliExpectation(paulis: string, rho: Matrix): number;
  qubitChannelKraus(channel: Channel, p: number): Kraus;
  applyKraus(d: number, kraus: Matrix, rho: Matrix): Float64Array;
  depolarize(d: number, p: number, rho: Matrix): Float64Array;
  choiFromKraus(d: number, kraus: Matrix): Float64Array;
  superoperatorFromKraus(d: number, kraus: Matrix): Float64Array;
  ptmFromKraus(nQubits: number, kraus: Matrix): Float64Array;
  krausFromChoi(d: number, choi: Matrix): Kraus;
  haarState(d: number, normals: Matrix): Float64Array;
  haarUnitary(d: number, normals: Matrix): Float64Array;
  gellMannVector(d: number, rho: Matrix): Float64Array;
}
export interface Qinfo {
  version: string;
  exports: WebAssembly.Exports;
  functionNames: readonly string[];
  f64: Functions;
  f32: Functions;
}
/** With no argument, load the qinfo.wasm file packaged next to qinfo.js. */
export declare function load(source?: BufferSource | WebAssembly.Module): Promise<Qinfo>;
