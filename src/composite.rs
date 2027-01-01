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
/// # Usage
///
/// Use it to join two systems into one matrix; [`partial_trace`] goes the other way.
/// `da`, `db >= 1` with `da * db <= MAX_DIM`; `a` and `b` are row-major, with finite entries;
/// `out` holds at least `(da * db)^2` entries.
/// Common mistakes: the order matters (`a` is the most significant factor); `da` and `db` are
/// matrix dimensions, not qubit counts (one qubit is 2).
///
/// # Errors
///
/// [`Error::InvalidInput`] `"da"` when `da` is outside `1..=MAX_DIM`; `"a"` when `a` has a
/// length other than `da * da` or an entry that is not finite; `"db"` when `db` is outside
/// `1..=MAX_DIM` or `da * db` is above `MAX_DIM`; `"b"` when `b` has a length other than
/// `db * db` or an entry that is not finite; `"out"` when `out` is shorter than `n * n`.
///
/// # Examples
///
/// ```
/// use ricemath_qinfo::{Complex, kron};
/// // |0><0| x |1><1| = |01><01|, at row 1 and column 1.
/// let (z, one) = (Complex::zero(), Complex::real(1.0_f64));
/// let mut out = [z; 16];
/// kron(2, &[one, z, z, z], 2, &[z, z, z, one], &mut out)?;
/// assert!((out[5].re - 1.0).abs() < 1e-15 && out[0].re.abs() < 1e-15);
/// # Ok::<(), ricemath_qinfo::Error>(())
/// ```
///
/// # See also
///
/// - [`partial_trace`]: removes one factor of a product matrix again.
/// - [`partial_transpose`](crate::ppt::partial_transpose): transposes one factor only.
/// - [`density_from_ket`](crate::state::density_from_ket): builds the factor matrices.
///
/// Use it to build a joint state from two single states, then measure it with
/// [`concurrence`](crate::concurrence::concurrence) or [`negativity`](crate::ppt::negativity).
/// [`partial_trace`] undoes the join for a product state. Read more about the
/// method on English Wikipedia: [Kronecker
/// product](https://en.wikipedia.org/wiki/Kronecker_product).
///
/// # References
///
/// Method: `docs/methods/composite.md#kron`.
/// Kind: definition.
/// Nielsen and Chuang: see-also, locator missing, not read.
/// Complete.
///
/// Generic over `Float`: `f32` and `f64` both work; `f32` carries about 1e-7 relative rounding, so prefer `f64` when the result needs more digits.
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
/// # Usage
///
/// Use it for the reduced matrix of one part of a bipartite system. To transpose a part and
/// keep both, use [`partial_transpose`](crate::ppt::partial_transpose). `da`, `db >= 1` with
/// `da * db <= MAX_DIM`; `rho` has `(da * db)^2` finite entries.
/// Common mistakes: `keep` names the part that remains, not the part traced out; swapping
/// `da` and `db` gives a wrong result without an error.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"da"` when `da` is outside `1..=MAX_DIM`; `"db"` when `db` is
/// outside `1..=MAX_DIM` or `da * db` is above `MAX_DIM`; `"rho"` when `rho` has a length
/// other than `n * n` or an entry that is not finite; `"out"` when `out` is shorter than
/// `da * da` (keep `A`) or `db * db` (keep `B`).
///
/// # Examples
///
/// Keeping subsystem `A` (the trace over `B`) of the Bell projector is `I / 2`.
///
/// ```
/// use ricemath_qinfo::{Complex, Subsystem, partial_trace};
/// let z = Complex::<f64>::zero();
/// let h = Complex::new(0.5_f64, 0.0);
/// let rho = [h, z, z, h, z, z, z, z, z, z, z, z, h, z, z, h];
/// let mut out = [z; 4];
/// partial_trace(2, 2, Subsystem::A, &rho, &mut out)?;
/// assert!((out[0].re - 0.5).abs() < 1e-15 && (out[3].re - 0.5).abs() < 1e-15);
/// assert!(out[1].re.abs() < 1e-15 && out[2].im.abs() < 1e-15);
/// # Ok::<(), ricemath_qinfo::Error>(())
/// ```
///
/// # See also
///
/// - [`kron`]: builds a bipartite matrix from two factors.
/// - [`partial_transpose`](crate::ppt::partial_transpose): transposes one part and keeps both.
/// - [`von_neumann_entropy`](crate::entropy::von_neumann_entropy): of the reduced state.
///
/// Use it after [`kron`] or after a joint noise step. For three or more parts use
/// [`partial_trace_multi`]. A part of an entangled state is mixed, so
/// [`von_neumann_entropy`](crate::entropy::von_neumann_entropy) of it measures the link. Read more about the
/// method on English Wikipedia: [partial trace](https://en.wikipedia.org/wiki/Partial_trace).
///
/// # References
///
/// Method: `docs/methods/composite.md#partial_trace`.
/// Kind: definition.
/// Nielsen and Chuang: see-also, locator missing, not read.
/// Complete.
///
/// Generic over `Float`: `f32` and `f64` both work; `f32` carries about 1e-7 relative rounding, so prefer `f64` when the result needs more digits.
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

