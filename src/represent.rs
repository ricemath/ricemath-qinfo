//! Representations of a channel: the Choi matrix, the superoperator and the Pauli transfer
//! matrix from Kraus operators, and Kraus operators from a Choi matrix.
//!
//! Status: implemented. Row `CHANNEL-REPRESENTATIONS` writes this module and its test file
//! `tests/represent.rs`, and sets `status: implemented` in `spec/represent.yaml`.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn choi_from_kraus<T: Float>(d: usize, kraus: &[Complex<T>], out: &mut [Complex<T>]) -> Result<(), Error>
//! pub fn superoperator_from_kraus<T: Float>(d: usize, kraus: &[Complex<T>], out: &mut [Complex<T>]) -> Result<(), Error>
//! pub fn ptm_from_kraus<T: Float>(n_qubits: usize, kraus: &[Complex<T>], out: &mut [T], work: &mut [Complex<T>]) -> Result<(), Error>
//! pub fn kraus_from_choi<T: Float>(d: usize, choi: &[Complex<T>], out: &mut [Complex<T>], work: &mut [Complex<T>]) -> Result<usize, Error>
//! ```
//!
//! Conventions (`D = d^2`; Kraus layout as in `crate::channel`; all matrices row-major):
//! Choi `J = sum_ij |i><j| x E(|i><j|)`, so `J[(i d + k) D + (j d + l)] = sum_m K_m[k][i]
//! conj(K_m[l][j])`; superoperator for column stacking (`vec(X)[j d + i] = X[i][j]`,
//! `vec(E(X)) = S vec(X)`), so `S[(j d + i) D + (l d + k)] = sum_m conj(K_m[j][l]) K_m[i][k]`;
//! Pauli transfer matrix `R[a][b] = (1/d) re Tr(P_a E(P_b))` for `n` qubits, `d = 2^n`, with
//! the base-4 digits of `a` (first qubit most significant; digit 0, 1, 2, 3 = I, X, Y, Z).
//!
//! Inputs, checked first in the order of the arguments (helpers of `crate::error`): `d` at
//! least 1 with `d * d <= MAX_DIM` (else `invalid("d", ..)`); `n_qubits` in `1..=3` (else
//! `invalid("n_qubits", ..)`); `kraus` not empty, a multiple of `d * d` entries, each finite
//! (else `invalid("kraus", ..)`); `choi` Hermitian with `D * D` entries (`check_hermitian`,
//! `"choi"`); `out` at least `D * D` entries (`check_room`, `"out"`); `work` at least `3 d * d`
//! (`ptm_from_kraus`) or `2 D * D` (`kraus_from_choi`) entries (`"work"`).
//!
//! Method (the tolerance factors of the fixture rows were measured for it,
//! `tools/oracle/mirror.py`; use `crate::matrix::{get, set}`, not indexing). Sums over `m`
//! run in the order of the operators.
//!
//! ```text
//! choi_from_kraus, superoperator_from_kraus: the formulas above, out starts at 0
//! ptm_from_kraus: for each b: P_b (Kronecker product of the digits) in work[0..dd],
//!   E(P_b) by the method of crate::channel::apply_kraus (work[dd..2dd] for K P_b, the sum
//!   in work[2dd..3dd]); for each a: R[a][b] = re(sum over k ascending of
//!   phi_k E(P_b)[k][pi(k)]) / d, with P_a |k> = phi_k |pi(k)> (as crate::bloch)
//! kraus_from_choi: eigenvalues lambda (ascending) and vectors V of choi
//!   (crate::eigen::eigen_lower, D x D; work: copy, V); c = crate::eigen::cutoff(D, max |lambda|);
//!   lambda below -c: invalid("choi", "is not completely positive");
//!   for k = D - 1 down to 0 with lambda_k > c: operator number n gets
//!   K_n[r][i] = sqrt(lambda_k) V[(i d + r)][k]; return the number of operators
//! ```

use crate::complex::Complex;
use crate::eigen::{cutoff, eigen_lower};
use crate::error::{
    Error, check_hermitian, check_room, check_values, finite_out, finite_out_real, invalid,
};
use crate::float::Float;
use crate::matrix::{get, get_real, prefix_mut, set, set_real};
use crate::types::MAX_DIM;

