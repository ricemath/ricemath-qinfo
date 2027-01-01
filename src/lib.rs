//! Quantum information math for `f32` and `f64`: states, distances, entropies, entanglement
//! measures and channels of small dense systems.
//!
//! The Hermitian eigen decomposition (cyclic complex Jacobi method) and the square root of a
//! positive semidefinite matrix; density matrices of pure states and the purity; the
//! Kronecker product, the partial trace and the partial transpose; the negativity; the
//! Shannon, von Neumann, Renyi and relative entropies; the fidelity, the trace distance and
//! the Bures distance; the concurrence and the entanglement of formation of two qubits; the
//! Bloch vector and Pauli expectation values; qubit channels and the action of Kraus
//! operators; the Choi matrix, the superoperator and the Pauli transfer matrix; Haar random
//! states and unitaries from caller-supplied normal samples. Every function returns a value
//! or an [`Error`]. The functions are generic over the sealed trait [`Float`].
//!
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! Matrices are row-major caller slices of [`Complex`] entries, `d x d` with `d` up to
//! [`MAX_DIM`]; the functions take output and work slices from the caller. Entropies are in
//! bits.
//!
//! All 31 functions are implemented and available at the crate root as well as through
//! their public modules, for example `ricemath_qinfo::hermitian_eigenvalues`.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing. All
//! transcendental math goes through `libm`, so results are the same bits on every platform.
//!
//! ```
//! use ricemath_qinfo::{Complex, hermitian_eigenvalues, purity};
//! // The maximally mixed qubit state.
//! let rho = [
//!     Complex::new(0.5_f64, 0.0), Complex::zero(),
//!     Complex::zero(), Complex::new(0.5, 0.0),
//! ];
//! assert!((purity(2, &rho).unwrap() - 0.5).abs() < 1e-15);
//! let mut values = [0.0; 2];
//! let mut work = [Complex::zero(); 4];
//! hermitian_eigenvalues(2, &rho, &mut values, &mut work).unwrap();
//! assert!((values[0] - 0.5).abs() < 1e-15 && (values[1] - 0.5).abs() < 1e-15);
//! ```
//!
//! Every function module is also available through the crate root:
//! ```
//! use ricemath_qinfo::{Complex, Subsystem};
//! let rho = [Complex::real(1.0_f64), Complex::zero(), Complex::zero(), Complex::zero()];
//! let mut out = [Complex::zero(); 16];
//! let mut work = [Complex::zero(); 64];
//! ricemath_qinfo::kron(2, &rho, 2, &rho, &mut out)?;
//! ricemath_qinfo::partial_transpose(2, 2, Subsystem::A, &out, &mut work[..16])?;
//! assert!(ricemath_qinfo::shannon_entropy(&[1.0_f64, 0.0])?.abs() < 1e-15);
//! assert!(ricemath_qinfo::trace_distance(2, &rho, &rho, &mut work)?.abs() < 1e-15);
//! assert!(ricemath_qinfo::concurrence(&out, &mut work)?.abs() < 1e-15);
//! let _ = ricemath_qinfo::bloch_vector(&rho)?;
//! ricemath_qinfo::depolarize(2, 0.5, &rho, &mut out[..4])?;
//! ricemath_qinfo::choi_from_kraus(2, &rho, &mut out)?;
//! ricemath_qinfo::haar_state(2, &[1.0, 0.0, 0.0, 0.0], &mut out[..2])?;
//! # Ok::<(), ricemath_qinfo::Error>(())
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]
#![cfg_attr(feature = "simd", deny(unsafe_code))]

#[cfg(feature = "simd")]
#[cfg_attr(
    any(target_arch = "x86_64", target_arch = "aarch64"),
    expect(
        unsafe_code,
        reason = "SIMD kernels: std::arch intrinsics, scalar kernels are the reference"
    )
)]
mod simd;

mod complex;
mod error;
mod float;
mod matrix;
mod number;
mod types;

pub mod batch;
pub mod bloch;
pub mod channel;
pub mod composite;
pub mod concurrence;
pub mod distance;
pub mod eigen;
pub mod entropy;
pub mod haar;
pub mod ppt;
pub mod represent;
pub mod state;

