//! The Kraus operators of common qubit channels, the action of a channel in Kraus form, and
//! the depolarizing channel of any dimension.
//!
//! Status: implemented. Row `QUBIT-CHANNELS-AND-KRAUS-ACTION` writes this module and its test file
//! `tests/channel.rs`, and sets `status: implemented` in `spec/channel.yaml`.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn qubit_channel_kraus<T: Float>(channel: QubitChannel, p: T, out: &mut [Complex<T>]) -> Result<usize, Error>
//! pub fn apply_kraus<T: Float>(d: usize, kraus: &[Complex<T>], rho: &[Complex<T>], out: &mut [Complex<T>], work: &mut [Complex<T>]) -> Result<(), Error>
//! pub fn depolarize<T: Float>(d: usize, p: T, rho: &[Complex<T>], out: &mut [Complex<T>]) -> Result<(), Error>
//! ```
//!
//! Also here, with their own spec `spec/pauli_channels.yaml` and test `tests/pauli_channels.rs`:
//!
//! ```text
//! pub fn pauli_channel_kraus<T: Float>(px: T, py: T, pz: T, out: &mut [Complex<T>]) -> Result<usize, Error>
//! pub fn generalized_amplitude_damping_kraus<T: Float>(gamma: T, p: T, out: &mut [Complex<T>]) -> Result<usize, Error>
//! ```
//!
//! Both write 4 operators of dimension 2 and return 4. Each argument is finite in `[0, 1]`
//! (`"px"`, `"py"`, `"pz"`, `"gamma"`, `"p"`); `((1 - px) - py) - pz` below 0 is `"pz"`; then
//! `out` holds at least 16 entries (`"out"`). With `g = gamma`:
//!
//! ```text
//! Pauli: sqrt(((1 - px) - py) - pz) I, sqrt(px) X, sqrt(py) Y, sqrt(pz) Z
//! GAD:   sqrt(p) [[1, 0], [0, sqrt(1 - g)]], sqrt(p) [[0, sqrt(g)], [0, 0]],
//!        sqrt(1 - p) [[sqrt(1 - g), 0], [0, 1]], sqrt(1 - p) [[0, 0], [sqrt(g), 0]]
//! ```
//!
//! Layout: a set of `n` Kraus operators of dimension `d` is one slice of `n d^2` entries,
//! operator `m` at `m d^2 ..`, each row-major. `qubit_channel_kraus` writes 2 operators (4 for
//! `Depolarizing`) and returns their number.
//!
//! Inputs, checked first in the order of the arguments (helpers of `crate::error`): `p` finite
//! in `[0, 1]` (else `invalid("p", ..)`); `d` in `1..=MAX_DIM` (`check_dim`, `"d"`); `kraus` not
//! empty, a multiple of `d * d` entries, each finite (else `invalid("kraus", ..)`); `rho`
//! `d * d` finite entries (`check_values`, `"rho"`; not checked for Hermitian: a channel acts
//! on any operator); `out` at least 16 entries (`qubit_channel_kraus`) or `d * d` entries
//! (`check_room`, `"out"`); `work` at least `d * d` entries (`"work"`).
//!
//! Method (the tolerance factors of the fixture rows were measured for it,
//! `tools/oracle/mirror.py`; use `crate::matrix::{get, set}`, not indexing). Products
//! `(XY)_ij = sum_k X_ik Y_kj` with `k` ascending; `X = [[0,1],[1,0]]`, `Y = [[0,-i],[i,0]]`,
//! `Z = [[1,0],[0,-1]]`.
//!
//! ```text
//! BitFlip, PhaseFlip, BitPhaseFlip: sqrt(1 - p) I, sqrt(p) X (Z, Y)
//! Depolarizing:      sqrt(1 - 0.75 p) I, q X, q Y, q Z with q = sqrt(0.25 p)
//! AmplitudeDamping:  [[1, 0], [0, sqrt(1 - p)]], [[0, sqrt(p)], [0, 0]]
//! PhaseDamping:      [[1, 0], [0, sqrt(1 - p)]], [[0, 0], [0, sqrt(p)]]
//! apply_kraus:  out = 0; for each operator K (in order): work = K rho;
//!               out_ij = out_ij + sum_l work_il conj(K_jl)   (l ascending)
//! depolarize:   t = sum_i rho_ii (complex, ascending); f = t (p / d);
//!               out_ij = rho_ij (1 - p), plus f on the diagonal
//! ```