/// Convert Choi to a column-stacking superoperator by exact copies, leaving output tails untouched.
/// # Usage
/// `S[(j d+i) D+(l d+k)] = J[(k d+i) D+(l d+j)]`, `D=d*d`.
/// `1 <= d`, `d*d <= MAX_DIM`; input has exactly `d^4` finite entries, output at least that many.
/// # Errors
/// [`Error::InvalidInput`]: invalid `d`, then wrong length/nonfinite `choi`, then short `out`.
/// # Examples
/// ```
/// use ricemath_qinfo::{Complex, represent::superoperator_from_choi};
/// let mut out = [Complex::<f64>::zero()];
/// assert!(superoperator_from_choi(1, &[Complex::one()], &mut out).is_ok());
/// ```
/// # See also
/// [`choi_from_superoperator`].
///
/// [`choi_from_superoperator`] goes back. The start can be
/// [`choi_from_kraus`]. Read more about the method on English Wikipedia:
/// [Choi-Jamiolkowski
/// isomorphism](https://en.wikipedia.org/wiki/Choi%E2%80%93Jamio%C5%82kowski_isomorphism).
///
/// # References
///
/// Method: `docs/methods/represent.md#superoperator_from_choi`.
/// Kind: derived.
/// Complete.
///
/// Generic over `Float`: `f32` and `f64` both work; `f32` carries about 1e-7 relative rounding, so prefer `f64` when the result needs more digits.
/// Exact Choi and superoperator reshuffling preserves entries; trace-preservation and unitality defects are available separately.
///
pub fn superoperator_from_choi<T: Float>(
    d: usize,
    choi: &[Complex<T>],
    out: &mut [Complex<T>],
) -> Result<(), Error> {
    let block = block_len(d)?;
    check_values("choi", choi, block * block)?;
    check_room("out", out.len(), block * block)?;
    for row in 0..block {
        for col in 0..block {
            let source = (col % d * d + row % d) * block + col / d * d + row / d;
            set(out, row * block + col, get(choi, source));
        }
    }
    Ok(())
}
/// Convert a column-stacking superoperator to Choi by exact copies, leaving output tails untouched.
/// # Usage
/// Inverse of [`superoperator_from_choi`], with the same input and output requirements.
/// # Errors
/// [`Error::InvalidInput`]: invalid `d`, then wrong length/nonfinite `superop`, then short `out`.
/// # Examples
/// ```
/// use ricemath_qinfo::{Complex, represent::choi_from_superoperator};
/// let mut out = [Complex::<f32>::zero()];
/// assert!(choi_from_superoperator(1, &[Complex::one()], &mut out).is_ok());
/// ```
/// # See also
/// [`superoperator_from_choi`], [`choi_from_kraus`].
///
/// Use it with [`superoperator_from_kraus`] to get the Choi form.
/// Then you can use [`kraus_from_choi`]. Read more about the method on
/// English Wikipedia: [Choi-Jamiolkowski
/// isomorphism](https://en.wikipedia.org/wiki/Choi%E2%80%93Jamio%C5%82kowski_isomorphism).
///
/// # References
///
/// Method: `docs/methods/represent.md#choi_from_superoperator`.
/// Kind: derived.
/// Complete.
pub fn choi_from_superoperator<T: Float>(
    d: usize,
    superop: &[Complex<T>],
    out: &mut [Complex<T>],
) -> Result<(), Error> {
    let block = block_len(d)?;
    check_values("superop", superop, block * block)?;
    // Reshuffling is its own inverse; validate the input under its public argument name.
    superoperator_from_choi(d, superop, out)
}
fn choi_defect<T: Float>(d: usize, choi: &[Complex<T>], unital: bool) -> Result<T, Error> {
    let block = block_len(d)?;
    check_values("choi", choi, block * block)?;
    let mut defect = T::ZERO;
    for i in 0..d {
        for j in 0..d {
            let mut sum = Complex::<T>::zero();
            for k in 0..d {
                let at = if unital {
                    (k * d + i) * block + k * d + j
                } else {
                    (i * d + k) * block + j * d + k
                };
                sum = sum + get(choi, at);
            }
            if i == j {
                sum = sum - Complex::one();
            }
            defect = defect.max(sum.abs());
        }
    }
    Ok(defect)
}
/// Maximum entry magnitude of the output partial trace of Choi minus identity.
/// # Usage
/// Returns `max_ij |sum_k J[(i d+k) D+(j d+k)] - delta_ij|`, summing ascending `k`.
/// Input has exactly `d^4` finite entries. No Hermitian or positivity check is made.
/// # Errors
/// [`Error::InvalidInput`]: invalid `d`, then wrong length or nonfinite `choi`.
/// # Examples
/// ```
/// # use ricemath_qinfo::{Complex, represent::trace_preserving_defect};
/// assert!(trace_preserving_defect(1, &[Complex::<f64>::one()]).unwrap() <= f64::EPSILON);
/// ```
/// # See also
/// [`unital_defect`], [`choi_from_kraus`].
///
/// Check it after [`choi_from_kraus`].
/// [`unital_defect`] checks the other property. Read more about the method on
/// English Wikipedia: [trace preserving](https://en.wikipedia.org/wiki/Quantum_operation).
///
/// # References
///
/// Method: `docs/methods/represent.md#trace_preserving_defect`.
/// Kind: definition.
/// Complete.
///
/// Generic over `Float`: `f32` and `f64` both work; `f32` carries about 1e-7 relative rounding, so prefer `f64` when the result needs more digits.
pub fn trace_preserving_defect<T: Float>(d: usize, choi: &[Complex<T>]) -> Result<T, Error> {
    choi_defect(d, choi, false)
}
/// Maximum entry magnitude of the input partial trace of Choi minus identity.
/// # Usage
/// Returns `max_kl |sum_i J[(i d+k) D+(i d+l)] - delta_kl|`, summing ascending `i`.
/// Input has exactly `d^4` finite entries. No Hermitian or positivity check is made.
/// # Errors
/// [`Error::InvalidInput`]: invalid `d`, then wrong length or nonfinite `choi`.
/// # Examples
/// ```
/// # use ricemath_qinfo::{Complex, represent::unital_defect};
/// assert!(unital_defect(1, &[Complex::<f32>::one()]).unwrap() <= f32::EPSILON);
/// ```
/// # See also
/// [`trace_preserving_defect`], [`choi_from_kraus`].
///
/// Use it with [`trace_preserving_defect`]. A
/// [`depolarize`](crate::channel::depolarize) channel is unital, and amplitude damping is not. Read more
/// about the method on English Wikipedia:
/// [unital](https://en.wikipedia.org/wiki/Quantum_operation).
///
/// # References
///
/// Method: `docs/methods/represent.md#unital_defect`.
/// Kind: definition.
/// Complete.
pub fn unital_defect<T: Float>(d: usize, choi: &[Complex<T>]) -> Result<T, Error> {
    choi_defect(d, choi, true)
}
fn block_len(d: usize) -> Result<usize, Error> {
    let block = d.saturating_mul(d);
    if d >= 1 && block <= MAX_DIM {
        Ok(block)
    } else {
        Err(invalid(
            "d",
            "must be at least 1 and d * d must be at most MAX_DIM",
        ))
    }
}

