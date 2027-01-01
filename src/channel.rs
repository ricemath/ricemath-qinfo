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
//! Also here: `pauli_channel_kraus` and `generalized_amplitude_damping_kraus` (4 operators,
//! return 4; spec `spec/pauli_channels.yaml`, test `tests/pauli_channels.rs`).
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
use crate::error::{Error, check_dim, check_room, check_values, finite_out, invalid};
use crate::float::Float;
use crate::matrix::{get, set};
use crate::types::QubitChannel;

fn check_p<T: Float>(p: T) -> Result<(), Error> {
    if !p.is_finite() || p < T::ZERO || p > T::ONE {
        return Err(invalid("p", "must be finite and in [0, 1]"));
    }
    Ok(())
}

fn check_unit<T: Float>(name: &'static str, value: T) -> Result<(), Error> {
    check_p(value).map_err(|_| invalid(name, "must be finite and in [0, 1]"))
}

/// Zeros the first 16 entries of `out`, sets the listed real ones and returns 4 (operators).
fn four<T: Float>(out: &mut [Complex<T>], real: &[(usize, T)]) -> Result<usize, Error> {
    check_room("out", out.len(), 16)?;
    for i in 0..16 {
        let x = real.iter().find(|e| e.0 == i).map_or(T::ZERO, |e| e.1);
        set(out, i, Complex::real(x));
    }
    Ok(4)
}

/// Writes the general Pauli channel as four row-major Kraus operators:
/// `sqrt(((1 - px) - py) - pz) I, sqrt(px) X, sqrt(py) Y, sqrt(pz) Z`. Returns 4.
///
/// # Usage
/// Supply independent X, Y and Z probabilities whose sum is at most one.
/// Reserve 16 complex entries, then pass the four output blocks to [`apply_kraus`].
///
/// # Errors
/// [`Error::InvalidInput`], in order: `px`, `py`, `pz` not finite in `[0, 1]`;
/// `((1 - px) - py) - pz` below 0 (name `pz`); `out` shorter than 16.
///
/// # Examples
/// ```
/// let mut out = [ricemath_qinfo::Complex::<f64>::zero(); 16];
/// ricemath_qinfo::channel::pauli_channel_kraus(1.0, 0.0, 0.0, &mut out)?;
/// assert_eq!(out[5].re.to_bits(), 1.0_f64.to_bits()); // The second operator is exactly X.
/// # Ok::<(), ricemath_qinfo::Error>(())
/// ```
///
/// # See also
/// [`qubit_channel_kraus`].
///
/// Use it instead of [`qubit_channel_kraus`] when the three chances
/// differ. Pass the result to [`apply_kraus`]. Read more about the method on
/// English Wikipedia: [Pauli
/// channel](https://en.wikipedia.org/wiki/Quantum_operation#Kraus_operators).
///
/// # References
///
/// Method: `docs/methods/channel.md#pauli_channel_kraus`.
/// Kind: textbook.
/// Nielsen and Chuang: formula, locator missing, not read.
/// Gap: Nielsen and Chuang not read (read none); the Kraus forms of the named channels are not derived.
///
/// Generic over `Float`: `f32` and `f64` both work; `f32` carries about 1e-7 relative rounding, so prefer `f64` when the result needs more digits.
pub fn pauli_channel_kraus<T: Float>(
    px: T,
    py: T,
    pz: T,
    out: &mut [Complex<T>],
) -> Result<usize, Error> {
    for (name, value) in [("px", px), ("py", py), ("pz", pz)] {
        check_unit(name, value)?;
    }
    let rest = ((T::ONE - px) - py) - pz;
    if rest < T::ZERO {
        return Err(invalid("pz", "px + py + pz must not be above 1"));
    }
    let (a, b, c, d) = (rest.sqrt(), px.sqrt(), py.sqrt(), pz.sqrt());
    let n = four(out, &[(0, a), (3, a), (5, b), (6, b), (12, d), (15, -d)])?;
    set(out, 9, Complex::new(T::ZERO, -c));
    set(out, 10, Complex::new(T::ZERO, c));
    Ok(n)
}

