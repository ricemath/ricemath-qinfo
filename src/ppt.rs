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
/// `|i>|k>` has index `i * db + k`. On [`Subsystem::A`],
/// `out[(i db + k), (j db + l)] = rho[(j db + k), (i db + l)]`. On [`Subsystem::B`],
/// `out[(i db + k), (j db + l)] = rho[(i db + l), (j db + k)]`. `rho` need not be Hermitian.
/// `da` and `db` are in `1..=MAX_DIM` with `da * db <= MAX_DIM`. `rho` has `n * n` finite
/// entries and `out` has at least that many.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"da"` when `da` is outside `1..=MAX_DIM`; `"db"` when `db` is
/// outside `1..=MAX_DIM` or `da * db > MAX_DIM`; `"rho"` when the length is not `n * n` or an
/// entry is not finite; `"out"` when `out` is shorter than `n * n`.
///
/// # Example
///
/// The partial transpose on B of the Bell state is exact. Index 6 holds `1/2`.
///
/// ```
/// use ricemath_qinfo::{Complex, Subsystem};
/// let z = Complex::<f64>::zero();
/// let h = Complex::new(0.5_f64, 0.0);
/// let rho = [h, z, z, h, z, z, z, z, z, z, z, z, h, z, z, h];
/// let mut out = [z; 16];
/// ricemath_qinfo::ppt::partial_transpose(2, 2, Subsystem::B, &rho, &mut out).unwrap();
/// assert_eq!(out[6].re.to_bits(), h.re.to_bits());
/// ```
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
/// The transpose is of the Hermitian matrix of the lower triangle of `rho`. `work` has at
/// least `2 n * n` entries (`n = da * db`); its content on return is not specified. The Bell
/// state has negativity `1/2`. A product state has negativity `0`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"da"` and `"db"` as for [`partial_transpose`]; `"rho"` when the
/// length is not `n * n`, an entry is not finite, or the matrix is not Hermitian; `"work"`
/// when `work` is shorter than `2 n * n`.
///
/// # Example
///
/// The negativity of the Bell state is `1/2` within `64 eps`.
///
/// ```
/// use ricemath_qinfo::Complex;
/// let z = Complex::<f64>::zero();
/// let h = Complex::new(0.5_f64, 0.0);
/// let rho = [h, z, z, h, z, z, z, z, z, z, z, z, h, z, z, h];
/// let mut work = [z; 32];
/// let n = ricemath_qinfo::ppt::negativity(2, 2, &rho, &mut work).unwrap();
/// assert!((n - 0.5).abs() <= 64.0 * f64::EPSILON);
/// ```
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
/// `lambda` are the eigenvalues of the partial transpose on B, summed ascending. For a state
/// of trace 1 this is `log2(2 N + 1)`, with `N` the [`negativity`]. `work` is as for
/// [`negativity`].
///
/// # Errors
///
/// As [`negativity`]. [`Error::NoValue`] when the sum of `|lambda|` is 0.
///
/// # Example
///
/// The logarithmic negativity of the Bell state is `1` within `64 eps`.
///
/// ```
/// use ricemath_qinfo::Complex;
/// let z = Complex::<f64>::zero();
/// let h = Complex::new(0.5_f64, 0.0);
/// let rho = [h, z, z, h, z, z, z, z, z, z, z, z, h, z, z, h];
/// let mut work = [z; 32];
/// let e = ricemath_qinfo::ppt::log_negativity(2, 2, &rho, &mut work).unwrap();
/// assert!((e - 1.0).abs() <= 64.0 * f64::EPSILON);
/// ```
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
