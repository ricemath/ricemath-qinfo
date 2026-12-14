# ricemath-qinfo XLL, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-qinfo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-qinfo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-qinfo/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-qinfo/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#vb)

ricemath-qinfo is a library of ready-made calculations about quantum information. Quantum information is the science of storing and moving data in very small physical systems, such as a single atom or a particle of light. A person who builds or tests such a system needs numbers that say what state it is in, how much noise hurts it, and how strongly its parts are linked. This library gives those numbers. Students, researchers and engineers use it, and so do programmers who write tools for them. For example, you can give the library the description of two atoms and ask how strongly they are linked. The library gives you one number between 0 and 1. The library does not make random numbers and does not use a network. You give it plain lists of numbers, and it gives you plain numbers back.

For all 54 function descriptions, calls, limits and examples, use the [main Excel guide](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/excel.md#functions). This page gives the native Windows install steps and spill layout.

## Install

The XLL supports **64-bit Excel for Windows only**. It is not published and is
not signed. Under owner decision D55 it is **never code-signed**.

The Office.js add-in in `excel/` serves Excel on the web, Mac and Windows where
Office.js custom functions are available. The XLL serves Windows desktop Excel
without a web server. Its native calls are intended to be faster on large sheets;
no comparative speed benchmark is supplied. Both routes use the same names,
`QINFO.<ID>`, so load only one route in an Excel session.

Build from the repository root with `nice -n 10 tools/gate.sh`. The tools below must be installed: Cargo, Python 3, mingw-w64, the Rust Windows GNU target and Wine. The output is `target/xll/ricemath_qinfo.xll`. See [build details](#technical-notes).

These are **owner steps**, performed on the Windows desktop that will use Excel:

1. Copy `ricemath_qinfo.xll` to a trusted folder you control.
2. Right-click the downloaded file, choose **Properties**, tick **Unblock** if
   Windows shows it, then select **Apply** and **OK**. Do this before adding it
   to Excel. A file without a download block may have no Unblock checkbox.
3. In 64-bit Excel, use **File > Options > Add-ins**. Select **Excel Add-ins**
   in Manage, select **Go**, then **Browse** and choose the XLL. Enable its entry.
4. Windows SmartScreen or Excel may warn about an unsigned add-in. Confirm the
   file's origin and follow the organization's policy before enabling it.

The add-in is never signed (D55). Unblocking removes the downloaded-file block;
it does not sign the add-in or override an organization's security policy.

No import statement is needed. Type a `QINFO` formula after Excel loads the add-in. The ABI targets 64-bit Windows. No minimum Excel build number has been verified.

## Quick start

Define named ranges with these numeric cells, in the stated order:

- `rho`: `0.75, 0, 0.125, -0.25, 0.125, 0.25, 0.25, 0`, representing the
  Hermitian matrix with rows `(0.75, 0.125 − 0.25i)` and `(0.125 + 0.25i, 0.25)`.
- `weights`: `0.25, 0.75`.
- `invalid`: `-0.25, 0.75` (a negative entropy weight).

Enter `=QINFO.BLOCH_VECTOR(rho)`, `=QINFO.PURITY(2, rho)` and
`=QINFO.SHANNON_ENTROPY(weights)`. The vector spills across three cells.
`=QINFO.SHANNON_ENTROPY(invalid)` returns `#NUM!`. The harness prints the Bloch,
state and entropy module results with `%.12g` (12 significant digits):

<!-- expected output of the XLL harness example -->
```text
QINFO.BLOCH_VECTOR(rho) = [0.25, 0.5, 0.5]
QINFO.PURITY(2, rho) = 0.78125
QINFO.SHANNON_ENTROPY(weights) = 0.811278124459
QINFO.SHANNON_ENTROPY(invalid) = #NUM!
```

## Functions

The table lists all 54 registered UDFs, with arguments in worksheet order and the
underlying f64 C function. The XLL supplies output and scratch buffers; do not
pass C pointer lengths, output pointers or error-detail pointers in Excel.
All arguments are dimensionless: dimensions and counts are integers, channel
parameters are probabilities, `alpha` is the Rényi order, and `normals` contains
caller-supplied standard normal samples. Entropies and divergences are in bits,
including logarithmic negativity and entanglement of formation. Other results
are dimensionless for quantum states; general matrix operations preserve the
units described in the [C library guide](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/c-api.md).

| Excel name | Arguments (dimensionless) | C function |
|---|---|---|
| `QINFO.BLOCH_VECTOR` | `rho` | `rm_qinfo_bloch_vector` |
| `QINFO.DENSITY_FROM_BLOCH` | `r` | `rm_qinfo_density_from_bloch` |
| `QINFO.PAULI_EXPECTATION` | `paulis, rho` | `rm_qinfo_pauli_expectation` |
| `QINFO.GELL_MANN_VECTOR` | `d, rho` | `rm_qinfo_gell_mann_vector` |
| `QINFO.HERMITIAN_EIGENVALUES` | `d, a` | `rm_qinfo_hermitian_eigenvalues` |
| `QINFO.HERMITIAN_EIGEN` | `d, a` | `rm_qinfo_hermitian_eigen` |
| `QINFO.PSD_SQRT` | `d, a` | `rm_qinfo_psd_sqrt` |
| `QINFO.DENSITY_FROM_KET` | `d, ket` | `rm_qinfo_density_from_ket` |
| `QINFO.PURITY` | `d, rho` | `rm_qinfo_purity` |
| `QINFO.KRON` | `da, a, db, b` | `rm_qinfo_kron` |
| `QINFO.PARTIAL_TRACE` | `da, db, keep, rho` | `rm_qinfo_partial_trace` |
| `QINFO.PARTIAL_TRANSPOSE` | `da, db, which, rho` | `rm_qinfo_partial_transpose` |
| `QINFO.NEGATIVITY` | `da, db, rho` | `rm_qinfo_negativity` |
| `QINFO.LOG_NEGATIVITY` | `da, db, rho` | `rm_qinfo_log_negativity` |
| `QINFO.SHANNON_ENTROPY` | `weights` | `rm_qinfo_shannon_entropy` |
| `QINFO.VON_NEUMANN_ENTROPY` | `d, rho` | `rm_qinfo_von_neumann_entropy` |
| `QINFO.RENYI_ENTROPY` | `d, alpha, rho` | `rm_qinfo_renyi_entropy` |
| `QINFO.RELATIVE_ENTROPY` | `d, rho, sigma` | `rm_qinfo_relative_entropy` |
| `QINFO.FIDELITY` | `d, rho, sigma` | `rm_qinfo_fidelity` |
| `QINFO.TRACE_DISTANCE` | `d, rho, sigma` | `rm_qinfo_trace_distance` |
| `QINFO.BURES_DISTANCE` | `d, rho, sigma` | `rm_qinfo_bures_distance` |
| `QINFO.CONCURRENCE` | `rho` | `rm_qinfo_concurrence` |
| `QINFO.ENTANGLEMENT_OF_FORMATION` | `rho` | `rm_qinfo_entanglement_of_formation` |
| `QINFO.QUBIT_CHANNEL_KRAUS` | `channel, p` | `rm_qinfo_qubit_channel_kraus` |
| `QINFO.APPLY_KRAUS` | `d, kraus, rho` | `rm_qinfo_apply_kraus` |
| `QINFO.DEPOLARIZE` | `d, p, rho` | `rm_qinfo_depolarize` |
| `QINFO.CHOI_FROM_KRAUS` | `d, kraus` | `rm_qinfo_choi_from_kraus` |
| `QINFO.SUPEROPERATOR_FROM_KRAUS` | `d, kraus` | `rm_qinfo_superoperator_from_kraus` |
| `QINFO.PTM_FROM_KRAUS` | `n_qubits, kraus` | `rm_qinfo_ptm_from_kraus` |
| `QINFO.KRAUS_FROM_CHOI` | `d, choi` | `rm_qinfo_kraus_from_choi` |
| `QINFO.HAAR_STATE` | `d, normals` | `rm_qinfo_haar_state` |
| `QINFO.HAAR_UNITARY` | `d, normals` | `rm_qinfo_haar_unitary` |
| `QINFO.DENSITY_FROM_GELL_MANN` | `d, r` | `rm_qinfo_density_from_gell_mann` |
| `QINFO.PAULI_CHANNEL_KRAUS` | `px, py, pz` | `rm_qinfo_pauli_channel_kraus` |
| `QINFO.GENERALIZED_AMPLITUDE_DAMPING_KRAUS` | `gamma, p` | `rm_qinfo_generalized_amplitude_damping_kraus` |
| `QINFO.PROCESS_FIDELITY` | `d, kraus, target` | `rm_qinfo_process_fidelity` |
| `QINFO.AVERAGE_GATE_FIDELITY` | `d, kraus, target` | `rm_qinfo_average_gate_fidelity` |
| `QINFO.PARTIAL_TRACE_MULTI` | `dims, keep, rho` | `rm_qinfo_partial_trace_multi` |
| `QINFO.PERMUTE_SUBSYSTEMS` | `dims, perm, rho` | `rm_qinfo_permute_subsystems` |
| `QINFO.CONCURRENCE_PURE` | `psi` | `rm_qinfo_concurrence_pure` |
| `QINFO.I_CONCURRENCE` | `da, db, psi` | `rm_qinfo_i_concurrence` |
| `QINFO.CONDITIONAL_ENTROPY` | `da, db, rho` | `rm_qinfo_conditional_entropy` |
| `QINFO.MUTUAL_INFORMATION` | `da, db, rho` | `rm_qinfo_mutual_information` |
| `QINFO.HILBERT_SCHMIDT_DISTANCE` | `d, rho, sigma` | `rm_qinfo_hilbert_schmidt_distance` |
| `QINFO.JENSEN_SHANNON_DIVERGENCE` | `d, rho, sigma` | `rm_qinfo_jensen_shannon_divergence` |
| `QINFO.REALIGN` | `da, db, rho` | `rm_qinfo_realign` |
| `QINFO.CCNR_NORM` | `da, db, rho` | `rm_qinfo_ccnr_norm` |
| `QINFO.SUPEROPERATOR_FROM_CHOI` | `d, choi` | `rm_qinfo_superoperator_from_choi` |
| `QINFO.CHOI_FROM_SUPEROPERATOR` | `d, superop` | `rm_qinfo_choi_from_superoperator` |
| `QINFO.TRACE_PRESERVING_DEFECT` | `d, choi` | `rm_qinfo_trace_preserving_defect` |
| `QINFO.UNITAL_DEFECT` | `d, choi` | `rm_qinfo_unital_defect` |
| `QINFO.STINESPRING_FROM_KRAUS` | `d, kraus` | `rm_qinfo_stinespring_from_kraus` |
| `QINFO.KRAUS_FROM_STINESPRING` | `d, n, v` | `rm_qinfo_kraus_from_stinespring` |
| `QINFO.COMPLEMENTARY_CHANNEL` | `d, kraus, rho` | `rm_qinfo_complementary_channel` |

Ranges flatten in row-major order. Complex entries occupy two numeric cells,
real then imaginary: a `d × d` matrix uses `2d²` cells. Kets use `2d` cells.
Kraus operators are consecutive complex `d × d` blocks. Real vectors, probabilities,
integer dimensions and enum codes use one numeric cell per entry. A range can be
a row or a rectangle; its cells must be finite numbers. Text and error cells fail.
Outputs spill as one row; scalar results occupy one cell. Matrix outputs are also
flattened and interleaved. `HERMITIAN_EIGEN` returns `d` real eigenvalues followed
by the complex eigenvector matrix (eigenvectors are columns). The following
outputs have a leading numeric count before the interleaved complex entries:

- `QUBIT_CHANNEL_KRAUS`, `PAULI_CHANNEL_KRAUS`,
  `GENERALIZED_AMPLITUDE_DAMPING_KRAUS`, `KRAUS_FROM_CHOI` and
  `STINESPRING_FROM_KRAUS`: operator count.
- `PARTIAL_TRACE_MULTI`: reduced dimension.
- `COMPLEMENTARY_CHANNEL`: output dimension (the operator count).

Strip this leading cell before feeding the complex data into another UDF.
Dimensions obey `1 ≤ d ≤ 64`, with `da db ≤ 64` for bipartite inputs.
Choi/superoperator conversions require `d² ≤ 64`; Gell-Mann coordinates require
`d ≥ 2`. Pauli expectation accepts 1 to 6 qubits, PTM conversion 1 to 3.
`normals` has `2d` entries for a state or `2d²` for a unitary. Bloch `r` has three
real entries; Gell-Mann `r` has `d² − 1`. See the C guide and Rust function docs
for exact buffer sizes and mathematical preconditions. The XLL does not normalize
states or check physical validity beyond the core input rules.

Enum numbers and index conventions:

| Argument | Numbers |
|---|---|
| `keep` in partial trace; `which` in partial transpose | A = 0, B = 1 |
| `paulis` | I = 0, X = 1, Y = 2, Z = 3; first qubit most significant |
| `channel` | bit flip = 0, phase flip = 1, bit-phase flip = 2, depolarizing = 3, amplitude damping = 4, phase damping = 5 |
| `keep` in multipartite trace | one code per dimension: discard = 0, retain = 1 |
| `perm` | zero-based subsystem permutation |

## Errors

`#NUM!` means invalid input or no mathematical value (`InvalidInput` or `NoValue`
in the core). This includes wrong lengths, invalid enum codes, non-finite cells,
non-Hermitian inputs where required, and unsupported dimensions. `#VALUE!` maps
other C-library failures, including a panic or unknown error. The XLL returns
Excel errors rather than the C error-detail struct.

## Number types

The XLL uses double precision (`f64`) for every number. There is no single-precision worksheet mode. Integer inputs must have no fractional part.

## Accuracy

The XLL results are checked bit for bit against the native C library. See the [accuracy measurements](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/excel.md#accuracy) in the main Excel guide.

## Release notes

The XLL is unreleased. Build it from a checkout. It has no registry package. See the full [release notes](https://github.com/ricemath/ricemath-qinfo/blob/main/CHANGELOG.md).

## Help

Report a problem on the [issues page](https://github.com/ricemath/ricemath-qinfo/issues).

## Technical notes

#### Build

Run from the repository root on a host with cargo, Python 3, mingw-w64,
the Rust `x86_64-pc-windows-gnu` target and Wine already installed:

```sh
nice -n 10 tools/gate.sh
```

The gate uses offline, locked Cargo commands with two build jobs. Its XLL build
steps are equivalent to these commands (the link libraries come from Rust):

```sh
cargo build --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-qinfo-capi
cargo rustc --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-qinfo-capi --lib --crate-type staticlib -- --print native-static-libs
```

The gate compiles `excel-xll/src/xll.c` as a shared library with
`x86_64-w64-mingw32-gcc`, linking the resulting Rust static archive and its
reported native libraries. The add-in is `target/xll/ricemath_qinfo.xll`.
It also compiles `excel-xll/tests/harness.c` to `target/xll/harness.exe`.
There is no signing step or certificate placeholder. Missing cross-build
prerequisites cause the gate to report skipped XLL steps; a green gate with those
skips does not establish that the XLL was built or tested.

#### The declarations

`excel-xll/src/xll_abi.h` contains the project's own interface declarations,
written in its own text from the public reference. No Microsoft SDK file is
stored in the tree, copied, or fetched for the build. These declarations are
project code under **MIT OR Apache-2.0**, like the XLL; they do not bundle or
relicense an SDK. The build uses mingw-w64 Windows system headers.
The `_Static_assert` checks pin 64-bit pointers, `sizeof(XLOPER12) == 32` and
`offsetof(XLOPER12, xltype) == 24`. The harness exercises the callback ABI and
registration through the real DLL. These layout checks target 64-bit Windows;
they do not establish compatibility with 32-bit Excel.

#### Lint and tests

The gate's GCC flags include C11, `-O2`, `-Wall -Wextra -Wpedantic -Werror`,
`-Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes`,
`-Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference`,
`-Wdouble-promotion -Wvla -fanalyzer` and the `capi/include` and `excel-xll/src`
include paths. It also runs clang-tidy with `excel-xll/.clang-tidy` and cppcheck
with `--platform=win64 --enable=warning,style,performance,portability`,
`--error-exitcode=1 --inline-suppr --std=c11` when those tools are installed.
Lint exceptions use only `// NOLINT(<check>): <reason>` or
`// cppcheck-suppress <id> ; <reason>`.

The harness exports the callback that Excel normally supplies. It loads the XLL,
checks every registration, calls UDFs, checks errors and thread-local results,
and replays f64 fixture results bit for bit against the C-library results.
`docs.c` is included in that harness: it requires exactly one function-table row
for each registered id and checks the following example against exported UDFs.
A missing guide, missing id, or changed example makes the harness fail; an example
mismatch prints the first differing line with expected and document text.

The gate generates the replay input and runs the harness from the repository root:

```sh
cargo run --offline --locked -j 2 --quiet -p ricemath-qinfo-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_qinfo.xll target/xll/fixture_results.tsv tests/fixtures
```

The Wine prefix is local to `target/xll/wine`; the DLL overrides disable `mscoree`
and `mshtml`. The gate does not run an Excel installation and cannot prove the
interactive installation steps. Its final success line is `GATE GREEN`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-qinfo/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-qinfo/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
