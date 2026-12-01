//! The Bloch vector of a qubit state and back, and the expectation value of a Pauli string.
//!
//! Status: planned. Row `PAULI-AND-BLOCH` writes this module and its test file
//! `tests/bloch.rs`, and sets `status: implemented` in `spec/bloch.yaml`. Nothing else is in
//! this file yet. This crate does not depend on `ricemath-pauli`.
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
