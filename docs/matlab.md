# ricemath-qinfo, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-qinfo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-qinfo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-qinfo/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-qinfo/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#vb)

ricemath-qinfo is a library of ready-made calculations about quantum information. Quantum information is the science of storing and moving data in very small physical systems, such as a single atom or a particle of light. A person who builds or tests such a system needs numbers that say what state it is in, how much noise hurts it, and how strongly its parts are linked. This library gives those numbers. Students, researchers and engineers use it, and so do programmers who write tools for them. For example, you can give the library the description of two atoms and ask how strongly they are linked. The library gives you one number between 0 and 1. The library does not make random numbers and does not use a network. You give it plain lists of numbers, and it gives you plain numbers back.

## Install

This package is in this repository only. It is in no package registry. You build it from a checkout.

- **Supported:** Octave 8.0.0 or newer, and MATLAB R2017b or newer, both on Linux. The package that the steps below make is for one platform and one Octave version. Build it again for another platform.
- **You need:** a Rust toolchain, a C compiler, and Octave (with `mkoctfile`) or MATLAB.

### Build with Octave

From the repository root, build the C library, then the MEX file (a MEX file is a compiled function that Octave and MATLAB can call):

```sh
cargo build --release -p ricemath-qinfo-capi
mkdir -p target/matlab
mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_qinfo_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_qinfo_mex.mex
```

Then, in Octave, build the package outside the checkout and install it:

```matlab
root = pwd;
addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/pkg');
archive = build_pkg(tempname(), fullfile(root, 'target/matlab/ricemath_qinfo_mex.mex'));
pkg('install', '-local', archive);
rmpath('matlab/src', 'matlab/generated', 'target/matlab');
clear ricemath_qinfo_mex;
pkg('load', 'ricemath-qinfo');
```

### Build with MATLAB

Build the static library as above. Then run this on Linux:

```matlab
mex('-R2017b', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_qinfo_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', '-output', 'ricemath_qinfo_mex');
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

Change the library names and the system libraries for other platforms.

### Import

The functions are in the package `ricemath.qinfo`. Call each one with its full name, for example `ricemath.qinfo.purity(rho)`. In the text below, `q.` means `ricemath.qinfo.`.


## Quick start

The first program gets results. It is the file `matlab/examples/example.m`. The gate runs it and compares its output with the block after the marker. The last lines of the program cause an error and catch it without a stop.

```matlab
% EXAMPLE  Density matrices, entropy, channels, distance, and an error.
% Copyright (c) 2026 Kevin J. Rice
rho = ricemath.qinfo.density_from_ket(2, [1; 0]);
fprintf('density: %.12g %.12g %.12g %.12g\n', real(rho));
entropy_bits = ricemath.qinfo.von_neumann_entropy(eye(2) / 2);
fprintf('entropy (bits): %.12g\n', entropy_bits);
mixed = ricemath.qinfo.depolarize(2, 1, rho);
fprintf('depolarized: %.12g %.12g %.12g %.12g\n', real(mixed));
distance = ricemath.qinfo.trace_distance(rho, mixed);
fprintf('trace distance: %.12g\n', distance);
vector = ricemath.qinfo.bloch_vector(single(diag([1 0])));
fprintf('Bloch (single): %.12g %.12g %.12g\n', vector);
[unused, err] = ricemath.qinfo.purity(NaN(2));
fprintf('purity error: %.12g %s %s\n', err.code, err.kind_name, err.field);
```

<!-- expected output of matlab/examples/example.m -->
```text
density: 1 0 0 0
entropy (bits): 1
depolarized: 0.5 0 0 0.5
trace distance: 0.5
Bloch (single): 0 0 1
purity error: 513 invalid_input rho
```

The second program shows an error that is thrown. It has no `err` output, so the call throws:

```matlab
try
    ricemath.qinfo.purity(NaN(2));
catch err
    disp(err.identifier);
end
```

It prints `ricemath:qinfo:invalid_input`.

## Functions

Each name links to its section. `q.` means `ricemath.qinfo.`.

| Function | C export | Call | Result variables |
|---|---|---|---|
| [`apply_kraus`](#apply_kraus) | `rm_qinfo_apply_kraus` | `q.apply_kraus(d, kraus, rho)` | r (complex C-order column) |
| [`average_gate_fidelity`](#average_gate_fidelity) | `rm_qinfo_average_gate_fidelity` | `q.average_gate_fidelity(d, kraus, target)` | r (real scalar) |
| [`bloch_vector`](#bloch_vector) | `rm_qinfo_bloch_vector` | `q.bloch_vector(rho)` | r (x, y, z column) |
| [`bures_distance`](#bures_distance) | `rm_qinfo_bures_distance` | `q.bures_distance(rho, sigma)` | r (real scalar) |
| [`ccnr_norm`](#ccnr_norm) | `rm_qinfo_ccnr_norm` | `q.ccnr_norm(da, db, rho)` | r (real scalar) |
| [`choi_from_kraus`](#choi_from_kraus) | `rm_qinfo_choi_from_kraus` | `q.choi_from_kraus(d, kraus)` | r (complex C-order column) |
| [`choi_from_superoperator`](#choi_from_superoperator) | `rm_qinfo_choi_from_superoperator` | `q.choi_from_superoperator(d, superop)` | r (complex C-order column) |
| [`complementary_channel`](#complementary_channel) | `rm_qinfo_complementary_channel` | `q.complementary_channel(d, kraus, rho)` | rho (complex C-order column), dimension |
| [`concurrence`](#concurrence) | `rm_qinfo_concurrence` | `q.concurrence(rho)` | r (real scalar) |
| [`concurrence_pure`](#concurrence_pure) | `rm_qinfo_concurrence_pure` | `q.concurrence_pure(psi)` | r (real scalar) |
| [`conditional_entropy`](#conditional_entropy) | `rm_qinfo_conditional_entropy` | `q.conditional_entropy(da, db, rho)` | r (real scalar) |
| [`density_from_bloch`](#density_from_bloch) | `rm_qinfo_density_from_bloch` | `q.density_from_bloch(r)` | r (complex C-order column) |
| [`density_from_gell_mann`](#density_from_gell_mann) | `rm_qinfo_density_from_gell_mann` | `q.density_from_gell_mann(d, r)` | r (complex C-order column) |
| [`density_from_ket`](#density_from_ket) | `rm_qinfo_density_from_ket` | `q.density_from_ket(d, ket)` | r (complex C-order column) |
| [`depolarize`](#depolarize) | `rm_qinfo_depolarize` | `q.depolarize(d, p, rho)` | r (complex C-order column) |
| [`entanglement_of_formation`](#entanglement_of_formation) | `rm_qinfo_entanglement_of_formation` | `q.entanglement_of_formation(rho)` | r (real scalar) |
| `error_kind` | `rm_qinfo_error_kind` | `q.error_kind(code)` | kind (low eight status bits; fixed export, no f32 twin) |
| [`fidelity`](#fidelity) | `rm_qinfo_fidelity` | `q.fidelity(rho, sigma)` | r (real scalar) |
| [`gell_mann_vector`](#gell_mann_vector) | `rm_qinfo_gell_mann_vector` | `q.gell_mann_vector(d, rho)` | r (real column) |
| [`generalized_amplitude_damping_kraus`](#generalized_amplitude_damping_kraus) | `rm_qinfo_generalized_amplitude_damping_kraus` | `q.generalized_amplitude_damping_kraus(gamma, p)` | ops (complex C-order column), count |
| [`haar_state`](#haar_state) | `rm_qinfo_haar_state` | `q.haar_state(d, normals)` | r (complex C-order column) |
| [`haar_unitary`](#haar_unitary) | `rm_qinfo_haar_unitary` | `q.haar_unitary(d, normals)` | r (complex C-order column) |
| [`hermitian_eigen`](#hermitian_eigen) | `rm_qinfo_hermitian_eigen` | `q.hermitian_eigen(d, a)` | values (ascending), vectors (C-order column) |
| [`hermitian_eigenvalues`](#hermitian_eigenvalues) | `rm_qinfo_hermitian_eigenvalues` | `q.hermitian_eigenvalues(a)` | values (ascending real column) |
| [`hilbert_schmidt_distance`](#hilbert_schmidt_distance) | `rm_qinfo_hilbert_schmidt_distance` | `q.hilbert_schmidt_distance(rho, sigma)` | r (real scalar) |
| [`i_concurrence`](#i_concurrence) | `rm_qinfo_i_concurrence` | `q.i_concurrence(da, db, psi)` | r (real scalar) |
| [`jensen_shannon_divergence`](#jensen_shannon_divergence) | `rm_qinfo_jensen_shannon_divergence` | `q.jensen_shannon_divergence(d, rho, sigma)` | r (real scalar) |
| [`kraus_from_choi`](#kraus_from_choi) | `rm_qinfo_kraus_from_choi` | `q.kraus_from_choi(d, choi)` | ops (complex C-order column), count |
| [`kraus_from_stinespring`](#kraus_from_stinespring) | `rm_qinfo_kraus_from_stinespring` | `q.kraus_from_stinespring(d, n, v)` | r (complex C-order column) |
| [`kron`](#kron) | `rm_qinfo_kron` | `q.kron(da, a, db, b)` | r (complex C-order column) |
| [`log_negativity`](#log_negativity) | `rm_qinfo_log_negativity` | `q.log_negativity(da, db, rho)` | r (real scalar) |
| [`mutual_information`](#mutual_information) | `rm_qinfo_mutual_information` | `q.mutual_information(da, db, rho)` | r (real scalar) |
| [`negativity`](#negativity) | `rm_qinfo_negativity` | `q.negativity(da, db, rho)` | r (real scalar) |
| [`partial_trace`](#partial_trace) | `rm_qinfo_partial_trace` | `q.partial_trace(da, db, keep, rho)` | r (complex C-order column) |
| [`partial_trace_multi`](#partial_trace_multi) | `rm_qinfo_partial_trace_multi` | `q.partial_trace_multi(dims, keep, rho)` | rho (complex C-order column), dimension |
| [`partial_transpose`](#partial_transpose) | `rm_qinfo_partial_transpose` | `q.partial_transpose(da, db, which, rho)` | r (complex C-order column) |
| [`pauli_channel_kraus`](#pauli_channel_kraus) | `rm_qinfo_pauli_channel_kraus` | `q.pauli_channel_kraus(px, py, pz)` | ops (complex C-order column), count |
| [`pauli_expectation`](#pauli_expectation) | `rm_qinfo_pauli_expectation` | `q.pauli_expectation(paulis, rho)` | r (real scalar) |
| [`permute_subsystems`](#permute_subsystems) | `rm_qinfo_permute_subsystems` | `q.permute_subsystems(dims, perm, rho)` | r (complex C-order column) |
| [`process_fidelity`](#process_fidelity) | `rm_qinfo_process_fidelity` | `q.process_fidelity(d, kraus, target)` | r (real scalar) |
| [`psd_sqrt`](#psd_sqrt) | `rm_qinfo_psd_sqrt` | `q.psd_sqrt(a)` | r (complex C-order column) |
| [`ptm_from_kraus`](#ptm_from_kraus) | `rm_qinfo_ptm_from_kraus` | `q.ptm_from_kraus(n_qubits, kraus)` | r (real C-order column) |
| [`purity`](#purity) | `rm_qinfo_purity` | `q.purity(rho)` | r (real scalar) |
| [`qubit_channel_kraus`](#qubit_channel_kraus) | `rm_qinfo_qubit_channel_kraus` | `q.qubit_channel_kraus(channel, p)` | ops (complex C-order column), count |
| [`realign`](#realign) | `rm_qinfo_realign` | `q.realign(da, db, rho)` | r (complex C-order column) |
| [`relative_entropy`](#relative_entropy) | `rm_qinfo_relative_entropy` | `q.relative_entropy(rho, sigma)` | r (real scalar) |
| [`renyi_entropy`](#renyi_entropy) | `rm_qinfo_renyi_entropy` | `q.renyi_entropy(rho, alpha)` | r (real scalar) |
| [`shannon_entropy`](#shannon_entropy) | `rm_qinfo_shannon_entropy` | `q.shannon_entropy(p)` | r (real scalar) |
| [`stinespring_from_kraus`](#stinespring_from_kraus) | `rm_qinfo_stinespring_from_kraus` | `q.stinespring_from_kraus(d, kraus)` | ops (complex C-order column), count |
| [`superoperator_from_choi`](#superoperator_from_choi) | `rm_qinfo_superoperator_from_choi` | `q.superoperator_from_choi(d, choi)` | r (complex C-order column) |
| [`superoperator_from_kraus`](#superoperator_from_kraus) | `rm_qinfo_superoperator_from_kraus` | `q.superoperator_from_kraus(d, kraus)` | r (complex C-order column) |
| [`trace_distance`](#trace_distance) | `rm_qinfo_trace_distance` | `q.trace_distance(rho, sigma)` | r (real scalar) |
| [`trace_preserving_defect`](#trace_preserving_defect) | `rm_qinfo_trace_preserving_defect` | `q.trace_preserving_defect(d, choi)` | r (real scalar) |
| [`unital_defect`](#unital_defect) | `rm_qinfo_unital_defect` | `q.unital_defect(d, choi)` | r (real scalar) |
| `version` | `rm_qinfo_version` | `q.version()` | version (text; fixed export, no f32 twin) |
| [`von_neumann_entropy`](#von_neumann_entropy) | `rm_qinfo_von_neumann_entropy` | `q.von_neumann_entropy(rho)` | r (real scalar) |

The C export of each function is `rm_qinfo_<function>`. For example, `rm_qinfo_purity` is `q.purity`. Each computing function has a single-precision twin `rm_qinfo_<function>_f32`. You do not call it by name: the class of the input picks the precision (see [Number types](#number-types)). Two helpers have no twin. `q.error_kind(code)` gives the kind number in the low eight bits of a status code. `q.version()` gives the library version as text.

### `apply_kraus`

- **In plain words:** Applies a channel to a state and gives you the new state. You need it to see what a noise does to a state.

- **Call:** `r = q.apply_kraus(d, kraus, rho)`. To get an error value instead of a thrown error: `[r, err] = q.apply_kraus(d, kraus, rho)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | double, whole number | none | the dimension, from 1 to 64. | as in the meaning |
  | `kraus` | complex or real array: the operator blocks joined | none | the operators, one after the other, each `d` times `d` complex numbers, row-major, finite. | as in the meaning |
  | `rho` | complex or real, d-by-d array (or a vector of d*d entries) | none | the state, `d*d` finite complex numbers. | as in the meaning |

