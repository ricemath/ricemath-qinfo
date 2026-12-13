# ricemath.qinfo, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-qinfo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-qinfo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-qinfo/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-qinfo/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#vb)

ricemath-qinfo is a library of ready-made calculations about quantum information. Quantum information is the science of storing and moving data in very small physical systems, such as a single atom or a particle of light. A person who builds or tests such a system needs numbers that say what state it is in, how much noise hurts it, and how strongly its parts are linked. This library gives those numbers. Students, researchers and engineers use it, and so do programmers who write tools for them. For example, you can give the library the description of two atoms and ask how strongly they are linked. The library gives you one number between 0 and 1. The library does not make random numbers and does not use a network. You give it plain lists of numbers, and it gives you plain numbers back.

## Install

This library is in this repository only. It is in no package registry. You build it from a checkout.

- Supported: Octave 8.0.0 or newer (tested in the gate), on Linux. MATLAB with the separate complex API on Linux (build by hand; the gate does not run MATLAB). For another platform or Octave version, build again.
- Import line in Octave: `pkg('load', 'ricemath-qinfo');` after the package install below. In MATLAB: `addpath('matlab/src', 'matlab/generated', 'target/matlab');`.
- Calls use the package name `ricemath.qinfo`.

### Build with Octave

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-qinfo-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_qinfo_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_qinfo_mex.mex
```

In Octave, add the adapters and gateway; build and install outside the checkout:

```matlab
root = pwd;
addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/pkg');
eval(fileread('matlab/examples/example.m'));
archive = build_pkg(tempname(), fullfile(root, 'target/matlab/ricemath_qinfo_mex.mex'));
pkg('install', '-local', archive);
rmpath('matlab/src', 'matlab/generated', 'target/matlab');
clear ricemath_qinfo_mex;
pkg('load', 'ricemath-qinfo');
ricemath.qinfo.purity(eye(2) / 2)
```

`build_pkg(out_dir, mex_file)` rejects checkout output and checks the Cargo version. It stages `matlab/src` as `gateway/`, its `.m` helper, generated namespace and MEX under `inst/`, `DESCRIPTION`, both licences, MIT `COPYING`, and an `INDEX` from `gen_mex.py --list` plus `version`. It returns `out_dir/ricemath-qinfo-0.1.0.tar.gz` and removes staging. Building needs Python 3; installed packages need neither Python nor Rust. The example uses the normal local package prefix.

### Build with MATLAB

Build the static library as above, then use the separate complex API on Linux:

```matlab
mex('-R2017b', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_qinfo_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', '-output', 'ricemath_qinfo_mex');
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

Adjust library names and system libraries for other platforms. MATLAB is not run by the gate: no licence is available. D54 makes `checkcode` an owner step, including wrappers, helper and example. Run the package builder in Octave.

### What differs between MATLAB and Octave

- Octave: install with `pkg('install', '-local', archive)` and load with `pkg('load', 'ricemath-qinfo')`. The gate tests this path.
- MATLAB: build the MEX file with `mex` and use `addpath`. The gate does not run MATLAB, because no licence is available. Run `checkcode` yourself.
- Both: the calls, the results and the errors are the same.

## Quick start

A program that gets a result:

```matlab
r = ricemath.qinfo.purity(eye(2) / 2);
fprintf('purity: %.12g\n', r);
```

```text
purity: 0.5
```

A program that shows an error. Use `try` and `catch`, or ask for the error as a second result:

```matlab
try
    ricemath.qinfo.purity(NaN(2));
catch err
    fprintf('%s\n', err.identifier);
end
```

```text
ricemath:qinfo:invalid_input
```

A longer program, [example.m](https://github.com/ricemath/ricemath-qinfo/blob/main/matlab/examples/example.m). It uses five modules, single precision and an error that does not throw. Its `fprintf` text uses `%.12g`.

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

## Functions

Each name links to its section. `q.` means `ricemath.qinfo.`. Words such as qubit, density matrix and Kraus operators are in the plain-word text of each function.

| Function | C export | Call |
|---|---|---|
| [`bloch_vector`](#bloch_vector) | `rm_qinfo_bloch_vector` | `q.bloch_vector(rho)` |
| [`density_from_bloch`](#density_from_bloch) | `rm_qinfo_density_from_bloch` | `q.density_from_bloch(r)` |
| [`pauli_expectation`](#pauli_expectation) | `rm_qinfo_pauli_expectation` | `q.pauli_expectation(paulis, rho)` |
| [`gell_mann_vector`](#gell_mann_vector) | `rm_qinfo_gell_mann_vector` | `q.gell_mann_vector(d, rho)` |
| [`density_from_gell_mann`](#density_from_gell_mann) | `rm_qinfo_density_from_gell_mann` | `q.density_from_gell_mann(d, r)` |
| [`qubit_channel_kraus`](#qubit_channel_kraus) | `rm_qinfo_qubit_channel_kraus` | `q.qubit_channel_kraus(channel, p)` |
| [`pauli_channel_kraus`](#pauli_channel_kraus) | `rm_qinfo_pauli_channel_kraus` | `q.pauli_channel_kraus(px, py, pz)` |
| [`generalized_amplitude_damping_kraus`](#generalized_amplitude_damping_kraus) | `rm_qinfo_generalized_amplitude_damping_kraus` | `q.generalized_amplitude_damping_kraus(gamma, p)` |
| [`apply_kraus`](#apply_kraus) | `rm_qinfo_apply_kraus` | `q.apply_kraus(d, kraus, rho)` |
| [`depolarize`](#depolarize) | `rm_qinfo_depolarize` | `q.depolarize(d, p, rho)` |
| [`process_fidelity`](#process_fidelity) | `rm_qinfo_process_fidelity` | `q.process_fidelity(d, kraus, target)` |
| [`average_gate_fidelity`](#average_gate_fidelity) | `rm_qinfo_average_gate_fidelity` | `q.average_gate_fidelity(d, kraus, target)` |
| [`kron`](#kron) | `rm_qinfo_kron` | `q.kron(da, a, db, b)` |
| [`partial_trace`](#partial_trace) | `rm_qinfo_partial_trace` | `q.partial_trace(da, db, keep, rho)` |
| [`partial_trace_multi`](#partial_trace_multi) | `rm_qinfo_partial_trace_multi` | `q.partial_trace_multi(dims, keep, rho)` |
| [`permute_subsystems`](#permute_subsystems) | `rm_qinfo_permute_subsystems` | `q.permute_subsystems(dims, perm, rho)` |
| [`concurrence`](#concurrence) | `rm_qinfo_concurrence` | `q.concurrence(rho)` |
| [`entanglement_of_formation`](#entanglement_of_formation) | `rm_qinfo_entanglement_of_formation` | `q.entanglement_of_formation(rho)` |
| [`concurrence_pure`](#concurrence_pure) | `rm_qinfo_concurrence_pure` | `q.concurrence_pure(psi)` |
| [`i_concurrence`](#i_concurrence) | `rm_qinfo_i_concurrence` | `q.i_concurrence(da, db, psi)` |
| [`partial_transpose`](#partial_transpose) | `rm_qinfo_partial_transpose` | `q.partial_transpose(da, db, which, rho)` |
| [`negativity`](#negativity) | `rm_qinfo_negativity` | `q.negativity(da, db, rho)` |
| [`log_negativity`](#log_negativity) | `rm_qinfo_log_negativity` | `q.log_negativity(da, db, rho)` |
| [`realign`](#realign) | `rm_qinfo_realign` | `q.realign(da, db, rho)` |
| [`ccnr_norm`](#ccnr_norm) | `rm_qinfo_ccnr_norm` | `q.ccnr_norm(da, db, rho)` |
| [`fidelity`](#fidelity) | `rm_qinfo_fidelity` | `q.fidelity(rho, sigma)` |
| [`trace_distance`](#trace_distance) | `rm_qinfo_trace_distance` | `q.trace_distance(rho, sigma)` |
| [`bures_distance`](#bures_distance) | `rm_qinfo_bures_distance` | `q.bures_distance(rho, sigma)` |
| [`hilbert_schmidt_distance`](#hilbert_schmidt_distance) | `rm_qinfo_hilbert_schmidt_distance` | `q.hilbert_schmidt_distance(rho, sigma)` |
| [`jensen_shannon_divergence`](#jensen_shannon_divergence) | `rm_qinfo_jensen_shannon_divergence` | `q.jensen_shannon_divergence(d, rho, sigma)` |
| [`hermitian_eigenvalues`](#hermitian_eigenvalues) | `rm_qinfo_hermitian_eigenvalues` | `q.hermitian_eigenvalues(a)` |
| [`hermitian_eigen`](#hermitian_eigen) | `rm_qinfo_hermitian_eigen` | `q.hermitian_eigen(d, a)` |
| [`psd_sqrt`](#psd_sqrt) | `rm_qinfo_psd_sqrt` | `q.psd_sqrt(a)` |
| [`shannon_entropy`](#shannon_entropy) | `rm_qinfo_shannon_entropy` | `q.shannon_entropy(p)` |
| [`von_neumann_entropy`](#von_neumann_entropy) | `rm_qinfo_von_neumann_entropy` | `q.von_neumann_entropy(rho)` |
| [`renyi_entropy`](#renyi_entropy) | `rm_qinfo_renyi_entropy` | `q.renyi_entropy(rho, alpha)` |
| [`relative_entropy`](#relative_entropy) | `rm_qinfo_relative_entropy` | `q.relative_entropy(rho, sigma)` |
| [`conditional_entropy`](#conditional_entropy) | `rm_qinfo_conditional_entropy` | `q.conditional_entropy(da, db, rho)` |
| [`mutual_information`](#mutual_information) | `rm_qinfo_mutual_information` | `q.mutual_information(da, db, rho)` |
| [`haar_state`](#haar_state) | `rm_qinfo_haar_state` | `q.haar_state(d, normals)` |
| [`haar_unitary`](#haar_unitary) | `rm_qinfo_haar_unitary` | `q.haar_unitary(d, normals)` |
| [`choi_from_kraus`](#choi_from_kraus) | `rm_qinfo_choi_from_kraus` | `q.choi_from_kraus(d, kraus)` |
| [`superoperator_from_kraus`](#superoperator_from_kraus) | `rm_qinfo_superoperator_from_kraus` | `q.superoperator_from_kraus(d, kraus)` |
| [`ptm_from_kraus`](#ptm_from_kraus) | `rm_qinfo_ptm_from_kraus` | `q.ptm_from_kraus(n_qubits, kraus)` |
| [`kraus_from_choi`](#kraus_from_choi) | `rm_qinfo_kraus_from_choi` | `q.kraus_from_choi(d, choi)` |
| [`superoperator_from_choi`](#superoperator_from_choi) | `rm_qinfo_superoperator_from_choi` | `q.superoperator_from_choi(d, choi)` |
| [`choi_from_superoperator`](#choi_from_superoperator) | `rm_qinfo_choi_from_superoperator` | `q.choi_from_superoperator(d, superop)` |
| [`trace_preserving_defect`](#trace_preserving_defect) | `rm_qinfo_trace_preserving_defect` | `q.trace_preserving_defect(d, choi)` |
| [`unital_defect`](#unital_defect) | `rm_qinfo_unital_defect` | `q.unital_defect(d, choi)` |
| [`stinespring_from_kraus`](#stinespring_from_kraus) | `rm_qinfo_stinespring_from_kraus` | `q.stinespring_from_kraus(d, kraus)` |
| [`kraus_from_stinespring`](#kraus_from_stinespring) | `rm_qinfo_kraus_from_stinespring` | `q.kraus_from_stinespring(d, n, v)` |
| [`complementary_channel`](#complementary_channel) | `rm_qinfo_complementary_channel` | `q.complementary_channel(d, kraus, rho)` |
| [`density_from_ket`](#density_from_ket) | `rm_qinfo_density_from_ket` | `q.density_from_ket(d, ket)` |
| [`purity`](#purity) | `rm_qinfo_purity` | `q.purity(rho)` |
| `error_kind` | `rm_qinfo_error_kind` | `q.error_kind(code)` |
| `version` | `rm_qinfo_version` | `q.version()` |

`q.error_kind(code)` gives the kind number of a status code (low eight bits). `q.version()` gives the library version as text. Neither has a `single` form.

`rm_qinfo_error_kind_name` gives `err.kind_name` inside the library. It has no public MATLAB call. `ricemath_qinfo_call('functions')` lists the functions for internal use.

### `bloch_vector`

- **In plain words:** Tells you where the state of one qubit sits in the Bloch ball. You need it when you want to see a qubit state as three simple numbers.

- **Call:** `q.bloch_vector(rho)` for the result, or `[r, err] = q.bloch_vector(rho)` to catch the error as a value to catch the error as a value. Package name: `ricemath.qinfo`. C export: `rm_qinfo_bloch_vector`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rho` | square matrix, or C-order column vector; `double` or `single`, real or complex | none | the density matrix of one qubit, 4 complex numbers, row-major (give a square array or its C-order column). | finite; Hermitian |

- **Result:** r (x, y, z column). Unit: none. Three real numbers (x, y, z), without units. For a normal state each one is between -1 and 1. With a `single` input the numeric result is `single`.
- **Errors:** The function gives an error when `rho` does not have 4 entries, an entry is not a finite number, the table is not Hermitian. The identifier is `ricemath:qinfo:invalid_input` (the `err.kind_name` is `invalid_input`). Correct the named input and call again.
- **Example:**

```matlab
r = ricemath.qinfo.bloch_vector([0.5 0.5; 0.5 0.5]);
fprintf('%.12g ', real(r)); fprintf('\n');
```

```text
1 0 0
```

- **Method:** It reads the Pauli X, Y and Z values straight from the entries of the table.

### `density_from_bloch`

- **In plain words:** Builds the density matrix of one qubit from its three Bloch numbers. You need it when you start from a point in the Bloch ball.

- **Call:** `q.density_from_bloch(r)` for the result, or `[r, err] = q.density_from_bloch(r)` to catch the error as a value to catch the error as a value. Package name: `ricemath.qinfo`. C export: `rm_qinfo_density_from_bloch`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | real vector, 3 entries | none | three finite real numbers (x, y, z). | at most 1; finite |

- **Result:** r (complex C-order column vector). Unit: none. The 4 entries of the 2 by 2 density matrix, row-major. With a `single` input the numeric result is `single`.
- **Errors:** The function gives an error when a number of `r` is not finite. The identifier is `ricemath:qinfo:invalid_input` (the `err.kind_name` is `invalid_input`). Correct the named input and call again.
- **Example:**

```matlab
r = ricemath.qinfo.density_from_bloch([0; 0; 1]);
fprintf('%.12g ', real(r)); fprintf('\n');
```

```text
1 0 0 0
```

- **Method:** It adds the identity and x, y and z times the Pauli matrices, and halves the sum.

### `pauli_expectation`

- **In plain words:** Tells you the average result of a Pauli measurement on a state. You need it when you measure X, Y or Z on each qubit and want the mean value.

- **Call:** `q.pauli_expectation(paulis, rho)` for the result, or `[r, err] = q.pauli_expectation(paulis, rho)` to catch the error as a value to catch the error as a value. Package name: `ricemath.qinfo`. C export: `rm_qinfo_pauli_expectation`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `paulis` | real integer vector, entries 0 to 3 (0 = I, 1 = X, 2 = Y, 3 = Z) | none | a list of 1 to 6 Pauli letters (I, X, Y or Z), one for each qubit. | none |
| `rho` | square matrix, or C-order column vector; `double` or `single`, real or complex | none | the density matrix, with 2 to the power of the list length on each side, row-major (give a square array or its C-order column), finite and Hermitian. | finite; Hermitian |

- **Result:** r (real scalar). Unit: none. One real number, without units. For a normal state it is between -1 and 1. With a `single` input the numeric result is `single`.
- **Errors:** The function gives an error when the list of Pauli letters is empty, longer than 6, `rho` has the wrong size, has an entry that is not finite, is not Hermitian. The identifier is `ricemath:qinfo:invalid_input` (the `err.kind_name` is `invalid_input`). Correct the named input and call again.
- **Example:**

```matlab
r = ricemath.qinfo.pauli_expectation(3, diag([1 0]));
fprintf('%.12g ', real(r)); fprintf('\n');
```

```text
1
```

- **Method:** It sums the matching entries of `rho` with their signs, and it never builds the big Pauli table.

### `gell_mann_vector`

- **In plain words:** Tells you the coordinates of a state that has more than two levels. It does for a bigger system what the Bloch vector does for a qubit. This function is in the module `bloch`.

- **Call:** `q.gell_mann_vector(d, rho)` for the result, or `[r, err] = q.gell_mann_vector(d, rho)` to catch the error as a value to catch the error as a value. Package name: `ricemath.qinfo`. C export: `rm_qinfo_gell_mann_vector`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | real integer scalar | none | the dimension, from 2 to 64. | from 2 to 64 |
| `rho` | square matrix, or C-order column vector; `double` or `single`, real or complex | none | the density matrix, `d` times `d` complex numbers, row-major (give a square array or its C-order column), finite and Hermitian. | finite; Hermitian |

- **Result:** r (real column). Unit: none. `d*d-1` real numbers. For `d` = 2 they are the three Bloch numbers. With a `single` input the numeric result is `single`.
- **Errors:** The function gives an error when `d` is outside 2 to 64, `rho` has the wrong size, has an entry that is not finite, is not Hermitian. The identifier is `ricemath:qinfo:invalid_input` (the `err.kind_name` is `invalid_input`). Correct the named input and call again.
- **Example:**

```matlab
r = ricemath.qinfo.gell_mann_vector(3, diag([1 0 0]));
fprintf('%.12g ', real(r)); fprintf('\n');
```

```text
0 0 0 0 0 0 1 0.57735026919
```

- **Method:** It takes the trace of `rho` times each of the Gell-Mann matrices.

### `density_from_gell_mann`

- **In plain words:** Builds a density matrix back from the coordinates of `gell_mann_vector`. You need it to return from the coordinates to the table. This function is in the module `bloch`.

- **Call:** `q.density_from_gell_mann(d, r)` for the result, or `[r, err] = q.density_from_gell_mann(d, r)` to catch the error as a value to catch the error as a value. Package name: `ricemath.qinfo`. C export: `rm_qinfo_density_from_gell_mann`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | real integer scalar | none | the dimension, from 2 to 64. | from 2 to 64 |
| `r` | real vector | none | `d*d-1` finite real numbers. | finite |

- **Result:** r (complex C-order column vector). Unit: none. The density matrix with trace 1, row-major. With a `single` input the numeric result is `single`.
- **Errors:** The function gives an error when `d` is outside 2 to 64, `r` has the wrong length, an entry that is not finite. The identifier is `ricemath:qinfo:invalid_input` (the `err.kind_name` is `invalid_input`). Correct the named input and call again.
- **Example:**

```matlab
r = ricemath.qinfo.density_from_gell_mann(2, [0; 0; 1]);
fprintf('%.12g ', real(r)); fprintf('\n');
```

```text
1 0 0 0
```

- **Method:** It adds the identity divided by `d` and each coordinate times its Gell-Mann matrix, halved.

### `qubit_channel_kraus`

- **In plain words:** Gives you the Kraus operators of a common kind of noise on one qubit. You need them when you want to apply that noise to a state.

- **Call:** `q.qubit_channel_kraus(channel, p)` for the result, or `[r, err] = q.qubit_channel_kraus(channel, p)` to catch the error as a value to catch the error as a value. Package name: `ricemath.qinfo`. C export: `rm_qinfo_qubit_channel_kraus`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `channel` | real integer scalar (0 to 5) | none | the kind of noise (bit flip, phase flip, bit and phase flip, depolarizing, amplitude damping or phase damping). | none |
| `p` | real scalar | none | the strength of the noise, from 0 to 1. | from 0 to 1 |

- **Result:** ops (complex C-order column vector), count. Unit: none. The number of operators (2 to 4). The operators are written, each as 4 numbers, row-major. With a `single` input the numeric result is `single`.
- **Errors:** The function gives an error when `p` is not finite, is outside 0 to 1. The identifier is `ricemath:qinfo:invalid_input` (the `err.kind_name` is `invalid_input`). Correct the named input and call again.
- **Example:**

```matlab
[ops, count] = ricemath.qinfo.qubit_channel_kraus(0, 0.25);
fprintf('%.12g ', real(count)); fprintf('\n');
fprintf('%.12g ', real(ops)); fprintf('\n');
```

```text
2 
0.866025403784 0 0 0.866025403784 0 0.5 0.5 0
```

- **Method:** It writes the standard operators of the chosen noise, scaled by the square roots of `p` and 1 - `p`.

### `pauli_channel_kraus`

- **In plain words:** Gives you the Kraus operators of noise that flips a qubit by X, Y or Z with chances that you choose. You need it when the three chances differ. This function is in the module `channel`.

- **Call:** `q.pauli_channel_kraus(px, py, pz)` for the result, or `[r, err] = q.pauli_channel_kraus(px, py, pz)` to catch the error as a value to catch the error as a value. Package name: `ricemath.qinfo`. C export: `rm_qinfo_pauli_channel_kraus`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `px` | real scalar | none | the chances of X, Y and Z errors, each from 0 to 1. | from 0 to 1; more than 1 |
| `py` | real scalar | none | the chances of X, Y and Z errors, each from 0 to 1. | from 0 to 1; more than 1 |
| `pz` | real scalar | none | the chances of X, Y and Z errors, each from 0 to 1. | from 0 to 1; more than 1 |

- **Result:** ops (complex C-order column vector), count. Unit: none. The number of operators (4). They are written, each as 4 numbers. With a `single` input the numeric result is `single`.
- **Errors:** The function gives an error when a chance is not finite, is outside 0 to 1, the sum is more than 1. The identifier is `ricemath:qinfo:invalid_input` (the `err.kind_name` is `invalid_input`). Correct the named input and call again.
- **Example:**

```matlab
[ops, count] = ricemath.qinfo.pauli_channel_kraus(0.1, 0.2, 0.3);
fprintf('%.12g ', real(count)); fprintf('\n');
```

```text
4
```

- **Method:** It scales the identity and the three Pauli matrices by the square roots of the chances.

### `generalized_amplitude_damping_kraus`

- **In plain words:** Gives you the Kraus operators of a qubit that loses energy to a warm surrounding. You need it to model a qubit that relaxes toward a mixed state. This function is in the module `channel`.

- **Call:** `q.generalized_amplitude_damping_kraus(gamma, p)` for the result, or `[r, err] = q.generalized_amplitude_damping_kraus(gamma, p)` to catch the error as a value to catch the error as a value. Package name: `ricemath.qinfo`. C export: `rm_qinfo_generalized_amplitude_damping_kraus`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | real scalar | none | the damping, from 0 to 1. | from 0 to 1 |
| `p` | real scalar | none | the share of the first level in the final state, from 0 to 1. | from 0 to 1 |

- **Result:** ops (complex C-order column vector), count. Unit: none. The number of operators (4). They are written, each as 4 numbers. With a `single` input the numeric result is `single`.
- **Errors:** The function gives an error when `gamma`, `p` is not finite, is outside 0 to 1. The identifier is `ricemath:qinfo:invalid_input` (the `err.kind_name` is `invalid_input`). Correct the named input and call again.
- **Example:**

```matlab
[ops, count] = ricemath.qinfo.generalized_amplitude_damping_kraus(0.3, 0.5);
fprintf('%.12g ', real(count)); fprintf('\n');
```

```text
4
```

- **Method:** It writes the four standard operators of this noise from `gamma` and `p`.

### `apply_kraus`

- **In plain words:** Applies a channel to a state and gives you the new state. You need it to see what a noise does to a state.

- **Call:** `q.apply_kraus(d, kraus, rho)` for the result, or `[r, err] = q.apply_kraus(d, kraus, rho)` to catch the error as a value to catch the error as a value. Package name: `ricemath.qinfo`. C export: `rm_qinfo_apply_kraus`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | real integer scalar | none | the dimension, from 1 to 64. | from 1 to 64 |
| `kraus` | column vector of the operators, each `d`-by-`d` block in row-major order; `double` or `single`, complex allowed | none | the operators, one after the other, each `d` times `d` complex numbers, row-major (give a square array or its C-order column), finite. | finite |
| `rho` | square matrix, or C-order column vector; `double` or `single`, real or complex | none | the state, `d*d` finite complex numbers. | finite |

- **Result:** r (complex C-order column vector). Unit: none. The new table, row-major. With a `single` input the numeric result is `single`.
- **Errors:** The function gives an error when `d` is outside 1 to 64, `kraus` is empty, is not a whole number of blocks, has an entry that is not finite, `rho` has the wrong size, an entry that is not finite. The identifier is `ricemath:qinfo:invalid_input` (the `err.kind_name` is `invalid_input`). Correct the named input and call again.
- **Example:**

```matlab
[ops, n] = ricemath.qinfo.qubit_channel_kraus(0, 0.25);
r = ricemath.qinfo.apply_kraus(2, ops, diag([1 0]));
fprintf('%.12g ', real(r)); fprintf('\n');
```

```text
0.75 0 0 0.25
```

- **Method:** It sums K times `rho` times the conjugate transpose of K, for each operator K.

### `depolarize`

- **In plain words:** Mixes a state with pure noise. You need it to model white noise on a system of any size.

- **Call:** `q.depolarize(d, p, rho)` for the result, or `[r, err] = q.depolarize(d, p, rho)` to catch the error as a value to catch the error as a value. Package name: `ricemath.qinfo`. C export: `rm_qinfo_depolarize`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | real integer scalar | none | the dimension, from 1 to 64. | from 1 to 64 |
| `p` | real scalar | none | the share of noise, from 0 to 1. | from 0 to 1 |
| `rho` | square matrix, or C-order column vector; `double` or `single`, real or complex | none | the state, `d*d` finite complex numbers. | finite |

- **Result:** r (complex C-order column vector). Unit: none. The new table, row-major. With a `single` input the numeric result is `single`.
- **Errors:** The function gives an error when `d` is outside 1 to 64, `p` is not finite, is outside 0 to 1, `rho` has the wrong size, an entry that is not finite. The identifier is `ricemath:qinfo:invalid_input` (the `err.kind_name` is `invalid_input`). Correct the named input and call again.
- **Example:**

```matlab
r = ricemath.qinfo.depolarize(2, 0.5, diag([1 0]));
fprintf('%.12g ', real(r)); fprintf('\n');
```

```text
0.75 0 0 0.25
```

- **Method:** It computes (1 - `p`) times `rho` plus `p` times the trace of `rho` times the identity divided by `d`.

### `process_fidelity`

- **In plain words:** Tells you how close a noisy channel is to the gate that you wanted. You need it to score a gate on real hardware. This function is in the module `channel`.

- **Call:** `q.process_fidelity(d, kraus, target)` for the result, or `[r, err] = q.process_fidelity(d, kraus, target)` to catch the error as a value to catch the error as a value. Package name: `ricemath.qinfo`. C export: `rm_qinfo_process_fidelity`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | real integer scalar | none | the dimension, from 1 to 64. | from 1 to 64 |
| `kraus` | column vector of the operators, each `d`-by-`d` block in row-major order; `double` or `single`, complex allowed | none | the operators of the channel, `d` times `d` blocks, finite. | finite |
| `target` | square matrix, or C-order column vector; `double` or `single`, real or complex | none | the table of the wanted gate, `d*d` finite complex numbers. | finite |

- **Result:** r (real scalar). Unit: none. One real number, without units. 1 means the channel is the gate. With a `single` input the numeric result is `single`.
- **Errors:** The function gives an error when `d` is outside 1 to 64, `kraus` is empty, incomplete, not finite, `target` has the wrong size, an entry that is not finite. The identifier is `ricemath:qinfo:invalid_input` (the `err.kind_name` is `invalid_input`). Correct the named input and call again.
- **Example:**

```matlab
[ops, n] = ricemath.qinfo.qubit_channel_kraus(0, 0.25);
r = ricemath.qinfo.process_fidelity(2, ops, eye(2));
fprintf('%.12g ', real(r)); fprintf('\n');
```

```text
0.75
```

- **Method:** It sums the squared sizes of the traces of the target times each operator, and divides by `d` squared.

### `average_gate_fidelity`

- **In plain words:** Tells you how well a channel acts on an average input, compared with the gate that you wanted. You need it when you want the usual score for a gate. This function is in the module `channel`.

- **Call:** `q.average_gate_fidelity(d, kraus, target)` for the result, or `[r, err] = q.average_gate_fidelity(d, kraus, target)` to catch the error as a value to catch the error as a value. Package name: `ricemath.qinfo`. C export: `rm_qinfo_average_gate_fidelity`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | real integer scalar | none | the dimension, from 1 to 64. | from 1 to 64 |
| `kraus` | column vector of the operators, each `d`-by-`d` block in row-major order; `double` or `single`, complex allowed | none | the operators of the channel, `d` times `d` blocks, finite. | finite |
| `target` | square matrix, or C-order column vector; `double` or `single`, real or complex | none | the table of the wanted gate, `d*d` finite complex numbers. | finite |

- **Result:** r (real scalar). Unit: none. One real number, without units. 1 means a perfect gate. With a `single` input the numeric result is `single`.
- **Errors:** The function gives an error when the same inputs are wrong as for `process_fidelity`. The identifier is `ricemath:qinfo:invalid_input` (the `err.kind_name` is `invalid_input`). Correct the named input and call again.
- **Example:**

```matlab
[ops, n] = ricemath.qinfo.qubit_channel_kraus(0, 0.25);
r = ricemath.qinfo.average_gate_fidelity(2, ops, eye(2));
fprintf('%.12g ', real(r)); fprintf('\n');
```

```text
0.833333333333
```

- **Method:** It computes (`d` times the process fidelity + 1) divided by (`d` + 1).

### `kron`

- **In plain words:** Joins two systems into one bigger system. You need it to describe two qubits when you know each qubit alone.

- **Call:** `q.kron(da, a, db, b)` for the result, or `[r, err] = q.kron(da, a, db, b)` to catch the error as a value to catch the error as a value. Package name: `ricemath.qinfo`. C export: `rm_qinfo_kron`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `da` | real integer scalar | none | the sizes of the two tables, at least 1, with `da*db` at most 64. | at least 1; at most 64 |
| `db` | real integer scalar | none | the sizes of the two tables, at least 1, with `da*db` at most 64. | at least 1; at most 64 |
| `a` | square matrix, or C-order column vector; `double` or `single`, real or complex | none | the two tables, row-major (give a square array or its C-order column), finite. | finite |
| `b` | square matrix, or C-order column vector; `double` or `single`, real or complex | none | the two tables, row-major (give a square array or its C-order column), finite. | finite |

- **Result:** r (complex C-order column vector). Unit: none. The joint table, row-major. The first system is the most significant. With a `single` input the numeric result is `single`.
- **Errors:** The function gives an error when `da`, `db` is outside its range, `a`, `b` has the wrong size, an entry that is not finite. The identifier is `ricemath:qinfo:invalid_input` (the `err.kind_name` is `invalid_input`). Correct the named input and call again.
- **Example:**

```matlab
r = ricemath.qinfo.kron(2, [0 1; 1 0], 2, eye(2));
fprintf('%.12g ', real(r)); fprintf('\n');
```

```text
0 0 1 0 0 0 0 1 1 0 0 0 0 1 0 0
```

- **Method:** It multiplies each entry of `a` by the whole table `b`.

### `partial_trace`

- **In plain words:** Cuts one part away from a two-part system and keeps the other. You need it to ask what the state of one part is when you ignore the other.

- **Call:** `q.partial_trace(da, db, keep, rho)` for the result, or `[r, err] = q.partial_trace(da, db, keep, rho)` to catch the error as a value to catch the error as a value. Package name: `ricemath.qinfo`. C export: `rm_qinfo_partial_trace`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `da` | real integer scalar | none | the sizes of part A and part B, at least 1, with `da*db` at most 64. | at least 1; at most 64 |
| `db` | real integer scalar | none | the sizes of part A and part B, at least 1, with `da*db` at most 64. | at least 1; at most 64 |
| `keep` | real integer scalar (0 = A, 1 = B) | none | the part to keep (A or B). | none |
| `rho` | square matrix, or C-order column vector; `double` or `single`, real or complex | none | the joint table, `(da*db)` squared finite complex numbers. | finite |

- **Result:** r (complex C-order column vector). Unit: none. The table of the kept part, row-major. With a `single` input the numeric result is `single`.
- **Errors:** The function gives an error when `da`, `db` is outside its range, `rho` has the wrong size, an entry that is not finite. The identifier is `ricemath:qinfo:invalid_input` (the `err.kind_name` is `invalid_input`). Correct the named input and call again.
- **Example:**

```matlab
b = [1; 0; 0; 1] / sqrt(2);
rho = b * b';
r = ricemath.qinfo.partial_trace(2, 2, 0, rho);
fprintf('%.12g ', real(r)); fprintf('\n');
```

```text
0.5 0 0 0.5
```

- **Method:** It sums the entries that have the same position in the part that you drop.

### `partial_trace_multi`

- **In plain words:** Cuts away any set of parts from a system that has many parts. You need it when you have three or more parts. This function is in the module `composite`.

- **Call:** `q.partial_trace_multi(dims, keep, rho)` for the result, or `[r, err] = q.partial_trace_multi(dims, keep, rho)` to catch the error as a value to catch the error as a value. Package name: `ricemath.qinfo`. C export: `rm_qinfo_partial_trace_multi`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dims` | real integer vector | none | the size of each part, each at least 1, with a product of at most 64. | at least 1; at most 64 |
| `keep` | real vector of 0 and 1 (1 = keep, 0 = trace out) | none | one yes or no for each part. | none |
| `rho` | square matrix, or C-order column vector; `double` or `single`, real or complex | none | the joint table, finite. | finite |

- **Result:** rho (complex C-order column vector), dimension. Unit: none. The size of the kept table, and the table itself in `out`, row-major. With a `single` input the numeric result is `single`.
- **Errors:** The function gives an error when `dims` is empty, has a zero, has a product above 64, `keep` has a different length, `rho` has the wrong size, an entry that is not finite. The identifier is `ricemath:qinfo:invalid_input` (the `err.kind_name` is `invalid_input`). Correct the named input and call again.
- **Example:**

```matlab
b = [1; 0; 0; 1] / sqrt(2);
rho = b * b';
[r, dim] = ricemath.qinfo.partial_trace_multi([2 2], [1 0], rho);
fprintf('%.12g ', real(r)); fprintf('\n');
fprintf('%.12g ', real(dim)); fprintf('\n');
```

```text
0.5 0 0 0.5 
2
```

- **Method:** It sums over the parts that you drop.

### `permute_subsystems`

- **In plain words:** Changes the order of the parts of a system. You need it when a function expects the parts in another order. This function is in the module `composite`.

- **Call:** `q.permute_subsystems(dims, perm, rho)` for the result, or `[r, err] = q.permute_subsystems(dims, perm, rho)` to catch the error as a value to catch the error as a value. Package name: `ricemath.qinfo`. C export: `rm_qinfo_permute_subsystems`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dims` | real integer vector | none | the size of each part, each at least 1, with a product of at most 64. | at least 1; at most 64 |
| `perm` | real integer vector, zero-based | none | the new order. | none |
| `rho` | square matrix, or C-order column vector; `double` or `single`, real or complex | none | the table, finite. | finite |

- **Result:** r (complex C-order column vector). Unit: none. The reordered table, row-major. With a `single` input the numeric result is `single`.
- **Errors:** The function gives an error when `dims` is empty, has a zero, has a product above 64, `perm` is not a re-ordering of the numbers 0 up to the number of parts, `rho` has the wrong size, an entry that is not finite. The identifier is `ricemath:qinfo:invalid_input` (the `err.kind_name` is `invalid_input`). Correct the named input and call again.
- **Example:**

```matlab
r = ricemath.qinfo.permute_subsystems([2 2], [1 0], diag([0 1 0 0]));
fprintf('%.12g ', real(r)); fprintf('\n');
```

```text
0 0 0 0 0 0 0 0 0 0 1 0 0 0 0 0
```

- **Method:** It moves each entry to the place that the new order gives.

### `concurrence`

- **In plain words:** Tells you how strongly two qubits are linked. You need it to check whether two qubits are entangled.

- **Call:** `q.concurrence(rho)` for the result, or `[r, err] = q.concurrence(rho)` to catch the error as a value to catch the error as a value. Package name: `ricemath.qinfo`. C export: `rm_qinfo_concurrence`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rho` | square matrix, or C-order column vector; `double` or `single`, real or complex | none | the density matrix of two qubits, 16 complex numbers, row-major (give a square array or its C-order column), finite and Hermitian. | finite; Hermitian |

- **Result:** r (real scalar). Unit: none. One real number from 0 to 1. 0 means no entanglement and 1 means the strongest link. With a `single` input the numeric result is `single`.
- **Errors:** The function gives an error when `rho` has the wrong size, has an entry that is not finite, is not Hermitian, has an eigenvalue that is clearly negative, the eigenvalue steps do not converge. The identifier is `ricemath:qinfo:invalid_input` (the `err.kind_name` is `invalid_input`). Correct the named input and call again.
- **Example:**

```matlab
b = [1; 0; 0; 1] / sqrt(2);
rho = b * b';
r = ricemath.qinfo.concurrence(rho);
fprintf('%.12g ', real(r)); fprintf('\n');
```

```text
1
```

- **Method:** It uses the formula of Wootters, which takes the four square roots of the eigenvalues of a product with the flipped state.

### `entanglement_of_formation`

- **In plain words:** Tells you how many bits of entanglement two qubits hold. You need it when you want the link measured in bits.

- **Call:** `q.entanglement_of_formation(rho)` for the result, or `[r, err] = q.entanglement_of_formation(rho)` to catch the error as a value to catch the error as a value. Package name: `ricemath.qinfo`. C export: `rm_qinfo_entanglement_of_formation`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rho` | square matrix, or C-order column vector; `double` or `single`, real or complex | none | the density matrix of two qubits, 16 complex numbers, row-major (give a square array or its C-order column), finite and Hermitian. | finite; Hermitian |

- **Result:** r (real scalar). Unit: none. One real number from 0 to 1, in bits. With a `single` input the numeric result is `single`.
- **Errors:** The function gives an error when `rho` has the wrong size, has an entry that is not finite, is not Hermitian, has an eigenvalue that is clearly negative, the eigenvalue steps do not converge. The identifier is `ricemath:qinfo:invalid_input` (the `err.kind_name` is `invalid_input`). Correct the named input and call again.
- **Example:**

```matlab
b = [1; 0; 0; 1] / sqrt(2);
rho = b * b';
r = ricemath.qinfo.entanglement_of_formation(rho);
fprintf('%.12g ', real(r)); fprintf('\n');
```

```text
1
```

- **Method:** It computes the concurrence and puts it into the binary entropy formula of Wootters.

### `concurrence_pure`

- **In plain words:** Tells you how strongly two qubits are linked when you know their pure state exactly. You need it for a ket of two qubits. This function is in the module `concurrence`.

- **Call:** `q.concurrence_pure(psi)` for the result, or `[r, err] = q.concurrence_pure(psi)` to catch the error as a value to catch the error as a value. Package name: `ricemath.qinfo`. C export: `rm_qinfo_concurrence_pure`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `psi` | vector, complex allowed | none | the ket of two qubits, 4 finite complex numbers. | finite |

- **Result:** r (real scalar). Unit: none. One real number from 0 to 1. With a `single` input the numeric result is `single`.
- **Errors:** The function gives an error when `psi` does not have 4 entries, has an entry that is not finite, has length zero. The identifier is `ricemath:qinfo:invalid_input` (the `err.kind_name` is `invalid_input`). Correct the named input and call again.
- **Example:**

```matlab
r = ricemath.qinfo.concurrence_pure([1; 0; 0; 1] / sqrt(2));
fprintf('%.12g ', real(r)); fprintf('\n');
```

```text
1
```

- **Method:** It computes twice the size of (first times last minus the two middle entries), divided by the squared length.

### `i_concurrence`

- **In plain words:** Tells you how strongly the two parts of a pure state are linked, when the parts can be larger than a qubit. This function is in the module `concurrence`.

- **Call:** `q.i_concurrence(da, db, psi)` for the result, or `[r, err] = q.i_concurrence(da, db, psi)` to catch the error as a value to catch the error as a value. Package name: `ricemath.qinfo`. C export: `rm_qinfo_i_concurrence`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `da` | real integer scalar | none | the sizes of the two parts, at least 1. | at least 1 |
| `db` | real integer scalar | none | the sizes of the two parts, at least 1. | at least 1 |
| `psi` | vector, complex allowed | none | the ket, `da*db` finite complex numbers. | finite |

- **Result:** r (real scalar). Unit: none. One real number, without units. With a `single` input the numeric result is `single`.
- **Errors:** The function gives an error when a size is not valid, `psi` has the wrong length, has an entry that is not finite, has length zero. The identifier is `ricemath:qinfo:invalid_input` (the `err.kind_name` is `invalid_input`). Correct the named input and call again.
- **Example:**

```matlab
r = ricemath.qinfo.i_concurrence(2, 2, [1; 0; 0; 1] / sqrt(2));
fprintf('%.12g ', real(r)); fprintf('\n');
```

```text
1
```

- **Method:** It sums the squares of all 2 by 2 minors of the ket written as a table.

### `partial_transpose`

- **In plain words:** Flips one part of a two-part state and keeps the other. You need it as the first step of a test for entanglement.

- **Call:** `q.partial_transpose(da, db, which, rho)` for the result, or `[r, err] = q.partial_transpose(da, db, which, rho)` to catch the error as a value to catch the error as a value. Package name: `ricemath.qinfo`. C export: `rm_qinfo_partial_transpose`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `da` | real integer scalar | none | the sizes of part A and part B, at least 1, with `da*db` at most 64. | at least 1; at most 64 |
| `db` | real integer scalar | none | the sizes of part A and part B, at least 1, with `da*db` at most 64. | at least 1; at most 64 |
| `which` | real integer scalar (0 = A, 1 = B) | none | the part to flip (A or B). | none |
| `rho` | square matrix, or C-order column vector; `double` or `single`, real or complex | none | the joint table, `(da*db)` squared finite complex numbers. | finite |

- **Result:** r (complex C-order column vector). Unit: none. The flipped table, row-major. With a `single` input the numeric result is `single`.
- **Errors:** The function gives an error when `da`, `db` is outside its range, `rho` has the wrong size, an entry that is not finite. The identifier is `ricemath:qinfo:invalid_input` (the `err.kind_name` is `invalid_input`). Correct the named input and call again.
- **Example:**

```matlab
b = [1; 0; 0; 1] / sqrt(2);
rho = b * b';
r = ricemath.qinfo.partial_transpose(2, 2, 1, rho);
fprintf('%.12g ', real(r)); fprintf('\n');
```

```text
0.5 0 0 0 0 0 0.5 0 0 0.5 0 0 0 0 0 0.5
```

- **Method:** It swaps the row and column positions inside the chosen part.

### `negativity`

- **In plain words:** Tells you how entangled two parts are, for parts of any size. You need it when the concurrence does not apply, for example for two parts that are larger than a qubit.

- **Call:** `q.negativity(da, db, rho)` for the result, or `[r, err] = q.negativity(da, db, rho)` to catch the error as a value to catch the error as a value. Package name: `ricemath.qinfo`. C export: `rm_qinfo_negativity`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `da` | real integer scalar | none | the sizes of the two parts, at least 1, with `da*db` at most 64. | at least 1; at most 64 |
| `db` | real integer scalar | none | the sizes of the two parts, at least 1, with `da*db` at most 64. | at least 1; at most 64 |
| `rho` | square matrix, or C-order column vector; `double` or `single`, real or complex | none | the joint density matrix, finite and Hermitian. | finite; Hermitian |

- **Result:** r (real scalar). Unit: none. One real number, 0 or more, without units. 0 means that the test finds no entanglement. With a `single` input the numeric result is `single`.
- **Errors:** The function gives an error when a size is outside its range, `rho` has the wrong size, has an entry that is not finite, is not Hermitian, the eigenvalue steps do not converge. The identifier is `ricemath:qinfo:invalid_input` (the `err.kind_name` is `invalid_input`). Correct the named input and call again.
- **Example:**

```matlab
b = [1; 0; 0; 1] / sqrt(2);
rho = b * b';
r = ricemath.qinfo.negativity(2, 2, rho);
fprintf('%.12g ', real(r)); fprintf('\n');
```

```text
0.5
```

- **Method:** It sums the sizes of the negative eigenvalues of the partial transpose.

### `log_negativity`

- **In plain words:** Tells you the entanglement of two parts as a number of bits. You need it when you want a measure that adds up for independent pairs.

- **Call:** `q.log_negativity(da, db, rho)` for the result, or `[r, err] = q.log_negativity(da, db, rho)` to catch the error as a value to catch the error as a value. Package name: `ricemath.qinfo`. C export: `rm_qinfo_log_negativity`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `da` | real integer scalar | none | the sizes of the two parts, at least 1, with `da*db` at most 64. | at least 1; at most 64 |
| `db` | real integer scalar | none | the sizes of the two parts, at least 1, with `da*db` at most 64. | at least 1; at most 64 |
| `rho` | square matrix, or C-order column vector; `double` or `single`, real or complex | none | the joint density matrix, finite and Hermitian. | finite; Hermitian |

- **Result:** r (real scalar). Unit: none. One real number, 0 or more, in bits. With a `single` input the numeric result is `single`.
- **Errors:** The function gives an error when the same inputs are wrong as for `negativity`, when the total size of all eigenvalues is zero. The identifier is `ricemath:qinfo:invalid_input` (the `err.kind_name` is `invalid_input`). Correct the named input and call again.
- **Example:**

```matlab
b = [1; 0; 0; 1] / sqrt(2);
rho = b * b';
r = ricemath.qinfo.log_negativity(2, 2, rho);
fprintf('%.12g ', real(r)); fprintf('\n');
```

```text
1
```

- **Method:** It takes the base-2 logarithm of the sum of the sizes of the eigenvalues of the partial transpose.

### `realign`

- **In plain words:** Rearranges the entries of a two-part state into a new table. You need it as the first step of the realignment test for entanglement. This function is in the module `ppt`.

- **Call:** `q.realign(da, db, rho)` for the result, or `[r, err] = q.realign(da, db, rho)` to catch the error as a value to catch the error as a value. Package name: `ricemath.qinfo`. C export: `rm_qinfo_realign`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `da` | real integer scalar | none | the sizes of the two parts, at least 1, with `da*db` at most 64 and `da*da` at most 64. | at least 1; at most 64 and `da*da` at most 64 |
| `db` | real integer scalar | none | the sizes of the two parts, at least 1, with `da*db` at most 64 and `da*da` at most 64. | at least 1; at most 64 and `da*da` at most 64 |
| `rho` | square matrix, or C-order column vector; `double` or `single`, real or complex | none | the joint table, finite and Hermitian. | finite; Hermitian |

- **Result:** r (complex C-order column vector). Unit: none. The new table, row-major. With a `single` input the numeric result is `single`.
- **Errors:** The function gives an error when a size is not valid, `rho` has the wrong size, has an entry that is not finite, is not Hermitian. The identifier is `ricemath:qinfo:invalid_input` (the `err.kind_name` is `invalid_input`). Correct the named input and call again.
- **Example:**

```matlab
b = [1; 0; 0; 1] / sqrt(2);
rho = b * b';
r = ricemath.qinfo.realign(2, 2, rho);
fprintf('%.12g ', real(r)); fprintf('\n');
```

```text
0.5 0 0 0 0 0.5 0 0 0 0 0.5 0 0 0 0 0.5
```

- **Method:** It moves each entry to a new row and column by a fixed rule.

### `ccnr_norm`

- **In plain words:** Gives you a number that can show that a state is entangled. If the number is more than 1 for a state with trace 1, the state is entangled. This function is in the module `ppt`.

- **Call:** `q.ccnr_norm(da, db, rho)` for the result, or `[r, err] = q.ccnr_norm(da, db, rho)` to catch the error as a value to catch the error as a value. Package name: `ricemath.qinfo`. C export: `rm_qinfo_ccnr_norm`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `da` | real integer scalar | none | as for `realign`. | none |
| `db` | real integer scalar | none | as for `realign`. | none |
| `rho` | square matrix, or C-order column vector; `double` or `single`, real or complex | none | as for `realign`. | none |

- **Result:** r (real scalar). Unit: none. One real number, 0 or more, without units. With a `single` input the numeric result is `single`.
- **Errors:** The function gives an error when a size, `rho` is not valid, the eigenvalue steps do not converge. The identifier is `ricemath:qinfo:invalid_input` (the `err.kind_name` is `invalid_input`). Correct the named input and call again.
- **Example:**

```matlab
b = [1; 0; 0; 1] / sqrt(2);
rho = b * b';
r = ricemath.qinfo.ccnr_norm(2, 2, rho);
fprintf('%.12g ', real(r)); fprintf('\n');
```

```text
2
```

- **Method:** It sums the square roots of the eigenvalues of the realigned table times its conjugate transpose.

### `fidelity`

- **In plain words:** Tells you how much two states look alike. You need it to compare the state that you made with the state that you wanted.

- **Call:** `q.fidelity(rho, sigma)` for the result, or `[r, err] = q.fidelity(rho, sigma)` to catch the error as a value to catch the error as a value. Package name: `ricemath.qinfo`. C export: `rm_qinfo_fidelity`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | real integer scalar | none | the dimension, from 1 to 64. | from 1 to 64 |
| `rho` | square matrix, or C-order column vector; `double` or `single`, real or complex | none | two density matrices, `d*d` complex numbers each, finite, Hermitian and positive semidefinite. | finite; Hermitian; positive semidefinite |
| `sigma` | square matrix, or C-order column vector; `double` or `single`, real or complex | none | two density matrices, `d*d` complex numbers each, finite, Hermitian and positive semidefinite. | finite; Hermitian; positive semidefinite |

- **Result:** r (real scalar). Unit: none. One real number from 0 to 1. 1 means that the states are equal. With a `single` input the numeric result is `single`.
- **Errors:** The function gives an error when `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, is not Hermitian, has a clearly negative eigenvalue, the eigenvalue steps do not converge. The identifier is `ricemath:qinfo:invalid_input` (the `err.kind_name` is `invalid_input`). Correct the named input and call again.
- **Example:**

```matlab
r = ricemath.qinfo.fidelity(diag([1 0]), eye(2) / 2);
fprintf('%.12g ', real(r)); fprintf('\n');
```

```text
0.5
```

- **Method:** It uses the formula of Uhlmann: the square of the trace of the square root of the product that has the square root of `rho` on both sides of `sigma`.

### `trace_distance`

- **In plain words:** Tells you how well an observer can tell two states apart. You need it when you want the best chance to see a difference.

- **Call:** `q.trace_distance(rho, sigma)` for the result, or `[r, err] = q.trace_distance(rho, sigma)` to catch the error as a value to catch the error as a value. Package name: `ricemath.qinfo`. C export: `rm_qinfo_trace_distance`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | real integer scalar | none | the dimension, from 1 to 64. | from 1 to 64 |
| `rho` | square matrix, or C-order column vector; `double` or `single`, real or complex | none | two Hermitian tables, `d*d` finite complex numbers each. | finite; Hermitian |
| `sigma` | square matrix, or C-order column vector; `double` or `single`, real or complex | none | two Hermitian tables, `d*d` finite complex numbers each. | finite; Hermitian |

- **Result:** r (real scalar). Unit: none. One real number from 0 to 1 for states. 0 means that the states are equal. With a `single` input the numeric result is `single`.
- **Errors:** The function gives an error when `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, is not Hermitian, the eigenvalue steps do not converge. The identifier is `ricemath:qinfo:invalid_input` (the `err.kind_name` is `invalid_input`). Correct the named input and call again.
- **Example:**

```matlab
r = ricemath.qinfo.trace_distance(diag([1 0]), eye(2) / 2);
fprintf('%.12g ', real(r)); fprintf('\n');
```

```text
0.5
```

- **Method:** It takes half of the sum of the sizes of the eigenvalues of the difference.

### `bures_distance`

- **In plain words:** Tells you how far apart two states are, as a true distance that comes from the fidelity. You need it when you want a distance that follows how much states look alike.

- **Call:** `q.bures_distance(rho, sigma)` for the result, or `[r, err] = q.bures_distance(rho, sigma)` to catch the error as a value to catch the error as a value. Package name: `ricemath.qinfo`. C export: `rm_qinfo_bures_distance`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | real integer scalar | none | the dimension, from 1 to 64. | from 1 to 64 |
| `rho` | square matrix, or C-order column vector; `double` or `single`, real or complex | none | two density matrices, finite, Hermitian and positive semidefinite. | finite; Hermitian; positive semidefinite |
| `sigma` | square matrix, or C-order column vector; `double` or `single`, real or complex | none | two density matrices, finite, Hermitian and positive semidefinite. | finite; Hermitian; positive semidefinite |

- **Result:** r (real scalar). Unit: none. One real number from 0 to the square root of 2. 0 means that the states are equal. With a `single` input the numeric result is `single`.
- **Errors:** The function gives an error when `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, is not Hermitian, has a clearly negative eigenvalue, the eigenvalue steps do not converge. The identifier is `ricemath:qinfo:invalid_input` (the `err.kind_name` is `invalid_input`). Correct the named input and call again.
- **Example:**

```matlab
r = ricemath.qinfo.bures_distance(diag([1 0]), eye(2) / 2);
fprintf('%.12g ', real(r)); fprintf('\n');
```

```text
0.76536686473
```

- **Method:** It computes the square root of (trace of `rho` + trace of `sigma` - 2 times the square root of the fidelity).

### `hilbert_schmidt_distance`

- **In plain words:** Tells you how far apart two tables are, entry by entry. You need it for a quick distance without work space. This function is in the module `distance`.

- **Call:** `q.hilbert_schmidt_distance(rho, sigma)` for the result, or `[r, err] = q.hilbert_schmidt_distance(rho, sigma)` to catch the error as a value to catch the error as a value. Package name: `ricemath.qinfo`. C export: `rm_qinfo_hilbert_schmidt_distance`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | real integer scalar | none | the dimension, from 1 to 64. | from 1 to 64 |
| `rho` | square matrix, or C-order column vector; `double` or `single`, real or complex | none | two Hermitian tables, `d*d` finite complex numbers each. | finite; Hermitian |
| `sigma` | square matrix, or C-order column vector; `double` or `single`, real or complex | none | two Hermitian tables, `d*d` finite complex numbers each. | finite; Hermitian |

- **Result:** r (real scalar). Unit: none. One real number, 0 or more. 0 means that the tables are equal. With a `single` input the numeric result is `single`.
- **Errors:** The function gives an error when `d` is not valid, a table has the wrong size, has an entry that is not finite, is not Hermitian. The identifier is `ricemath:qinfo:invalid_input` (the `err.kind_name` is `invalid_input`). Correct the named input and call again.
- **Example:**

```matlab
r = ricemath.qinfo.hilbert_schmidt_distance(diag([1 0]), eye(2) / 2);
fprintf('%.12g ', real(r)); fprintf('\n');
```

```text
0.707106781187
```

- **Method:** It takes the square root of the sum of the squared sizes of the differences, scaled to avoid overflow.

### `jensen_shannon_divergence`

- **In plain words:** Tells you how different two states are, on a scale from 0 to 1 bit. You need it when you want a smooth number that is the same in both directions. This function is in the module `distance`.

- **Call:** `q.jensen_shannon_divergence(d, rho, sigma)` for the result, or `[r, err] = q.jensen_shannon_divergence(d, rho, sigma)` to catch the error as a value to catch the error as a value. Package name: `ricemath.qinfo`. C export: `rm_qinfo_jensen_shannon_divergence`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | real integer scalar | none | the dimension, from 1 to 64. | from 1 to 64 |
| `rho` | square matrix, or C-order column vector; `double` or `single`, real or complex | none | two density matrices, finite, Hermitian and positive semidefinite. | finite; Hermitian; positive semidefinite |
| `sigma` | square matrix, or C-order column vector; `double` or `single`, real or complex | none | two density matrices, finite, Hermitian and positive semidefinite. | finite; Hermitian; positive semidefinite |

- **Result:** r (real scalar). Unit: none. One real number from 0 to 1, in bits. With a `single` input the numeric result is `single`.
- **Errors:** The function gives an error when `d` is not valid, a table has the wrong size, has an entry that is not finite, is not Hermitian, has a clearly negative eigenvalue, the eigenvalue steps do not converge. The identifier is `ricemath:qinfo:invalid_input` (the `err.kind_name` is `invalid_input`). Correct the named input and call again.
- **Example:**

```matlab
r = ricemath.qinfo.jensen_shannon_divergence(2, diag([1 0]), eye(2) / 2);
fprintf('%.12g ', real(r)); fprintf('\n');
```

```text
0.311278124459
```

- **Method:** It takes the entropy of the mean of the two states, minus the mean of their two entropies.

### `hermitian_eigenvalues`

- **In plain words:** Gives you the eigenvalues of a Hermitian table, from small to large. You need it when you want only the numbers and not the directions.

- **Call:** `q.hermitian_eigenvalues(a)` for the result, or `[r, err] = q.hermitian_eigenvalues(a)` to catch the error as a value to catch the error as a value. Package name: `ricemath.qinfo`. C export: `rm_qinfo_hermitian_eigenvalues`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | real integer scalar | none | the size, from 1 to 64. | from 1 to 64 |
| `a` | square matrix, or C-order column vector; `double` or `single`, real or complex | none | the Hermitian table, `d*d` finite complex numbers, row-major (give a square array or its C-order column). | finite; Hermitian |

- **Result:** values (ascending real column). Unit: none. The `d` eigenvalues, in `values`, from small to large. They have the same unit as the entries of `a`. With a `single` input the numeric result is `single`.
- **Errors:** The function gives an error when `d` is outside 1 to 64, `a` has the wrong size, has an entry that is not finite, is not Hermitian, `values`, the steps do not converge. The identifier is `ricemath:qinfo:invalid_input` (the `err.kind_name` is `invalid_input`). Correct the named input and call again.
- **Example:**

```matlab
r = ricemath.qinfo.hermitian_eigenvalues([2 1; 1 2]);
fprintf('%.12g ', real(r)); fprintf('\n');
```

```text
1 3
```

- **Method:** It uses the Jacobi rotation method on the Hermitian table.

### `hermitian_eigen`

- **In plain words:** Gives you the eigenvalues and the eigenvectors of a Hermitian table. You need it when you also want the special directions.

- **Call:** `q.hermitian_eigen(d, a)` for the result, or `[r, err] = q.hermitian_eigen(d, a)` to catch the error as a value to catch the error as a value. Package name: `ricemath.qinfo`. C export: `rm_qinfo_hermitian_eigen`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | real integer scalar | none | the size, from 1 to 64. | from 1 to 64 |
| `a` | square matrix, or C-order column vector; `double` or `single`, real or complex | none | the Hermitian table, `d*d` finite complex numbers. | finite; Hermitian |

- **Result:** values (ascending), vectors (C-order column vector). Unit: none. The eigenvalues in `values`, from small to large. The eigenvectors are the columns of `vectors`. With a `single` input the numeric result is `single`.
- **Errors:** The function gives an error when `d` is outside 1 to 64, `a` has the wrong size, has an entry that is not finite, is not Hermitian, one of the output lists is too short, the steps do not converge. The identifier is `ricemath:qinfo:invalid_input` (the `err.kind_name` is `invalid_input`). Correct the named input and call again.
- **Example:**

```matlab
[values, vectors] = ricemath.qinfo.hermitian_eigen(2, [2 1; 1 2]);
fprintf('%.12g ', real(values)); fprintf('\n');
fprintf('%.12g ', real(abs(vectors))); fprintf('\n');
```

```text
1 3 
0.707106781187 0.707106781187 0.707106781187 0.707106781187
```

- **Method:** It uses the Jacobi rotation method and keeps the rotations as the eigenvectors.

### `psd_sqrt`

- **In plain words:** Gives you the square root of a table that has no negative eigenvalue. You need it for formulas that use the square root of a state.

- **Call:** `q.psd_sqrt(a)` for the result, or `[r, err] = q.psd_sqrt(a)` to catch the error as a value to catch the error as a value. Package name: `ricemath.qinfo`. C export: `rm_qinfo_psd_sqrt`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | real integer scalar | none | the size, from 1 to 64. | from 1 to 64 |
| `a` | square matrix, or C-order column vector; `double` or `single`, real or complex | none | the Hermitian table, `d*d` finite complex numbers, positive semidefinite. | finite; Hermitian; positive semidefinite |

- **Result:** r (complex C-order column vector). Unit: none. The square root table, row-major. Multiplied by itself, it gives `a`. With a `single` input the numeric result is `single`.
- **Errors:** The function gives an error when `d` is outside 1 to 64, `a` has the wrong size, has an entry that is not finite, is not Hermitian, has a clearly negative eigenvalue, the steps do not converge. The identifier is `ricemath:qinfo:invalid_input` (the `err.kind_name` is `invalid_input`). Correct the named input and call again.
- **Example:**

```matlab
r = ricemath.qinfo.psd_sqrt([4 0; 0 9]);
fprintf('%.12g ', real(r)); fprintf('\n');
```

```text
2 0 0 3
```

- **Method:** It finds the eigenvalues and eigenvectors, and rebuilds the table with the square roots of the eigenvalues.

### `shannon_entropy`

- **In plain words:** Tells you how uncertain a set of chances is. You need it for ordinary chances, for example the results of a measurement.

- **Call:** `q.shannon_entropy(p)` for the result, or `[r, err] = q.shannon_entropy(p)` to catch the error as a value to catch the error as a value. Package name: `ricemath.qinfo`. C export: `rm_qinfo_shannon_entropy`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | real vector | none | a list of chances, finite, not negative. | finite; not negative |

- **Result:** r (real scalar). Unit: none. One real number, 0 or more, in bits. With a `single` input the numeric result is `single`.
- **Errors:** The function gives an error when `p` is empty, has an entry that is not finite, has a negative entry. The identifier is `ricemath:qinfo:invalid_input` (the `err.kind_name` is `invalid_input`). Correct the named input and call again.
- **Example:**

```matlab
r = ricemath.qinfo.shannon_entropy([0.5 0.25 0.25]);
fprintf('%.12g ', real(r)); fprintf('\n');
```

```text
1.5
```

- **Method:** It sums minus each chance times the base-2 logarithm of the chance, and skips the zeros.

### `von_neumann_entropy`

- **In plain words:** Tells you how mixed a quantum state is. 0 means that you know the state exactly. You need it to measure how much information a state lacks.

- **Call:** `q.von_neumann_entropy(rho)` for the result, or `[r, err] = q.von_neumann_entropy(rho)` to catch the error as a value to catch the error as a value. Package name: `ricemath.qinfo`. C export: `rm_qinfo_von_neumann_entropy`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | real integer scalar | none | the size, from 1 to 64. | from 1 to 64 |
| `rho` | square matrix, or C-order column vector; `double` or `single`, real or complex | none | the density matrix, `d*d` finite complex numbers, Hermitian. | finite; Hermitian |

- **Result:** r (real scalar). Unit: none. One real number, 0 or more, in bits. With a `single` input the numeric result is `single`.
- **Errors:** The function gives an error when `d` is outside 1 to 64, `rho` has the wrong size, has an entry that is not finite, is not Hermitian, has a clearly negative eigenvalue, the steps do not converge. The identifier is `ricemath:qinfo:invalid_input` (the `err.kind_name` is `invalid_input`). Correct the named input and call again.
- **Example:**

```matlab
r = ricemath.qinfo.von_neumann_entropy(eye(4) / 4);
fprintf('%.12g ', real(r)); fprintf('\n');
```

```text
2
```

- **Method:** It finds the eigenvalues and takes their Shannon entropy.

### `renyi_entropy`

- **In plain words:** Tells you how mixed a state is, with a setting that you choose. A high setting looks at the biggest eigenvalues. A low setting looks at all of them. You need it when one number is not enough.

- **Call:** `q.renyi_entropy(rho, alpha)` for the result, or `[r, err] = q.renyi_entropy(rho, alpha)` to catch the error as a value to catch the error as a value. Package name: `ricemath.qinfo`. C export: `rm_qinfo_renyi_entropy`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | real integer scalar | none | the size, from 1 to 64. | from 1 to 64 |
| `alpha` | real array (any shape) | none | the setting, finite and more than 0. | more than 0; finite |
| `rho` | square matrix, or C-order column vector; `double` or `single`, real or complex | none | the density matrix, `d*d` finite complex numbers, Hermitian. | finite; Hermitian |

- **Result:** r (real scalar). Unit: none. One real number, 0 or more, in bits. For `alpha` = 1 it is the von Neumann entropy. With a `single` input the numeric result is `single`.
- **Errors:** The function gives an error when `d` is outside 1 to 64, `alpha` is not finite, is 0, less, `rho` has the wrong size, has an entry that is not finite, is not Hermitian, has a clearly negative eigenvalue, the steps do not converge. The identifier is `ricemath:qinfo:invalid_input` (the `err.kind_name` is `invalid_input`). Correct the named input and call again.
- **Example:**

```matlab
r = ricemath.qinfo.renyi_entropy(eye(2) / 2, 2);
fprintf('%.12g ', real(r)); fprintf('\n');
```

```text
1
```

- **Method:** It takes the base-2 logarithm of the sum of the eigenvalues to the power `alpha`, and divides by 1 - `alpha`.

### `relative_entropy`

- **In plain words:** Tells you how bad it is to take one state for another. You need it to compare a real state with a model of it. The order of the two states matters.

- **Call:** `q.relative_entropy(rho, sigma)` for the result, or `[r, err] = q.relative_entropy(rho, sigma)` to catch the error as a value to catch the error as a value. Package name: `ricemath.qinfo`. C export: `rm_qinfo_relative_entropy`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | real integer scalar | none | the size, from 1 to 64. | from 1 to 64 |
| `rho` | square matrix, or C-order column vector; `double` or `single`, real or complex | none | two density matrices, `d*d` finite complex numbers each, Hermitian. | finite; Hermitian |
| `sigma` | square matrix, or C-order column vector; `double` or `single`, real or complex | none | two density matrices, `d*d` finite complex numbers each, Hermitian. | finite; Hermitian |

- **Result:** r (real scalar). Unit: none. One real number, 0 or more, in bits. It can be infinite when `rho` has weight where `sigma` has none. With a `single` input the numeric result is `single`.
- **Errors:** The function gives an error when `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, is not Hermitian, has a clearly negative eigenvalue, the steps do not converge. The identifier is `ricemath:qinfo:invalid_input` (the `err.kind_name` is `invalid_input`). Correct the named input and call again.
- **Example:**

```matlab
r = ricemath.qinfo.relative_entropy(diag([0.75 0.25]), eye(2) / 2);
fprintf('%.12g ', real(r)); fprintf('\n');
```

```text
0.188721875541
```

- **Method:** It finds the eigenvalues and eigenvectors of both tables and sums `rho` times the difference of the logarithms.

### `conditional_entropy`

- **In plain words:** Tells you how much uncertainty is left in part A when you know part B. The result can be negative for entangled states. This function is in the module `entropy`.

- **Call:** `q.conditional_entropy(da, db, rho)` for the result, or `[r, err] = q.conditional_entropy(da, db, rho)` to catch the error as a value to catch the error as a value. Package name: `ricemath.qinfo`. C export: `rm_qinfo_conditional_entropy`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `da` | real integer scalar | none | the sizes of the two parts, at least 1, with a product of at most 64. | at least 1; at most 64 |
| `db` | real integer scalar | none | the sizes of the two parts, at least 1, with a product of at most 64. | at least 1; at most 64 |
| `rho` | square matrix, or C-order column vector; `double` or `single`, real or complex | none | the joint density matrix, finite, Hermitian and positive semidefinite. | finite; Hermitian; positive semidefinite |

- **Result:** r (real scalar). Unit: none. One real number, in bits. With a `single` input the numeric result is `single`.
- **Errors:** The function gives an error when a size is not valid, `rho` has the wrong size, has an entry that is not finite, is not Hermitian, has a clearly negative eigenvalue, the steps do not converge. The identifier is `ricemath:qinfo:invalid_input` (the `err.kind_name` is `invalid_input`). Correct the named input and call again.
- **Example:**

```matlab
b = [1; 0; 0; 1] / sqrt(2);
rho = b * b';
r = ricemath.qinfo.conditional_entropy(2, 2, rho);
fprintf('%.12g ', real(r)); fprintf('\n');
```

```text
-1
```

- **Method:** It takes the entropy of the whole state minus the entropy of part B.

### `mutual_information`

- **In plain words:** Tells you how much part A and part B know about each other. You need it to measure all links between two parts. This function is in the module `entropy`.

- **Call:** `q.mutual_information(da, db, rho)` for the result, or `[r, err] = q.mutual_information(da, db, rho)` to catch the error as a value to catch the error as a value. Package name: `ricemath.qinfo`. C export: `rm_qinfo_mutual_information`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `da` | real integer scalar | none | the sizes of the two parts, at least 1, with a product of at most 64. | at least 1; at most 64 |
| `db` | real integer scalar | none | the sizes of the two parts, at least 1, with a product of at most 64. | at least 1; at most 64 |
| `rho` | square matrix, or C-order column vector; `double` or `single`, real or complex | none | the joint density matrix, finite, Hermitian and positive semidefinite. | finite; Hermitian; positive semidefinite |

- **Result:** r (real scalar). Unit: none. One real number, 0 or more, in bits. With a `single` input the numeric result is `single`.
- **Errors:** The function gives an error when the same inputs are wrong as for `conditional_entropy`. The identifier is `ricemath:qinfo:invalid_input` (the `err.kind_name` is `invalid_input`). Correct the named input and call again.
- **Example:**

```matlab
b = [1; 0; 0; 1] / sqrt(2);
rho = b * b';
r = ricemath.qinfo.mutual_information(2, 2, rho);
fprintf('%.12g ', real(r)); fprintf('\n');
```

```text
2
```

- **Method:** It adds the entropies of the two parts and subtracts the entropy of the whole state.

### `haar_state`

- **In plain words:** Turns random numbers into a random pure state of a system. You need it to test a method on states that are chosen in the fairest way. The library makes no random numbers, so you give them.

- **Call:** `q.haar_state(d, normals)` for the result, or `[r, err] = q.haar_state(d, normals)` to catch the error as a value to catch the error as a value. Package name: `ricemath.qinfo`. C export: `rm_qinfo_haar_state`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | real integer scalar | none | the dimension, from 1 to 64. | from 1 to 64 |
| `normals` | real vector | none | exactly `2*d` finite random numbers from the standard normal distribution (mean 0, spread 1). | exactly `2*d` finite random numbers from the standard normal distribution (mean 0; finite |

- **Result:** r (complex C-order column vector). Unit: none. A ket of length 1. With a `single` input the numeric result is `single`.
- **Errors:** The function gives an error when `d` is outside 1 to 64, `normals` does not have exactly `2*d` finite numbers, all the numbers are zero. The identifier is `ricemath:qinfo:invalid_input` (the `err.kind_name` is `invalid_input`). Correct the named input and call again.
- **Example:**

```matlab
r = ricemath.qinfo.haar_state(2, [0.3; -1.2; 0.5; 0.8]);
fprintf('%.12g ', real(sum(abs(r) .^ 2))); fprintf('\n');
```

```text
1
```

- **Method:** It uses pairs of numbers as complex numbers and divides them by their total length.

### `haar_unitary`

- **In plain words:** Turns random numbers into a random rotation of a system. A rotation is a table that keeps all lengths. You need it to test a method on rotations that are chosen in the fairest way.

- **Call:** `q.haar_unitary(d, normals)` for the result, or `[r, err] = q.haar_unitary(d, normals)` to catch the error as a value to catch the error as a value. Package name: `ricemath.qinfo`. C export: `rm_qinfo_haar_unitary`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | real integer scalar | none | the dimension, from 1 to 64. | from 1 to 64 |
| `normals` | real vector | none | exactly `2*d*d` finite random numbers from the standard normal distribution (mean 0, spread 1). | exactly `2*d*d` finite random numbers from the standard normal distribution (mean 0; finite |

- **Result:** r (complex C-order column vector). Unit: none. A unitary table, row-major. With a `single` input the numeric result is `single`.
- **Errors:** The function gives an error when `d` is outside 1 to 64, `normals` does not have exactly `2*d*d` finite numbers, two columns depend on each other, so that one has length zero after the other is removed. The identifier is `ricemath:qinfo:invalid_input` (the `err.kind_name` is `invalid_input`). Correct the named input and call again.
- **Example:**

```matlab
r = ricemath.qinfo.haar_unitary(2, [0.3; -1.2; 0.5; 0.8; 1.1; -0.4; 0.2; 0.9]);
fprintf('%.12g ', real(size(r))); fprintf('\n');
```

```text
4 1
```

- **Method:** It makes the columns orthogonal one by one (the Gram-Schmidt method), with a positive real part on the diagonal of R.

### `choi_from_kraus`

- **In plain words:** Turns the Kraus operators of a channel into one big table, the Choi matrix. You need it to study a channel as one table.

- **Call:** `q.choi_from_kraus(d, kraus)` for the result, or `[r, err] = q.choi_from_kraus(d, kraus)` to catch the error as a value to catch the error as a value. Package name: `ricemath.qinfo`. C export: `rm_qinfo_choi_from_kraus`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | real integer scalar | none | the dimension, from 1 to 8 (`d*d` at most 64). | from 1 to 8 (`d*d` at most 64) |
| `kraus` | column vector of the operators, each `d`-by-`d` block in row-major order; `double` or `single`, complex allowed | none | the operators, each `d*d` finite complex numbers, row-major (give a square array or its C-order column). | finite |

- **Result:** r (complex C-order column vector). Unit: none. The Choi matrix, row-major. It is not divided by `d`. With a `single` input the numeric result is `single`.
- **Errors:** The function gives an error when `d` is less than 1, `d*d` is more than 64, `kraus` is empty, incomplete, not finite. The identifier is `ricemath:qinfo:invalid_input` (the `err.kind_name` is `invalid_input`). Correct the named input and call again.
- **Example:**

```matlab
[ops, n] = ricemath.qinfo.qubit_channel_kraus(0, 0.25);
r = ricemath.qinfo.choi_from_kraus(2, ops);
fprintf('%.12g ', real(r)); fprintf('\n');
```

```text
0.75 0 0 0.75 0 0.25 0.25 0 0 0.25 0.25 0 0.75 0 0 0.75
```

- **Method:** It sums, for each operator, the outer product of the operator with its conjugate.

### `superoperator_from_kraus`

- **In plain words:** Turns the Kraus operators of a channel into a table that you can multiply by a state. You need it when you want to apply a channel as one multiplication.

- **Call:** `q.superoperator_from_kraus(d, kraus)` for the result, or `[r, err] = q.superoperator_from_kraus(d, kraus)` to catch the error as a value to catch the error as a value. Package name: `ricemath.qinfo`. C export: `rm_qinfo_superoperator_from_kraus`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | real integer scalar | none | the dimension, from 1 to 8 (`d*d` at most 64). | from 1 to 8 (`d*d` at most 64) |
| `kraus` | column vector of the operators, each `d`-by-`d` block in row-major order; `double` or `single`, complex allowed | none | the operators, each `d*d` finite complex numbers, row-major (give a square array or its C-order column). | finite |

- **Result:** r (complex C-order column vector). Unit: none. The table, row-major. It works on a state that is stored column by column. With a `single` input the numeric result is `single`.
- **Errors:** The function gives an error when `d` is less than 1, `d*d` is more than 64, `kraus` is empty, incomplete, not finite. The identifier is `ricemath:qinfo:invalid_input` (the `err.kind_name` is `invalid_input`). Correct the named input and call again.
- **Example:**

```matlab
[ops, n] = ricemath.qinfo.qubit_channel_kraus(0, 0.25);
r = ricemath.qinfo.superoperator_from_kraus(2, ops);
fprintf('%.12g ', real(r)); fprintf('\n');
```

```text
0.75 0 0 0.25 0 0.75 0.25 0 0 0.25 0.75 0 0.25 0 0 0.75
```

- **Method:** It sums, for each operator, the product of the conjugate of the operator and the operator.

### `ptm_from_kraus`

- **In plain words:** Turns the Kraus operators of a channel on qubits into a table of real numbers, the Pauli transfer matrix. You need it to see what a channel does to X, Y and Z.

- **Call:** `q.ptm_from_kraus(n_qubits, kraus)` for the result, or `[r, err] = q.ptm_from_kraus(n_qubits, kraus)` to catch the error as a value to catch the error as a value. Package name: `ricemath.qinfo`. C export: `rm_qinfo_ptm_from_kraus`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n_qubits` | real integer scalar | none | the number of qubits, from 1 to 3. | from 1 to 3 |
| `kraus` | column vector of the operators, each `d`-by-`d` block in row-major order; `double` or `single`, complex allowed | none | the operators, each `2^n` by `2^n` finite complex numbers. | finite |

- **Result:** r (real C-order column vector). Unit: none. The real table, row-major. With a `single` input the numeric result is `single`.
- **Errors:** The function gives an error when `n_qubits` is outside 1 to 3, `kraus` is empty, incomplete, not finite. The identifier is `ricemath:qinfo:invalid_input` (the `err.kind_name` is `invalid_input`). Correct the named input and call again.
- **Example:**

```matlab
[ops, n] = ricemath.qinfo.qubit_channel_kraus(0, 0.25);
r = ricemath.qinfo.ptm_from_kraus(1, ops);
fprintf('%.12g ', real(r)); fprintf('\n');
```

```text
1 0 0 0 0 1 0 0 0 0 0.5 0 0 0 0 0.5
```

- **Method:** It applies the channel to each Pauli string and reads off the part of each Pauli string in the result.

### `kraus_from_choi`

- **In plain words:** Turns the Choi matrix of a channel back into Kraus operators. You need it when you have the big table and want operators.

- **Call:** `q.kraus_from_choi(d, choi)` for the result, or `[r, err] = q.kraus_from_choi(d, choi)` to catch the error as a value to catch the error as a value. Package name: `ricemath.qinfo`. C export: `rm_qinfo_kraus_from_choi`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | real integer scalar | none | the dimension, from 1 to 8 (`d*d` at most 64). | from 1 to 8 (`d*d` at most 64) |
| `choi` | square matrix, or C-order column vector; `double` or `single`, real or complex | none | the Choi matrix, `d` to the fourth power finite complex numbers, Hermitian. | finite; Hermitian |

- **Result:** ops (complex C-order column vector), count. Unit: none. The number of operators, and the operators in `out`. The operators are not unique. With a `single` input the numeric result is `single`.
- **Errors:** The function gives an error when `d` is less than 1, `d*d` is more than 64, `choi` has the wrong size, has an entry that is not finite, is not Hermitian, has a clearly negative eigenvalue, the steps do not converge. The identifier is `ricemath:qinfo:invalid_input` (the `err.kind_name` is `invalid_input`). Correct the named input and call again.
- **Example:**

```matlab
[ops, n] = ricemath.qinfo.qubit_channel_kraus(0, 0.25);
choi = ricemath.qinfo.choi_from_kraus(2, ops);
[back, count] = ricemath.qinfo.kraus_from_choi(2, choi);
fprintf('%.12g ', real(count)); fprintf('\n');
```

```text
2
```

- **Method:** It finds the eigenvalues and eigenvectors of the Choi matrix and scales each eigenvector by the root of its eigenvalue.

### `superoperator_from_choi`

- **In plain words:** Changes the Choi matrix of a channel into its superoperator. You need it to move between the two forms. This function is in the module `represent`.

- **Call:** `q.superoperator_from_choi(d, choi)` for the result, or `[r, err] = q.superoperator_from_choi(d, choi)` to catch the error as a value to catch the error as a value. Package name: `ricemath.qinfo`. C export: `rm_qinfo_superoperator_from_choi`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | real integer scalar | none | the dimension, from 1 to 8. | from 1 to 8 |
| `choi` | square matrix, or C-order column vector; `double` or `single`, real or complex | none | `d` to the fourth power finite complex numbers. | finite |

- **Result:** r (complex C-order column vector). Unit: none. The superoperator. With a `single` input the numeric result is `single`.
- **Errors:** The function gives an error when `d` is not valid, `choi` has the wrong size, an entry that is not finite. The identifier is `ricemath:qinfo:invalid_input` (the `err.kind_name` is `invalid_input`). Correct the named input and call again.
- **Example:**

```matlab
[ops, n] = ricemath.qinfo.qubit_channel_kraus(0, 0.25);
choi = ricemath.qinfo.choi_from_kraus(2, ops);
r = ricemath.qinfo.superoperator_from_choi(2, choi);
fprintf('%.12g ', real(r)); fprintf('\n');
```

```text
0.75 0 0 0.25 0 0.75 0.25 0 0 0.25 0.75 0 0.25 0 0 0.75
```

- **Method:** It copies each entry to a new place by a fixed rule.

### `choi_from_superoperator`

- **In plain words:** Changes the superoperator of a channel into its Choi matrix. It is the inverse of `superoperator_from_choi`. This function is in the module `represent`.

- **Call:** `q.choi_from_superoperator(d, superop)` for the result, or `[r, err] = q.choi_from_superoperator(d, superop)` to catch the error as a value to catch the error as a value. Package name: `ricemath.qinfo`. C export: `rm_qinfo_choi_from_superoperator`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | real integer scalar | none | the dimension, from 1 to 8. | from 1 to 8 |
| `superop` | square matrix, or C-order column vector; `double` or `single`, real or complex | none | `d` to the fourth power finite complex numbers. | finite |

- **Result:** r (complex C-order column vector). Unit: none. The Choi matrix. With a `single` input the numeric result is `single`.
- **Errors:** The function gives an error when `d` is not valid, `superop` has the wrong size, an entry that is not finite. The identifier is `ricemath:qinfo:invalid_input` (the `err.kind_name` is `invalid_input`). Correct the named input and call again.
- **Example:**

```matlab
[ops, n] = ricemath.qinfo.qubit_channel_kraus(0, 0.25);
superop = ricemath.qinfo.superoperator_from_kraus(2, ops);
r = ricemath.qinfo.choi_from_superoperator(2, superop);
fprintf('%.12g ', real(r)); fprintf('\n');
```

```text
0.75 0 0 0.75 0 0.25 0.25 0 0 0.25 0.25 0 0.75 0 0 0.75
```

- **Method:** It copies each entry to a new place by a fixed rule.

### `trace_preserving_defect`

- **In plain words:** Tells you how far a channel is from keeping the total chance equal to 1. 0 means that the channel is exact. This function is in the module `represent`.

- **Call:** `q.trace_preserving_defect(d, choi)` for the result, or `[r, err] = q.trace_preserving_defect(d, choi)` to catch the error as a value to catch the error as a value. Package name: `ricemath.qinfo`. C export: `rm_qinfo_trace_preserving_defect`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | real integer scalar | none | the dimension, from 1 to 8. | from 1 to 8 |
| `choi` | square matrix, or C-order column vector; `double` or `single`, real or complex | none | the Choi matrix, `d` to the fourth power finite complex numbers. | finite |

- **Result:** r (real scalar). Unit: none. One real number, 0 or more, without units. With a `single` input the numeric result is `single`.
- **Errors:** The function gives an error when `d` is not valid, `choi` has the wrong size, an entry that is not finite. The identifier is `ricemath:qinfo:invalid_input` (the `err.kind_name` is `invalid_input`). Correct the named input and call again.
- **Example:**

```matlab
[ops, n] = ricemath.qinfo.qubit_channel_kraus(0, 0.25);
choi = ricemath.qinfo.choi_from_kraus(2, ops);
r = ricemath.qinfo.trace_preserving_defect(2, choi);
fprintf('%.12g ', real(r)); fprintf('\n');
```

```text
1.11022302463e-16
```

- **Method:** It takes the output partial trace of the Choi matrix, subtracts the identity and reports the largest entry size.

### `unital_defect`

- **In plain words:** Tells you how far a channel is from keeping the fully mixed state unchanged. 0 means that it does. This function is in the module `represent`.

- **Call:** `q.unital_defect(d, choi)` for the result, or `[r, err] = q.unital_defect(d, choi)` to catch the error as a value to catch the error as a value. Package name: `ricemath.qinfo`. C export: `rm_qinfo_unital_defect`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | real integer scalar | none | the dimension, from 1 to 8. | from 1 to 8 |
| `choi` | square matrix, or C-order column vector; `double` or `single`, real or complex | none | the Choi matrix, `d` to the fourth power finite complex numbers. | finite |

- **Result:** r (real scalar). Unit: none. One real number, 0 or more, without units. With a `single` input the numeric result is `single`.
- **Errors:** The function gives an error when `d` is not valid, `choi` has the wrong size, an entry that is not finite. The identifier is `ricemath:qinfo:invalid_input` (the `err.kind_name` is `invalid_input`). Correct the named input and call again.
- **Example:**

```matlab
[ops, n] = ricemath.qinfo.qubit_channel_kraus(0, 0.25);
choi = ricemath.qinfo.choi_from_kraus(2, ops);
r = ricemath.qinfo.unital_defect(2, choi);
fprintf('%.12g ', real(r)); fprintf('\n');
```

```text
1.11022302463e-16
```

- **Method:** It takes the input partial trace of the Choi matrix, subtracts the identity and reports the largest entry size.

### `stinespring_from_kraus`

- **In plain words:** Packs the Kraus operators of a channel into one tall table. The tall table shows the channel as a rotation of a larger system. This function is in the module `represent`.

- **Call:** `q.stinespring_from_kraus(d, kraus)` for the result, or `[r, err] = q.stinespring_from_kraus(d, kraus)` to catch the error as a value to catch the error as a value. Package name: `ricemath.qinfo`. C export: `rm_qinfo_stinespring_from_kraus`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | real integer scalar | none | the dimension. | none |
| `kraus` | column vector of the operators, each `d`-by-`d` block in row-major order; `double` or `single`, complex allowed | none | the operators, each `d*d` finite complex numbers. | finite |

- **Result:** ops (complex C-order column vector), count. Unit: none. The number of operators, and the tall table in `out`. With a `single` input the numeric result is `single`.
- **Errors:** The function gives an error when `d` is not valid, `kraus` is empty, incomplete, not finite. The identifier is `ricemath:qinfo:invalid_input` (the `err.kind_name` is `invalid_input`). Correct the named input and call again.
- **Example:**

```matlab
[ops, n] = ricemath.qinfo.qubit_channel_kraus(0, 0.25);
[v, count] = ricemath.qinfo.stinespring_from_kraus(2, ops);
fprintf('%.12g ', real(count)); fprintf('\n');
fprintf('%.12g ', real(size(v))); fprintf('\n');
```

```text
2 
8 1
```

- **Method:** It places the operators one above the other in a fixed order.

### `kraus_from_stinespring`

- **In plain words:** Takes the Kraus operators back out of the tall table of `stinespring_from_kraus`. This function is in the module `represent`.

- **Call:** `q.kraus_from_stinespring(d, n, v)` for the result, or `[r, err] = q.kraus_from_stinespring(d, n, v)` to catch the error as a value to catch the error as a value. Package name: `ricemath.qinfo`. C export: `rm_qinfo_kraus_from_stinespring`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | real integer scalar | none | the dimension. | none |
| `n` | real integer scalar | none | the number of operators. | none |
| `v` | matrix, `n*d` rows by `d` columns, or C-order column vector | none | the tall table, `n*d` by `d`, finite. | finite |

- **Result:** r (complex C-order column vector). Unit: none. The `n` operators. With a `single` input the numeric result is `single`.
- **Errors:** The function gives an error when `d`, `n` is not valid, `v` has the wrong size, an entry that is not finite. The identifier is `ricemath:qinfo:invalid_input` (the `err.kind_name` is `invalid_input`). Correct the named input and call again.
- **Example:**

```matlab
[ops, n] = ricemath.qinfo.qubit_channel_kraus(0, 0.25);
[v, count] = ricemath.qinfo.stinespring_from_kraus(2, ops);
r = ricemath.qinfo.kraus_from_stinespring(2, count, v);
fprintf('%.12g ', real(max(abs(r - ops)))); fprintf('\n');
```

```text
0
```

- **Method:** It cuts the tall table into blocks of `d` rows.

### `complementary_channel`

- **In plain words:** Tells you what the surroundings of a system learn when a channel acts on it. This function is in the module `represent`.

- **Call:** `q.complementary_channel(d, kraus, rho)` for the result, or `[r, err] = q.complementary_channel(d, kraus, rho)` to catch the error as a value to catch the error as a value. Package name: `ricemath.qinfo`. C export: `rm_qinfo_complementary_channel`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | real integer scalar | none | the dimension. | none |
| `kraus` | column vector of the operators, each `d`-by-`d` block in row-major order; `double` or `single`, complex allowed | none | the operators, finite. | finite |
| `rho` | square matrix, or C-order column vector; `double` or `single`, real or complex | none | the state, `d*d` finite complex numbers. | finite |

- **Result:** rho (complex C-order column vector), dimension. Unit: none. The number of operators `n`, and the `n` by `n` table in `out`. With a `single` input the numeric result is `single`.
- **Errors:** The function gives an error when an input is not valid. The identifier is `ricemath:qinfo:invalid_input` (the `err.kind_name` is `invalid_input`). Correct the named input and call again.
- **Example:**

```matlab
[ops, n] = ricemath.qinfo.qubit_channel_kraus(0, 0.25);
[r, dim] = ricemath.qinfo.complementary_channel(2, ops, diag([1 0]));
fprintf('%.12g ', real(dim)); fprintf('\n');
fprintf('%.12g ', real(r)); fprintf('\n');
```

```text
2 
0.75 0 0 0.25
```

- **Method:** It computes the trace of K_m times `rho` times the conjugate transpose of K_l for each pair of operators.

### `density_from_ket`

- **In plain words:** Turns the list of numbers of a pure state into its density matrix. You need it when other functions ask for a density matrix and you have a ket.

- **Call:** `q.density_from_ket(d, ket)` for the result, or `[r, err] = q.density_from_ket(d, ket)` to catch the error as a value to catch the error as a value. Package name: `ricemath.qinfo`. C export: `rm_qinfo_density_from_ket`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | real integer scalar | none | the dimension, from 1 to 64. | from 1 to 64 |
| `ket` | vector of `d` entries, complex allowed | none | exactly `d` finite complex numbers. | exactly `d` finite complex numbers; finite |

- **Result:** r (complex C-order column vector). Unit: none. The density matrix, row-major. With a `single` input the numeric result is `single`.
- **Errors:** The function gives an error when `d` is outside 1 to 64, `ket` does not have `d` entries, has an entry that is not finite. The identifier is `ricemath:qinfo:invalid_input` (the `err.kind_name` is `invalid_input`). Correct the named input and call again.
- **Example:**

```matlab
r = ricemath.qinfo.density_from_ket(2, [1; 0]);
fprintf('%.12g ', real(r)); fprintf('\n');
```

```text
1 0 0 0
```

- **Method:** It multiplies the ket by its own conjugate, entry by entry.

### `purity`

- **In plain words:** Tells you how pure a state is. 1 means that you know the state exactly. You need it as a quick check of how much noise a state has.

- **Call:** `q.purity(rho)` for the result, or `[r, err] = q.purity(rho)` to catch the error as a value to catch the error as a value. Package name: `ricemath.qinfo`. C export: `rm_qinfo_purity`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | real integer scalar | none | the dimension, from 1 to 64. | from 1 to 64 |
| `rho` | square matrix, or C-order column vector; `double` or `single`, real or complex | none | the density matrix, `d*d` finite complex numbers, Hermitian. | finite; Hermitian |

- **Result:** r (real scalar). Unit: none. One real number. For a normal state it is from 1 divided by `d` up to 1. With a `single` input the numeric result is `single`.
- **Errors:** The function gives an error when `d` is outside 1 to 64, `rho` has the wrong size, has an entry that is not finite, is not Hermitian. The identifier is `ricemath:qinfo:invalid_input` (the `err.kind_name` is `invalid_input`). Correct the named input and call again.
- **Example:**

```matlab
r = ricemath.qinfo.purity(eye(2) / 2);
fprintf('%.12g ', real(r)); fprintf('\n');
```

```text
0.5
```

- **Method:** It takes the trace of `rho` times `rho`.

## Errors

Results below are variables, not struct fields. Use `r = q.function(...)` or `[r, err]`. For two values use `[r, count]` or `[r, count, err]`; eigen uses `[values, vectors, err]`. Success gives empty `err`; C failure gives empty values and an error struct with fields `status`, `code` (same status), `kind_name`, `field`, `reason`, `set` (zero), and `message` (Rust Display). Without `err`, C failures throw `ricemath:qinfo:` followed by `invalid_input`, `no_value`, `null_pointer`, `panic`, or `unknown_error`. Gateway argument/storage errors always throw `invalid_input`. Positioned status is `kind + 256*(position+1)` counting every C argument; otherwise it is the kind. `keep`/`which`: 0=A, 1=B; multi-trace keep flags: 1=retain, 0=trace; permutations are zero-based. `paulis`: 0=I, 1=X, 2=Y, 3=Z, first qubit most significant. Channel codes 0..5: bit flip, phase flip, bit-phase flip, depolarizing, amplitude damping, phase damping. `normals`: caller-supplied real standard normal samples, two per complex entry; no internal RNG. Rényi `alpha` may be an array; results preserve its shape while sharing `rho`.

## Number types


`q.` below abbreviates `ricemath.qinfo.`. Computational exports have `_f32` twins. All-`double` inputs select f64; any numeric `single` input (including metadata) selects f32. Numeric results keep that precision; counts and `error_kind` are doubles; `version` is text. Inputs are dense double/single arrays; integer metadata uses real numeric values. Matrices accept square arrays or C-order vectors. Buffer outputs are C-order columns: use `reshape(result, d, d).'` for square matrices. Kraus buffers concatenate row-major blocks. Real slices are vectors. Dimensions are <= 64; Choi conversions require `d*d <= 64`. The wrapper owns scratch/output buffers. [C input rules and cutoffs](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/c-api.md) apply; no normalization.

## Accuracy

- Each function was compared with a high-precision calculation of a different kind, for `double` and for `single`.
- The MATLAB and Octave results are bit-for-bit the same as the results of the Rust core. A test compares 1010 rows for the first 31 functions.
- The largest error of each function is in the [validation report](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/validation-report.json). The numbers describe the test cases. They are not a guarantee for all inputs.
- The Bures distance of two nearly equal states has larger errors. Rényi orders near 1, other than exactly 1, were not measured.

## Release notes

Newest first. No MATLAB or Octave release is in a package registry yet.

- Unreleased: the MATLAB and Octave files, with the same functions as the Rust crate, are in this repository. Build them from a checkout. Each function works in `double` and in `single`.

For all changes, read [CHANGELOG.md](https://github.com/ricemath/ricemath-qinfo/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-qinfo/issues).

## Technical notes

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
