# C library

`capi/` is a thin C layer over the Rust crate. It has no formulas of its own:
for the same inputs each result has the bits of the Rust result, in f64 or f32.
The core allocates nothing and forbids unsafe code; `capi/` uses unsafe code at
the C boundary to borrow caller storage. The library is not published.

## Build and link

Build the static and shared host libraries from the repository root:

```sh
cargo build --release -p ricemath-qinfo-capi
```

On Linux, compile and link a caller named `prog.c` with the static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_qinfo_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link the shared library and supply its location when running:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_qinfo_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

For firmware, with the Rust target installed, build a no_std static library:

```sh
cargo rustc --release -p ricemath-qinfo-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

The archive is `target/thumbv7em-none-eabihf/release/libricemath_qinfo_capi.a`.
It supplies a panic handler, so firmware must link only one Rust static library.
The no_std panic handler does not return; it loops.

Include `ricemath_qinfo.h`. The header at `capi/include/ricemath_qinfo.h` is
generated from the exports, and the gate checks that it is current:

```sh
python3 -I tools/gen_capi.py
```

## Names, types and storage

`rm_qinfo_<function>` uses f64 (`double`); `rm_qinfo_<function>_f32` uses f32
(`float`). Rust arguments keep their order and names. Each slice becomes a
pointer followed by `size_t <name>_len`, measured in entries, not bytes.
A returned value becomes a final output pointer `result` or `count`, followed
by `rm_qinfo_error_detail *detail` as the last argument. The fixed functions
`rm_qinfo_error_kind`, `rm_qinfo_error_kind_name` and `rm_qinfo_version` have no
`detail` argument. The fixed three-coordinate arguments are exceptions to the
slice rule: `r` and the Bloch `result` point to three reals without a length.

`rm_qinfo_complex` has `double re, im`; `rm_qinfo_complex_f32` has `float re, im`.
These are the C layouts of Rust `Complex<T>` (`#[repr(C)]`). A C99
`double _Complex` array has the same real-then-imaginary layout as
`rm_qinfo_complex`; the corresponding float array matches the f32 type.
Use the header's struct types for caller storage and typed pointer access.

Matrices are row-major `d x d` arrays. Dimensions are in `1..=RM_QINFO_MAX_DIM`
(`RM_QINFO_MAX_DIM` is 64), with stricter bounds for some functions below.
For a bipartite matrix, `n = da * db <= 64` and the basis index is `i * db + k`.
Kraus operators are consecutive `d * d` complex blocks, with no padding.
Pointers must be aligned, valid for their lengths and writable for outputs.
All output and scratch storage belongs to the caller.

Enum arguments are `int32_t` codes, shared by both precisions:

| Rust enum | C constants and values |
|---|---|
| `Subsystem` | `RM_QINFO_SUBSYSTEM_A = 0`, `RM_QINFO_SUBSYSTEM_B = 1` |
| `Pauli` | `RM_QINFO_PAULI_I = 0`, `RM_QINFO_PAULI_X = 1`, `RM_QINFO_PAULI_Y = 2`, `RM_QINFO_PAULI_Z = 3` |
| `QubitChannel` | `RM_QINFO_CHANNEL_BIT_FLIP = 0`, `RM_QINFO_CHANNEL_PHASE_FLIP = 1`, `RM_QINFO_CHANNEL_BIT_PHASE_FLIP = 2`, `RM_QINFO_CHANNEL_DEPOLARIZING = 3`, `RM_QINFO_CHANNEL_AMPLITUDE_DAMPING = 4`, `RM_QINFO_CHANNEL_PHASE_DAMPING = 5` |

## The 31 functions

The table uses names without `rm_qinfo_` or `_f32`; both precisions have the
same arguments and entry counts. In the arguments column, every buffer name
expands to `name, name_len` except the fixed `r` and Bloch `result` described
above. Append `detail` to every row. `result` and `count` are pointers.
Inputs have exactly the stated lengths; outputs and `work` need at least the
stated capacity. Counts and dimensions use `size_t`; real entries use the
selected precision. Buffers are complex unless marked real or integer.
`work` is scratch and is overwritten. Scalars are dimensionless unless marked
bits. These lengths and conventions follow the Rust module and export docs.

