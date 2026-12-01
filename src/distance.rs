//! The fidelity, the trace distance and the Bures distance of two states.
//!
//! Status: implemented. Row `FIDELITY-TRACE-AND-BURES-DISTANCE` writes this module and its test
//! file `tests/distance.rs`, and sets `status: implemented` in `spec/distance.yaml`.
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

use crate::complex::Complex;
use crate::eigen::{cutoff, eigen_lower, psd_sqrt};
use crate::error::{Error, check_dim, check_hermitian, check_room, invalid};
use crate::float::Float;
use crate::matrix::{get, get_real, herm_at, set};
use crate::types::MAX_DIM;

/// Uhlmann fidelity `(Tr sqrt(sqrt(rho) sigma sqrt(rho)))^2`.
///
/// `rho` and `sigma` are row-major `d x d` matrices. For two states the value is in `[0, 1]`.
/// For a positive semidefinite `rho` it is `(Tr rho)^2` when `sigma = rho`. `work` holds at
/// least `4 d * d` entries; its content on return is not specified.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"d"` when `d` is outside `1..=MAX_DIM`; `"rho"` or `"sigma"` for a
/// length other than `d * d`, a non-finite entry, a matrix that is not Hermitian, or a
/// negative eigenvalue below the cutoff; `"work"` when the slice is shorter than `4 d * d`.
/// [`Error::NoValue`] when the eigen iteration does not converge.
///
/// # Example
///
/// ```
/// use ricemath_qinfo::Complex;
/// // Orthogonal pure states `|0><0|` and `|1><1|`: the fidelity is 0.
/// let rho = [
///     Complex::new(1.0_f64, 0.0), Complex::zero(),
///     Complex::zero(), Complex::zero(),
/// ];
/// let sigma = [
///     Complex::zero(), Complex::zero(),
///     Complex::zero(), Complex::new(1.0, 0.0),
/// ];
/// let mut work = [Complex::zero(); 16];
/// let f = ricemath_qinfo::distance::fidelity(2, &rho, &sigma, &mut work).unwrap();
/// assert!(f.abs() < 1e-15);
/// ```
pub fn fidelity<T: Float>(
    d: usize,
    rho: &[Complex<T>],
    sigma: &[Complex<T>],
    work: &mut [Complex<T>],
) -> Result<T, Error> {
    prepare(d, rho, sigma, work, 4)?;
    let sum_sqrt = fidelity_sum(d, rho, sigma, work)?;
    Ok(sum_sqrt * sum_sqrt)
}

/// Trace distance `(1/2) Tr|rho - sigma|`.
///
/// `rho` and `sigma` are row-major Hermitian `d x d` matrices. The value is 0 when the two
/// matrices are equal, and 1 for orthogonal pure states. `work` holds at least `2 d * d`
/// entries; its content on return is not specified.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"d"` when `d` is outside `1..=MAX_DIM`; `"rho"` or `"sigma"` for a
/// length other than `d * d`, a non-finite entry, or a matrix that is not Hermitian; `"work"`
/// when the slice is shorter than `2 d * d`. [`Error::NoValue`] when the eigen iteration does
/// not converge.
///
/// # Example
///
/// ```
/// use ricemath_qinfo::Complex;
/// // Orthogonal pure states: the trace distance is 1.
/// let rho = [
///     Complex::new(1.0_f64, 0.0), Complex::zero(),
///     Complex::zero(), Complex::zero(),
/// ];
/// let sigma = [
///     Complex::zero(), Complex::zero(),
///     Complex::zero(), Complex::new(1.0, 0.0),
/// ];
/// let mut work = [Complex::zero(); 8];
/// let t = ricemath_qinfo::distance::trace_distance(2, &rho, &sigma, &mut work).unwrap();
/// assert!((t - 1.0).abs() < 1e-15);
/// ```
pub fn trace_distance<T: Float>(
    d: usize,
    rho: &[Complex<T>],
    sigma: &[Complex<T>],
    work: &mut [Complex<T>],
) -> Result<T, Error> {
    prepare(d, rho, sigma, work, 2)?;
    let dd = d * d;
    let (diff, copy) = work.split_at_mut(dd);
    for i in 0..d {
        for j in 0..d {
            set(
                diff,
                i * d + j,
                herm_at(rho, d, i, j) - herm_at(sigma, d, i, j),
            );
        }
    }
    let mut values = [T::ZERO; MAX_DIM];
    eigen_lower(d, diff, &mut values, None, copy)?;
    let mut sum = T::ZERO;
    for k in 0..d {
        sum = sum + get_real(&values, k).abs();
    }
    Ok(sum * T::HALF)
}

