//// Shannon entropy takes a probability vector and returns its entropy in bits.
///
/! The Shannon entropy of a probability vector and the von Neumann, Renyi and relative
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
///
/// # Usage
/// Use for classical probabilities; use [`von_neumann_entropy`] for a density matrix.
/// `p` must be nonempty, finite and nonnegative; entries are dimensionless probabilities.
/// The result is in bits, not nats. For an entropy of a distribution, supply a sum of 1:
/// normalization is not checked, and zero entries contribute zero.
///
/// # Errors
/// [`Error::InvalidInput`] named `"p"` for an empty vector, a nonfinite entry, or a negative entry.
///
/// # Examples
/// ```
/// use ricemath_qinfo::shannon_entropy;
/// let h = shannon_entropy(&[0.5_f64, 0.5]).unwrap();
/// assert_eq!(h.to_bits(), 1.0_f64.to_bits());
/// ```
///
/// # See also
/// [`von_neumann_entropy`] computes quantum entropy; [`renyi_entropy`] varies its order.
///
/// [`von_neumann_entropy`] applies it to the eigenvalues of a state.
/// For a family of entropies with a setting see [`renyi_entropy`]. Read more
/// about the method on English Wikipedia: [Shannon
/// entropy](https://en.wikipedia.org/wiki/Entropy_(information_theory)).
///
/// # References
///
/// Method: `docs/methods/entropy.md#shannon_entropy`.
/// Kind: definition.
/// Nielsen and Chuang: see-also, locator missing, not read.
/// Complete.
///
/// Generic over `Float`: `f32` and `f64` both work; `f32` carries about 1e-7 relative rounding, so prefer `f64` when the result needs more digits.
pub fn shannon_entropy<T: Float>(p: &[T]) -> Result<T, Error> {
    if p.is_empty() || p.iter().any(|x| !x.is_finite() || *x < T::ZERO) {
        return Err(invalid("p", "must be nonempty, finite and nonnegative"));
    }
    Ok(entropy_sum(p))
}

