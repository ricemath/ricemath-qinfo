# WebAssembly module and JavaScript wrapper

The `wasm/` crate exposes numbered calls through the C library with caller-owned inputs and results in WebAssembly memory.
It needs no JavaScript package or binding generator; the JavaScript wrapper is in `wasm/js/`.

## Status

| Part | Content | Status |
| --- | --- | --- |
| 1 | Crate wasm/: call exports, numbers 0 to 13 | done |
| 2 | Call numbers 14 to 30 | done |
| 3 | JavaScript wrapper wasm/js/ with types | done |
| 4 | Gate step: build, types check, fixture replay under Node with equal bits | done |
| 5 | Document, Node example, README | done |

## Install from npm

The npm package is `@ricemath/qinfo`.
Use Node 22 or later.
Install the package:

```sh
npm install @ricemath/qinfo
```

The [npm page](https://www.npmjs.com/package/@ricemath/qinfo) shows how to use it.

## Build

To build from source, do the steps below.
From the repository root, the owner installs the target once:

```sh
rustup target add wasm32-unknown-unknown
```

The gate does not install targets. Build the release module with:

```sh
cargo build --release --target wasm32-unknown-unknown -p ricemath-qinfo-wasm
```

The output is `target/wasm32-unknown-unknown/release/ricemath_qinfo_wasm.wasm`.
No wasm-bindgen, wasm-pack or npm is needed.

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

## JavaScript wrapper

`wasm/js/qinfo.js` is an ES module for Node 22 and browsers, with hand-written types in `qinfo.d.ts`.
It exports `KIND` (the status kinds, with `BAD_CALL` 100), `QinfoError` and `load`.
It computes nothing: every number comes from the module, and the wrapper finds each call number by its name.

`load(source)` takes an `ArrayBuffer`, a typed array or a `WebAssembly.Module` and returns
`{ version, exports, functionNames, f64, f32 }`. `f64` and `f32` each have `call(name, ints, args)` and
the 31 named members below.

A matrix or vector is an array of numbers (re, im pairs, row-major). `keep` and `which` are `"A"` or `"B"`.
`channel` is `"BitFlip"`, `"PhaseFlip"`, `"BitPhaseFlip"`, `"Depolarizing"`, `"AmplitudeDamping"` or
`"PhaseDamping"`. `paulis` is a string of `I`, `X`, `Y`, `Z`. Other text throws code 100 with no call.

| Member | Arguments | Result |
| --- | --- | --- |
| `hermitianEigenvalues` | d, a | Float64Array |
| `hermitianEigen` | d, a | { values, vectors } |
| `psdSqrt` | d, a | Float64Array |
| `densityFromKet` | d, ket | Float64Array |
| `purity` | d, rho | number |
| `kron` | da, a, db, b | Float64Array |
| `partialTrace` | da, db, keep, rho | Float64Array |
| `partialTranspose` | da, db, which, rho | Float64Array |
| `negativity` | da, db, rho | number |
| `logNegativity` | da, db, rho | number |
| `shannonEntropy` | p | number |
| `vonNeumannEntropy` | d, rho | number |
| `renyiEntropy` | d, alpha, rho | number |
| `relativeEntropy` | d, rho, sigma | number |
| `fidelity` | d, rho, sigma | number |
| `traceDistance` | d, rho, sigma | number |
| `buresDistance` | d, rho, sigma | number |
| `concurrence` | rho | number |
| `entanglementOfFormation` | rho | number |
| `blochVector` | rho | 3 numbers |
| `densityFromBloch` | r | Float64Array |
| `pauliExpectation` | paulis, rho | number |
| `qubitChannelKraus` | channel, p | { count, operators } |
| `applyKraus` | d, kraus, rho | Float64Array |
| `depolarize` | d, p, rho | Float64Array |
| `choiFromKraus` | d, kraus | Float64Array |
| `superoperatorFromKraus` | d, kraus | Float64Array |
| `ptmFromKraus` | nQubits, kraus | Float64Array |
| `krausFromChoi` | d, choi | { count, operators } |
| `haarState` | d, normals | Float64Array |
| `haarUnitary` | d, normals | Float64Array |

A failed call throws `QinfoError` with `code`, `kind` (`code & 255`), `kindName`, `position`
(`(code >> 8) - 1`, -1 for none), `field` and `reason`.

## Use from Node

Use Node 22. Pass this snippet to `node --input-type=module` on standard input
from the repository root:

```js
import { load } from "./wasm/js/qinfo.js";
import { readFileSync } from "node:fs";

const m = await load(readFileSync("target/wasm32-unknown-unknown/release/ricemath_qinfo_wasm.wasm"));
console.log(m.f64.purity(2, [1, 0, 0, 0, 0, 0, 0, 0]));
```

`readFileSync` supplies the module bytes to `load`. When using a saved `.mjs` script,
adjust the import path relative to that script.

## Rules

- Use one module instance for one thread. The instance holds input, output and work buffers;
  create a separate instance for each worker.
- The module has no imports; it needs no WASI or other host functions.
- The `f32` object rounds each float input to f32 and gives f32 values, represented exactly
  as JavaScript numbers. Returned arrays use `Float64Array` storage for either precision.
- Matrices are row-major, with real and imaginary parts in consecutive `re, im` pairs.
  Kraus operators are consecutive blocks of `d * d` complex entries.
- Entropies are in bits. Dimensions are from 1 through 64; bipartite dimensions obey
  `da * db <= 64`, and Choi/superoperator dimensions obey `d * d <= 64`.
- A Rust panic traps and appears in JavaScript as a `WebAssembly.RuntimeError`.
  Ordinary failed calls throw `QinfoError` as described above.
- `@ricemath/qinfo` is the npm package of the wrapper. `wasm/build-npm.sh` copies the module into it
  as `qinfo.wasm`, and `load()` with no argument loads that file. The workflow
  `.github/workflows/npm.yml` publishes it on a tag `npm-v*` with npm trusted publishing.
- The 0.2 functions without a C export are not in this module.
- A browser page is not made yet.

## Tests and proof of equal bits

The WebAssembly step of `tools/gate.sh` builds the release module, then runs `wasm/tests/check-types.mjs`,
the native `wasm/examples/fixture_results.rs`, and `wasm/tests/replay.mjs`. It explicitly skips without Node or the target.
Types checks compare value exports, declarations, runtime members, and package metadata. The native example
compares dispatcher/core bits, fixture errors and fields, eigenvectors, and Kraus counts and operators.
Node checks the export layer against native bits, plus documented wrapper calls and the version.
Each tab-separated line contains `R`, precision, function, `file:line`, comma-separated integers, input f64
bit patterns, status code, result f64 bit patterns, and detail field. Empty lists/fields and error results use `-`;
bit patterns have 16 hex digits. `END 1010` terminates the stream: 505 rows per fixture file, all 31 functions in
both precisions. f32 inputs round inside the dispatcher; results widen exactly to f64.

## Example

Run [wasm/js/example.mjs](../wasm/js/example.mjs) from the repository root.
It uses the same Bell state, Werner state `0.7 B + 0.075 I`, and mixed qubit as
the [C example](../capi/examples/example.c). Each printed number comes from the module;
f64 results use 15 significant digits and f32 concurrence uses six.

After the release build above, copy the module to the path used by the gate and run:

```sh
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_qinfo_wasm.wasm target/wasm/ricemath_qinfo_wasm.wasm
node wasm/js/example.mjs target/wasm/ricemath_qinfo_wasm.wasm
```

The gate runs this example and compares its output with the following block,
captured from a run:

<!-- expected output of wasm/js/example.mjs -->
```text
partialTrace: 0.5 0 0 0.5
vonNeumannEntropy (bits): 1
concurrence: 0.55
negativity: 0.275
fidelity: 1
depolarizing Kraus count: 4
concurrence_f32: 0.550000
purity error: code=257 kind=1 kindName=invalid_input position=0 field=d reason=must be in 1 ..= MAX_DIM
```