use crate::complex::Complex;
use crate::error::{Error, check_dim, check_room, check_values, invalid};
use crate::float::Float;
use crate::matrix::{get, set};
use crate::types::QubitChannel;

fn check_p<T: Float>(p: T) -> Result<(), Error> {
    if !p.is_finite() || p < T::ZERO || p > T::ONE {
        return Err(invalid("p", "must be finite and in [0, 1]"));
    }
    Ok(())
}

/// Writes the four Kraus operators of the general Pauli channel
/// `(1 - px - py - pz) rho + px X rho X + py Y rho Y + pz Z rho Z` as row-major blocks:
/// `sqrt(((1 - px) - py) - pz) I, sqrt(px) X, sqrt(py) Y, sqrt(pz) Z`. Returns 4.
/// Only the first 16 entries of `out` are written.
///
/// # Errors
/// Returns [`Error::InvalidInput`], checked in this order: `px`, `py`, `pz` not finite in
/// `[0, 1]`; `((1 - px) - py) - pz` (in the type `T`) below 0, with the name `pz`; fewer than
/// 16 entries in `out`.
///
/// # Examples
/// ```
/// use ricemath_qinfo::Complex;
/// let mut out = [Complex::<f64>::zero(); 16];
/// let n = ricemath_qinfo::channel::pauli_channel_kraus(1.0, 0.0, 0.0, &mut out)?;
/// assert_eq!(n, 4); // The second operator is exactly X.
/// assert_eq!(out[5].re.to_bits(), 1.0_f64.to_bits());
/// # Ok::<(), ricemath_qinfo::Error>(())
/// ```
pub fn pauli_channel_kraus<T: Float>(
    px: T,
    py: T,
    pz: T,
    out: &mut [Complex<T>],
) -> Result<usize, Error> {
    for (name, value) in [("px", px), ("py", py), ("pz", pz)] {
        check_p(value).map_err(|_| invalid(name, "must be finite and in [0, 1]"))?;
    }
    let rest = ((T::ONE - px) - py) - pz;
    if rest < T::ZERO {
        return Err(invalid("pz", "px + py + pz must not be above 1"));
    }
    check_room("out", out.len(), 16)?;
    for i in 0..16 {
        set(out, i, Complex::zero());
    }
    let a = rest.sqrt();
    let b = px.sqrt();
    let c = py.sqrt();
    let d = pz.sqrt();
    set(out, 0, Complex::real(a));
    set(out, 3, Complex::real(a));
    set(out, 5, Complex::real(b));
    set(out, 6, Complex::real(b));
    set(out, 9, Complex::new(T::ZERO, -c));
    set(out, 10, Complex::new(T::ZERO, c));
    set(out, 12, Complex::real(d));
    set(out, 15, Complex::real(-d));
    Ok(4)
}

