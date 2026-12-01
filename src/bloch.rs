//! The Bloch vector of a qubit state and back, and the expectation value of a Pauli string.
//!
//! Status: implemented. Row `PAULI-AND-BLOCH` writes this module and its test file
//! `tests/bloch.rs`, and sets `status: implemented` in `spec/bloch.yaml`. This crate does not
//! depend on `ricemath-pauli`.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn bloch_vector<T: Float>(rho: &[Complex<T>]) -> Result<[T; 3], Error>
//! pub fn density_from_bloch<T: Float>(r: [T; 3], out: &mut [Complex<T>]) -> Result<(), Error>
//! pub fn pauli_expectation<T: Float>(paulis: &[Pauli], rho: &[Complex<T>]) -> Result<T, Error>
//! ```
//!
//! Convention: `rho = (I + x X + y Y + z Z) / 2` for a qubit; the Bloch vector of a matrix
//! with a trace other than 1 is not normalized. In a Pauli string the first entry acts on the
//! most significant qubit (`crate::Pauli`); `d = 2^n` for `n = paulis.len()`.
//!
//! Inputs, checked first in the order of the arguments (helpers of `crate::error`): `rho`
//! Hermitian with 4 entries (`bloch_vector`) or `d * d` entries (`pauli_expectation`;
//! `check_hermitian`, `"rho"`); `r` three finite values (else `invalid("r", ..)`; `|r| <= 1` is
//! not checked); `paulis` with 1 to 6 entries (else `invalid("paulis", ..)`); `out` at least 4
//! entries (`check_room`, `"out"`).
//!
//! Method (the tolerance factors of the fixture rows were measured for it,
//! `tools/oracle/mirror.py`; use `crate::matrix::{get, set, herm_at}`, not indexing):
//!
//! ```text
//! bloch_vector:       (2 re rho_10, 2 im rho_10, re rho_00 - re rho_11)
//! density_from_bloch: out = [((1 + z) 1/2, 0), (x 1/2, -(y 1/2)), (x 1/2, y 1/2), ((1 - z) 1/2, 0)]
//! pauli_expectation:  re of sum over k = 0 .. d - 1 (ascending) of phi_k herm_at(rho, k, pi(k)),
//!   where P|k> = phi_k |pi(k)>: qubit q (entry q of paulis) is bit n - 1 - q of k;
//!   I: no change; X: flips the bit; Y: flips the bit, phase i for bit 0 and -i for bit 1;
//!   Z: phase -1 for bit 1.
//! ```

use crate::complex::Complex;
use crate::error::{Error, check_hermitian, check_room, invalid};
use crate::float::Float;
use crate::matrix::{get_real, herm_at, set};
use crate::types::Pauli;

/// The Bloch vector `(2 Re rho_10, 2 Im rho_10, Re rho_00 - Re rho_11)`.
///
/// `rho` is the row-major matrix `(I + x X + y Y + z Z) / 2`. A trace other than 1 is not
/// normalized. The function reads the lower triangle and the real part of the diagonal.
///
/// # Usage
///
/// Use it to get all three coordinates of one qubit state. For one Pauli string, or more than
/// one qubit, use [`pauli_expectation`]. `rho` is a Hermitian `2 x 2` matrix: 4 finite,
/// dimensionless entries. Positivity and unit trace are not checked.
/// Common mistakes: for a trace other than 1 the result is not normalized; the entries are
/// amplitudes of `|i><j|`, not Bloch angles.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"rho"` when `rho` does not have 4 entries, has an entry that is
/// not finite, or is not Hermitian.
///
/// # Examples
///
/// ```
/// use ricemath_qinfo::{Complex, bloch_vector};
/// // `|+><+|` points along `+x`.
/// let h = Complex::new(0.5_f64, 0.0);
/// let [x, y, z] = bloch_vector(&[h; 4])?;
/// assert!((x - 1.0).abs() < 1e-15 && y.abs() < 1e-15 && z.abs() < 1e-15);
/// # Ok::<(), ricemath_qinfo::Error>(())
/// ```
///
/// # See also
///
/// - [`density_from_bloch`]: the inverse, from the vector to the matrix.
/// - [`pauli_expectation`]: one component, or a string over several qubits.
/// - [`purity`](crate::purity): `Tr(rho^2)`, a scalar measure of mixedness.
pub fn bloch_vector<T: Float>(rho: &[Complex<T>]) -> Result<[T; 3], Error> {
    check_hermitian("rho", 2, rho)?;
    let off = herm_at(rho, 2, 1, 0);
    let z = herm_at(rho, 2, 0, 0).re - herm_at(rho, 2, 1, 1).re;
    Ok([T::TWO * off.re, T::TWO * off.im, z])
}