/// Von Neumann entropy `-sum lambda log2(lambda)`, in bits, after the eigenvalue cutoff.
///
/// # Usage
/// Use for the entropy in bits of a quantum state; use [`renyi_entropy`] to vary the order.
/// `d` is in `1..=MAX_DIM`; `rho` is a row-major, finite Hermitian matrix of `d * d`
/// dimensionless entries. Supply a normalized state: its trace is not checked.
/// Eigenvalues at most `c = 8 d eps max |lambda|` count as zero; those below `-c` fail.
/// `work` needs at least `d * d` complex entries and is overwritten; `eps` is the type's
/// machine epsilon, so the cutoff is larger for `f32` than for `f64`.
/// Do not interpret the result as nats or expect eigenvalues within the cutoff to survive.
///
/// # Errors
/// [`Error::InvalidInput`] names `"d"` for an out-of-range dimension; `"rho"` for a wrong
/// length, nonfinite entry, non-Hermitian matrix, or eigenvalue below `-c`; `"work"` for
/// a short slice. [`Error::NoValue`] means the eigen iteration did not converge.
///
/// # Examples
/// ```
/// use ricemath_qinfo::von_neumann_entropy;
/// use ricemath_qinfo::Complex;
/// // The maximally mixed qubit has one bit of entropy.
/// let z = Complex::<f64>::zero();
/// let h = Complex::real(0.5);
/// let rho = [h, z, z, h];
/// let entropy = von_neumann_entropy(2, &rho, &mut [z; 4]).unwrap();
/// assert!((entropy - 1.0).abs() <= 32.0 * f64::EPSILON);
/// ```
///
/// # See also
/// [`shannon_entropy`] takes probabilities; [`renyi_entropy`] varies the order;
/// [`relative_entropy`] compares two states.
///
/// It calls [`hermitian_eigenvalues`](crate::eigen::hermitian_eigenvalues) and
/// [`shannon_entropy`]. [`purity`](crate::state::purity) is a cheaper hint. For
/// two parts see [`conditional_entropy`] and
/// [`mutual_information`]. Read more about the method on English
/// Wikipedia: [von Neumann entropy](https://en.wikipedia.org/wiki/Von_Neumann_entropy).
///
/// # References
///
/// Method: `docs/methods/entropy.md#von_neumann_entropy`.
/// Kind: definition.
/// Nielsen and Chuang: see-also, locator missing, not read.
/// Complete.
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
///
/// # Usage
/// Use for entropy in bits at a dimensionless order `alpha`; use [`von_neumann_entropy`]
/// for order 1. `alpha` must be finite and positive; zero and negative orders are rejected.
/// `d` is in `1..=MAX_DIM`; `rho` has `d * d` finite, row-major Hermitian entries.
/// Eigenvalues at most `c = 8 d eps max |lambda|` count as zero; those below `-c` fail.
/// Supply a trace-1 state: normalization is not checked. `work` needs at least `d * d`
/// complex entries and is overwritten. Only exactly `alpha = 1` uses the von Neumann path.
/// For other orders near 1, rounding error is amplified by about `1 / |1 - alpha|`:
/// expect an error scale of `eps / |1 - alpha|`, rather than `eps`, before dimension
/// and input-scale factors. All finite positive orders are accepted, but accuracy degrades
/// as this ratio grows; the ordinary fixture bounds exclude orders near 1 other than 1.
/// For `f32`, use `eps = f32::EPSILON` in this rule and prefer `f64` when the ratio is
/// too large for the required accuracy. If a requested `f32` order rounds to exactly 1,
/// the result is the von Neumann entropy at the rounded order, not the requested order.
///
/// # Errors
/// [`Error::InvalidInput`] names `"d"` for an out-of-range dimension; `"alpha"` for a
/// nonfinite or nonpositive order; `"rho"` for a wrong length, nonfinite entry,
/// non-Hermitian matrix, or eigenvalue below `-c`; `"work"` for a short slice.
/// [`Error::NoValue`] means the eigen iteration did not converge.
///
/// # Examples
/// ```
/// use ricemath_qinfo::renyi_entropy;
/// use ricemath_qinfo::Complex;
/// // The maximally mixed qubit also has one bit at order 2.
/// let z = Complex::<f64>::zero();
/// let h = Complex::real(0.5);
/// let rho = [h, z, z, h];
/// let entropy = renyi_entropy(2, 2.0, &rho, &mut [z; 4]).unwrap();
/// assert!((entropy - 1.0).abs() <= 32.0 * f64::EPSILON);
/// ```
///
/// # See also
/// [`von_neumann_entropy`] is the order-1 case; [`purity`](crate::state::purity) gives
/// `Tr(rho^2)`, used at order 2.
///
/// For the standard entropy use [`von_neumann_entropy`]. With `alpha` =
/// 2 the result is linked to [`purity`](crate::state::purity). Read more about the method on English
/// Wikipedia: [Rényi entropy](https://en.wikipedia.org/wiki/R%C3%A9nyi_entropy).
///
/// # References
///
/// Method: `docs/methods/entropy.md#renyi_entropy`.
/// Kind: definition.
/// Nielsen and Chuang: see-also, locator missing, not read.
/// Complete.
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
///
/// # Usage
/// Use for the directed relative entropy of `rho` with respect to `sigma`, in bits;
/// use [`von_neumann_entropy`] for the entropy of one state.
/// `d` is in `1..=MAX_DIM`; both inputs have `d * d` finite, row-major Hermitian entries.
/// Supply trace-1 states: traces are not checked. Each spectrum uses its own cutoff
/// `c = 8 d eps max |lambda|`; eigenvalues at most `c` count as zero, below `-c` fail.
/// `work` needs at least `3 * d * d` complex entries and is overwritten.
/// Argument order matters; weight outside the support of `sigma` can make the result infinite.
///
/// # Errors
/// [`Error::InvalidInput`] names `"d"` for an out-of-range dimension; `"rho"` or `"sigma"`
/// for a wrong length, nonfinite entry, non-Hermitian matrix, or eigenvalue below its
/// negative cutoff; `"work"` for a short slice. [`Error::NoValue`] means eigen iteration
/// failed or `rho` has weight above `8 d eps max |lambda_rho|` outside the cutoff
/// support of `sigma` (infinite relative entropy).
///
/// # Examples
/// ```
/// use ricemath_qinfo::relative_entropy;
/// use ricemath_qinfo::Complex;
/// // A pure qubit relative to the maximally mixed qubit.
/// let z = Complex::<f64>::zero();
/// let rho = [Complex::one(), z, z, z];
/// let h = Complex::real(0.5);
/// let sigma = [h, z, z, h];
/// let entropy = relative_entropy(2, &rho, &sigma, &mut [z; 12]).unwrap();
/// assert!((entropy - 1.0).abs() <= 128.0 * f64::EPSILON);
/// ```
///
/// # See also
/// [`von_neumann_entropy`] measures one state; [`trace_distance`](crate::distance::trace_distance)
/// is a symmetric distance between states.
///
/// For a version that is the same in both directions and never infinite, use
/// [`jensen_shannon_divergence`](crate::distance::jensen_shannon_divergence).
/// [`mutual_information`] is a relative entropy too. Read more about the
/// method on English Wikipedia: [quantum relative
/// entropy](https://en.wikipedia.org/wiki/Quantum_relative_entropy).
///
/// # References
///
/// Method: `docs/methods/entropy.md#relative_entropy`.
/// Kind: definition.
/// Nielsen and Chuang: see-also, locator missing, not read.
/// Complete.
///
/// Generic over `Float`: `f32` and `f64` both work; `f32` carries about 1e-7 relative rounding, so prefer `f64` when the result needs more digits.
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
/// `rho` is finite Hermitian of dimension `da * db` (trace unchecked);
/// `work` needs `3 * (da * db)^2` complex entries.
///
/// # Usage
/// Use a bipartite state in the `A tensor B` basis with dimensions `da` and `db`.
/// Supply workspace for three full matrices; the result can be negative for entangled states.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid `da`, `db`, `rho`, then `work`:
/// positive dimensions with product <= [`MAX_DIM`], Hermitian PSD state, sufficient workspace.
/// Negative eigenvalues below cutoff are invalid `rho`; nonconvergence is [`Error::NoValue`].
///
/// # Examples
/// ```
/// use ricemath_qinfo::{Complex, entropy::conditional_entropy};
/// assert!(conditional_entropy(1, 1, &[Complex::<f64>::one()],
///     &mut [Complex::zero(); 3]).unwrap().abs() < 1e-15);
/// ```
///
/// # See also
/// [`mutual_information`].
///
/// It uses [`von_neumann_entropy`] and
/// [`partial_trace`](crate::composite::partial_trace). [`mutual_information`] is
/// the related symmetric number. Read more about the method on English Wikipedia: [conditional
/// quantum entropy](https://en.wikipedia.org/wiki/Conditional_quantum_entropy).
///
/// # References
///
/// Method: `docs/methods/entropy.md#conditional_entropy`.
/// Kind: definition.
/// Nielsen and Chuang: see-also, locator missing, not read.
/// Complete.
///
/// Generic over `Float`: `f32` and `f64` both work; `f32` carries about 1e-7 relative rounding, so prefer `f64` when the result needs more digits.
pub fn conditional_entropy<T: Float>(
    da: usize,
    db: usize,
    rho: &[Complex<T>],
    work: &mut [Complex<T>],
) -> Result<T, Error> {
    let (ab, _, b) = bipartite_entropies(da, db, rho, work)?;
    Ok(ab - b)
}

