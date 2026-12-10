# ricemath-qinfo

This crate calculates quantum information quantities in Rust.
It is for engineers and scientists who work with qubits and small quantum systems.
It gives density matrices, entropy in bits, Uhlmann fidelity, Wootters concurrence, Kraus channels and Haar sampling.
A complex Jacobi eigen solver calculates the spectra.

- `no_std`: the default feature is `std`, and you can disable it.
- No allocation: you give the output and work slices.
- No unsafe code.
- Generic over `f32` and `f64`.
- Same bits on every platform: all transcendental math goes through `libm`.

## Install

```sh
cargo add ricemath-qinfo
```

Or add this line to the `[dependencies]` table of your Cargo.toml:

```toml
ricemath-qinfo = "0.1"
```

For `no_std`, set `default-features = false` on the dependency.

## Example

This example calculates the density matrix and the purity of a pure qubit.
Then it depolarizes the state and calculates the purity again:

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

## What you can calculate

The [how-to guide index and function chooser](docs/guide/index.md) helps you find a function.
Or choose a task below:

- [Compute density matrices, purity, and Hermitian eigenvalues](docs/guide/density-matrices-and-hermitian-eigenvalues.md).
- [Compute Kronecker products and partial traces](docs/guide/kronecker-products-and-partial-traces.md).
- [Compute partial transposes, negativity, and concurrence](docs/guide/partial-transpose-negativity-and-concurrence.md).
- [Compute Shannon, von Neumann, Rényi, and relative entropy](docs/guide/shannon-von-neumann-renyi-relative-entropy.md).
- [Compare states with fidelity, trace distance, and Bures distance](docs/guide/fidelity-trace-distance-and-bures-distance.md).
- [Convert Bloch vectors and compute Pauli expectations](docs/guide/bloch-vectors-and-pauli-expectations.md).
- [Apply qubit channels and convert Kraus, Choi, and Pauli representations](docs/guide/qubit-channels-and-kraus-choi-representations.md).
- [Sample Haar random states and unitaries](docs/guide/haar-random-states-and-unitaries.md).

## Function index

[src/lib.rs](src/lib.rs) re-exports all 31 free functions below.
Matrix outputs go into slices that you give. Scalar outputs and operator counts are return values.
All functions return `Result<_, Error>`. Matrices are row-major `Complex<T>` slices.
Dimensions and counts have no unit. Quantum states, kets, Bloch vectors, Pauli operators,
Kraus operators, normal samples, `p` and `alpha` have no unit.
General operator matrices can have units of your application, as the table shows.