/// The qubit matrix `(I + x X + y Y + z Z) / 2` of the Bloch vector `r = (x, y, z)`.
///
/// The four entries are written into `out` in row-major order:
/// `((1 + z) / 2, 0)`, `(x / 2, -(y / 2))`, `(x / 2, y / 2)`, `((1 - z) / 2, 0)`.
/// `|r| <= 1` is not checked. Entries past the first four of `out` are left unchanged.
///
/// # Usage
///
/// Use it to build a qubit matrix from Cartesian Bloch coordinates. For a pure state given as
/// amplitudes, use [`density_from_ket`](crate::density_from_ket). `r` is `(x, y, z)`: three
/// finite, dimensionless numbers; `out` has room for at least 4 entries.
/// Common mistakes: `r` is not `(radius, theta, phi)` and holds no angles; `|r| > 1` is
/// accepted and gives a matrix that is not a state (it has a negative eigenvalue).
///
/// # Errors
///
/// [`Error::InvalidInput`] `"r"` when an entry is NaN or infinite; `"out"` when `out` has
/// fewer than 4 entries.
///
/// # Examples
///
/// ```
/// use ricemath_qinfo::{Complex, density_from_bloch};
/// // The Bloch vector `(0, 0, 1)` is `|0><0|`.
/// let mut rho = [Complex::zero(); 4];
/// density_from_bloch([0.0_f64, 0.0, 1.0], &mut rho)?;
/// assert!((rho[0].re - 1.0).abs() < 1e-15 && rho[3].re.abs() < 1e-15);
/// # Ok::<(), ricemath_qinfo::Error>(())
/// ```
///
/// # See also
///
/// - [`bloch_vector`]: the inverse, from the matrix to the vector.
/// - [`density_from_ket`](crate::density_from_ket): a matrix from a state vector.
/// - [`pauli_expectation`]: expectation values of the matrix built here.
pub fn density_from_bloch<T: Float>(r: [T; 3], out: &mut [Complex<T>]) -> Result<(), Error> {
    if !r.iter().all(|v| v.is_finite()) {
        return Err(invalid("r", "each entry must be finite"));
    }
    check_room("out", out.len(), 4)?;
    let x = get_real(&r, 0);
    let y = get_real(&r, 1);
    let z = get_real(&r, 2);
    let half = T::HALF;
    set(out, 0, Complex::real((T::ONE + z) * half));
    set(out, 1, Complex::new(x * half, -(y * half)));
    set(out, 2, Complex::new(x * half, y * half));
    set(out, 3, Complex::real((T::ONE - z) * half));
    Ok(())
}

