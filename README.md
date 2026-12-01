# ricemath-qinfo

Quantum information math in Rust for `f32` and `f64`, for small dense systems: the Hermitian eigen
decomposition and the square root of a positive semidefinite matrix; density matrices and the purity;
the Kronecker product, the partial trace and the partial transpose; the negativity; the Shannon, von
Neumann, Renyi and relative entropies; the fidelity, the trace distance and the Bures distance; the
concurrence and the entanglement of formation of two qubits; Bloch vectors and Pauli expectation
values; common qubit channels and the action of Kraus operators; the Choi matrix, the superoperator
and the Pauli transfer matrix; Haar random states and unitaries. `no_std`, no allocation (caller
slices), no unsafe code, complex numbers inside the crate, results bit-identical on every platform (all
math through `libm`).

## Status: 0.1.0 ready for the owner's publish

All 31 functions are implemented and re-exported at the crate root. Nothing is published;
`publish = false` remains set. See the [release checklist](docs/release-checklist-0.1.md).

Validation uses an mpmath oracle at 60 digits and an independent mpmath calculation, numpy and scipy
in float64 where available, and property tests. See the measured agreement below.

```rust
use ricemath_qinfo::{Complex, hermitian_eigenvalues, purity};

// The maximally mixed qubit state.
let rho = [
    Complex::new(0.5_f64, 0.0), Complex::zero(),
    Complex::zero(), Complex::new(0.5, 0.0),
];
let p = purity(2, &rho).unwrap(); // 0.5
let mut values = [0.0; 2];
let mut work = [Complex::zero(); 4];
hermitian_eigenvalues(2, &rho, &mut values, &mut work).unwrap(); // [0.5, 0.5]
```

Matrices are row-major slices of `Complex<T>`, `d x d` with `d` up to `MAX_DIM = 64`; the caller gives
output and work slices. Entropies are in bits.

## Functions

Values below come from [`docs/validation-report.json`](docs/validation-report.json). Error and
bound columns are in units of `epsilon × scale`: error is the largest measured absolute component
error divided by that unit; bound is the largest fixture coefficient `k`. Each fixture is checked
against its own bound, which can be smaller than the listed maximum. Values are rounded to three
decimal places; `0.000` need not mean exact agreement. `epsilon` is `2^-52` for f64 and `2^-23` for f32;
`scale` and the per-row bounds are defined in the fixture headers and `PLAN.md` (C9).

Ranges summarize `range_note` in [`spec/`](spec/); all output and work slices must be long enough.
PSD means positive semidefinite, using the eigenvalue cutoff in `PLAN.md` (C7).
These are fixture measurements, not a bound over every input in the stated range. Route X is absent
for `qubit_channel_kraus` (independent route S checks it) and two singular `relative_entropy` cases.

