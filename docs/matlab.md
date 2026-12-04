# MATLAB and Octave

## Status

`ricemath.qinfo` binds the C library through one MEX gateway. Nothing is published.
The local binary package requires Octave >= 8.0.0; rebuild for another platform or Octave ABI.

## Build with Octave

From the repository root, run the gate's build commands:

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

`build_pkg(out_dir, mex_file)` rejects checkout output and checks the Cargo version.
It stages `matlab/src` as `gateway/`, its `.m` helper, generated namespace and MEX under `inst/`,
`DESCRIPTION`, both licences, MIT `COPYING`, and an `INDEX` from `gen_mex.py --list` plus `version`.
It returns `out_dir/ricemath-qinfo-0.1.0.tar.gz` and removes staging. Building needs Python 3;
installed packages need neither Python nor Rust. The example uses the normal local package prefix.

## Build with MATLAB

Build the static library as above, then use the separate complex API on Linux:

```matlab
mex('-R2017b', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_qinfo_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', '-output', 'ricemath_qinfo_mex');
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

Adjust library names and system libraries for other platforms. MATLAB is not run by the gate:
no licence is available. D54 makes `checkcode` an owner step, including wrappers, helper and example.
Run the package builder in Octave.

## API

`q.` below abbreviates `ricemath.qinfo.`. Computational exports have `_f32` twins.
All-`double` inputs select f64; any numeric `single` input (including metadata) selects f32.
Numeric results keep that precision; counts and `error_kind` are doubles; `version` is text.
Inputs are dense double/single arrays; integer metadata uses real numeric values.
Matrices accept square arrays or C-order vectors. Buffer outputs are C-order columns:
use `reshape(result, d, d).'` for square matrices. Kraus buffers concatenate row-major blocks.
Real slices are vectors. Dimensions are <= 64; Choi conversions require `d*d <= 64`.
The wrapper owns scratch/output buffers. [C input rules and cutoffs](c-api.md) apply; no normalization.

Results below are variables, not struct fields. Use `r = q.function(...)` or `[r, err]`.
For two values use `[r, count]` or `[r, count, err]`; eigen uses `[values, vectors, err]`.
Success gives empty `err`; C failure gives empty values and an error struct with fields
`status`, `code` (same status), `kind_name`, `field`, `reason`, `set` (zero), and `message` (Rust Display).
Without `err`, C failures throw `ricemath:qinfo:` followed by `invalid_input`, `no_value`,
`null_pointer`, `panic`, or `unknown_error`. Gateway argument/storage errors always throw `invalid_input`.
Positioned status is `kind + 256*(position+1)` counting every C argument; otherwise it is the kind.
`keep`/`which`: 0=A, 1=B; multi-trace keep flags: 1=retain, 0=trace; permutations are zero-based.
`paulis`: 0=I, 1=X, 2=Y, 3=Z, first qubit most significant. Channel codes 0..5:
bit flip, phase flip, bit-phase flip, depolarizing, amplitude damping, phase damping.
`normals`: caller-supplied real standard normal samples, two per complex entry; no internal RNG.
Rényi `alpha` may be an array; results preserve its shape while sharing `rho`.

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

`rm_qinfo_error_kind_name` supplies `err.kind_name` internally; it has no public MATLAB wrapper.
`ricemath_qinfo_call('functions')` is internal enumeration.

## Bits

`test_replay.m` compares result bits (including signed zero), codes and error fields in both precisions
against the Rust fixture-results stream: 1010 rows for the original 31 computations. The producer lacks
23 additional computations and `error_kind`; replay freezes those gaps, while `test_shapes.m` covers
all functions in both precisions, shapes and malformed inputs. Fixtures come only from the oracle.
These are measured wrapper checks; core oracle/property tests validate mathematics through `libm`.

## Lint and tests

Run `tools/gate.sh`: generated check (`python3 -I tools/matlab/gen_mex.py --check`), miss_hit
`mh_style`, `mh_lint`, `mh_metric --ci` (using `--ci` where supported), gateway C warnings/GCC analysis,
clang-tidy/cppcheck when installed, MEX build and every `test_*.m` via `matlab/tests/run_tests.m`.
Exceptions: `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or
`% mh:ignore_style -- <reason>`, on the smallest item. Never hand-edit generated files.
`test_docs.m` checks script equality, all export names and output, reporting the mismatching line;
its mutation test proves detection. `test_pkg.m` builds, installs, loads and computes in a child Octave
with temporary prefix/list files, then unloads/uninstalls and removes folders with `onCleanup`.
The Octave tests must finish under one minute. To run them after building the MEX:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-qinfo-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_QINFO_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

## Example

[example.m](../matlab/examples/example.m) uses five modules, single precision and a nonthrowing error.
Its fixed `fprintf` text uses `%.12g`.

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
