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
use crate::matrix::{get_real, herm_at, set, set_real};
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
/// - [`purity`](crate::state::purity): `Tr(rho^2)`, a scalar measure of mixedness.
///
/// Build the density matrix with [`density_from_ket`](crate::state::density_from_ket) first, then call
/// this function. [`density_from_bloch`] goes the other way. For more
/// than one qubit use [`pauli_expectation`]. Read more about the method
/// on English Wikipedia: [Pauli matrices](https://en.wikipedia.org/wiki/Pauli_matrices).
///
/// # References
///
/// Method: `docs/methods/bloch.md#bloch_vector`.
/// Kind: derived.
/// Nielsen and Chuang: see-also, locator missing, not read.
/// Complete.
///
/// Generic over `Float`: `f32` and `f64` both work; `f32` carries about 1e-7 relative rounding, so prefer `f64` when the result needs more digits.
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
/// amplitudes, use [`density_from_ket`](crate::state::density_from_ket). `r` is `(x, y, z)`: three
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
/// - [`density_from_ket`](crate::state::density_from_ket): a matrix from a state vector.
/// - [`pauli_expectation`]: expectation values of the matrix built here.
///
/// It undoes [`bloch_vector`]. Pass the result to [`purity`](crate::state::purity) or
/// [`apply_kraus`](crate::channel::apply_kraus). For a larger system use
/// [`density_from_gell_mann`]. Read more about the method on English
/// Wikipedia: [Bloch sphere](https://en.wikipedia.org/wiki/Bloch_sphere).
///
/// # References
///
/// Method: `docs/methods/bloch.md#density_from_bloch`.
/// Kind: derived.
/// Nielsen and Chuang: see-also, locator missing, not read.
/// Complete.
///
/// Generic over `Float`: `f32` and `f64` both work; `f32` carries about 1e-7 relative rounding, so prefer `f64` when the result needs more digits.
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
/// - [`ptm_from_kraus`](crate::represent::ptm_from_kraus): how a channel maps Pauli components.
///
/// It is the building block behind [`bloch_vector`] for one qubit. For the
/// coordinates of larger systems see [`gell_mann_vector`]. Read more about
/// the method on English Wikipedia: [Pauli matrix](https://en.wikipedia.org/wiki/Pauli_matrices).
///
/// # References
///
/// Method: `docs/methods/bloch.md#pauli_expectation`.
/// Kind: derived.
/// Nielsen and Chuang: see-also, locator missing, not read.
/// Complete.
///
/// Generic over `Float`: `f32` and `f64` both work; `f32` carries about 1e-7 relative rounding, so prefer `f64` when the result needs more digits.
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

/// Generalized Bloch coordinates `r_a = Tr(rho L_a)`, with `Tr(L_a L_b) = 2 delta_ab`.
/// # Usage
/// Supply a finite Hermitian row-major `d x d` matrix and room for `d*d-1` coordinates.
/// Order: lexicographic symmetric pairs, antisymmetric pairs, then diagonals; `d=2`: `(X,Y,Z)`.
/// Reads lower triangle and real diagonal; no trace or positivity check. Output suffix is unchanged.
/// # Errors
/// [`Error::InvalidInput`] for `"d"` outside `2..=MAX_DIM`, then `"rho"` for wrong length,
/// nonfinite entries or non-Hermitian input, then `"out"` for insufficient room.
/// # Examples
/// ```
/// use ricemath_qinfo::{Complex, bloch::gell_mann_vector};
/// gell_mann_vector(3, &[Complex::real(1.0 / 3.0); 9], &mut [0.0_f64; 8])?;
/// # Ok::<(), ricemath_qinfo::Error>(())
/// ```
/// # See also
/// [`density_from_gell_mann`], [`bloch_vector`], [`crate::purity`].
///
/// For one qubit use [`bloch_vector`].
/// [`density_from_gell_mann`] turns the coordinates back into a
/// table. Read more about the method on English Wikipedia: [Gell-Mann
/// matrices](https://en.wikipedia.org/wiki/Gell-Mann_matrices).
///
/// # References
///
/// Method: `docs/methods/bloch.md#gell_mann_vector`.
/// Kind: textbook.
/// Nielsen and Chuang: formula, locator missing, not read.
/// Gap: Nielsen and Chuang not read (read none); the completeness of the Gell-Mann basis is not derived.
///
/// Generic over `Float`: `f32` and `f64` both work; `f32` carries about 1e-7 relative rounding, so prefer `f64` when the result needs more digits.
/// Generalized Bloch vector of a qudit matrix; the inverse expansion reconstructs the matrix from these coordinates.
///
pub fn gell_mann_vector<T: Float>(
    d: usize,
    rho: &[Complex<T>],
    out: &mut [T],
) -> Result<(), Error> {
    check_gell_mann_dim(d)?;
    check_hermitian("rho", d, rho)?;
    check_room("out", out.len(), d * d - 1)?;
    let pairs = d * (d - 1) / 2;
    let mut i = 0;
    for j in 0..d {
        for k in j + 1..d {
            let z = herm_at(rho, d, j, k);
            set_real(out, i, T::TWO * z.re);
            set_real(out, pairs + i, -T::TWO * z.im);
            i += 1;
        }
    }
    let mut sum = T::ZERO;
    for l in 1..d {
        sum = sum + herm_at(rho, d, l - 1, l - 1).re;
        let c = (T::TWO / T::from_usize(l * (l + 1))).sqrt();
        let diagonal = sum - T::from_usize(l) * herm_at(rho, d, l, l).re;
        set_real(out, 2 * pairs + l - 1, c * diagonal);
    }
    Ok(())
}

