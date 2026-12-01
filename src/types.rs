//! The shared types of the function modules: the largest dimension, a subsystem of a
//! bipartite system, a Pauli operator and a qubit channel.
//!
//! Design point C6 (`PLAN.md`). The seed defines them, so that the function rows and the
//! crate root share one definition.

/// The largest dimension `d` of a matrix that a function accepts (`d x d` complex entries;
/// 6 qubits). The functions take caller slices of length `d * d`; a work slice holds a stated
/// multiple of `d * d` entries.
pub const MAX_DIM: usize = 64;

/// A subsystem of a bipartite system `A x B` (dimensions `da`, `db`; the index of the basis
/// state `|i>|k>` is `i db + k`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Subsystem {
    /// The first factor, of dimension `da`.
    A,
    /// The second factor, of dimension `db`.
    B,
}

/// A single-qubit Pauli operator. In a Pauli string `&[Pauli]` the first entry acts on the
/// most significant qubit (the Kronecker product `P0 x P1 x ...`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Pauli {
    /// The identity `[[1, 0], [0, 1]]`.
    I,
    /// `X = [[0, 1], [1, 0]]`.
    X,
    /// `Y = [[0, -i], [i, 0]]`.
    Y,
    /// `Z = [[1, 0], [0, -1]]`.
    Z,
}

/// A qubit channel with one parameter `p` in `[0, 1]` (its Kraus operators are in the doc of
/// the module `channel`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum QubitChannel {
    /// `rho -> (1 - p) rho + p X rho X`.
    BitFlip,
    /// `rho -> (1 - p) rho + p Z rho Z`.
    PhaseFlip,
    /// `rho -> (1 - p) rho + p Y rho Y`.
    BitPhaseFlip,
    /// `rho -> (1 - p) rho + p Tr(rho) I / 2`.
    Depolarizing,
    /// Amplitude damping with the decay probability `p` (`|1> -> |0>`).
    AmplitudeDamping,
    /// Phase damping with the probability `p`.
    PhaseDamping,
}

#[cfg(test)]
mod tests {
    use super::{MAX_DIM, Pauli, QubitChannel, Subsystem};

    #[test]
    fn types() {
        assert_eq!(MAX_DIM, 64);
        assert_ne!(Subsystem::A, Subsystem::B);
        assert_ne!(Pauli::X, Pauli::Y);
        assert_ne!(Pauli::I, Pauli::Z);
        assert_ne!(QubitChannel::BitFlip, QubitChannel::PhaseDamping);
    }
}
