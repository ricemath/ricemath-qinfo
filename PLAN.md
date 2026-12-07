# PLAN: ricemath-qinfo

Status 2026-12-01: 0.1.0 ready for the owner's publish. All rows below are done; nothing is
published. Row keys use their tails (the service adds the project prefix `QINFO-`).
Plan source: the owner's `ricemathplan` directory (domains/quantum-information.md row QUANTUM-2;
08-owner-decisions.md; 14-citations-and-validation.md; 29-lint-standard-and-refactory.md).

## Scope of release 0.1

Small dense quantum-information math for `f32` and `f64`. Matrices are `d x d` with `d` up to
`MAX_DIM = 64`:

- The Hermitian eigen decomposition (cyclic complex Jacobi method) and the square root of a positive
  semidefinite matrix (seed).
- The density matrix of a ket and the purity (seed).
- The Kronecker product and partial traces of bipartite and multipartite matrices.
- The partial transpose, the negativity and the logarithmic negativity.
- The Shannon, von Neumann, Renyi and relative entropies, in bits.
- The fidelity, the trace distance and the Bures distance.
- The concurrence and the entanglement of formation of two qubits.
- The Bloch vector of a qubit and back; the expectation value of a Pauli string (up to 6 qubits).
- The Kraus operators of six common qubit channels, general Pauli channels and generalized amplitude
  damping; the action of Kraus operators; the depolarizing channel of any dimension.
- The Choi matrix, the superoperator and the Pauli transfer matrix from Kraus operators; Kraus
  operators from a Choi matrix; Stinespring dilations from Kraus operators and back.
- Haar random pure states and unitary matrices from caller-supplied standard normal samples.

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; all transcendental math
through `libm`; `no_std` with the default feature `std`; no allocation; no unsafe code;
`publish = false` until the owner publishes; dependency `libm` only, no dev-dependency, no dependency
on another ricemath crate (also not on `ricemath-pauli`); lint standard v1 from the first commit.

Adjustments to the plan row QUANTUM-2 (2026-12-01):

1. The plan row names a dense complex linear-algebra dependency (`faer` or `nalgebra`, R4-5). The
   seed sheet says: complex numbers inside the crate, no dependency, fixed small dimensions with caller
   slices. So the crate has its own `Complex<T>` and its own Hermitian eigen solver (Jacobi), and no
   general (non-Hermitian) eigen solver. Every function is written so that it needs only Hermitian
   eigen decompositions (for example the fidelity through `sqrt(rho) sigma sqrt(rho)`, the concurrence
   through `sqrt(rho) rho~ sqrt(rho)`).
2. Stinespring dilations are present: `represent::stinespring_from_kraus` packs Kraus blocks into
   the system-major matrix `V[(i n + m) d + j] = K_m[i d + j]`, with environment basis indexed by
   Kraus operator `m`; `kraus_from_stinespring` reverses this convention. The dimension obeys
   `d n <= MAX_DIM`; trace preservation and the isometry condition are not checked.
3. The bipartite partial trace and partial transpose use `da x db`.
   `composite::partial_trace_multi` also traces any chosen subsystems of a multipartite matrix,
   with the first subsystem most significant and total dimension at most `MAX_DIM`.
4. Random numbers: the crate has no generator. `haar_state` and `haar_unitary` take standard normal
   samples from the caller (2 per complex entry).
5. The qubit channels include the six one-parameter channels of `QubitChannel`, general Pauli
   channels via `channel::pauli_channel_kraus`, and generalized amplitude damping via
   `channel::generalized_amplitude_damping_kraus` (four Kraus operators each).
6. The relative entropy uses only Hermitian eigen decompositions:
   `Tr rho log rho - sum_ij |<r_i|s_j>|^2 lambda_i log mu_j`.
7. Route X is numpy and scipy in float64. The plan names toqito (MIT) and Qiskit `quantum_info` as
   comparison packages: they are not in the oracle environment, they were not installed (owner rule:
   no installs), and their code and documentation were not read.

Later, not in 0.1: a complex linear-algebra dependency (not used, owner rule libm only);
the diamond norm and other SDP
measures (plan row QUANTUM-5); unitary decompositions (QUANTUM-3); the Python package (its own
repository), calculator pages, other languages, the platform matrix of the owner decision
of 2026-11-28 (a row of its own after 0.1).

## Design points

