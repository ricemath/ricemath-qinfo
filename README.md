# ricemath-qinfo

Quantum information math in Rust for engineers and scientists: density matrices, entropy in bits,
Uhlmann fidelity, Wootters concurrence, Kraus channels, and Haar sampling with a complex Jacobi eigen solver.

## What you can compute

Browse the [how-to guide index and function chooser](docs/guide/index.md), or choose a task below.

- [Compute density matrices, purity, and Hermitian eigenvalues](docs/guide/density-matrices-and-hermitian-eigenvalues.md).
- [Compute Kronecker products and partial traces](docs/guide/kronecker-products-and-partial-traces.md).
- [Compute partial transposes, negativity, and concurrence](docs/guide/partial-transpose-negativity-and-concurrence.md).
- [Compute Shannon, von Neumann, Rényi, and relative entropy](docs/guide/shannon-von-neumann-renyi-relative-entropy.md).
- [Compare states with fidelity, trace distance, and Bures distance](docs/guide/fidelity-trace-distance-and-bures-distance.md).
- [Convert Bloch vectors and compute Pauli expectations](docs/guide/bloch-vectors-and-pauli-expectations.md).
- [Apply qubit channels and convert Kraus, Choi, and Pauli representations](docs/guide/qubit-channels-and-kraus-choi-representations.md).
- [Sample Haar random states and unitaries](docs/guide/haar-random-states-and-unitaries.md).

## Install and compute a density matrix

Version 0.1.0 is ready for the owner's publish; it is not published and `publish = false` remains set.
After publication, add this dependency to your Cargo manifest:

```toml
[dependencies]
ricemath-qinfo = "0.1.0"
```

Compute a pure qubit's density matrix and purity with caller-owned storage:

```rust
use ricemath_qinfo::{Complex, density_from_ket, purity};
let ket = [Complex::real(1.0_f64), Complex::zero()];
let mut rho = [Complex::zero(); 4];
density_from_ket(2, &ket, &mut rho).unwrap();
let p = purity(2, &rho).unwrap();
assert_eq!(p.to_bits(), 1.0_f64.to_bits());
let mut mixed = [Complex::zero(); 4];
ricemath_qinfo::depolarize(2, 1.0, &rho, &mut mixed).unwrap();
let mixed_purity = purity(2, &mixed).unwrap();
assert_eq!(mixed_purity.to_bits(), 0.5_f64.to_bits());
```

## Function index

All 31 free functions below are re-exported by [src/lib.rs](src/lib.rs).
Matrix outputs are written to caller slices; scalar outputs and operator counts are returned.
All functions return `Result<_, Error>`. Matrices are row-major `Complex<T>` slices.
Dimensions and counts are unitless. Quantum states, kets, Bloch vectors, Pauli operators,
Kraus operators, normal samples, `p`, and `alpha` are unitless; arbitrary operator matrices
can carry application-defined units as indicated below.

