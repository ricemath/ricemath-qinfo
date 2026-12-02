# WebAssembly module and JavaScript wrapper

The `wasm/` crate exposes numbered calls through the C library with caller-owned inputs and results in WebAssembly memory.
It needs no JavaScript package or binding generator; the JavaScript wrapper is planned.

## Status

| Part | Content | Status |
| --- | --- | --- |
| 1 | Crate wasm/: call exports, numbers 0 to 13 | done |
| 2 | Call numbers 14 to 30 | done |
| 3 | JavaScript wrapper wasm/js/ with types | planned |
| 4 | Gate step: build, types check, fixture replay under Node with equal bits | planned |
| 5 | Document, Node example, README | planned |

## Module ABI

All addresses and counts are `u32`; status codes and integer inputs are `i32`.
The module exports `memory` and these functions:

| Export | Arguments | Result |
| --- | --- | --- |
| `rm_qinfo_wasm_ints` | count | address of count zeroed i32 values |
| `rm_qinfo_wasm_args` | count | address of count zeroed f64 values |
| `rm_qinfo_wasm_call` | function | status, f64 calculation |
| `rm_qinfo_wasm_call_f32` | function | status, f32 calculation |
| `rm_qinfo_wasm_result_ptr` | none | address of f64 results |
| `rm_qinfo_wasm_result_len` | none | number of f64 results |
| `rm_qinfo_wasm_detail_ptr` | none | address of last C error detail |
| `rm_qinfo_wasm_function_count` | none | 31 |
| `rm_qinfo_wasm_function_name` | function | static NUL-terminated name; zero above 30 |
| `rm_qinfo_wasm_kind_name` | status | static NUL-terminated kind name |
| `rm_qinfo_wasm_version` | none | static NUL-terminated core version |

Allocate both input lists, then obtain fresh views of `memory.buffer` and fill the lists.
Call either precision export, then read the result address and length or the error detail.
List addresses last until that list is resized; memory growth requires fresh JavaScript views.
Each thread has one state; a Rust panic is a trap. Inputs always use f64 storage, including f32 calls,
which round inputs to f32 and widen results exactly to f64. Complex entries are re, im pairs in row-major
order; an unmatched final float is dropped. Work buffers are internal and are never returned.

The detail is 208 bytes: `code` i32 at 0, `set` u32 at 4, `expected` u64 at 8, `found` u64 at 16,
`index` u64 at 24, `expected_value` f64 at 32, `found_value` f64 at 40, `field` at 48 (32 bytes),
and `reason` at 80 (128 bytes). Text fields are NUL-terminated UTF-8; success clears the detail.
C errors use `kind + 256 * (position + 1)` with C argument positions starting at zero, or kind alone.
Kinds are 1 invalid_input, 2 no_value, 3 null_pointer, 4 panic, 5 unknown_error; success is 0.
Code 100 (`bad_call`) means unknown function, wrong integer count, negative dimension, or missing real
arguments for `density_from_bloch`, `qubit_channel_kraus`, or `depolarize`. Every error clears the result list; bad-call details contain only code and reason.
Dimensions above 64 allocate no output or work buffers and are validated by the C library.

In this table, `M(d)` means `2*d*d` floats, `K(d)` means `2*d` floats, and results list f64 counts.
Arguments follow C order; splits use the smaller of the stated count and the available input length.

| Number | Function | ints | args | results |
| --- | --- | --- | --- | --- |
| 0 | hermitian_eigenvalues | d | a: M(d) | d values |
| 1 | hermitian_eigen | d | a: M(d) | d values, M(d) vectors |
| 2 | psd_sqrt | d | a: M(d) | M(d) |
| 3 | density_from_ket | d | ket: K(d) | M(d) |
| 4 | purity | d | rho: M(d) | 1 |
| 5 | kron | da, db | a: first M(da), b: rest | M(da*db) |
| 6 | partial_trace | da, db, keep | rho: M(da*db) | M(da) for keep=0, M(db) for keep=1 |
| 7 | partial_transpose | da, db, which | rho: M(da*db) | M(da*db) |
| 8 | negativity | da, db | rho: M(da*db) | 1 |
| 9 | log_negativity | da, db | rho: M(da*db) | 1 |
| 10 | shannon_entropy | empty | probabilities | 1 |
| 11 | von_neumann_entropy | d | rho: M(d) | 1 |
| 12 | renyi_entropy | d | alpha: first (or 0), rho: rest | 1 |
| 13 | relative_entropy | d | rho: first M(d), sigma: rest | 1 |
| 14 | fidelity | d | rho: first M(d), sigma: rest | 1 |
| 15 | trace_distance | d | rho: first M(d), sigma: rest | 1 |
| 16 | bures_distance | d | rho: first M(d), sigma: rest | 1 |
| 17 | concurrence | empty | rho: all | 1 |
| 18 | entanglement_of_formation | empty | rho: all | 1 |
| 19 | bloch_vector | empty | rho: all | 3 values |
| 20 | density_from_bloch | empty | r: first 3 floats (required) | M(2) |
| 21 | pauli_expectation | Pauli codes, any count | rho: all | 1 |
| 22 | qubit_channel_kraus | channel code | p: first float (required) | count, then count * M(2) |
| 23 | apply_kraus | d | kraus: all except last M(d), rho: last M(d) | M(d) |
| 24 | depolarize | d | p: first float (required), rho: rest | M(d) |
| 25 | choi_from_kraus | d | kraus: all | 2*d^4 floats |
| 26 | superoperator_from_kraus | d | kraus: all | 2*d^4 floats |
| 27 | ptm_from_kraus | n_qubits | kraus: all | 2^(4*n_qubits) reals |
| 28 | kraus_from_choi | d | choi: all | count, then count * M(d) |
| 29 | haar_state | d | normals: all (real) | K(d) |
| 30 | haar_unitary | d | normals: all (real) | M(d) |

Subsystem codes are 0 for A and 1 for B. Entropies are in bits; eigenvalues ascend and eigenvectors are columns.

Pauli codes are 0=I, 1=X, 2=Y, 3=Z; their count and values are validated by the C library.
Channel codes are 0=bit flip, 1=phase flip, 2=bit-phase flip, 3=depolarizing,
4=amplitude damping, 5=phase damping. Channel and Pauli codes pass through unchanged.
The leading count for calls 22 and 28 is an f64 operator count; only those operators follow.
For call 27 the dimension limit applies to `2^n_qubits`; oversized dimensions allocate no output or work.