/// Writes generalized amplitude damping (damping `gamma`, fixed point `diag(p, 1 - p)`) as
/// four row-major Kraus operators, `g = gamma`: `sqrt(p) [[1, 0], [0, sqrt(1 - g)]]`,
/// `sqrt(p) [[0, sqrt(g)], [0, 0]]`, `sqrt(1 - p) [[sqrt(1 - g), 0], [0, 1]]`,
/// `sqrt(1 - p) [[0, 0], [sqrt(g), 0]]`. Returns 4.
///
/// # Usage
/// Choose damping `gamma` and equilibrium population `p` in `[0, 1]`.
/// Reserve 16 complex entries and apply the four output blocks with [`apply_kraus`].
///
/// # Errors
/// [`Error::InvalidInput`], in order: `gamma`, `p` not finite in `[0, 1]`; `out` shorter
/// than 16.
///
/// # Examples
/// ```
/// let mut out = [ricemath_qinfo::Complex::<f64>::zero(); 16];
/// ricemath_qinfo::channel::generalized_amplitude_damping_kraus(0.0, 1.0, &mut out)?;
/// assert_eq!(out[3].re.to_bits(), 1.0_f64.to_bits()); // No damping: the first one is I.
/// # Ok::<(), ricemath_qinfo::Error>(())
/// ```
///
/// # See also
/// [`pauli_channel_kraus`].
///
/// Pass the four operators to [`apply_kraus`]. For the cold case you can also
/// use [`qubit_channel_kraus`]. Read more about the method on English
/// Wikipedia: [amplitude damping](https://en.wikipedia.org/wiki/Quantum_operation#Kraus_operators).
///
/// # References
///
/// Method: `docs/methods/channel.md#generalized_amplitude_damping_kraus`.
/// Kind: textbook.
/// Nielsen and Chuang: formula, locator missing, not read.
/// Gap: Nielsen and Chuang not read (read none); the Kraus forms of the named channels are not derived.
///
/// Generic over `Float`: `f32` and `f64` both work; `f32` carries about 1e-7 relative rounding, so prefer `f64` when the result needs more digits.
pub fn generalized_amplitude_damping_kraus<T: Float>(
    gamma: T,
    p: T,
    out: &mut [Complex<T>],
) -> Result<usize, Error> {
    check_unit("gamma", gamma)?;
    check_p(p)?;
    let (u, v) = (p.sqrt(), (T::ONE - p).sqrt());
    let (s, t) = ((T::ONE - gamma).sqrt(), gamma.sqrt());
    let (us, ut, vs, vt) = (u * s, u * t, v * s, v * t);
    four(out, &[(0, u), (3, us), (5, ut), (8, vs), (11, v), (14, vt)])
}

