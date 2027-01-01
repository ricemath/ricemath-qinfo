//! The concurrence and the entanglement of formation of a two-qubit state (Wootters).
//!
//! Status: implemented. Row `TWO-QUBIT-CONCURRENCE-AND-EOF` writes this module and its test file
//! `tests/concurrence.rs`, and sets `status: implemented` in `spec/concurrence.yaml`.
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

use crate::complex::Complex;
use crate::eigen::{cutoff, eigen_lower, psd_sqrt};
use crate::error::{
    Error, check_dim, check_hermitian, check_room, check_values, finite_result, invalid,
};
use crate::float::Float;
use crate::matrix::{get, get_real, herm_at, prefix_mut, set};
use crate::types::MAX_DIM;

/// Concurrence of a pure two-qubit ket, `2 |psi00 psi11 - psi01 psi10| / N`.
///
/// `psi` is ordered as `|00>, |01>, |10>, |11>`; its norm need not be one.
///
/// # Usage
/// Use this closed form for a pure two-qubit ket; mixed states use [`concurrence`].
/// # Errors
/// Returns `InvalidInput` named `psi` for a wrong length, nonfinite entries, or zero norm.
/// # Examples
/// ```
/// use ricemath_qinfo::{Complex, concurrence::concurrence_pure};
/// let psi = [Complex::real(0.5_f64), Complex::zero(), Complex::zero(), Complex::real(0.5)];
/// assert!((concurrence_pure(&psi)? - 1.0).abs() < 1e-12);
/// # Ok::<(), ricemath_qinfo::Error>(())
/// ```
/// # See also
/// [`i_concurrence`] supports arbitrary bipartite dimensions.
///
/// Use it when you have a ket. For a mixed state use [`concurrence`]. For
/// larger parts use [`i_concurrence`]. Read more about the method on English
/// Wikipedia: [concurrence](https://en.wikipedia.org/wiki/Concurrence_(quantum_computing)).
///
/// Generic over `Float`: `f32` and `f64` both work; `f32` carries about 1e-7 relative rounding, so prefer `f64` when the result needs more digits.
///
/// # References
///
/// Method: `docs/methods/concurrence.md#concurrence_pure`.
/// Kind: published.
/// Gap: the formula has no named source that was read and no derivation yet; mpmath only checks values.
pub fn concurrence_pure<T: Float>(psi: &[Complex<T>]) -> Result<T, Error> {
    check_values("psi", psi, 4)?;
    let mut norm = T::ZERO;
    for z in psi {
        norm = norm + z.norm_sqr();
    }
    if norm <= T::ZERO {
        return Err(invalid("psi", "norm must be positive"));
    }
    let det = get(psi, 0) * get(psi, 3) - get(psi, 1) * get(psi, 2);
    finite_result("psi", T::TWO * det.abs() / norm)
}

/// I-concurrence of a pure bipartite ket from the sum of squared 2 by 2 minors.
///
/// `psi[i * db + k]` is the row-major ket amplitude; normalization is automatic.
///
/// # Usage
/// Use for pure states of dimensions `da x db`; the result is dimensionless.
/// # Errors
/// Invalid dimensions are named `da` or `db`; invalid or zero-norm `psi` is named `psi`.
/// # Examples
/// ```
/// use ricemath_qinfo::{Complex, concurrence::i_concurrence};
/// let psi = [Complex::real(0.5_f64), Complex::zero(), Complex::zero(), Complex::real(0.5)];
/// assert!((i_concurrence(2, 2, &psi)? - 1.0).abs() < 1e-12);
/// # Ok::<(), ricemath_qinfo::Error>(())
/// ```
/// # See also
/// [`concurrence_pure`] is the specialized two-qubit form.
///
/// For two qubits it matches [`concurrence_pure`]. For mixed states use
/// [`negativity`](crate::ppt::negativity). Read more about the method on English Wikipedia:
/// [I-concurrence](https://en.wikipedia.org/wiki/Concurrence_(quantum_computing)).
///
/// Generic over `Float`: `f32` and `f64` both work; `f32` carries about 1e-7 relative rounding, so prefer `f64` when the result needs more digits.
///
/// # References
///
/// Method: `docs/methods/concurrence.md#i_concurrence`.
/// Kind: published.
/// Gap: the formula has no named source that was read and no derivation yet; mpmath only checks values.
pub fn i_concurrence<T: Float>(da: usize, db: usize, psi: &[Complex<T>]) -> Result<T, Error> {
    check_dim("da", da)?;
    check_dim("db", db)?;
    if da > MAX_DIM / db {
        return Err(invalid("db", "dimension product exceeds MAX_DIM"));
    }
    let n = da * db;
    check_values("psi", psi, n)?;
    let mut norm = T::ZERO;
    for z in psi {
        norm = norm + z.norm_sqr();
    }
    if norm <= T::ZERO {
        return Err(invalid("psi", "norm must be positive"));
    }
    let mut minors = T::ZERO;
    for i in 0..da {
        for j in (i + 1)..da {
            for k in 0..db {
                for l in (k + 1)..db {
                    let m = get(psi, i * db + k) * get(psi, j * db + l)
                        - get(psi, i * db + l) * get(psi, j * db + k);
                    minors = minors + m.norm_sqr();
                }
            }
        }
    }
    finite_result("psi", T::TWO * minors.sqrt() / norm)
}

