//! The partial transpose of a bipartite matrix, and the negativity and the logarithmic
//! negativity of a bipartite state.
//!
//! Status: implemented (spec `spec/ppt.yaml`, row `PARTIAL-TRANSPOSE-AND-NEGATIVITY`).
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

use crate::complex::Complex;
use crate::eigen::eigen_lower;
use crate::error::{Error, check_dim, check_hermitian, check_room, check_values, invalid};
use crate::float::Float;
use crate::matrix::{get, herm_at, prefix_mut, set};
use crate::types::{MAX_DIM, Subsystem};

fn dims(da: usize, db: usize) -> Result<usize, Error> {
    check_dim("da", da)?;
    check_dim("db", db)?;
    match da.checked_mul(db) {
        Some(n) if n <= MAX_DIM => Ok(n),
        _ => Err(invalid("db", "da * db must be at most MAX_DIM")),
    }
}

fn scatter<T: Float>(
    da: usize,
    db: usize,
    n: usize,
    out: &mut [Complex<T>],
    mut at: impl FnMut(usize, usize, usize, usize) -> Complex<T>,
) {
    for i in 0..da {
        for k in 0..db {
            let row = i * db + k;
            for j in 0..da {
                for l in 0..db {
                    set(out, row * n + (j * db + l), at(i, k, j, l));
                }
            }
        }
    }
}

/// Eigenvalues (ascending) of the partial transpose on B. `values` is a `[T; MAX_DIM]`.
fn pt_b_values<T: Float>(
    da: usize,
    db: usize,
    rho: &[Complex<T>],
    work: &mut [Complex<T>],
    values: &mut [T],
) -> Result<usize, Error> {
    let n = dims(da, db)?;
    check_hermitian("rho", n, rho)?;
    check_room("work", work.len(), n * n * 2)?;
    let values = prefix_mut("n", values, n)?;
    let (pt, eigen_work) = work.split_at_mut(n * n);
    // Hermitian view, so the partial transpose is that of an exactly Hermitian matrix.
    scatter(da, db, n, pt, |i, k, j, l| {
        herm_at(rho, n, i * db + l, j * db + k)
    });
    eigen_lower(n, pt, values, None, eigen_work)?;
    Ok(n)
}

/// The partial transpose of the bipartite matrix `rho` (`n = da * db`) on `which`, into `out`.
///
/// # Usage
/// Use to inspect the partial transpose itself; use [`negativity`] for its negative spectrum.
/// `da` and `db` are positive subsystem dimensions with `n = da * db <= MAX_DIM`.
/// `rho` has exactly `n * n` finite, dimensionless entries in row-major order; it need not
/// be Hermitian. `out` needs at least `n * n` complex entries.
/// The basis index is `i * db + k`, with A most significant. Choose `which` explicitly:
/// transposing one subsystem differs from transposing the whole matrix.
///
/// # Errors
/// [`Error::InvalidInput`] `"da"` when `da` is outside `1..=MAX_DIM`; `"db"` when `db` is
/// outside `1..=MAX_DIM` or `da * db > MAX_DIM`; `"rho"` when the length is not `n * n` or an
/// entry is not finite; `"out"` when `out` is shorter than `n * n`.
///
/// # Examples
///
/// The partial transpose on B of the Bell state is exact. Index 6 holds `1/2`.
///
/// ```
/// use ricemath_qinfo::partial_transpose;
/// use ricemath_qinfo::{Complex, Subsystem};
/// let z = Complex::<f64>::zero();
/// let h = Complex::new(0.5_f64, 0.0);
/// let rho = [h, z, z, h, z, z, z, z, z, z, z, z, h, z, z, h];
/// let mut out = [z; 16];
/// partial_transpose(2, 2, Subsystem::B, &rho, &mut out).unwrap();
/// assert_eq!(out[6].re.to_bits(), h.re.to_bits());
/// ```
///
/// # See also
/// [`negativity`] sums negative eigenvalues; [`log_negativity`] gives the logarithmic measure;
/// [`partial_trace`](crate::partial_trace) removes a subsystem.
pub fn partial_transpose<T: Float>(
    da: usize,
    db: usize,
    which: Subsystem,
    rho: &[Complex<T>],
    out: &mut [Complex<T>],
) -> Result<(), Error> {
    let n = dims(da, db)?;
    check_values("rho", rho, n * n)?;
    check_room("out", out.len(), n * n)?;
    scatter(da, db, n, out, |i, k, j, l| {
        get(
            rho,
            match which {
                Subsystem::A => (j * db + k) * n + (i * db + l),
                Subsystem::B => (i * db + l) * n + (j * db + k),
            },
        )
    });
    Ok(())
}

