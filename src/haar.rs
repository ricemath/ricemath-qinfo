//! Haar random pure states and unitary matrices from caller-supplied standard normal samples.
//!
//! Status: implemented. Row `HAAR-RANDOM-STATES-AND-UNITARIES` writes this module and its test
//! file `tests/haar.rs`, and sets `status: implemented` in `spec/haar.yaml`. The crate has no
//! random number generator: the caller gives independent standard normal samples, and the
//! functions map them to the Haar measure.
//!
//! Functions (keep each signature exactly; the spec file holds the formula, the input rules,
//! the citations and the routes):
//!
//! ```text
//! pub fn haar_state<T: Float>(d: usize, normals: &[T], out: &mut [Complex<T>]) -> Result<(), Error>
//! pub fn haar_unitary<T: Float>(d: usize, normals: &[T], out: &mut [Complex<T>]) -> Result<(), Error>
//! ```
//!
//! Inputs, checked first in the order of the arguments (helpers of `crate::error`): `d` in
//! `1..=MAX_DIM` (`check_dim`, `"d"`); `normals` exactly `2 d` (`haar_state`) or `2 d * d`
//! (`haar_unitary`) finite values (else `invalid("normals", ..)`); `out` at least `d` or
//! `d * d` entries (`check_room`, `"out"`).
//!
//! Method (the tolerance factors of the fixture rows were measured for it,
//! `tools/oracle/mirror.py`; use `crate::matrix::{get, set}`, not indexing). The complex sample
//! number `k` is `z_k = normals[2k] + i normals[2k + 1]`.
//!
//! ```text
//! haar_state:   s = sum_k |z_k|^2 (ascending, norm_sqr); s = 0: Error::NoValue;
//!               r = sqrt(s); out_k = (z_k.re / r, z_k.im / r)
//! haar_unitary: Z_ij = z_(i d + j) into out; for each column j (ascending): v = column j;
//!               two passes of: for each k < j (ascending): h = sum_i conj(q_ik) v_i (i ascending),
//!               v_i = v_i - h q_ik; then r = sqrt(sum_i |v_i|^2); r = 0: Error::NoValue;
//!               q_ij = (v_i.re / r, v_i.im / r)   (the modified Gram-Schmidt method with one
//!               more pass; the diagonal of R is positive, which gives the Haar measure)
//! ```

use crate::complex::Complex;
use crate::error::{Error, check_dim, check_room, invalid};
use crate::float::Float;
use crate::matrix::{get, get_real, set};
use crate::types::MAX_DIM;

/// The Haar random pure state `psi = z / |z|` in `out[..d]`.
///
/// Sample `k` is `z_k = normals[2k] + i normals[2k + 1]` (`2 d` real samples). With the sum
/// in ascending order, `s = sum_k |z_k|^2`, `r = sqrt(s)` and `out_k = (z_k.re / r, z_k.im / r)`.
/// The caller supplies the samples.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"d"` when `d` is outside `1..=MAX_DIM`; `"normals"` when the length
/// is not `2 d` or an entry is NaN or infinite; `"out"` when the slice is shorter than `d`.
/// [`Error::NoValue`] when `s` is zero.
///
/// # Example
///
/// The samples `(0, 4)` are the second basis vector times 4, so the state is `|1>` exactly.
///
/// ```
/// use ricemath_qinfo::Complex;
/// let mut psi = [Complex::zero(); 2];
/// ricemath_qinfo::haar::haar_state(2, &[0.0_f64, 0.0, 4.0, 0.0], &mut psi).unwrap();
/// assert!(psi[0].re.to_bits() == 0.0_f64.to_bits() && psi[0].im.to_bits() == 0.0_f64.to_bits());
/// assert!(psi[1].re.to_bits() == 1.0_f64.to_bits() && psi[1].im.to_bits() == 0.0_f64.to_bits());
/// ```
pub fn haar_state<T: Float>(d: usize, normals: &[T], out: &mut [Complex<T>]) -> Result<(), Error> {
    check_dim("d", d)?;
    check_normals(normals, 2 * d)?;
    check_room("out", out.len(), d)?;
    let mut s = T::ZERO;
    for k in 0..d {
        s = s + sample(normals, k).norm_sqr();
    }
    if s <= T::ZERO {
        return Err(Error::NoValue {
            reason: "the samples have norm zero",
        });
    }
    let r = s.sqrt();
    for k in 0..d {
        let z = sample(normals, k);
        set(out, k, Complex::new(z.re / r, z.im / r));
    }
    Ok(())
}