fn check_kraus<T: Float>(block: usize, kraus: &[Complex<T>]) -> Result<(), Error> {
    if kraus.is_empty() || kraus.len() % block != 0 {
        return Err(invalid(
            "kraus",
            "must contain a nonempty multiple of d*d entries",
        ));
    }
    check_values("kraus", kraus, kraus.len())
}

fn zero<T: Float>(a: &mut [Complex<T>], n: usize) {
    for i in 0..n {
        set(a, i, Complex::zero());
    }
}

fn prepare<T: Float>(
    d: usize,
    kraus: &[Complex<T>],
    out: &mut [Complex<T>],
) -> Result<usize, Error> {
    let block = block_len(d)?;
    check_kraus(block, kraus)?;
    let wide = block * block;
    check_room("out", out.len(), wide)?;
    zero(out, wide);
    Ok(block)
}

fn pow4(exp: usize) -> usize {
    let mut p = 1usize;
    for _ in 0..exp {
        p *= 4;
    }
    p
}

fn pauli_factor<T: Float>(digit: usize, row_bit: usize, col_bit: usize) -> Complex<T> {
    let diff = row_bit != col_bit;
    match (digit, diff, row_bit) {
        (0, false, _) | (1, true, _) | (3, false, 0) => Complex::one(),
        (2, true, 0) => Complex::new(T::ZERO, -T::ONE),
        (2, true, _) => Complex::new(T::ZERO, T::ONE),
        (3, false, _) => Complex::real(-T::ONE),
        _ => Complex::zero(),
    }
}

fn pauli_product<T: Float>(n: usize, index: usize, row: usize, col: usize) -> Complex<T> {
    let mut z = Complex::<T>::one();
    for q in 0..n {
        let shift = n - 1 - q;
        let digit = (index / pow4(shift)) % 4;
        let row_bit = (row >> shift) & 1;
        let col_bit = (col >> shift) & 1;
        z = z * pauli_factor(digit, row_bit, col_bit);
    }
    z
}

fn write_pauli<T: Float>(n: usize, index: usize, d: usize, out: &mut [Complex<T>]) {
    for row in 0..d {
        for col in 0..d {
            set(out, row * d + col, pauli_product(n, index, row, col));
        }
    }
}

fn phase<T: Float>(digit: usize, bit: usize) -> Complex<T> {
    match (digit, bit) {
        (2, 0) => Complex::new(T::ZERO, T::ONE),
        (2, _) => Complex::new(T::ZERO, -T::ONE),
        (3, 1) => Complex::real(-T::ONE),
        _ => Complex::one(),
    }
}

fn pauli_image<T: Float>(n: usize, index: usize, k: usize) -> (Complex<T>, usize) {
    let mut phi = Complex::<T>::one();
    let mut pi = k;
    for q in 0..n {
        let shift = n - 1 - q;
        let digit = (index / pow4(shift)) % 4;
        if digit == 1 || digit == 2 {
            pi ^= 1_usize << shift;
        }
        phi = phi * phase(digit, (k >> shift) & 1);
    }
    (phi, pi)
}

