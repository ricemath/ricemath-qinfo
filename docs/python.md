# Python

## Install

The PyPI package is `pyrmathqinfo`. Each platform wheel holds the C library, so it
needs no compiler and has no runtime dependency:

```sh
pip install pyrmathqinfo
```

The package needs Python 3.11 or later. The wheel is one abi3 file for each platform: Linux (x86_64 and
aarch64), macOS (x86_64 and arm64) and Windows (amd64).

```python
import pyrmathqinfo
```

The package looks for the C library in this order: the path in
`RICEMATH_QINFO_LIB`, then `_lib/` next to `_native.py` (an installed wheel),
then this checkout's `target/release/`. To build from source, you need cargo and maturin. Build a wheel from this checkout:
build the C library (`cargo build --release -p ricemath-qinfo-capi`), copy it
to `python/pyrmathqinfo/_lib/`, and run
`maturin build --release -o ../target/wheels` in `python/`.

## Status

Python binding parts 1 to 4 are done: package loading and adapters, the complete
API, fixture replay, and thread checks with a documented example. The package
`pyrmathqinfo` is in `python/`. maturin builds its platform wheels
(`.github/workflows/wheels.yml`, and the wheel step of `tools/gate.sh`). On a `py-v*` tag the
workflow publishes them to PyPI; see [python-release.md](python-release.md). Each
wheel holds two layers:

- the compiled pyo3 module `pyrmathqinfo._native_pyo3` (abi3, CPython 3.11 and
  later), built from `python/pyo3/`;
- the ctypes layer, with the C library in `pyrmathqinfo/_lib/`.

When the wheel is installed, `import pyrmathqinfo` uses the compiled module:
each public function that `pyrmathqinfo._native_pyo3` has replaces the ctypes
function of the same name, and `pyrmathqinfo.NATIVE_PYO3` is that module. The
pyo3 module raises the error classes of the ctypes layer, with the same
`code`, `field` and `reason`. The other public functions use the ctypes layer.
A source checkout without the compiled module uses the ctypes layer only
(`pyrmathqinfo.NATIVE_PYO3` is `None`).

### ctypes and pyo3 call overhead

A ctypes call converts each argument to a ctypes object, allocates the output,
scratch and error-detail buffers in Python, and then calls the C library. A
pyo3 call reads the Python arguments in Rust and calls the Rust core directly.
For small inputs the call overhead is most of the time. Measured with
`python -m timeit` on `purity(2, (0.5, 0, 0, 0.5))` (Linux x86_64, CPython
3.14, Xeon E5-2650 v4, best of 5 runs, three runs each): 1.4 to 1.6 us per call through pyo3 and
20 to 24 us through ctypes.

## Why ctypes

The package is pure Python over the [C library](c-api.md), using `ctypes` and
the Python standard library only. Users of a built shared library need no
compiler. Building that library from this checkout requires Rust and Cargo.
The wrapper packs inputs and owns output, scratch, and error-detail storage
for each call. The mathematical routines run in the Rust core through C.

## Setup

From the repository root, build the shared library and run the example:

```sh
cargo build --release -p ricemath-qinfo-capi
PYTHONPATH=python python3 python/examples/example.py
```

`PYTHONPATH=python` makes the source package importable. By default, it loads
the shared library from this checkout's `target/release/` directory:
`libricemath_qinfo_capi.so` on Linux, `libricemath_qinfo_capi.dylib` on macOS,
or `ricemath_qinfo_capi.dll` on Windows. To select another built library, set
`RICEMATH_QINFO_LIB=<path>` as well. This variable selects the library;
`PYTHONPATH` still needs to make the package importable. For example, on Linux:

```sh
PYTHONPATH=python RICEMATH_QINFO_LIB="$PWD/target/release/libricemath_qinfo_capi.so" python3 python/examples/example.py
```

There is no NumPy dependency, extension compilation, or package download step.

## API

Import with `import pyrmathqinfo as q`. Each computation has an f64 function
and an `_f32` twin with the same arguments and return layout. The latter rounds
inputs to f32 before calling C and returns the f32 results as Python numbers.
The table lists every computation export and its corresponding C exports.
Python signatures omit the C lengths, output pointers, work buffers, and detail
pointer. Inputs accept sequences of Python complex or real numbers.