/// Writes the four Kraus operators of generalized amplitude damping with damping `gamma`
/// toward the fixed point `diag(p, 1 - p)`, as row-major blocks (`g = gamma`):
/// `sqrt(p) [[1, 0], [0, sqrt(1 - g)]]`, `sqrt(p) [[0, sqrt(g)], [0, 0]]`,
/// `sqrt(1 - p) [[sqrt(1 - g), 0], [0, 1]]`, `sqrt(1 - p) [[0, 0], [sqrt(g), 0]]`.
/// Returns 4. Only the first 16 entries of `out` are written.
///
/// # Errors
/// Returns [`Error::InvalidInput`], checked in this order: `gamma`, `p` not finite in
/// `[0, 1]`; fewer than 16 entries in `out`.
///
/// # Examples
/// ```
/// use ricemath_qinfo::Complex;
/// let mut out = [Complex::<f64>::zero(); 16];
/// let n = ricemath_qinfo::channel::generalized_amplitude_damping_kraus(0.0, 1.0, &mut out)?;
/// assert_eq!(n, 4); // No damping: the first operator is exactly I.
/// assert_eq!(out[3].re.to_bits(), 1.0_f64.to_bits());
/// # Ok::<(), ricemath_qinfo::Error>(())
/// ```
pub fn generalized_amplitude_damping_kraus<T: Float>(
    gamma: T,
    p: T,
    out: &mut [Complex<T>],
) -> Result<usize, Error> {
    check_p(gamma).map_err(|_| invalid("gamma", "must be finite and in [0, 1]"))?;
    check_p(p)?;
    check_room("out", out.len(), 16)?;
    for i in 0..16 {
        set(out, i, Complex::zero());
    }
    let u = p.sqrt();
    let v = (T::ONE - p).sqrt();
    let s = (T::ONE - gamma).sqrt();
    let t = gamma.sqrt();
    set(out, 0, Complex::real(u));
    set(out, 3, Complex::real(u * s));
    set(out, 5, Complex::real(u * t));
    set(out, 8, Complex::real(v * s));
    set(out, 11, Complex::real(v));
    set(out, 14, Complex::real(v * t));
    Ok(4)
}

/// Writes the Kraus operators specified in the module doc, in consecutive row-major blocks.
/// Flip channels use `sqrt(1-p) I, sqrt(p) P`; damping and depolarizing use the stated sets.
/// `p` must be finite in `[0, 1]`; `out` must hold at least 16 entries.
/// Returns 4 for depolarizing, 2 otherwise; only those operator blocks are written.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid `p` or insufficient `out`, in that order.
///
/// # Example
/// ```
/// use ricemath_qinfo::{Complex, QubitChannel};
/// let mut out = [Complex::<f64>::zero(); 16];
/// let n = ricemath_qinfo::channel::qubit_channel_kraus(QubitChannel::BitFlip, 0.0, &mut out)?;
/// assert_eq!(n, 2); // The first operator is exactly I, the second is zero.
/// assert_eq!(out[0].re.to_bits(), 1.0_f64.to_bits());
/// # Ok::<(), ricemath_qinfo::Error>(())
/// ```
pub fn qubit_channel_kraus<T: Float>(
    channel: QubitChannel,
    p: T,
    out: &mut [Complex<T>],
) -> Result<usize, Error> {
    check_p(p)?;
    check_room("out", out.len(), 16)?;
    let n = if channel == QubitChannel::Depolarizing {
        4
    } else {
        2
    };
    for i in 0..4 * n {
        set(out, i, Complex::zero());
    }
    let a = (T::ONE - p).sqrt();
    let b = p.sqrt();
    match channel {
        QubitChannel::BitFlip | QubitChannel::PhaseFlip | QubitChannel::BitPhaseFlip => {
            set(out, 0, Complex::real(a));
            set(out, 3, Complex::real(a));
            match channel {
                QubitChannel::PhaseFlip => {
                    set(out, 4, Complex::real(b));
                    set(out, 7, Complex::real(-b));
                }
                QubitChannel::BitPhaseFlip => {
                    set(out, 5, Complex::new(T::ZERO, -b));
                    set(out, 6, Complex::new(T::ZERO, b));
                }
                _ => {
                    set(out, 5, Complex::real(b));
                    set(out, 6, Complex::real(b));
                }
            }
        }
        QubitChannel::Depolarizing => {
            let c = (T::ONE - T::from_f64(0.75) * p).sqrt();
            let q = (T::from_f64(0.25) * p).sqrt();
            for i in [0, 3] {
                set(out, i, Complex::real(c));
            }
            for i in [5, 6, 12] {
                set(out, i, Complex::real(q));
            }
            set(out, 9, Complex::new(T::ZERO, -q));
            set(out, 10, Complex::new(T::ZERO, q));
            set(out, 15, Complex::real(-q));
        }
        QubitChannel::AmplitudeDamping | QubitChannel::PhaseDamping => {
            set(out, 0, Complex::one());
            set(out, 3, Complex::real(a));
            let i = if channel == QubitChannel::AmplitudeDamping {
                5
            } else {
                7
            };
            set(out, i, Complex::real(b));
        }
    }
    Ok(n)
}