/// The negativity of the bipartite Hermitian matrix `rho`: `0` minus the sum of the negative
/// eigenvalues of its partial transpose on B (ascending, no cutoff).
///
/// # Usage
/// Use to measure bipartite entanglement; use [`log_negativity`] for a logarithmic measure
/// in bits, or [`partial_transpose`] to inspect the matrix.
/// `da` and `db` are positive with `n = da * db <= MAX_DIM`; `rho` has `n * n` finite,
/// dimensionless, row-major Hermitian entries. `work` needs at least `2 * n * n` complex
/// entries and is overwritten. The basis index is `i * db + k`, with A most significant.
/// Supply a trace-1 positive semidefinite state for the entanglement interpretation:
/// trace and positivity are not checked. Negative eigenvalues are summed without a cutoff.
///
/// # Errors
/// [`Error::InvalidInput`] names `"da"` or `"db"` for nonpositive dimensions or a product
/// above `MAX_DIM` (reported as `"db"`); `"rho"` for a wrong length, nonfinite entry,
/// or non-Hermitian matrix; `"work"` for fewer than `2 * n * n` entries.
/// [`Error::NoValue`] means the eigen iteration did not converge.
///
/// # Examples
///
/// The negativity of the Bell state is `1/2` within `32 eps`.
///
/// ```
/// use ricemath_qinfo::negativity;
/// use ricemath_qinfo::Complex;
/// let z = Complex::<f64>::zero();
/// let h = Complex::new(0.5_f64, 0.0);
/// let rho = [h, z, z, h, z, z, z, z, z, z, z, z, h, z, z, h];
/// let mut work = [z; 32];
/// let n = negativity(2, 2, &rho, &mut work).unwrap();
/// assert!((n - 0.5).abs() <= 32.0 * f64::EPSILON);
/// ```
///
/// # See also
/// [`partial_transpose`] returns the matrix; [`log_negativity`] gives the logarithmic measure.
pub fn negativity<T: Float>(
    da: usize,
    db: usize,
    rho: &[Complex<T>],
    work: &mut [Complex<T>],
) -> Result<T, Error> {
    let mut buf = [T::ZERO; MAX_DIM];
    let n = pt_b_values(da, db, rho, work, &mut buf)?;
    let mut sum = T::ZERO;
    for lambda in buf.iter().take(n) {
        if *lambda < T::ZERO {
            sum = sum + *lambda;
        }
    }
    Ok(T::ZERO - sum)
}

/// The logarithmic negativity `log2(sum |lambda|)` of the bipartite Hermitian matrix `rho`.
///
/// # Usage
/// Use for logarithmic negativity in bits; use [`negativity`] for the unlogged measure.
/// `da` and `db` are positive with `n = da * db <= MAX_DIM`; `rho` has `n * n` finite,
/// dimensionless, row-major Hermitian entries. `work` needs at least `2 * n * n` complex
/// entries and is overwritten. The basis index is `i * db + k`, with A most significant.
/// Trace and positivity are not checked. For trace-1 states this is `log2(2 N + 1)`;
/// do not use that identity for unnormalized matrices. The zero matrix has no finite result.
///
/// # Errors
/// [`Error::InvalidInput`] names `"da"` or `"db"` for nonpositive dimensions or a product
/// above `MAX_DIM` (reported as `"db"`); `"rho"` for a wrong length, nonfinite entry,
/// or non-Hermitian matrix; `"work"` for fewer than `2 * n * n` entries.
/// [`Error::NoValue`] means eigen iteration did not converge or the trace norm is zero.
///
/// # Examples
///
/// The logarithmic negativity of the Bell state is `1` within `32 eps`.
///
/// ```
/// use ricemath_qinfo::log_negativity;
/// use ricemath_qinfo::Complex;
/// let z = Complex::<f64>::zero();
/// let h = Complex::new(0.5_f64, 0.0);
/// let rho = [h, z, z, h, z, z, z, z, z, z, z, z, h, z, z, h];
/// let mut work = [z; 32];
/// let e = log_negativity(2, 2, &rho, &mut work).unwrap();
/// assert!((e - 1.0).abs() <= 32.0 * f64::EPSILON);
/// ```
///
/// # See also
/// [`negativity`] gives the unlogged measure; [`partial_transpose`] returns the matrix.
pub fn log_negativity<T: Float>(
    da: usize,
    db: usize,
    rho: &[Complex<T>],
    work: &mut [Complex<T>],
) -> Result<T, Error> {
    let mut buf = [T::ZERO; MAX_DIM];
    let n = pt_b_values(da, db, rho, work, &mut buf)?;
    let mut sum = T::ZERO;
    for lambda in buf.iter().take(n) {
        sum = sum + lambda.abs();
    }
    if sum <= T::ZERO {
        Err(Error::NoValue {
            reason: "the trace norm is 0",
        })
    } else {
        Ok(sum.log2())
    }
}