| Python f64 | Python f32 | C f64 | C f32 |
|---|---|---|---|
| `hermitian_eigenvalues` | `hermitian_eigenvalues_f32` | `rm_qinfo_hermitian_eigenvalues` | `rm_qinfo_hermitian_eigenvalues_f32` |
| `hermitian_eigen` | `hermitian_eigen_f32` | `rm_qinfo_hermitian_eigen` | `rm_qinfo_hermitian_eigen_f32` |
| `psd_sqrt` | `psd_sqrt_f32` | `rm_qinfo_psd_sqrt` | `rm_qinfo_psd_sqrt_f32` |
| `density_from_ket` | `density_from_ket_f32` | `rm_qinfo_density_from_ket` | `rm_qinfo_density_from_ket_f32` |
| `purity` | `purity_f32` | `rm_qinfo_purity` | `rm_qinfo_purity_f32` |
| `kron` | `kron_f32` | `rm_qinfo_kron` | `rm_qinfo_kron_f32` |
| `partial_trace` | `partial_trace_f32` | `rm_qinfo_partial_trace` | `rm_qinfo_partial_trace_f32` |
| `partial_transpose` | `partial_transpose_f32` | `rm_qinfo_partial_transpose` | `rm_qinfo_partial_transpose_f32` |
| `negativity` | `negativity_f32` | `rm_qinfo_negativity` | `rm_qinfo_negativity_f32` |
| `log_negativity` | `log_negativity_f32` | `rm_qinfo_log_negativity` | `rm_qinfo_log_negativity_f32` |
| `shannon_entropy` | `shannon_entropy_f32` | `rm_qinfo_shannon_entropy` | `rm_qinfo_shannon_entropy_f32` |
| `von_neumann_entropy` | `von_neumann_entropy_f32` | `rm_qinfo_von_neumann_entropy` | `rm_qinfo_von_neumann_entropy_f32` |
| `renyi_entropy` | `renyi_entropy_f32` | `rm_qinfo_renyi_entropy` | `rm_qinfo_renyi_entropy_f32` |
| `relative_entropy` | `relative_entropy_f32` | `rm_qinfo_relative_entropy` | `rm_qinfo_relative_entropy_f32` |
| `fidelity` | `fidelity_f32` | `rm_qinfo_fidelity` | `rm_qinfo_fidelity_f32` |
| `trace_distance` | `trace_distance_f32` | `rm_qinfo_trace_distance` | `rm_qinfo_trace_distance_f32` |
| `bures_distance` | `bures_distance_f32` | `rm_qinfo_bures_distance` | `rm_qinfo_bures_distance_f32` |
| `concurrence` | `concurrence_f32` | `rm_qinfo_concurrence` | `rm_qinfo_concurrence_f32` |
| `entanglement_of_formation` | `entanglement_of_formation_f32` | `rm_qinfo_entanglement_of_formation` | `rm_qinfo_entanglement_of_formation_f32` |
| `bloch_vector` | `bloch_vector_f32` | `rm_qinfo_bloch_vector` | `rm_qinfo_bloch_vector_f32` |
| `density_from_bloch` | `density_from_bloch_f32` | `rm_qinfo_density_from_bloch` | `rm_qinfo_density_from_bloch_f32` |
| `pauli_expectation` | `pauli_expectation_f32` | `rm_qinfo_pauli_expectation` | `rm_qinfo_pauli_expectation_f32` |
| `qubit_channel_kraus` | `qubit_channel_kraus_f32` | `rm_qinfo_qubit_channel_kraus` | `rm_qinfo_qubit_channel_kraus_f32` |
| `apply_kraus` | `apply_kraus_f32` | `rm_qinfo_apply_kraus` | `rm_qinfo_apply_kraus_f32` |
| `depolarize` | `depolarize_f32` | `rm_qinfo_depolarize` | `rm_qinfo_depolarize_f32` |
| `choi_from_kraus` | `choi_from_kraus_f32` | `rm_qinfo_choi_from_kraus` | `rm_qinfo_choi_from_kraus_f32` |
| `superoperator_from_kraus` | `superoperator_from_kraus_f32` | `rm_qinfo_superoperator_from_kraus` | `rm_qinfo_superoperator_from_kraus_f32` |
| `ptm_from_kraus` | `ptm_from_kraus_f32` | `rm_qinfo_ptm_from_kraus` | `rm_qinfo_ptm_from_kraus_f32` |
| `kraus_from_choi` | `kraus_from_choi_f32` | `rm_qinfo_kraus_from_choi` | `rm_qinfo_kraus_from_choi_f32` |
| `haar_state` | `haar_state_f32` | `rm_qinfo_haar_state` | `rm_qinfo_haar_state_f32` |
| `haar_unitary` | `haar_unitary_f32` | `rm_qinfo_haar_unitary` | `rm_qinfo_haar_unitary_f32` |
| `process_fidelity` | `process_fidelity_f32` | `rm_qinfo_process_fidelity` | `rm_qinfo_process_fidelity_f32` |
| `average_gate_fidelity` | `average_gate_fidelity_f32` | `rm_qinfo_average_gate_fidelity` | `rm_qinfo_average_gate_fidelity_f32` |
| `ccnr_norm` | `ccnr_norm_f32` | `rm_qinfo_ccnr_norm` | `rm_qinfo_ccnr_norm_f32` |
| `realign` | `realign_f32` | `rm_qinfo_realign` | `rm_qinfo_realign_f32` |
| `choi_from_superoperator` | `choi_from_superoperator_f32` | `rm_qinfo_choi_from_superoperator` | `rm_qinfo_choi_from_superoperator_f32` |
| `superoperator_from_choi` | `superoperator_from_choi_f32` | `rm_qinfo_superoperator_from_choi` | `rm_qinfo_superoperator_from_choi_f32` |
| `trace_preserving_defect` | `trace_preserving_defect_f32` | `rm_qinfo_trace_preserving_defect` | `rm_qinfo_trace_preserving_defect_f32` |
| `unital_defect` | `unital_defect_f32` | `rm_qinfo_unital_defect` | `rm_qinfo_unital_defect_f32` |
| `complementary_channel` | `complementary_channel_f32` | `rm_qinfo_complementary_channel` | `rm_qinfo_complementary_channel_f32` |
| `stinespring_from_kraus` | `stinespring_from_kraus_f32` | `rm_qinfo_stinespring_from_kraus` | `rm_qinfo_stinespring_from_kraus_f32` |
| `kraus_from_stinespring` | `kraus_from_stinespring_f32` | `rm_qinfo_kraus_from_stinespring` | `rm_qinfo_kraus_from_stinespring_f32` |
| `concurrence_pure` | `concurrence_pure_f32` | `rm_qinfo_concurrence_pure` | `rm_qinfo_concurrence_pure_f32` |
| `i_concurrence` | `i_concurrence_f32` | `rm_qinfo_i_concurrence` | `rm_qinfo_i_concurrence_f32` |
| `conditional_entropy` | `conditional_entropy_f32` | `rm_qinfo_conditional_entropy` | `rm_qinfo_conditional_entropy_f32` |
| `mutual_information` | `mutual_information_f32` | `rm_qinfo_mutual_information` | `rm_qinfo_mutual_information_f32` |
| `density_from_gell_mann` | `density_from_gell_mann_f32` | `rm_qinfo_density_from_gell_mann` | `rm_qinfo_density_from_gell_mann_f32` |
| `gell_mann_vector` | `gell_mann_vector_f32` | `rm_qinfo_gell_mann_vector` | `rm_qinfo_gell_mann_vector_f32` |
| `generalized_amplitude_damping_kraus` | `generalized_amplitude_damping_kraus_f32` | `rm_qinfo_generalized_amplitude_damping_kraus` | `rm_qinfo_generalized_amplitude_damping_kraus_f32` |
| `pauli_channel_kraus` | `pauli_channel_kraus_f32` | `rm_qinfo_pauli_channel_kraus` | `rm_qinfo_pauli_channel_kraus_f32` |
| `hilbert_schmidt_distance` | `hilbert_schmidt_distance_f32` | `rm_qinfo_hilbert_schmidt_distance` | `rm_qinfo_hilbert_schmidt_distance_f32` |
| `jensen_shannon_divergence` | `jensen_shannon_divergence_f32` | `rm_qinfo_jensen_shannon_divergence` | `rm_qinfo_jensen_shannon_divergence_f32` |
| `partial_trace_multi` | `partial_trace_multi_f32` | `rm_qinfo_partial_trace_multi` | `rm_qinfo_partial_trace_multi_f32` |
| `permute_subsystems` | `permute_subsystems_f32` | `rm_qinfo_permute_subsystems` | `rm_qinfo_permute_subsystems_f32` |