/// Computes `sum K rho K^dagger` on any finite operator `rho`, using `work = K rho`.
/// `d` is in `1..=MAX_DIM`; `kraus` contains a nonempty multiple of `d*d` finite entries.
/// `rho` has exactly `d*d` finite entries; `out` and `work` each hold at least `d*d` entries.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid arguments, checked in signature order.
///
/// # Example
/// ```
/// use ricemath_qinfo::Complex;
/// let mut out = [Complex::<f64>::zero(); 1];
/// let mut work = out;
/// ricemath_qinfo::channel::apply_kraus(1, &[Complex::one()], &[Complex::real(2.0)], &mut out, &mut work)?;
/// assert_eq!(out[0].re.to_bits(), 2.0_f64.to_bits()); // Exact identity action.
/// # Ok::<(), ricemath_qinfo::Error>(())
/// ```
pub fn apply_kraus<T: Float>(
    d: usize,
    kraus: &[Complex<T>],
    rho: &[Complex<T>],
    out: &mut [Complex<T>],
    work: &mut [Complex<T>],
) -> Result<(), Error> {
    check_dim("d", d)?;
    let size = d * d;
    if kraus.is_empty() || kraus.len() % size != 0 {
        return Err(invalid(
            "kraus",
            "must contain a nonempty multiple of d*d entries",
        ));
    }
    check_values("kraus", kraus, kraus.len())?;
    check_values("rho", rho, size)?;
    check_room("out", out.len(), size)?;
    check_room("work", work.len(), size)?;
    for i in 0..size {
        set(out, i, Complex::zero());
    }
    for m in 0..kraus.len() / size {
        for i in 0..d {
            for j in 0..d {
                let mut sum = Complex::zero();
                for k in 0..d {
                    sum = sum + get(kraus, m * size + i * d + k) * get(rho, k * d + j);
                }
                set(work, i * d + j, sum);
            }
        }
        for i in 0..d {
            for j in 0..d {
                let mut sum = Complex::zero();
                for l in 0..d {
                    sum = sum + get(work, i * d + l) * get(kraus, m * size + j * d + l).conj();
                }
                set(out, i * d + j, get(out, i * d + j) + sum);
            }
        }
    }
    Ok(())
}

/// Computes `(1-p) rho + p Tr(rho) I/d`, with the complex trace summed in ascending order.
/// `d` is in `1..=MAX_DIM`, `p` is finite in `[0, 1]`, and `rho` has `d*d` finite entries.
/// `out` holds at least `d*d` entries. Hermiticity is not required.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid arguments, checked in signature order.
///
/// # Example
/// ```
/// use ricemath_qinfo::Complex;
/// let rho = [Complex::<f64>::real(2.0)];
/// let mut out = [Complex::zero()];
/// ricemath_qinfo::channel::depolarize(1, 1.0, &rho, &mut out)?;
/// assert_eq!(out[0].re.to_bits(), 2.0_f64.to_bits()); // Exact for this scalar.
/// # Ok::<(), ricemath_qinfo::Error>(())
/// ```
pub fn depolarize<T: Float>(
    d: usize,
    p: T,
    rho: &[Complex<T>],
    out: &mut [Complex<T>],
) -> Result<(), Error> {
    check_dim("d", d)?;
    check_p(p)?;
    check_values("rho", rho, d * d)?;
    check_room("out", out.len(), d * d)?;
    let mut trace = Complex::zero();
    for i in 0..d {
        trace = trace + get(rho, i * d + i);
    }
    let f = trace.scale(p / T::from_usize(d));
    for i in 0..d {
        for j in 0..d {
            let value = get(rho, i * d + j).scale(T::ONE - p);
            set(out, i * d + j, if i == j { value + f } else { value });
        }
    }
    Ok(())
}