fn pauli_trace<T: Float>(n: usize, index: usize, d: usize, image: &[Complex<T>]) -> T {
    let mut sum = Complex::<T>::zero();
    for k in 0..d {
        let (phi, pi) = pauli_image(n, index, k);
        sum = sum + phi * get(image, k * d + pi);
    }
    sum.re / T::from_usize(d)
}

fn mul_into<T: Float>(
    d: usize,
    kraus: &[Complex<T>],
    base: usize,
    left: &[Complex<T>],
    prod: &mut [Complex<T>],
) {
    for i in 0..d {
        for j in 0..d {
            let mut sum = Complex::<T>::zero();
            for k in 0..d {
                sum = sum + get(kraus, base + i * d + k) * get(left, k * d + j);
            }
            set(prod, i * d + j, sum);
        }
    }
}

fn accum_conj<T: Float>(
    d: usize,
    kraus: &[Complex<T>],
    base: usize,
    prod: &[Complex<T>],
    image: &mut [Complex<T>],
) {
    for i in 0..d {
        for j in 0..d {
            let mut sum = Complex::<T>::zero();
            for l in 0..d {
                sum = sum + get(prod, i * d + l) * get(kraus, base + j * d + l).conj();
            }
            set(image, i * d + j, get(image, i * d + j) + sum);
        }
    }
}

fn apply_ops<T: Float>(
    d: usize,
    kraus: &[Complex<T>],
    left: &[Complex<T>],
    prod: &mut [Complex<T>],
    image: &mut [Complex<T>],
) {
    let block = d * d;
    for m in 0..kraus.len() / block {
        mul_into(d, kraus, m * block, left, prod);
        accum_conj(d, kraus, m * block, prod, image);
    }
}

fn add_choi<T: Float>(d: usize, block: usize, kraus: &[Complex<T>], out: &mut [Complex<T>]) {
    for m in 0..kraus.len() / block {
        for i in 0..d {
            for k in 0..d {
                for j in 0..d {
                    for l in 0..d {
                        let at = (i * d + k) * block + (j * d + l);
                        let term = get(kraus, m * block + k * d + i)
                            * get(kraus, m * block + l * d + j).conj();
                        set(out, at, get(out, at) + term);
                    }
                }
            }
        }
    }
}

fn add_super<T: Float>(d: usize, block: usize, kraus: &[Complex<T>], out: &mut [Complex<T>]) {
    for m in 0..kraus.len() / block {
        for j in 0..d {
            for i in 0..d {
                for l in 0..d {
                    for k in 0..d {
                        let at = (j * d + i) * block + (l * d + k);
                        let term = get(kraus, m * block + j * d + l).conj()
                            * get(kraus, m * block + i * d + k);
                        set(out, at, get(out, at) + term);
                    }
                }
            }
        }
    }
}

fn max_abs<T: Float>(values: &[T], n: usize) -> T {
    let mut top = T::ZERO;
    for i in 0..n {
        top = top.max(get_real(values, i).abs());
    }
    top
}

fn reject_negative<T: Float>(values: &[T], n: usize, limit: T) -> Result<(), Error> {
    for i in 0..n {
        if get_real(values, i) < -limit {
            return Err(invalid("choi", "is not completely positive"));
        }
    }
    Ok(())
}

fn write_one<T: Float>(
    d: usize,
    block: usize,
    column: usize,
    scale: T,
    vectors: &[Complex<T>],
    n: usize,
    out: &mut [Complex<T>],
) {
    for i in 0..d {
        for r in 0..d {
            let v = get(vectors, (i * d + r) * block + column);
            set(out, n * d * d + r * d + i, v.scale(scale));
        }
    }
}

fn write_ops<T: Float>(
    d: usize,
    block: usize,
    values: &[T],
    vectors: &[Complex<T>],
    limit: T,
    out: &mut [Complex<T>],
) -> usize {
    let mut n = 0usize;
    for column in (0..block).rev() {
        let lambda = get_real(values, column);
        if lambda > limit {
            write_one(d, block, column, lambda.sqrt(), vectors, n, out);
            n += 1;
        }
    }
    n
}

fn one_column<T: Float>(
    n: usize,
    b: usize,
    d: usize,
    kraus: &[Complex<T>],
    out: &mut [T],
    work: &mut [Complex<T>],
) {
    let block = d * d;
    let (pauli, rest) = work.split_at_mut(block);
    let (prod, image) = rest.split_at_mut(block);
    write_pauli(n, b, d, pauli);
    zero(image, block);
    apply_ops(d, kraus, pauli, prod, image);
    for a in 0..block {
        set_real(out, a * block + b, pauli_trace(n, a, d, image));
    }
}

