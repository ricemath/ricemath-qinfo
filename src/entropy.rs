//! The Shannon entropy of a probability vector and the von Neumann, Renyi and relative
//! entropies of states, in bits.
//!
//! Status: planned. Row `ENTROPIES` writes this module and its test file `tests/entropy.rs`,
//! and sets `status: implemented` in `spec/entropy.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn shannon_entropy<T: Float>(p: &[T]) -> Result<T, Error>
//! pub fn von_neumann_entropy<T: Float>(d: usize, rho: &[Complex<T>], work: &mut [Complex<T>]) -> Result<T, Error>
//! pub fn renyi_entropy<T: Float>(d: usize, alpha: T, rho: &[Complex<T>], work: &mut [Complex<T>]) -> Result<T, Error>
//! pub fn relative_entropy<T: Float>(d: usize, rho: &[Complex<T>], sigma: &[Complex<T>], work: &mut [Complex<T>]) -> Result<T, Error>
//! ```
//!
//! Inputs, checked first in the order of the arguments (helpers of `crate::error`): `p` not
//! empty, each entry finite and at least 0 (else `invalid("p", ..)`; the sum is not checked);
//! `d` in `1..=MAX_DIM` (`check_dim`, `"d"`); `alpha` finite and greater than 0 (else
//! `invalid("alpha", ..)`); `rho`, `sigma` Hermitian with `d * d` entries (`check_hermitian`,
//! `"rho"`, `"sigma"`); `work` at least `d * d` entries (`3 d * d` for `relative_entropy`;
//! `check_room`, `"work"`). The trace of a state is not checked.
//!
//! Method (the tolerance factors of the fixture rows were measured for it,
//! `tools/oracle/mirror.py`). Eigenvalues come from `crate::eigen::eigen_lower` (values in the
//! first `d` entries of a stack array `[T::ZERO; MAX_DIM]`, `crate::matrix::prefix_mut`); the
//! cutoff is `c = crate::eigen::cutoff(d, max |lambda|)`; an eigenvalue below `-c` gives
//! `invalid("rho", "has a negative eigenvalue")` (or `"sigma"`); an eigenvalue at most `c`
//! counts as 0 (design point C7). Sums run in ascending order of the eigenvalues.
//!
//! ```text
//! shannon_entropy:      0 - sum over p_i > 0 of p_i log2(p_i)          (index order)
//! von_neumann_entropy:  0 - sum over lambda_k > c of lambda_k log2(lambda_k)
//! renyi_entropy:        alpha = 1: von_neumann_entropy;
//!                       else log2(sum over lambda_k > c of powf(lambda_k, alpha)) / (1 - alpha)
//! relative_entropy:     lambda, V of rho and mu, W of sigma (eigen_lower with vectors; work:
//!                       copy, V, W), each with its own cutoff and check;
//!                       m_j = sum_i lambda_i |<v_i|w_j>|^2,  <v_i|w_j> = sum_r conj(v_ri) w_rj;
//!                       S = (sum over lambda_i > 0 of lambda_i log2 lambda_i)
//!                           - sum over j with mu_j > 0 of m_j log2(mu_j)      (j ascending);
//!                       mu_j = 0 with m_j > 8 d eps max(lambda): Error::NoValue (infinite).
//! ```