- **Result:** r (complex C-order column). The new table, row-major. The class is `double`, or `single` when any input is `single`.
- **Errors:** it fails when `d` is outside 1 to 64, `kraus` is empty, is not a whole number of blocks, or has an entry that is not finite, `rho` has the wrong size or an entry that is not finite, or `out` or `work` is too short. The cause is a bad input, so the identifier is `ricemath:qinfo:invalid_input`. Correct the input that `err.field` names. A step that does not converge gives `ricemath:qinfo:no_value`. See [Errors](#errors) for how to catch them.
- **Method:** It sums K times `rho` times the conjugate transpose of K, for each operator K.

### `average_gate_fidelity`

- **In plain words:** Tells you how well a channel acts on an average input, compared with the gate that you wanted. You need it when you want the usual score for a gate. This function is in the module `channel`.

- **Call:** `r = q.average_gate_fidelity(d, kraus, target)`. To get an error value instead of a thrown error: `[r, err] = q.average_gate_fidelity(d, kraus, target)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | double, whole number | none | see the plain words above | as in the meaning |
  | `kraus` | complex or real array: the operator blocks joined | none | see the plain words above | as in the meaning |
  | `target` | complex or real, d-by-d array (or a vector of d*d entries) | none | see the plain words above | as in the meaning |

- **Result:** r (real scalar). One real number, without units. 1 means a perfect gate. The class is `double`, or `single` when any input is `single`.
- **Errors:** it fails when the same inputs are wrong as for `process_fidelity`. The cause is a bad input, so the identifier is `ricemath:qinfo:invalid_input`. Correct the input that `err.field` names. A step that does not converge gives `ricemath:qinfo:no_value`. See [Errors](#errors) for how to catch them.
- **Method:** It computes (`d` times the process fidelity + 1) divided by (`d` + 1).

### `bloch_vector`

- **In plain words:** Tells you where the state of one qubit sits in the Bloch ball. You need it when you want to see a qubit state as three simple numbers.

- **Call:** `r = q.bloch_vector(rho)`. To get an error value instead of a thrown error: `[r, err] = q.bloch_vector(rho)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | complex or real, d-by-d array (or a vector of d*d entries) | none | the density matrix of one qubit, 4 complex numbers, row-major, without units. | All numbers must be finite. The table must be Hermitian. |

- **Result:** r (x, y, z column). Three real numbers (x, y, z), without units. For a normal state each one is between -1 and 1. The class is `double`, or `single` when any input is `single`.
- **Errors:** it fails when `rho` does not have 4 entries, an entry is not a finite number, or the table is not Hermitian. The cause is a bad input, so the identifier is `ricemath:qinfo:invalid_input`. Correct the input that `err.field` names. A step that does not converge gives `ricemath:qinfo:no_value`. See [Errors](#errors) for how to catch them.
- **Method:** It reads the Pauli X, Y and Z values straight from the entries of the table.

### `bures_distance`

- **In plain words:** Tells you how far apart two states are, as a true distance that comes from the fidelity. You need it when you want a distance that follows how much states look alike.

- **Call:** `r = q.bures_distance(rho, sigma)`. To get an error value instead of a thrown error: `[r, err] = q.bures_distance(rho, sigma)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | complex or real, d-by-d array (or a vector of d*d entries) | none | two density matrices, finite, Hermitian and positive semidefinite, without units. | as in the meaning |
  | `sigma` | complex or real, d-by-d array (or a vector of d*d entries) | none | two density matrices, finite, Hermitian and positive semidefinite, without units. | as in the meaning |

- **Result:** r (real scalar). One real number from 0 to the square root of 2. 0 means that the states are equal. The class is `double`, or `single` when any input is `single`.
- **Errors:** it fails when `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the eigenvalue steps do not converge. The cause is a bad input, so the identifier is `ricemath:qinfo:invalid_input`. Correct the input that `err.field` names. A step that does not converge gives `ricemath:qinfo:no_value`. See [Errors](#errors) for how to catch them.
- **Method:** It computes the square root of (trace of `rho` + trace of `sigma` - 2 times the square root of the fidelity).

### `ccnr_norm`

- **In plain words:** Gives you a number that can show that a state is entangled. If the number is more than 1 for a state with trace 1, the state is entangled. This function is in the module `ppt`.

- **Call:** `r = q.ccnr_norm(da, db, rho)`. To get an error value instead of a thrown error: `[r, err] = q.ccnr_norm(da, db, rho)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `da` | double, whole number | none | see the plain words above | as in the meaning |
  | `db` | double, whole number | none | as for `realign`. | as in the meaning |
  | `rho` | complex or real, d-by-d array (or a vector of d*d entries) | none | as for `realign`. | as in the meaning |

- **Result:** r (real scalar). One real number, 0 or more, without units. The class is `double`, or `single` when any input is `single`.
- **Errors:** it fails when a size or `rho` is not valid, `work` is too short, or the eigenvalue steps do not converge. The cause is a bad input, so the identifier is `ricemath:qinfo:invalid_input`. Correct the input that `err.field` names. A step that does not converge gives `ricemath:qinfo:no_value`. See [Errors](#errors) for how to catch them.
- **Method:** It sums the square roots of the eigenvalues of the realigned table times its conjugate transpose.

### `choi_from_kraus`

- **In plain words:** Turns the Kraus operators of a channel into one big table, the Choi matrix. You need it to study a channel as one table.

- **Call:** `r = q.choi_from_kraus(d, kraus)`. To get an error value instead of a thrown error: `[r, err] = q.choi_from_kraus(d, kraus)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | double, whole number | none | the dimension, from 1 to 8 (`d*d` at most 64). | as in the meaning |
  | `kraus` | complex or real array: the operator blocks joined | none | the operators, each `d*d` finite complex numbers, row-major. | as in the meaning |

- **Result:** r (complex C-order column). The Choi matrix, row-major. It is not divided by `d`. The class is `double`, or `single` when any input is `single`.
- **Errors:** it fails when `d` is less than 1 or `d*d` is more than 64, `kraus` is empty, incomplete or not finite, or `out` is too short. The cause is a bad input, so the identifier is `ricemath:qinfo:invalid_input`. Correct the input that `err.field` names. A step that does not converge gives `ricemath:qinfo:no_value`. See [Errors](#errors) for how to catch them.
- **Method:** It sums, for each operator, the outer product of the operator with its conjugate.

### `choi_from_superoperator`

- **In plain words:** Changes the superoperator of a channel into its Choi matrix. It is the inverse of `superoperator_from_choi`. This function is in the module `represent`.

- **Call:** `r = q.choi_from_superoperator(d, superop)`. To get an error value instead of a thrown error: `[r, err] = q.choi_from_superoperator(d, superop)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | double, whole number | none | the dimension, from 1 to 8. | as in the meaning |
  | `superop` | complex or real, d-by-d array (or a vector of d*d entries) | none | `d` to the fourth power finite complex numbers. | as in the meaning |

- **Result:** r (complex C-order column). The Choi matrix. The class is `double`, or `single` when any input is `single`.
- **Errors:** it fails when `d` is not valid, `superop` has the wrong size or an entry that is not finite, or `out` is too short. The cause is a bad input, so the identifier is `ricemath:qinfo:invalid_input`. Correct the input that `err.field` names. A step that does not converge gives `ricemath:qinfo:no_value`. See [Errors](#errors) for how to catch them.
- **Method:** It copies each entry to a new place by a fixed rule.

### `complementary_channel`

- **In plain words:** Tells you what the surroundings of a system learn when a channel acts on it. This function is in the module `represent`.

- **Call:** `[rho, dimension] = q.complementary_channel(d, kraus, rho)`. To get an error value instead of a thrown error: `[rho, dimension, err] = q.complementary_channel(d, kraus, rho)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | double, whole number | none | the dimension. | as in the meaning |
  | `kraus` | complex or real array: the operator blocks joined | none | the operators, finite. | as in the meaning |
  | `rho` | complex or real, d-by-d array (or a vector of d*d entries) | none | the state, `d*d` finite complex numbers. | as in the meaning |

- **Result:** rho (complex C-order column), dimension. The number of operators `n`, and the `n` by `n` table. The class is `double`, or `single` when any input is `single`.
- **Errors:** it fails when an input is not valid, or `out` or `work` is too short. The cause is a bad input, so the identifier is `ricemath:qinfo:invalid_input`. Correct the input that `err.field` names. A step that does not converge gives `ricemath:qinfo:no_value`. See [Errors](#errors) for how to catch them.
- **Method:** It computes the trace of K_m times `rho` times the conjugate transpose of K_l for each pair of operators.

### `concurrence`

- **In plain words:** Tells you how strongly two qubits are linked. You need it to check whether two qubits are entangled.

- **Call:** `r = q.concurrence(rho)`. To get an error value instead of a thrown error: `[r, err] = q.concurrence(rho)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | complex or real, d-by-d array (or a vector of d*d entries) | none | the density matrix of two qubits, 16 complex numbers, row-major, finite and Hermitian, without units. | as in the meaning |

- **Result:** r (real scalar). One real number from 0 to 1. 0 means no entanglement and 1 means the strongest link. The class is `double`, or `single` when any input is `single`.
- **Errors:** it fails when `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has an eigenvalue that is clearly negative, `work` is too short, or the eigenvalue steps do not converge. The cause is a bad input, so the identifier is `ricemath:qinfo:invalid_input`. Correct the input that `err.field` names. A step that does not converge gives `ricemath:qinfo:no_value`. See [Errors](#errors) for how to catch them.
- **Method:** It uses the formula of Wootters, which takes the four square roots of the eigenvalues of a product with the flipped state.

### `concurrence_pure`

- **In plain words:** Tells you how strongly two qubits are linked when you know their pure state exactly. You need it for a ket of two qubits. This function is in the module `concurrence`.

- **Call:** `r = q.concurrence_pure(psi)`. To get an error value instead of a thrown error: `[r, err] = q.concurrence_pure(psi)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `psi` | complex or real vector | none | the ket of two qubits, 4 finite complex numbers. | They need not be normal. |

- **Result:** r (real scalar). One real number from 0 to 1. The class is `double`, or `single` when any input is `single`.
- **Errors:** it fails when `psi` does not have 4 entries, has an entry that is not finite, or has length zero. The cause is a bad input, so the identifier is `ricemath:qinfo:invalid_input`. Correct the input that `err.field` names. A step that does not converge gives `ricemath:qinfo:no_value`. See [Errors](#errors) for how to catch them.
- **Method:** It computes twice the size of (first times last minus the two middle entries), divided by the squared length.

### `conditional_entropy`

- **In plain words:** Tells you how much uncertainty is left in part A when you know part B. The result can be negative for entangled states. This function is in the module `entropy`.

- **Call:** `r = q.conditional_entropy(da, db, rho)`. To get an error value instead of a thrown error: `[r, err] = q.conditional_entropy(da, db, rho)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `da` | double, whole number | none | the sizes of the two parts, at least 1, with a product of at most 64. | as in the meaning |
  | `db` | double, whole number | none | the sizes of the two parts, at least 1, with a product of at most 64. | as in the meaning |
  | `rho` | complex or real, d-by-d array (or a vector of d*d entries) | none | the joint density matrix, finite, Hermitian and positive semidefinite. | as in the meaning |

- **Result:** r (real scalar). One real number, in bits. The class is `double`, or `single` when any input is `single`.
- **Errors:** it fails when a size is not valid, `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the steps do not converge. The cause is a bad input, so the identifier is `ricemath:qinfo:invalid_input`. Correct the input that `err.field` names. A step that does not converge gives `ricemath:qinfo:no_value`. See [Errors](#errors) for how to catch them.
- **Method:** It takes the entropy of the whole state minus the entropy of part B.

### `density_from_bloch`

- **In plain words:** Builds the density matrix of one qubit from its three Bloch numbers. You need it when you start from a point in the Bloch ball.

- **Call:** `r = q.density_from_bloch(r)`. To get an error value instead of a thrown error: `[r, err] = q.density_from_bloch(r)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r` | real vector | none | three finite real numbers (x, y, z), without units. | A normal state has a length of at most 1, but the function does not check this. |

- **Result:** r (complex C-order column). The 4 entries of the 2 by 2 density matrix, row-major. The class is `double`, or `single` when any input is `single`.
- **Errors:** it fails when a number of `r` is not finite, or `out` has fewer than 4 entries. The cause is a bad input, so the identifier is `ricemath:qinfo:invalid_input`. Correct the input that `err.field` names. A step that does not converge gives `ricemath:qinfo:no_value`. See [Errors](#errors) for how to catch them.
- **Method:** It adds the identity and x, y and z times the Pauli matrices, and halves the sum.

### `density_from_gell_mann`

- **In plain words:** Builds a density matrix back from the coordinates of `gell_mann_vector`. You need it to return from the coordinates to the table. This function is in the module `bloch`.

- **Call:** `r = q.density_from_gell_mann(d, r)`. To get an error value instead of a thrown error: `[r, err] = q.density_from_gell_mann(d, r)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | double, whole number | none | the dimension, from 2 to 64. | as in the meaning |
  | `r` | real vector | none | `d*d-1` finite real numbers, without units. | as in the meaning |

- **Result:** r (complex C-order column). The density matrix with trace 1, row-major. The class is `double`, or `single` when any input is `single`.
- **Errors:** it fails when `d` is outside 2 to 64, `r` has the wrong length or an entry that is not finite, or `out` is too short. The cause is a bad input, so the identifier is `ricemath:qinfo:invalid_input`. Correct the input that `err.field` names. A step that does not converge gives `ricemath:qinfo:no_value`. See [Errors](#errors) for how to catch them.
- **Method:** It adds the identity divided by `d` and each coordinate times its Gell-Mann matrix, halved.

### `density_from_ket`

- **In plain words:** Turns the list of numbers of a pure state into its density matrix. You need it when other functions ask for a density matrix and you have a ket.

- **Call:** `r = q.density_from_ket(d, ket)`. To get an error value instead of a thrown error: `[r, err] = q.density_from_ket(d, ket)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | double, whole number | none | the dimension, from 1 to 64. | as in the meaning |
  | `ket` | complex or real vector | none | exactly `d` finite complex numbers, without units. | Make the length 1 first if you want trace 1. |

- **Result:** r (complex C-order column). The density matrix, row-major. The class is `double`, or `single` when any input is `single`.
- **Errors:** it fails when `d` is outside 1 to 64, `ket` does not have `d` entries or has an entry that is not finite, or `out` is too short. The cause is a bad input, so the identifier is `ricemath:qinfo:invalid_input`. Correct the input that `err.field` names. A step that does not converge gives `ricemath:qinfo:no_value`. See [Errors](#errors) for how to catch them.
- **Method:** It multiplies the ket by its own conjugate, entry by entry.

### `depolarize`

- **In plain words:** Mixes a state with pure noise. You need it to model white noise on a system of any size.

- **Call:** `r = q.depolarize(d, p, rho)`. To get an error value instead of a thrown error: `[r, err] = q.depolarize(d, p, rho)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | double, whole number | none | the dimension, from 1 to 64. | as in the meaning |
  | `p` | real scalar | none | the share of noise, without units, from 0 to 1. | 0 keeps the state and 1 gives the fully mixed state. |
  | `rho` | complex or real, d-by-d array (or a vector of d*d entries) | none | the state, `d*d` finite complex numbers. | as in the meaning |

- **Result:** r (complex C-order column). The new table, row-major. The class is `double`, or `single` when any input is `single`.
- **Errors:** it fails when `d` is outside 1 to 64, `p` is not finite or is outside 0 to 1, `rho` has the wrong size or an entry that is not finite, or `out` is too short. The cause is a bad input, so the identifier is `ricemath:qinfo:invalid_input`. Correct the input that `err.field` names. A step that does not converge gives `ricemath:qinfo:no_value`. See [Errors](#errors) for how to catch them.
- **Method:** It computes (1 - `p`) times `rho` plus `p` times the trace of `rho` times the identity divided by `d`.

### `entanglement_of_formation`

- **In plain words:** Tells you how many bits of entanglement two qubits hold. You need it when you want the link measured in bits.

- **Call:** `r = q.entanglement_of_formation(rho)`. To get an error value instead of a thrown error: `[r, err] = q.entanglement_of_formation(rho)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | complex or real, d-by-d array (or a vector of d*d entries) | none | the density matrix of two qubits, 16 complex numbers, row-major, finite and Hermitian, without units. | as in the meaning |

- **Result:** r (real scalar). One real number from 0 to 1, in bits. The class is `double`, or `single` when any input is `single`.
- **Errors:** it fails when `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has an eigenvalue that is clearly negative, `work` is too short, or the eigenvalue steps do not converge. The cause is a bad input, so the identifier is `ricemath:qinfo:invalid_input`. Correct the input that `err.field` names. A step that does not converge gives `ricemath:qinfo:no_value`. See [Errors](#errors) for how to catch them.
- **Method:** It computes the concurrence and puts it into the binary entropy formula of Wootters.

### `fidelity`

- **In plain words:** Tells you how much two states look alike. You need it to compare the state that you made with the state that you wanted.

- **Call:** `r = q.fidelity(rho, sigma)`. To get an error value instead of a thrown error: `[r, err] = q.fidelity(rho, sigma)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | complex or real, d-by-d array (or a vector of d*d entries) | none | two density matrices, `d*d` complex numbers each, finite, Hermitian and positive semidefinite, without units. | as in the meaning |
  | `sigma` | complex or real, d-by-d array (or a vector of d*d entries) | none | two density matrices, `d*d` complex numbers each, finite, Hermitian and positive semidefinite, without units. | as in the meaning |

- **Result:** r (real scalar). One real number from 0 to 1. 1 means that the states are equal. The class is `double`, or `single` when any input is `single`.
- **Errors:** it fails when `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the eigenvalue steps do not converge. The cause is a bad input, so the identifier is `ricemath:qinfo:invalid_input`. Correct the input that `err.field` names. A step that does not converge gives `ricemath:qinfo:no_value`. See [Errors](#errors) for how to catch them.
- **Method:** It uses the formula of Uhlmann: the square of the trace of the square root of the product that has the square root of `rho` on both sides of `sigma`.

### `gell_mann_vector`

- **In plain words:** Tells you the coordinates of a state that has more than two levels. It does for a bigger system what the Bloch vector does for a qubit. This function is in the module `bloch`.

- **Call:** `r = q.gell_mann_vector(d, rho)`. To get an error value instead of a thrown error: `[r, err] = q.gell_mann_vector(d, rho)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | double, whole number | none | the dimension, from 2 to 64. | as in the meaning |
  | `rho` | complex or real, d-by-d array (or a vector of d*d entries) | none | the density matrix, `d` times `d` complex numbers, row-major, finite and Hermitian, without units. | as in the meaning |

- **Result:** r (real column). `d*d-1` real numbers. For `d` = 2 they are the three Bloch numbers. The class is `double`, or `single` when any input is `single`.
- **Errors:** it fails when `d` is outside 2 to 64, `rho` has the wrong size, has an entry that is not finite, or is not Hermitian, or `out` is too short. The cause is a bad input, so the identifier is `ricemath:qinfo:invalid_input`. Correct the input that `err.field` names. A step that does not converge gives `ricemath:qinfo:no_value`. See [Errors](#errors) for how to catch them.
- **Method:** It takes the trace of `rho` times each of the Gell-Mann matrices.

### `generalized_amplitude_damping_kraus`

- **In plain words:** Gives you the Kraus operators of a qubit that loses energy to a warm surrounding. You need it to model a qubit that relaxes toward a mixed state. This function is in the module `channel`.

- **Call:** `[ops, count] = q.generalized_amplitude_damping_kraus(gamma, p)`. To get an error value instead of a thrown error: `[ops, count, err] = q.generalized_amplitude_damping_kraus(gamma, p)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | real scalar | none | the damping, without units, from 0 to 1. | as in the meaning |
  | `p` | real scalar | none | the share of the first level in the final state, without units, from 0 to 1. | as in the meaning |

- **Result:** ops (complex C-order column), count. The number of operators (4). They are, each as 4 numbers. The class is `double`, or `single` when any input is `single`.
- **Errors:** it fails when `gamma` or `p` is not finite or is outside 0 to 1, or `out` has fewer than 16 entries. The cause is a bad input, so the identifier is `ricemath:qinfo:invalid_input`. Correct the input that `err.field` names. A step that does not converge gives `ricemath:qinfo:no_value`. See [Errors](#errors) for how to catch them.
- **Method:** It writes the four standard operators of this noise from `gamma` and `p`.

### `haar_state`

- **In plain words:** Turns random numbers into a random pure state of a system. You need it to test a method on states that are chosen in the fairest way. The library makes no random numbers, so you give them.

- **Call:** `r = q.haar_state(d, normals)`. To get an error value instead of a thrown error: `[r, err] = q.haar_state(d, normals)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | double, whole number | none | the dimension, from 1 to 64. | as in the meaning |
  | `normals` | real vector | none | exactly `2*d` finite random numbers from the standard normal distribution (mean 0, spread 1), without units. | as in the meaning |

- **Result:** r (complex C-order column). A ket of length 1. The class is `double`, or `single` when any input is `single`.
- **Errors:** it fails when `d` is outside 1 to 64, `normals` does not have exactly `2*d` finite numbers, `out` is too short, or all the numbers are zero. The cause is a bad input, so the identifier is `ricemath:qinfo:invalid_input`. Correct the input that `err.field` names. A step that does not converge gives `ricemath:qinfo:no_value`. See [Errors](#errors) for how to catch them.
- **Method:** It uses pairs of numbers as complex numbers and divides them by their total length.

### `haar_unitary`

- **In plain words:** Turns random numbers into a random rotation of a system. A rotation is a table that keeps all lengths. You need it to test a method on rotations that are chosen in the fairest way.

- **Call:** `r = q.haar_unitary(d, normals)`. To get an error value instead of a thrown error: `[r, err] = q.haar_unitary(d, normals)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | double, whole number | none | the dimension, from 1 to 64. | as in the meaning |
  | `normals` | real vector | none | exactly `2*d*d` finite random numbers from the standard normal distribution (mean 0, spread 1), without units. | as in the meaning |

- **Result:** r (complex C-order column). A unitary table, row-major. The class is `double`, or `single` when any input is `single`.
- **Errors:** it fails when `d` is outside 1 to 64, `normals` does not have exactly `2*d*d` finite numbers, `out` is too short, or two columns depend on each other, so that one has length zero after the other is removed. The cause is a bad input, so the identifier is `ricemath:qinfo:invalid_input`. Correct the input that `err.field` names. A step that does not converge gives `ricemath:qinfo:no_value`. See [Errors](#errors) for how to catch them.
- **Method:** It makes the columns orthogonal one by one (the Gram-Schmidt method), with a positive real part on the diagonal of R.

### `hermitian_eigen`

- **In plain words:** Gives you the eigenvalues and the eigenvectors of a Hermitian table. You need it when you also want the special directions.

- **Call:** `[values, vectors] = q.hermitian_eigen(d, a)`. To get an error value instead of a thrown error: `[values, vectors, err] = q.hermitian_eigen(d, a)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | double, whole number | none | the size, from 1 to 64. | as in the meaning |
  | `a` | complex or real, d-by-d array (or a vector of d*d entries) | none | the Hermitian table, `d*d` finite complex numbers. | as in the meaning |

- **Result:** values (ascending), vectors (C-order column). The eigenvalues in `values`, from small to large. The eigenvectors are the columns of `vectors`. The class is `double`, or `single` when any input is `single`.
- **Errors:** it fails when `d` is outside 1 to 64, `a` has the wrong size, has an entry that is not finite, or is not Hermitian, one of the output lists is too short, or the steps do not converge. The cause is a bad input, so the identifier is `ricemath:qinfo:invalid_input`. Correct the input that `err.field` names. A step that does not converge gives `ricemath:qinfo:no_value`. See [Errors](#errors) for how to catch them.
- **Method:** It uses the Jacobi rotation method and keeps the rotations as the eigenvectors.

### `hermitian_eigenvalues`

- **In plain words:** Gives you the eigenvalues of a Hermitian table, from small to large. You need it when you want only the numbers and not the directions.

- **Call:** `values = q.hermitian_eigenvalues(a)`. To get an error value instead of a thrown error: `[values, err] = q.hermitian_eigenvalues(a)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | complex or real, d-by-d array (or a vector of d*d entries) | none | the Hermitian table, `d*d` finite complex numbers, row-major. | as in the meaning |

- **Result:** values (ascending real column). The `d` eigenvalues, in `values`, from small to large. They have the same unit as the entries of `a`. The class is `double`, or `single` when any input is `single`.
- **Errors:** it fails when `d` is outside 1 to 64, `a` has the wrong size, has an entry that is not finite, or is not Hermitian, `values` or `work` is too short, or the steps do not converge. The cause is a bad input, so the identifier is `ricemath:qinfo:invalid_input`. Correct the input that `err.field` names. A step that does not converge gives `ricemath:qinfo:no_value`. See [Errors](#errors) for how to catch them.
- **Method:** It uses the Jacobi rotation method on the Hermitian table.

### `hilbert_schmidt_distance`

- **In plain words:** Tells you how far apart two tables are, entry by entry. You need it for a quick distance without work space. This function is in the module `distance`.

- **Call:** `r = q.hilbert_schmidt_distance(rho, sigma)`. To get an error value instead of a thrown error: `[r, err] = q.hilbert_schmidt_distance(rho, sigma)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | complex or real, d-by-d array (or a vector of d*d entries) | none | two Hermitian tables, `d*d` finite complex numbers each, without units. | as in the meaning |
  | `sigma` | complex or real, d-by-d array (or a vector of d*d entries) | none | two Hermitian tables, `d*d` finite complex numbers each, without units. | as in the meaning |

- **Result:** r (real scalar). One real number, 0 or more. 0 means that the tables are equal. The class is `double`, or `single` when any input is `single`.
- **Errors:** it fails when `d` is not valid, or a table has the wrong size, has an entry that is not finite, or is not Hermitian. The cause is a bad input, so the identifier is `ricemath:qinfo:invalid_input`. Correct the input that `err.field` names. A step that does not converge gives `ricemath:qinfo:no_value`. See [Errors](#errors) for how to catch them.
- **Method:** It takes the square root of the sum of the squared sizes of the differences, scaled to avoid overflow.

### `i_concurrence`

- **In plain words:** Tells you how strongly the two parts of a pure state are linked, when the parts can be larger than a qubit. This function is in the module `concurrence`.

- **Call:** `r = q.i_concurrence(da, db, psi)`. To get an error value instead of a thrown error: `[r, err] = q.i_concurrence(da, db, psi)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `da` | double, whole number | none | the sizes of the two parts, at least 1. | as in the meaning |
  | `db` | double, whole number | none | the sizes of the two parts, at least 1. | as in the meaning |
  | `psi` | complex or real vector | none | the ket, `da*db` finite complex numbers. | as in the meaning |

- **Result:** r (real scalar). One real number, without units. The class is `double`, or `single` when any input is `single`.
- **Errors:** it fails when a size is not valid, or `psi` has the wrong length, has an entry that is not finite, or has length zero. The cause is a bad input, so the identifier is `ricemath:qinfo:invalid_input`. Correct the input that `err.field` names. A step that does not converge gives `ricemath:qinfo:no_value`. See [Errors](#errors) for how to catch them.
- **Method:** It sums the squares of all 2 by 2 minors of the ket written as a table.

### `jensen_shannon_divergence`

- **In plain words:** Tells you how different two states are, on a scale from 0 to 1 bit. You need it when you want a smooth number that is the same in both directions. This function is in the module `distance`.

- **Call:** `r = q.jensen_shannon_divergence(d, rho, sigma)`. To get an error value instead of a thrown error: `[r, err] = q.jensen_shannon_divergence(d, rho, sigma)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | double, whole number | none | the dimension, from 1 to 64. | as in the meaning |
  | `rho` | complex or real, d-by-d array (or a vector of d*d entries) | none | two density matrices, finite, Hermitian and positive semidefinite, without units. | as in the meaning |
  | `sigma` | complex or real, d-by-d array (or a vector of d*d entries) | none | two density matrices, finite, Hermitian and positive semidefinite, without units. | as in the meaning |

- **Result:** r (real scalar). One real number from 0 to 1, in bits. The class is `double`, or `single` when any input is `single`.
- **Errors:** it fails when `d` is not valid, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the eigenvalue steps do not converge. The cause is a bad input, so the identifier is `ricemath:qinfo:invalid_input`. Correct the input that `err.field` names. A step that does not converge gives `ricemath:qinfo:no_value`. See [Errors](#errors) for how to catch them.
- **Method:** It takes the entropy of the mean of the two states, minus the mean of their two entropies.

### `kraus_from_choi`

- **In plain words:** Turns the Choi matrix of a channel back into Kraus operators. You need it when you have the big table and want operators.

- **Call:** `[ops, count] = q.kraus_from_choi(d, choi)`. To get an error value instead of a thrown error: `[ops, count, err] = q.kraus_from_choi(d, choi)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | double, whole number | none | the dimension, from 1 to 8 (`d*d` at most 64). | as in the meaning |
  | `choi` | complex or real, d-by-d array (or a vector of d*d entries) | none | the Choi matrix, `d` to the fourth power finite complex numbers, Hermitian. | as in the meaning |

- **Result:** ops (complex C-order column), count. The number of operators, and the operators. The operators are not unique. The class is `double`, or `single` when any input is `single`.
- **Errors:** it fails when `d` is less than 1 or `d*d` is more than 64, `choi` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `out` or `work` is too short, or the steps do not converge. The cause is a bad input, so the identifier is `ricemath:qinfo:invalid_input`. Correct the input that `err.field` names. A step that does not converge gives `ricemath:qinfo:no_value`. See [Errors](#errors) for how to catch them.
- **Method:** It finds the eigenvalues and eigenvectors of the Choi matrix and scales each eigenvector by the root of its eigenvalue.

### `kraus_from_stinespring`

- **In plain words:** Takes the Kraus operators back out of the tall table of `stinespring_from_kraus`. This function is in the module `represent`.

- **Call:** `r = q.kraus_from_stinespring(d, n, v)`. To get an error value instead of a thrown error: `[r, err] = q.kraus_from_stinespring(d, n, v)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | double, whole number | none | the dimension. | as in the meaning |
  | `n` | double, whole number | none | the number of operators. | as in the meaning |
  | `v` | complex or real, d-by-d array (or a vector of d*d entries) | none | the tall table, `n*d` by `d`, finite. | as in the meaning |

- **Result:** r (complex C-order column). The `n` operators. The class is `double`, or `single` when any input is `single`.
- **Errors:** it fails when `d` or `n` is not valid, `v` has the wrong size or an entry that is not finite, or `out` is too short. The cause is a bad input, so the identifier is `ricemath:qinfo:invalid_input`. Correct the input that `err.field` names. A step that does not converge gives `ricemath:qinfo:no_value`. See [Errors](#errors) for how to catch them.
- **Method:** It cuts the tall table into blocks of `d` rows.

### `kron`

- **In plain words:** Joins two systems into one bigger system. You need it to describe two qubits when you know each qubit alone.

- **Call:** `r = q.kron(da, a, db, b)`. To get an error value instead of a thrown error: `[r, err] = q.kron(da, a, db, b)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `da` | double, whole number | none | the sizes of the two tables, at least 1, with `da*db` at most 64. | A qubit has size 2. |
  | `a` | complex or real, d-by-d array (or a vector of d*d entries) | none | the two tables, row-major, finite. | as in the meaning |
  | `db` | double, whole number | none | the sizes of the two tables, at least 1, with `da*db` at most 64. | A qubit has size 2. |
  | `b` | complex or real, d-by-d array (or a vector of d*d entries) | none | the two tables, row-major, finite. | as in the meaning |

- **Result:** r (complex C-order column). The joint table, row-major. The first system is the most significant. The class is `double`, or `single` when any input is `single`.
- **Errors:** it fails when `da` or `db` is outside its range, `a` or `b` has the wrong size or an entry that is not finite, or `out` is too short. The cause is a bad input, so the identifier is `ricemath:qinfo:invalid_input`. Correct the input that `err.field` names. A step that does not converge gives `ricemath:qinfo:no_value`. See [Errors](#errors) for how to catch them.
- **Method:** It multiplies each entry of `a` by the whole table `b`.

### `log_negativity`

- **In plain words:** Tells you the entanglement of two parts as a number of bits. You need it when you want a measure that adds up for independent pairs.

- **Call:** `r = q.log_negativity(da, db, rho)`. To get an error value instead of a thrown error: `[r, err] = q.log_negativity(da, db, rho)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `da` | double, whole number | none | see the plain words above | as in the meaning |
  | `db` | double, whole number | none | see the plain words above | as in the meaning |
  | `rho` | complex or real, d-by-d array (or a vector of d*d entries) | none | see the plain words above | as in the meaning |

- **Result:** r (real scalar). One real number, 0 or more, in bits. The class is `double`, or `single` when any input is `single`.
- **Errors:** it fails when the same inputs are wrong as for `negativity`, or when the total size of all eigenvalues is zero. The cause is a bad input, so the identifier is `ricemath:qinfo:invalid_input`. Correct the input that `err.field` names. A step that does not converge gives `ricemath:qinfo:no_value`. See [Errors](#errors) for how to catch them.
- **Method:** It takes the base-2 logarithm of the sum of the sizes of the eigenvalues of the partial transpose.

### `mutual_information`

- **In plain words:** Tells you how much part A and part B know about each other. You need it to measure all links between two parts. This function is in the module `entropy`.

- **Call:** `r = q.mutual_information(da, db, rho)`. To get an error value instead of a thrown error: `[r, err] = q.mutual_information(da, db, rho)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `da` | double, whole number | none | see the plain words above | as in the meaning |
  | `db` | double, whole number | none | see the plain words above | as in the meaning |
  | `rho` | complex or real, d-by-d array (or a vector of d*d entries) | none | see the plain words above | as in the meaning |

- **Result:** r (real scalar). One real number, 0 or more, in bits. The class is `double`, or `single` when any input is `single`.
- **Errors:** it fails when the same inputs are wrong as for `conditional_entropy`. The cause is a bad input, so the identifier is `ricemath:qinfo:invalid_input`. Correct the input that `err.field` names. A step that does not converge gives `ricemath:qinfo:no_value`. See [Errors](#errors) for how to catch them.
- **Method:** It adds the entropies of the two parts and subtracts the entropy of the whole state.

### `negativity`

- **In plain words:** Tells you how entangled two parts are, for parts of any size. You need it when the concurrence does not apply, for example for two parts that are larger than a qubit.

- **Call:** `r = q.negativity(da, db, rho)`. To get an error value instead of a thrown error: `[r, err] = q.negativity(da, db, rho)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `da` | double, whole number | none | the sizes of the two parts, at least 1, with `da*db` at most 64. | as in the meaning |
  | `db` | double, whole number | none | the sizes of the two parts, at least 1, with `da*db` at most 64. | as in the meaning |
  | `rho` | complex or real, d-by-d array (or a vector of d*d entries) | none | the joint density matrix, finite and Hermitian, without units. | as in the meaning |

- **Result:** r (real scalar). One real number, 0 or more, without units. 0 means that the test finds no entanglement. The class is `double`, or `single` when any input is `single`.
- **Errors:** it fails when a size is outside its range, `rho` has the wrong size, has an entry that is not finite, or is not Hermitian, `work` is too short, or the eigenvalue steps do not converge. The cause is a bad input, so the identifier is `ricemath:qinfo:invalid_input`. Correct the input that `err.field` names. A step that does not converge gives `ricemath:qinfo:no_value`. See [Errors](#errors) for how to catch them.
- **Method:** It sums the sizes of the negative eigenvalues of the partial transpose.

### `partial_trace`

- **In plain words:** Cuts one part away from a two-part system and keeps the other. You need it to ask what the state of one part is when you ignore the other.

- **Call:** `r = q.partial_trace(da, db, keep, rho)`. To get an error value instead of a thrown error: `[r, err] = q.partial_trace(da, db, keep, rho)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `da` | double, whole number | none | the sizes of part A and part B, at least 1, with `da*db` at most 64. | as in the meaning |
  | `db` | double, whole number | none | the sizes of part A and part B, at least 1, with `da*db` at most 64. | as in the meaning |
  | `keep` | double, whole numbers | none | the part to keep (A or B). | as in the meaning |
  | `rho` | complex or real, d-by-d array (or a vector of d*d entries) | none | the joint table, `(da*db)` squared finite complex numbers. | as in the meaning |

- **Result:** r (complex C-order column). The table of the kept part, row-major. The class is `double`, or `single` when any input is `single`.
- **Errors:** it fails when `da` or `db` is outside its range, `rho` has the wrong size or an entry that is not finite, or `out` is too short. The cause is a bad input, so the identifier is `ricemath:qinfo:invalid_input`. Correct the input that `err.field` names. A step that does not converge gives `ricemath:qinfo:no_value`. See [Errors](#errors) for how to catch them.
- **Method:** It sums the entries that have the same position in the part that you drop.

### `partial_trace_multi`

- **In plain words:** Cuts away any set of parts from a system that has many parts. You need it when you have three or more parts. This function is in the module `composite`.

- **Call:** `[rho, dimension] = q.partial_trace_multi(dims, keep, rho)`. To get an error value instead of a thrown error: `[rho, dimension, err] = q.partial_trace_multi(dims, keep, rho)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `dims` | double vector, whole numbers | none | the size of each part, each at least 1, with a product of at most 64. | as in the meaning |
  | `keep` | double, whole numbers | none | one yes or no for each part. | as in the meaning |
  | `rho` | complex or real, d-by-d array (or a vector of d*d entries) | none | the joint table, finite. | as in the meaning |

- **Result:** rho (complex C-order column), dimension. The size of the kept table, and the table itself, row-major. The class is `double`, or `single` when any input is `single`.
- **Errors:** it fails when `dims` is empty, has a zero, or has a product above 64, `keep` has a different length, `rho` has the wrong size or an entry that is not finite, or `out` is too short. The cause is a bad input, so the identifier is `ricemath:qinfo:invalid_input`. Correct the input that `err.field` names. A step that does not converge gives `ricemath:qinfo:no_value`. See [Errors](#errors) for how to catch them.
- **Method:** It sums over the parts that you drop.

### `partial_transpose`

- **In plain words:** Flips one part of a two-part state and keeps the other. You need it as the first step of a test for entanglement.

- **Call:** `r = q.partial_transpose(da, db, which, rho)`. To get an error value instead of a thrown error: `[r, err] = q.partial_transpose(da, db, which, rho)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `da` | double, whole number | none | the sizes of part A and part B, at least 1, with `da*db` at most 64. | as in the meaning |
  | `db` | double, whole number | none | the sizes of part A and part B, at least 1, with `da*db` at most 64. | as in the meaning |
  | `which` | double, 0 or 1 | none | the part to flip (A or B). | as in the meaning |
  | `rho` | complex or real, d-by-d array (or a vector of d*d entries) | none | the joint table, `(da*db)` squared finite complex numbers. | as in the meaning |

- **Result:** r (complex C-order column). The flipped table, row-major. The class is `double`, or `single` when any input is `single`.
- **Errors:** it fails when `da` or `db` is outside its range, `rho` has the wrong size or an entry that is not finite, or `out` is too short. The cause is a bad input, so the identifier is `ricemath:qinfo:invalid_input`. Correct the input that `err.field` names. A step that does not converge gives `ricemath:qinfo:no_value`. See [Errors](#errors) for how to catch them.
- **Method:** It swaps the row and column positions inside the chosen part.

### `pauli_channel_kraus`

- **In plain words:** Gives you the Kraus operators of noise that flips a qubit by X, Y or Z with chances that you choose. You need it when the three chances differ. This function is in the module `channel`.

- **Call:** `[ops, count] = q.pauli_channel_kraus(px, py, pz)`. To get an error value instead of a thrown error: `[ops, count, err] = q.pauli_channel_kraus(px, py, pz)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `px` | real scalar | none | see the plain words above | as in the meaning |
  | `py` | real scalar | none | the chances of X, Y and Z errors, without units, each from 0 to 1. | Their sum must not be more than 1. |
  | `pz` | real scalar | none | the chances of X, Y and Z errors, without units, each from 0 to 1. | Their sum must not be more than 1. |

- **Result:** ops (complex C-order column), count. The number of operators (4). They are, each as 4 numbers. The class is `double`, or `single` when any input is `single`.
- **Errors:** it fails when a chance is not finite or is outside 0 to 1, the sum is more than 1, or `out` has fewer than 16 entries. The cause is a bad input, so the identifier is `ricemath:qinfo:invalid_input`. Correct the input that `err.field` names. A step that does not converge gives `ricemath:qinfo:no_value`. See [Errors](#errors) for how to catch them.
- **Method:** It scales the identity and the three Pauli matrices by the square roots of the chances.

### `pauli_expectation`

- **In plain words:** Tells you the average result of a Pauli measurement on a state. You need it when you measure X, Y or Z on each qubit and want the mean value.

- **Call:** `r = q.pauli_expectation(paulis, rho)`. To get an error value instead of a thrown error: `[r, err] = q.pauli_expectation(paulis, rho)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `paulis` | double vector, whole numbers | none | a list of 1 to 6 Pauli letters (I, X, Y or Z), one for each qubit. | The first letter acts on the first qubit. |
  | `rho` | complex or real, d-by-d array (or a vector of d*d entries) | none | the density matrix, with 2 to the power of the list length on each side, row-major, finite and Hermitian, without units. | as in the meaning |

- **Result:** r (real scalar). One real number, without units. For a normal state it is between -1 and 1. The class is `double`, or `single` when any input is `single`.
- **Errors:** it fails when the list of Pauli letters is empty or longer than 6, or `rho` has the wrong size, has an entry that is not finite, or is not Hermitian. The cause is a bad input, so the identifier is `ricemath:qinfo:invalid_input`. Correct the input that `err.field` names. A step that does not converge gives `ricemath:qinfo:no_value`. See [Errors](#errors) for how to catch them.
- **Method:** It sums the matching entries of `rho` with their signs, and it never builds the big Pauli table.

### `permute_subsystems`

- **In plain words:** Changes the order of the parts of a system. You need it when a function expects the parts in another order. This function is in the module `composite`.

- **Call:** `r = q.permute_subsystems(dims, perm, rho)`. To get an error value instead of a thrown error: `[r, err] = q.permute_subsystems(dims, perm, rho)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `dims` | double vector, whole numbers | none | the size of each part, each at least 1, with a product of at most 64. | as in the meaning |
  | `perm` | double vector, whole numbers | none | the new order. | Output part `s` is input part `perm[s]`. |
  | `rho` | complex or real, d-by-d array (or a vector of d*d entries) | none | the table, finite. | as in the meaning |

- **Result:** r (complex C-order column). The reordered table, row-major. The class is `double`, or `single` when any input is `single`.
- **Errors:** it fails when `dims` is empty, has a zero, or has a product above 64, `perm` is not a re-ordering of the numbers 0 up to the number of parts, `rho` has the wrong size or an entry that is not finite, or `out` is too short. The cause is a bad input, so the identifier is `ricemath:qinfo:invalid_input`. Correct the input that `err.field` names. A step that does not converge gives `ricemath:qinfo:no_value`. See [Errors](#errors) for how to catch them.
- **Method:** It moves each entry to the place that the new order gives.

### `process_fidelity`

- **In plain words:** Tells you how close a noisy channel is to the gate that you wanted. You need it to score a gate on real hardware. This function is in the module `channel`.

- **Call:** `r = q.process_fidelity(d, kraus, target)`. To get an error value instead of a thrown error: `[r, err] = q.process_fidelity(d, kraus, target)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | double, whole number | none | the dimension, from 1 to 64. | as in the meaning |
  | `kraus` | complex or real array: the operator blocks joined | none | the operators of the channel, `d` times `d` blocks, finite. | as in the meaning |
  | `target` | complex or real, d-by-d array (or a vector of d*d entries) | none | the table of the wanted gate, `d*d` finite complex numbers. | as in the meaning |

- **Result:** r (real scalar). One real number, without units. 1 means the channel is the gate. The class is `double`, or `single` when any input is `single`.
- **Errors:** it fails when `d` is outside 1 to 64, `kraus` is empty, incomplete or not finite, or `target` has the wrong size or an entry that is not finite. The cause is a bad input, so the identifier is `ricemath:qinfo:invalid_input`. Correct the input that `err.field` names. A step that does not converge gives `ricemath:qinfo:no_value`. See [Errors](#errors) for how to catch them.
- **Method:** It sums the squared sizes of the traces of the target times each operator, and divides by `d` squared.

### `psd_sqrt`

- **In plain words:** Gives you the square root of a table that has no negative eigenvalue. You need it for formulas that use the square root of a state.

- **Call:** `r = q.psd_sqrt(a)`. To get an error value instead of a thrown error: `[r, err] = q.psd_sqrt(a)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | complex or real, d-by-d array (or a vector of d*d entries) | none | the Hermitian table, `d*d` finite complex numbers, positive semidefinite. | as in the meaning |

- **Result:** r (complex C-order column). The square root table, row-major. Multiplied by itself, it gives `a`. The class is `double`, or `single` when any input is `single`.
- **Errors:** it fails when `d` is outside 1 to 64, `a` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `out` or `work` is too short, or the steps do not converge. The cause is a bad input, so the identifier is `ricemath:qinfo:invalid_input`. Correct the input that `err.field` names. A step that does not converge gives `ricemath:qinfo:no_value`. See [Errors](#errors) for how to catch them.
- **Method:** It finds the eigenvalues and eigenvectors, and rebuilds the table with the square roots of the eigenvalues.

### `ptm_from_kraus`

- **In plain words:** Turns the Kraus operators of a channel on qubits into a table of real numbers, the Pauli transfer matrix. You need it to see what a channel does to X, Y and Z.

- **Call:** `r = q.ptm_from_kraus(n_qubits, kraus)`. To get an error value instead of a thrown error: `[r, err] = q.ptm_from_kraus(n_qubits, kraus)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n_qubits` | double, whole number | none | the number of qubits, from 1 to 3. | as in the meaning |
  | `kraus` | complex or real array: the operator blocks joined | none | the operators, each `2^n` by `2^n` finite complex numbers. | as in the meaning |

- **Result:** r (real C-order column). The real table, row-major. The class is `double`, or `single` when any input is `single`.
- **Errors:** it fails when `n_qubits` is outside 1 to 3, `kraus` is empty, incomplete or not finite, or `out` or `work` is too short. The cause is a bad input, so the identifier is `ricemath:qinfo:invalid_input`. Correct the input that `err.field` names. A step that does not converge gives `ricemath:qinfo:no_value`. See [Errors](#errors) for how to catch them.
- **Method:** It applies the channel to each Pauli string and reads off the part of each Pauli string in the result.

### `purity`

- **In plain words:** Tells you how pure a state is. 1 means that you know the state exactly. You need it as a quick check of how much noise a state has.

- **Call:** `r = q.purity(rho)`. To get an error value instead of a thrown error: `[r, err] = q.purity(rho)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | complex or real, d-by-d array (or a vector of d*d entries) | none | the density matrix, `d*d` finite complex numbers, Hermitian, without units. | as in the meaning |

- **Result:** r (real scalar). One real number. For a normal state it is from 1 divided by `d` up to 1. The class is `double`, or `single` when any input is `single`.
- **Errors:** it fails when `d` is outside 1 to 64, or `rho` has the wrong size, has an entry that is not finite, or is not Hermitian. The cause is a bad input, so the identifier is `ricemath:qinfo:invalid_input`. Correct the input that `err.field` names. A step that does not converge gives `ricemath:qinfo:no_value`. See [Errors](#errors) for how to catch them.
- **Method:** It takes the trace of `rho` times `rho`.

### `qubit_channel_kraus`

- **In plain words:** Gives you the Kraus operators of a common kind of noise on one qubit. You need them when you want to apply that noise to a state.

- **Call:** `[ops, count] = q.qubit_channel_kraus(channel, p)`. To get an error value instead of a thrown error: `[ops, count, err] = q.qubit_channel_kraus(channel, p)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `channel` | double, whole number 0 to 5 | none | the kind of noise (bit flip, phase flip, bit and phase flip, depolarizing, amplitude damping or phase damping). | as in the meaning |
  | `p` | real scalar | none | the strength of the noise, without units, from 0 to 1. | as in the meaning |

- **Result:** ops (complex C-order column), count. The number of operators (2 to 4). The operators are, each as 4 numbers, row-major. The class is `double`, or `single` when any input is `single`.
- **Errors:** it fails when `p` is not finite or is outside 0 to 1, or `out` has fewer than 16 entries. The cause is a bad input, so the identifier is `ricemath:qinfo:invalid_input`. Correct the input that `err.field` names. A step that does not converge gives `ricemath:qinfo:no_value`. See [Errors](#errors) for how to catch them.
- **Method:** It writes the standard operators of the chosen noise, scaled by the square roots of `p` and 1 - `p`.

### `realign`

- **In plain words:** Rearranges the entries of a two-part state into a new table. You need it as the first step of the realignment test for entanglement. This function is in the module `ppt`.

- **Call:** `r = q.realign(da, db, rho)`. To get an error value instead of a thrown error: `[r, err] = q.realign(da, db, rho)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `da` | double, whole number | none | the sizes of the two parts, at least 1, with `da*db` at most 64 and `da*da` at most 64. | as in the meaning |
  | `db` | double, whole number | none | the sizes of the two parts, at least 1, with `da*db` at most 64 and `da*da` at most 64. | as in the meaning |
  | `rho` | complex or real, d-by-d array (or a vector of d*d entries) | none | the joint table, finite and Hermitian. | as in the meaning |

- **Result:** r (complex C-order column). The new table, row-major. The class is `double`, or `single` when any input is `single`.
- **Errors:** it fails when a size is not valid, `rho` has the wrong size, has an entry that is not finite, or is not Hermitian, or `out` is too short. The cause is a bad input, so the identifier is `ricemath:qinfo:invalid_input`. Correct the input that `err.field` names. A step that does not converge gives `ricemath:qinfo:no_value`. See [Errors](#errors) for how to catch them.
- **Method:** It moves each entry to a new row and column by a fixed rule.

### `relative_entropy`

- **In plain words:** Tells you how bad it is to take one state for another. You need it to compare a real state with a model of it. The order of the two states matters.

- **Call:** `r = q.relative_entropy(rho, sigma)`. To get an error value instead of a thrown error: `[r, err] = q.relative_entropy(rho, sigma)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | complex or real, d-by-d array (or a vector of d*d entries) | none | two density matrices, `d*d` finite complex numbers each, Hermitian, without units. | as in the meaning |
  | `sigma` | complex or real, d-by-d array (or a vector of d*d entries) | none | two density matrices, `d*d` finite complex numbers each, Hermitian, without units. | as in the meaning |

- **Result:** r (real scalar). One real number, 0 or more, in bits. It can be infinite when `rho` has weight where `sigma` has none. The class is `double`, or `single` when any input is `single`.
- **Errors:** it fails when `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the steps do not converge. The cause is a bad input, so the identifier is `ricemath:qinfo:invalid_input`. Correct the input that `err.field` names. A step that does not converge gives `ricemath:qinfo:no_value`. See [Errors](#errors) for how to catch them.
- **Method:** It finds the eigenvalues and eigenvectors of both tables and sums `rho` times the difference of the logarithms.

### `renyi_entropy`

- **In plain words:** Tells you how mixed a state is, with a setting that you choose. A high setting looks at the biggest eigenvalues. A low setting looks at all of them. You need it when one number is not enough.

- **Call:** `r = q.renyi_entropy(rho, alpha)`. To get an error value instead of a thrown error: `[r, err] = q.renyi_entropy(rho, alpha)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | complex or real, d-by-d array (or a vector of d*d entries) | none | the density matrix, `d*d` finite complex numbers, Hermitian. | as in the meaning |
  | `alpha` | real scalar or array | none | the setting, finite and more than 0, without units. | as in the meaning |

- **Result:** r (real scalar). One real number, 0 or more, in bits. For `alpha` = 1 it is the von Neumann entropy. The class is `double`, or `single` when any input is `single`.
- **Errors:** it fails when `d` is outside 1 to 64, `alpha` is not finite or is 0 or less, `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the steps do not converge. The cause is a bad input, so the identifier is `ricemath:qinfo:invalid_input`. Correct the input that `err.field` names. A step that does not converge gives `ricemath:qinfo:no_value`. See [Errors](#errors) for how to catch them.
- **Method:** It takes the base-2 logarithm of the sum of the eigenvalues to the power `alpha`, and divides by 1 - `alpha`.

### `shannon_entropy`

- **In plain words:** Tells you how uncertain a set of chances is. You need it for ordinary chances, for example the results of a measurement.

- **Call:** `r = q.shannon_entropy(p)`. To get an error value instead of a thrown error: `[r, err] = q.shannon_entropy(p)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | real vector | none | a list of chances, finite, not negative, without units. | The list must not be empty. They should add up to 1, but the function does not check this. |

- **Result:** r (real scalar). One real number, 0 or more, in bits. The class is `double`, or `single` when any input is `single`.
- **Errors:** it fails when `p` is empty, has an entry that is not finite, or has a negative entry. The cause is a bad input, so the identifier is `ricemath:qinfo:invalid_input`. Correct the input that `err.field` names. A step that does not converge gives `ricemath:qinfo:no_value`. See [Errors](#errors) for how to catch them.
- **Method:** It sums minus each chance times the base-2 logarithm of the chance, and skips the zeros.

### `stinespring_from_kraus`

- **In plain words:** Packs the Kraus operators of a channel into one tall table. The tall table shows the channel as a rotation of a larger system. This function is in the module `represent`.

- **Call:** `[ops, count] = q.stinespring_from_kraus(d, kraus)`. To get an error value instead of a thrown error: `[ops, count, err] = q.stinespring_from_kraus(d, kraus)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | double, whole number | none | the dimension. | as in the meaning |
  | `kraus` | complex or real array: the operator blocks joined | none | the operators, each `d*d` finite complex numbers. | as in the meaning |

- **Result:** ops (complex C-order column), count. The number of operators, and the tall table. The class is `double`, or `single` when any input is `single`.
- **Errors:** it fails when `d` is not valid, `kraus` is empty, incomplete or not finite, or `out` is too short. The cause is a bad input, so the identifier is `ricemath:qinfo:invalid_input`. Correct the input that `err.field` names. A step that does not converge gives `ricemath:qinfo:no_value`. See [Errors](#errors) for how to catch them.
- **Method:** It places the operators one above the other in a fixed order.

### `superoperator_from_choi`

- **In plain words:** Changes the Choi matrix of a channel into its superoperator. You need it to move between the two forms. This function is in the module `represent`.

- **Call:** `r = q.superoperator_from_choi(d, choi)`. To get an error value instead of a thrown error: `[r, err] = q.superoperator_from_choi(d, choi)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | double, whole number | none | the dimension, from 1 to 8. | as in the meaning |
  | `choi` | complex or real, d-by-d array (or a vector of d*d entries) | none | `d` to the fourth power finite complex numbers. | as in the meaning |

- **Result:** r (complex C-order column). The superoperator. The class is `double`, or `single` when any input is `single`.
- **Errors:** it fails when `d` is not valid, `choi` has the wrong size or an entry that is not finite, or `out` is too short. The cause is a bad input, so the identifier is `ricemath:qinfo:invalid_input`. Correct the input that `err.field` names. A step that does not converge gives `ricemath:qinfo:no_value`. See [Errors](#errors) for how to catch them.
- **Method:** It copies each entry to a new place by a fixed rule.

### `superoperator_from_kraus`

- **In plain words:** Turns the Kraus operators of a channel into a table that you can multiply by a state. You need it when you want to apply a channel as one multiplication.

- **Call:** `r = q.superoperator_from_kraus(d, kraus)`. To get an error value instead of a thrown error: `[r, err] = q.superoperator_from_kraus(d, kraus)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | double, whole number | none | the dimension, from 1 to 8 (`d*d` at most 64). | as in the meaning |
  | `kraus` | complex or real array: the operator blocks joined | none | the operators, each `d*d` finite complex numbers, row-major. | as in the meaning |

- **Result:** r (complex C-order column). The table, row-major. It works on a state that is stored column by column. The class is `double`, or `single` when any input is `single`.
- **Errors:** it fails when `d` is less than 1 or `d*d` is more than 64, `kraus` is empty, incomplete or not finite, or `out` is too short. The cause is a bad input, so the identifier is `ricemath:qinfo:invalid_input`. Correct the input that `err.field` names. A step that does not converge gives `ricemath:qinfo:no_value`. See [Errors](#errors) for how to catch them.
- **Method:** It sums, for each operator, the product of the conjugate of the operator and the operator.

### `trace_distance`

- **In plain words:** Tells you how well an observer can tell two states apart. You need it when you want the best chance to see a difference.

- **Call:** `r = q.trace_distance(rho, sigma)`. To get an error value instead of a thrown error: `[r, err] = q.trace_distance(rho, sigma)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | complex or real, d-by-d array (or a vector of d*d entries) | none | two Hermitian tables, `d*d` finite complex numbers each, without units. | as in the meaning |
  | `sigma` | complex or real, d-by-d array (or a vector of d*d entries) | none | two Hermitian tables, `d*d` finite complex numbers each, without units. | as in the meaning |

- **Result:** r (real scalar). One real number from 0 to 1 for states. 0 means that the states are equal. The class is `double`, or `single` when any input is `single`.
- **Errors:** it fails when `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, or is not Hermitian, `work` is too short, or the eigenvalue steps do not converge. The cause is a bad input, so the identifier is `ricemath:qinfo:invalid_input`. Correct the input that `err.field` names. A step that does not converge gives `ricemath:qinfo:no_value`. See [Errors](#errors) for how to catch them.
- **Method:** It takes half of the sum of the sizes of the eigenvalues of the difference.

### `trace_preserving_defect`

- **In plain words:** Tells you how far a channel is from keeping the total chance equal to 1. 0 means that the channel is exact. This function is in the module `represent`.

- **Call:** `r = q.trace_preserving_defect(d, choi)`. To get an error value instead of a thrown error: `[r, err] = q.trace_preserving_defect(d, choi)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | double, whole number | none | the dimension, from 1 to 8. | as in the meaning |
  | `choi` | complex or real, d-by-d array (or a vector of d*d entries) | none | the Choi matrix, `d` to the fourth power finite complex numbers. | as in the meaning |

- **Result:** r (real scalar). One real number, 0 or more, without units. The class is `double`, or `single` when any input is `single`.
- **Errors:** it fails when `d` is not valid, or `choi` has the wrong size or an entry that is not finite. The cause is a bad input, so the identifier is `ricemath:qinfo:invalid_input`. Correct the input that `err.field` names. A step that does not converge gives `ricemath:qinfo:no_value`. See [Errors](#errors) for how to catch them.
- **Method:** It takes the output partial trace of the Choi matrix, subtracts the identity and reports the largest entry size.

### `unital_defect`

- **In plain words:** Tells you how far a channel is from keeping the fully mixed state unchanged. 0 means that it does. This function is in the module `represent`.

- **Call:** `r = q.unital_defect(d, choi)`. To get an error value instead of a thrown error: `[r, err] = q.unital_defect(d, choi)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | double, whole number | none | the dimension, from 1 to 8. | as in the meaning |
  | `choi` | complex or real, d-by-d array (or a vector of d*d entries) | none | the Choi matrix, `d` to the fourth power finite complex numbers. | as in the meaning |

- **Result:** r (real scalar). One real number, 0 or more, without units. The class is `double`, or `single` when any input is `single`.
- **Errors:** it fails when `d` is not valid, or `choi` has the wrong size or an entry that is not finite. The cause is a bad input, so the identifier is `ricemath:qinfo:invalid_input`. Correct the input that `err.field` names. A step that does not converge gives `ricemath:qinfo:no_value`. See [Errors](#errors) for how to catch them.
- **Method:** It takes the input partial trace of the Choi matrix, subtracts the identity and reports the largest entry size.

### `von_neumann_entropy`

- **In plain words:** Tells you how mixed a quantum state is. 0 means that you know the state exactly. You need it to measure how much information a state lacks.

- **Call:** `r = q.von_neumann_entropy(rho)`. To get an error value instead of a thrown error: `[r, err] = q.von_neumann_entropy(rho)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | complex or real, d-by-d array (or a vector of d*d entries) | none | the density matrix, `d*d` finite complex numbers, Hermitian, without units. | as in the meaning |

- **Result:** r (real scalar). One real number, 0 or more, in bits. The class is `double`, or `single` when any input is `single`.
- **Errors:** it fails when `d` is outside 1 to 64, `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the steps do not converge. The cause is a bad input, so the identifier is `ricemath:qinfo:invalid_input`. Correct the input that `err.field` names. A step that does not converge gives `ricemath:qinfo:no_value`. See [Errors](#errors) for how to catch them.
- **Method:** It finds the eigenvalues and takes their Shannon entropy.

## Errors

A failed call does one of two things.

- **Without an `err` output:** the call throws an error. The identifier is `ricemath:qinfo:` and a kind: `invalid_input`, `no_value`, `null_pointer`, `panic` or `unknown_error`. The argument and storage checks of the gateway always throw `ricemath:qinfo:invalid_input`.
- **With an `err` output:** the call returns empty values and a struct. Write `[r, err] = ...`, or `[r, count, err] = ...` for two values, or `[values, vectors, err] = ...` for the eigen function. On success `err` is empty.

The `err` struct has these fields:

| Field | Meaning |
|---|---|
| `status` | the status code. A positioned status is `kind + 256*(position+1)`, and the position counts every C argument. Without a position it is the kind. |
| `code` | the same number as `status` |
| `kind_name` | the kind as text, for example `invalid_input` |
| `field` | the name of the input at fault |
| `reason` | the reason as text |
| `set` | zero |
| `message` | the library message |

To catch a thrown error, use `try` and `catch`, as in the second program of [Quick start](#quick-start).

## Number types

- **Precision:** if all numeric inputs are `double`, the call uses double precision. If any numeric input is `single`, even a size input, the call uses single precision. Results keep that precision. Counts and `error_kind` are always `double`. `version` is text.
- **Arrays:** inputs are dense `double` or `single` arrays, real or complex. A matrix can be a square array, or a vector with the entries in row-major order.
- **Results:** a matrix result is a column in C order (row-major). To get a square matrix, use `reshape(result, d, d).'`. Kraus operators are joined as row-major blocks, one after the other. Real slices are vectors.
- **Limits:** a dimension is at most 64. A Choi conversion needs `d*d` at most 64. The library does not normalise the input.
- **Flags:** `keep` and `which`: 0 is system A and 1 is system B. In the multi-part trace, `keep` has 1 to keep a part and 0 to trace it out. Permutations start at zero. `paulis`: 0 is I, 1 is X, 2 is Y, 3 is Z, and the first qubit is the most significant. `channel` codes 0 to 5: bit flip, phase flip, bit-phase flip, depolarizing, amplitude damping, phase damping.
- **Random numbers:** `normals` holds standard normal samples that you give, two for each complex entry. The library has no random generator.
- **Arrays of settings:** the Rényi `alpha` can be an array. The result keeps its shape and uses the same `rho`.

## MATLAB and Octave differences

- Octave builds a package with `pkg`. MATLAB uses the `mex` command and `addpath`.
- The gate runs Octave only. No MATLAB licence is available, so the MATLAB steps are not run in the gate.
- MATLAB needs the `-R2017b` complex API for the MEX file.

## Accuracy

The MATLAB and Octave results were compared bit by bit with the Rust results. The comparison has 1010 rows for the 31 original computations, in both precisions. It covers the sign of zero, the codes and the error fields. The largest difference is zero bits. The Rust results were compared with high-precision calculations of a different kind. The functions that came after the first 31 are checked for shape, error and result class.

## Release notes

Nothing of the MATLAB and Octave files is in a registry release. The newest changes are first.

### Unreleased

- MATLAB and Octave files in this repository: the package `ricemath.qinfo`, a MEX gateway, an Octave package builder, and all functions above. Build them from a checkout.

For the full list, read [CHANGELOG.md](https://github.com/ricemath/ricemath-qinfo/blob/main/CHANGELOG.md).

## Help

To ask a question or report a fault, open an issue on the [issues page](https://github.com/ricemath/ricemath-qinfo/issues).


## Technical notes

These notes are for people who maintain the binding.

### Package builder

`build_pkg(out_dir, mex_file)` rejects checkout output and checks the Cargo version. It stages `matlab/src` as `gateway/`, its `.m` helper, generated namespace and MEX under `inst/`, `DESCRIPTION`, both licences, MIT `COPYING`, and an `INDEX` from `gen_mex.py --list` plus `version`. It returns `out_dir/ricemath-qinfo-0.1.0.tar.gz` and removes staging. Building needs Python 3; installed packages need neither Python nor Rust. The example uses the normal local package prefix.

### Bits

`test_replay.m` compares result bits (including signed zero), codes and error fields in both precisions against the Rust fixture-results stream: 1010 rows for the original 31 computations. The producer lacks 23 additional computations and `error_kind`; replay freezes those gaps, while `test_shapes.m` covers all functions in both precisions, shapes and malformed inputs. Fixtures come only from the oracle. These are measured wrapper checks; core oracle/property tests validate mathematics through `libm`.

### Lint and tests

Run `tools/gate.sh`: generated check (`python3 -I tools/matlab/gen_mex.py --check`), miss_hit `mh_style`, `mh_lint`, `mh_metric --ci` (using `--ci` where supported), gateway C warnings/GCC analysis, clang-tidy/cppcheck when installed, MEX build and every `test_*.m` via `matlab/tests/run_tests.m`. Exceptions: `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`, on the smallest item. Never hand-edit generated files. `test_docs.m` checks script equality, all export names and output, reporting the mismatching line; its mutation test proves detection. `test_pkg.m` builds, installs, loads and computes in a child Octave with temporary prefix/list files, then unloads/uninstalls and removes folders with `onCleanup`. The Octave tests must finish under one minute. To run them after building the MEX:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-qinfo-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_QINFO_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-qinfo/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-qinfo/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
