//! The partial transpose of a bipartite matrix, and the negativity and the logarithmic
//! negativity of a bipartite state.
//!
//! Status: planned. Row `PARTIAL-TRANSPOSE-AND-NEGATIVITY` writes this module and its test file
//! `tests/ppt.rs`, and sets `status: implemented` in `spec/ppt.yaml`. Nothing else is in this
//! file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn partial_transpose<T: Float>(da: usize, db: usize, which: Subsystem, rho: &[Complex<T>], out: &mut [Complex<T>]) -> Result<(), Error>
//! pub fn negativity<T: Float>(da: usize, db: usize, rho: &[Complex<T>], work: &mut [Complex<T>]) -> Result<T, Error>
//! pub fn log_negativity<T: Float>(da: usize, db: usize, rho: &[Complex<T>], work: &mut [Complex<T>]) -> Result<T, Error>
//! ```
//!
//! Layout as in `crate::composite`: the basis state `|i>|k>` has the index `i db + k`,
//! `n = da db`.
//!
//! Inputs, checked first in the order of the arguments (helpers of `crate::error`): `da` in
//! `1..=MAX_DIM` (`check_dim`, `"da"`); `db` in `1..=MAX_DIM` and `da * db <= MAX_DIM` (else
//! `invalid("db", ..)`); `rho` `n * n` finite entries (`check_values`, `"rho"`; for
//! `negativity` and `log_negativity` Hermitian: `check_hermitian`, `"rho"`); `out` at least
//! `n * n` entries (`"out"`); `work` at least `2 n * n` entries (`"work"`).
//!
//! Method (the tolerance factors of the fixture rows were measured for it,
//! `tools/oracle/mirror.py`; use `crate::matrix::{get, set, herm_at}`, not indexing):
//!
//! ```text
//! partial_transpose, A: out[(i db + k) n + (j db + l)] = rho[(j db + k) n + (i db + l)]
//! partial_transpose, B: out[(i db + k) n + (j db + l)] = rho[(i db + l) n + (j db + k)]
//! ```
//!
//! `negativity`: write into `work[..n * n]` the transpose on `B` of the Hermitian matrix of
//! the lower triangle of `rho` (`herm_at`); its eigenvalues `lambda` (ascending) by
//! `crate::eigen::eigen_lower(n, pt, values, None, &mut work[n * n..])` with `values` the
//! first `n` entries of a stack array `[T::ZERO; MAX_DIM]` (`crate::matrix::prefix_mut`);
//! the result is `0 - sum of lambda_k over lambda_k < 0` (ascending; no cutoff).
//! `log_negativity`: the same eigenvalues; `log2(sum of |lambda_k|)` (ascending). A sum of 0
//! gives `Error::NoValue`.
