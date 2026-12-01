//! The Kraus operators of common qubit channels, the action of a channel in Kraus form, and
//! the depolarizing channel of any dimension.
//!
//! Status: planned. Row `QUBIT-CHANNELS-AND-KRAUS-ACTION` writes this module and its test file
//! `tests/channel.rs`, and sets `status: implemented` in `spec/channel.yaml`. Nothing else is
//! in this file yet.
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