/// Wootters concurrence `max(0, l1 - l2 - l3 - l4)`, where `l` are the descending
/// square roots of the eigenvalues of `sqrt(rho) rho_tilde sqrt(rho)`.
///
/// `rho` is a row-major Hermitian positive semidefinite two-qubit state with 16 finite
/// entries. Only its lower triangle and real diagonal are used after validation.
/// `work` has at least 64 entries; its contents on return are unspecified.
/// Eigenvalues at most the cutoff in the module method count as zero.
///
/// # Usage
///
/// Use it to quantify the entanglement of two qubits, pure or mixed. For other dimensions use
/// [`negativity`](crate::ppt::negativity); for a value in bits use [`entanglement_of_formation`].
/// `rho` is a `4 x 4` state in the basis `|00>, |01>, |10>, |11>`; the result is
/// dimensionless, in `[0, 1]` for a state of trace 1.
/// Common mistakes: passing a ket instead of its density matrix; the trace is not checked.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"rho"` for a wrong length, nonfinite entry, non-Hermitian
/// matrix, or eigenvalue below the negative cutoff; `"work"` for fewer than 64 entries.
/// [`Error::NoValue`] if an eigen decomposition does not converge.
///
/// # Examples
///
/// ```
/// use ricemath_qinfo::{Complex, concurrence};
/// // The Bell state (|00> + |11>) / sqrt(2) is maximally entangled.
/// let mut rho = [Complex::zero(); 16];
/// for i in [0, 3, 12, 15] {
///     rho[i] = Complex::real(0.5_f64);
/// }
/// let c = concurrence(&rho, &mut [Complex::zero(); 64])?;
/// assert!((c - 1.0).abs() < 1e-12);
/// # Ok::<(), ricemath_qinfo::Error>(())
/// ```
///
/// # See also
///
/// - [`entanglement_of_formation`]: the same entanglement, in bits.
/// - [`negativity`](crate::ppt::negativity): from the partial transpose, any bipartite dimensions.
/// - [`log_negativity`](crate::ppt::log_negativity): the logarithmic form of the negativity.
///
/// [`entanglement_of_formation`] turns this number into bits. For
/// a pure state [`concurrence_pure`] is faster, and for larger parts use
/// [`negativity`](crate::ppt::negativity). Read more about the method on English Wikipedia:
/// [concurrence](https://en.wikipedia.org/wiki/Concurrence_(quantum_computing)).
///
/// Generic over `Float`: `f32` and `f64` both work; `f32` carries about 1e-7 relative rounding, so prefer `f64` when the result needs more digits.
///
/// # References
///
/// Method: `docs/methods/concurrence.md#concurrence`.
/// Kind: published.
/// Wootters (1998): formula, locator missing, not read.
/// Gap: Wootters (1998) not read (read none).
pub fn concurrence<T: Float>(rho: &[Complex<T>], work: &mut [Complex<T>]) -> Result<T, Error> {
    check_hermitian("rho", 4, rho)?;
    check_room("work", work.len(), 64)?;
    let work = prefix_mut("work", work, 64)?;
    let (s, rest) = work.split_at_mut(16);
    psd_sqrt(4, rho, s, prefix_mut("work", rest, 32)?).map_err(|e| match e {
        Error::InvalidInput { name: "a", reason } => Error::InvalidInput {
            name: "rho",
            reason,
        },
        other => other,
    })?;
    let (product, rest) = rest.split_at_mut(16);
    let (m, scratch) = rest.split_at_mut(16);
    for i in 0..4 {
        for j in 0..4 {
            let mut sum = Complex::zero();
            for k in 0..4 {
                sum = sum + get(s, i * 4 + k) * spin_flip(rho, k, j);
            }
            set(product, i * 4 + j, sum);
        }
    }
    for i in 0..4 {
        for j in 0..4 {
            let mut sum = Complex::zero();
            for k in 0..4 {
                sum = sum + get(product, i * 4 + k) * get(s, k * 4 + j);
            }
            set(m, i * 4 + j, sum);
        }
    }
    let mut values = [T::ZERO; 4];
    eigen_lower(4, m, &mut values, None, scratch)?;
    let top = values.iter().fold(T::ZERO, |m, v| m.max(v.abs()));
    let c = cutoff(4, top);
    for v in &mut values {
        *v = if *v > c { v.sqrt() } else { T::ZERO };
    }
    // eigen_lower sorts ascending; taking square roots and applying the cutoff preserves it.
    Ok(
        (((get_real(&values, 3) - get_real(&values, 2)) - get_real(&values, 1))
            - get_real(&values, 0))
        .max(T::ZERO),
    )
}

