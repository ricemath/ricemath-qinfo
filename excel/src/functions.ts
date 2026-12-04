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