/// Bures distance `sqrt(Tr rho + Tr sigma - 2 sqrt(F))`, with `F` the Uhlmann fidelity.
///
/// `rho` and `sigma` are row-major `d x d` matrices. A negative argument of the square root,
/// from rounding when the states are almost equal, is replaced by 0. `work` holds at least
/// `4 d * d` entries; its content on return is not specified.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"d"` when `d` is outside `1..=MAX_DIM`; `"rho"` or `"sigma"` for a
/// length other than `d * d`, a non-finite entry, a matrix that is not Hermitian, or a
/// negative eigenvalue below the cutoff; `"work"` when the slice is shorter than `4 d * d`.
/// [`Error::NoValue`] when the eigen iteration does not converge.
///
/// # Example
///
/// ```
/// use ricemath_qinfo::Complex;
/// // Orthogonal pure states: the Bures distance is `sqrt(2)`, within `1e-15`.
/// let rho = [
///     Complex::new(1.0_f64, 0.0), Complex::zero(),
///     Complex::zero(), Complex::zero(),
/// ];
/// let sigma = [
///     Complex::zero(), Complex::zero(),
///     Complex::zero(), Complex::new(1.0, 0.0),
/// ];
/// let mut work = [Complex::zero(); 16];
/// let b = ricemath_qinfo::distance::bures_distance(2, &rho, &sigma, &mut work).unwrap();
/// assert!((b - 2.0_f64.sqrt()).abs() < 1e-15);
/// ```
pub fn bures_distance<T: Float>(
    d: usize,
    rho: &[Complex<T>],
    sigma: &[Complex<T>],
    work: &mut [Complex<T>],
) -> Result<T, Error> {
    prepare(d, rho, sigma, work, 4)?;
    let sum_sqrt = fidelity_sum(d, rho, sigma, work)?;
    let mut tr = T::ZERO;
    for i in 0..d {
        tr = tr + get(rho, i * d + i).re + get(sigma, i * d + i).re;
    }
    let gap = tr - (sum_sqrt + sum_sqrt);
    Ok(gap.max(T::ZERO).sqrt())
}

/// Checks `d`, `rho`, `sigma` and `work` (at least `blocks * d * d` entries), in that order.
fn prepare<T: Float>(
    d: usize,
    rho: &[Complex<T>],
    sigma: &[Complex<T>],
    work: &[Complex<T>],
    blocks: usize,
) -> Result<(), Error> {
    check_dim("d", d)?;
    check_hermitian("rho", d, rho)?;
    check_hermitian("sigma", d, sigma)?;
    check_room("work", work.len(), blocks * d * d)?;
    Ok(())
}

/// `sF = sum sqrt(mu)` for the eigenvalues `mu` of `sqrt(rho) sigma sqrt(rho)`.
fn fidelity_sum<T: Float>(
    d: usize,
    rho: &[Complex<T>],
    sigma: &[Complex<T>],
    work: &mut [Complex<T>],
) -> Result<T, Error> {
    sqrt_rho(d, rho, work)?;
    form_sandwich(d, sigma, work);
    let mut values = [T::ZERO; MAX_DIM];
    eigenvalues_of_m(d, work, &mut values)?;
    sum_sqrts(d, &values)
}

/// The square root renames a negative eigenvalue of `rho` from `"a"` to `"rho"`.
fn rho_for_a(err: Error) -> Error {
    match err {
        Error::InvalidInput { name: "a", reason } => invalid("rho", reason),
        other => other,
    }
}

/// `S = sqrt(rho)` in `work[..d * d]`; the next `2 d * d` entries are scratch.
fn sqrt_rho<T: Float>(d: usize, rho: &[Complex<T>], work: &mut [Complex<T>]) -> Result<(), Error> {
    let dd = d * d;
    let (sqrt_out, rest) = work.split_at_mut(dd);
    let (sqrt_work, _) = rest.split_at_mut(2 * dd);
    psd_sqrt(d, rho, sqrt_out, sqrt_work).map_err(rho_for_a)
}

/// `T1 = S sigma_h` in `work[d * d..2 d * d]`, then `M = T1 S` in `work[2 d * d..3 d * d]`.
fn form_sandwich<T: Float>(d: usize, sigma: &[Complex<T>], work: &mut [Complex<T>]) {
    let dd = d * d;
    let (left, right) = work.split_at_mut(2 * dd);
    let (sqrt_s, t1) = left.split_at_mut(dd);
    mul_herm(d, sqrt_s, sigma, t1);
    let (middle, _) = right.split_at_mut(dd);
    mul(d, t1, sqrt_s, middle);
}

/// Eigenvalues of `M` (`work[2 d * d..3 d * d]`), using the last `d * d` entries as the copy.
fn eigenvalues_of_m<T: Float>(
    d: usize,
    work: &mut [Complex<T>],
    values: &mut [T],
) -> Result<(), Error> {
    let dd = d * d;
    let (_, right) = work.split_at_mut(2 * dd);
    let (middle, copy) = right.split_at_mut(dd);
    eigen_lower(d, middle, values, None, copy)
}

/// Sum of `sqrt(mu)` over `mu > c`; `mu < -c` is a negative eigenvalue of `sigma`.
fn sum_sqrts<T: Float>(d: usize, values: &[T]) -> Result<T, Error> {
    let mut top = T::ZERO;
    for k in 0..d {
        top = top.max(get_real(values, k).abs());
    }
    let c = cutoff(d, top);
    let mut sum = T::ZERO;
    for k in 0..d {
        let mu = get_real(values, k);
        if mu < -c {
            return Err(invalid("sigma", "has a negative eigenvalue"));
        }
        if mu > c {
            sum = sum + mu.sqrt();
        }
    }
    Ok(sum)
}

/// `(XY)_ij = sum_k X_ik Y_kj` with `k` ascending.
fn mul<T: Float>(d: usize, x: &[Complex<T>], y: &[Complex<T>], out: &mut [Complex<T>]) {
    for i in 0..d {
        for j in 0..d {
            let mut s = Complex::zero();
            for k in 0..d {
                s = s + get(x, i * d + k) * get(y, k * d + j);
            }
            set(out, i * d + j, s);
        }
    }
}

/// `(X H)_ij` with `H` the Hermitian view of `herm` (`herm_at`), `k` ascending.
fn mul_herm<T: Float>(d: usize, x: &[Complex<T>], herm: &[Complex<T>], out: &mut [Complex<T>]) {
    for i in 0..d {
        for j in 0..d {
            let mut s = Complex::zero();
            for k in 0..d {
                s = s + get(x, i * d + k) * herm_at(herm, d, k, j);
            }
            set(out, i * d + j, s);
        }
    }
}
