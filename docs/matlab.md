# MATLAB and Octave

## Status

The `ricemath.qinfo` namespace binds the C library through one MEX gateway.
It is not published on File Exchange or as an Octave package download.
The checked package builder produces a local binary tarball for the host's
Octave ABI and platform. Rebuild the MEX file for another host or ABI.
The package requires Octave 8.0.0 or newer.

## Build with Octave

From the repository root, use the same build commands as the gate:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-qinfo-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_qinfo_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_qinfo_mex.mex
```

In Octave, from that root, add the adapters and built gateway:

```matlab
root = pwd;
addpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
        fullfile(root, 'target', 'matlab'));
eval(fileread(fullfile(root, 'matlab', 'examples', 'example.m')));
```

Build and install a package with an output directory outside the checkout:

```matlab
addpath(fullfile(root, 'matlab', 'pkg'));
archive = build_pkg(tempname(), fullfile(root, 'target', 'matlab', ...
                                       'ricemath_qinfo_mex.mex'));
pkg('install', '-local', archive);
rmpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
       fullfile(root, 'target', 'matlab'));
clear ricemath_qinfo_mex;
pkg('load', 'ricemath-qinfo');
ricemath.qinfo.purity(eye(2) / 2)
```

`build_pkg(out_dir, mex_file)` stages `matlab/src` as `gateway/`, installs its
`.m` helper and `matlab/generated/+ricemath` under `inst/`, and copies the MEX
file, `DESCRIPTION`, both licence files, and MIT `COPYING`. It creates `INDEX`
from `tools/matlab/gen_mex.py --list`, plus the version helper. It returns
`out_dir/ricemath-qinfo-0.1.0.tar.gz` and removes its temporary staging folder.
It rejects output inside the checkout and checks the Cargo version. It needs
Python 3 only to list exports; an installed package needs neither Python nor Rust.
The example installation above uses the caller's normal local package prefix;
`test_pkg.m` instead isolates both the prefix and package list files in a
temporary directory, unloads and uninstalls the package, and removes that directory
through `onCleanup` in a separate Octave process.

## Build with MATLAB

Build the static C library with the Cargo command above. On a Linux MATLAB host,
from the repository root, use the separate complex API supported by this gateway:

```matlab
mex('-R2017b', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_qinfo_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_qinfo_mex');
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

Select the static library filename and system libraries for other platforms.
MATLAB compilation and execution are not run by the gate: no MATLAB licence is
available there. Under owner decision D54, `checkcode` is an owner step on a
licensed host, including the generated wrappers, helper, and example. The Octave
package builder uses Octave packaging utilities and is run with Octave.

## API

Call functions with the full prefix `ricemath.qinfo.`. In the table, `q.` abbreviates
that prefix; it is not a variable required by the library. Each computational C
export shown also has an `_f32` export with the same contract. MATLAB selects f64
for all-`double` inputs and f32 if any numeric input is `single`, including metadata.
Numeric result buffers and scalar computations keep that precision; counts and
`error_kind` are doubles, and `version` is character text. Inputs must be dense
`double` or `single` arrays; integer metadata is supplied as real numeric values.

Matrices may be square arrays (packed into row-major order) or vectors already
in C order. Buffer outputs are columns in C order, not MATLAB matrix layouts.
Convert a square result with `reshape(result, d, d).'` (nonconjugating transpose).
Kraus buffers concatenate row-major operator blocks. Real slices are vectors.
Dimensions are at most 64; Choi conversions also require `d*d <= 64`.
The wrapper owns output, scratch, and detail buffers. No caller work arguments
are needed. Physical input rules and spectral cutoffs are those of the
[C library](c-api.md) and Rust core; inputs are not normalized automatically.

The result column names output variables, not struct fields. Only `err` is a
struct. A single result is `r = q.function(...)`; its nonthrowing C-error form is
`[r, err] = q.function(...)`. For two value outputs, use `[r, count]` or
`[r, count, err]`; `hermitian_eigen` uses `[values, vectors, err]`.
On success `err` is empty. On C failure all value outputs are empty, and `err`
has `status`, `code` (the same C status), `kind_name`, `field`, `reason`, `set`
(always zero), and `message` (the Rust Display text). Without the error output,
C failures throw `ricemath:qinfo:invalid_input`, `ricemath:qinfo:no_value`,
`ricemath:qinfo:null_pointer`, `ricemath:qinfo:panic`, or
`ricemath:qinfo:unknown_error`. Argument or storage errors detected by the
gateway itself throw `ricemath:qinfo:invalid_input` even with `err` requested.
A C positioned status is `kind + 256*(position+1)`, counting C arguments,
including pointers and lengths; a status with no position is just its kind.

`keep` is 0 for subsystem A, 1 for B in `partial_trace`; `which` uses those
codes for `partial_transpose`. `partial_trace_multi` uses a vector of keep flags
(1 retains a factor, 0 traces it out); permutations use zero-based indices.
`paulis` contains codes 0, 1, 2, 3 for I, X, Y, Z, with the first qubit most
significant. Qubit `channel` codes are 0 bit flip, 1 phase flip, 2 bit-phase flip,
3 depolarizing, 4 amplitude damping, 5 phase damping. `normals` contains
caller-supplied real standard normal samples, two per complex entry; no internal
random generator is used. Rényi `alpha` can be an array: scalar results preserve
its shape while sharing `rho`.

| C export (f64, with `_f32` twin) | MATLAB call and arguments | Result variables |
|---|---|---|
| `rm_qinfo_apply_kraus` | `q.apply_kraus(d, kraus, rho)` | r (complex C-order column) |
| `rm_qinfo_average_gate_fidelity` | `q.average_gate_fidelity(d, kraus, target)` | r (real scalar) |
| `rm_qinfo_bloch_vector` | `q.bloch_vector(rho)` | r (x, y, z column) |
| `rm_qinfo_bures_distance` | `q.bures_distance(rho, sigma)` | r (real scalar) |
| `rm_qinfo_ccnr_norm` | `q.ccnr_norm(da, db, rho)` | r (real scalar) |
| `rm_qinfo_choi_from_kraus` | `q.choi_from_kraus(d, kraus)` | r (complex C-order column) |
| `rm_qinfo_choi_from_superoperator` | `q.choi_from_superoperator(d, superop)` | r (complex C-order column) |
| `rm_qinfo_complementary_channel` | `q.complementary_channel(d, kraus, rho)` | rho (complex C-order column), dimension |
| `rm_qinfo_concurrence` | `q.concurrence(rho)` | r (real scalar) |
| `rm_qinfo_concurrence_pure` | `q.concurrence_pure(psi)` | r (real scalar) |
| `rm_qinfo_conditional_entropy` | `q.conditional_entropy(da, db, rho)` | r (real scalar) |
| `rm_qinfo_density_from_bloch` | `q.density_from_bloch(r)` | r (complex C-order column) |
| `rm_qinfo_density_from_gell_mann` | `q.density_from_gell_mann(d, r)` | r (complex C-order column) |
| `rm_qinfo_density_from_ket` | `q.density_from_ket(d, ket)` | r (complex C-order column) |
| `rm_qinfo_depolarize` | `q.depolarize(d, p, rho)` | r (complex C-order column) |
| `rm_qinfo_entanglement_of_formation` | `q.entanglement_of_formation(rho)` | r (real scalar) |
| `rm_qinfo_error_kind` | `q.error_kind(code)` | kind (low eight status bits; fixed export, no f32 twin) |
| `rm_qinfo_fidelity` | `q.fidelity(rho, sigma)` | r (real scalar) |
| `rm_qinfo_gell_mann_vector` | `q.gell_mann_vector(d, rho)` | r (real column) |
| `rm_qinfo_generalized_amplitude_damping_kraus` | `q.generalized_amplitude_damping_kraus(gamma, p)` | ops (complex C-order column), count |
| `rm_qinfo_haar_state` | `q.haar_state(d, normals)` | r (complex C-order column) |
| `rm_qinfo_haar_unitary` | `q.haar_unitary(d, normals)` | r (complex C-order column) |
| `rm_qinfo_hermitian_eigen` | `q.hermitian_eigen(d, a)` | values (ascending), vectors (C-order column) |
| `rm_qinfo_hermitian_eigenvalues` | `q.hermitian_eigenvalues(a)` | values (ascending real column) |
| `rm_qinfo_hilbert_schmidt_distance` | `q.hilbert_schmidt_distance(rho, sigma)` | r (real scalar) |
| `rm_qinfo_i_concurrence` | `q.i_concurrence(da, db, psi)` | r (real scalar) |
| `rm_qinfo_jensen_shannon_divergence` | `q.jensen_shannon_divergence(d, rho, sigma)` | r (real scalar) |
| `rm_qinfo_kraus_from_choi` | `q.kraus_from_choi(d, choi)` | ops (complex C-order column), count |
| `rm_qinfo_kraus_from_stinespring` | `q.kraus_from_stinespring(d, n, v)` | r (complex C-order column) |
| `rm_qinfo_kron` | `q.kron(da, a, db, b)` | r (complex C-order column) |
| `rm_qinfo_log_negativity` | `q.log_negativity(da, db, rho)` | r (real scalar) |
| `rm_qinfo_mutual_information` | `q.mutual_information(da, db, rho)` | r (real scalar) |
| `rm_qinfo_negativity` | `q.negativity(da, db, rho)` | r (real scalar) |
| `rm_qinfo_partial_trace` | `q.partial_trace(da, db, keep, rho)` | r (complex C-order column) |
| `rm_qinfo_partial_trace_multi` | `q.partial_trace_multi(dims, keep, rho)` | rho (complex C-order column), dimension |
| `rm_qinfo_partial_transpose` | `q.partial_transpose(da, db, which, rho)` | r (complex C-order column) |
| `rm_qinfo_pauli_channel_kraus` | `q.pauli_channel_kraus(px, py, pz)` | ops (complex C-order column), count |
| `rm_qinfo_pauli_expectation` | `q.pauli_expectation(paulis, rho)` | r (real scalar) |
| `rm_qinfo_permute_subsystems` | `q.permute_subsystems(dims, perm, rho)` | r (complex C-order column) |
| `rm_qinfo_process_fidelity` | `q.process_fidelity(d, kraus, target)` | r (real scalar) |
| `rm_qinfo_psd_sqrt` | `q.psd_sqrt(a)` | r (complex C-order column) |
| `rm_qinfo_ptm_from_kraus` | `q.ptm_from_kraus(n_qubits, kraus)` | r (real C-order column) |
| `rm_qinfo_purity` | `q.purity(rho)` | r (real scalar) |
| `rm_qinfo_qubit_channel_kraus` | `q.qubit_channel_kraus(channel, p)` | ops (complex C-order column), count |
| `rm_qinfo_realign` | `q.realign(da, db, rho)` | r (complex C-order column) |
| `rm_qinfo_relative_entropy` | `q.relative_entropy(rho, sigma)` | r (real scalar) |
| `rm_qinfo_renyi_entropy` | `q.renyi_entropy(rho, alpha)` | r (real scalar) |
| `rm_qinfo_shannon_entropy` | `q.shannon_entropy(p)` | r (real scalar) |
| `rm_qinfo_stinespring_from_kraus` | `q.stinespring_from_kraus(d, kraus)` | ops (complex C-order column), count |
| `rm_qinfo_superoperator_from_choi` | `q.superoperator_from_choi(d, choi)` | r (complex C-order column) |
| `rm_qinfo_superoperator_from_kraus` | `q.superoperator_from_kraus(d, kraus)` | r (complex C-order column) |
| `rm_qinfo_trace_distance` | `q.trace_distance(rho, sigma)` | r (real scalar) |
| `rm_qinfo_trace_preserving_defect` | `q.trace_preserving_defect(d, choi)` | r (real scalar) |
| `rm_qinfo_unital_defect` | `q.unital_defect(d, choi)` | r (real scalar) |
| `rm_qinfo_version` | `q.version()` | version (text; fixed export, no f32 twin) |
| `rm_qinfo_von_neumann_entropy` | `q.von_neumann_entropy(rho)` | r (real scalar) |

The C helper `rm_qinfo_error_kind_name` supplies `err.kind_name` internally;
there is no separate public MATLAB wrapper for it. The gateway's `functions`
command is internal enumeration, available via `ricemath_qinfo_call('functions')`.

## Bits

`test_replay.m` reads the fixture-results producer stream and compares result
bits, status codes, and error fields in both precisions, including signed zero.
The current producer covers the original 31 computations (1010 rows); it does
not yet emit rows for the 23 additional computations or `error_kind`. The replay
freezes those gaps explicitly; `test_shapes.m` exercises every bound function
in both precisions with captured result bits, shapes, and malformed inputs.
The fixtures come from the oracle generator, never from hand-edited values.
These checks prove agreement for the measured inputs; the core oracle and
property tests establish the mathematical validation. All transcendental math
runs through the Rust core's `libm` paths.

## Lint and tests

Run `tools/gate.sh` from the root. Its MATLAB steps check:

- Generated output against the C header with `python3 -I tools/matlab/gen_mex.py --check`.
- `mh_style`, `mh_lint`, and `mh_metric --ci` for `matlab/` when installed
  (`mh_style` and `mh_lint` use `--ci` only when supported).
- Gateway C warnings and GCC analysis, plus clang-tidy and cppcheck when installed.
- MEX compilation with `mkoctfile`, then every `matlab/tests/test_*.m` through
  `matlab/tests/run_tests.m`, including fixture replay, document comparison,
  a deliberately changed output line, and temporary package installation.

The exception syntax is `%| pragma Justify(mh_metric, "<metric>", "<reason>");`
or `% mh:ignore_style -- <reason>` on the smallest applicable item. Do not edit
generated files by hand. No lint exceptions are needed for this example or builder.

For the test step alone, after building the MEX gateway:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-qinfo-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_QINFO_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

`test_docs.m` evaluates the script, compares each output line with the block
below, and reports the document line on a mismatch. It also checks that the
script block is exact and that the API names every function listed by `--list`.
The Octave tests must finish in under one minute.

## Example

[example.m](../matlab/examples/example.m) builds a pure density matrix, measures
entropy in bits, applies a depolarizing channel, compares states, uses single
precision for a Bloch vector, and returns a deliberate error without throwing.
It uses fixed `fprintf` text and `%.12g` numeric formatting.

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
