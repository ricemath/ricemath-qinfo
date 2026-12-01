//! Representations of a channel: the Choi matrix, the superoperator and the Pauli transfer
//! matrix from Kraus operators, and Kraus operators from a Choi matrix.
//!
//! Status: planned. Row `CHANNEL-REPRESENTATIONS` writes this module and its test file
//! `tests/represent.rs`, and sets `status: implemented` in `spec/represent.yaml`. Nothing else
//! is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn choi_from_kraus<T: Float>(d: usize, kraus: &[Complex<T>], out: &mut [Complex<T>]) -> Result<(), Error>
//! pub fn superoperator_from_kraus<T: Float>(d: usize, kraus: &[Complex<T>], out: &mut [Complex<T>]) -> Result<(), Error>
//! pub fn ptm_from_kraus<T: Float>(n_qubits: usize, kraus: &[Complex<T>], out: &mut [T], work: &mut [Complex<T>]) -> Result<(), Error>
//! pub fn kraus_from_choi<T: Float>(d: usize, choi: &[Complex<T>], out: &mut [Complex<T>], work: &mut [Complex<T>]) -> Result<usize, Error>
//! ```
//!
//! Conventions (`D = d^2`; Kraus layout as in `crate::channel`; all matrices row-major):
//! Choi `J = sum_ij |i><j| x E(|i><j|)`, so `J[(i d + k) D + (j d + l)] = sum_m K_m[k][i]
//! conj(K_m[l][j])`; superoperator for column stacking (`vec(X)[j d + i] = X[i][j]`,
//! `vec(E(X)) = S vec(X)`), so `S[(j d + i) D + (l d + k)] = sum_m conj(K_m[j][l]) K_m[i][k]`;
//! Pauli transfer matrix `R[a][b] = (1/d) re Tr(P_a E(P_b))` for `n` qubits, `d = 2^n`, with
//! the base-4 digits of `a` (first qubit most significant; digit 0, 1, 2, 3 = I, X, Y, Z).
//!
//! Inputs, checked first in the order of the arguments (helpers of `crate::error`): `d` at
//! least 1 with `d * d <= MAX_DIM` (else `invalid("d", ..)`); `n_qubits` in `1..=3` (else
//! `invalid("n_qubits", ..)`); `kraus` not empty, a multiple of `d * d` entries, each finite
//! (else `invalid("kraus", ..)`); `choi` Hermitian with `D * D` entries (`check_hermitian`,
//! `"choi"`); `out` at least `D * D` entries (`check_room`, `"out"`); `work` at least `3 d * d`
//! (`ptm_from_kraus`) or `2 D * D` (`kraus_from_choi`) entries (`"work"`).
//!
//! Method (the tolerance factors of the fixture rows were measured for it,
//! `tools/oracle/mirror.py`; use `crate::matrix::{get, set}`, not indexing). Sums over `m`
//! run in the order of the operators.
//!
//! ```text
//! choi_from_kraus, superoperator_from_kraus: the formulas above, out starts at 0
//! ptm_from_kraus: for each b: P_b (Kronecker product of the digits) in work[0..dd],
//!   E(P_b) by the method of crate::channel::apply_kraus (work[dd..2dd] for K P_b, the sum
//!   in work[2dd..3dd]); for each a: R[a][b] = re(sum over k ascending of
//!   phi_k E(P_b)[k][pi(k)]) / d, with P_a |k> = phi_k |pi(k)> (as crate::bloch)
//! kraus_from_choi: eigenvalues lambda (ascending) and vectors V of choi
//!   (crate::eigen::eigen_lower, D x D; work: copy, V); c = crate::eigen::cutoff(D, max |lambda|);
//!   lambda below -c: invalid("choi", "is not completely positive");
//!   for k = D - 1 down to 0 with lambda_k > c: operator number n gets
//!   K_n[r][i] = sqrt(lambda_k) V[(i d + r)][k]; return the number of operators
//! ```
