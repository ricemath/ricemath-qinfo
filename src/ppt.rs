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

/// `n = da * db` when both dimensions are in `1..=MAX_DIM` and `n` is at most `MAX_DIM`.
fn dims(da: usize, db: usize) -> Result<usize, Error> {
    check_dim("da", da)?;
    check_dim("db", db)?;
    match da.checked_mul(db) {
        Some(n) if n <= MAX_DIM => Ok(n),
        _ => Err(invalid("db", "da * db must be at most MAX_DIM")),
    }
}

/// Source row and column `(i db + k, j db + l)` of the partial transpose on `which`.
fn source_at(
    which: Subsystem,
    db: usize,
    i: usize,
    k: usize,
    j: usize,
    l: usize,
) -> (usize, usize) {
    match which {
        Subsystem::A => (j * db + k, i * db + l),
        Subsystem::B => (i * db + l, j * db + k),
    }
}

/// Writes the partial transpose of `rho` into `out` (every entry, not only the triangle).
fn write_entries<T: Float>(
    da: usize,
    db: usize,
    n: usize,
    which: Subsystem,
    rho: &[Complex<T>],
    out: &mut [Complex<T>],
) {
    for i in 0..da {
        for k in 0..db {
            for j in 0..da {
                for l in 0..db {
                    let (row, col) = source_at(which, db, i, k, j, l);
                    set(
                        out,
                        (i * db + k) * n + (j * db + l),
                        get(rho, row * n + col),
                    );
                }
            }
        }
    }
}

/// Writes the transpose on B of the Hermitian matrix of the lower triangle of `rho`.
fn write_herm_pt_b<T: Float>(
    da: usize,
    db: usize,
    n: usize,
    rho: &[Complex<T>],
    out: &mut [Complex<T>],
) {
    for i in 0..da {
        for k in 0..db {
            for j in 0..da {
                for l in 0..db {
                    // herm_at, so the partial transpose is that of an exactly Hermitian matrix.
                    let v = herm_at(rho, n, i * db + l, j * db + k);
                    set(out, (i * db + k) * n + (j * db + l), v);
                }
            }
        }
    }
}

/// Eigenvalues (ascending) of the partial transpose on B. `values` is a `[T; MAX_DIM]`.
fn eigenvalues_of_pt_b<T: Float>(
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
    write_herm_pt_b(da, db, n, rho, pt);
    // The partial transpose of a Hermitian matrix is Hermitian, so only its lower triangle is read.
    eigen_lower(n, pt, values, None, eigen_work)?;
    Ok(n)
}

/// `0 - sum` of the negative eigenvalues, ascending, with no cutoff.
fn negative_mass<T: Float>(values: &[T], n: usize) -> T {
    let mut sum = T::ZERO;
    for lambda in values.iter().take(n) {
        if *lambda < T::ZERO {
            sum = sum + *lambda;
        }
    }
    T::ZERO - sum
}

/// Sum of `|lambda|`, ascending.
fn absolute_mass<T: Float>(values: &[T], n: usize) -> T {
    let mut sum = T::ZERO;
    for lambda in values.iter().take(n) {
        sum = sum + lambda.abs();
    }
    sum
}

/// The partial transpose of the bipartite matrix `rho` (`n = da * db`) on subsystem `which`,
/// written into `out[..n * n]`.
///
/// The basis state `|i>|k>` has the index `i * db + k`.
///
/// - [`Subsystem::A`]: `out[(i db + k), (j db + l)] = rho[(j db + k), (i db + l)]`
/// - [`Subsystem::B`]: `out[(i db + k), (j db + l)] = rho[(i db + l), (j db + k)]`
///
/// `rho` need not be Hermitian. `da` and `db` are at least 1, and `da * db` is at most
/// `MAX_DIM`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"da"` when `da` is outside `1..=MAX_DIM`; `"db"` when `db` is
/// outside `1..=MAX_DIM` or `da * db` is above `MAX_DIM`; `"rho"` when `rho` does not have
/// `n * n` finite entries; `"out"` when `out` is shorter than `n * n`.
///
/// # Example
///
/// The partial transpose on B of the Bell state has `1/2` at index 6. The copy is exact.
///
/// ```
/// use ricemath_qinfo::{Complex, Subsystem};
/// let z = Complex::zero();
/// let h = Complex::new(0.5_f64, 0.0);
/// let rho = [h, z, z, h, z, z, z, z, z, z, z, z, h, z, z, h];
/// let mut out = [Complex::zero(); 16];
/// ricemath_qinfo::ppt::partial_transpose(2, 2, Subsystem::B, &rho, &mut out).unwrap();
/// assert_eq!(out[6].re.to_bits(), 0.5_f64.to_bits());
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
    write_entries(da, db, n, which, rho, out);
    Ok(())
}

/// The negativity of the bipartite Hermitian matrix `rho`: `0` minus the sum of the negative
/// eigenvalues of its partial transpose on B (ascending, no cutoff).
///
/// The partial transpose is that of the Hermitian matrix of the lower triangle of `rho`.
/// `work` holds at least `2 n * n` entries (`n = da * db`); its content on return is not
/// specified. For a state, `N = 0` when the state is positive under partial transposition.
/// The negativity of the Bell state is `1/2`, and of a product state is `0`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"da"` when `da` is outside `1..=MAX_DIM`; `"db"` when `db` is
/// outside `1..=MAX_DIM` or `da * db` is above `MAX_DIM`; `"rho"` when `rho` does not have
/// `n * n` finite entries or is not Hermitian; `"work"` when `work` is shorter than `2 n * n`.
///
/// # Example
///
/// The negativity of the Bell state is `1/2` within `64 eps`.
///
/// ```
/// use ricemath_qinfo::Complex;
/// let z = Complex::zero();
/// let h = Complex::new(0.5_f64, 0.0);
/// let rho = [h, z, z, h, z, z, z, z, z, z, z, z, h, z, z, h];
/// let mut work = [Complex::zero(); 32];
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
    let n = eigenvalues_of_pt_b(da, db, rho, work, &mut buf)?;
    Ok(negative_mass(&buf, n))
}

/// The logarithmic negativity `log2(sum |lambda|)` of the bipartite Hermitian matrix `rho`,
/// with `lambda` the eigenvalues of its partial transpose on B (ascending).
///
/// The partial transpose and `work` are as for [`negativity`]. For a state of trace 1 this is
/// `log2(2 N + 1)`. A trace norm of 0 (the sum of `|lambda|` is 0) has no logarithm.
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
/// let z = Complex::zero();
/// let h = Complex::new(0.5_f64, 0.0);
/// let rho = [h, z, z, h, z, z, z, z, z, z, z, z, h, z, z, h];
/// let mut work = [Complex::zero(); 32];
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
    let n = eigenvalues_of_pt_b(da, db, rho, work, &mut buf)?;
    let sum = absolute_mass(&buf, n);
    if sum <= T::ZERO {
        Err(Error::NoValue {
            reason: "the trace norm is 0",
        })
    } else {
        Ok(sum.log2())
    }
}
