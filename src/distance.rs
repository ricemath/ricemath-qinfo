//! The fidelity, the trace distance and the Bures distance of two states.
//!
//! Status: planned. Row `FIDELITY-TRACE-AND-BURES-DISTANCE` writes this module and its test
//! file `tests/distance.rs`, and sets `status: implemented` in `spec/distance.yaml`. Nothing
//! else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn fidelity<T: Float>(d: usize, rho: &[Complex<T>], sigma: &[Complex<T>], work: &mut [Complex<T>]) -> Result<T, Error>
//! pub fn trace_distance<T: Float>(d: usize, rho: &[Complex<T>], sigma: &[Complex<T>], work: &mut [Complex<T>]) -> Result<T, Error>
//! pub fn bures_distance<T: Float>(d: usize, rho: &[Complex<T>], sigma: &[Complex<T>], work: &mut [Complex<T>]) -> Result<T, Error>
//! ```
//!
//! Convention: the fidelity is `F = (Tr sqrt(sqrt(rho) sigma sqrt(rho)))^2` (in `[0, 1]` for
//! states); the trace distance is `(1/2) Tr|rho - sigma|`; the Bures distance is
//! `sqrt(Tr rho + Tr sigma - 2 sqrt(F))`.
//!
//! Inputs, checked first in the order of the arguments (helpers of `crate::error`): `d` in
//! `1..=MAX_DIM` (`check_dim`, `"d"`); `rho`, `sigma` Hermitian with `d * d` entries
//! (`check_hermitian`, `"rho"`, `"sigma"`); `work` at least `4 d * d` entries (`2 d * d` for
//! `trace_distance`; `check_room`, `"work"`).
//!
//! Method (the tolerance factors of the fixture rows were measured for it,
//! `tools/oracle/mirror.py`; use `crate::matrix::{get, set, herm_at}`, not indexing). Products
//! `(XY)_ij = sum_k X_ik Y_kj` with `k` ascending. Sums over eigenvalues run ascending.
//!
//! ```text
//! sF (fidelity, bures_distance):
//!   S = crate::eigen::psd_sqrt(d, rho, work[..d*d], work[d*d..3*d*d]); map its error
//!       InvalidInput "a" to InvalidInput "rho"
//!   T1 = S sigma_h  (sigma_h = herm_at of sigma), into work[d*d..2*d*d]
//!   M = T1 S, into work[2*d*d..3*d*d]
//!   mu = eigenvalues of M by crate::eigen::eigen_lower (work[3*d*d..4*d*d] as its copy)
//!   c = crate::eigen::cutoff(d, max |mu|); a mu below -c: invalid("sigma", "has a negative eigenvalue")
//!   sF = sum over mu_k > c of sqrt(mu_k)
//! fidelity       = sF * sF
//! trace_distance = (1/2) (sum_k |lambda_k|), lambda = eigenvalues of D_ij = herm_at(rho) - herm_at(sigma)
//! bures_distance = sqrt(max(B2, 0)),  B2 = (sum_i re rho_ii + sum_i re sigma_ii) - (sF + sF)
//! ```
//!
//! The Bures distance of two nearly equal states is ill-conditioned (the square root of a
//! difference near 0); the fixture rows of the case `near` have their own tolerance factor.
