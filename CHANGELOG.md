# Changelog

## Unreleased

- C library `capi/` (static and shared library, no_std static library, generated header `capi/include/ricemath_qinfo.h`, every function in f64 and f32, error details in a caller struct, not published); `Complex` is `#[repr(C)]`.
- WebAssembly module `wasm/` and JavaScript wrapper `wasm/js/` (`@ricemath/qinfo`, private, not published) for the 31 functions of the C library; every fixture row replays under Node with the bits of the native build.

## 0.1.0

- Initial release prepared for the owner; publication remains disabled.
- Shared API: sealed `Float` for f32 and f64, `Complex`, `Error`, `Subsystem`, `Pauli`,
  `QubitChannel`, `MAX_DIM` and `VERSION`; no allocation or unsafe code, optional `std`.
- Implemented functions, available by module and at the crate root:
  - `bloch`: `bloch_vector`, `density_from_bloch`, `pauli_expectation`.
  - `channel`: `qubit_channel_kraus`, `apply_kraus`, `depolarize`.
  - `composite`: `kron`, `partial_trace`.
  - `concurrence`: `concurrence`, `entanglement_of_formation`.
  - `distance`: `fidelity`, `trace_distance`, `bures_distance`.
  - `eigen`: `hermitian_eigenvalues`, `hermitian_eigen`, `psd_sqrt`.
  - `entropy`: `shannon_entropy`, `von_neumann_entropy`, `renyi_entropy`, `relative_entropy`.
  - `haar`: `haar_state`, `haar_unitary`.
  - `ppt`: `partial_transpose`, `negativity`, `log_negativity`.
  - `represent`: `choi_from_kraus`, `superoperator_from_kraus`, `ptm_from_kraus`, `kraus_from_choi`.
  - `state`: `density_from_ket`, `purity`.
- All transcendental math uses the only dependency, `libm`.
- Generated fixtures for all 31 functions: mpmath at 60 digits with an independent route,
  numpy/scipy comparisons where available, property tests, f64 and f32 replays.
- README function ranges and measured agreement; deterministic validation report, fixture/spec
  checks, lint standard v1, documentation and default/no_std checks in the offline gate.
- MIT OR Apache-2.0 licences, provenance, citation metadata and owner release checklist.
