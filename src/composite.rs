//! The Kronecker product of two matrices and the partial trace of a bipartite matrix.
//!
//! Status: implemented. Row `KRON-AND-PARTIAL-TRACE` writes this module and its test file
//! `tests/composite.rs`, and sets `status: implemented` in `spec/composite.yaml`.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn kron<T: Float>(da: usize, a: &[Complex<T>], db: usize, b: &[Complex<T>], out: &mut [Complex<T>]) -> Result<(), Error>
//! pub fn partial_trace<T: Float>(da: usize, db: usize, keep: Subsystem, rho: &[Complex<T>], out: &mut [Complex<T>]) -> Result<(), Error>
//! ```
//!
//! Layout (design point C5): every matrix is row-major in a caller slice; the basis state
//! `|i>|k>` of `A x B` has the index `i db + k`. The matrices need not be Hermitian.
//!
//! Inputs, checked first in the order of the arguments (helpers of `crate::error`):
//! `da` in `1..=MAX_DIM` (`check_dim`, name `"da"`); `a` exactly `da * da` finite entries
//! (`check_values`, `"a"`); `db` in `1..=MAX_DIM` and `da * db <= MAX_DIM` (else
//! `invalid("db", ..)`); `b` `db * db` finite entries (`"b"`); `rho` `(da db)^2` finite entries
//! (`"rho"`); `out` at least `(da db)^2` entries for `kron`, at least `da^2` (keep `A`) or
//! `db^2` (keep `B`) for `partial_trace` (`check_room`, `"out"`).
//!
//! Method (the tolerance factors of the fixture rows were measured for it,
//! `tools/oracle/mirror.py`; use `crate::matrix::{get, set}`, not indexing):
//!
//! ```text
//! kron:              out[(i db + k) (da db) + (j db + l)] = a[i da + j] * b[k db + l]
//! partial_trace, A:  out[i da + j] = sum over k = 0 .. db - 1 of rho[(i db + k) n + (j db + k)]
//! partial_trace, B:  out[k db + l] = sum over i = 0 .. da - 1 of rho[(i db + k) n + (i db + l)]
//! ```
//!
//! with `n = da db`; the sums run in ascending order and start at 0.

use crate::complex::Complex;
use crate::error::{Error, check_dim, check_room, check_values, invalid};
use crate::float::Float;
use crate::matrix::{get, set};
use crate::types::{MAX_DIM, Subsystem};

/// `db` in `1..=MAX_DIM` and `da * db <= MAX_DIM`. The caller has already checked `da`.
fn check_db(da: usize, db: usize) -> Result<(), Error> {
    check_dim("db", db)?;
    if da * db > MAX_DIM {
        Err(invalid("db", "da * db must be at most MAX_DIM"))
    } else {
        Ok(())
    }
}

/// The Kronecker product `a ⊗ b`, written into `out[..n * n]` with `n = da * db`.
///
/// Row-major, in the basis `|i>|k>` of index `i * db + k`:
/// `out[(i * db + k) * n + (j * db + l)] = a[i * da + j] * b[k * db + l]`.
/// `a` and `b` are any complex matrices; they need not be Hermitian.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"da"` when `da` is outside `1..=MAX_DIM`; `"a"` when `a` has a
/// length other than `da * da` or an entry that is not finite; `"db"` when `db` is outside
/// `1..=MAX_DIM` or `da * db` is above `MAX_DIM`; `"b"` when `b` has a length other than
/// `db * db` or an entry that is not finite; `"out"` when `out` is shorter than `n * n`.
///
/// # Example
///
/// ```
/// let a = [ricemath_qinfo::Complex::new(2.0_f64, 0.0)];
/// let b = [
///     ricemath_qinfo::Complex::new(1.0, 0.0),
///     ricemath_qinfo::Complex::zero(),
///     ricemath_qinfo::Complex::zero(),
///     ricemath_qinfo::Complex::new(0.0, 1.0),
/// ];
/// let mut out = [ricemath_qinfo::Complex::zero(); 4];
/// ricemath_qinfo::composite::kron(1, &a, 2, &b, &mut out).unwrap();
/// assert!((out[0].re - 2.0).abs() < 1e-15 && (out[3].im - 2.0).abs() < 1e-15);
/// assert!(out[1].re.abs() < 1e-15 && out[2].im.abs() < 1e-15);
/// ```
pub fn kron<T: Float>(
    da: usize,
    a: &[Complex<T>],
    db: usize,
    b: &[Complex<T>],
    out: &mut [Complex<T>],
) -> Result<(), Error> {
    check_dim("da", da)?;
    check_values("a", a, da * da)?;
    check_db(da, db)?;
    check_values("b", b, db * db)?;
    let n = da * db;
    check_room("out", out.len(), n * n)?;
    for i in 0..da {
        for k in 0..db {
            for j in 0..da {
                for l in 0..db {
                    let row = i * db + k;
                    let col = j * db + l;
                    set(out, row * n + col, get(a, i * da + j) * get(b, k * db + l));
                }
            }
        }
    }
    Ok(())
}