pub use complex::Complex;
pub use error::Error;
pub use float::Float;
pub use number::{ExactNumber, Fraction};
pub use types::{MAX_DIM, Pauli, QubitChannel, Subsystem};

// Root-level re-exports preserve the public module paths.
pub use bloch::{bloch_vector, density_from_bloch, pauli_expectation};
pub use channel::{apply_kraus, depolarize, qubit_channel_kraus};
pub use composite::{kron, partial_trace};
pub use concurrence::{concurrence, entanglement_of_formation};
pub use distance::{bures_distance, fidelity, trace_distance};
pub use eigen::{hermitian_eigen, hermitian_eigenvalues, psd_sqrt};
pub use entropy::{relative_entropy, renyi_entropy, shannon_entropy, von_neumann_entropy};
pub use haar::{haar_state, haar_unitary};
pub use ppt::{log_negativity, negativity, partial_transpose};
pub use represent::{choi_from_kraus, kraus_from_choi, ptm_from_kraus, superoperator_from_kraus};
pub use state::{density_from_ket, purity};

// Generated exact-input forms retain the same module and crate-root paths.
pub use bloch::density_from_gell_mann_ratio;
pub use channel::{
    depolarize_ratio, generalized_amplitude_damping_kraus_ratio, pauli_channel_kraus_ratio,
    qubit_channel_kraus_ratio,
};
pub use entropy::{renyi_entropy_ratio, shannon_entropy_ratio};
pub use haar::{haar_state_ratio, haar_unitary_ratio};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() -> Result<(), &'static str> {
        // Given release inputs, when built, then metadata and the README agree with the report.
        assert_eq!(super::VERSION, "0.2.0");
        assert!(!include_str!("../Cargo.toml").contains("publish = false"));
        assert!(
            include_str!("../Cargo.lock")
                .contains("name = \"ricemath-qinfo\"\nversion = \"0.2.0\"")
        );
        assert!(include_str!("../CITATION.cff").contains("version: 0.2.0"));
        let readme = include_str!("../README.md");
        let report = include_str!("../docs/validation-report.json");
        let mut count = 0;
        for row in readme.lines().filter(|row| row.starts_with("- [`")) {
            let name = row
                .strip_prefix("- [`")
                .and_then(|rest| rest.split_once("`](#"))
                .map(|(name, _)| name)
                .ok_or("README name")?;
            let values = report
                .lines()
                .find_map(|line| {
                    line.strip_prefix("  \"")
                        .and_then(|rest| rest.strip_prefix(name))
                        .and_then(|rest| rest.strip_prefix("\": "))
                })
                .ok_or("missing report function")?;
            let (_, numbers) = row.split_once(" f64 error ").ok_or("README numbers")?;
            let numbers = numbers.strip_suffix('.').ok_or("README full stop")?;
            let mut cells = numbers
                .split("; ")
                .filter_map(|part| part.rsplit(' ').next());
            let (narrow, wide) = values.split_once("\"f64\": ").ok_or("report precision")?;
            for precision in [wide, narrow] {
                for key in ["\"worst\": ", "\"k\": "] {
                    let expected = precision
                        .split_once(key)
                        .and_then(|(_, rest)| rest.split(',').next())
                        .ok_or("report measurement")?;
                    assert_eq!(cells.next(), Some(expected));
                }
            }
            count += 1;
        }
        assert_eq!(count, 31);
        assert_eq!(
            readme
                .lines()
                .filter(|line| line.starts_with("- [`"))
                .count(),
            31
        );
        // Given the checklist, when reviewed, then owner commands and dry-run results are recorded.
        let checklist = include_str!("../docs/release-checklist-0.1.md");
        for required in [
            "Licence and provenance check",
            "cargo package --list --allow-dirty --offline",
            "remove `publish = false`",
            "cargo publish --dry-run",
            "git tag -a v0.1.0",
            "git push",
            "Last stdout line: `tools/oracle/mirror.py`",
            "tools/gate.sh",
            "missing required files: 0",
        ] {
            assert!(
                checklist.contains(required),
                "missing checklist item: {required}"
            );
        }
        Ok(())
    }
}