/// Entry of `(Y x Y) conj(rho) (Y x Y)` from the Hermitian view of rho.
fn spin_flip<T: Float>(rho: &[Complex<T>], i: usize, j: usize) -> Complex<T> {
    let si = if i == 0 || i == 3 { -T::ONE } else { T::ONE };
    let sj = if j == 0 || j == 3 { -T::ONE } else { T::ONE };
    herm_at(rho, 4, 3 - i, 3 - j).conj().scale(si * sj)
}

/// Entanglement of formation in bits, `h((1 + sqrt((1-C)(1+C))) / 2)`,
/// where `C` is [`concurrence`] and `h` is binary entropy.
///
/// Input rules and workspace requirements are those of [`concurrence`]. The small
/// entropy probability is computed as `C*C / (2*(1+r))` to avoid cancellation.
/// Zero probability terms contribute zero.
///
/// # Usage
///
/// Use it for the entanglement of two qubits in bits (ebits); for the Wootters number itself
/// use [`concurrence`]. `rho` is a `4 x 4` state in the basis `|00>, |01>, |10>, |11>`;
/// `work` has at least 64 entries. The result is in `[0, 1]` for a state of trace 1.
/// Common mistakes: it is not the von Neumann entropy of `rho` itself; the trace of `rho` is
/// not checked.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"rho"` for a wrong length, nonfinite entry, non-Hermitian
/// matrix, or eigenvalue below the negative cutoff; `"work"` for fewer than 64 entries.
/// [`Error::NoValue`] if an eigen decomposition does not converge.
///
/// # Examples
///
/// ```
/// use ricemath_qinfo::{Complex, entanglement_of_formation};
/// // A Bell state holds one ebit.
/// let mut rho = [Complex::zero(); 16];
/// for i in [0, 3, 12, 15] {
///     rho[i] = Complex::real(0.5_f64);
/// }
/// let e = entanglement_of_formation(&rho, &mut [Complex::zero(); 64])?;
/// assert!((e - 1.0).abs() < 1e-12);
/// # Ok::<(), ricemath_qinfo::Error>(())
/// ```
///
/// # See also
///
/// - [`concurrence`]: the quantity this is computed from.
/// - [`von_neumann_entropy`](crate::entropy::von_neumann_entropy): of a reduced state of a pure state.
/// - [`log_negativity`](crate::ppt::log_negativity): another measure, any bipartite dimensions.
///
/// It calls [`concurrence`] first, so both have the same limits. For parts
/// larger than a qubit use [`log_negativity`](crate::ppt::log_negativity). Read more about the method on
/// English Wikipedia: [entanglement of
/// formation](https://en.wikipedia.org/wiki/Concurrence_(quantum_computing)).
///
/// Generic over `Float`: `f32` and `f64` both work; `f32` carries about 1e-7 relative rounding, so prefer `f64` when the result needs more digits.
///
/// # References
///
/// Method: `docs/methods/concurrence.md#entanglement_of_formation`.
/// Kind: published.
/// Wootters (1998): formula, locator missing, not read.
/// Gap: Wootters (1998) not read (read none).
pub fn entanglement_of_formation<T: Float>(
    rho: &[Complex<T>],
    work: &mut [Complex<T>],
) -> Result<T, Error> {
    let c = concurrence(rho, work)?;
    if c <= T::ZERO {
        return Ok(T::ZERO);
    }
    let r = ((T::ONE - c) * (T::ONE + c)).sqrt();
    let x = (T::ONE + r) * T::HALF;
    let y = (c * c) / ((T::ONE + r) * T::TWO);
    let mut e = T::ZERO;
    if x > T::ZERO {
        e = e - x * x.log2();
    }
    if y > T::ZERO {
        e = e - y * y.log2();
    }
    Ok(e)
}
