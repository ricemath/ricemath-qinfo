//! Haar random pure states and unitary matrices from caller-supplied standard normal samples.
//!
//! Status: planned. Row `HAAR-RANDOM-STATES-AND-UNITARIES` writes this module and its test file
//! `tests/haar.rs`, and sets `status: implemented` in `spec/haar.yaml`. Nothing else is in this
//! file yet. The crate has no random number generator: the caller gives independent standard
//! normal samples, and the functions map them to the Haar measure.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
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