/// The product of `dims`: non-empty, each at least 1, product at most `MAX_DIM`.
fn check_dims(dims: &[usize]) -> Result<usize, Error> {
    // An empty list starts at 0; a 0 after a saturated product still gives 0.
    let first = usize::from(!dims.is_empty());
    let n = dims.iter().fold(first, |n, &d| n.saturating_mul(d));
    check_dim("dims", n)?;
    Ok(n)
}

/// The full index with kept digits from `kept` and traced digits from `traced`.
fn merge_index(dims: &[usize], keep: &[bool], mut kept: usize, mut traced: usize) -> usize {
    let (mut index, mut stride) = (0, 1);
    for (&d, &is_kept) in dims.iter().zip(keep).rev() {
        let part = if is_kept { &mut kept } else { &mut traced };
        index += (*part % d) * stride;
        *part /= d;
        stride *= d;
    }
    index
}

/// The partial trace of the `n x n` matrix `rho` over every `s` with `keep[s] == false`.
///
/// `n` is the product of `dims` (first subsystem most significant). Returns the kept dimension
/// `k` and writes `out[..k * k]`; traced terms are added in ascending order from 0.
///
/// # Usage
///
/// Use it for the reduced matrix of any set of subsystems of a multipartite system. `dims` has
/// at least one entry, each at least 1, with a product of at most `MAX_DIM`; `keep` has one flag
/// for each entry of `dims`. Common mistakes: `keep` names the parts that remain, not the parts
/// traced out; the first subsystem is the most significant.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"dims"` (empty, a 0, or product above `MAX_DIM`), `"keep"` (length
/// differs from `dims`), `"rho"` (not `n * n` finite entries), `"out"` (shorter than `k * k`).
///
/// # Examples
///
/// ```
/// use ricemath_qinfo::{Complex, composite::partial_trace_multi};
/// let rho = [Complex::real(0.25_f64); 16];
/// let mut out = [Complex::zero(); 4];
/// assert_eq!(partial_trace_multi(&[2, 2], &[true, false], &rho, &mut out)?, 2);
/// assert!((out[1].re - 0.5).abs() < 1e-15);
/// # Ok::<(), ricemath_qinfo::Error>(())
/// ```
///
/// # See also
///
/// - [`partial_trace`]: the same for two parts.
/// - [`permute_subsystems`]: reorders the subsystems.
///
/// For two parts, [`partial_trace`] is simpler. Use
/// [`permute_subsystems`] first when the kept parts must be in another
/// order. Read more about the method on English Wikipedia: [partial
/// trace](https://en.wikipedia.org/wiki/Partial_trace).
///
/// # References
///
/// Method: `docs/methods/composite.md#partial_trace_multi`.
/// Kind: definition.
/// Nielsen and Chuang: see-also, locator missing, not read.
/// Complete.
///
/// Generic over `Float`: `f32` and `f64` both work; `f32` carries about 1e-7 relative rounding, so prefer `f64` when the result needs more digits.
pub fn partial_trace_multi<T: Float>(
    dims: &[usize],
    keep: &[bool],
    rho: &[Complex<T>],
    out: &mut [Complex<T>],
) -> Result<usize, Error> {
    let n = check_dims(dims)?;
    if keep.len() != dims.len() {
        return Err(invalid("keep", "need one entry for each subsystem"));
    }
    check_values("rho", rho, n * n)?;
    let sizes = dims.iter().zip(keep).filter(|p| *p.1);
    let kept: usize = sizes.map(|p| *p.0).product();
    check_room("out", out.len(), kept * kept)?;
    let all = !keep.contains(&false);
    for a in 0..kept {
        for b in 0..kept {
            let at = |c| merge_index(dims, keep, a, c) * n + merge_index(dims, keep, b, c);
            // With all kept, copy: a copy keeps the sign of a zero, a sum from 0 does not.
            let first = get(rho, at(0));
            let mut sum = if all { first } else { Complex::zero() + first };
            for c in 1..n / kept {
                sum = sum + get(rho, at(c));
            }
            set(out, a * kept + b, sum);
        }
    }
    Ok(kept)
}

