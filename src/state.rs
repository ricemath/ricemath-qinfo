//! Density matrices of pure states, and the purity of a state.
//!
//! Status: implemented in the seed (spec `spec/state.yaml`).

use crate::complex::Complex;
use crate::error::{Error, check_dim, check_hermitian, check_room, check_values, finite_result};
use crate::float::Float;
use crate::matrix::{get, herm_at, set};

/// The density matrix `|psi><psi|` of the ket `psi` (`d` entries), in `out[..d * d]`:
/// `out_ij = psi_i conj(psi_j)`. The ket is not normalized: the trace of the result is
/// `|psi|^2`.
///
/// # Usage
/// Use to turn a pure-state ket into a density matrix; use [`density_from_bloch`](crate::bloch::density_from_bloch)
/// for a qubit specified by its Bloch vector.
/// `d` is in `1..=MAX_DIM`; `ket` has exactly `d` finite, dimensionless complex amplitudes.
/// `out` needs at least `d * d` entries and receives the row-major outer product.
/// Normalize the ket first if you need trace 1: this function does not normalize it.
/// A zero ket produces a zero matrix, not a normalized state.
///
/// # Errors
/// [`Error::InvalidInput`] `"d"` for `d` outside `1..=MAX_DIM`; `"ket"` for a length other than
/// `d` or a NaN or infinite entry; `"out"` for a slice shorter than `d * d`.
///
/// # Examples
///
/// ```
/// use ricemath_qinfo::density_from_ket;
/// use ricemath_qinfo::Complex;
/// let h = 0.5_f64.sqrt();
/// let plus = [Complex::new(h, 0.0), Complex::new(h, 0.0)];
/// let mut rho = [Complex::zero(); 4];
/// density_from_ket(2, &plus, &mut rho).unwrap();
/// assert!((rho[1].re - 0.5).abs() < 32.0 * f64::EPSILON);
/// ```
///
/// # See also
/// [`purity`] checks the resulting mixing; [`haar_state`](crate::haar::haar_state) samples a pure ket;
/// [`density_from_bloch`](crate::bloch::density_from_bloch) constructs a qubit state.
///
/// It is the usual first step. Pass the result to [`purity`],
/// [`concurrence`](crate::concurrence::concurrence), [`apply_kraus`](crate::channel::apply_kraus) or
/// [`von_neumann_entropy`](crate::entropy::von_neumann_entropy). [`haar_state`](crate::haar::haar_state) gives a
/// random ket. Read more about the method on English Wikipedia: [density
/// matrix](https://en.wikipedia.org/wiki/Density_matrix).
///
/// Generic over `Float`: `f32` and `f64` both work; `f32` carries about 1e-7 relative rounding, so prefer `f64` when the result needs more digits.
///
/// # References
///
/// Method: `docs/methods/state.md#density_from_ket`.
/// Kind: definition.
/// Complete.
pub fn density_from_ket<T: Float>(
    d: usize,
    ket: &[Complex<T>],
    out: &mut [Complex<T>],
) -> Result<(), Error> {
    check_dim("d", d)?;
    check_values("ket", ket, d)?;
    check_room("out", out.len(), d * d)?;
    for i in 0..d {
        for j in 0..d {
            let z = get(ket, i) * get(ket, j).conj();
            finite_result("ket", z.re)?;
            finite_result("ket", z.im)?;
            set(out, i * d + j, z);
        }
    }
    Ok(())
}

/// The purity `Tr(rho^2)` of the Hermitian `d x d` matrix `rho`, computed as
/// `sum_ij |rho_ij|^2` (row-major order) over the Hermitian matrix of the lower triangle.
///
/// # Usage
/// Use for `Tr(rho^2)`, a dimensionless measure of mixing; use
/// [`von_neumann_entropy`](crate::entropy::von_neumann_entropy) for entropy in bits.
/// `d` is in `1..=MAX_DIM`; `rho` has exactly `d * d` finite, row-major Hermitian entries.
/// For a normalized density matrix the result is in `[1/d, 1]`, with 1 for a pure state.
/// Trace and positivity are not checked; an unnormalized Hermitian input need not give
/// that range. The accepted Hermitian matrix is read from its lower triangle.
///
/// # Errors
/// [`Error::InvalidInput`] `"d"` for `d` outside `1..=MAX_DIM`; `"rho"` for a length other than
/// `d * d`, a NaN or infinite entry, or a matrix that is not Hermitian.
///
/// # Examples
///
/// ```
/// use ricemath_qinfo::purity;
/// use ricemath_qinfo::Complex;
/// let mixed = [
///     Complex::new(0.5_f64, 0.0), Complex::zero(),
///     Complex::zero(), Complex::new(0.5, 0.0),
/// ];
/// assert!((purity(2, &mixed).unwrap() - 0.5).abs() < 32.0 * f64::EPSILON);
/// ```
///
/// # See also
/// [`density_from_ket`] constructs a pure-state matrix;
/// [`von_neumann_entropy`](crate::entropy::von_neumann_entropy) measures entropy in bits.
///
/// Use it after [`apply_kraus`](crate::channel::apply_kraus) or [`depolarize`](crate::channel::depolarize) to see the
/// loss. [`von_neumann_entropy`](crate::entropy::von_neumann_entropy) gives a finer measure. Read more about
/// the method on English Wikipedia:
/// [purity](https://en.wikipedia.org/wiki/Purity_(quantum_mechanics)).
///
/// Generic over `Float`: `f32` and `f64` both work; `f32` carries about 1e-7 relative rounding, so prefer `f64` when the result needs more digits.
///
/// # References
///
/// Method: `docs/methods/state.md#purity`.
/// Kind: definition.
/// Complete.
pub fn purity<T: Float>(d: usize, rho: &[Complex<T>]) -> Result<T, Error> {
    check_dim("d", d)?;
    check_hermitian("rho", d, rho)?;
    let mut s = T::ZERO;
    for i in 0..d {
        for j in 0..d {
            s = s + herm_at(rho, d, i, j).norm_sqr();
        }
    }
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::{density_from_ket, purity};
    use crate::complex::Complex;
    use crate::error::Error;
    use crate::float::Float;

    #[test]
    fn pure_state_has_purity_one() {
        let ket = [Complex::new(0.6_f64, 0.0), Complex::new(0.0, 0.8)];
        let mut rho = [Complex::zero(); 4];
        density_from_ket(2, &ket, &mut rho).unwrap();
        assert!(Float::abs(purity(2, &rho).unwrap() - 1.0) < 1e-15);
        assert!((rho[1] - Complex::new(0.0, -0.48)).abs() < 1e-15);
    }

    #[test]
    fn input_checks() {
        let mut out = [Complex::<f32>::zero(); 3];
        assert!(matches!(
            density_from_ket(2, &[Complex::one(), Complex::zero()], &mut out),
            Err(Error::InvalidInput { name: "out", .. })
        ));
        assert!(matches!(
            density_from_ket(0, &[], &mut out),
            Err(Error::InvalidInput { name: "d", .. })
        ));
        assert!(matches!(
            purity(1, &[Complex::new(1.0_f32, 0.5)]),
            Err(Error::InvalidInput { name: "rho", .. })
        ));
    }
}