The last four columns preserve measurements from [the validation report](docs/validation-report.json).
Error is the largest measured component error in units of `epsilon × scale`; bound is the
largest fixture coefficient `k`. Each row is tested against its own bound, which may be smaller.
Rounded `0.000` does not imply exact agreement. See [PLAN.md, C9](PLAN.md#design-points) for scale.

| Function | Output and units | Main inputs and note | f64 error | f64 bound | f32 error | f32 bound |
|---|---|---|---:|---:|---:|---:|
| `apply_kraus` | Channel output matrix (unitless) | d, Kraus blocks, rho; sums K rho K† | 0.810 | 32.000 | 0.711 | 32.000 |
| `bloch_vector` | Bloch vector [x, y, z] (unitless) | Qubit rho; Pauli coordinates, no normalization | 0.000 | 32.000 | 0.000 | 32.000 |
| `bures_distance` | Bures distance (unitless) | d, rho, sigma; sqrt(Tr rho + Tr sigma − 2 sqrt(F)) | 498203.962 | 4194304.000 | 7.771 | 64.000 |
| `choi_from_kraus` | Choi matrix (unitless) | d, Kraus blocks; input factor first, d² ≤ 64 | 0.333 | 32.000 | 0.541 | 32.000 |
| `concurrence` | Concurrence (unitless) | Two-qubit rho; Wootters formula | 3.000 | 32.000 | 1.000 | 32.000 |
| `density_from_bloch` | Qubit density matrix (unitless) | [x, y, z]; (I + xX + yY + zZ)/2, radius unchecked | 0.000 | 32.000 | 0.250 | 32.000 |
| `density_from_ket` | Density matrix (unitless) | d, ket; outer product, no normalization | 0.000 | 32.000 | 0.346 | 32.000 |
| `depolarize` | Channel output matrix (unitless) | d, p, rho; (1 − p)rho + p Tr(rho)I/d | 0.132 | 32.000 | 0.154 | 32.000 |
| `entanglement_of_formation` | Entanglement of formation (bits) | Two-qubit rho; binary entropy from concurrence | 3.250 | 32.000 | 0.831 | 32.000 |
| `fidelity` | Squared Uhlmann fidelity (unitless) | d, rho, sigma; (Tr sqrt(sqrt(rho) sigma sqrt(rho)))² | 8.500 | 64.000 | 4.119 | 32.000 |
| `haar_state` | Normalized ket (unitless) | d, 2d standard normal samples; no internal RNG | 0.500 | 32.000 | 0.324 | 32.000 |
| `haar_unitary` | Unitary matrix (unitless) | d, 2d² standard normal samples; two-pass modified Gram-Schmidt | 1.000 | 32.000 | 0.818 | 32.000 |
| `hermitian_eigen` | Eigenvalues and eigenvectors (input units; unitless) | d, Hermitian a; ascending values, eigenvectors in columns | 1.101 | 32.000 | 0.849 | 32.000 |
| `hermitian_eigenvalues` | Eigenvalues (same units as a) | d, Hermitian a; cyclic complex Jacobi, ascending values | 1.509 | 32.000 | 1.981 | 32.000 |
| `kraus_from_choi` | Kraus blocks and operator count (unitless) | d, PSD Choi matrix; d² ≤ 64, eigenvalues above cutoff | 0.789 | 32.000 | 0.789 | 32.000 |
| `kron` | Kronecker product (product of input units) | da, a, db, b; da × db ≤ 64 | 0.000 | 32.000 | 0.252 | 32.000 |
| `log_negativity` | Logarithmic negativity (bits) | da, db, Hermitian rho; log2 of partial-transpose trace norm | 1.443 | 32.000 | 0.223 | 32.000 |
| `negativity` | Negativity (unitless) | da, db, Hermitian rho; sum of negative partial-transpose eigenvalue magnitudes | 0.500 | 32.000 | 0.551 | 32.000 |
| `partial_trace` | Reduced matrix (same units as rho) | da, db, Subsystem, rho; trace out A or B | 0.000 | 32.000 | 0.250 | 32.000 |
| `partial_transpose` | Partial transpose (same units as rho) | da, db, Subsystem, rho; transpose A or B, Peres criterion | 0.000 | 32.000 | 0.000 | 32.000 |
| `pauli_expectation` | Pauli expectation value (unitless) | Pauli string, rho; 1 to 6 qubits, first qubit most significant | 0.000 | 32.000 | 0.125 | 32.000 |
| `psd_sqrt` | PSD square root (square root of input units) | d, Hermitian PSD a; spectral square root with cutoff | 3.000 | 32.000 | 2.626 | 32.000 |
| `ptm_from_kraus` | Pauli transfer matrix (unitless) | n_qubits, Kraus blocks; 1 to 3 qubits, I/X/Y/Z base-4 order | 0.794 | 32.000 | 0.450 | 32.000 |
| `purity` | Purity Tr(rho²) (unitless) | d, Hermitian rho; trace not checked | 0.250 | 32.000 | 0.276 | 32.000 |
| `qubit_channel_kraus` | Kraus blocks and operator count (unitless) | QubitChannel, p; flip, damping, or depolarizing channel | 0.000 | 32.000 | 0.354 | 32.000 |
| `relative_entropy` | Quantum relative entropy (bits) | d, rho, sigma; NoValue outside sigma support | 9.000 | 128.000 | 6.250 | 64.000 |
| `renyi_entropy` | Rényi entropy (bits) | d, alpha, rho; alpha > 0, alpha = 1 uses von Neumann entropy | 3.095 | 32.000 | 1.153 | 32.000 |
| `shannon_entropy` | Shannon entropy (bits) | Nonnegative weights p; sum not checked, zero terms omitted | 0.000 | 32.000 | 0.098 | 32.000 |
| `superoperator_from_kraus` | Superoperator (unitless) | d, Kraus blocks; column-stacking vec convention, d² ≤ 64 | 0.000 | 32.000 | 0.469 | 32.000 |
| `trace_distance` | Trace distance (unitless) | d, Hermitian rho, sigma; half the trace norm of rho − sigma | 0.427 | 32.000 | 0.293 | 32.000 |
| `von_neumann_entropy` | von Neumann entropy (bits) | d, Hermitian PSD rho; spectral −sum lambda log2(lambda) | 0.869 | 32.000 | 0.537 | 32.000 |

## Errors and input rules

`Error` is a non-exhaustive enum implementing `Display` and `core::error::Error`:

- `InvalidInput { name, reason }`: invalid dimensions, wrong input lengths, short output/work
  slices, non-finite entries, non-Hermitian inputs where required, negative eigenvalues below
  the PSD cutoff, or parameters outside their ranges. `name` identifies the argument.
- `NoValue { reason }`: Jacobi nonconvergence, relative entropy outside the second state's
  support, zero trace norm for logarithmic negativity, zero Haar sample norm, or dependent
  Haar unitary sample columns.

For general matrix routines, `1 ≤ d ≤ MAX_DIM = 64`; bipartite routines require `da × db ≤ 64`.
Choi/superoperator conversions require `d² ≤ 64`. Pauli expectations accept 1 to 6 qubits;
Pauli transfer matrices accept 1 to 3 qubits. Input matrices have exactly `d²` entries.
Output and work slices need at least the lengths in each function's rustdoc; unused tails stay unchanged.
Kraus slices contain a nonempty sequence of row-major `d²` blocks.
Channel probabilities require finite `0 ≤ p ≤ 1`; Rényi order requires finite `alpha > 0`.
The library does not check unit trace, ket normalization, weight sums, Bloch radius, or Kraus completeness.
Callers must ensure physical states and trace-preserving channels where their application requires them.

Hermitian checks allow component differences up to `64 epsilon m`, where `m` is the largest
absolute real or imaginary input part. Computation then reads the lower triangle and real diagonal.
PSD spectral calculations use cutoff `c = 8 d epsilon max(abs(lambda))`: eigenvalues within
`[-c, c]` count as zero; values below `-c` are invalid. Negativity uses no eigenvalue cutoff.
See [the specs](spec/) for argument rules and [PLAN.md](PLAN.md) for conventions.

Functions are generic over sealed `Float`, implemented only for `f32` and `f64`.
Choose a type with an input suffix such as `1.0_f32` or `1.0_f64`; all slices in a call use that type.
The default feature is `std`. For `no_std`, set `default-features = false` on the dependency.
The crate allocates nothing, uses no unsafe code, and takes output/work slices from callers.
Transcendental math goes through `libm`.

## Accuracy and validation

The [report](docs/validation-report.json) covers 31 functions: 505 fixture rows per precision, including 94 error rows and 373 route X comparisons.
Route O uses mpmath definitions at 60 digits; route S independently checks those values during generation.
Route X uses numpy/scipy float64 where available; route P tests identities and round trips in Rust.
Route X is absent for qubit-channel Kraus values and two singular relative-entropy cases; route S checks them.
Measurements describe fixtures, not a global accuracy guarantee; near-equal-state Bures distance has larger bounds.
Rényi orders near 1, other than exactly 1, are not measured; see [PLAN.md](PLAN.md#sources-and-validation-routes).

## C library

The C library `capi/` gives every function to C with the bits of the Rust result,
in f64 and f32, also without `std`. It uses `unsafe` only at the C boundary;
the Rust crate has no unsafe code. It is not published; see [docs/c-api.md](docs/c-api.md).

A pure Go port of every function is in `go/` (package `qinfo`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).

## JavaScript and WebAssembly

The WebAssembly module `wasm/` and JavaScript wrapper `wasm/js/` expose the 31 C-library functions in f64 and f32.
The wrapper `@ricemath/qinfo` is private and not published; see [docs/wasm.md](docs/wasm.md) for build steps and a Node example.

## Python

The package `pyrmathqinfo` in `python/` binds the C library with ctypes (standard library only).
It exposes the 31 functions in f64 and f32, replayed bit for bit against the fixtures.
The PyPI package is `pyrmathqinfo` (`pip install pyrmathqinfo`): platform wheels with the C library inside. See [docs/python.md](docs/python.md) for setup, API details, and a checked example.
The Perl binding `Math::RiceMath::Qinfo` uses FFI::Platypus and the C library; it is not on CPAN. See [docs/perl.md](docs/perl.md).

- [Excel add-in](docs/excel.md)
- [Excel XLL](docs/excel-xll.md)
- MATLAB/Octave functions in `ricemath.qinfo` bind the C library; see [docs/matlab.md](docs/matlab.md).

## Citations and licence

The [specs](spec/) record these mathematical citations with `read: none` and `locator: missing`:

- Nielsen and Chuang, *Quantum Computation and Quantum Information*: state and quantum-information definitions.
- Watrous, *The Theory of Quantum Information*: entropies and channel representations.
- Golub and Van Loan, *Matrix Computations*: Jacobi eigen decomposition.
- Peres (1996), *Separability criterion for density matrices*: partial transpose.
- Vidal and Werner (2002), *Computable measure of entanglement*: negativity.
- Uhlmann (1976), *The transition probability in the state space of a \*-algebra*: fidelity.
- Wootters (1998), *Entanglement of formation of an arbitrary state of two qubits*: concurrence.
- Mezzadri (2007), *How to generate random matrices from the classical compact groups*: Haar sampling.

Specs also cite mpmath 1.4.1 (BSD-3-Clause) with `read: none`, located at the generator's routes O/S
(documentation only). numpy 2.5.5 and scipy 1.18.1 (BSD-3-Clause) supply route X values.
Their packages were called for values; their source was not read. toqito (MIT) is named as a reference
with `read: none`, `locator: missing`; it was not installed, read, or called.
No source text was read for the formulas. See [PROVENANCE.md](PROVENANCE.md) and [NOTICE](NOTICE).

Licence: `MIT OR Apache-2.0`, as declared in [Cargo.toml](Cargo.toml).
