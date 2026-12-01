//! The Shannon entropy of a probability vector and the von Neumann, Renyi and relative
//! entropies of states, in bits.
//!
//! Status: implemented. Row `ENTROPIES` writes this module and its test file `tests/entropy.rs`,
//! and sets `status: implemented` in `spec/entropy.yaml`.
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

use crate::complex::Complex;
use crate::eigen::{cutoff, eigen_lower};
use crate::error::{Error, check_dim, check_hermitian, check_room, invalid};
use crate::float::Float;
use crate::matrix::{get, prefix_mut};
use crate::types::MAX_DIM;

/// Shannon entropy `-sum p_i log2(p_i)` in index order, omitting zero entries.
/// The vector must be nonempty, finite and nonnegative; its sum is not checked.
///
/// # Errors
/// Returns [`Error::InvalidInput`] named `"p"` for an invalid vector.
///
/// # Example
/// ```
/// let h = ricemath_qinfo::entropy::shannon_entropy(&[0.5_f64, 0.5]).unwrap();
/// assert_eq!(h.to_bits(), 1.0_f64.to_bits());
/// ```
pub fn shannon_entropy<T: Float>(p: &[T]) -> Result<T, Error> {
    if p.is_empty() || p.iter().any(|x| !x.is_finite() || *x < T::ZERO) {
        return Err(invalid("p", "must be nonempty, finite and nonnegative"));
    }
    Ok(entropy_sum(p))
}

/// Von Neumann entropy `-sum lambda log2(lambda)`, in bits, after the eigenvalue cutoff.
/// `rho` must be a finite Hermitian `d x d` matrix with `1 <= d <= MAX_DIM` and
/// no eigenvalue below the negative cutoff. Its trace is not checked.
/// `work` needs at least `d * d` entries; its contents are overwritten.
///
/// # Errors
/// [`Error::InvalidInput`] names `"d"`, `"rho"` or `"work"` for invalid inputs.
/// [`Error::NoValue`] means the eigen iteration did not converge.
///
/// # Example
/// ```
/// use ricemath_qinfo::Complex;
/// let h = ricemath_qinfo::entropy::von_neumann_entropy(
///     1, &[Complex::real(1.0_f64)], &mut [Complex::zero()]).unwrap();
/// assert!(h.abs() < 1e-15);
/// ```
pub fn von_neumann_entropy<T: Float>(
    d: usize,
    rho: &[Complex<T>],
    work: &mut [Complex<T>],
) -> Result<T, Error> {
    check_dim("d", d)?;
    check_hermitian("rho", d, rho)?;
    check_room("work", work.len(), d * d)?;
    let mut values = [T::ZERO; MAX_DIM];
    let values = prefix_mut("values", &mut values, d)?;
    eigen_lower(d, rho, values, None, work)?;
    trim("rho", d, values)?;
    Ok(entropy_sum(values))
}

/// Renyi entropy `log2(sum lambda^alpha) / (1 - alpha)` in bits, using the cutoff.
/// At `alpha = 1` this calls [`von_neumann_entropy`]. `alpha` must be finite and
/// positive; `d`, `rho` and `work` obey that function's rules (trace is not checked).
///
/// # Errors
/// As [`von_neumann_entropy`], plus [`Error::InvalidInput`] named `"alpha"` when
/// the order is not finite and positive. Inputs are checked in argument order.
///
/// # Example
/// ```
/// use ricemath_qinfo::Complex;
/// let h = ricemath_qinfo::entropy::renyi_entropy(
///     1, 2.0, &[Complex::real(1.0_f64)], &mut [Complex::zero()]).unwrap();
/// assert!(h.abs() < 1e-15);
/// ```
pub fn renyi_entropy<T: Float>(
    d: usize,
    alpha: T,
    rho: &[Complex<T>],
    work: &mut [Complex<T>],
) -> Result<T, Error> {
    check_dim("d", d)?;
    if !alpha.is_finite() || alpha <= T::ZERO {
        return Err(invalid("alpha", "must be finite and positive"));
    }
    check_hermitian("rho", d, rho)?;
    check_room("work", work.len(), d * d)?;
    if alpha == T::ONE {
        return von_neumann_entropy(d, rho, work);
    }
    let mut values = [T::ZERO; MAX_DIM];
    let values = prefix_mut("values", &mut values, d)?;
    eigen_lower(d, rho, values, None, work)?;
    trim("rho", d, values)?;
    let mut sum = T::ZERO;
    for &x in values.iter() {
        if x > T::ZERO {
            sum = sum + x.powf(alpha);
        }
    }
    Ok(sum.log2() / (T::ONE - alpha))
}

