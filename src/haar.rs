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

/// Writes `psi = z / sqrt(sum_k |z_k|^2)` to `out[..d]`, summing in ascending order.
///
/// # Usage
/// Use to sample a pure state; use [`haar_unitary`] when you need an orthonormal basis.
/// `d` is in `1..=MAX_DIM`; `normals` contains exactly `2 * d` finite, dimensionless
/// samples, alternating real and imaginary parts. `out` needs at least `d` complex entries.
/// Supply independent standard normal samples (mean 0, variance 1) for Haar randomness;
/// the crate does not generate randomness. Uniform samples do not give the Haar measure.
/// All-zero samples cannot be normalized.
///
/// # Errors
/// [`Error::InvalidInput`] for `d` outside `1..=MAX_DIM`, `normals` not exactly `2 d`
/// finite values, or `out` shorter than `d`, checked in that order.
/// [`Error::NoValue`] for a zero sample norm.
///
/// # Examples
/// These samples give the second basis vector exactly.
/// ```
/// use ricemath_qinfo::haar_state;
/// use ricemath_qinfo::Complex;
/// let mut psi = [Complex::zero(); 2];
/// haar_state(2, &[0.0_f64, 0.0, 4.0, 0.0], &mut psi).unwrap();
/// assert_eq!(psi, [Complex::zero(), Complex::one()]);
/// ```
///
/// # See also
/// [`haar_unitary`] samples a full basis; [`density_from_ket`](crate::state::density_from_ket)
/// forms a density matrix from the output ket.
///
/// Pass the ket to [`density_from_ket`](crate::state::density_from_ket). For a random rotation use
/// [`haar_unitary`]. Read more about the method on English Wikipedia: [Haar
/// measure](https://en.wikipedia.org/wiki/Haar_measure).
///
/// # References
///
/// Method: `docs/methods/haar.md#haar_state`.
/// Kind: algorithm.
/// Mezzadri (2007): algorithm, locator missing, not read.
/// Gap: Mezzadri (2007) not read (read none).
///
/// Generic over `Float`: `f32` and `f64` both work; `f32` carries about 1e-7 relative rounding, so prefer `f64` when the result needs more digits.
/// Haar random pure states and unitary matrices use caller-supplied standard normal samples.
///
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

/// Writes the row-major Haar unitary `Q` of `Z = Q R` with positive diagonal `R`.
///
/// # Usage
/// Use to sample a unitary; use [`haar_state`] when you only need one pure state.
/// `d` is in `1..=MAX_DIM`; `normals` contains exactly `2 * d * d` finite, dimensionless
/// samples, alternating real and imaginary parts in row-major order. `out` needs `d * d`
/// complex entries. Supply independent standard normals (mean 0, variance 1) for Haar
/// randomness; the crate has no random generator. Do not supply uniform samples or
/// linearly dependent columns; dependent columns cannot form a unitary basis.
///
/// # Errors
/// [`Error::InvalidInput`] for `d` outside `1..=MAX_DIM`, `normals` not exactly `2 d * d`
/// finite values, or `out` shorter than `d * d`, checked in that order.
/// [`Error::NoValue`] for a column with zero norm after projection (dependent columns).
///
/// # Examples
/// These columns give the identity exactly.
/// ```
/// use ricemath_qinfo::haar_unitary;
/// use ricemath_qinfo::Complex;
/// let mut u = [Complex::zero(); 4];
/// let samples = [1.0_f64, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0];
/// haar_unitary(2, &samples, &mut u).unwrap();
/// assert_eq!(u, [Complex::one(), Complex::zero(), Complex::zero(), Complex::one()]);
/// ```
///
/// # See also
/// [`haar_state`] samples a single pure state.
///
/// Use it to build random gates for tests of [`apply_kraus`](crate::channel::apply_kraus) or
/// [`process_fidelity`](crate::channel::process_fidelity). For a random ket use
/// [`haar_state`]. Read more about the method on English Wikipedia:
/// [Gram-Schmidt process](https://en.wikipedia.org/wiki/Gram%E2%80%93Schmidt_process).
///
/// # References
///
/// Method: `docs/methods/haar.md#haar_unitary`.
/// Kind: algorithm.
/// Mezzadri (2007): algorithm, locator missing, not read.
/// Gap: Mezzadri (2007) not read (read none).
///
/// Generic over `Float`: `f32` and `f64` both work; `f32` carries about 1e-7 relative rounding, so prefer `f64` when the result needs more digits.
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
        for i in 0..d {
            set(&mut column, i, get(out, i * d + j));
        }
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

#[rustfmt::skip]
#[path = "generated/haar.rs"]
mod forms;
pub use forms::*;