/// The expectation `Tr(P rho) = Re sum_k phi_k rho_{k, pi(k)}` of a Pauli string.
///
/// `paulis` has 1 to 6 entries. The first entry acts on the most significant qubit, and
/// `d = 2^n` with `n = paulis.len()`. `P|k> = phi_k |pi(k)>`: qubit `q` is bit `n - 1 - q`
/// of `k`; `X` and `Y` flip that bit; `Y` contributes a phase `i` for bit 0 and `-i` for bit
/// 1; `Z` contributes `-1` for bit 1. No matrix of size `d x d` is built. The sum runs over
/// `k` from 0 to `d - 1` ascending, and each term uses the Hermitian entry `herm_at`.
///
/// # Usage
///
/// Use it for the expectation of one Pauli string on 1 to 6 qubits. For all three
/// single-qubit components at once, use [`bloch_vector`]. `paulis` has 1 to 6 entries; `rho`
/// is a Hermitian `d x d` matrix, `d = 2^n`, with finite, dimensionless entries.
/// Common mistakes: the first Pauli acts on the most significant qubit, not the least;
/// positivity and unit trace of `rho` are not checked.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"paulis"` when the string is empty or longer than 6;
/// `"rho"` when `rho` does not have `d * d` entries, has an entry that is not finite, or is
/// not Hermitian.
///
/// # Examples
///
/// ```
/// use ricemath_qinfo::{Complex, Pauli, pauli_expectation};
/// // `|01><01|`: `Z` on the first qubit gives 1, on the second -1.
/// let mut rho = [Complex::zero(); 16];
/// rho[5] = Complex::real(1.0_f64);
/// let first = pauli_expectation(&[Pauli::Z, Pauli::I], &rho)?;
/// let second = pauli_expectation(&[Pauli::I, Pauli::Z], &rho)?;
/// assert!((first - 1.0).abs() < 1e-15 && (second + 1.0).abs() < 1e-15);
/// # Ok::<(), ricemath_qinfo::Error>(())
/// ```
///
/// # See also
///
/// - [`bloch_vector`]: the `X`, `Y` and `Z` expectations of one qubit.
/// - [`density_from_bloch`]: builds a qubit matrix from those expectations.
/// - [`ptm_from_kraus`](crate::ptm_from_kraus): how a channel maps Pauli components.
pub fn pauli_expectation<T: Float>(paulis: &[Pauli], rho: &[Complex<T>]) -> Result<T, Error> {
    let n = paulis.len();
    if !(1..=6).contains(&n) {
        return Err(invalid("paulis", "must have 1 to 6 entries"));
    }
    let d = 1_usize << n;
    check_hermitian("rho", d, rho)?;
    Ok(expectation(paulis, rho, d))
}

/// `Re` of `sum_k phi_k herm_at(rho, k, pi(k))`, with `k` ascending.
fn expectation<T: Float>(paulis: &[Pauli], rho: &[Complex<T>], d: usize) -> T {
    let mut sum = Complex::<T>::zero();
    for k in 0..d {
        let (pi, phi) = image::<T>(paulis, k);
        sum = sum + phi * herm_at(rho, d, k, pi);
    }
    sum.re
}

/// `P|k> = phi |pi>`: the image index and the phase, qubits from the first entry.
fn image<T: Float>(paulis: &[Pauli], k: usize) -> (usize, Complex<T>) {
    let n = paulis.len();
    let mut pi = 0_usize;
    let mut phi = Complex::<T>::one();
    for (q, p) in paulis.iter().copied().enumerate() {
        let pos = n - 1 - q;
        let bit = (k >> pos) & 1;
        let (out_bit, factor) = act::<T>(p, bit);
        pi |= out_bit << pos;
        phi = phi * factor;
    }
    (pi, phi)
}

/// Output bit and phase of one Pauli on a computational bit (0 or 1).
fn act<T: Float>(p: Pauli, bit: usize) -> (usize, Complex<T>) {
    let flip = 1 - bit;
    match p {
        Pauli::I => (bit, Complex::one()),
        Pauli::X => (flip, Complex::one()),
        Pauli::Y => (flip, y_phase(bit)),
        Pauli::Z => (bit, z_phase(bit)),
    }
}

/// `Y`: phase `i` on bit 0 and `-i` on bit 1.
fn y_phase<T: Float>(bit: usize) -> Complex<T> {
    if bit == 0 {
        Complex::new(T::ZERO, T::ONE)
    } else {
        Complex::new(T::ZERO, -T::ONE)
    }
}

/// `Z`: phase `-1` on bit 1, and no phase on bit 0.
fn z_phase<T: Float>(bit: usize) -> Complex<T> {
    if bit == 0 {
        Complex::one()
    } else {
        Complex::real(-T::ONE)
    }
}
