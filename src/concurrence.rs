//! The concurrence and the entanglement of formation of a two-qubit state (Wootters).
//!
//! Status: planned. Row `TWO-QUBIT-CONCURRENCE-AND-EOF` writes this module and its test file
//! `tests/concurrence.rs`, and sets `status: implemented` in `spec/concurrence.yaml`. Nothing
//! else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn concurrence<T: Float>(rho: &[Complex<T>], work: &mut [Complex<T>]) -> Result<T, Error>
//! pub fn entanglement_of_formation<T: Float>(rho: &[Complex<T>], work: &mut [Complex<T>]) -> Result<T, Error>
//! ```
//!
//! Inputs, checked first in the order of the arguments (helpers of `crate::error`): `rho`
//! Hermitian with 16 entries (a 4 x 4 two-qubit matrix, basis `|00>, |01>, |10>, |11>`;
//! `check_hermitian(name "rho", d = 4)`); `work` at least 64 entries (`check_room`, `"work"`).
//!
//! Method (the tolerance factors of the fixture rows were measured for it,
//! `tools/oracle/mirror.py`; use `crate::matrix::{get, set, herm_at}`, not indexing). Products
//! `(XY)_ij = sum_k X_ik Y_kj` with `k` ascending.
//!
//! ```text
//! S = crate::eigen::psd_sqrt(4, rho, work[0..16], work[16..48]); map InvalidInput "a" to "rho"
//! tilde_ij = s_i s_j conj(herm_at(rho, 3 - i, 3 - j)),  s = (-1, 1, 1, -1)   (= (Y x Y) conj(rho) (Y x Y))
//! M = (S tilde) S   (S tilde into work[16..32], M into work[32..48])
//! mu = eigenvalues of M by crate::eigen::eigen_lower (work[48..64] as its copy)
//! c = crate::eigen::cutoff(4, max |mu|); l_k = sqrt(mu_k) for mu_k > c, else 0 (no error)
//! sort l descending: C = max(0, ((l1 - l2) - l3) - l4)
//! entanglement_of_formation: C = 0 gives 0; else r = sqrt((1 - C)(1 + C)),
//!   x = (1 + r) * 1/2,  y = (C C) / ((1 + r) 2)   (y = 1 - x without cancellation),
//!   E = (0 - x log2 x) - y log2 y   (a term with a value of 0 is left out)
//! ```