| Module | Function | Arguments in C order (before `detail`) | Buffer entries | Result |
|---|---|---|---|---|
| eigen | `hermitian_eigenvalues` | `d, a, values, work` | `a: d²; values: d` real; `work: d²` | Ascending eigenvalues |
| eigen | `hermitian_eigen` | `d, a, values, vectors, work` | `a: d²; values: d` real; `vectors, work: d²` each | Eigenvalues and eigenvectors as columns |
| eigen | `psd_sqrt` | `d, a, out, work` | `a, out: d²; work: 2d²` | Positive semidefinite square root |
| state | `density_from_ket` | `d, ket, out` | `ket: d; out: d²` | Density matrix |
| state | `purity` | `d, rho, result` | `rho: d²; result: 1` real | Purity |
| composite | `kron` | `da, a, db, b, out` | `a: da²; b: db²; out: (da db)²` | Kronecker product |
| composite | `partial_trace` | `da, db, keep, rho, out` | `rho: n²; out: da²` keeping A, `db²` keeping B | Reduced matrix |
| ppt | `partial_transpose` | `da, db, which, rho, out` | `rho, out: n²` | Partial transpose |
| ppt | `negativity` | `da, db, rho, work, result` | `rho: n²; work: 2n²; result: 1` real | Negativity |
| ppt | `log_negativity` | `da, db, rho, work, result` | `rho: n²; work: 2n²; result: 1` real | Log negativity, bits |
| entropy | `shannon_entropy` | `p, result` | `p: nonempty` real; `result: 1` real | Shannon entropy, bits |
| entropy | `von_neumann_entropy` | `d, rho, work, result` | `rho, work: d²; result: 1` real | von Neumann entropy, bits |
| entropy | `renyi_entropy` | `d, alpha, rho, work, result` | `rho, work: d²; result: 1` real | Renyi entropy, bits |
| entropy | `relative_entropy` | `d, rho, sigma, work, result` | `rho, sigma: d²; work: 3d²; result: 1` real | Relative entropy, bits |
| distance | `fidelity` | `d, rho, sigma, work, result` | `rho, sigma: d²; work: 4d²; result: 1` real | Squared Uhlmann fidelity |
| distance | `trace_distance` | `d, rho, sigma, work, result` | `rho, sigma: d²; work: 2d²; result: 1` real | Trace distance |
| distance | `bures_distance` | `d, rho, sigma, work, result` | `rho, sigma: d²; work: 4d²; result: 1` real | Bures distance |
| concurrence | `concurrence` | `rho, work, result` | `rho: 16; work: 64; result: 1` real | Two-qubit concurrence |
| concurrence | `entanglement_of_formation` | `rho, work, result` | `rho: 16; work: 64; result: 1` real | Two-qubit entanglement, bits |
| bloch | `bloch_vector` | `rho, result` | `rho: 4; result: 3` real (no length) | Bloch coordinates |
| bloch | `density_from_bloch` | `r, out` | `r: 3` real (no length); `out: 4` | Qubit density matrix |
| bloch | `pauli_expectation` | `paulis, rho, result` | `paulis: q` integer codes, `1 <= q <= 6; rho: (2^q)²; result: 1` real | Pauli string expectation |
| channel | `qubit_channel_kraus` | `channel, p, out, count` | `out: 16; count: 1` size_t | Operator count; first `4 * count` entries written |
| channel | `apply_kraus` | `d, kraus, rho, out, work` | `kraus: nonempty multiple of d²; rho, out, work: d²` | Channel output |
| channel | `depolarize` | `d, p, rho, out` | `rho, out: d²` | Depolarized matrix |
| represent | `choi_from_kraus` | `d, kraus, out` | `kraus: nonempty multiple of d²; out: d⁴; d² <= 64` | Choi matrix |
| represent | `superoperator_from_kraus` | `d, kraus, out` | `kraus: nonempty multiple of d²; out: d⁴; d² <= 64` | Superoperator |
| represent | `ptm_from_kraus` | `n_qubits, kraus, out, work` | `1 <= n_qubits <= 3; d = 2^n_qubits; kraus: nonempty multiple of d²; out: d⁴` real; `work: 3d²` | Pauli transfer matrix |
| represent | `kraus_from_choi` | `d, choi, out, work, count` | `choi, out: d⁴; work: 2d⁴; count: 1` size_t; `d² <= 64` | Operator count; first `count * d²` entries written |
| haar | `haar_state` | `d, normals, out` | `normals: 2d` real; `out: d` | Haar state |
| haar | `haar_unitary` | `d, normals, out` | `normals: 2d²` real; `out: d²` | Haar unitary |
| bloch | `gell_mann_vector` | `d, rho, out` | `rho: d²; out: d² - 1` real | Generalized Bloch coordinates, `2 <= d` |
| bloch | `density_from_gell_mann` | `d, r, out` | `r: d² - 1` real; `out: d²` | Density matrix from Gell-Mann coordinates |
| channel | `pauli_channel_kraus` | `px, py, pz, out, count` | `out: 16; count: 1` size_t | Operator count; first `4 * count` entries written |
| channel | `generalized_amplitude_damping_kraus` | `gamma, p, out, count` | `out: 16; count: 1` size_t | Operator count; first `4 * count` entries written |
| channel | `process_fidelity` | `d, kraus, target, result` | `kraus: nonempty multiple of d²; target: d²; result: 1` real | Process fidelity |
| channel | `average_gate_fidelity` | `d, kraus, target, result` | `kraus: nonempty multiple of d²; target: d²; result: 1` real | Average gate fidelity |
| composite | `partial_trace_multi` | `dims, keep, rho, out, count` | `dims: k` size_t; `keep: k` integer codes 0 or 1, at most 64; `rho: n²; out: m²; count: 1` size_t | Output dimension `m` |
| composite | `permute_subsystems` | `dims, perm, rho, out` | `dims, perm: k` size_t; `rho, out: n²` | Permuted matrix |
| concurrence | `concurrence_pure` | `psi, result` | `psi: 4; result: 1` real | Pure-state concurrence |
| concurrence | `i_concurrence` | `da, db, psi, result` | `psi: da db; result: 1` real | I-concurrence |
| entropy | `conditional_entropy` | `da, db, rho, work, result` | `rho: n²; work: 3n²; result: 1` real | Conditional entropy, bits |
| entropy | `mutual_information` | `da, db, rho, work, result` | `rho: n²; work: 3n²; result: 1` real | Mutual information, bits |
| distance | `hilbert_schmidt_distance` | `d, rho, sigma, result` | `rho, sigma: d²; result: 1` real | Hilbert-Schmidt distance |
| distance | `jensen_shannon_divergence` | `d, rho, sigma, work, result` | `rho, sigma: d²; work: 5d²; result: 1` real | Jensen-Shannon divergence, bits |
| ppt | `realign` | `da, db, rho, out` | `rho, out: n²` | Realigned matrix |
| ppt | `ccnr_norm` | `da, db, rho, work, result` | `rho: n²; work: 2n²; result: 1` real | CCNR norm |
| represent | `superoperator_from_choi` | `d, choi, out` | `choi, out: d⁴; d² <= 64` | Superoperator |
| represent | `choi_from_superoperator` | `d, superop, out` | `superop, out: d⁴; d² <= 64` | Choi matrix |
| represent | `trace_preserving_defect` | `d, choi, result` | `choi: d⁴; result: 1` real | Trace-preserving defect |
| represent | `unital_defect` | `d, choi, result` | `choi: d⁴; result: 1` real | Unital defect |
| represent | `stinespring_from_kraus` | `d, kraus, out, count` | `kraus, out: same length, a nonempty multiple of d²; count: 1` size_t | Operator count |
| represent | `kraus_from_stinespring` | `d, n, v, out` | `v, out: n d²` | Kraus operators |
| represent | `complementary_channel` | `d, kraus, rho, out, work, count` | `rho: d²; out: n²; work: kraus length; count: 1` size_t | Output dimension `n`, the operator count |