/// Quantum mutual information `(S(A) + S(B)) - S(AB)`, in bits.
/// Dimensions, cutoff, state and workspace follow [`conditional_entropy`].
///
/// # Usage
/// Measure total correlations between subsystems of a bipartite state.
/// Supply the same state layout and workspace as [`conditional_entropy`].
///
/// # Errors
/// The same input errors and eigen nonconvergence as [`conditional_entropy`].
///
/// # Examples
/// ```
/// use ricemath_qinfo::{Complex, entropy::mutual_information};
/// let m = mutual_information(1, 1, &[Complex::one()], &mut [Complex::zero(); 3]).unwrap();
/// assert!(f64::abs(m) < 1e-15);
/// ```
///
/// # See also
/// [`von_neumann_entropy`].
///
/// It is built from [`von_neumann_entropy`]. Compare with
/// [`conditional_entropy`] and [`negativity`](crate::ppt::negativity). Read
/// more about the method on English Wikipedia: [quantum mutual
/// information](https://en.wikipedia.org/wiki/Quantum_mutual_information).
///
/// # References
///
/// Method: `docs/methods/entropy.md#mutual_information`.
/// Kind: definition.
/// Nielsen and Chuang: see-also, locator missing, not read.
/// Complete.
///
/// Generic over `Float`: `f32` and `f64` both work; `f32` carries about 1e-7 relative rounding, so prefer `f64` when the result needs more digits.
pub fn mutual_information<T: Float>(
    da: usize,
    db: usize,
    rho: &[Complex<T>],
    work: &mut [Complex<T>],
) -> Result<T, Error> {
    let (ab, a, b) = bipartite_entropies(da, db, rho, work)?;
    Ok((a + b) - ab)
}

fn bipartite_entropies<T: Float>(
    da: usize,
    db: usize,
    rho: &[Complex<T>],
    work: &mut [Complex<T>],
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
    crate::composite::partial_trace(da, db, crate::Subsystem::A, copy, marginal)?;
    let a = von_neumann_entropy(da, prefix_mut("work", marginal, da * da)?, scratch)?;
    Ok((ab, a, b))
}

#[rustfmt::skip]
#[path = "generated/entropy.rs"]
mod forms;
pub use forms::*;