/// The partial trace of the bipartite matrix `rho` that keeps subsystem `keep`.
///
/// `rho` is `n x n` with `n = da * db`, row-major. The basis state `|i>|k>` has the index
/// `i * db + k`. `rho` need not be Hermitian. Keeping `A` (the trace over `B`) writes the
/// `da x da` matrix
/// `out[i * da + j] = sum_{k=0}^{db-1} rho[(i * db + k) * n + (j * db + k)]`.
/// Keeping `B` (the trace over `A`) writes the `db x db` matrix
/// `out[k * db + l] = sum_{i=0}^{da-1} rho[(i * db + k) * n + (i * db + l)]`.
/// Each sum starts at 0 and adds in ascending order.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"da"` when `da` is outside `1..=MAX_DIM`; `"db"` when `db` is
/// outside `1..=MAX_DIM` or `da * db` is above `MAX_DIM`; `"rho"` when `rho` has a length
/// other than `n * n` or an entry that is not finite; `"out"` when `out` is shorter than
/// `da * da` (keep `A`) or `db * db` (keep `B`).
///
/// # Example
///
/// Keeping subsystem `A` (the trace over `B`) of the Bell projector is `I / 2`. The entries
/// are exact in `f64`.
///
/// ```
/// use ricemath_qinfo::Subsystem;
/// let z = ricemath_qinfo::Complex::<f64>::zero();
/// let h = ricemath_qinfo::Complex::new(0.5_f64, 0.0);
/// let rho = [
///     h, z, z, h, z, z, z, z, z, z, z, z, h, z, z, h,
/// ];
/// let mut out = [ricemath_qinfo::Complex::zero(); 4];
/// ricemath_qinfo::composite::partial_trace(2, 2, Subsystem::A, &rho, &mut out).unwrap();
/// assert!((out[0].re - 0.5).abs() < 1e-15 && (out[3].re - 0.5).abs() < 1e-15);
/// assert!(out[1].re.abs() < 1e-15 && out[2].im.abs() < 1e-15);
/// ```
pub fn partial_trace<T: Float>(
    da: usize,
    db: usize,
    keep: Subsystem,
    rho: &[Complex<T>],
    out: &mut [Complex<T>],
) -> Result<(), Error> {
    check_dim("da", da)?;
    check_db(da, db)?;
    let n = da * db;
    check_values("rho", rho, n * n)?;
    let kept = match keep {
        Subsystem::A => da,
        Subsystem::B => db,
    };
    check_room("out", out.len(), kept * kept)?;
    match keep {
        Subsystem::A => trace_over_b(da, db, rho, out),
        Subsystem::B => trace_over_a(da, db, rho, out),
    }
    Ok(())
}

/// Partial trace that keeps `A`: sum over `k = 0 .. db - 1`, starting at 0.
fn trace_over_b<T: Float>(da: usize, db: usize, rho: &[Complex<T>], out: &mut [Complex<T>]) {
    let n = da * db;
    for i in 0..da {
        for j in 0..da {
            let mut sum = Complex::zero();
            for k in 0..db {
                sum = sum + get(rho, (i * db + k) * n + (j * db + k));
            }
            set(out, i * da + j, sum);
        }
    }
}

/// Partial trace that keeps `B`: sum over `i = 0 .. da - 1`, starting at 0.
fn trace_over_a<T: Float>(da: usize, db: usize, rho: &[Complex<T>], out: &mut [Complex<T>]) {
    let n = da * db;
    for k in 0..db {
        for l in 0..db {
            let mut sum = Complex::zero();
            for i in 0..da {
                sum = sum + get(rho, (i * db + k) * n + (i * db + l));
            }
            set(out, k * db + l, sum);
        }
    }
}
