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

## Status: started, nothing published

The repository is seeded: the shared API, the eigen decomposition, the square root, the state functions,
the oracle fixtures of every planned function and the gate. The SkyBuild factory writes the other
functions row by row (`PLAN.md`). Nothing is on crates.io; the crate has `publish = false`.

Every function is checked against an mpmath oracle at 60 digits (two independent calculations that must
agree), against numpy and scipy in float64, and by properties. Each tolerance is measured for the stated
method and is tight enough that a square root without the eigenvalue cutoff fails on pure states.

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

The release row fills this table (function, what it gives, stated range, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