The remaining public names are:

| Python name | Meaning |
|---|---|
| `Subsystem` | Integer enum: `A` = 0, `B` = 1. Partial trace retains this subsystem; partial transpose transposes it. |
| `QubitChannel` | Integer enum: `BIT_FLIP` = 0, `PHASE_FLIP` = 1, `BIT_PHASE_FLIP` = 2, `DEPOLARIZING` = 3, `AMPLITUDE_DAMPING` = 4, `PHASE_DAMPING` = 5. |
| `Eigen` | Frozen result with `values` (ascending real tuple) and `vectors` (row-major complex tuple, eigenvectors in columns). |
| `QinfoError` | Base exception for a native error; fields described below. |
| `InvalidInputError` | Kind 1; also a `ValueError`. |
| `NoValueError` | Kind 2; also an `ArithmeticError`. |
| `LibraryNotFoundError` | An `OSError` when the selected shared library cannot load; its message identifies the override and repository path. |
| `__version__` | Version string returned by `rm_qinfo_version`. |

Matrices are flat row-major sequences of `d*d` complex entries, with
`1 <= d <= 64`. A bipartite index is `i*db + k`, so the first subsystem is
most significant. Hermitian routines read the lower triangle and real diagonal
after checking Hermitian input. The core does not enforce unit trace or ket
normalization. See [the Rust input rules](../README.md#errors-and-input-rules)
for physical-state checks and spectral cutoffs.

Scalar results are Python floats. Real-vector and complex-matrix results are
tuples. `hermitian_eigen` returns `Eigen`. Channel and Choi-to-Kraus functions
return a tuple of operators, each a row-major complex tuple; their count is
`len(result)`. Functions taking Kraus inputs expect one flat sequence of
consecutive `d*d` blocks, so concatenate the returned operators before reuse.
`haar_state` and `haar_unitary` take caller-supplied real standard normal samples
(respectively `2*d` and `2*d*d`), without an internal random generator.
`ptm_from_kraus` takes a qubit count, rather than a matrix dimension.

`pauli_expectation` accepts a string of 1 to 6 uppercase characters from
`IXYZ`, such as `"XZ"`. Its first character acts on the most significant qubit.
`bloch_vector` returns `(x, y, z)`; `density_from_bloch` takes that real sequence.
All entropy values and entanglement of formation use bits.

Every `QinfoError` instance has these fields:

| Field | Meaning |
|---|---|
| `code` | C status: `kind + 256*(position+1)` for a positioned failure, or kind alone. |
| `kind` | Low eight bits: 1 invalid input, 2 no value, 3 null pointer, 4 panic, 5 unknown error. |
| `kind_name` | C name: `invalid_input`, `no_value`, `null_pointer`, `panic`, or `unknown_error`. |
| `position` | Zero-based C argument position, counting pointers and lengths; -1 when unnamed. |
| `field` | Core input name, or an empty string for an unnamed field. |
| `reason` | Explanation copied from this call's detail struct. |

Kinds other than 1 and 2 raise `QinfoError` itself. `LibraryNotFoundError`
describes loading, not a native status, so it does not have these six fields.
Python signature or conversion errors can also raise ordinary Python errors
before entering C.

## Threads

The C library has no state between calls: no thread-local error, mutable static
storage, or locks. Each Python call allocates separate output, scratch, and
detail structs. `ctypes.CDLL` releases the Python lock during the C call.
Concurrent calls therefore use disjoint mutable native storage. Callers must
not mutate an input sequence while a call packs it.

The error code carries its kind and C argument position; decoding it does not
consult stored error data. A null detail pointer is supported at the native
boundary. The Python adapters supply a detail struct for every call so they can
copy `field` and `reason` into an exception. See [C error details](c-api.md#caller-owned-error-detail).

`python/tests/test_threads_and_example.py::test_threads_equal_serial_bits`
uses eight workers to run all fixture arguments four times in both precisions.
Results match serial bits, including signed zero; error class, code, and field
also match. The test requires completion in under 20 seconds. A second test
makes different failing calls on two threads with null detail, then decodes
the first thread's code on the second thread.

## Equal bits

Part 3's `python/tests/test_replay.py` replays all 1010 Rust result rows:
505 per precision, covering all 31 functions in f64 and f32. It imports no
oracle library. The Rust stream is generated from the existing fixtures by
the fixture-results example. The test decodes the input bits, calls the Python
API, and compares result bits and error codes and fields with the Rust stream.
f32 results are widened exactly to Python floats for this comparison.

This proves wrapper agreement for the fixture inputs, rather than a universal
accuracy bound. The independent oracle comparisons and property tests remain
the core's mathematical validation. The gate runs replay and thread tests
with `RICEMATH_QINFO_RESULTS` set to the generated stream; a missing stream
fails the tests instead of skipping them. Runtime code uses only the standard
library; the development checks use pytest and Ruff when installed.

## Example

[python/examples/example.py](../python/examples/example.py) reduces the Bell
state, measures the Werner state `0.7 B + 0.075 I`, compares the reduced state
with the maximally mixed qubit, counts depolarizing Kraus operators, and shows
an f32 result and a deliberate invalid-dimension error. It imports only
`pyrmathqinfo` and `sys`, and writes with `sys.stdout.write`. f64 values use
15 significant digits and f32 uses 6, matching the C example's formats.

`python/tests/test_threads_and_example.py::test_example_matches_documents`
runs it in a subprocess and checks that its output equals this block and the
expected output in [the C document](c-api.md#example).

<!-- expected output of python/examples/example.py -->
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