| # | Point |
|---|---|
| C1 | A sealed trait `Float`, implemented for `f32` and `f64` only, with the constants (`ZERO`, `ONE`, `TWO`, `HALF`, `NAN`, `INFINITY`, `EPSILON`, `MAX`, `MIN_POSITIVE`, `MANTISSA_DIGITS`) and the operations (`abs`, `min`, `max`, `sqrt`, `hypot`, `exp`, `ln`, `log2`, `powf`, `exponent`, `scale_pow2`, `is_nan`, `is_finite`, the conversions `from_f64`, `from_u32`, `from_usize`, `to_f64`). All math goes through `libm`. |
| C2 | `Complex<T>` (`re`, `im`) is in the crate: `new`, `real`, `zero`, `one`, `conj`, `norm_sqr`, `abs` (by `hypot`), `scale`, `is_finite`, and `+`, `-`, `*`, unary `-`. No dependency. |
| C3 | `Error` (one `#[non_exhaustive]` enum, `Display`, `core::error::Error`): `InvalidInput { name, reason }`, `NoValue { reason }`. Inputs are checked first, in the order of the arguments; the name is the name of the argument. Helpers: `crate::error::{invalid, check_dim, check_values, check_hermitian, check_room}`. |
| C4 | The functions are free functions with names that are unique in the crate, so the crate root can re-export all of them. |
| C5 | Layout: every matrix is a row-major slice of `Complex<T>`, `d x d`; a bipartite index is `i db + k` (first subsystem most significant); Kraus operators are blocks of `d * d` one after the other. Output and work slices come from the caller; each stub doc states the work length as a multiple of `d^2`. Shared types in `src/types.rs`: `MAX_DIM`, `Subsystem { A, B }`, `Pauli { I, X, Y, Z }`, `QubitChannel` (`#[non_exhaustive]`). |
| C6 | Hermitian inputs: `check_hermitian` accepts `|a_ij - conj(a_ji)| <= 64 eps m` (`m` the largest part of an entry) and a real diagonal within the same bound. The functions then read only the lower triangle and the real part of the diagonal (`crate::matrix::herm_at`), so the result is that of an exactly Hermitian matrix. |
| C7 | Eigenvalue cutoff: `c = 8 d eps max |lambda|`. A positive semidefinite input may have computed eigenvalues in `[-c, c]`: they count as 0 (square root, entropies, fidelity, rank of a Choi matrix). An eigenvalue below `-c` is `InvalidInput`. The square root without this cutoff fails the fixtures (`tests/replay_guard.rs`). |
| C8 | The Jacobi method: scale by a power of two first (exact), cyclic sweeps with the rotation of the `eigen` module doc, stop at `off^2 <= eps^2 |W|^2`, at most 64 sweeps (`NoValue`), ascending eigenvalues by a stable insertion sort. `tools/oracle/mirror.py` follows the same steps in numpy f32 and f64. |
| C9 | Accuracy. Each fixture row holds its bound: `max_i |y_i - o_i| <= k eps scale` (`eps = 2^-52` or `2^-23`). `scale = max(1, max |o_i|, the 2-norm of the float arguments)` (without the leading `alpha` or `p`; `max(1, max |o_i|)` for `qubit_channel_kraus` and the Haar functions). `k` is the smallest power of two at least 8 times the largest error of the float mirror of the stated method, per function, variant and case, at least 32. |
| C10 | Fixtures: one file pair `tests/fixtures/values.tsv` and `values_f32.tsv` for all 31 functions, columns `function variant case ints args error o scale k x`; every input is an f32 value, so both files hold the same inputs; a complex matrix is re;im pairs in row-major order. The exact states (Bell, singlet, GHZ, `|+>`, Werner) and structured inputs make rank and degeneracy exact; a state has no exact eigenvalue in `(0, 2^-12 max)`. |
| C11 | One public module per row (`composite`, `ppt`, `entropy`, `distance`, `concurrence`, `bloch`, `channel`, `represent`, `haar`), declared in the seed. A stub holds only its doc (row, signatures, spec name, input rules, method). Only the seed functions are re-exported at the crate root now; the report row adds the other re-exports, so no function row edits `src/lib.rs`. `tests/common/mod.rs` has one test that names every helper, so no helper is dead code. |

## Sources and validation routes

No source text was read in the seed session, and nothing was downloaded: the formulas are written from
the definitions of quantum information (`PROVENANCE.md`). Each spec cites the book or paper with
`read: none` and the locator `missing`. No code of another quantum library was read or copied.