The last four columns come from [the validation report](docs/validation-report.json).
Error is the largest measured component error, in units of `epsilon × scale`.
Bound is the largest fixture coefficient `k`. Each row is tested against its own bound, which can be smaller.
A rounded `0.000` does not mean exact agreement. [PLAN.md, C9](PLAN.md#design-points) defines the scale.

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

`Error` is a non-exhaustive enum. It implements `Display` and `core::error::Error`. It has two variants:

- `InvalidInput { name, reason }`: an input is not valid. Examples are bad dimensions, wrong input lengths,
  short output or work slices, non-finite entries, non-Hermitian inputs where Hermitian is necessary,
  negative eigenvalues below the PSD cutoff, and parameters out of range. `name` identifies the argument.
- `NoValue { reason }`: no value exists. Examples are Jacobi nonconvergence, relative entropy outside the
  support of the second state, zero trace norm for logarithmic negativity, zero Haar sample norm,
  and dependent columns in a Haar unitary sample.

General matrix functions need `1 ≤ d ≤ MAX_DIM = 64`. Bipartite functions need `da × db ≤ 64`.
Choi and superoperator conversions need `d² ≤ 64`.
Pauli expectations accept 1 to 6 qubits. Pauli transfer matrices accept 1 to 3 qubits.
Input matrices have exactly `d²` entries.
Output and work slices need at least the lengths in the rustdoc of each function. Unused tails do not change.
Kraus slices hold one or more row-major blocks of `d²` entries.
Channel probabilities need a finite `p` with `0 ≤ p ≤ 1`. The Rényi order needs a finite `alpha > 0`.
The library does not check unit trace, ket normalization, weight sums, Bloch radius or Kraus completeness.
If your application needs physical states or trace-preserving channels, you must make sure of them.

Hermitian checks accept component differences up to `64 epsilon m`.
Here `m` is the largest absolute real or imaginary part of the input.
Then the calculation reads only the lower triangle and the real diagonal.
PSD spectral calculations use the cutoff `c = 8 d epsilon max(abs(lambda))`.
Eigenvalues in `[-c, c]` count as zero. Values below `-c` are not valid.
Negativity uses no eigenvalue cutoff.
[The specs](spec/) give the argument rules. [PLAN.md](PLAN.md) gives the conventions.

## Number types and features

The functions are generic over the sealed trait `Float`. Only `f32` and `f64` implement it.
Choose the type with a suffix on an input, for example `1.0_f32` or `1.0_f64`.
All slices in one call use that type.
The default feature is `std`. For `no_std`, set `default-features = false` on the dependency.
The crate allocates nothing and uses no unsafe code. You give the output and work slices.
All transcendental math goes through `libm`.

## Accuracy and validation

The [report](docs/validation-report.json) covers 31 functions.
It has 505 fixture rows for each precision, with 94 error rows and 373 route X comparisons.
Route O uses mpmath definitions at 60 digits. Route S checks those values independently during generation.
Route X uses numpy/scipy float64 where available. Route P tests identities and round trips in Rust.
Route X is absent for qubit-channel Kraus values and for two singular relative-entropy cases. Route S checks them.
The measurements describe the fixtures. They are not a global accuracy guarantee.
Bures distance between nearly equal states has larger bounds.
Rényi orders near 1, other than exactly 1, are not measured.
See [PLAN.md](PLAN.md#sources-and-validation-routes).

## Other languages

### Python

The package `pyrmathqinfo` in `python/` binds the C library with ctypes (standard library only).
It exposes the 31 functions in f64 and f32, replayed bit for bit against the fixtures.
The PyPI package is `pyrmathqinfo` (`pip install pyrmathqinfo`): platform wheels with the C library inside.
Status: complete, not yet published. See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains a binding over the Rust crate for C (`capi/`).
Status: complete, not yet published. See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a binding over the C library for WebAssembly and JavaScript (`wasm/`).
The JavaScript package on npm is `@ricemath/qinfo`.
Install it with this command:

```sh
npm install @ricemath/qinfo
```

Status: complete, not yet published. See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port for Go (`go/`, package `qinfo`).
Status: complete, not yet published.
Install: `go get ricemath.com/qinfo@latest`. Documentation: https://pkg.go.dev/ricemath.com/qinfo.
See [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a binding over the C library for Perl (`Math::RiceMath::Qinfo`).
The Perl binding uses FFI::Platypus and the C library; it is not on CPAN.
Status: complete, not yet published. See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains a binding over the C library for Excel, as an Office add-in.
Status: complete, not yet published. See [docs/excel.md](docs/excel.md).

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for Excel, as an XLL add-in.
Status: complete, not yet published. See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave (`ricemath.qinfo`).
Status: complete, not yet published. See [docs/matlab.md](docs/matlab.md).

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

The specs also cite mpmath 1.4.1 (BSD-3-Clause) with `read: none`, located at the generator routes O and S
(documentation only). numpy 2.5.5 and scipy 1.18.1 (BSD-3-Clause) supply the route X values.
These packages were called for values. Their source was not read.
The specs name toqito (MIT) as a reference with `read: none` and `locator: missing`.
It was not installed, read or called.
No source text was read for the formulas. See [PROVENANCE.md](PROVENANCE.md) and [NOTICE](NOTICE).

Licence: `MIT OR Apache-2.0`, as Cargo.toml declares.