/// Writes the Kraus operators specified in the module doc, in consecutive row-major blocks.
/// Flip channels use `sqrt(1-p) I, sqrt(p) P`; damping and depolarizing use the stated sets.
/// `p` must be finite in `[0, 1]`; `out` must hold at least 16 entries.
/// Returns 4 for depolarizing, 2 otherwise; only those operator blocks are written.
///
/// # Usage
/// Use it to get the operators of a named qubit channel, then act with [`apply_kraus`]. For
/// depolarizing only, or a dimension other than 2, [`depolarize`] needs no operators.
/// `p` is a dimensionless parameter in `[0, 1]` (a probability, not a percentage or a time).
/// `out` needs at least 16 entries, also when only 2 operators are written.
/// Common mistake: reading past the first `4 n` entries, where `n` is the returned count.
///
/// # Errors
/// [`Error::InvalidInput`] `"p"` when `p` is not finite or outside `[0, 1]`; `"out"` when
/// `out` has fewer than 16 entries.
///
/// # Examples
/// ```
/// use ricemath_qinfo::{Complex, QubitChannel, qubit_channel_kraus};
/// let mut out = [Complex::<f64>::zero(); 16];
/// let n = qubit_channel_kraus(QubitChannel::BitFlip, 0.25, &mut out)?;
/// assert_eq!(n, 2); // sqrt(0.75) I, then sqrt(0.25) X.
/// assert!((out[0].re - 0.75_f64.sqrt()).abs() < 1e-15 && (out[5].re - 0.5).abs() < 1e-15);
/// # Ok::<(), ricemath_qinfo::Error>(())
/// ```
///
/// # See also
/// - [`apply_kraus`]: applies these operators to a matrix.
/// - [`depolarize`]: the depolarizing action directly, in any dimension.
/// - [`choi_from_kraus`](crate::represent::choi_from_kraus): the Choi matrix of the operators.
/// - [`ptm_from_kraus`](crate::represent::ptm_from_kraus): the Pauli transfer matrix.
///
/// Pass the operators with a state to [`apply_kraus`]. For three separate
/// chances use [`pauli_channel_kraus`], and for a warm surrounding use
/// [`generalized_amplitude_damping_kraus`]. Read more
/// about the method on English Wikipedia: [Kraus
/// operator](https://en.wikipedia.org/wiki/Quantum_operation#Kraus_operators).
///
/// # References
///
/// Method: `docs/methods/channel.md#qubit_channel_kraus`.
/// Kind: textbook.
/// Nielsen and Chuang: formula, locator missing, not read.
/// Gap: Nielsen and Chuang not read (read none); the Kraus forms of the named channels are not derived.
///
/// Generic over `Float`: `f32` and `f64` both work; `f32` carries about 1e-7 relative rounding, so prefer `f64` when the result needs more digits.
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
/// # Usage
/// Use it to apply any channel given as Kraus operators once. For depolarizing alone use
/// [`depolarize`]; to reuse one channel as a matrix, see the superoperator under See also.
/// `kraus` holds the `d x d` operators one after the other, each row-major; all entries are
/// finite and dimensionless. `rho` need not be Hermitian.
/// Common mistakes: passing the whole 16-entry buffer of [`qubit_channel_kraus`] instead of
/// its first `4 n` entries; completeness `sum K^dagger K = I` is not checked.
///
/// # Errors
/// [`Error::InvalidInput`], arguments checked in signature order: `"d"` outside
/// `1..=MAX_DIM`; `"kraus"` empty, not a multiple of `d * d` entries, or not finite; `"rho"`
/// not `d * d` entries or not finite; `"out"` or `"work"` shorter than `d * d`.
///
/// # Examples
/// ```
/// use ricemath_qinfo::{Complex, QubitChannel, apply_kraus, qubit_channel_kraus};
/// let mut kraus = [Complex::<f64>::zero(); 16];
/// let n = qubit_channel_kraus(QubitChannel::BitFlip, 0.25, &mut kraus)?;
/// let mut rho = [Complex::zero(); 4];
/// rho[0] = Complex::real(1.0); // |0><0|
/// let (mut out, mut work) = (rho, rho);
/// apply_kraus(2, &kraus[..4 * n], &rho, &mut out, &mut work)?;
/// assert!((out[0].re - 0.75).abs() < 1e-15 && (out[3].re - 0.25).abs() < 1e-15);
/// # Ok::<(), ricemath_qinfo::Error>(())
/// ```
///
/// # See also
/// - [`qubit_channel_kraus`]: makes the operators of common qubit channels.
/// - [`depolarize`]: the depolarizing channel without operators.
/// - [`superoperator_from_kraus`](crate::represent::superoperator_from_kraus): the same map as a matrix.
/// - [`kraus_from_choi`](crate::represent::kraus_from_choi): operators from a Choi matrix.
///
/// Get the operators from [`qubit_channel_kraus`] or
/// [`pauli_channel_kraus`], and check the result with
/// [`purity`](crate::state::purity) or [`fidelity`](crate::distance::fidelity). For one simple kind of noise on any
/// size use [`depolarize`]. Read more about the method on English Wikipedia:
/// [Kraus form](https://en.wikipedia.org/wiki/Quantum_operation#Kraus_operators).
///
/// # References
///
/// Method: `docs/methods/channel.md#apply_kraus`.
/// Kind: definition.
/// Nielsen and Chuang: see-also, locator missing, not read.
/// Complete.
///
/// Generic over `Float`: `f32` and `f64` both work; `f32` carries about 1e-7 relative rounding, so prefer `f64` when the result needs more digits.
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
    finite_out("kraus", out, size)?;
    Ok(())
}