Hermitian inputs follow the core's lower-triangle and real-diagonal convention.
The C layer adds no normalization or physical-state checks beyond the core.
For complete mathematical preconditions, see the corresponding Rust functions
in `src/` and their specs in `spec/`.

## Status and errors

All 62 computation exports return `int32_t`. Zero (`RM_QINFO_OK`) means success.
An error is `kind + 256 * (position + 1)`, with positions starting at zero and
counting every C argument, including pointers and lengths. When no argument is
named, the return is the kind alone. For a positioned error, `code / 256 - 1`
gives the argument position. For example, an invalid `d` at position 0 gives 257.

| Kind | Constant | Name |
|---|---|---|
| 1 | `RM_QINFO_INVALID_INPUT` | `invalid_input` |
| 2 | `RM_QINFO_NO_VALUE` | `no_value` |
| 3 | `RM_QINFO_NULL_POINTER` | `null_pointer` |
| 4 | `RM_QINFO_PANIC` | `panic` |
| 5 | `RM_QINFO_UNKNOWN_ERROR` | `unknown_error` |

`rm_qinfo_error_kind(code)` extracts `code & 255`.
`rm_qinfo_error_kind_name(code)` returns a static string: the names above,
`ok` for kind 0, or `unknown` for an unrecognized kind.
`rm_qinfo_version()` returns the core version as a static string.
Never free the returned strings. These three fixed functions cannot fail.