/// Choi matrix `J[(i d + k) D + (j d + l)] = sum_m K_m[k][i] conj(K_m[l][j])` with `D = d^2`.
///
/// # Usage
/// Use to study a channel through its Choi matrix; use [`superoperator_from_kraus`] to
/// apply it to column-stacked matrices. `d >= 1` and `d * d <= MAX_DIM`.
/// `kraus` is a nonempty sequence of finite, dimensionless, row-major `d * d` blocks;
/// `out` needs at least `d^4` complex entries and is overwritten.
/// The Choi convention is `sum_ij |i><j| x E(|i><j|)`, with no division by `d`.
/// Do not normalize its trace to 1 for conversion back; trace preservation is not checked.
///
/// # Errors
/// [`Error::InvalidInput`] names `"d"` when `d < 1` or `d * d > MAX_DIM`; `"kraus"`
/// for an empty slice, incomplete block, or nonfinite entry; `"out"` for fewer than
/// `d^4` entries.
///
/// # Examples
/// ```
/// use ricemath_qinfo::choi_from_kraus;
/// use ricemath_qinfo::Complex;
/// // Identity qubit channel: the Choi trace is d, not 1.
/// let z = Complex::<f64>::zero();
/// let kraus = [Complex::one(), z, z, Complex::one()];
/// let mut out = [z; 16];
/// choi_from_kraus(2, &kraus, &mut out)?;
/// assert_eq!(out[3].re.to_bits(), 1.0_f64.to_bits());
/// let trace: f64 = (0..4).map(|i| out[5 * i].re).sum();
/// assert_eq!(trace.to_bits(), 2.0_f64.to_bits());
/// # Ok::<(), ricemath_qinfo::Error>(())
/// ```
///
/// # See also
/// [`kraus_from_choi`] converts back; [`superoperator_from_kraus`] uses column stacking;
/// [`ptm_from_kraus`] uses a Pauli basis.
///
/// [`kraus_from_choi`] goes back.
/// [`superoperator_from_choi`] and
/// [`trace_preserving_defect`] work on the same table. Read more
/// about the method on English Wikipedia: [Choi
/// matrix](https://en.wikipedia.org/wiki/Choi%E2%80%93Jamio%C5%82kowski_isomorphism).
///
/// # References
///
/// Method: `docs/methods/represent.md#choi_from_kraus`.
/// Kind: definition.
/// Complete.
///
/// Generic over `Float`: `f32` and `f64` both work; `f32` carries about 1e-7 relative rounding, so prefer `f64` when the result needs more digits.
pub fn choi_from_kraus<T: Float>(
    d: usize,
    kraus: &[Complex<T>],
    out: &mut [Complex<T>],
) -> Result<(), Error> {
    let block = prepare(d, kraus, out)?;
    add_choi(d, block, kraus, out);
    Ok(())
}

/// Superoperator `S[(j d + i) D + (l d + k)] = sum_m conj(K_m[j][l]) K_m[i][k]` (`D = d^2`).
///
/// # Usage
/// Use to represent `vec(E(X)) = S vec(X)`; use [`choi_from_kraus`] for a Choi matrix.
/// `d >= 1` and `d * d <= MAX_DIM`; `kraus` is a nonempty sequence of finite,
/// dimensionless, row-major `d * d` blocks. `out` needs at least `d^4` complex entries
/// and is overwritten. Trace preservation is not checked.
/// Although matrices are stored row-major, vectorization stacks columns:
/// `vec(X)[j * d + i] = X[i][j]`. Do not flatten rows when applying `S`.
///
/// # Errors
/// [`Error::InvalidInput`] names `"d"` when `d < 1` or `d * d > MAX_DIM`; `"kraus"`
/// for an empty slice, incomplete block, or nonfinite entry; `"out"` for fewer than
/// `d^4` entries.
///
/// # Examples
/// ```
/// use ricemath_qinfo::superoperator_from_kraus;
/// use ricemath_qinfo::Complex;
/// // A Pauli Z channel reverses the off-diagonal entries of a qubit state.
/// let z = Complex::<f64>::zero();
/// let kraus = [Complex::one(), z, z, Complex::real(-1.0)];
/// let mut out = [z; 16];
/// superoperator_from_kraus(2, &kraus, &mut out)?;
/// assert_eq!(out[5].re.to_bits(), (-1.0_f64).to_bits());
/// assert_eq!(out[15].re.to_bits(), 1.0_f64.to_bits());
/// # Ok::<(), ricemath_qinfo::Error>(())
/// ```
///
/// # See also
/// [`choi_from_kraus`] builds the Choi matrix; [`ptm_from_kraus`] uses a Pauli basis;
/// [`apply_kraus`](crate::channel::apply_kraus) applies the channel directly.
///
/// [`apply_kraus`](crate::channel::apply_kraus) gives the same result without this table.
/// [`superoperator_from_choi`] gets the same table from the Choi
/// matrix. Read more about the method on English Wikipedia:
/// [superoperator](https://en.wikipedia.org/wiki/Quantum_operation).
///
/// # References
///
/// Method: `docs/methods/represent.md#superoperator_from_kraus`.
/// Kind: definition.
/// Complete.
///
/// Generic over `Float`: `f32` and `f64` both work; `f32` carries about 1e-7 relative rounding, so prefer `f64` when the result needs more digits.
pub fn superoperator_from_kraus<T: Float>(
    d: usize,
    kraus: &[Complex<T>],
    out: &mut [Complex<T>],
) -> Result<(), Error> {
    let block = prepare(d, kraus, out)?;
    add_super(d, block, kraus, out);
    Ok(())
}