/// The Haar random unitary `Q` of `Z = Q R` in the row-major `out[..d * d]`, with a positive
/// diagonal of `R`.
///
/// `Z_ij = z_(i d + j)` from `2 d * d` real samples (`z_k = normals[2k] + i normals[2k + 1]`).
/// For each column `j` in ascending order, copy the column to `v` and run two passes of the
/// modified Gram-Schmidt method: for each `k < j` ascending,
/// `h = sum_i conj(q_ik) v_i` (`i` ascending) and `v_i = v_i - h q_ik`. Then
/// `r = sqrt(sum_i |v_i|^2)` and `q_ij = (v_i.re / r, v_i.im / r)`. The positive `r` is what
/// makes the result Haar distributed.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"d"` when `d` is outside `1..=MAX_DIM`; `"normals"` when the length
/// is not `2 d * d` or an entry is NaN or infinite; `"out"` when the slice is shorter than
/// `d * d`. [`Error::NoValue`] when a column has norm zero after the projections (the samples
/// are linearly dependent).
///
/// # Example
///
/// Columns `(1, 0)` and `(1, 1)` become the identity exactly: the second column loses its
/// component along the first, and both norms are 1.
///
/// ```
/// use ricemath_qinfo::Complex;
/// let mut u = [Complex::zero(); 4];
/// ricemath_qinfo::haar::haar_unitary(
///     2,
///     &[1.0_f64, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0],
///     &mut u,
/// )
/// .unwrap();
/// assert!(u[0].re.to_bits() == 1.0_f64.to_bits() && u[1].abs() == 0.0);
/// assert!(u[2].abs() == 0.0 && u[3].re.to_bits() == 1.0_f64.to_bits());
/// ```
pub fn haar_unitary<T: Float>(
    d: usize,
    normals: &[T],
    out: &mut [Complex<T>],
) -> Result<(), Error> {
    check_dim("d", d)?;
    check_normals(normals, 2 * d * d)?;
    check_room("out", out.len(), d * d)?;
    for k in 0..d * d {
        set(out, k, sample(normals, k));
    }
    let mut column = [Complex::<T>::zero(); MAX_DIM];
    for j in 0..d {
        copy_column(d, j, out, &mut column);
        // The second pass is the "one more pass" of the module doc.
        for _ in 0..2 {
            project_off(d, j, out, &mut column);
        }
        let mut s = T::ZERO;
        for i in 0..d {
            s = s + get(&column, i).norm_sqr();
        }
        let r = s.sqrt();
        if r <= T::ZERO {
            return Err(Error::NoValue {
                reason: "a column is linearly dependent",
            });
        }
        for i in 0..d {
            let z = get(&column, i);
            set(out, i * d + j, Complex::new(z.re / r, z.im / r));
        }
    }
    Ok(())
}

/// `normals` has exactly `len` finite values.
fn check_normals<T: Float>(normals: &[T], len: usize) -> Result<(), Error> {
    if normals.len() != len {
        return Err(invalid("normals", "has the wrong length"));
    }
    if normals.iter().all(|v| v.is_finite()) {
        Ok(())
    } else {
        Err(invalid("normals", "each entry must be finite"))
    }
}

/// Complex sample `k`: `normals[2k] + i normals[2k + 1]`.
fn sample<T: Float>(normals: &[T], k: usize) -> Complex<T> {
    Complex::new(get_real(normals, 2 * k), get_real(normals, 2 * k + 1))
}

/// Copies column `j` of the row-major matrix into `v[..d]`.
fn copy_column<T: Float>(d: usize, j: usize, m: &[Complex<T>], v: &mut [Complex<T>]) {
    for i in 0..d {
        set(v, i, get(m, i * d + j));
    }
}

/// One modified Gram-Schmidt pass: subtract the projections of `v` on columns `k < j`.
fn project_off<T: Float>(d: usize, j: usize, q: &[Complex<T>], v: &mut [Complex<T>]) {
    for k in 0..j {
        let mut h = Complex::zero();
        for i in 0..d {
            h = h + get(q, i * d + k).conj() * get(v, i);
        }
        for i in 0..d {
            set(v, i, get(v, i) - h * get(q, i * d + k));
        }
    }
}