/// Computes `(1-p) rho + p Tr(rho) I/d`, with the complex trace summed in ascending order.
/// `d` is in `1..=MAX_DIM`, `p` is finite in `[0, 1]`, and `rho` has `d*d` finite entries.
/// `out` holds at least `d*d` entries. Hermiticity is not required.
///
/// # Usage
/// Use it for white noise on a system of any dimension up to `MAX_DIM`. For other noise use
/// [`qubit_channel_kraus`] with [`apply_kraus`]. `p` is dimensionless in `[0, 1]`: 0 keeps
/// `rho`, 1 gives `Tr(rho) I / d`. `rho` is a row-major `d x d` matrix of finite entries.
/// Common mistakes: `p` is the weight of the mixed part, not a per-Pauli error probability
/// (for a qubit each of `X`, `Y`, `Z` has probability `p / 4`); `p` is not a percentage.
///
/// # Errors
/// [`Error::InvalidInput`], arguments checked in signature order: `"d"` outside
/// `1..=MAX_DIM`; `"p"` not finite or outside `[0, 1]`; `"rho"` not `d * d` entries or not
/// finite; `"out"` shorter than `d * d`.
///
/// # Examples
/// ```
/// use ricemath_qinfo::{Complex, depolarize};
/// let mut rho = [Complex::<f64>::zero(); 4];
/// rho[0] = Complex::real(1.0); // |0><0|
/// let mut out = rho;
/// depolarize(2, 0.5, &rho, &mut out)?;
/// assert!((out[0].re - 0.75).abs() < 1e-15 && (out[3].re - 0.25).abs() < 1e-15);
/// # Ok::<(), ricemath_qinfo::Error>(())
/// ```
///
/// # See also
/// - [`apply_kraus`]: any channel in Kraus form; same result for the qubit depolarizing set.
/// - [`qubit_channel_kraus`]: the Kraus operators of the qubit depolarizing channel.
/// - [`purity`](crate::state::purity): measures how mixed the output is.
///
/// For a qubit with the same noise, [`qubit_channel_kraus`] with
/// [`apply_kraus`] gives the same result. Check the effect with
/// [`purity`](crate::state::purity). Read more about the method on English Wikipedia: [depolarizing
/// channel](https://en.wikipedia.org/wiki/Quantum_channel).
///
/// # References
///
/// Method: `docs/methods/channel.md#depolarize`.
/// Kind: definition.
/// Nielsen and Chuang: see-also, locator missing, not read.
/// Complete.
///
/// Generic over `Float`: `f32` and `f64` both work; `f32` carries about 1e-7 relative rounding, so prefer `f64` when the result needs more digits.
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