/// Pauli transfer matrix `R[a][b] = (1/d) re Tr(P_a E(P_b))` for `n` qubits, `d = 2^n`.
///
/// # Usage
/// Use for a real channel matrix in the Pauli basis; use [`superoperator_from_kraus`]
/// for a general dimension. `n_qubits` is in `1..=3`, with `d = 2^n_qubits`.
/// `kraus` is a nonempty sequence of finite, dimensionless, row-major `d * d` blocks.
/// `out` needs at least `d^4` real entries; `work` needs `3 * d * d` complex entries;
/// both are overwritten. Base-4 Pauli digits are I, X, Y, Z, first qubit most significant.
/// Do not change that ordering or omit the `1/d` normalization in interpreting the matrix.
/// Trace preservation is not checked.
///
/// # Errors
/// [`Error::InvalidInput`] names `"n_qubits"` outside `1..=3`; `"kraus"` for an empty
/// slice, incomplete `d * d` block, or nonfinite entry; `"out"` for fewer than `d^4`
/// real entries; `"work"` for fewer than `3 * d * d` complex entries.
///
/// # Examples
/// ```
/// use ricemath_qinfo::ptm_from_kraus;
/// use ricemath_qinfo::Complex;
/// let kraus = [Complex::<f64>::one(), Complex::zero(), Complex::zero(), Complex::one()];
/// let mut out = [0.0; 16];
/// let mut work = [Complex::zero(); 12];
/// ptm_from_kraus(1, &kraus, &mut out, &mut work)?;
/// assert_eq!(out[0].to_bits(), 1.0_f64.to_bits());
/// # Ok::<(), ricemath_qinfo::Error>(())
/// ```
///
/// # See also
/// [`superoperator_from_kraus`] uses column stacking; [`choi_from_kraus`] builds the Choi matrix.
///
/// Get the operators from [`qubit_channel_kraus`](crate::channel::qubit_channel_kraus). For another view of
/// the same channel use [`choi_from_kraus`]. Read more about the method on
/// English Wikipedia: [Pauli transfer
/// matrix](https://en.wikipedia.org/wiki/Quantum_process_tomography).
///
/// # References
///
/// Method: `docs/methods/represent.md#ptm_from_kraus`.
/// Kind: definition.
/// Complete.
///
/// Generic over `Float`: `f32` and `f64` both work; `f32` carries about 1e-7 relative rounding, so prefer `f64` when the result needs more digits.
pub fn ptm_from_kraus<T: Float>(
    n_qubits: usize,
    kraus: &[Complex<T>],
    out: &mut [T],
    work: &mut [Complex<T>],
) -> Result<(), Error> {
    if !(1..=3).contains(&n_qubits) {
        return Err(invalid("n_qubits", "must be in 1 ..= 3"));
    }
    let d = 1_usize << n_qubits;
    let block = d * d;
    check_kraus(block, kraus)?;
    check_room("out", out.len(), block * block)?;
    check_room("work", work.len(), 3 * block)?;
    for b in 0..block {
        one_column(n_qubits, b, d, kraus, out, work);
    }
    finite_out_real("kraus", out, block * block)?;
    Ok(())
}