/// Reconstruct `rho = I/d + sum_a r_a L_a / 2` in row-major order with trace one.
/// # Usage
/// Supply `d*d-1` finite, dimensionless coordinates in [`gell_mann_vector`] order and
/// room for `d*d` complex entries. The vector norm and positivity are not checked.
/// Output suffix entries are unchanged.
/// # Errors
/// [`Error::InvalidInput`] for `"d"` outside `2..=MAX_DIM`, then `"r"` for wrong length
/// or nonfinite entries, then `"out"` for insufficient room. Checks precede all writes.
/// # Examples
/// ```
/// use ricemath_qinfo::{Complex, bloch::density_from_gell_mann};
/// density_from_gell_mann(3, &[0.0_f64; 8], &mut [Complex::zero(); 9])?;
/// # Ok::<(), ricemath_qinfo::Error>(())
/// ```
/// # See also
/// [`gell_mann_vector`], [`density_from_bloch`], [`crate::density_from_ket`].
///
/// It undoes [`gell_mann_vector`]. For one qubit use
/// [`density_from_bloch`]. Pass the result to [`purity`](crate::state::purity)
/// or [`von_neumann_entropy`](crate::entropy::von_neumann_entropy). Read more about the method on English
/// Wikipedia: [Gell-Mann matrix](https://en.wikipedia.org/wiki/Gell-Mann_matrices).
///
/// # References
///
/// Method: `docs/methods/bloch.md#density_from_gell_mann`.
/// Kind: textbook.
/// Nielsen and Chuang: formula, locator missing, not read.
/// Gap: Nielsen and Chuang not read (read none); the completeness of the Gell-Mann basis is not derived.
///
/// Generic over `Float`: `f32` and `f64` both work; `f32` carries about 1e-7 relative rounding, so prefer `f64` when the result needs more digits.
pub fn density_from_gell_mann<T: Float>(
    d: usize,
    r: &[T],
    out: &mut [Complex<T>],
) -> Result<(), Error> {
    check_gell_mann_dim(d)?;
    if r.len() != d * d - 1 || !r.iter().all(|v| v.is_finite()) {
        return Err(invalid("r", "must have d*d-1 finite entries"));
    }
    check_room("out", out.len(), d * d)?;
    for value in out.iter_mut().take(d * d) {
        *value = Complex::zero();
    }
    for j in 0..d {
        set(out, j * d + j, Complex::real(T::ONE / T::from_usize(d)));
    }
    let pairs = d * (d - 1) / 2;
    let mut i = 0;
    for j in 0..d {
        for k in j + 1..d {
            let z = Complex::new(
                get_real(r, i) * T::HALF,
                -(get_real(r, pairs + i) * T::HALF),
            );
            set(out, j * d + k, z);
            set(out, k * d + j, z.conj());
            i += 1;
        }
    }
    for l in 1..d {
        let c = (get_real(r, 2 * pairs + l - 1) * T::HALF)
            * (T::TWO / T::from_usize(l * (l + 1))).sqrt();
        for j in 0..l {
            set(out, j * d + j, Complex::real(herm_at(out, d, j, j).re + c));
        }
        let diagonal = herm_at(out, d, l, l).re - T::from_usize(l) * c;
        set(out, l * d + l, Complex::real(diagonal));
    }
    Ok(())
}

/// Validate before dimension products are evaluated.
fn check_gell_mann_dim(d: usize) -> Result<(), Error> {
    if !(2..=crate::MAX_DIM).contains(&d) {
        return Err(invalid("d", "must be in 2 ..= MAX_DIM"));
    }
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/bloch.rs"]
mod forms;
pub use forms::*;