| Function | What it gives | Stated range | f64 error | f64 bound | f32 error | f32 bound |
|---|---|---|---:|---:|---:|---:|
| `apply_kraus` | Sum of K rho K† | 1 ≤ d ≤ 64; nonempty finite Kraus blocks; finite rho | 0.810 | 32.000 | 0.711 | 32.000 |
| `bloch_vector` | Qubit Bloch vector | 4 finite Hermitian entries | 0.000 | 32.000 | 0.000 | 32.000 |
| `bures_distance` | Bures distance | 1 ≤ d ≤ 64; finite Hermitian PSD inputs within cutoff | 498203.962 | 4194304.000 | 7.771 | 64.000 |
| `choi_from_kraus` | Choi matrix | d ≥ 1; d² ≤ 64; nonempty finite Kraus blocks | 0.333 | 32.000 | 0.541 | 32.000 |
| `concurrence` | Two-qubit concurrence | 16 finite Hermitian entries; PSD within cutoff | 3.000 | 32.000 | 1.000 | 32.000 |
| `density_from_bloch` | Qubit matrix from a Bloch vector | 3 finite real components | 0.000 | 32.000 | 0.250 | 32.000 |
| `density_from_ket` | Outer product of a ket | 1 ≤ d ≤ 64; d finite complex entries | 0.000 | 32.000 | 0.346 | 32.000 |
| `depolarize` | Depolarizing channel action | 1 ≤ d ≤ 64; finite 0 ≤ p ≤ 1; finite rho | 0.132 | 32.000 | 0.154 | 32.000 |
| `entanglement_of_formation` | Two-qubit entanglement of formation in bits | 16 finite Hermitian entries; PSD within cutoff | 3.250 | 32.000 | 0.831 | 32.000 |
| `fidelity` | Squared quantum fidelity | 1 ≤ d ≤ 64; finite Hermitian PSD inputs within cutoff | 8.500 | 64.000 | 4.119 | 32.000 |
| `haar_state` | Haar random pure state | 1 ≤ d ≤ 64; 2d finite normal samples; nonzero vector | 0.500 | 32.000 | 0.324 | 32.000 |
| `haar_unitary` | Haar random unitary | 1 ≤ d ≤ 64; 2d² finite normal samples; independent columns | 1.000 | 32.000 | 0.818 | 32.000 |
| `hermitian_eigen` | Eigenvalues and orthonormal eigenvectors | 1 ≤ d ≤ 64; finite Hermitian matrix | 1.101 | 32.000 | 0.849 | 32.000 |
| `hermitian_eigenvalues` | Ascending Hermitian eigenvalues | 1 ≤ d ≤ 64; finite Hermitian matrix | 1.509 | 32.000 | 1.981 | 32.000 |
| `kraus_from_choi` | Kraus operators and count | d ≥ 1; d² ≤ 64; finite Hermitian PSD Choi matrix | 0.789 | 32.000 | 0.789 | 32.000 |
| `kron` | Kronecker product | da, db ≥ 1; da × db ≤ 64; finite matrices | 0.000 | 32.000 | 0.252 | 32.000 |
| `log_negativity` | Logarithmic negativity | da, db ≥ 1; da × db ≤ 64; finite Hermitian matrix; nonzero trace norm | 1.443 | 32.000 | 0.223 | 32.000 |
| `negativity` | Negativity | da, db ≥ 1; da × db ≤ 64; finite Hermitian matrix; nonzero trace norm | 0.500 | 32.000 | 0.551 | 32.000 |
| `partial_trace` | Trace over one subsystem | da, db ≥ 1; da × db ≤ 64; finite bipartite matrix | 0.000 | 32.000 | 0.250 | 32.000 |
| `partial_transpose` | Transpose of one subsystem | da, db ≥ 1; da × db ≤ 64; finite bipartite matrix | 0.000 | 32.000 | 0.000 | 32.000 |
| `pauli_expectation` | Expectation of a Pauli string | 1 to 6 Paulis; finite Hermitian matrix of matching dimension | 0.000 | 32.000 | 0.125 | 32.000 |
| `psd_sqrt` | Positive semidefinite square root | 1 ≤ d ≤ 64; Hermitian PSD within cutoff | 3.000 | 32.000 | 2.626 | 32.000 |
| `ptm_from_kraus` | Pauli transfer matrix | 1 to 3 qubits; nonempty finite Kraus blocks | 0.794 | 32.000 | 0.450 | 32.000 |
| `purity` | Tr(rho²) | 1 ≤ d ≤ 64; finite Hermitian matrix | 0.250 | 32.000 | 0.276 | 32.000 |
| `qubit_channel_kraus` | Kraus operators of six qubit channels | Finite 0 ≤ p ≤ 1; qubit dimension 2 | 0.000 | 32.000 | 0.354 | 32.000 |
| `relative_entropy` | Quantum relative entropy in bits | 1 ≤ d ≤ 64; finite Hermitian PSD inputs; rho supported in sigma | 9.000 | 128.000 | 6.250 | 64.000 |
| `renyi_entropy` | Renyi entropy in bits | 1 ≤ d ≤ 64; finite Hermitian PSD; finite alpha > 0; alpha near 1 except 1 unmeasured | 3.095 | 32.000 | 1.153 | 32.000 |
| `shannon_entropy` | Shannon entropy in bits | Nonempty finite nonnegative weights | 0.000 | 32.000 | 0.098 | 32.000 |
| `superoperator_from_kraus` | Column-vectorization superoperator | d ≥ 1; d² ≤ 64; nonempty finite Kraus blocks | 0.000 | 32.000 | 0.469 | 32.000 |
| `trace_distance` | Half the trace norm of rho − sigma | 1 ≤ d ≤ 64; finite Hermitian inputs | 0.427 | 32.000 | 0.293 | 32.000 |
| `von_neumann_entropy` | von Neumann entropy in bits | 1 ≤ d ≤ 64; finite Hermitian PSD within cutoff | 0.869 | 32.000 | 0.537 | 32.000 |

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