| Route | What | Where |
|---|---|---|
| O | The definition in mpmath at 60 digits (`eighe` for Hermitian eigen decompositions) | `tools/oracle/formulas.py`, the `o` column |
| S | An independent mpmath calculation: the general eigen routine `eig`, singular values for trace norms, the superoperator times `vec(rho)`, sums of `(E_ij x I) rho (E_ij x I)`, `logm` for full-rank states, classical Gram-Schmidt. The generator stops when O and S differ by more than 1e-35 scale (largest difference 1.87e-60) | the generator only |
| X | numpy 2.5.5 and scipy 1.18.1 in float64 (`eigvalsh`, `sqrtm`, `logm`, `kron`, `einsum`, `qr`): a coarse check (an `x` farther than 1e-6 scale from `o` is dropped; 2 rows) | the `x` column |
| P | Properties: `A v = lambda v`, `V^dagger V = I`, `sqrt(A)^2 = A`, purity 1 of a pure state, traces kept, symmetry, round trips, known values of Bell and Werner states | the test files |

Hard cases in the fixtures: matrices scaled by `2^100` and `2^-100`; degenerate and nearly degenerate
eigenvalues (a gap near 1e-6); the zero matrix; rank-1 (pure) states of dimension 2, 4 and 8 for the
square root, the entropies and the fidelity; a relative entropy with `rho` outside the support of
`sigma` (`NoValue`) and inside a rank-deficient support; the Bures distance of nearly equal states
(it loses half the digits: `k` is large there); Werner states at the separability edge `p = 1/3`;
Renyi entropies with `alpha` from 0.25 to 10 and 1; dependent normal samples for `haar_unitary`.

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator or `tests/common/`. The tolerances of the stub
functions are set from a float mirror of the stated method, not from the code of the row. If a row
cannot meet a tolerance with a correct method, the author does not change the fixture and writes in
the commit message: the function, the fixture rows (variant, case, ints), the largest measured error in
units of the fixture bound, and the method used. The owner then decides on a new generator run.

## Rows

| Row (key tail) | Content | Depends on | Status |
|---|---|---|---|
| seed | Shared API, `eigen`, `state`, oracle, fixtures, stubs, specs, lint standard v1, gate | - | done |
| KRON-AND-PARTIAL-TRACE | `composite`: 2 functions | - | done |
| PARTIAL-TRANSPOSE-AND-NEGATIVITY | `ppt`: 3 functions | - | done |
| ENTROPIES | `entropy`: 4 functions | - | done |
| FIDELITY-TRACE-AND-BURES-DISTANCE | `distance`: 3 functions | - | done |
| TWO-QUBIT-CONCURRENCE-AND-EOF | `concurrence`: 2 functions | - | done |
| PAULI-AND-BLOCH | `bloch`: 3 functions | - | done |
| QUBIT-CHANNELS-AND-KRAUS-ACTION | `channel`: 3 functions | - | done |
| CHANNEL-REPRESENTATIONS | `represent`: 4 functions | - | done |
| HAAR-RANDOM-STATES-AND-UNITARIES | `haar`: 2 functions | - | done |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | all rows above | done |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row | done |
| C-LIBRARY-1 to -7 | C library `capi/`: C functions for all 31 functions in f64 and f32, error details, generated header, C test, fixture replay through C, thread test, docs/c-api.md | RELEASE-0-1-DRY-RUN | done |
| WASM-1 to -5 | WebAssembly module `wasm/` over the C library, JavaScript wrapper `wasm/js/` with `.d.ts`, types check, fixture replay under Node with equal bits, docs/wasm.md | C-LIBRARY-1 to -7 | done |

Each function row edits only its own module file and spec file and creates its own test file, so the
nine rows without a dependency run in parallel without conflicts. They call only the seed functions
(`eigen`, `state`) and the crate-internal helpers.

## Not measured or not done in the seed

- The tolerances of the stub functions are not yet met by crate code (no code exists); the seed tests
  prove that the oracle values meet them and that broken values fail (`tests/replay_guard.rs`). The
  float mirror uses numpy (the C library of the host) for `sqrt`, `log2` and the power function; the
  crate uses `libm`; the factor 8 covers the difference.
- 38 value rows of each file have no route X: the 36 rows of `qubit_channel_kraus` (route S checks
  take its place) and 2 rows of `relative_entropy` (`logm` of scipy on a singular state).
- No comparison with toqito or Qiskit (not installed, not read).
- The no_std build for `thumbv7em-none-eabihf` is a gate step; `cargo test --no-default-features`
  runs the no_std mode on the host.
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
- Speed is not measured. The Jacobi method costs about `d^3` per sweep; `d = 64` takes some
  milliseconds.