/// Kraus operators from the eigen decomposition of a Choi matrix of dimension `D = d^2`.
///
/// # Usage
/// Use to recover Kraus operators from a Choi matrix; use [`choi_from_kraus`] to convert back.
/// `d >= 1` and `D = d * d <= MAX_DIM`; `choi` has exactly `D * D` finite,
/// dimensionless, row-major Hermitian entries in the unnormalized Choi convention.
/// Eigenvalues at most `c = 8 D eps max |lambda|` are discarded; values below `-c` fail.
/// `out` needs `D * D` complex entries and `work` needs `2 * D * D`; work is overwritten.
/// The returned count selects the valid `d * d` output blocks, largest eigenvalue first.
/// Do not assume unique Kraus operators or use the unused output tail; trace preservation
/// is not checked. A zero Choi matrix returns zero operators.
///
/// # Errors
/// [`Error::InvalidInput`] names `"d"` when `d < 1` or `d * d > MAX_DIM`; `"choi"` for a
/// wrong length, nonfinite entry, non-Hermitian matrix, or eigenvalue below `-c`;
/// `"out"` for fewer than `D * D` entries; `"work"` for fewer than `2 * D * D` entries.
/// [`Error::NoValue`] means the eigen iteration did not converge.
///
/// # Examples
/// ```
/// use ricemath_qinfo::kraus_from_choi;
/// use ricemath_qinfo::Complex;
/// // Recover the single operator of the identity qubit channel.
/// let z = Complex::<f64>::zero();
/// let mut choi = [z; 16];
/// for i in [0, 3, 12, 15] { choi[i] = Complex::one(); }
/// let mut out = [z; 16];
/// let mut work = [z; 32];
/// let n = kraus_from_choi(2, &choi, &mut out, &mut work)?;
/// assert_eq!(n, 1);
/// let norm_squared: f64 = out[..4].iter().map(|k| k.norm_sqr()).sum();
/// assert!((norm_squared - 2.0).abs() <= 32.0 * f64::EPSILON * 2.0);
/// # Ok::<(), ricemath_qinfo::Error>(())
/// ```
///
/// # See also
/// [`choi_from_kraus`] converts back; [`apply_kraus`](crate::channel::apply_kraus) applies the recovered blocks.
///
/// It undoes [`choi_from_kraus`]. Pass the operators to
/// [`apply_kraus`](crate::channel::apply_kraus). It uses [`hermitian_eigen`](crate::eigen::hermitian_eigen). Read
/// more about the method on English Wikipedia: [Choi
/// matrix](https://en.wikipedia.org/wiki/Choi%E2%80%93Jamio%C5%82kowski_isomorphism).
///
/// # References
///
/// Method: `docs/methods/represent.md#kraus_from_choi`.
/// Kind: derived.
/// Complete.
///
/// Generic over `Float`: `f32` and `f64` both work; `f32` carries about 1e-7 relative rounding, so prefer `f64` when the result needs more digits.
pub fn kraus_from_choi<T: Float>(
    d: usize,
    choi: &[Complex<T>],
    out: &mut [Complex<T>],
    work: &mut [Complex<T>],
) -> Result<usize, Error> {
    let block = block_len(d)?;
    let wide = block * block;
    check_hermitian("choi", block, choi)?;
    check_room("out", out.len(), wide)?;
    check_room("work", work.len(), 2 * wide)?;
    let mut buf = [T::ZERO; MAX_DIM];
    let values = prefix_mut("d", &mut buf, block)?;
    let (copy, rest) = work.split_at_mut(wide);
    let vectors = prefix_mut("work", rest, wide)?;
    eigen_lower(block, choi, values, Some(&mut *vectors), copy)?;
    let limit = cutoff(block, max_abs(values, block));
    reject_negative(values, block, limit)?;
    Ok(write_ops(d, block, values, vectors, limit, out))
}
fn dilation_kraus<T: Float>(d: usize, kraus: &[Complex<T>]) -> Result<usize, Error> {
    crate::error::check_dim("d", d)?;
    check_kraus(d * d, kraus)?;
    let n = kraus.len() / (d * d);
    crate::error::check_dim("kraus", d.saturating_mul(n))?;
    Ok(n)
}
/// Writes `V[(i n + m) d + j] = K_m[i d + j]`, returning the operator count `n`.
/// Positive `d n <= MAX_DIM`; finite nonempty Kraus blocks; `out` needs `n d^2` entries.
/// # Usage
/// Pack consecutive Kraus blocks into a system-major dilation matrix.
/// Reserve one output entry per Kraus entry; trace preservation is not checked.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid `d`, `kraus`, or short `out`, in order.
/// # Examples
/// ```
/// use ricemath_qinfo::{Complex, represent::stinespring_from_kraus};
/// let mut v = [Complex::<f64>::zero(); 1];
/// assert_eq!(stinespring_from_kraus(1, &[Complex::one()], &mut v).unwrap(), 1);
/// ```
///
/// # See also
/// [`kraus_from_stinespring`].
///
/// [`kraus_from_stinespring`] takes them out again.
/// [`complementary_channel`] tells what the dropped part learns. Read
/// more about the method on English Wikipedia: [Stinespring
/// dilation](https://en.wikipedia.org/wiki/Stinespring_dilation_theorem).
///
/// # References
///
/// Method: `docs/methods/represent.md#stinespring_from_kraus`.
/// Kind: definition.
/// Complete.
///
/// Generic over `Float`: `f32` and `f64` both work; `f32` carries about 1e-7 relative rounding, so prefer `f64` when the result needs more digits.
/// System-major Stinespring dilation packs Kraus blocks; the inverse extraction recovers the Kraus operators, and the complementary channel gives the environment output.
///
pub fn stinespring_from_kraus<T: Float>(
    d: usize,
    kraus: &[Complex<T>],
    out: &mut [Complex<T>],
) -> Result<usize, Error> {
    let n = dilation_kraus(d, kraus)?;
    check_room("out", out.len(), kraus.len())?;
    for (at, z) in kraus.iter().enumerate() {
        let (m, ij) = (at / (d * d), at % (d * d));
        set(out, (ij / d * n + m) * d + ij % d, *z);
    }
    Ok(n)
}
/// Extracts `n` Kraus blocks from the system-major `(d n) x d` matrix `v`.
/// Positive `d n <= MAX_DIM`; `v` has `n d^2` finite entries; `out` needs `n d^2` entries.
/// # Usage
/// Recover Kraus blocks from a system-major dilation with environment dimension `n`.
/// Reserve `n * d * d` output entries; the isometry condition is not checked.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid `d`, `n`, `v`, or short `out`, in order.
/// # Examples
/// ```
/// use ricemath_qinfo::{Complex, represent::kraus_from_stinespring};
/// let mut k = [Complex::<f64>::zero(); 1];
/// kraus_from_stinespring(1, 1, &[Complex::one()], &mut k).unwrap();
/// ```
///
/// # See also
/// [`stinespring_from_kraus`].
///
/// It undoes [`stinespring_from_kraus`]. Pass the result to
/// [`apply_kraus`](crate::channel::apply_kraus). Read more about the method on English Wikipedia:
/// [Stinespring dilation theorem](https://en.wikipedia.org/wiki/Stinespring_dilation_theorem).
///
/// # References
///
/// Method: `docs/methods/represent.md#kraus_from_stinespring`.
/// Kind: definition.
/// Complete.
///
/// Generic over `Float`: `f32` and `f64` both work; `f32` carries about 1e-7 relative rounding, so prefer `f64` when the result needs more digits.
pub fn kraus_from_stinespring<T: Float>(
    d: usize,
    n: usize,
    v: &[Complex<T>],
    out: &mut [Complex<T>],
) -> Result<(), Error> {
    crate::error::check_dim("d", d)?;
    crate::error::check_dim("n", d.saturating_mul(n))?;
    check_values("v", v, n * d * d)?;
    check_room("out", out.len(), v.len())?;
    for at in 0..v.len() {
        let (m, ij) = (at / (d * d), at % (d * d));
        set(out, at, get(v, (ij / d * n + m) * d + ij % d));
    }
    Ok(())
}
/// Computes `out[m n + l] = Tr(K_m rho K_l^dagger)`, returning `n`.
/// Kraus dimensions obey [`stinespring_from_kraus`]; `rho` is any `d^2` finite entries.
/// `out` needs `n^2` entries and `work` needs `n d^2`; tails are untouched.
/// # Usage
/// Compute the environment output for the supplied Kraus representation.
/// Reserve `n * n` output and `n * d * d` workspace entries for `n` operators.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid arguments, in signature order.
/// # Examples
/// ```
/// use ricemath_qinfo::{Complex, represent::complementary_channel};
/// let mut out = [Complex::<f64>::zero(); 1];
/// let mut work = out;
/// assert_eq!(complementary_channel(1, &[Complex::one()], &[Complex::one()], &mut out, &mut work).unwrap(), 1);
/// ```
///
/// # See also
/// [`stinespring_from_kraus`].
///
/// It uses the same operators as [`apply_kraus`](crate::channel::apply_kraus). See
/// [`stinespring_from_kraus`] for the larger-system picture. Read
/// more about the method on English Wikipedia: [complementary
/// channel](https://en.wikipedia.org/wiki/Quantum_channel).
///
/// # References
///
/// Method: `docs/methods/represent.md#complementary_channel`.
/// Kind: definition.
/// Complete.
///
/// Generic over `Float`: `f32` and `f64` both work; `f32` carries about 1e-7 relative rounding, so prefer `f64` when the result needs more digits.
pub fn complementary_channel<T: Float>(
    d: usize,
    kraus: &[Complex<T>],
    rho: &[Complex<T>],
    out: &mut [Complex<T>],
    work: &mut [Complex<T>],
) -> Result<usize, Error> {
    let n = dilation_kraus(d, kraus)?;
    check_values("rho", rho, d * d)?;
    check_room("out", out.len(), n * n)?;
    check_room("work", work.len(), kraus.len())?;
    for m in 0..n {
        for i in 0..d {
            for j in 0..d {
                let mut sum = Complex::zero();
                for k in 0..d {
                    sum = sum + get(kraus, m * d * d + i * d + k) * get(rho, k * d + j);
                }
                set(work, m * d * d + i * d + j, sum);
            }
        }
        for l in 0..n {
            let mut sum = Complex::zero();
            for ij in 0..d * d {
                sum = sum + get(work, m * d * d + ij) * get(kraus, l * d * d + ij).conj();
            }
            set(out, m * n + l, sum);
        }
    }
    finite_out("kraus", out, n * n)?;
    Ok(n)
}
