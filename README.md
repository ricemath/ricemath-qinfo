# ricemath-qinfo

**Languages:** [Rust](https://github.com/ricemath/ricemath-qinfo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-qinfo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-qinfo/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-qinfo/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-qinfo/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-qinfo/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-qinfo/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-qinfo/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-qinfo/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-qinfo/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-qinfo/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-qinfo/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-qinfo/blob/main/vb/README.md)

ricemath-qinfo is a library of ready-made calculations about quantum information. Quantum information is the science of storing and moving data in very small physical systems, such as a single atom or a particle of light. A person who builds or tests such a system needs numbers that say what state it is in, how much noise hurts it, and how strongly its parts are linked. This library gives those numbers. This page is for Rust programmers.

The crate has these features:

- `no_std`: the default feature is `std`, and you can disable it.
- No allocation: you give the output and work slices.
- No unsafe code in the default build. The optional feature `simd` uses unsafe code for the processor instructions, in `src/simd/` only.
- Generic over `f32` and `f64`.
- Same bits on every platform: all transcendental math goes through `libm`.
- Sources: the [bibliography](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/bibliography.md) names the source of each public function.

## Install

See the [worked examples](docs/pages/examples.md) for more calculations from daily work.

Install the Perl package `Math::RiceMath::Qinfo` from CPAN with `cpanm Math::RiceMath::Qinfo`. This also installs the C library through Alien::RiceMath. See the [Perl install guide](docs/perl.md) for the steps to build it from the source instead.

Run this command in your project:

```sh
cargo add ricemath-qinfo
```

Or add this line to the `[dependencies]` table of your Cargo.toml:

```toml
ricemath-qinfo = "0.1"
```

- Supported Rust version: 1.85 or newer (edition 2024).
- Platforms: all platforms that Rust supports. The results have the same bits on each platform.
- For `no_std`, set `default-features = false` on the dependency.
- Import the functions that you need. For example: `use ricemath_qinfo::{Complex, density_from_ket, purity};`

## SIMD batches

The optional `simd` feature is off by default. To turn it on, use:

```toml
ricemath-qinfo = { version = "0.1", features = ["simd"] }
```

It uses AVX2 on supported x86-64 processors with `std`, and NEON on ARM64.
Other targets use the scalar kernel. The batch functions process many inputs
in one call. Their results have the same bits as the scalar functions.
The SIMD kernels use unsafe intrinsics inside the crate.
See the [measured batch timings](docs/benchmarks.md) for speed and test commands.

## Quick start

This program makes the density matrix of a pure qubit. A density matrix is a table of complex numbers that describes a state. The program calculates the purity. Purity is 1 for a pure state. Then the program mixes the state with noise and calculates the purity again.

```rust
use ricemath_qinfo::{Complex, density_from_ket, depolarize, purity};
let ket = [Complex::real(1.0_f64), Complex::zero()];
let mut rho = [Complex::zero(); 4];
density_from_ket(2, &ket, &mut rho).unwrap();
let p = purity(2, &rho).unwrap();
println!("pure: {p}");
let mut mixed = [Complex::zero(); 4];
depolarize(2, 1.0, &rho, &mut mixed).unwrap();
let mixed_purity = purity(2, &mixed).unwrap();
println!("mixed: {mixed_purity}");

```

Printed result:

```text
pure: 1
mixed: 0.5
```

This program shows an error. The input has 3 entries, but a qubit table needs 4.

```rust
use ricemath_qinfo::{Complex, purity};
let bad = [Complex::real(1.0_f64); 3];
match purity(2, &bad) {
    Ok(p) => println!("purity {p}"),
    Err(error) => println!("error: {error}"),
}

```

Printed result:

```text
error: invalid input rho: has the wrong length
```

## Functions

**Number types.** Each function `name` takes `f64`. `name_f32` takes `f32` and rounds one time. `name_u` takes measured numbers, that is, values with their error; no function of this release has one yet. `name_ratio` takes integers and exact ratios such as `(1, 2)`. The result of `name_ratio` is exact only where the list gives a formula; then it is a `Fraction`. Otherwise it is the `f64` of the plain function, rounded one time. A 64-bit integer that `f64` cannot hold, such as `9007199254740993`, is an error, not a rounded value. The list of all the forms is in `docs/number-forms.tsv`. Examples: `shannon_entropy(&[0.5, 0.5])` gives `1.0` (in bits); `shannon_entropy_ratio(&[(1, 2), (1, 2)], &mut [0.0; 2])` gives `1.0`; for a function with a native `f32` form, `shannon_entropy::<f32>(&[0.5, 0.5])` gives `1.0`.

Task guides:

- [Compute density matrices, purity, and Hermitian eigenvalues](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/guide/density-matrices-and-hermitian-eigenvalues.md).
- [Compute Kronecker products and partial traces](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/guide/kronecker-products-and-partial-traces.md).
- [Compute partial transposes, negativity, and concurrence](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/guide/partial-transpose-negativity-and-concurrence.md).
- [Compute Shannon, von Neumann, Rényi, and relative entropy](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/guide/shannon-von-neumann-renyi-relative-entropy.md).
- [Compare states with fidelity, trace distance, and Bures distance](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/guide/fidelity-trace-distance-and-bures-distance.md).
- [Convert Bloch vectors and compute Pauli expectations](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/guide/bloch-vectors-and-pauli-expectations.md).
- [Apply qubit channels and convert Kraus, Choi, and Pauli representations](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/guide/qubit-channels-and-kraus-choi-representations.md).
- [Sample Haar random states and unitaries](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/guide/haar-random-states-and-unitaries.md).

All 31 free functions are re-exported at the root of the crate.
Matrix outputs go into slices that you give. Scalar outputs and operator counts are return values.
All functions return `Result<_, Error>`. Matrices are row-major `Complex<T>` slices.
Row-major means that the slice holds the first row, then the second row, and so on.
Dimensions and counts have no unit. Quantum states, kets, Bloch vectors, Pauli operators,
Kraus operators, normal samples, `p` and `alpha` have no unit.
General operator matrices can have units of your application, as the table shows.

The last four columns come from [the validation report](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/validation-report.json).
Error is the largest measured component error, in units of `epsilon × scale`.
Bound is the largest allowed error coefficient `k`. Each function is tested against its own bound, which can be smaller.
A rounded `0.000` does not mean exact agreement.

- [`apply_kraus`](#apply_kraus): returns Channel output matrix (unitless); inputs d, Kraus blocks, rho; sums K rho K†. f64 error 0.810; f64 bound 32.000; f32 error 0.711; f32 bound 32.000.
- [`bloch_vector`](#bloch_vector): returns Bloch vector [x, y, z] (unitless); inputs Qubit rho; Pauli coordinates, no normalization. f64 error 0.000; f64 bound 32.000; f32 error 0.000; f32 bound 32.000.
- [`bures_distance`](#bures_distance): returns Bures distance (unitless); inputs d, rho, sigma; sqrt(Tr rho + Tr sigma − 2 sqrt(F)). f64 error 498203.962; f64 bound 4194304.000; f32 error 7.771; f32 bound 64.000.
- [`choi_from_kraus`](#choi_from_kraus): returns Choi matrix (unitless); inputs d, Kraus blocks; input factor first, d² ≤ 64. f64 error 0.333; f64 bound 32.000; f32 error 0.541; f32 bound 32.000.
- [`concurrence`](#concurrence): returns Concurrence (unitless); inputs Two-qubit rho; Wootters formula. f64 error 3.000; f64 bound 32.000; f32 error 1.000; f32 bound 32.000.
- [`density_from_bloch`](#density_from_bloch): returns Qubit density matrix (unitless); inputs [x, y, z]; (I + xX + yY + zZ)/2, radius unchecked. f64 error 0.000; f64 bound 32.000; f32 error 0.250; f32 bound 32.000.
- [`density_from_ket`](#density_from_ket): returns Density matrix (unitless); inputs d, ket; outer product, no normalization. f64 error 0.000; f64 bound 32.000; f32 error 0.346; f32 bound 32.000.
- [`depolarize`](#depolarize): returns Channel output matrix (unitless); inputs d, p, rho; (1 − p)rho + p Tr(rho)I/d. f64 error 0.132; f64 bound 32.000; f32 error 0.154; f32 bound 32.000.
- [`entanglement_of_formation`](#entanglement_of_formation): returns Entanglement of formation (bits); inputs Two-qubit rho; binary entropy from concurrence. f64 error 3.250; f64 bound 32.000; f32 error 0.831; f32 bound 32.000.
- [`fidelity`](#fidelity): returns Squared Uhlmann fidelity (unitless); inputs d, rho, sigma; (Tr sqrt(sqrt(rho) sigma sqrt(rho)))². f64 error 8.500; f64 bound 64.000; f32 error 4.119; f32 bound 32.000.
- [`haar_state`](#haar_state): returns Normalized ket (unitless); inputs d, 2d standard normal samples; no internal RNG. f64 error 0.500; f64 bound 32.000; f32 error 0.324; f32 bound 32.000.
- [`haar_unitary`](#haar_unitary): returns Unitary matrix (unitless); inputs d, 2d² standard normal samples; two-pass modified Gram-Schmidt. f64 error 1.000; f64 bound 32.000; f32 error 0.818; f32 bound 32.000.
- [`hermitian_eigen`](#hermitian_eigen): returns Eigenvalues and eigenvectors (input units; unitless); inputs d, Hermitian a; ascending values, eigenvectors in columns. f64 error 1.101; f64 bound 32.000; f32 error 0.849; f32 bound 32.000.
- [`hermitian_eigenvalues`](#hermitian_eigenvalues): returns Eigenvalues (same units as a); inputs d, Hermitian a; cyclic complex Jacobi, ascending values. f64 error 1.509; f64 bound 32.000; f32 error 1.981; f32 bound 32.000.
- [`kraus_from_choi`](#kraus_from_choi): returns Kraus blocks and operator count (unitless); inputs d, PSD Choi matrix; d² ≤ 64, eigenvalues above cutoff. f64 error 0.789; f64 bound 32.000; f32 error 0.789; f32 bound 32.000.
- [`kron`](#kron): returns Kronecker product (product of input units); inputs da, a, db, b; da × db ≤ 64. f64 error 0.000; f64 bound 32.000; f32 error 0.252; f32 bound 32.000.
- [`log_negativity`](#log_negativity): returns Logarithmic negativity (bits); inputs da, db, Hermitian rho; log2 of partial-transpose trace norm. f64 error 1.443; f64 bound 32.000; f32 error 0.223; f32 bound 32.000.
- [`negativity`](#negativity): returns Negativity (unitless); inputs da, db, Hermitian rho; sum of negative partial-transpose eigenvalue magnitudes. f64 error 0.500; f64 bound 32.000; f32 error 0.551; f32 bound 32.000.
- [`partial_trace`](#partial_trace): returns Reduced matrix (same units as rho); inputs da, db, Subsystem, rho; trace out A or B. f64 error 0.000; f64 bound 32.000; f32 error 0.250; f32 bound 32.000.
- [`partial_transpose`](#partial_transpose): returns Partial transpose (same units as rho); inputs da, db, Subsystem, rho; transpose A or B, Peres criterion. f64 error 0.000; f64 bound 32.000; f32 error 0.000; f32 bound 32.000.
- [`pauli_expectation`](#pauli_expectation): returns Pauli expectation value (unitless); inputs Pauli string, rho; 1 to 6 qubits, first qubit most significant. f64 error 0.000; f64 bound 32.000; f32 error 0.125; f32 bound 32.000.
- [`psd_sqrt`](#psd_sqrt): returns PSD square root (square root of input units); inputs d, Hermitian PSD a; spectral square root with cutoff. f64 error 3.000; f64 bound 32.000; f32 error 2.626; f32 bound 32.000.
- [`ptm_from_kraus`](#ptm_from_kraus): returns Pauli transfer matrix (unitless); inputs n_qubits, Kraus blocks; 1 to 3 qubits, I/X/Y/Z base-4 order. f64 error 0.794; f64 bound 32.000; f32 error 0.450; f32 bound 32.000.
- [`purity`](#purity): returns Purity Tr(rho²) (unitless); inputs d, Hermitian rho; trace not checked. f64 error 0.250; f64 bound 32.000; f32 error 0.276; f32 bound 32.000.
- [`qubit_channel_kraus`](#qubit_channel_kraus): returns Kraus blocks and operator count (unitless); inputs QubitChannel, p; flip, damping, or depolarizing channel. f64 error 0.000; f64 bound 32.000; f32 error 0.354; f32 bound 32.000.
- [`relative_entropy`](#relative_entropy): returns Quantum relative entropy (bits); inputs d, rho, sigma; NoValue outside sigma support. f64 error 9.000; f64 bound 128.000; f32 error 6.250; f32 bound 64.000.
- [`renyi_entropy`](#renyi_entropy): returns Rényi entropy (bits); inputs d, alpha, rho; alpha > 0, alpha = 1 uses von Neumann entropy. f64 error 3.095; f64 bound 32.000; f32 error 1.153; f32 bound 32.000.
- [`shannon_entropy`](#shannon_entropy): returns Shannon entropy (bits); inputs Nonnegative weights p; sum not checked, zero terms omitted. f64 error 0.000; f64 bound 32.000; f32 error 0.098; f32 bound 32.000.
- [`superoperator_from_kraus`](#superoperator_from_kraus): returns Superoperator (unitless); inputs d, Kraus blocks; column-stacking vec convention, d² ≤ 64. f64 error 0.000; f64 bound 32.000; f32 error 0.469; f32 bound 32.000.
- [`trace_distance`](#trace_distance): returns Trace distance (unitless); inputs d, Hermitian rho, sigma; half the trace norm of rho − sigma. f64 error 0.427; f64 bound 32.000; f32 error 0.293; f32 bound 32.000.
- [`von_neumann_entropy`](#von_neumann_entropy): returns von Neumann entropy (bits); inputs d, Hermitian PSD rho; spectral −sum lambda log2(lambda). f64 error 0.869; f64 bound 32.000; f32 error 0.537; f32 bound 32.000.

### `bloch_vector`

- **In plain words:** Tells you where the state of one qubit sits in the Bloch ball. You need it when you want to see a qubit state as three simple numbers.

- **Type `Complex`:** A complex number. The public fields are `re` (the real part, type `T`) and `im` (the imaginary part, type `T`). `Complex::new(re, im)`, `Complex::real(re)`, `Complex::zero()` and `Complex::one()` make values.

- **Call:**

```rust
pub fn bloch_vector<T: Float>(
    rho: &[Complex<T>],
) -> Result<[T; 3], Error>
```

- **Inputs:**

- `rho`: type `&[Complex<T>]`; unit none; the density matrix of one qubit, 4 complex numbers, row-major, without units. Limits: All numbers must be finite. The table must be Hermitian.

- **Result:** `[T; 3]`. Three real numbers (x, y, z), without units. For a normal state each one is between -1 and 1.

- **Errors:**

- `Error::InvalidInput` (the `name` field shows the argument). It occurs when: `rho` does not have 4 entries, an entry is not a finite number, or the table is not Hermitian. Correct the named argument and call again.

- **Example:**

```rust
use ricemath_qinfo::{Complex, bloch_vector};
let rho = [Complex::real(0.5_f64); 4];
let r = bloch_vector(&rho).unwrap();
println!("{r:?}");

```

Printed result:

```text
[1.0, 0.0, 0.0]
```

- **Method:** It reads the Pauli X, Y and Z values straight from the entries of the table.

### `density_from_bloch`

- **In plain words:** Builds the density matrix of one qubit from its three Bloch numbers. You need it when you start from a point in the Bloch ball.

- **Call:**

```rust
pub fn density_from_bloch<T: Float>(
    r: [T; 3],
    out: &mut [Complex<T>],
) -> Result<(), Error>
```

- **Inputs:**

- `r`: type `[T; 3]`; unit none; three finite real numbers (x, y, z), without units. Limits: A normal state has a length of at most 1, but the function does not check this.
- `out`: type `&mut [Complex<T>]`; unit none; room for at least 4 complex numbers. Limits: none beyond the type.

- **Result:** Nothing (`()`). The 4 entries of the 2 by 2 density matrix, written into `out`, row-major.

- **Errors:**

- `Error::InvalidInput` (the `name` field shows the argument). It occurs when: a number of `r` is not finite, or `out` has fewer than 4 entries. Correct the named argument and call again.

- **Example:**

```rust
use ricemath_qinfo::{Complex, density_from_bloch};
let mut rho = [Complex::zero(); 4];
density_from_bloch([0.0_f64, 0.0, 1.0], &mut rho).unwrap();
println!("{:?}", rho.map(|c| c.re));

```

Printed result:

```text
[1.0, 0.0, 0.0, 0.0]
```

- **Method:** It adds the identity and x, y and z times the Pauli matrices, and halves the sum.

### `pauli_expectation`

- **In plain words:** Tells you the average result of a Pauli measurement on a state. You need it when you measure X, Y or Z on each qubit and want the mean value.

- **Type `Pauli`:** An enum with four variants: `Pauli::I`, `Pauli::X`, `Pauli::Y` and `Pauli::Z`.

- **Call:**

```rust
pub fn pauli_expectation<T: Float>(
    paulis: &[Pauli],
    rho: &[Complex<T>],
) -> Result<T, Error>
```

- **Inputs:**

- `paulis`: type `&[Pauli]`; unit none; a list of 1 to 6 Pauli letters (I, X, Y or Z), one for each qubit. Limits: The first letter acts on the first qubit.
- `rho`: type `&[Complex<T>]`; unit none; the density matrix, with 2 to the power of the list length on each side, row-major, finite and Hermitian, without units. Limits: none beyond the type.

- **Result:** `T`. One real number, without units. For a normal state it is between -1 and 1.

- **Errors:**

- `Error::InvalidInput` (the `name` field shows the argument). It occurs when: the list of Pauli letters is empty or longer than 6, or `rho` has the wrong size, has an entry that is not finite, or is not Hermitian. Correct the named argument and call again.

- **Example:**

```rust
use ricemath_qinfo::{Complex, Pauli, pauli_expectation};
let rho = [
    Complex::real(0.75_f64),
    Complex::zero(),
    Complex::zero(),
    Complex::real(0.25_f64),
];
let z = pauli_expectation(&[Pauli::Z], &rho).unwrap();
println!("{z}");

```

Printed result:

```text
0.5
```

- **Method:** It sums the matching entries of `rho` with their signs, and it never builds the big Pauli table.

### `apply_kraus`

- **In plain words:** Applies a channel to a state and gives you the new state. You need it to see what a noise does to a state.

- **Call:**

```rust
pub fn apply_kraus<T: Float>(
    d: usize,
    kraus: &[Complex<T>],
    rho: &[Complex<T>],
    out: &mut [Complex<T>],
    work: &mut [Complex<T>],
) -> Result<(), Error>
```

- **Inputs:**

- `d`: type `usize`; unit none; the dimension, from 1 to 64. Limits: none beyond the type.
- `kraus`: type `&[Complex<T>]`; unit none; the operators, one after the other, each `d` times `d` complex numbers, row-major, finite. Limits: none beyond the type.
- `rho`: type `&[Complex<T>]`; unit none; the state, `d*d` finite complex numbers. Limits: none beyond the type.
- `out`: type `&mut [Complex<T>]`; unit none; room for `d*d` entries. Limits: none beyond the type.
- `work`: type `&mut [Complex<T>]`; unit none; work space of at least `d*d` entries. Limits: none beyond the type.

- **Result:** Nothing (`()`). The new table, written into `out`, row-major.

- **Errors:**

- `Error::InvalidInput` (the `name` field shows the argument). It occurs when: `d` is outside 1 to 64, `kraus` is empty, is not a whole number of blocks, or has an entry that is not finite, `rho` has the wrong size or an entry that is not finite, or `out` or `work` is too short. Correct the named argument and call again.

- **Example:**

```rust
use ricemath_qinfo::{Complex, apply_kraus};
let x = [
    Complex::zero(),
    Complex::real(1.0_f64),
    Complex::real(1.0),
    Complex::zero(),
];
let rho = [
    Complex::real(1.0_f64),
    Complex::zero(),
    Complex::zero(),
    Complex::real(0.0_f64),
];
let mut out = [Complex::zero(); 4];
let mut work = [Complex::zero(); 4];
apply_kraus(2, &x, &rho, &mut out, &mut work).unwrap();
println!("{:?}", out.map(|c| c.re));

```

Printed result:

```text
[0.0, 0.0, 0.0, 1.0]
```

- **Method:** It sums K times `rho` times the conjugate transpose of K, for each operator K.

### `depolarize`

- **In plain words:** Mixes a state with pure noise. You need it to model white noise on a system of any size.

- **Call:**

```rust
pub fn depolarize<T: Float>(
    d: usize,
    p: T,
    rho: &[Complex<T>],
    out: &mut [Complex<T>],
) -> Result<(), Error>
```

- **Inputs:**

- `d`: type `usize`; unit none; the dimension, from 1 to 64. Limits: none beyond the type.
- `p`: type `T`; unit none; the share of noise, without units, from 0 to 1. Limits: 0 keeps the state and 1 gives the fully mixed state.
- `rho`: type `&[Complex<T>]`; unit none; the state, `d*d` finite complex numbers. Limits: none beyond the type.
- `out`: type `&mut [Complex<T>]`; unit none; room for `d*d` entries. Limits: none beyond the type.

- **Result:** Nothing (`()`). The new table, written into `out`, row-major.

- **Errors:**

- `Error::InvalidInput` (the `name` field shows the argument). It occurs when: `d` is outside 1 to 64, `p` is not finite or is outside 0 to 1, `rho` has the wrong size or an entry that is not finite, or `out` is too short. Correct the named argument and call again.

- **Example:**

```rust
use ricemath_qinfo::{Complex, depolarize};
let rho = [
    Complex::real(1.0_f64),
    Complex::zero(),
    Complex::zero(),
    Complex::real(0.0_f64),
];
let mut out = [Complex::zero(); 4];
depolarize(2, 0.5, &rho, &mut out).unwrap();
println!("{:?}", out.map(|c| c.re));

```

Printed result:

```text
[0.75, 0.0, 0.0, 0.25]
```

- **Method:** It computes (1 - `p`) times `rho` plus `p` times the trace of `rho` times the identity divided by `d`.

### `qubit_channel_kraus`

- **In plain words:** Gives you the Kraus operators of a common kind of noise on one qubit. You need them when you want to apply that noise to a state.

- **Type `QubitChannel`:** A non-exhaustive enum of qubit noise channels: `BitFlip`, `PhaseFlip`, `BitPhaseFlip` and `Depolarizing`.

- **Call:**

```rust
pub fn qubit_channel_kraus<T: Float>(
    channel: QubitChannel,
    p: T,
    out: &mut [Complex<T>],
) -> Result<usize, Error>
```

- **Inputs:**

- `channel`: type `QubitChannel`; unit none; the kind of noise (bit flip, phase flip, bit and phase flip, depolarizing, amplitude damping or phase damping). Limits: none beyond the type.
- `p`: type `T`; unit none; the strength of the noise, without units, from 0 to 1. Limits: none beyond the type.
- `out`: type `&mut [Complex<T>]`; unit none; room for at least 16 complex numbers. Limits: none beyond the type.

- **Result:** `usize`. The number of operators (2 to 4). The operators are written into `out`, each as 4 numbers, row-major.

- **Errors:**

- `Error::InvalidInput` (the `name` field shows the argument). It occurs when: `p` is not finite or is outside 0 to 1, or `out` has fewer than 16 entries. Correct the named argument and call again.

- **Example:**

```rust
use ricemath_qinfo::{Complex, QubitChannel, qubit_channel_kraus};
let mut out = [Complex::zero(); 16];
let count = qubit_channel_kraus(
    QubitChannel::BitFlip,
    0.25_f64,
    &mut out,
)
.unwrap();
println!("{count} operators");
println!("{:?}", out[..8].iter().map(|c| c.re).collect::<Vec<_>>());

```

Printed result:

```text
2 operators
[0.8660254037844386, 0.0, 0.0, 0.8660254037844386, 0.0, 0.5, 0.5, 0.0]
```

- **Method:** It writes the standard operators of the chosen noise, scaled by the square roots of `p` and 1 - `p`.

### `kron`

- **In plain words:** Joins two systems into one bigger system. You need it to describe two qubits when you know each qubit alone.

- **Call:**

```rust
pub fn kron<T: Float>(
    da: usize,
    a: &[Complex<T>],
    db: usize,
    b: &[Complex<T>],
    out: &mut [Complex<T>],
) -> Result<(), Error>
```

- **Inputs:**

- `da`: type `usize`; unit none; the size of table `a`, from 1. Limits: `da*db` is at most 64. A qubit has size 2.
- `a`: type `&[Complex<T>]`; unit any; the first table, `da*da` finite complex numbers, row-major. Limits: none beyond the type.
- `db`: type `usize`; unit none; the size of table `b`, from 1. Limits: `da*db` is at most 64.
- `b`: type `&[Complex<T>]`; unit any; the second table, `db*db` finite complex numbers, row-major. Limits: none beyond the type.
- `out`: type `&mut [Complex<T>]`; unit none; room for `(da*db)` squared entries. Limits: none beyond the type.

- **Result:** Nothing (`()`). The joint table, written into `out`, row-major. The first system is the most significant.

- **Errors:**

- `Error::InvalidInput` (the `name` field shows the argument). It occurs when: `da` or `db` is outside its range, `a` or `b` has the wrong size or an entry that is not finite, or `out` is too short. Correct the named argument and call again.

- **Example:**

```rust
use ricemath_qinfo::{Complex, kron};
let z = [
    Complex::real(1.0_f64),
    Complex::zero(),
    Complex::zero(),
    Complex::real(-1.0),
];
let two = [Complex::real(2.0_f64)];
let mut out = [Complex::zero(); 4];
kron(2, &z, 1, &two, &mut out).unwrap();
println!("{:?}", out.map(|c| c.re));

```

Printed result:

```text
[2.0, 0.0, 0.0, -2.0]
```

- **Method:** It multiplies each entry of `a` by the whole table `b`.

### `partial_trace`

- **In plain words:** Cuts one part away from a two-part system and keeps the other. You need it to ask what the state of one part is when you ignore the other.

- **Type `Subsystem`:** An enum with two variants. `Subsystem::A` is the first part and `Subsystem::B` is the second part of a two-part system.

- **Call:**

```rust
pub fn partial_trace<T: Float>(
    da: usize,
    db: usize,
    keep: Subsystem,
    rho: &[Complex<T>],
    out: &mut [Complex<T>],
) -> Result<(), Error>
```

- **Inputs:**

- `da`: type `usize`; unit none; the size of part A, from 1. Limits: `da*db` is at most 64.
- `db`: type `usize`; unit none; the size of part B, from 1. Limits: `da*db` is at most 64.
- `keep`: type `Subsystem`; unit none; the part to keep (A or B). Limits: none beyond the type.
- `rho`: type `&[Complex<T>]`; unit none; the joint table, `(da*db)` squared finite complex numbers. Limits: none beyond the type.
- `out`: type `&mut [Complex<T>]`; unit none; room for the kept table. Limits: none beyond the type.

- **Result:** Nothing (`()`). The table of the kept part, written into `out`, row-major.

- **Errors:**

- `Error::InvalidInput` (the `name` field shows the argument). It occurs when: `da` or `db` is outside its range, `rho` has the wrong size or an entry that is not finite, or `out` is too short. Correct the named argument and call again.

- **Example:**

```rust
use ricemath_qinfo::{Complex, Subsystem, partial_trace};
let mut rho = [Complex::zero(); 16];
for i in [0, 3, 12, 15] {
    rho[i] = Complex::real(0.5_f64);
}
let mut out = [Complex::zero(); 4];
partial_trace(2, 2, Subsystem::A, &rho, &mut out).unwrap();
println!("{:?}", out.map(|c| c.re));

```

Printed result:

```text
[0.5, 0.0, 0.0, 0.5]
```

- **Method:** It sums the entries that have the same position in the part that you drop.

### `concurrence`

- **In plain words:** Tells you how strongly two qubits are linked. You need it to check whether two qubits are entangled.

- **Call:**

```rust
pub fn concurrence<T: Float>(
    rho: &[Complex<T>],
    work: &mut [Complex<T>],
) -> Result<T, Error>
```

- **Inputs:**

- `rho`: type `&[Complex<T>]`; unit none; the density matrix of two qubits, 16 complex numbers, row-major, finite and Hermitian, without units. Limits: none beyond the type.
- `work`: type `&mut [Complex<T>]`; unit none; work space of at least 64 entries. Limits: none beyond the type.

- **Result:** `T`. One real number from 0 to 1. 0 means no entanglement and 1 means the strongest link.

- **Errors:**

- `Error::InvalidInput` (the `name` field shows the argument). It occurs when: `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has an eigenvalue that is clearly negative, `work` is too short, or the eigenvalue steps do not converge. Correct the named argument and call again.
- `Error::NoValue`. The inputs are valid, but no value exists for them. The cause is in the list above. Change the data, not the call.

- **Example:**

```rust
use ricemath_qinfo::{Complex, concurrence};
let mut rho = [Complex::zero(); 16];
for i in [0, 3, 12, 15] {
    rho[i] = Complex::real(0.5_f64);
}
let mut work = [Complex::zero(); 64];
let c = concurrence(&rho, &mut work).unwrap();
println!("{c}");

```

Printed result:

```text
0.9999999999999998
```

- **Method:** It uses the formula of Wootters, which takes the four square roots of the eigenvalues of a product with the flipped state.

### `entanglement_of_formation`

- **In plain words:** Tells you how many bits of entanglement two qubits hold. You need it when you want the link measured in bits.

- **Call:**

```rust
pub fn entanglement_of_formation<T: Float>(
    rho: &[Complex<T>],
    work: &mut [Complex<T>],
) -> Result<T, Error>
```

- **Inputs:**

- `rho`: type `&[Complex<T>]`; unit none; the density matrix of two qubits, 16 complex numbers, row-major, finite and Hermitian, without units. Limits: none beyond the type.
- `work`: type `&mut [Complex<T>]`; unit none; work space of at least 64 entries. Limits: none beyond the type.

- **Result:** `T`. One real number from 0 to 1, in bits.

- **Errors:**

- `Error::InvalidInput` (the `name` field shows the argument). It occurs when: `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has an eigenvalue that is clearly negative, `work` is too short, or the eigenvalue steps do not converge. Correct the named argument and call again.
- `Error::NoValue`. The inputs are valid, but no value exists for them. The cause is in the list above. Change the data, not the call.

- **Example:**

```rust
use ricemath_qinfo::{Complex, entanglement_of_formation};
let mut rho = [Complex::zero(); 16];
for i in [0, 3, 12, 15] {
    rho[i] = Complex::real(0.5_f64);
}
let mut work = [Complex::zero(); 64];
let e = entanglement_of_formation(&rho, &mut work).unwrap();
println!("{e} bits");

```

Printed result:

```text
0.9999999999999997 bits
```

- **Method:** It computes the concurrence and puts it into the binary entropy formula of Wootters.

### `bures_distance`

- **In plain words:** Tells you how far apart two states are, as a true distance that comes from the fidelity. You need it when you want a distance that follows how much states look alike.

- **Call:**

```rust
pub fn bures_distance<T: Float>(
    d: usize,
    rho: &[Complex<T>],
    sigma: &[Complex<T>],
    work: &mut [Complex<T>],
) -> Result<T, Error>
```

- **Inputs:**

- `d`: type `usize`; unit none; the dimension, from 1 to 64. Limits: none beyond the type.
- `rho`: type `&[Complex<T>]`; unit none; the first table, `d*d` complex numbers, row-major. Limits: Same rules as `sigma`.
- `sigma`: type `&[Complex<T>]`; unit none; two density matrices, finite, Hermitian and positive semidefinite, without units. Limits: none beyond the type.
- `work`: type `&mut [Complex<T>]`; unit none; work space of at least `4*d*d` entries. Limits: none beyond the type.

- **Result:** `T`. One real number from 0 to the square root of 2. 0 means that the states are equal.

- **Errors:**

- `Error::InvalidInput` (the `name` field shows the argument). It occurs when: `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the eigenvalue steps do not converge. Correct the named argument and call again.
- `Error::NoValue`. The inputs are valid, but no value exists for them. The cause is in the list above. Change the data, not the call.

- **Example:**

```rust
use ricemath_qinfo::{Complex, bures_distance};
let rho = [
    Complex::real(1.0_f64),
    Complex::zero(),
    Complex::zero(),
    Complex::real(0.0_f64),
];
let sigma = [
    Complex::real(0.5_f64),
    Complex::zero(),
    Complex::zero(),
    Complex::real(0.5_f64),
];
let mut work = [Complex::zero(); 64];
let b = bures_distance(2, &rho, &sigma, &mut work).unwrap();
println!("{b:.6}");

```

Printed result:

```text
0.765367
```

- **Method:** It computes the square root of (trace of `rho` + trace of `sigma` - 2 times the square root of the fidelity).

### `fidelity`

- **In plain words:** Tells you how much two states look alike. You need it to compare the state that you made with the state that you wanted.

- **Call:**

```rust
pub fn fidelity<T: Float>(
    d: usize,
    rho: &[Complex<T>],
    sigma: &[Complex<T>],
    work: &mut [Complex<T>],
) -> Result<T, Error>
```

- **Inputs:**

- `d`: type `usize`; unit none; the dimension, from 1 to 64. Limits: none beyond the type.
- `rho`: type `&[Complex<T>]`; unit none; the first table, `d*d` complex numbers, row-major. Limits: Same rules as `sigma`.
- `sigma`: type `&[Complex<T>]`; unit none; two density matrices, `d*d` complex numbers each, finite, Hermitian and positive semidefinite, without units. Limits: none beyond the type.
- `work`: type `&mut [Complex<T>]`; unit none; work space of at least `4*d*d` entries. Limits: none beyond the type.

- **Result:** `T`. One real number from 0 to 1. 1 means that the states are equal.

- **Errors:**

- `Error::InvalidInput` (the `name` field shows the argument). It occurs when: `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the eigenvalue steps do not converge. Correct the named argument and call again.
- `Error::NoValue`. The inputs are valid, but no value exists for them. The cause is in the list above. Change the data, not the call.

- **Example:**

```rust
use ricemath_qinfo::{Complex, fidelity};
let rho = [
    Complex::real(1.0_f64),
    Complex::zero(),
    Complex::zero(),
    Complex::real(0.0_f64),
];
let sigma = [
    Complex::real(0.5_f64),
    Complex::zero(),
    Complex::zero(),
    Complex::real(0.5_f64),
];
let mut work = [Complex::zero(); 64];
let f = fidelity(2, &rho, &sigma, &mut work).unwrap();
println!("{f}");

```

Printed result:

```text
0.5000000000000001
```

- **Method:** It uses the formula of Uhlmann: the square of the trace of the square root of the product that has the square root of `rho` on both sides of `sigma`.

### `trace_distance`

- **In plain words:** Tells you how well an observer can tell two states apart. You need it when you want the best chance to see a difference.

- **Call:**

```rust
pub fn trace_distance<T: Float>(
    d: usize,
    rho: &[Complex<T>],
    sigma: &[Complex<T>],
    work: &mut [Complex<T>],
) -> Result<T, Error>
```

- **Inputs:**

- `d`: type `usize`; unit none; the dimension, from 1 to 64. Limits: none beyond the type.
- `rho`: type `&[Complex<T>]`; unit none; the first table, `d*d` complex numbers, row-major. Limits: Same rules as `sigma`.
- `sigma`: type `&[Complex<T>]`; unit none; two Hermitian tables, `d*d` finite complex numbers each, without units. Limits: none beyond the type.
- `work`: type `&mut [Complex<T>]`; unit none; work space of at least `2*d*d` entries. Limits: none beyond the type.

- **Result:** `T`. One real number from 0 to 1 for states. 0 means that the states are equal.

- **Errors:**

- `Error::InvalidInput` (the `name` field shows the argument). It occurs when: `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, or is not Hermitian, `work` is too short, or the eigenvalue steps do not converge. Correct the named argument and call again.
- `Error::NoValue`. The inputs are valid, but no value exists for them. The cause is in the list above. Change the data, not the call.

- **Example:**

```rust
use ricemath_qinfo::{Complex, trace_distance};
let rho = [
    Complex::real(1.0_f64),
    Complex::zero(),
    Complex::zero(),
    Complex::real(0.0_f64),
];
let sigma = [
    Complex::real(0.5_f64),
    Complex::zero(),
    Complex::zero(),
    Complex::real(0.5_f64),
];
let mut work = [Complex::zero(); 64];
let t = trace_distance(2, &rho, &sigma, &mut work).unwrap();
println!("{t}");

```

Printed result:

```text
0.5
```

- **Method:** It takes half of the sum of the sizes of the eigenvalues of the difference.

### `hermitian_eigen`

- **In plain words:** Gives you the eigenvalues and the eigenvectors of a Hermitian table. You need it when you also want the special directions.

- **Call:**

```rust
pub fn hermitian_eigen<T: Float>(
    d: usize,
    a: &[Complex<T>],
    values: &mut [T],
    vectors: &mut [Complex<T>],
    work: &mut [Complex<T>],
) -> Result<(), Error>
```

- **Inputs:**

- `d`: type `usize`; unit none; the size, from 1 to 64. Limits: none beyond the type.
- `a`: type `&[Complex<T>]`; unit none; the Hermitian table, `d*d` finite complex numbers. Limits: none beyond the type.
- `values`: type `&mut [T]`; unit none; room for `d` real numbers. Limits: none beyond the type.
- `vectors`: type `&mut [Complex<T>]`; unit none; room for `d*d` entries. Limits: none beyond the type.
- `work`: type `&mut [Complex<T>]`; unit none; work space of at least `d*d` entries. Limits: none beyond the type.

- **Result:** Nothing (`()`). The eigenvalues in `values`, from small to large. The eigenvectors are the columns of `vectors`.

- **Errors:**

- `Error::InvalidInput` (the `name` field shows the argument). It occurs when: `d` is outside 1 to 64, `a` has the wrong size, has an entry that is not finite, or is not Hermitian, one of the output lists is too short, or the steps do not converge. Correct the named argument and call again.
- `Error::NoValue`. The inputs are valid, but no value exists for them. The cause is in the list above. Change the data, not the call.

- **Example:**

```rust
use ricemath_qinfo::{Complex, hermitian_eigen};
let a = [
    Complex::real(2.0_f64),
    Complex::real(1.0),
    Complex::real(1.0),
    Complex::real(2.0),
];
let mut values = [0.0_f64; 2];
let mut vectors = [Complex::zero(); 4];
let mut work = [Complex::zero(); 32];
hermitian_eigen(2, &a, &mut values, &mut vectors, &mut work).unwrap();
println!("{values:.6?}");

```

Printed result:

```text
[1.000000, 3.000000]
```

- **Method:** It uses the Jacobi rotation method and keeps the rotations as the eigenvectors.

### `hermitian_eigenvalues`

- **In plain words:** Gives you the eigenvalues of a Hermitian table, from small to large. You need it when you want only the numbers and not the directions.

- **Call:**

```rust
pub fn hermitian_eigenvalues<T: Float>(
    d: usize,
    a: &[Complex<T>],
    values: &mut [T],
    work: &mut [Complex<T>],
) -> Result<(), Error>
```

- **Inputs:**

- `d`: type `usize`; unit none; the size, from 1 to 64. Limits: none beyond the type.
- `a`: type `&[Complex<T>]`; unit none; the Hermitian table, `d*d` finite complex numbers, row-major. Limits: none beyond the type.
- `values`: type `&mut [T]`; unit none; room for `d` real numbers. Limits: none beyond the type.
- `work`: type `&mut [Complex<T>]`; unit none; work space of at least `d*d` entries. Limits: none beyond the type.

- **Result:** Nothing (`()`). The `d` eigenvalues, in `values`, from small to large. They have the same unit as the entries of `a`.

- **Errors:**

- `Error::InvalidInput` (the `name` field shows the argument). It occurs when: `d` is outside 1 to 64, `a` has the wrong size, has an entry that is not finite, or is not Hermitian, `values` or `work` is too short, or the steps do not converge. Correct the named argument and call again.
- `Error::NoValue`. The inputs are valid, but no value exists for them. The cause is in the list above. Change the data, not the call.

- **Example:**

```rust
use ricemath_qinfo::{Complex, hermitian_eigenvalues};
let a = [
    Complex::real(2.0_f64),
    Complex::real(1.0),
    Complex::real(1.0),
    Complex::real(2.0),
];
let mut values = [0.0_f64; 2];
let mut work = [Complex::zero(); 32];
hermitian_eigenvalues(2, &a, &mut values, &mut work).unwrap();
println!("{values:.6?}");

```

Printed result:

```text
[1.000000, 3.000000]
```

- **Method:** It uses the Jacobi rotation method on the Hermitian table.

### `psd_sqrt`

- **In plain words:** Gives you the square root of a table that has no negative eigenvalue. You need it for formulas that use the square root of a state.

- **Call:**

```rust
pub fn psd_sqrt<T: Float>(
    d: usize,
    a: &[Complex<T>],
    out: &mut [Complex<T>],
    work: &mut [Complex<T>],
) -> Result<(), Error>
```

- **Inputs:**

- `d`: type `usize`; unit none; the size, from 1 to 64. Limits: none beyond the type.
- `a`: type `&[Complex<T>]`; unit none; the Hermitian table, `d*d` finite complex numbers, positive semidefinite. Limits: none beyond the type.
- `out`: type `&mut [Complex<T>]`; unit none; room for `d*d` entries. Limits: none beyond the type.
- `work`: type `&mut [Complex<T>]`; unit none; work space of at least `2*d*d` entries. Limits: none beyond the type.

- **Result:** Nothing (`()`). The square root table, written into `out`, row-major. Multiplied by itself, it gives `a`.

- **Errors:**

- `Error::InvalidInput` (the `name` field shows the argument). It occurs when: `d` is outside 1 to 64, `a` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `out` or `work` is too short, or the steps do not converge. Correct the named argument and call again.
- `Error::NoValue`. The inputs are valid, but no value exists for them. The cause is in the list above. Change the data, not the call.

- **Example:**

```rust
use ricemath_qinfo::{Complex, psd_sqrt};
let a = [
    Complex::real(4.0_f64),
    Complex::zero(),
    Complex::zero(),
    Complex::real(9.0),
];
let mut out = [Complex::zero(); 4];
let mut work = [Complex::zero(); 32];
psd_sqrt(2, &a, &mut out, &mut work).unwrap();
println!("{:.6?}", out.map(|c| c.re));

```

Printed result:

```text
[2.000000, 0.000000, 0.000000, 3.000000]
```

- **Method:** It finds the eigenvalues and eigenvectors, and rebuilds the table with the square roots of the eigenvalues.

### `relative_entropy`

- **In plain words:** Tells you how bad it is to take one state for another. You need it to compare a real state with a model of it. The order of the two states matters.

- **Call:**

```rust
pub fn relative_entropy<T: Float>(
    d: usize,
    rho: &[Complex<T>],
    sigma: &[Complex<T>],
    work: &mut [Complex<T>],
) -> Result<T, Error>
```

- **Inputs:**

- `d`: type `usize`; unit none; the size, from 1 to 64. Limits: none beyond the type.
- `rho`: type `&[Complex<T>]`; unit none; the first table, `d*d` complex numbers, row-major. Limits: Same rules as `sigma`.
- `sigma`: type `&[Complex<T>]`; unit none; two density matrices, `d*d` finite complex numbers each, Hermitian, without units. Limits: none beyond the type.
- `work`: type `&mut [Complex<T>]`; unit none; work space of at least `3*d*d` entries. Limits: none beyond the type.

- **Result:** `T`. One real number, 0 or more, in bits. It can be infinite when `rho` has weight where `sigma` has none.

- **Errors:**

- `Error::InvalidInput` (the `name` field shows the argument). It occurs when: `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the steps do not converge. Correct the named argument and call again.
- `Error::NoValue`. The inputs are valid, but no value exists for them. The cause is in the list above. Change the data, not the call.

- **Example:**

```rust
use ricemath_qinfo::{Complex, relative_entropy};
let rho = [
    Complex::real(0.75_f64),
    Complex::zero(),
    Complex::zero(),
    Complex::real(0.25_f64),
];
let sigma = [
    Complex::real(0.5_f64),
    Complex::zero(),
    Complex::zero(),
    Complex::real(0.5_f64),
];
let mut work = [Complex::zero(); 64];
let s = relative_entropy(2, &rho, &sigma, &mut work).unwrap();
println!("{s:.6} bits");

```

Printed result:

```text
0.188722 bits
```

- **Method:** It finds the eigenvalues and eigenvectors of both tables and sums `rho` times the difference of the logarithms.

### `renyi_entropy`

- **In plain words:** Tells you how mixed a state is, with a setting that you choose. A high setting looks at the biggest eigenvalues. A low setting looks at all of them. You need it when one number is not enough.

- **Call:**

```rust
pub fn renyi_entropy<T: Float>(
    d: usize,
    alpha: T,
    rho: &[Complex<T>],
    work: &mut [Complex<T>],
) -> Result<T, Error>
```

- **Inputs:**

- `d`: type `usize`; unit none; the size, from 1 to 64. Limits: none beyond the type.
- `alpha`: type `T`; unit none; the setting, finite and more than 0, without units. Limits: none beyond the type.
- `rho`: type `&[Complex<T>]`; unit none; the density matrix, `d*d` finite complex numbers, Hermitian. Limits: none beyond the type.
- `work`: type `&mut [Complex<T>]`; unit none; work space of at least `d*d` entries. Limits: none beyond the type.

- **Result:** `T`. One real number, 0 or more, in bits. For `alpha` = 1 it is the von Neumann entropy.

- **Errors:**

- `Error::InvalidInput` (the `name` field shows the argument). It occurs when: `d` is outside 1 to 64, `alpha` is not finite or is 0 or less, `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the steps do not converge. Correct the named argument and call again.
- `Error::NoValue`. The inputs are valid, but no value exists for them. The cause is in the list above. Change the data, not the call.

- **Example:**

```rust
use ricemath_qinfo::{Complex, renyi_entropy};
let rho = [
    Complex::real(0.75_f64),
    Complex::zero(),
    Complex::zero(),
    Complex::real(0.25_f64),
];
let mut work = [Complex::zero(); 32];
let s = renyi_entropy(2, 2.0, &rho, &mut work).unwrap();
println!("{s:.6} bits");

```

Printed result:

```text
0.678072 bits
```

- **Method:** It takes the base-2 logarithm of the sum of the eigenvalues to the power `alpha`, and divides by 1 - `alpha`.

### `shannon_entropy`

- **In plain words:** Tells you how uncertain a set of chances is. You need it for ordinary chances, for example the results of a measurement.

- **Call:**

```rust
pub fn shannon_entropy<T: Float>(p: &[T]) -> Result<T, Error>
```

- **Inputs:**

- `p`: type `&[T]`; unit none; a list of chances, finite, not negative, without units. Limits: The list must not be empty. They should add up to 1, but the function does not check this.

- **Result:** `T`. One real number, 0 or more, in bits.

- **Errors:**

- `Error::InvalidInput` (the `name` field shows the argument). It occurs when: `p` is empty, has an entry that is not finite, or has a negative entry. Correct the named argument and call again.

- **Example:**

```rust
use ricemath_qinfo::shannon_entropy;
let h = shannon_entropy(&[0.5_f64, 0.25, 0.25]).unwrap();
println!("{h} bits");

```

Printed result:

```text
1.5 bits
```

- **Method:** It sums minus each chance times the base-2 logarithm of the chance, and skips the zeros.

### `von_neumann_entropy`

- **In plain words:** Tells you how mixed a quantum state is. 0 means that you know the state exactly. You need it to measure how much information a state lacks.

- **Call:**

```rust
pub fn von_neumann_entropy<T: Float>(
    d: usize,
    rho: &[Complex<T>],
    work: &mut [Complex<T>],
) -> Result<T, Error>
```

- **Inputs:**

- `d`: type `usize`; unit none; the size, from 1 to 64. Limits: none beyond the type.
- `rho`: type `&[Complex<T>]`; unit none; the density matrix, `d*d` finite complex numbers, Hermitian, without units. Limits: none beyond the type.
- `work`: type `&mut [Complex<T>]`; unit none; work space of at least `d*d` entries. Limits: none beyond the type.

- **Result:** `T`. One real number, 0 or more, in bits.

- **Errors:**

- `Error::InvalidInput` (the `name` field shows the argument). It occurs when: `d` is outside 1 to 64, `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the steps do not converge. Correct the named argument and call again.
- `Error::NoValue`. The inputs are valid, but no value exists for them. The cause is in the list above. Change the data, not the call.

- **Example:**

```rust
use ricemath_qinfo::{Complex, von_neumann_entropy};
let rho = [
    Complex::real(0.5_f64),
    Complex::zero(),
    Complex::zero(),
    Complex::real(0.5_f64),
];
let mut work = [Complex::zero(); 32];
let s = von_neumann_entropy(2, &rho, &mut work).unwrap();
println!("{s:.6} bits");

```

Printed result:

```text
1.000000 bits
```

- **Method:** It finds the eigenvalues and takes their Shannon entropy.

### `haar_state`

- **In plain words:** Turns random numbers into a random pure state of a system. You need it to test a method on states that are chosen in the fairest way. The library makes no random numbers, so you give them.

- **Call:**

```rust
pub fn haar_state<T: Float>(
    d: usize,
    normals: &[T],
    out: &mut [Complex<T>],
) -> Result<(), Error>
```

- **Inputs:**

- `d`: type `usize`; unit none; the dimension, from 1 to 64. Limits: none beyond the type.
- `normals`: type `&[T]`; unit none; exactly `2*d` finite random numbers from the standard normal distribution (mean 0, spread 1), without units. Limits: none beyond the type.
- `out`: type `&mut [Complex<T>]`; unit none; room for `d` complex numbers. Limits: none beyond the type.

- **Result:** Nothing (`()`). A ket of length 1, written into `out`.

- **Errors:**

- `Error::InvalidInput` (the `name` field shows the argument). It occurs when: `d` is outside 1 to 64, `normals` does not have exactly `2*d` finite numbers, `out` is too short, or all the numbers are zero. Correct the named argument and call again.
- `Error::NoValue`. The inputs are valid, but no value exists for them. The cause is in the list above. Change the data, not the call.

- **Example:**

```rust
use ricemath_qinfo::{Complex, haar_state};
let normals = [3.0_f64, 0.0, 4.0, 0.0];
let mut ket = [Complex::zero(); 2];
haar_state(2, &normals, &mut ket).unwrap();
println!("{:?}", ket.map(|c| c.re));

```

Printed result:

```text
[0.6, 0.8]
```

- **Method:** It uses pairs of numbers as complex numbers and divides them by their total length.

### `haar_unitary`

- **In plain words:** Turns random numbers into a random rotation of a system. A rotation is a table that keeps all lengths. You need it to test a method on rotations that are chosen in the fairest way.

- **Call:**

```rust
pub fn haar_unitary<T: Float>(
    d: usize,
    normals: &[T],
    out: &mut [Complex<T>],
) -> Result<(), Error>
```

- **Inputs:**

- `d`: type `usize`; unit none; the dimension, from 1 to 64. Limits: none beyond the type.
- `normals`: type `&[T]`; unit none; exactly `2*d*d` finite random numbers from the standard normal distribution (mean 0, spread 1), without units. Limits: none beyond the type.
- `out`: type `&mut [Complex<T>]`; unit none; room for `d*d` complex numbers. Limits: none beyond the type.

- **Result:** Nothing (`()`). A unitary table, written into `out`, row-major.

- **Errors:**

- `Error::InvalidInput` (the `name` field shows the argument). It occurs when: `d` is outside 1 to 64, `normals` does not have exactly `2*d*d` finite numbers, `out` is too short, or two columns depend on each other, so that one has length zero after the other is removed. Correct the named argument and call again.
- `Error::NoValue`. The inputs are valid, but no value exists for them. The cause is in the list above. Change the data, not the call.

- **Example:**

```rust
use ricemath_qinfo::{Complex, haar_unitary};
let normals = [1.0_f64, 0.0, 1.0, 0.0, 1.0, 0.0, -1.0, 0.0];
let mut u = [Complex::zero(); 4];
haar_unitary(2, &normals, &mut u).unwrap();
println!("{:.6?}", u.map(|c| c.re));

```

Printed result:

```text
[0.707107, 0.707107, 0.707107, -0.707107]
```

- **Method:** It makes the columns orthogonal one by one (the Gram-Schmidt method), with a positive real part on the diagonal of R.

### `log_negativity`

- **In plain words:** Tells you the entanglement of two parts as a number of bits. You need it when you want a measure that adds up for independent pairs.

- **Call:**

```rust
pub fn log_negativity<T: Float>(
    da: usize,
    db: usize,
    rho: &[Complex<T>],
    work: &mut [Complex<T>],
) -> Result<T, Error>
```

- **Inputs:**

- `da`: type `usize`; unit none; the size of part A, from 1. Limits: `da*db` is at most 64.
- `db`: type `usize`; unit none; the size of part B, from 1. Limits: `da*db` is at most 64.
- `rho`: type `&[Complex<T>]`; unit none; the joint density matrix, `(da*db)` squared complex numbers, row-major, finite and Hermitian. Limits: none beyond the type.
- `work`: type `&mut [Complex<T>]`; unit none; work space of at least `2*(da*db)` squared entries. Limits: none beyond the type.

- **Result:** `T`. One real number, 0 or more, in bits.

- **Errors:**

- `Error::InvalidInput` (the `name` field shows the argument). It occurs when: the same inputs are wrong as for `negativity`, or when the total size of all eigenvalues is zero. Correct the named argument and call again.
- `Error::NoValue`. The inputs are valid, but no value exists for them. The cause is in the list above. Change the data, not the call.

- **Example:**

```rust
use ricemath_qinfo::{Complex, log_negativity};
let mut rho = [Complex::zero(); 16];
for i in [0, 3, 12, 15] {
    rho[i] = Complex::real(0.5_f64);
}
let mut work = [Complex::zero(); 128];
let n = log_negativity(2, 2, &rho, &mut work).unwrap();
println!("{n} bits");

```

Printed result:

```text
1 bits
```

- **Method:** It takes the base-2 logarithm of the sum of the sizes of the eigenvalues of the partial transpose.

### `negativity`

- **In plain words:** Tells you how entangled two parts are, for parts of any size. You need it when the concurrence does not apply, for example for two parts that are larger than a qubit.

- **Call:**

```rust
pub fn negativity<T: Float>(
    da: usize,
    db: usize,
    rho: &[Complex<T>],
    work: &mut [Complex<T>],
) -> Result<T, Error>
```

- **Inputs:**

- `da`: type `usize`; unit none; the size of part A, from 1. Limits: `da*db` is at most 64.
- `db`: type `usize`; unit none; the size of part B, from 1. Limits: `da*db` is at most 64.
- `rho`: type `&[Complex<T>]`; unit none; the joint density matrix, finite and Hermitian, without units. Limits: none beyond the type.
- `work`: type `&mut [Complex<T>]`; unit none; work space of at least `2*(da*db)` squared entries. Limits: none beyond the type.

- **Result:** `T`. One real number, 0 or more, without units. 0 means that the test finds no entanglement.

- **Errors:**

- `Error::InvalidInput` (the `name` field shows the argument). It occurs when: a size is outside its range, `rho` has the wrong size, has an entry that is not finite, or is not Hermitian, `work` is too short, or the eigenvalue steps do not converge. Correct the named argument and call again.
- `Error::NoValue`. The inputs are valid, but no value exists for them. The cause is in the list above. Change the data, not the call.

- **Example:**

```rust
use ricemath_qinfo::{Complex, negativity};
let mut rho = [Complex::zero(); 16];
for i in [0, 3, 12, 15] {
    rho[i] = Complex::real(0.5_f64);
}
let mut work = [Complex::zero(); 128];
let n = negativity(2, 2, &rho, &mut work).unwrap();
println!("{n}");

```

Printed result:

```text
0.5
```

- **Method:** It sums the sizes of the negative eigenvalues of the partial transpose.

### `partial_transpose`

- **In plain words:** Flips one part of a two-part state and keeps the other. You need it as the first step of a test for entanglement.

- **Call:**

```rust
pub fn partial_transpose<T: Float>(
    da: usize,
    db: usize,
    which: Subsystem,
    rho: &[Complex<T>],
    out: &mut [Complex<T>],
) -> Result<(), Error>
```

- **Inputs:**

- `da`: type `usize`; unit none; the size of part A, from 1. Limits: `da*db` is at most 64.
- `db`: type `usize`; unit none; the size of part B, from 1. Limits: `da*db` is at most 64.
- `which`: type `Subsystem`; unit none; the part to flip (A or B). Limits: none beyond the type.
- `rho`: type `&[Complex<T>]`; unit none; the joint table, `(da*db)` squared finite complex numbers. Limits: none beyond the type.
- `out`: type `&mut [Complex<T>]`; unit none; room for the same number of entries. Limits: none beyond the type.

- **Result:** Nothing (`()`). The flipped table, written into `out`, row-major.

- **Errors:**

- `Error::InvalidInput` (the `name` field shows the argument). It occurs when: `da` or `db` is outside its range, `rho` has the wrong size or an entry that is not finite, or `out` is too short. Correct the named argument and call again.

- **Example:**

```rust
use ricemath_qinfo::{Complex, Subsystem, partial_transpose};
let mut rho = [Complex::zero(); 16];
for i in [0, 3, 12, 15] {
    rho[i] = Complex::real(0.5_f64);
}
let mut out = [Complex::zero(); 16];
partial_transpose(2, 2, Subsystem::B, &rho, &mut out).unwrap();
println!("{:?}", out.map(|c| c.re));

```

Printed result:

```text
[0.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.5, 0.0, 0.0, 0.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.5]
```

- **Method:** It swaps the row and column positions inside the chosen part.

### `choi_from_kraus`

- **In plain words:** Turns the Kraus operators of a channel into one big table, the Choi matrix. You need it to study a channel as one table.

- **Call:**

```rust
pub fn choi_from_kraus<T: Float>(
    d: usize,
    kraus: &[Complex<T>],
    out: &mut [Complex<T>],
) -> Result<(), Error>
```

- **Inputs:**

- `d`: type `usize`; unit none; the dimension, from 1 to 8 (`d*d` at most 64). Limits: none beyond the type.
- `kraus`: type `&[Complex<T>]`; unit none; the operators, each `d*d` finite complex numbers, row-major. Limits: none beyond the type.
- `out`: type `&mut [Complex<T>]`; unit none; room for `d` to the fourth power entries. Limits: none beyond the type.

- **Result:** Nothing (`()`). The Choi matrix, written into `out`, row-major. It is not divided by `d`.

- **Errors:**

- `Error::InvalidInput` (the `name` field shows the argument). It occurs when: `d` is less than 1 or `d*d` is more than 64, `kraus` is empty, incomplete or not finite, or `out` is too short. Correct the named argument and call again.

- **Example:**

```rust
use ricemath_qinfo::{Complex, choi_from_kraus};
let x = [
    Complex::zero(),
    Complex::real(1.0_f64),
    Complex::real(1.0),
    Complex::zero(),
];
let mut choi = [Complex::zero(); 16];
choi_from_kraus(2, &x, &mut choi).unwrap();
println!("{:?}", choi.map(|c| c.re));

```

Printed result:

```text
[0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0]
```

- **Method:** It sums, for each operator, the outer product of the operator with its conjugate.

### `kraus_from_choi`

- **In plain words:** Turns the Choi matrix of a channel back into Kraus operators. You need it when you have the big table and want operators.

- **Call:**

```rust
pub fn kraus_from_choi<T: Float>(
    d: usize,
    choi: &[Complex<T>],
    out: &mut [Complex<T>],
    work: &mut [Complex<T>],
) -> Result<usize, Error>
```

- **Inputs:**

- `d`: type `usize`; unit none; the dimension, from 1 to 8 (`d*d` at most 64). Limits: none beyond the type.
- `choi`: type `&[Complex<T>]`; unit none; the Choi matrix, `d` to the fourth power finite complex numbers, Hermitian. Limits: none beyond the type.
- `out`: type `&mut [Complex<T>]`; unit none; room for `d` to the fourth power entries. Limits: none beyond the type.
- `work`: type `&mut [Complex<T>]`; unit none; work space of twice that size. Limits: none beyond the type.

- **Result:** `usize`. The number of operators, and the operators in `out`. The operators are not unique.

- **Errors:**

- `Error::InvalidInput` (the `name` field shows the argument). It occurs when: `d` is less than 1 or `d*d` is more than 64, `choi` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `out` or `work` is too short, or the steps do not converge. Correct the named argument and call again.
- `Error::NoValue`. The inputs are valid, but no value exists for them. The cause is in the list above. Change the data, not the call.

- **Example:**

```rust
use ricemath_qinfo::{Complex, choi_from_kraus, kraus_from_choi};
let x = [
    Complex::zero(),
    Complex::real(1.0_f64),
    Complex::real(1.0),
    Complex::zero(),
];
let mut choi = [Complex::zero(); 16];
choi_from_kraus(2, &x, &mut choi).unwrap();
let mut out = [Complex::zero(); 64];
let mut work = [Complex::zero(); 128];
let count = kraus_from_choi(2, &choi, &mut out, &mut work).unwrap();
println!("{count} operator");

```

Printed result:

```text
1 operator
```

- **Method:** It finds the eigenvalues and eigenvectors of the Choi matrix and scales each eigenvector by the root of its eigenvalue.

### `ptm_from_kraus`

- **In plain words:** Turns the Kraus operators of a channel on qubits into a table of real numbers, the Pauli transfer matrix. You need it to see what a channel does to X, Y and Z.

- **Call:**

```rust
pub fn ptm_from_kraus<T: Float>(
    n_qubits: usize,
    kraus: &[Complex<T>],
    out: &mut [T],
    work: &mut [Complex<T>],
) -> Result<(), Error>
```

- **Inputs:**

- `n_qubits`: type `usize`; unit bits; the number of qubits, from 1 to 3. Limits: none beyond the type.
- `kraus`: type `&[Complex<T>]`; unit none; the operators, each `2^n` by `2^n` finite complex numbers. Limits: none beyond the type.
- `out`: type `&mut [T]`; unit bits; room for `d` to the fourth power real numbers, with `d` = 2 to the power `n_qubits`. Limits: none beyond the type.
- `work`: type `&mut [Complex<T>]`; unit none; work space of `3*d*d` entries. Limits: none beyond the type.

- **Result:** Nothing (`()`). The real table, written into `out`, row-major.

- **Errors:**

- `Error::InvalidInput` (the `name` field shows the argument). It occurs when: `n_qubits` is outside 1 to 3, `kraus` is empty, incomplete or not finite, or `out` or `work` is too short. Correct the named argument and call again.

- **Example:**

```rust
use ricemath_qinfo::{Complex, ptm_from_kraus};
let x = [
    Complex::zero(),
    Complex::real(1.0_f64),
    Complex::real(1.0),
    Complex::zero(),
];
let mut ptm = [0.0_f64; 16];
let mut work = [Complex::zero(); 64];
ptm_from_kraus(1, &x, &mut ptm, &mut work).unwrap();
println!("{ptm:?}");

```

Printed result:

```text
[1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0, 0.0, -1.0]
```

- **Method:** It applies the channel to each Pauli string and reads off the part of each Pauli string in the result.

### `superoperator_from_kraus`

- **In plain words:** Turns the Kraus operators of a channel into a table that you can multiply by a state. You need it when you want to apply a channel as one multiplication.

- **Call:**

```rust
pub fn superoperator_from_kraus<T: Float>(
    d: usize,
    kraus: &[Complex<T>],
    out: &mut [Complex<T>],
) -> Result<(), Error>
```

- **Inputs:**

- `d`: type `usize`; unit none; the dimension, from 1 to 8 (`d*d` at most 64). Limits: none beyond the type.
- `kraus`: type `&[Complex<T>]`; unit none; the operators, each `d*d` finite complex numbers, row-major. Limits: none beyond the type.
- `out`: type `&mut [Complex<T>]`; unit none; room for `d` to the fourth power entries. Limits: none beyond the type.

- **Result:** Nothing (`()`). The table, written into `out`, row-major. It works on a state that is stored column by column.

- **Errors:**

- `Error::InvalidInput` (the `name` field shows the argument). It occurs when: `d` is less than 1 or `d*d` is more than 64, `kraus` is empty, incomplete or not finite, or `out` is too short. Correct the named argument and call again.

- **Example:**

```rust
use ricemath_qinfo::{Complex, superoperator_from_kraus};
let x = [
    Complex::zero(),
    Complex::real(1.0_f64),
    Complex::real(1.0),
    Complex::zero(),
];
let mut s = [Complex::zero(); 16];
superoperator_from_kraus(2, &x, &mut s).unwrap();
println!("{:?}", s.map(|c| c.re));

```

Printed result:

```text
[0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0]
```

- **Method:** It sums, for each operator, the product of the conjugate of the operator and the operator.

### `density_from_ket`

- **In plain words:** Turns the list of numbers of a pure state into its density matrix. You need it when other functions ask for a density matrix and you have a ket.

- **Call:**

```rust
pub fn density_from_ket<T: Float>(
    d: usize,
    ket: &[Complex<T>],
    out: &mut [Complex<T>],
) -> Result<(), Error>
```

- **Inputs:**

- `d`: type `usize`; unit none; the dimension, from 1 to 64. Limits: none beyond the type.
- `ket`: type `&[Complex<T>]`; unit none; exactly `d` finite complex numbers, without units. Limits: Make the length 1 first if you want trace 1.
- `out`: type `&mut [Complex<T>]`; unit none; room for `d*d` entries. Limits: none beyond the type.

- **Result:** Nothing (`()`). The density matrix, written into `out`, row-major.

- **Errors:**

- `Error::InvalidInput` (the `name` field shows the argument). It occurs when: `d` is outside 1 to 64, `ket` does not have `d` entries or has an entry that is not finite, or `out` is too short. Correct the named argument and call again.

- **Example:**

```rust
use ricemath_qinfo::{Complex, density_from_ket};
let ket = [Complex::real(0.6_f64), Complex::real(0.8)];
let mut rho = [Complex::zero(); 4];
density_from_ket(2, &ket, &mut rho).unwrap();
println!("{:.2?}", rho.map(|c| c.re));

```

Printed result:

```text
[0.36, 0.48, 0.48, 0.64]
```

- **Method:** It multiplies the ket by its own conjugate, entry by entry.

### `purity`

- **In plain words:** Tells you how pure a state is. 1 means that you know the state exactly. You need it as a quick check of how much noise a state has.

- **Call:**

```rust
pub fn purity<T: Float>(
    d: usize,
    rho: &[Complex<T>],
) -> Result<T, Error>
```

- **Inputs:**

- `d`: type `usize`; unit none; the dimension, from 1 to 64. Limits: none beyond the type.
- `rho`: type `&[Complex<T>]`; unit none; the density matrix, `d*d` finite complex numbers, Hermitian, without units. Limits: none beyond the type.

- **Result:** `T`. One real number. For a normal state it is from 1 divided by `d` up to 1.

- **Errors:**

- `Error::InvalidInput` (the `name` field shows the argument). It occurs when: `d` is outside 1 to 64, or `rho` has the wrong size, has an entry that is not finite, or is not Hermitian. Correct the named argument and call again.

- **Example:**

```rust
use ricemath_qinfo::{Complex, purity};
let rho = [
    Complex::real(0.75_f64),
    Complex::zero(),
    Complex::zero(),
    Complex::real(0.25_f64),
];
let p = purity(2, &rho).unwrap();
println!("{p}");

```

Printed result:

```text
0.625
```

- **Method:** It takes the trace of `rho` times `rho`.

## Errors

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
PSD means positive semidefinite: a Hermitian table with no negative eigenvalue.
PSD spectral calculations use the cutoff `c = 8 d epsilon max(abs(lambda))`.
Eigenvalues in `[-c, c]` count as zero. Values below `-c` are not valid.
Negativity uses no eigenvalue cutoff.

## Number types

The functions are generic over the sealed trait `Float`. Only `f32` and `f64` implement it.
Choose the type with a suffix on an input, for example `1.0_f32` or `1.0_f64`.
All slices in one call use that type.
The default feature is `std`. For `no_std`, set `default-features = false` on the dependency.
The crate allocates nothing. No unsafe code in the default build. The optional feature `simd` uses unsafe code for the processor instructions, in `src/simd/` only. You give the output and work slices.
All transcendental math goes through `libm`.

## Accuracy

Each function was compared with a high-precision calculation. The comparison covers the functions that have reference data, in `f64` and in `f32`.
Each precision has 505 test cases. The reference values come from a calculation with 60 digits.
A second, independent calculation checked those values. The numpy and scipy libraries gave a third check in `float64` where they have the function.
The Rust tests also check identities and round trips.
The [validation report](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/validation-report.json) lists every measured error.
The error unit is `epsilon × scale`. Here `epsilon` is the smallest step of the number type, and `scale` is the size of the result.
The largest error for `f64` is 498203.962, for `bures_distance` on states that are nearly equal. Its bound is 4194304.000.
For all other `f64` functions the largest error is 9.000 (`relative_entropy`).
The largest error for `f32` is 7.771, also for `bures_distance`.
The measurements describe the test cases. They are not a global accuracy guarantee.
Rényi orders near 1, other than exactly 1, are not measured.

## Sources

The code is new. The methods are the standard definitions of quantum information:

- Eigenvalues: the cyclic complex Jacobi method.
- Entropy, fidelity and trace distance: formulas from Hermitian eigen decompositions.
- Entanglement: the partial transpose (Peres), negativity (Vidal and Werner) and concurrence (Wootters).
- Haar sampling: normal samples and Gram-Schmidt steps (Mezzadri).

The books and papers are cited by name only. In the citation table, the Read column says `none` for each of them. No author read their text for this library.
The packages mpmath, numpy and scipy gave reference values. Their source was not read.
See [PROVENANCE.md](https://github.com/ricemath/ricemath-qinfo/blob/main/PROVENANCE.md) for the citation table, the sources and the licence of each.

## Release notes

Newest first. [The full CHANGELOG.md](https://github.com/ricemath/ricemath-qinfo/blob/main/CHANGELOG.md) also lists the other languages.

- Rust 0.1.2 (2026-12-14): new pages. Each function has a section in plain words with its inputs, its result, its errors and an example. New module `batch` in the Rust library only. No change to the other functions or their results.
- Rust 0.1.1 (2026-12-08): a new README that explains the library for users. It has install steps, an example, a function index, input rules and accuracy.
- Rust 0.1.0 (2026-12-08): first release of `ricemath-qinfo` on crates.io. It has the 31 functions, `f32` and `f64` support, no unsafe code in the default build and no allocation.

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-qinfo/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-qinfo/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-qinfo/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
