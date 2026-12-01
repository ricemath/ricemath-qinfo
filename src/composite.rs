//! The Kronecker product of two matrices and the partial trace of a bipartite matrix.
//!
//! Status: planned. Row `KRON-AND-PARTIAL-TRACE` writes this module and its test file
//! `tests/composite.rs`, and sets `status: implemented` in `spec/composite.yaml`. Nothing else
//! is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn kron<T: Float>(da: usize, a: &[Complex<T>], db: usize, b: &[Complex<T>], out: &mut [Complex<T>]) -> Result<(), Error>
//! pub fn partial_trace<T: Float>(da: usize, db: usize, keep: Subsystem, rho: &[Complex<T>], out: &mut [Complex<T>]) -> Result<(), Error>
//! ```
//!
//! Layout (design point C5): every matrix is row-major in a caller slice; the basis state
//! `|i>|k>` of `A x B` has the index `i db + k`. The matrices need not be Hermitian.
//!
//! Inputs, checked first in the order of the arguments (helpers of `crate::error`):
//! `da` in `1..=MAX_DIM` (`check_dim`, name `"da"`); `a` exactly `da * da` finite entries
//! (`check_values`, `"a"`); `db` in `1..=MAX_DIM` and `da * db <= MAX_DIM` (else
//! `invalid("db", ..)`); `b` `db * db` finite entries (`"b"`); `rho` `(da db)^2` finite entries
//! (`"rho"`); `out` at least `(da db)^2` entries for `kron`, at least `da^2` (keep `A`) or
//! `db^2` (keep `B`) for `partial_trace` (`check_room`, `"out"`).
//!
//! Method (the tolerance factors of the fixture rows were measured for it,
//! `tools/oracle/mirror.py`; use `crate::matrix::{get, set}`, not indexing):
//!
//! ```text
//! kron:              out[(i db + k) (da db) + (j db + l)] = a[i da + j] * b[k db + l]
//! partial_trace, A:  out[i da + j] = sum over k = 0 .. db - 1 of rho[(i db + k) n + (j db + k)]
//! partial_trace, B:  out[k db + l] = sum over i = 0 .. da - 1 of rho[(i db + k) n + (i db + l)]
//! ```
//!
//! with `n = da db`; the sums run in ascending order and start at 0.