Null pointers give `3 + 256 * (position + 1)`, even when the corresponding
length is zero. `detail` is the sole exception: null is allowed and never gives
code 3. A mutable buffer overlapping another buffer gives kind 1 at the mutable
buffer's position. Read-only buffers may overlap each other. Excessive byte
lengths give kind 1 before memory is borrowed. Checks run in this order: nulls,
lengths and overlap, enum codes, then the core call.

`result` and `count` are written only on code 0; buffers may contain partial
values after an error. A non-null `detail` is written for every outcome,
including success. With `std`, a caught panic gives kind 4. Without `std`, the
panic handler does not return an error code.

### Caller-owned error detail

The `rm_qinfo_error_detail` struct is 208 bytes, with this layout:

| Member | C type | Byte offset |
|---|---|---|
| `code` | `int32_t` | 0 |
| `set` | `uint32_t` | 4 |
| `expected` | `uint64_t` | 8 |
| `found` | `uint64_t` | 16 |
| `index` | `uint64_t` | 24 |
| `expected_value` | `double` | 32 |
| `found_value` | `double` | 40 |
| `field` | `char[32]` | 48 |
| `reason` | `char[128]` | 80 |

`code` equals the returned status. The `set` bits indicate valid numeric fields:
`RM_QINFO_DETAIL_EXPECTED = 1`, `RM_QINFO_DETAIL_FOUND = 2`,
`RM_QINFO_DETAIL_INDEX = 4`, `RM_QINFO_DETAIL_EXPECTED_VALUE = 8`, and
`RM_QINFO_DETAIL_FOUND_VALUE = 16`. This library leaves `set` at 0 because the
core error holds no number; all five numeric fields remain zero.

`field` is the core input name; the status code identifies the C argument.
`reason` is the core error text or a fixed C-layer text for a null pointer,
an excessive length, an overlap, an unknown enum code, or a panic. `field` and
`reason` are UTF-8, cut at a character boundary to at most 31 and 127 bytes,
respectively, and terminated by 0. An unnamed field is empty. After success,
the whole struct is zero. The library writes the struct once and never reads it;
initializing it before a call is unnecessary.

Use one aligned, writable struct for each call in progress. It must not overlap
any other argument; that requirement is unchecked. Null opts out of details.
The library has no state between calls: no thread-local storage, static mutable
storage or locks. Calls may run on any thread, concurrently, with disjoint
mutable storage, including separate detail structs.

## Example

The C99 program is [capi/examples/example.c](../capi/examples/example.c).
It reduces a Bell state, measures the Werner state `0.7 B + 0.075 I`, and
prints channel and error information. The gate compiles it against both static
and shared libraries and compares each output with the block below.

<!-- expected output of capi/examples/example.c -->
```text
partial_trace: 0.5 0 0 0.5
von_neumann_entropy (bits): 1
concurrence: 0.55
negativity: 0.275
fidelity: 1
depolarizing Kraus count: 4
concurrence_f32: 0.55
purity error: code=257 kind=1 name=invalid_input position=0 field=d reason=must be in 1 ..= MAX_DIM
```