/// Computes entanglement (process) fidelity `sum_m |Tr(target^dagger K_m)|^2 / d^2`.
/// Kraus operators use the consecutive row-major blocks described in the module doc.
/// `target` is a row-major `d*d` matrix; its unitarity and Kraus completeness are not checked.
/// The channel interpretation assumes a trace-preserving channel and a unitary target.
///
/// # Usage
/// Compare a trace-preserving channel with a gate using its Kraus operators and target matrix.
/// The result is dimensionless; pass only complete operator blocks.
///
/// # Errors
/// [`Error::InvalidInput`] for `"d"` outside `1..=MAX_DIM`, `"kraus"` empty, incomplete
/// or nonfinite, or `"target"` with a wrong length or nonfinite entries, in that order.
///
/// # Examples
/// ```
/// use ricemath_qinfo::{Complex, channel::process_fidelity};
/// let identity = [Complex::<f64>::one(), Complex::zero(), Complex::zero(), Complex::one()];
/// assert!((process_fidelity(2, &identity, &identity)? - 1.0_f64).abs() < 1e-15);
/// # Ok::<(), ricemath_qinfo::Error>(())
/// ```
///
/// # See also
/// [`average_gate_fidelity`], [`apply_kraus`].
///
/// [`average_gate_fidelity`] turns this score into the usual average
/// figure. For states and not channels use [`fidelity`](crate::distance::fidelity). Read more about the
/// method on English Wikipedia: [fidelity of quantum
/// states](https://en.wikipedia.org/wiki/Fidelity_of_quantum_states).
///
/// # References
///
/// Method: `docs/methods/channel.md#process_fidelity`.
/// Kind: textbook.
/// Nielsen and Chuang: formula, locator missing, not read.
/// Gap: Nielsen and Chuang not read (read none); the fidelity relations are not derived.
///
/// Generic over `Float`: `f32` and `f64` both work; `f32` carries about 1e-7 relative rounding, so prefer `f64` when the result needs more digits.
pub fn process_fidelity<T: Float>(
    d: usize,
    kraus: &[Complex<T>],
    target: &[Complex<T>],
) -> Result<T, Error> {
    check_dim("d", d)?;
    let size = d * d;
    if kraus.is_empty() || kraus.len() % size != 0 {
        return Err(invalid(
            "kraus",
            "must contain a nonempty multiple of d*d entries",
        ));
    }
    check_values("kraus", kraus, kraus.len())?;
    check_values("target", target, size)?;
    let mut sum = T::ZERO;
    for m in 0..kraus.len() / size {
        let mut trace = Complex::zero();
        for i in 0..d {
            for j in 0..d {
                trace = trace + get(target, i * d + j).conj() * get(kraus, m * size + i * d + j);
            }
        }
        sum = sum + trace.norm_sqr();
    }
    Ok(sum / T::from_usize(size))
}

/// Computes average gate fidelity `(d * process_fidelity + 1) / (d + 1)`.
/// The target is row-major; unitarity and Kraus completeness are not checked.
/// The channel interpretation assumes a trace-preserving channel and a unitary target.
///
/// # Usage
/// Use this dimensionless average over pure inputs to assess a channel against a target gate.
/// Supply the same operator blocks and target matrix as for [`process_fidelity`].
///
/// # Errors
/// The same input errors, in the same order, as [`process_fidelity`].
///
/// # Examples
/// ```
/// use ricemath_qinfo::{Complex, channel::average_gate_fidelity};
/// let x = [Complex::<f64>::zero(), Complex::one(), Complex::one(), Complex::zero()];
/// assert!((average_gate_fidelity(2, &x, &x)? - 1.0_f64).abs() < 1e-15);
/// # Ok::<(), ricemath_qinfo::Error>(())
/// ```
///
/// # See also
/// [`process_fidelity`], [`qubit_channel_kraus`].
///
/// Call [`process_fidelity`] when you want the stricter score. For two
/// states use [`fidelity`](crate::distance::fidelity).
///
/// # References
///
/// Method: `docs/methods/channel.md#average_gate_fidelity`.
/// Kind: textbook.
/// Nielsen and Chuang: formula, locator missing, not read.
/// Gap: Nielsen and Chuang not read (read none); the fidelity relations are not derived.
///
/// Generic over `Float`: `f32` and `f64` both work; `f32` carries about 1e-7 relative rounding, so prefer `f64` when the result needs more digits.
pub fn average_gate_fidelity<T: Float>(
    d: usize,
    kraus: &[Complex<T>],
    target: &[Complex<T>],
) -> Result<T, Error> {
    let pro = process_fidelity(d, kraus, target)?;
    Ok((T::from_usize(d) * pro + T::ONE) / T::from_usize(d + 1))
}

#[rustfmt::skip]
#[path = "generated/channel.rs"]
mod forms;
pub use forms::*;