/// Relative entropy `Tr rho (log2 rho - log2 sigma)`, using eigenvector overlaps.
/// `rho` and `sigma` must be finite Hermitian `d x d` matrices, `1 <= d <= MAX_DIM`,
/// with no eigenvalue below their negative cutoff. Traces are not checked.
/// `work` needs `3 * d * d` entries and is overwritten.
///
/// # Errors
/// [`Error::InvalidInput`] names `"d"`, `"rho"`, `"sigma"` or `"work"` for invalid
/// inputs. [`Error::NoValue`] means eigen iteration failed or `rho` has weight
/// above `8 d eps max(lambda)` outside the cutoff support of `sigma`.
///
/// # Example
/// ```
/// use ricemath_qinfo::Complex;
/// let rho = [Complex::real(1.0_f64)];
/// let h = ricemath_qinfo::entropy::relative_entropy(
///     1, &rho, &rho, &mut [Complex::zero(); 3]).unwrap();
/// assert!(h.abs() < 1e-15);
/// ```
pub fn relative_entropy<T: Float>(
    d: usize,
    rho: &[Complex<T>],
    sigma: &[Complex<T>],
    work: &mut [Complex<T>],
) -> Result<T, Error> {
    check_dim("d", d)?;
    check_hermitian("rho", d, rho)?;
    check_hermitian("sigma", d, sigma)?;
    check_room("work", work.len(), 3 * d * d)?;
    let (copy, vectors) = work.split_at_mut(d * d);
    let (v, w) = vectors.split_at_mut(d * d);
    let (mut lambda, mut mu) = ([T::ZERO; MAX_DIM], [T::ZERO; MAX_DIM]);
    let lambda = prefix_mut("lambda", &mut lambda, d)?;
    let mu = prefix_mut("mu", &mut mu, d)?;
    eigen_lower(d, rho, lambda, Some(v), copy)?;
    let support = trim("rho", d, lambda)?;
    eigen_lower(d, sigma, mu, Some(w), copy)?;
    trim("sigma", d, mu)?;
    let mut s = -entropy_sum(lambda);
    for (j, &m) in mu.iter().enumerate() {
        let mut weight = T::ZERO;
        for (i, &l) in lambda.iter().enumerate() {
            let mut overlap = Complex::zero();
            for r in 0..d {
                overlap = overlap + get(v, r * d + i).conj() * get(w, r * d + j);
            }
            weight = weight + l * overlap.norm_sqr();
        }
        if m > T::ZERO {
            s = s - weight * m.log2();
        } else if weight > support {
            return Err(Error::NoValue {
                reason: "rho lies outside the support of sigma",
            });
        }
    }
    Ok(s)
}

fn entropy_sum<T: Float>(values: &[T]) -> T {
    let mut sum = T::ZERO;
    for &x in values {
        if x > T::ZERO {
            sum = sum - x * x.log2();
        }
    }
    sum
}

fn trim<T: Float>(name: &'static str, d: usize, values: &mut [T]) -> Result<T, Error> {
    let c = cutoff(d, values.iter().fold(T::ZERO, |top, x| top.max(x.abs())));
    for x in values {
        if *x < -c {
            return Err(invalid(name, "has a negative eigenvalue"));
        }
        if *x <= c {
            *x = T::ZERO;
        }
    }
    Ok(c)
}

/// Conditional entropy `S(AB) - S(B)`, in bits, with the C7 eigenvalue cutoff.
/// `rho` is a finite Hermitian `(da * db)` square matrix; its trace is not checked.
/// `work` needs at least `3 * (da * db)^2` complex entries.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid `da`, then `db` (dimensions must
/// be positive and their product at most [`MAX_DIM`]), then `rho`, then `work`.
/// Negative eigenvalues below the cutoff give `InvalidInput` for `rho`;
/// a failed eigen iteration gives [`Error::NoValue`].
///
/// # Examples
/// ```
/// use ricemath_qinfo::{Complex, entropy::conditional_entropy};
/// let h = conditional_entropy(1, 1, &[Complex::one()],
///     &mut [Complex::zero(); 3]).unwrap();
/// assert!(f64::abs(h) < 1e-15);
/// ```
pub fn conditional_entropy<T: Float>(
    da: usize,
    db: usize,
    rho: &[Complex<T>],
    work: &mut [Complex<T>],
) -> Result<T, Error> {
    let (ab, _, b) = bipartite_entropies(da, db, rho, work, false)?;
    Ok(ab - b)
}

/// Quantum mutual information `(S(A) + S(B)) - S(AB)`, in bits.
/// Uses the C7 cutoff; dimensions, state and workspace follow [`conditional_entropy`].
/// The trace is not checked and the result is not clamped.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid `da`, `db`, `rho`, or `work`,
/// in that order, or negative eigenvalues below the cutoff (`rho`).
/// A failed eigen iteration gives [`Error::NoValue`].
///
/// # Examples
/// ```
/// use ricemath_qinfo::{Complex, entropy::mutual_information};
/// let m = mutual_information(1, 1, &[Complex::one()],
///     &mut [Complex::zero(); 3]).unwrap();
/// assert!(f64::abs(m) < 1e-15);
/// ```
pub fn mutual_information<T: Float>(
    da: usize,
    db: usize,
    rho: &[Complex<T>],
    work: &mut [Complex<T>],
) -> Result<T, Error> {
    let (ab, a, b) = bipartite_entropies(da, db, rho, work, true)?;
    Ok((a + b) - ab)
}

fn bipartite_entropies<T: Float>(
    da: usize,
    db: usize,
    rho: &[Complex<T>],
    work: &mut [Complex<T>],
    need_a: bool,
) -> Result<(T, T, T), Error> {
    check_dim("da", da)?;
    check_dim("db", db)?;
    let n = da * db;
    if n > MAX_DIM {
        return Err(invalid("db", "da * db must be at most MAX_DIM"));
    }
    check_hermitian("rho", n, rho)?;
    check_room("work", work.len(), 3 * n * n)?;
    let (copy, rest) = work.split_at_mut(n * n);
    let (marginal, scratch) = rest.split_at_mut(n * n);
    for i in 0..n {
        for j in 0..n {
            crate::matrix::set(copy, i * n + j, crate::matrix::herm_at(rho, n, i, j));
        }
    }
    let ab = von_neumann_entropy(n, copy, scratch)?;
    crate::composite::partial_trace(da, db, crate::Subsystem::B, copy, marginal)?;
    let b = von_neumann_entropy(db, prefix_mut("work", marginal, db * db)?, scratch)?;
    let mut a = T::ZERO;
    if need_a {
        crate::composite::partial_trace(da, db, crate::Subsystem::A, copy, marginal)?;
        a = von_neumann_entropy(da, prefix_mut("work", marginal, da * da)?, scratch)?;
    }
    Ok((ab, a, b))
}