/// `P rho P^T`, written into `out[..n * n]`: output subsystem `s` is input subsystem `perm[s]`.
///
/// # Usage
///
/// Use it to reorder the subsystems of a multipartite matrix, for example before a partial trace.
/// `dims` has at least one entry, each at least 1, with a product of at most `MAX_DIM`. Common
/// mistakes: `perm[s]` names the input subsystem for output `s`, which is the inverse of the
/// other reading; `dims` is in input order.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"dims"` (empty, a 0, or product above `MAX_DIM`), `"perm"` (not a
/// permutation of `0 .. dims.len()`), `"rho"` (not `n * n` finite entries), `"out"` (too short).
///
/// # Examples
///
/// ```
/// use ricemath_qinfo::{Complex, composite::permute_subsystems};
/// let mut rho = [Complex::<f64>::zero(); 16];
/// rho[5] = Complex::one(); // |01><01| becomes |10><10|
/// let mut out = [Complex::zero(); 16];
/// permute_subsystems(&[2, 2], &[1, 0], &rho, &mut out)?;
/// assert!(out[10] == Complex::one());
/// # Ok::<(), ricemath_qinfo::Error>(())
/// ```
///
/// # See also
///
/// - [`partial_trace_multi`]: traces out chosen subsystems.
/// - [`kron`]: builds a product matrix.
///
/// Call it before [`partial_trace`], [`kron`] or
/// [`negativity`](crate::ppt::negativity) when the parts are in the wrong order.
/// [`partial_trace_multi`] keeps parts in their old order. Read more
/// about the method on English Wikipedia: [Permutation](https://en.wikipedia.org/wiki/Permutation).
///
/// # References
///
/// Method: `docs/methods/composite.md#permute_subsystems`.
/// Kind: definition.
/// Nielsen and Chuang: see-also, locator missing, not read.
/// Complete.
///
/// Generic over `Float`: `f32` and `f64` both work; `f32` carries about 1e-7 relative rounding, so prefer `f64` when the result needs more digits.
pub fn permute_subsystems<T: Float>(
    dims: &[usize],
    perm: &[usize],
    rho: &[Complex<T>],
    out: &mut [Complex<T>],
) -> Result<(), Error> {
    let n = check_dims(dims)?;
    // With the right length, a list that holds every subsystem is a permutation.
    if perm.len() != dims.len() || !(0..dims.len()).all(|s| perm.contains(&s)) {
        return Err(invalid("perm", "need a permutation of the subsystems"));
    }
    check_values("rho", rho, n * n)?;
    check_room("out", out.len(), n * n)?;
    // The input index of an output index: output subsystem `s` is input `perm[s]`.
    let source = |mut index: usize| {
        perm.iter().rev().fold(0, |from, &p| {
            let d = dims.get(p).copied().unwrap_or(1);
            let digit = index % d;
            index /= d;
            from + digit * dims.iter().skip(p + 1).product::<usize>()
        })
    };
    for row in 0..n {
        let from_row = source(row);
        for col in 0..n {
            let from_col = source(col);
            set(out, row * n + col, get(rho, from_row * n + from_col));
        }
    }
    Ok(())
}
