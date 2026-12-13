# C library

**Languages:** [Rust](https://github.com/ricemath/ricemath-qinfo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-qinfo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-qinfo/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-qinfo/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#vb)

ricemath-qinfo is a library of ready-made calculations about quantum information. Quantum information is the science of storing and moving data in very small physical systems, such as a single atom or a particle of light. A person who builds or tests such a system needs numbers that say what state it is in, how much noise hurts it, and how strongly its parts are linked. This library gives those numbers. Students, researchers and engineers use it, and so do programmers who write tools for them. For example, you can give the library the description of two atoms and ask how strongly they are linked. The library gives you one number between 0 and 1. The library does not make random numbers and does not use a network. You give it plain lists of numbers, and it gives you plain numbers back.

This page is for people who call the library from C. The library has a header file, `ricemath_qinfo.h`, and a static and a shared library. The C layer has no formulas of its own: for the same inputs each result has the bits of the Rust result, in f64 or f32. The header also works in C++. The library is not in a package registry. You build it from a checkout.

## Install

- **Command:** build from the repository root.
- **Versions:** a C99 compiler and a Rust toolchain of version 1.85 or later.
- **Platforms:** the commands below are for Linux. The no_std build is for ARM Cortex-M firmware.
- **Include line:** `#include "ricemath_qinfo.h"`, with `-I capi/include`.

Get the source with `git clone https://github.com/ricemath/ricemath-qinfo` and open the checkout. Build the static and shared host libraries from the repository root:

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

The header is `capi/include/ricemath_qinfo.h`. You can [read it on GitHub](https://github.com/ricemath/ricemath-qinfo/blob/main/capi/include/ricemath_qinfo.h).

## Quick start

A complete program that gets a result. Save it as `prog.c` and build it as shown in Install.

```c
#include "ricemath_qinfo.h"
#include <stdio.h>

int main(void) {
    /* Two qubits in a Bell state mixed with noise: 4 x 4 density matrix, row-major. */
    rm_qinfo_complex rho[16] = {[0] = {0.4, 0}, [3] = {0.3, 0}, [5] = {0.1, 0},
                                [10] = {0.1, 0}, [12] = {0.3, 0}, [15] = {0.4, 0}};
    rm_qinfo_complex work[64];
    double result;
    int32_t code = rm_qinfo_concurrence(rho, 16, work, 64, &result, NULL);
    if (code != RM_QINFO_OK) {
        printf("error code %d\n", (int)code);
        return 1;
    }
    printf("concurrence = %.6g\n", result);
    return 0;
}
```

```text
concurrence = 0.4
```

A complete program that shows an error. The error detail struct tells which argument is wrong.

```c
#include "ricemath_qinfo.h"
#include <stdio.h>

int main(void) {
    rm_qinfo_complex rho[4] = {{0.5, 0}, {0, 0}, {0, 0}, {0.5, 0}};
    rm_qinfo_error_detail detail;
    double result;
    /* The dimension 0 is wrong: it must be from 1 to 64. */
    int32_t code = rm_qinfo_purity(0, rho, 4, &result, &detail);
    if (code != RM_QINFO_OK) {
        printf("code=%d kind=%s argument=%d field=%s reason=%s\n", (int)code,
               rm_qinfo_error_kind_name(code), (int)(code / 256 - 1), detail.field, detail.reason);
        return 1;
    }
    printf("purity = %.6g\n", result);
    return 0;
}
```

```text
code=257 kind=invalid_input argument=0 field=d reason=must be in 1 ..= MAX_DIM
```

The examples in the function sections are the body of `main` in this frame. The frame defines the short names `cx`, `N`, `OK`, `showr` and `showc`. `OK` stops the program on a non-zero status. `showr` and `showc` print real and complex values.

<!-- example frame -->
```c
#include "ricemath_qinfo.h"
#include <stdio.h>

typedef rm_qinfo_complex cx;
#define N(a) (sizeof(a) / sizeof((a)[0]))
#define OK(call) do { int32_t c_ = (call); if (c_ != RM_QINFO_OK) { printf("code %d\n", (int)c_); return 1; } } while (0)

static void showr(const double *v, size_t n) {
    for (size_t i = 0; i < n; ++i) { printf("%s%.6g", i ? " " : "", v[i]); }
    printf("\n");
}
static void showc(const cx *v, size_t n) {
    for (size_t i = 0; i < n; ++i) { printf("%s(%.6g,%.6g)", i ? " " : "", v[i].re, v[i].im); }
    printf("\n");
}
```

The C99 program is [capi/examples/example.c](https://github.com/ricemath/ricemath-qinfo/blob/main/capi/examples/example.c).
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

## Functions

Each function has one section. The table is the index. In the arguments column, every buffer name expands to `name, name_len` except the fixed `r` and Bloch `result`. Append `detail` to every row. `result` and `count` are pointers. Inputs have exactly the stated lengths. Outputs and `work` need at least the stated capacity. Buffers are complex unless marked real or integer. `work` is scratch and is overwritten. Scalars have no unit unless marked bits. Each name expands to `rm_qinfo_<name>` for `double` and `rm_qinfo_<name>_f32` for `float`.

| Module | Function | Arguments in C order (before `detail`) | Buffer entries | Result |
|---|---|---|---|---|
| eigen | [`hermitian_eigenvalues`](#hermitian_eigenvalues) | `d, a, values, work` | `a: d²; values: d` real; `work: d²` | Ascending eigenvalues |
| eigen | [`hermitian_eigen`](#hermitian_eigen) | `d, a, values, vectors, work` | `a: d²; values: d` real; `vectors, work: d²` each | Eigenvalues and eigenvectors as columns |
| eigen | [`psd_sqrt`](#psd_sqrt) | `d, a, out, work` | `a, out: d²; work: 2d²` | Positive semidefinite square root |
| state | [`density_from_ket`](#density_from_ket) | `d, ket, out` | `ket: d; out: d²` | Density matrix |
| state | [`purity`](#purity) | `d, rho, result` | `rho: d²; result: 1` real | Purity |
| composite | [`kron`](#kron) | `da, a, db, b, out` | `a: da²; b: db²; out: (da db)²` | Kronecker product |
| composite | [`partial_trace`](#partial_trace) | `da, db, keep, rho, out` | `rho: n²; out: da²` keeping A, `db²` keeping B | Reduced matrix |
| ppt | [`partial_transpose`](#partial_transpose) | `da, db, which, rho, out` | `rho, out: n²` | Partial transpose |
| ppt | [`negativity`](#negativity) | `da, db, rho, work, result` | `rho: n²; work: 2n²; result: 1` real | Negativity |
| ppt | [`log_negativity`](#log_negativity) | `da, db, rho, work, result` | `rho: n²; work: 2n²; result: 1` real | Log negativity, bits |
| entropy | [`shannon_entropy`](#shannon_entropy) | `p, result` | `p: nonempty` real; `result: 1` real | Shannon entropy, bits |
| entropy | [`von_neumann_entropy`](#von_neumann_entropy) | `d, rho, work, result` | `rho, work: d²; result: 1` real | von Neumann entropy, bits |
| entropy | [`renyi_entropy`](#renyi_entropy) | `d, alpha, rho, work, result` | `rho, work: d²; result: 1` real | Renyi entropy, bits |
| entropy | [`relative_entropy`](#relative_entropy) | `d, rho, sigma, work, result` | `rho, sigma: d²; work: 3d²; result: 1` real | Relative entropy, bits |
| distance | [`fidelity`](#fidelity) | `d, rho, sigma, work, result` | `rho, sigma: d²; work: 4d²; result: 1` real | Squared Uhlmann fidelity |
| distance | [`trace_distance`](#trace_distance) | `d, rho, sigma, work, result` | `rho, sigma: d²; work: 2d²; result: 1` real | Trace distance |
| distance | [`bures_distance`](#bures_distance) | `d, rho, sigma, work, result` | `rho, sigma: d²; work: 4d²; result: 1` real | Bures distance |
| concurrence | [`concurrence`](#concurrence) | `rho, work, result` | `rho: 16; work: 64; result: 1` real | Two-qubit concurrence |
| concurrence | [`entanglement_of_formation`](#entanglement_of_formation) | `rho, work, result` | `rho: 16; work: 64; result: 1` real | Two-qubit entanglement, bits |
| bloch | [`bloch_vector`](#bloch_vector) | `rho, result` | `rho: 4; result: 3` real (no length) | Bloch coordinates |
| bloch | [`density_from_bloch`](#density_from_bloch) | `r, out` | `r: 3` real (no length); `out: 4` | Qubit density matrix |
| bloch | [`pauli_expectation`](#pauli_expectation) | `paulis, rho, result` | `paulis: q` integer codes, `1 <= q <= 6; rho: (2^q)²; result: 1` real | Pauli string expectation |
| channel | [`qubit_channel_kraus`](#qubit_channel_kraus) | `channel, p, out, count` | `out: 16; count: 1` size_t | Operator count; first `4 * count` entries written |
| channel | [`apply_kraus`](#apply_kraus) | `d, kraus, rho, out, work` | `kraus: nonempty multiple of d²; rho, out, work: d²` | Channel output |
| channel | [`depolarize`](#depolarize) | `d, p, rho, out` | `rho, out: d²` | Depolarized matrix |
| represent | [`choi_from_kraus`](#choi_from_kraus) | `d, kraus, out` | `kraus: nonempty multiple of d²; out: d⁴; d² <= 64` | Choi matrix |
| represent | [`superoperator_from_kraus`](#superoperator_from_kraus) | `d, kraus, out` | `kraus: nonempty multiple of d²; out: d⁴; d² <= 64` | Superoperator |
| represent | [`ptm_from_kraus`](#ptm_from_kraus) | `n_qubits, kraus, out, work` | `1 <= n_qubits <= 3; d = 2^n_qubits; kraus: nonempty multiple of d²; out: d⁴` real; `work: 3d²` | Pauli transfer matrix |
| represent | [`kraus_from_choi`](#kraus_from_choi) | `d, choi, out, work, count` | `choi, out: d⁴; work: 2d⁴; count: 1` size_t; `d² <= 64` | Operator count; first `count * d²` entries written |
| haar | [`haar_state`](#haar_state) | `d, normals, out` | `normals: 2d` real; `out: d` | Haar state |
| haar | [`haar_unitary`](#haar_unitary) | `d, normals, out` | `normals: 2d²` real; `out: d²` | Haar unitary |
| bloch | [`gell_mann_vector`](#gell_mann_vector) | `d, rho, out` | `rho: d²; out: d² - 1` real | Generalized Bloch coordinates, `2 <= d` |
| bloch | [`density_from_gell_mann`](#density_from_gell_mann) | `d, r, out` | `r: d² - 1` real; `out: d²` | Density matrix from Gell-Mann coordinates |
| channel | [`pauli_channel_kraus`](#pauli_channel_kraus) | `px, py, pz, out, count` | `out: 16; count: 1` size_t | Operator count; first `4 * count` entries written |
| channel | [`generalized_amplitude_damping_kraus`](#generalized_amplitude_damping_kraus) | `gamma, p, out, count` | `out: 16; count: 1` size_t | Operator count; first `4 * count` entries written |
| channel | [`process_fidelity`](#process_fidelity) | `d, kraus, target, result` | `kraus: nonempty multiple of d²; target: d²; result: 1` real | Process fidelity |
| channel | [`average_gate_fidelity`](#average_gate_fidelity) | `d, kraus, target, result` | `kraus: nonempty multiple of d²; target: d²; result: 1` real | Average gate fidelity |
| composite | [`partial_trace_multi`](#partial_trace_multi) | `dims, keep, rho, out, count` | `dims: k` size_t; `keep: k` integer codes 0 or 1, at most 64; `rho: n²; out: m²; count: 1` size_t | Output dimension `m` |
| composite | [`permute_subsystems`](#permute_subsystems) | `dims, perm, rho, out` | `dims, perm: k` size_t; `rho, out: n²` | Permuted matrix |
| concurrence | [`concurrence_pure`](#concurrence_pure) | `psi, result` | `psi: 4; result: 1` real | Pure-state concurrence |
| concurrence | [`i_concurrence`](#i_concurrence) | `da, db, psi, result` | `psi: da db; result: 1` real | I-concurrence |
| entropy | [`conditional_entropy`](#conditional_entropy) | `da, db, rho, work, result` | `rho: n²; work: 3n²; result: 1` real | Conditional entropy, bits |
| entropy | [`mutual_information`](#mutual_information) | `da, db, rho, work, result` | `rho: n²; work: 3n²; result: 1` real | Mutual information, bits |
| distance | [`hilbert_schmidt_distance`](#hilbert_schmidt_distance) | `d, rho, sigma, result` | `rho, sigma: d²; result: 1` real | Hilbert-Schmidt distance |
| distance | [`jensen_shannon_divergence`](#jensen_shannon_divergence) | `d, rho, sigma, work, result` | `rho, sigma: d²; work: 2d²; result: 1` real | Jensen-Shannon divergence, bits |
| ppt | [`realign`](#realign) | `da, db, rho, out` | `rho, out: n²` | Realigned matrix |
| ppt | [`ccnr_norm`](#ccnr_norm) | `da, db, rho, work, result` | `rho: n²; work: 2n²; result: 1` real | CCNR norm |
| represent | [`superoperator_from_choi`](#superoperator_from_choi) | `d, choi, out` | `choi, out: d⁴; d² <= 64` | Superoperator |
| represent | [`choi_from_superoperator`](#choi_from_superoperator) | `d, superop, out` | `superop, out: d⁴; d² <= 64` | Choi matrix |
| represent | [`trace_preserving_defect`](#trace_preserving_defect) | `d, choi, result` | `choi: d⁴; result: 1` real | Trace-preserving defect |
| represent | [`unital_defect`](#unital_defect) | `d, choi, result` | `choi: d⁴; result: 1` real | Unital defect |
| represent | [`stinespring_from_kraus`](#stinespring_from_kraus) | `d, kraus, out, count` | `kraus, out: same length, a nonempty multiple of d²; count: 1` size_t | Operator count |
| represent | [`kraus_from_stinespring`](#kraus_from_stinespring) | `d, n, v, out` | `v, out: n d²` | Kraus operators |
| represent | [`complementary_channel`](#complementary_channel) | `d, kraus, rho, out, work, count` | `rho: d²; out: n²; work: kraus length; count: 1` size_t | Output dimension `n`, the operator count |

Hermitian inputs follow the lower-triangle and real-diagonal convention of the core. The C layer adds no normalization or physical-state checks.

Three fixed functions have no `detail` argument and cannot fail: `rm_qinfo_error_kind`, `rm_qinfo_error_kind_name` and `rm_qinfo_version`. They are described in [Errors](#errors).

### `hermitian_eigenvalues`

**In plain words:** Gives you the eigenvalues of a Hermitian table, from small to large. You need it when you want only the numbers and not the directions.

- **Call:**

```c
int32_t rm_qinfo_hermitian_eigenvalues(size_t d, const rm_qinfo_complex *a, size_t a_len, double *values, size_t values_len, rm_qinfo_complex *work, size_t work_len, rm_qinfo_error_detail *detail);
int32_t rm_qinfo_hermitian_eigenvalues_f32(size_t d, const rm_qinfo_complex_f32 *a, size_t a_len, float *values, size_t values_len, rm_qinfo_complex_f32 *work, size_t work_len, rm_qinfo_error_detail *detail);
```

- **Inputs:** the first declaration uses `double` and `rm_qinfo_complex`. The `_f32` declaration has the same arguments with `float` and `rm_qinfo_complex_f32`. Buffer sizes in entries: `a: d²; values: d` real; `work: d²`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | none | the size, from 1 to 64. | - |
| `a` | `const rm_qinfo_complex *` | none | the Hermitian table, `d*d` finite complex numbers, row-major. | Not null. |
| `a_len` | `size_t` | entries | Number of entries in `a` (not bytes). | Exactly the entry count in the buffer size line. |
| `values` | `double *` | none | room for `d` real numbers. | Not null. Writable. |
| `values_len` | `size_t` | entries | Number of entries in `values` (not bytes). | At least the entry count in the buffer size line. |
| `work` | `rm_qinfo_complex * *` | none | Scratch space. The function overwrites it. | Not null. Writable. Size in the buffer size line. |
| `work_len` | `size_t` | entries | Number of entries in `work` (not bytes). | At least the entry count in the buffer size line. |
| `detail` | `rm_qinfo_error_detail * *` | none | Caller-owned error detail, or null. | May be null. Never code 3. |

  `d`: the size, from 1 to 64. `a`: the Hermitian table, `d*d` finite complex numbers, row-major. `values`: room for `d` real numbers. `work`: work space of at least `d*d` entries.

- **Result:** the function returns an `int32_t` status. Zero means success. The `d` eigenvalues, in `values`, from small to large. They have the same unit as the entries of `a`. Real values have no unit. Ascending eigenvalues.
- **Single precision:** `rm_qinfo_hermitian_eigenvalues_f32` does the same work in `float`. Its result has the same kind of unit.
- **Errors:** a non-zero status is `kind + 256 * (position + 1)`. Kind 1 (`RM_QINFO_INVALID_INPUT`) comes when `d` is outside 1 to 64, `a` has the wrong size, has an entry that is not finite, or is not Hermitian, `values` or `work` is too short, or the steps do not converge. Correct the argument at the position in the code. Kind 3 (`RM_QINFO_NULL_POINTER`) comes when a pointer other than `detail` is null, even when its length is zero. Pass a valid pointer. Kind 4 (`RM_QINFO_PANIC`) means a caught panic. Read `detail->reason` for the cause.
- **Example:** the code runs inside the frame that is shown in [Quick start](#quick-start). The text block after it is the real output.

```c
cx rho[4] = {{0.75, 0}, {0.25, 0}, {0.25, 0}, {0.25, 0}};
double v[2];
cx work[4];
OK(rm_qinfo_hermitian_eigenvalues(2, rho, N(rho), v, N(v), work, N(work), NULL));
showr(v, 2);
```

```text
0.146447 0.853553
```

- **Method:** It uses the Jacobi rotation method on the Hermitian table.

### `hermitian_eigen`

**In plain words:** Gives you the eigenvalues and the eigenvectors of a Hermitian table. You need it when you also want the special directions.

- **Call:**

```c
int32_t rm_qinfo_hermitian_eigen(size_t d, const rm_qinfo_complex *a, size_t a_len, double *values, size_t values_len, rm_qinfo_complex *vectors, size_t vectors_len, rm_qinfo_complex *work, size_t work_len, rm_qinfo_error_detail *detail);
int32_t rm_qinfo_hermitian_eigen_f32(size_t d, const rm_qinfo_complex_f32 *a, size_t a_len, float *values, size_t values_len, rm_qinfo_complex_f32 *vectors, size_t vectors_len, rm_qinfo_complex_f32 *work, size_t work_len, rm_qinfo_error_detail *detail);
```

- **Inputs:** the first declaration uses `double` and `rm_qinfo_complex`. The `_f32` declaration has the same arguments with `float` and `rm_qinfo_complex_f32`. Buffer sizes in entries: `a: d²; values: d` real; `vectors, work: d²` each.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | none | the size, from 1 to 64. | - |
| `a` | `const rm_qinfo_complex *` | none | the Hermitian table, `d*d` finite complex numbers. | Not null. |
| `a_len` | `size_t` | entries | Number of entries in `a` (not bytes). | Exactly the entry count in the buffer size line. |
| `values` | `double *` | none | room for `d` real numbers. | Not null. Writable. |
| `values_len` | `size_t` | entries | Number of entries in `values` (not bytes). | At least the entry count in the buffer size line. |
| `vectors` | `rm_qinfo_complex *` | none | room for `d*d` entries. | Not null. Writable. |
| `vectors_len` | `size_t` | entries | Number of entries in `vectors` (not bytes). | At least the entry count in the buffer size line. |
| `work` | `rm_qinfo_complex * *` | none | Scratch space. The function overwrites it. | Not null. Writable. Size in the buffer size line. |
| `work_len` | `size_t` | entries | Number of entries in `work` (not bytes). | At least the entry count in the buffer size line. |
| `detail` | `rm_qinfo_error_detail * *` | none | Caller-owned error detail, or null. | May be null. Never code 3. |

  `d`: the size, from 1 to 64. `a`: the Hermitian table, `d*d` finite complex numbers. `values`: room for `d` real numbers. `vectors`: room for `d*d` entries. `work`: work space of at least `d*d` entries.

- **Result:** the function returns an `int32_t` status. Zero means success. The eigenvalues in `values`, from small to large. The eigenvectors are the columns of `vectors`. Real values have no unit. Eigenvalues and eigenvectors as columns.
- **Single precision:** `rm_qinfo_hermitian_eigen_f32` does the same work in `float`. Its result has the same kind of unit.
- **Errors:** a non-zero status is `kind + 256 * (position + 1)`. Kind 1 (`RM_QINFO_INVALID_INPUT`) comes when `d` is outside 1 to 64, `a` has the wrong size, has an entry that is not finite, or is not Hermitian, one of the output lists is too short, or the steps do not converge. Correct the argument at the position in the code. Kind 3 (`RM_QINFO_NULL_POINTER`) comes when a pointer other than `detail` is null, even when its length is zero. Pass a valid pointer. Kind 4 (`RM_QINFO_PANIC`) means a caught panic. Read `detail->reason` for the cause.
- **Example:** the code runs inside the frame that is shown in [Quick start](#quick-start). The text block after it is the real output.

```c
cx rho[4] = {{0.75, 0}, {0.25, 0}, {0.25, 0}, {0.25, 0}};
double v[2];
cx vec[4], work[4];
OK(rm_qinfo_hermitian_eigen(2, rho, N(rho), v, N(v), vec, N(vec), work, N(work), NULL));
showr(v, 2);
showc(vec, 4);
```

```text
0.146447 0.853553
(-0.382683,0) (0.92388,0) (0.92388,0) (0.382683,0)
```

- **Method:** It uses the Jacobi rotation method and keeps the rotations as the eigenvectors.

### `psd_sqrt`

**In plain words:** Gives you the square root of a table that has no negative eigenvalue. You need it for formulas that use the square root of a state.

- **Call:**

```c
int32_t rm_qinfo_psd_sqrt(size_t d, const rm_qinfo_complex *a, size_t a_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_complex *work, size_t work_len, rm_qinfo_error_detail *detail);
int32_t rm_qinfo_psd_sqrt_f32(size_t d, const rm_qinfo_complex_f32 *a, size_t a_len, rm_qinfo_complex_f32 *out, size_t out_len, rm_qinfo_complex_f32 *work, size_t work_len, rm_qinfo_error_detail *detail);
```

- **Inputs:** the first declaration uses `double` and `rm_qinfo_complex`. The `_f32` declaration has the same arguments with `float` and `rm_qinfo_complex_f32`. Buffer sizes in entries: `a, out: d²; work: 2d²`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | none | the size, from 1 to 64. | - |
| `a` | `const rm_qinfo_complex *` | none | the Hermitian table, `d*d` finite complex numbers, positive semidefinite. | Not null. |
| `a_len` | `size_t` | entries | Number of entries in `a` (not bytes). | Exactly the entry count in the buffer size line. |
| `out` | `rm_qinfo_complex *` | none | room for `d*d` entries. | Not null. Writable. |
| `out_len` | `size_t` | entries | Number of entries in `out` (not bytes). | At least the entry count in the buffer size line. |
| `work` | `rm_qinfo_complex * *` | none | Scratch space. The function overwrites it. | Not null. Writable. Size in the buffer size line. |
| `work_len` | `size_t` | entries | Number of entries in `work` (not bytes). | At least the entry count in the buffer size line. |
| `detail` | `rm_qinfo_error_detail * *` | none | Caller-owned error detail, or null. | May be null. Never code 3. |

  `d`: the size, from 1 to 64. `a`: the Hermitian table, `d*d` finite complex numbers, positive semidefinite. `out`: room for `d*d` entries. `work`: work space of at least `2*d*d` entries.

- **Result:** the function returns an `int32_t` status. Zero means success. The square root table, written into `out`, row-major. Multiplied by itself, it gives `a`. Real values have no unit. Positive semidefinite square root.
- **Single precision:** `rm_qinfo_psd_sqrt_f32` does the same work in `float`. Its result has the same kind of unit.
- **Errors:** a non-zero status is `kind + 256 * (position + 1)`. Kind 1 (`RM_QINFO_INVALID_INPUT`) comes when `d` is outside 1 to 64, `a` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `out` or `work` is too short, or the steps do not converge. Correct the argument at the position in the code. Kind 3 (`RM_QINFO_NULL_POINTER`) comes when a pointer other than `detail` is null, even when its length is zero. Pass a valid pointer. Kind 4 (`RM_QINFO_PANIC`) means a caught panic. Read `detail->reason` for the cause.
- **Example:** the code runs inside the frame that is shown in [Quick start](#quick-start). The text block after it is the real output.

```c
cx rho[4] = {{0.75, 0}, {0.25, 0}, {0.25, 0}, {0.25, 0}};
cx out[4], work[8];
OK(rm_qinfo_psd_sqrt(2, rho, N(rho), out, N(out), work, N(work), NULL));
showc(out, 4);
```

```text
(0.844623,0) (0.191342,0) (0.191342,0) (0.46194,0)
```

- **Method:** It finds the eigenvalues and eigenvectors, and rebuilds the table with the square roots of the eigenvalues.

### `density_from_ket`

**In plain words:** Turns the list of numbers of a pure state into its density matrix. You need it when other functions ask for a density matrix and you have a ket.

- **Call:**

```c
int32_t rm_qinfo_density_from_ket(size_t d, const rm_qinfo_complex *ket, size_t ket_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_error_detail *detail);
int32_t rm_qinfo_density_from_ket_f32(size_t d, const rm_qinfo_complex_f32 *ket, size_t ket_len, rm_qinfo_complex_f32 *out, size_t out_len, rm_qinfo_error_detail *detail);
```

- **Inputs:** the first declaration uses `double` and `rm_qinfo_complex`. The `_f32` declaration has the same arguments with `float` and `rm_qinfo_complex_f32`. Buffer sizes in entries: `ket: d; out: d²`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | none | the dimension, from 1 to 64. | - |
| `ket` | `const rm_qinfo_complex *` | none | exactly `d` finite complex numbers, without units. | Not null. Make the length 1 first if you want trace 1. |
| `ket_len` | `size_t` | entries | Number of entries in `ket` (not bytes). | Exactly the entry count in the buffer size line. |
| `out` | `rm_qinfo_complex *` | none | room for `d*d` entries. | Not null. Writable. |
| `out_len` | `size_t` | entries | Number of entries in `out` (not bytes). | At least the entry count in the buffer size line. |
| `detail` | `rm_qinfo_error_detail * *` | none | Caller-owned error detail, or null. | May be null. Never code 3. |

  `d`: the dimension, from 1 to 64. `ket`: exactly `d` finite complex numbers, without units. Make the length 1 first if you want trace 1. `out`: room for `d*d` entries.

- **Result:** the function returns an `int32_t` status. Zero means success. The density matrix, written into `out`, row-major. Real values have no unit. Density matrix.
- **Single precision:** `rm_qinfo_density_from_ket_f32` does the same work in `float`. Its result has the same kind of unit.
- **Errors:** a non-zero status is `kind + 256 * (position + 1)`. Kind 1 (`RM_QINFO_INVALID_INPUT`) comes when `d` is outside 1 to 64, `ket` does not have `d` entries or has an entry that is not finite, or `out` is too short. Correct the argument at the position in the code. Kind 3 (`RM_QINFO_NULL_POINTER`) comes when a pointer other than `detail` is null, even when its length is zero. Pass a valid pointer. Kind 4 (`RM_QINFO_PANIC`) means a caught panic. Read `detail->reason` for the cause.
- **Example:** the code runs inside the frame that is shown in [Quick start](#quick-start). The text block after it is the real output.

```c
cx ket[2] = {{0.6, 0}, {0, 0.8}};
cx out[4];
OK(rm_qinfo_density_from_ket(2, ket, N(ket), out, N(out), NULL));
showc(out, 4);
```

```text
(0.36,0) (0,-0.48) (0,0.48) (0.64,0)
```

- **Method:** It multiplies the ket by its own conjugate, entry by entry.

### `purity`

**In plain words:** Tells you how pure a state is. 1 means that you know the state exactly. You need it as a quick check of how much noise a state has.

- **Call:**

```c
int32_t rm_qinfo_purity(size_t d, const rm_qinfo_complex *rho, size_t rho_len, double *result, rm_qinfo_error_detail *detail);
int32_t rm_qinfo_purity_f32(size_t d, const rm_qinfo_complex_f32 *rho, size_t rho_len, float *result, rm_qinfo_error_detail *detail);
```

- **Inputs:** the first declaration uses `double` and `rm_qinfo_complex`. The `_f32` declaration has the same arguments with `float` and `rm_qinfo_complex_f32`. Buffer sizes in entries: `rho: d²; result: 1` real.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | none | the dimension, from 1 to 64. | - |
| `rho` | `const rm_qinfo_complex *` | none | the density matrix, `d*d` finite complex numbers, Hermitian, without units. | Not null. |
| `rho_len` | `size_t` | entries | Number of entries in `rho` (not bytes). | Exactly the entry count in the buffer size line. |
| `result` | `double * *` | none | Output: one value, written only on code 0. | Not null. Writable. Must not overlap another buffer. |
| `detail` | `rm_qinfo_error_detail * *` | none | Caller-owned error detail, or null. | May be null. Never code 3. |

  `d`: the dimension, from 1 to 64. `rho`: the density matrix, `d*d` finite complex numbers, Hermitian, without units.

- **Result:** the function returns an `int32_t` status. Zero means success. One real number. For a normal state it is from 1 divided by `d` up to 1. Real values have no unit. Purity.
- **Single precision:** `rm_qinfo_purity_f32` does the same work in `float`. Its result has the same kind of unit.
- **Errors:** a non-zero status is `kind + 256 * (position + 1)`. Kind 1 (`RM_QINFO_INVALID_INPUT`) comes when `d` is outside 1 to 64, or `rho` has the wrong size, has an entry that is not finite, or is not Hermitian. Correct the argument at the position in the code. Kind 3 (`RM_QINFO_NULL_POINTER`) comes when a pointer other than `detail` is null, even when its length is zero. Pass a valid pointer. Kind 4 (`RM_QINFO_PANIC`) means a caught panic. Read `detail->reason` for the cause.
- **Example:** the code runs inside the frame that is shown in [Quick start](#quick-start). The text block after it is the real output.

```c
cx rho[4] = {{0.75, 0}, {0.25, 0}, {0.25, 0}, {0.25, 0}};
double r;
OK(rm_qinfo_purity(2, rho, N(rho), &r, NULL));
showr(&r, 1);
```

```text
0.75
```

- **Method:** It takes the trace of `rho` times `rho`.

### `kron`

**In plain words:** Joins two systems into one bigger system. You need it to describe two qubits when you know each qubit alone.

- **Call:**

```c
int32_t rm_qinfo_kron(size_t da, const rm_qinfo_complex *a, size_t a_len, size_t db, const rm_qinfo_complex *b, size_t b_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_error_detail *detail);
int32_t rm_qinfo_kron_f32(size_t da, const rm_qinfo_complex_f32 *a, size_t a_len, size_t db, const rm_qinfo_complex_f32 *b, size_t b_len, rm_qinfo_complex_f32 *out, size_t out_len, rm_qinfo_error_detail *detail);
```

- **Inputs:** the first declaration uses `double` and `rm_qinfo_complex`. The `_f32` declaration has the same arguments with `float` and `rm_qinfo_complex_f32`. Buffer sizes in entries: `a: da²; b: db²; out: (da db)²`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `da` | `size_t` | none | the sizes of the two tables, at least 1, with `da*db` at most 64. | A qubit has size 2. |
| `a` | `const rm_qinfo_complex *` | none | the two tables, row-major, finite. | Not null. |
| `a_len` | `size_t` | entries | Number of entries in `a` (not bytes). | Exactly the entry count in the buffer size line. |
| `db` | `size_t` | none | the sizes of the two tables, at least 1, with `da*db` at most 64. | A qubit has size 2. |
| `b` | `const rm_qinfo_complex *` | none | the two tables, row-major, finite. | Not null. |
| `b_len` | `size_t` | entries | Number of entries in `b` (not bytes). | Exactly the entry count in the buffer size line. |
| `out` | `rm_qinfo_complex *` | none | room for `(da*db)` squared entries. | Not null. Writable. |
| `out_len` | `size_t` | entries | Number of entries in `out` (not bytes). | At least the entry count in the buffer size line. |
| `detail` | `rm_qinfo_error_detail * *` | none | Caller-owned error detail, or null. | May be null. Never code 3. |

  `da`, `db`: the sizes of the two tables, at least 1, with `da*db` at most 64. A qubit has size 2. `a`, `b`: the two tables, row-major, finite. `out`: room for `(da*db)` squared entries.

- **Result:** the function returns an `int32_t` status. Zero means success. The joint table, written into `out`, row-major. The first system is the most significant. Real values have no unit. Kronecker product.
- **Single precision:** `rm_qinfo_kron_f32` does the same work in `float`. Its result has the same kind of unit.
- **Errors:** a non-zero status is `kind + 256 * (position + 1)`. Kind 1 (`RM_QINFO_INVALID_INPUT`) comes when `da` or `db` is outside its range, `a` or `b` has the wrong size or an entry that is not finite, or `out` is too short. Correct the argument at the position in the code. Kind 3 (`RM_QINFO_NULL_POINTER`) comes when a pointer other than `detail` is null, even when its length is zero. Pass a valid pointer. Kind 4 (`RM_QINFO_PANIC`) means a caught panic. Read `detail->reason` for the cause.
- **Example:** the code runs inside the frame that is shown in [Quick start](#quick-start). The text block after it is the real output.

```c
cx id[4] = {{1, 0}, {0, 0}, {0, 0}, {1, 0}};
cx x[4] = {{0, 0}, {1, 0}, {1, 0}, {0, 0}};
cx out[16];
OK(rm_qinfo_kron(2, id, N(id), 2, x, N(x), out, N(out), NULL));
showc(out, 16);
```

```text
(0,0) (1,0) (0,0) (0,0) (1,0) (0,0) (0,0) (0,0) (0,0) (0,0) (0,0) (1,0) (0,0) (0,0) (1,0) (0,0)
```

- **Method:** It multiplies each entry of `a` by the whole table `b`.

### `partial_trace`

**In plain words:** Cuts one part away from a two-part system and keeps the other. You need it to ask what the state of one part is when you ignore the other.

- **Call:**

```c
int32_t rm_qinfo_partial_trace(size_t da, size_t db, int32_t keep, const rm_qinfo_complex *rho, size_t rho_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_error_detail *detail);
int32_t rm_qinfo_partial_trace_f32(size_t da, size_t db, int32_t keep, const rm_qinfo_complex_f32 *rho, size_t rho_len, rm_qinfo_complex_f32 *out, size_t out_len, rm_qinfo_error_detail *detail);
```

- **Inputs:** the first declaration uses `double` and `rm_qinfo_complex`. The `_f32` declaration has the same arguments with `float` and `rm_qinfo_complex_f32`. Buffer sizes in entries: `rho: n²; out: da²` keeping A, `db²` keeping B.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `da` | `size_t` | none | the sizes of part A and part B, at least 1, with `da*db` at most 64. | - |
| `db` | `size_t` | none | the sizes of part A and part B, at least 1, with `da*db` at most 64. | - |
| `keep` | `int32_t` | code | the part to keep (A or B). | - |
| `rho` | `const rm_qinfo_complex *` | none | the joint table, `(da*db)` squared finite complex numbers. | Not null. |
| `rho_len` | `size_t` | entries | Number of entries in `rho` (not bytes). | Exactly the entry count in the buffer size line. |
| `out` | `rm_qinfo_complex *` | none | room for the kept table. | Not null. Writable. |
| `out_len` | `size_t` | entries | Number of entries in `out` (not bytes). | At least the entry count in the buffer size line. |
| `detail` | `rm_qinfo_error_detail * *` | none | Caller-owned error detail, or null. | May be null. Never code 3. |

  `da`, `db`: the sizes of part A and part B, at least 1, with `da*db` at most 64. `keep`: the part to keep (A or B). `rho`: the joint table, `(da*db)` squared finite complex numbers. `out`: room for the kept table.

- **Result:** the function returns an `int32_t` status. Zero means success. The table of the kept part, written into `out`, row-major. Real values have no unit. Reduced matrix.
- **Single precision:** `rm_qinfo_partial_trace_f32` does the same work in `float`. Its result has the same kind of unit.
- **Errors:** a non-zero status is `kind + 256 * (position + 1)`. Kind 1 (`RM_QINFO_INVALID_INPUT`) comes when `da` or `db` is outside its range, `rho` has the wrong size or an entry that is not finite, or `out` is too short. Correct the argument at the position in the code. Kind 3 (`RM_QINFO_NULL_POINTER`) comes when a pointer other than `detail` is null, even when its length is zero. Pass a valid pointer. Kind 4 (`RM_QINFO_PANIC`) means a caught panic. Read `detail->reason` for the cause.
- **Example:** the code runs inside the frame that is shown in [Quick start](#quick-start). The text block after it is the real output.

```c
cx w[16] = {[0] = {0.4, 0}, [3] = {0.3, 0}, [5] = {0.1, 0}, [10] = {0.1, 0}, [12] = {0.3, 0}, [15] = {0.4, 0}};
cx out[4];
OK(rm_qinfo_partial_trace(2, 2, RM_QINFO_SUBSYSTEM_B, w, N(w), out, N(out), NULL));
showc(out, 4);
```

```text
(0.5,0) (0,0) (0,0) (0.5,0)
```

- **Method:** It sums the entries that have the same position in the part that you drop.

### `partial_transpose`

**In plain words:** Flips one part of a two-part state and keeps the other. You need it as the first step of a test for entanglement.

- **Call:**

```c
int32_t rm_qinfo_partial_transpose(size_t da, size_t db, int32_t which, const rm_qinfo_complex *rho, size_t rho_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_error_detail *detail);
int32_t rm_qinfo_partial_transpose_f32(size_t da, size_t db, int32_t which, const rm_qinfo_complex_f32 *rho, size_t rho_len, rm_qinfo_complex_f32 *out, size_t out_len, rm_qinfo_error_detail *detail);
```

- **Inputs:** the first declaration uses `double` and `rm_qinfo_complex`. The `_f32` declaration has the same arguments with `float` and `rm_qinfo_complex_f32`. Buffer sizes in entries: `rho, out: n²`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `da` | `size_t` | none | the sizes of part A and part B, at least 1, with `da*db` at most 64. | - |
| `db` | `size_t` | none | the sizes of part A and part B, at least 1, with `da*db` at most 64. | - |
| `which` | `int32_t` | code | the part to flip (A or B). | - |
| `rho` | `const rm_qinfo_complex *` | none | the joint table, `(da*db)` squared finite complex numbers. | Not null. |
| `rho_len` | `size_t` | entries | Number of entries in `rho` (not bytes). | Exactly the entry count in the buffer size line. |
| `out` | `rm_qinfo_complex *` | none | room for the same number of entries. | Not null. Writable. |
| `out_len` | `size_t` | entries | Number of entries in `out` (not bytes). | At least the entry count in the buffer size line. |
| `detail` | `rm_qinfo_error_detail * *` | none | Caller-owned error detail, or null. | May be null. Never code 3. |

  `da`, `db`: the sizes of part A and part B, at least 1, with `da*db` at most 64. `which`: the part to flip (A or B). `rho`: the joint table, `(da*db)` squared finite complex numbers. `out`: room for the same number of entries.

- **Result:** the function returns an `int32_t` status. Zero means success. The flipped table, written into `out`, row-major. Real values have no unit. Partial transpose.
- **Single precision:** `rm_qinfo_partial_transpose_f32` does the same work in `float`. Its result has the same kind of unit.
- **Errors:** a non-zero status is `kind + 256 * (position + 1)`. Kind 1 (`RM_QINFO_INVALID_INPUT`) comes when `da` or `db` is outside its range, `rho` has the wrong size or an entry that is not finite, or `out` is too short. Correct the argument at the position in the code. Kind 3 (`RM_QINFO_NULL_POINTER`) comes when a pointer other than `detail` is null, even when its length is zero. Pass a valid pointer. Kind 4 (`RM_QINFO_PANIC`) means a caught panic. Read `detail->reason` for the cause.
- **Example:** the code runs inside the frame that is shown in [Quick start](#quick-start). The text block after it is the real output.

```c
cx w[16] = {[0] = {0.4, 0}, [3] = {0.3, 0}, [5] = {0.1, 0}, [10] = {0.1, 0}, [12] = {0.3, 0}, [15] = {0.4, 0}};
cx out[16];
OK(rm_qinfo_partial_transpose(2, 2, RM_QINFO_SUBSYSTEM_B, w, N(w), out, N(out), NULL));
showc(out, 16);
```

```text
(0.4,0) (0,0) (0,0) (0,0) (0,0) (0.1,0) (0.3,0) (0,0) (0,0) (0.3,0) (0.1,0) (0,0) (0,0) (0,0) (0,0) (0.4,0)
```

- **Method:** It swaps the row and column positions inside the chosen part.

### `negativity`

**In plain words:** Tells you how entangled two parts are, for parts of any size. You need it when the concurrence does not apply, for example for two parts that are larger than a qubit.

- **Call:**

```c
int32_t rm_qinfo_negativity(size_t da, size_t db, const rm_qinfo_complex *rho, size_t rho_len, rm_qinfo_complex *work, size_t work_len, double *result, rm_qinfo_error_detail *detail);
int32_t rm_qinfo_negativity_f32(size_t da, size_t db, const rm_qinfo_complex_f32 *rho, size_t rho_len, rm_qinfo_complex_f32 *work, size_t work_len, float *result, rm_qinfo_error_detail *detail);
```

- **Inputs:** the first declaration uses `double` and `rm_qinfo_complex`. The `_f32` declaration has the same arguments with `float` and `rm_qinfo_complex_f32`. Buffer sizes in entries: `rho: n²; work: 2n²; result: 1` real.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `da` | `size_t` | none | the sizes of the two parts, at least 1, with `da*db` at most 64. | - |
| `db` | `size_t` | none | the sizes of the two parts, at least 1, with `da*db` at most 64. | - |
| `rho` | `const rm_qinfo_complex *` | none | the joint density matrix, finite and Hermitian, without units. | Not null. |
| `rho_len` | `size_t` | entries | Number of entries in `rho` (not bytes). | Exactly the entry count in the buffer size line. |
| `work` | `rm_qinfo_complex * *` | none | Scratch space. The function overwrites it. | Not null. Writable. Size in the buffer size line. |
| `work_len` | `size_t` | entries | Number of entries in `work` (not bytes). | At least the entry count in the buffer size line. |
| `result` | `double * *` | none | Output: one value, written only on code 0. | Not null. Writable. Must not overlap another buffer. |
| `detail` | `rm_qinfo_error_detail * *` | none | Caller-owned error detail, or null. | May be null. Never code 3. |

  `da`, `db`: the sizes of the two parts, at least 1, with `da*db` at most 64. `rho`: the joint density matrix, finite and Hermitian, without units. `work`: work space of at least `2*(da*db)` squared entries.

- **Result:** the function returns an `int32_t` status. Zero means success. One real number, 0 or more, without units. 0 means that the test finds no entanglement. Real values have no unit. Negativity.
- **Single precision:** `rm_qinfo_negativity_f32` does the same work in `float`. Its result has the same kind of unit.
- **Errors:** a non-zero status is `kind + 256 * (position + 1)`. Kind 1 (`RM_QINFO_INVALID_INPUT`) comes when a size is outside its range, `rho` has the wrong size, has an entry that is not finite, or is not Hermitian, `work` is too short, or the eigenvalue steps do not converge. Correct the argument at the position in the code. Kind 3 (`RM_QINFO_NULL_POINTER`) comes when a pointer other than `detail` is null, even when its length is zero. Pass a valid pointer. Kind 4 (`RM_QINFO_PANIC`) means a caught panic. Read `detail->reason` for the cause.
- **Example:** the code runs inside the frame that is shown in [Quick start](#quick-start). The text block after it is the real output.

```c
cx w[16] = {[0] = {0.4, 0}, [3] = {0.3, 0}, [5] = {0.1, 0}, [10] = {0.1, 0}, [12] = {0.3, 0}, [15] = {0.4, 0}};
cx work[32];
double r;
OK(rm_qinfo_negativity(2, 2, w, N(w), work, N(work), &r, NULL));
showr(&r, 1);
```

```text
0.2
```

- **Method:** It sums the sizes of the negative eigenvalues of the partial transpose.

### `log_negativity`

**In plain words:** Tells you the entanglement of two parts as a number of bits. You need it when you want a measure that adds up for independent pairs.

- **Call:**

```c
int32_t rm_qinfo_log_negativity(size_t da, size_t db, const rm_qinfo_complex *rho, size_t rho_len, rm_qinfo_complex *work, size_t work_len, double *result, rm_qinfo_error_detail *detail);
int32_t rm_qinfo_log_negativity_f32(size_t da, size_t db, const rm_qinfo_complex_f32 *rho, size_t rho_len, rm_qinfo_complex_f32 *work, size_t work_len, float *result, rm_qinfo_error_detail *detail);
```

- **Inputs:** the first declaration uses `double` and `rm_qinfo_complex`. The `_f32` declaration has the same arguments with `float` and `rm_qinfo_complex_f32`. Buffer sizes in entries: `rho: n²; work: 2n²; result: 1` real.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `da` | `size_t` | none | See the description above. | - |
| `db` | `size_t` | none | See the description above. | - |
| `rho` | `const rm_qinfo_complex *` | none | See the description above. | Not null. |
| `rho_len` | `size_t` | entries | Number of entries in `rho` (not bytes). | Exactly the entry count in the buffer size line. |
| `work` | `rm_qinfo_complex * *` | none | Scratch space. The function overwrites it. | Not null. Writable. Size in the buffer size line. |
| `work_len` | `size_t` | entries | Number of entries in `work` (not bytes). | At least the entry count in the buffer size line. |
| `result` | `double * *` | bits | Output: one value, written only on code 0. | Not null. Writable. Must not overlap another buffer. |
| `detail` | `rm_qinfo_error_detail * *` | none | Caller-owned error detail, or null. | May be null. Never code 3. |

  The same as `negativity`: `da`, `db`, `rho` and `work`.

- **Result:** the function returns an `int32_t` status. Zero means success. One real number, 0 or more, in bits. Real values have bits. Log negativity, bits.
- **Single precision:** `rm_qinfo_log_negativity_f32` does the same work in `float`. Its result has the same kind of unit.
- **Errors:** a non-zero status is `kind + 256 * (position + 1)`. Kind 1 (`RM_QINFO_INVALID_INPUT`) comes when the same inputs are wrong as for `negativity`, or when the total size of all eigenvalues is zero. Correct the argument at the position in the code. Kind 3 (`RM_QINFO_NULL_POINTER`) comes when a pointer other than `detail` is null, even when its length is zero. Pass a valid pointer. Kind 4 (`RM_QINFO_PANIC`) means a caught panic. Read `detail->reason` for the cause.
- **Example:** the code runs inside the frame that is shown in [Quick start](#quick-start). The text block after it is the real output.

```c
cx w[16] = {[0] = {0.4, 0}, [3] = {0.3, 0}, [5] = {0.1, 0}, [10] = {0.1, 0}, [12] = {0.3, 0}, [15] = {0.4, 0}};
cx work[32];
double r;
OK(rm_qinfo_log_negativity(2, 2, w, N(w), work, N(work), &r, NULL));
showr(&r, 1);
```

```text
0.485427
```

- **Method:** It takes the base-2 logarithm of the sum of the sizes of the eigenvalues of the partial transpose.

### `shannon_entropy`

**In plain words:** Tells you how uncertain a set of chances is. You need it for ordinary chances, for example the results of a measurement.

- **Call:**

```c
int32_t rm_qinfo_shannon_entropy(const double *p, size_t p_len, double *result, rm_qinfo_error_detail *detail);
int32_t rm_qinfo_shannon_entropy_f32(const float *p, size_t p_len, float *result, rm_qinfo_error_detail *detail);
```

- **Inputs:** the first declaration uses `double` and `rm_qinfo_complex`. The `_f32` declaration has the same arguments with `float` and `rm_qinfo_complex_f32`. Buffer sizes in entries: `p: nonempty` real; `result: 1` real.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `const double *` | none | a list of chances, finite, not negative, without units. | Not null. The list must not be empty. They should add up to 1, but the function does not check this. |
| `p_len` | `size_t` | entries | Number of entries in `p` (not bytes). | Exactly the entry count in the buffer size line. |
| `result` | `double * *` | bits | Output: one value, written only on code 0. | Not null. Writable. Must not overlap another buffer. |
| `detail` | `rm_qinfo_error_detail * *` | none | Caller-owned error detail, or null. | May be null. Never code 3. |

  `p`: a list of chances, finite, not negative, without units. The list must not be empty. They should add up to 1, but the function does not check this.

- **Result:** the function returns an `int32_t` status. Zero means success. One real number, 0 or more, in bits. Real values have bits. Shannon entropy, bits.
- **Single precision:** `rm_qinfo_shannon_entropy_f32` does the same work in `float`. Its result has the same kind of unit.
- **Errors:** a non-zero status is `kind + 256 * (position + 1)`. Kind 1 (`RM_QINFO_INVALID_INPUT`) comes when `p` is empty, has an entry that is not finite, or has a negative entry. Correct the argument at the position in the code. Kind 3 (`RM_QINFO_NULL_POINTER`) comes when a pointer other than `detail` is null, even when its length is zero. Pass a valid pointer. Kind 4 (`RM_QINFO_PANIC`) means a caught panic. Read `detail->reason` for the cause.
- **Example:** the code runs inside the frame that is shown in [Quick start](#quick-start). The text block after it is the real output.

```c
double p[4] = {0.5, 0.25, 0.125, 0.125};
double r;
OK(rm_qinfo_shannon_entropy(p, N(p), &r, NULL));
showr(&r, 1);
```

```text
1.75
```

- **Method:** It sums minus each chance times the base-2 logarithm of the chance, and skips the zeros.

### `von_neumann_entropy`

**In plain words:** Tells you how mixed a quantum state is. 0 means that you know the state exactly. You need it to measure how much information a state lacks.

- **Call:**

```c
int32_t rm_qinfo_von_neumann_entropy(size_t d, const rm_qinfo_complex *rho, size_t rho_len, rm_qinfo_complex *work, size_t work_len, double *result, rm_qinfo_error_detail *detail);
int32_t rm_qinfo_von_neumann_entropy_f32(size_t d, const rm_qinfo_complex_f32 *rho, size_t rho_len, rm_qinfo_complex_f32 *work, size_t work_len, float *result, rm_qinfo_error_detail *detail);
```

- **Inputs:** the first declaration uses `double` and `rm_qinfo_complex`. The `_f32` declaration has the same arguments with `float` and `rm_qinfo_complex_f32`. Buffer sizes in entries: `rho, work: d²; result: 1` real.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | none | the size, from 1 to 64. | - |
| `rho` | `const rm_qinfo_complex *` | none | the density matrix, `d*d` finite complex numbers, Hermitian, without units. | Not null. |
| `rho_len` | `size_t` | entries | Number of entries in `rho` (not bytes). | Exactly the entry count in the buffer size line. |
| `work` | `rm_qinfo_complex * *` | none | Scratch space. The function overwrites it. | Not null. Writable. Size in the buffer size line. |
| `work_len` | `size_t` | entries | Number of entries in `work` (not bytes). | At least the entry count in the buffer size line. |
| `result` | `double * *` | bits | Output: one value, written only on code 0. | Not null. Writable. Must not overlap another buffer. |
| `detail` | `rm_qinfo_error_detail * *` | none | Caller-owned error detail, or null. | May be null. Never code 3. |

  `d`: the size, from 1 to 64. `rho`: the density matrix, `d*d` finite complex numbers, Hermitian, without units. `work`: work space of at least `d*d` entries.

- **Result:** the function returns an `int32_t` status. Zero means success. One real number, 0 or more, in bits. Real values have bits. von Neumann entropy, bits.
- **Single precision:** `rm_qinfo_von_neumann_entropy_f32` does the same work in `float`. Its result has the same kind of unit.
- **Errors:** a non-zero status is `kind + 256 * (position + 1)`. Kind 1 (`RM_QINFO_INVALID_INPUT`) comes when `d` is outside 1 to 64, `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the steps do not converge. Correct the argument at the position in the code. Kind 3 (`RM_QINFO_NULL_POINTER`) comes when a pointer other than `detail` is null, even when its length is zero. Pass a valid pointer. Kind 4 (`RM_QINFO_PANIC`) means a caught panic. Read `detail->reason` for the cause.
- **Example:** the code runs inside the frame that is shown in [Quick start](#quick-start). The text block after it is the real output.

```c
cx rho[4] = {{0.75, 0}, {0.25, 0}, {0.25, 0}, {0.25, 0}};
cx work[4];
double r;
OK(rm_qinfo_von_neumann_entropy(2, rho, N(rho), work, N(work), &r, NULL));
showr(&r, 1);
```

```text
0.600876
```

- **Method:** It finds the eigenvalues and takes their Shannon entropy.

### `renyi_entropy`

**In plain words:** Tells you how mixed a state is, with a setting that you choose. A high setting looks at the biggest eigenvalues. A low setting looks at all of them. You need it when one number is not enough.

- **Call:**

```c
int32_t rm_qinfo_renyi_entropy(size_t d, double alpha, const rm_qinfo_complex *rho, size_t rho_len, rm_qinfo_complex *work, size_t work_len, double *result, rm_qinfo_error_detail *detail);
int32_t rm_qinfo_renyi_entropy_f32(size_t d, float alpha, const rm_qinfo_complex_f32 *rho, size_t rho_len, rm_qinfo_complex_f32 *work, size_t work_len, float *result, rm_qinfo_error_detail *detail);
```

- **Inputs:** the first declaration uses `double` and `rm_qinfo_complex`. The `_f32` declaration has the same arguments with `float` and `rm_qinfo_complex_f32`. Buffer sizes in entries: `rho, work: d²; result: 1` real.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | none | the size, from 1 to 64. | - |
| `alpha` | `double` | none | the setting, finite and more than 0, without units. | - |
| `rho` | `const rm_qinfo_complex *` | none | the density matrix, `d*d` finite complex numbers, Hermitian. | Not null. |
| `rho_len` | `size_t` | entries | Number of entries in `rho` (not bytes). | Exactly the entry count in the buffer size line. |
| `work` | `rm_qinfo_complex * *` | none | Scratch space. The function overwrites it. | Not null. Writable. Size in the buffer size line. |
| `work_len` | `size_t` | entries | Number of entries in `work` (not bytes). | At least the entry count in the buffer size line. |
| `result` | `double * *` | bits | Output: one value, written only on code 0. | Not null. Writable. Must not overlap another buffer. |
| `detail` | `rm_qinfo_error_detail * *` | none | Caller-owned error detail, or null. | May be null. Never code 3. |

  `d`: the size, from 1 to 64. `alpha`: the setting, finite and more than 0, without units. `rho`: the density matrix, `d*d` finite complex numbers, Hermitian. `work`: work space of at least `d*d` entries.

- **Result:** the function returns an `int32_t` status. Zero means success. One real number, 0 or more, in bits. For `alpha` = 1 it is the von Neumann entropy. Real values have bits. Renyi entropy, bits.
- **Single precision:** `rm_qinfo_renyi_entropy_f32` does the same work in `float`. Its result has the same kind of unit.
- **Errors:** a non-zero status is `kind + 256 * (position + 1)`. Kind 1 (`RM_QINFO_INVALID_INPUT`) comes when `d` is outside 1 to 64, `alpha` is not finite or is 0 or less, `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the steps do not converge. Correct the argument at the position in the code. Kind 3 (`RM_QINFO_NULL_POINTER`) comes when a pointer other than `detail` is null, even when its length is zero. Pass a valid pointer. Kind 4 (`RM_QINFO_PANIC`) means a caught panic. Read `detail->reason` for the cause.
- **Example:** the code runs inside the frame that is shown in [Quick start](#quick-start). The text block after it is the real output.

```c
cx rho[4] = {{0.75, 0}, {0.25, 0}, {0.25, 0}, {0.25, 0}};
cx work[4];
double r;
OK(rm_qinfo_renyi_entropy(2, 2.0, rho, N(rho), work, N(work), &r, NULL));
showr(&r, 1);
```

```text
0.415037
```

- **Method:** It takes the base-2 logarithm of the sum of the eigenvalues to the power `alpha`, and divides by 1 - `alpha`.

### `relative_entropy`

**In plain words:** Tells you how bad it is to take one state for another. You need it to compare a real state with a model of it. The order of the two states matters.

- **Call:**

```c
int32_t rm_qinfo_relative_entropy(size_t d, const rm_qinfo_complex *rho, size_t rho_len, const rm_qinfo_complex *sigma, size_t sigma_len, rm_qinfo_complex *work, size_t work_len, double *result, rm_qinfo_error_detail *detail);
int32_t rm_qinfo_relative_entropy_f32(size_t d, const rm_qinfo_complex_f32 *rho, size_t rho_len, const rm_qinfo_complex_f32 *sigma, size_t sigma_len, rm_qinfo_complex_f32 *work, size_t work_len, float *result, rm_qinfo_error_detail *detail);
```

- **Inputs:** the first declaration uses `double` and `rm_qinfo_complex`. The `_f32` declaration has the same arguments with `float` and `rm_qinfo_complex_f32`. Buffer sizes in entries: `rho, sigma: d²; work: 3d²; result: 1` real.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | none | the size, from 1 to 64. | - |
| `rho` | `const rm_qinfo_complex *` | none | two density matrices, `d*d` finite complex numbers each, Hermitian, without units. | Not null. |
| `rho_len` | `size_t` | entries | Number of entries in `rho` (not bytes). | Exactly the entry count in the buffer size line. |
| `sigma` | `const rm_qinfo_complex *` | none | two density matrices, `d*d` finite complex numbers each, Hermitian, without units. | Not null. |
| `sigma_len` | `size_t` | entries | Number of entries in `sigma` (not bytes). | Exactly the entry count in the buffer size line. |
| `work` | `rm_qinfo_complex * *` | none | Scratch space. The function overwrites it. | Not null. Writable. Size in the buffer size line. |
| `work_len` | `size_t` | entries | Number of entries in `work` (not bytes). | At least the entry count in the buffer size line. |
| `result` | `double * *` | bits | Output: one value, written only on code 0. | Not null. Writable. Must not overlap another buffer. |
| `detail` | `rm_qinfo_error_detail * *` | none | Caller-owned error detail, or null. | May be null. Never code 3. |

  `d`: the size, from 1 to 64. `rho`, `sigma`: two density matrices, `d*d` finite complex numbers each, Hermitian, without units. `work`: work space of at least `3*d*d` entries.

- **Result:** the function returns an `int32_t` status. Zero means success. One real number, 0 or more, in bits. It can be infinite when `rho` has weight where `sigma` has none. Real values have bits. Relative entropy, bits.
- **Single precision:** `rm_qinfo_relative_entropy_f32` does the same work in `float`. Its result has the same kind of unit.
- **Errors:** a non-zero status is `kind + 256 * (position + 1)`. Kind 1 (`RM_QINFO_INVALID_INPUT`) comes when `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the steps do not converge. Correct the argument at the position in the code. Kind 3 (`RM_QINFO_NULL_POINTER`) comes when a pointer other than `detail` is null, even when its length is zero. Pass a valid pointer. Kind 4 (`RM_QINFO_PANIC`) means a caught panic. Read `detail->reason` for the cause.
- **Example:** the code runs inside the frame that is shown in [Quick start](#quick-start). The text block after it is the real output.

```c
cx rho[4] = {{0.75, 0}, {0.25, 0}, {0.25, 0}, {0.25, 0}};
cx sig[4] = {{0.5, 0}, {0, 0}, {0, 0}, {0.5, 0}};
cx work[12];
double r;
OK(rm_qinfo_relative_entropy(2, rho, N(rho), sig, N(sig), work, N(work), &r, NULL));
showr(&r, 1);
```

```text
0.399124
```

- **Method:** It finds the eigenvalues and eigenvectors of both tables and sums `rho` times the difference of the logarithms.

### `fidelity`

**In plain words:** Tells you how much two states look alike. You need it to compare the state that you made with the state that you wanted.

- **Call:**

```c
int32_t rm_qinfo_fidelity(size_t d, const rm_qinfo_complex *rho, size_t rho_len, const rm_qinfo_complex *sigma, size_t sigma_len, rm_qinfo_complex *work, size_t work_len, double *result, rm_qinfo_error_detail *detail);
int32_t rm_qinfo_fidelity_f32(size_t d, const rm_qinfo_complex_f32 *rho, size_t rho_len, const rm_qinfo_complex_f32 *sigma, size_t sigma_len, rm_qinfo_complex_f32 *work, size_t work_len, float *result, rm_qinfo_error_detail *detail);
```

- **Inputs:** the first declaration uses `double` and `rm_qinfo_complex`. The `_f32` declaration has the same arguments with `float` and `rm_qinfo_complex_f32`. Buffer sizes in entries: `rho, sigma: d²; work: 4d²; result: 1` real.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | none | the dimension, from 1 to 64. | - |
| `rho` | `const rm_qinfo_complex *` | none | two density matrices, `d*d` complex numbers each, finite, Hermitian and positive semidefinite, without units. | Not null. |
| `rho_len` | `size_t` | entries | Number of entries in `rho` (not bytes). | Exactly the entry count in the buffer size line. |
| `sigma` | `const rm_qinfo_complex *` | none | two density matrices, `d*d` complex numbers each, finite, Hermitian and positive semidefinite, without units. | Not null. |
| `sigma_len` | `size_t` | entries | Number of entries in `sigma` (not bytes). | Exactly the entry count in the buffer size line. |
| `work` | `rm_qinfo_complex * *` | none | Scratch space. The function overwrites it. | Not null. Writable. Size in the buffer size line. |
| `work_len` | `size_t` | entries | Number of entries in `work` (not bytes). | At least the entry count in the buffer size line. |
| `result` | `double * *` | none | Output: one value, written only on code 0. | Not null. Writable. Must not overlap another buffer. |
| `detail` | `rm_qinfo_error_detail * *` | none | Caller-owned error detail, or null. | May be null. Never code 3. |

  `d`: the dimension, from 1 to 64. `rho`, `sigma`: two density matrices, `d*d` complex numbers each, finite, Hermitian and positive semidefinite, without units. `work`: work space of at least `4*d*d` entries.

- **Result:** the function returns an `int32_t` status. Zero means success. One real number from 0 to 1. 1 means that the states are equal. Real values have no unit. Squared Uhlmann fidelity.
- **Single precision:** `rm_qinfo_fidelity_f32` does the same work in `float`. Its result has the same kind of unit.
- **Errors:** a non-zero status is `kind + 256 * (position + 1)`. Kind 1 (`RM_QINFO_INVALID_INPUT`) comes when `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the eigenvalue steps do not converge. Correct the argument at the position in the code. Kind 3 (`RM_QINFO_NULL_POINTER`) comes when a pointer other than `detail` is null, even when its length is zero. Pass a valid pointer. Kind 4 (`RM_QINFO_PANIC`) means a caught panic. Read `detail->reason` for the cause.
- **Example:** the code runs inside the frame that is shown in [Quick start](#quick-start). The text block after it is the real output.

```c
cx rho[4] = {{0.75, 0}, {0.25, 0}, {0.25, 0}, {0.25, 0}};
cx sig[4] = {{0.5, 0}, {0, 0}, {0, 0}, {0.5, 0}};
cx work[16];
double r;
OK(rm_qinfo_fidelity(2, rho, N(rho), sig, N(sig), work, N(work), &r, NULL));
showr(&r, 1);
```

```text
0.853553
```

- **Method:** It uses the formula of Uhlmann: the square of the trace of the square root of the product that has the square root of `rho` on both sides of `sigma`.

### `trace_distance`

**In plain words:** Tells you how well an observer can tell two states apart. You need it when you want the best chance to see a difference.

- **Call:**

```c
int32_t rm_qinfo_trace_distance(size_t d, const rm_qinfo_complex *rho, size_t rho_len, const rm_qinfo_complex *sigma, size_t sigma_len, rm_qinfo_complex *work, size_t work_len, double *result, rm_qinfo_error_detail *detail);
int32_t rm_qinfo_trace_distance_f32(size_t d, const rm_qinfo_complex_f32 *rho, size_t rho_len, const rm_qinfo_complex_f32 *sigma, size_t sigma_len, rm_qinfo_complex_f32 *work, size_t work_len, float *result, rm_qinfo_error_detail *detail);
```

- **Inputs:** the first declaration uses `double` and `rm_qinfo_complex`. The `_f32` declaration has the same arguments with `float` and `rm_qinfo_complex_f32`. Buffer sizes in entries: `rho, sigma: d²; work: 2d²; result: 1` real.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | none | the dimension, from 1 to 64. | - |
| `rho` | `const rm_qinfo_complex *` | none | two Hermitian tables, `d*d` finite complex numbers each, without units. | Not null. |
| `rho_len` | `size_t` | entries | Number of entries in `rho` (not bytes). | Exactly the entry count in the buffer size line. |
| `sigma` | `const rm_qinfo_complex *` | none | two Hermitian tables, `d*d` finite complex numbers each, without units. | Not null. |
| `sigma_len` | `size_t` | entries | Number of entries in `sigma` (not bytes). | Exactly the entry count in the buffer size line. |
| `work` | `rm_qinfo_complex * *` | none | Scratch space. The function overwrites it. | Not null. Writable. Size in the buffer size line. |
| `work_len` | `size_t` | entries | Number of entries in `work` (not bytes). | At least the entry count in the buffer size line. |
| `result` | `double * *` | none | Output: one value, written only on code 0. | Not null. Writable. Must not overlap another buffer. |
| `detail` | `rm_qinfo_error_detail * *` | none | Caller-owned error detail, or null. | May be null. Never code 3. |

  `d`: the dimension, from 1 to 64. `rho`, `sigma`: two Hermitian tables, `d*d` finite complex numbers each, without units. `work`: work space of at least `2*d*d` entries.

- **Result:** the function returns an `int32_t` status. Zero means success. One real number from 0 to 1 for states. 0 means that the states are equal. Real values have no unit. Trace distance.
- **Single precision:** `rm_qinfo_trace_distance_f32` does the same work in `float`. Its result has the same kind of unit.
- **Errors:** a non-zero status is `kind + 256 * (position + 1)`. Kind 1 (`RM_QINFO_INVALID_INPUT`) comes when `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, or is not Hermitian, `work` is too short, or the eigenvalue steps do not converge. Correct the argument at the position in the code. Kind 3 (`RM_QINFO_NULL_POINTER`) comes when a pointer other than `detail` is null, even when its length is zero. Pass a valid pointer. Kind 4 (`RM_QINFO_PANIC`) means a caught panic. Read `detail->reason` for the cause.
- **Example:** the code runs inside the frame that is shown in [Quick start](#quick-start). The text block after it is the real output.

```c
cx rho[4] = {{0.75, 0}, {0.25, 0}, {0.25, 0}, {0.25, 0}};
cx sig[4] = {{0.5, 0}, {0, 0}, {0, 0}, {0.5, 0}};
cx work[8];
double r;
OK(rm_qinfo_trace_distance(2, rho, N(rho), sig, N(sig), work, N(work), &r, NULL));
showr(&r, 1);
```

```text
0.353553
```

- **Method:** It takes half of the sum of the sizes of the eigenvalues of the difference.

### `bures_distance`

**In plain words:** Tells you how far apart two states are, as a true distance that comes from the fidelity. You need it when you want a distance that follows how much states look alike.

- **Call:**

```c
int32_t rm_qinfo_bures_distance(size_t d, const rm_qinfo_complex *rho, size_t rho_len, const rm_qinfo_complex *sigma, size_t sigma_len, rm_qinfo_complex *work, size_t work_len, double *result, rm_qinfo_error_detail *detail);
int32_t rm_qinfo_bures_distance_f32(size_t d, const rm_qinfo_complex_f32 *rho, size_t rho_len, const rm_qinfo_complex_f32 *sigma, size_t sigma_len, rm_qinfo_complex_f32 *work, size_t work_len, float *result, rm_qinfo_error_detail *detail);
```

- **Inputs:** the first declaration uses `double` and `rm_qinfo_complex`. The `_f32` declaration has the same arguments with `float` and `rm_qinfo_complex_f32`. Buffer sizes in entries: `rho, sigma: d²; work: 4d²; result: 1` real.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | none | the dimension, from 1 to 64. | - |
| `rho` | `const rm_qinfo_complex *` | none | two density matrices, finite, Hermitian and positive semidefinite, without units. | Not null. |
| `rho_len` | `size_t` | entries | Number of entries in `rho` (not bytes). | Exactly the entry count in the buffer size line. |
| `sigma` | `const rm_qinfo_complex *` | none | two density matrices, finite, Hermitian and positive semidefinite, without units. | Not null. |
| `sigma_len` | `size_t` | entries | Number of entries in `sigma` (not bytes). | Exactly the entry count in the buffer size line. |
| `work` | `rm_qinfo_complex * *` | none | Scratch space. The function overwrites it. | Not null. Writable. Size in the buffer size line. |
| `work_len` | `size_t` | entries | Number of entries in `work` (not bytes). | At least the entry count in the buffer size line. |
| `result` | `double * *` | none | Output: one value, written only on code 0. | Not null. Writable. Must not overlap another buffer. |
| `detail` | `rm_qinfo_error_detail * *` | none | Caller-owned error detail, or null. | May be null. Never code 3. |

  `d`: the dimension, from 1 to 64. `rho`, `sigma`: two density matrices, finite, Hermitian and positive semidefinite, without units. `work`: work space of at least `4*d*d` entries.

- **Result:** the function returns an `int32_t` status. Zero means success. One real number from 0 to the square root of 2. 0 means that the states are equal. Real values have no unit. Bures distance.
- **Single precision:** `rm_qinfo_bures_distance_f32` does the same work in `float`. Its result has the same kind of unit.
- **Errors:** a non-zero status is `kind + 256 * (position + 1)`. Kind 1 (`RM_QINFO_INVALID_INPUT`) comes when `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the eigenvalue steps do not converge. Correct the argument at the position in the code. Kind 3 (`RM_QINFO_NULL_POINTER`) comes when a pointer other than `detail` is null, even when its length is zero. Pass a valid pointer. Kind 4 (`RM_QINFO_PANIC`) means a caught panic. Read `detail->reason` for the cause.
- **Example:** the code runs inside the frame that is shown in [Quick start](#quick-start). The text block after it is the real output.

```c
cx rho[4] = {{0.75, 0}, {0.25, 0}, {0.25, 0}, {0.25, 0}};
cx sig[4] = {{0.5, 0}, {0, 0}, {0, 0}, {0.5, 0}};
cx work[16];
double r;
OK(rm_qinfo_bures_distance(2, rho, N(rho), sig, N(sig), work, N(work), &r, NULL));
showr(&r, 1);
```

```text
0.390181
```

- **Method:** It computes the square root of (trace of `rho` + trace of `sigma` - 2 times the square root of the fidelity).

### `concurrence`

**In plain words:** Tells you how strongly two qubits are linked. You need it to check whether two qubits are entangled.

- **Call:**

```c
int32_t rm_qinfo_concurrence(const rm_qinfo_complex *rho, size_t rho_len, rm_qinfo_complex *work, size_t work_len, double *result, rm_qinfo_error_detail *detail);
int32_t rm_qinfo_concurrence_f32(const rm_qinfo_complex_f32 *rho, size_t rho_len, rm_qinfo_complex_f32 *work, size_t work_len, float *result, rm_qinfo_error_detail *detail);
```

- **Inputs:** the first declaration uses `double` and `rm_qinfo_complex`. The `_f32` declaration has the same arguments with `float` and `rm_qinfo_complex_f32`. Buffer sizes in entries: `rho: 16; work: 64; result: 1` real.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rho` | `const rm_qinfo_complex *` | none | the density matrix of two qubits, 16 complex numbers, row-major, finite and Hermitian, without units. | Not null. |
| `rho_len` | `size_t` | entries | Number of entries in `rho` (not bytes). | Exactly the entry count in the buffer size line. |
| `work` | `rm_qinfo_complex * *` | none | Scratch space. The function overwrites it. | Not null. Writable. Size in the buffer size line. |
| `work_len` | `size_t` | entries | Number of entries in `work` (not bytes). | At least the entry count in the buffer size line. |
| `result` | `double * *` | none | Output: one value, written only on code 0. | Not null. Writable. Must not overlap another buffer. |
| `detail` | `rm_qinfo_error_detail * *` | none | Caller-owned error detail, or null. | May be null. Never code 3. |

  `rho`: the density matrix of two qubits, 16 complex numbers, row-major, finite and Hermitian, without units. `work`: work space of at least 64 entries.

- **Result:** the function returns an `int32_t` status. Zero means success. One real number from 0 to 1. 0 means no entanglement and 1 means the strongest link. Real values have no unit. Two-qubit concurrence.
- **Single precision:** `rm_qinfo_concurrence_f32` does the same work in `float`. Its result has the same kind of unit.
- **Errors:** a non-zero status is `kind + 256 * (position + 1)`. Kind 1 (`RM_QINFO_INVALID_INPUT`) comes when `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has an eigenvalue that is clearly negative, `work` is too short, or the eigenvalue steps do not converge. Correct the argument at the position in the code. Kind 3 (`RM_QINFO_NULL_POINTER`) comes when a pointer other than `detail` is null, even when its length is zero. Pass a valid pointer. Kind 4 (`RM_QINFO_PANIC`) means a caught panic. Read `detail->reason` for the cause.
- **Example:** the code runs inside the frame that is shown in [Quick start](#quick-start). The text block after it is the real output.

```c
cx w[16] = {[0] = {0.4, 0}, [3] = {0.3, 0}, [5] = {0.1, 0}, [10] = {0.1, 0}, [12] = {0.3, 0}, [15] = {0.4, 0}};
cx work[64];
double r;
OK(rm_qinfo_concurrence(w, N(w), work, N(work), &r, NULL));
showr(&r, 1);
```

```text
0.4
```

- **Method:** It uses the formula of Wootters, which takes the four square roots of the eigenvalues of a product with the flipped state.

### `entanglement_of_formation`

**In plain words:** Tells you how many bits of entanglement two qubits hold. You need it when you want the link measured in bits.

- **Call:**

```c
int32_t rm_qinfo_entanglement_of_formation(const rm_qinfo_complex *rho, size_t rho_len, rm_qinfo_complex *work, size_t work_len, double *result, rm_qinfo_error_detail *detail);
int32_t rm_qinfo_entanglement_of_formation_f32(const rm_qinfo_complex_f32 *rho, size_t rho_len, rm_qinfo_complex_f32 *work, size_t work_len, float *result, rm_qinfo_error_detail *detail);
```

- **Inputs:** the first declaration uses `double` and `rm_qinfo_complex`. The `_f32` declaration has the same arguments with `float` and `rm_qinfo_complex_f32`. Buffer sizes in entries: `rho: 16; work: 64; result: 1` real.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rho` | `const rm_qinfo_complex *` | none | the density matrix of two qubits, 16 complex numbers, row-major, finite and Hermitian, without units. | Not null. |
| `rho_len` | `size_t` | entries | Number of entries in `rho` (not bytes). | Exactly the entry count in the buffer size line. |
| `work` | `rm_qinfo_complex * *` | none | Scratch space. The function overwrites it. | Not null. Writable. Size in the buffer size line. |
| `work_len` | `size_t` | entries | Number of entries in `work` (not bytes). | At least the entry count in the buffer size line. |
| `result` | `double * *` | bits | Output: one value, written only on code 0. | Not null. Writable. Must not overlap another buffer. |
| `detail` | `rm_qinfo_error_detail * *` | none | Caller-owned error detail, or null. | May be null. Never code 3. |

  `rho`: the density matrix of two qubits, 16 complex numbers, row-major, finite and Hermitian, without units. `work`: work space of at least 64 entries.

- **Result:** the function returns an `int32_t` status. Zero means success. One real number from 0 to 1, in bits. Real values have bits. Two-qubit entanglement, bits.
- **Single precision:** `rm_qinfo_entanglement_of_formation_f32` does the same work in `float`. Its result has the same kind of unit.
- **Errors:** a non-zero status is `kind + 256 * (position + 1)`. Kind 1 (`RM_QINFO_INVALID_INPUT`) comes when `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has an eigenvalue that is clearly negative, `work` is too short, or the eigenvalue steps do not converge. Correct the argument at the position in the code. Kind 3 (`RM_QINFO_NULL_POINTER`) comes when a pointer other than `detail` is null, even when its length is zero. Pass a valid pointer. Kind 4 (`RM_QINFO_PANIC`) means a caught panic. Read `detail->reason` for the cause.
- **Example:** the code runs inside the frame that is shown in [Quick start](#quick-start). The text block after it is the real output.

```c
cx w[16] = {[0] = {0.4, 0}, [3] = {0.3, 0}, [5] = {0.1, 0}, [10] = {0.1, 0}, [12] = {0.3, 0}, [15] = {0.4, 0}};
cx work[64];
double r;
OK(rm_qinfo_entanglement_of_formation(w, N(w), work, N(work), &r, NULL));
showr(&r, 1);
```

```text
0.250225
```

- **Method:** It computes the concurrence and puts it into the binary entropy formula of Wootters.

### `bloch_vector`

**In plain words:** Tells you where the state of one qubit sits in the Bloch ball. You need it when you want to see a qubit state as three simple numbers.

- **Call:**

```c
int32_t rm_qinfo_bloch_vector(const rm_qinfo_complex *rho, size_t rho_len, double *result, rm_qinfo_error_detail *detail);
int32_t rm_qinfo_bloch_vector_f32(const rm_qinfo_complex_f32 *rho, size_t rho_len, float *result, rm_qinfo_error_detail *detail);
```

- **Inputs:** the first declaration uses `double` and `rm_qinfo_complex`. The `_f32` declaration has the same arguments with `float` and `rm_qinfo_complex_f32`. Buffer sizes in entries: `rho: 4; result: 3` real (no length).

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rho` | `const rm_qinfo_complex *` | none | the density matrix of one qubit, 4 complex numbers, row-major, without units. | Not null. All numbers must be finite. The table must be Hermitian. |
| `rho_len` | `size_t` | entries | Number of entries in `rho` (not bytes). | Exactly the entry count in the buffer size line. |
| `result` | `double * *` | none | Output: three reals (x, y, z). It has no length argument. | Not null. Writable. Must not overlap another buffer. |
| `detail` | `rm_qinfo_error_detail * *` | none | Caller-owned error detail, or null. | May be null. Never code 3. |

  `rho`: the density matrix of one qubit, 4 complex numbers, row-major, without units. All numbers must be finite. The table must be Hermitian.

- **Result:** the function returns an `int32_t` status. Zero means success. Three real numbers (x, y, z), without units. For a normal state each one is between -1 and 1. Real values have no unit. Bloch coordinates.
- **Single precision:** `rm_qinfo_bloch_vector_f32` does the same work in `float`. Its result has the same kind of unit.
- **Errors:** a non-zero status is `kind + 256 * (position + 1)`. Kind 1 (`RM_QINFO_INVALID_INPUT`) comes when `rho` does not have 4 entries, an entry is not a finite number, or the table is not Hermitian. Correct the argument at the position in the code. Kind 3 (`RM_QINFO_NULL_POINTER`) comes when a pointer other than `detail` is null, even when its length is zero. Pass a valid pointer. Kind 4 (`RM_QINFO_PANIC`) means a caught panic. Read `detail->reason` for the cause.
- **Example:** the code runs inside the frame that is shown in [Quick start](#quick-start). The text block after it is the real output.

```c
cx rho[4] = {{0.75, 0}, {0.25, 0}, {0.25, 0}, {0.25, 0}};
double r[3];
OK(rm_qinfo_bloch_vector(rho, N(rho), r, NULL));
showr(r, 3);
```

```text
0.5 0 0.5
```

- **Method:** It reads the Pauli X, Y and Z values straight from the entries of the table.

### `density_from_bloch`

**In plain words:** Builds the density matrix of one qubit from its three Bloch numbers. You need it when you start from a point in the Bloch ball.

- **Call:**

```c
int32_t rm_qinfo_density_from_bloch(const double *r, rm_qinfo_complex *out, size_t out_len, rm_qinfo_error_detail *detail);
int32_t rm_qinfo_density_from_bloch_f32(const float *r, rm_qinfo_complex_f32 *out, size_t out_len, rm_qinfo_error_detail *detail);
```

- **Inputs:** the first declaration uses `double` and `rm_qinfo_complex`. The `_f32` declaration has the same arguments with `float` and `rm_qinfo_complex_f32`. Buffer sizes in entries: `r: 3` real (no length); `out: 4`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `const double *` | none | three finite real numbers (x, y, z), without units. | Not null. A normal state has a length of at most 1, but the function does not check this. |
| `out` | `rm_qinfo_complex *` | none | room for at least 4 complex numbers. | Not null. Writable. |
| `out_len` | `size_t` | entries | Number of entries in `out` (not bytes). | At least the entry count in the buffer size line. |
| `detail` | `rm_qinfo_error_detail * *` | none | Caller-owned error detail, or null. | May be null. Never code 3. |

  `r`: three finite real numbers (x, y, z), without units. A normal state has a length of at most 1, but the function does not check this. `out`: room for at least 4 complex numbers.

- **Result:** the function returns an `int32_t` status. Zero means success. The 4 entries of the 2 by 2 density matrix, written into `out`, row-major. Real values have no unit. Qubit density matrix.
- **Single precision:** `rm_qinfo_density_from_bloch_f32` does the same work in `float`. Its result has the same kind of unit.
- **Errors:** a non-zero status is `kind + 256 * (position + 1)`. Kind 1 (`RM_QINFO_INVALID_INPUT`) comes when a number of `r` is not finite, or `out` has fewer than 4 entries. Correct the argument at the position in the code. Kind 3 (`RM_QINFO_NULL_POINTER`) comes when a pointer other than `detail` is null, even when its length is zero. Pass a valid pointer. Kind 4 (`RM_QINFO_PANIC`) means a caught panic. Read `detail->reason` for the cause.
- **Example:** the code runs inside the frame that is shown in [Quick start](#quick-start). The text block after it is the real output.

```c
double r[3] = {0.5, 0, 0.5};
cx out[4];
OK(rm_qinfo_density_from_bloch(r, out, N(out), NULL));
showc(out, 4);
```

```text
(0.75,0) (0.25,-0) (0.25,0) (0.25,0)
```

- **Method:** It adds the identity and x, y and z times the Pauli matrices, and halves the sum.

### `pauli_expectation`

**In plain words:** Tells you the average result of a Pauli measurement on a state. You need it when you measure X, Y or Z on each qubit and want the mean value.

- **Call:**

```c
int32_t rm_qinfo_pauli_expectation(const int32_t *paulis, size_t paulis_len, const rm_qinfo_complex *rho, size_t rho_len, double *result, rm_qinfo_error_detail *detail);
int32_t rm_qinfo_pauli_expectation_f32(const int32_t *paulis, size_t paulis_len, const rm_qinfo_complex_f32 *rho, size_t rho_len, float *result, rm_qinfo_error_detail *detail);
```

- **Inputs:** the first declaration uses `double` and `rm_qinfo_complex`. The `_f32` declaration has the same arguments with `float` and `rm_qinfo_complex_f32`. Buffer sizes in entries: `paulis: q` integer codes, `1 <= q <= 6; rho: (2^q)²; result: 1` real.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `paulis` | `const int32_t *` | code | a list of 1 to 6 Pauli letters (I, X, Y or Z), one for each qubit. | Not null. The first letter acts on the first qubit. |
| `paulis_len` | `size_t` | entries | Number of entries in `paulis` (not bytes). | Exactly the entry count in the buffer size line. |
| `rho` | `const rm_qinfo_complex *` | none | the density matrix, with 2 to the power of the list length on each side, row-major, finite and Hermitian, without units. | Not null. |
| `rho_len` | `size_t` | entries | Number of entries in `rho` (not bytes). | Exactly the entry count in the buffer size line. |
| `result` | `double * *` | none | Output: one value, written only on code 0. | Not null. Writable. Must not overlap another buffer. |
| `detail` | `rm_qinfo_error_detail * *` | none | Caller-owned error detail, or null. | May be null. Never code 3. |

  `paulis`: a list of 1 to 6 Pauli letters (I, X, Y or Z), one for each qubit. The first letter acts on the first qubit. `rho`: the density matrix, with 2 to the power of the list length on each side, row-major, finite and Hermitian, without units.

- **Result:** the function returns an `int32_t` status. Zero means success. One real number, without units. For a normal state it is between -1 and 1. Real values have no unit. Pauli string expectation.
- **Single precision:** `rm_qinfo_pauli_expectation_f32` does the same work in `float`. Its result has the same kind of unit.
- **Errors:** a non-zero status is `kind + 256 * (position + 1)`. Kind 1 (`RM_QINFO_INVALID_INPUT`) comes when the list of Pauli letters is empty or longer than 6, or `rho` has the wrong size, has an entry that is not finite, or is not Hermitian. Correct the argument at the position in the code. Kind 3 (`RM_QINFO_NULL_POINTER`) comes when a pointer other than `detail` is null, even when its length is zero. Pass a valid pointer. Kind 4 (`RM_QINFO_PANIC`) means a caught panic. Read `detail->reason` for the cause.
- **Example:** the code runs inside the frame that is shown in [Quick start](#quick-start). The text block after it is the real output.

```c
cx w[16] = {[0] = {0.4, 0}, [3] = {0.3, 0}, [5] = {0.1, 0}, [10] = {0.1, 0}, [12] = {0.3, 0}, [15] = {0.4, 0}};
int32_t paulis[2] = {RM_QINFO_PAULI_Z, RM_QINFO_PAULI_Z};
double r;
OK(rm_qinfo_pauli_expectation(paulis, N(paulis), w, N(w), &r, NULL));
showr(&r, 1);
```

```text
0.6
```

- **Method:** It sums the matching entries of `rho` with their signs, and it never builds the big Pauli table.

### `qubit_channel_kraus`

**In plain words:** Gives you the Kraus operators of a common kind of noise on one qubit. You need them when you want to apply that noise to a state.

- **Call:**

```c
int32_t rm_qinfo_qubit_channel_kraus(int32_t channel, double p, rm_qinfo_complex *out, size_t out_len, size_t *count, rm_qinfo_error_detail *detail);
int32_t rm_qinfo_qubit_channel_kraus_f32(int32_t channel, float p, rm_qinfo_complex_f32 *out, size_t out_len, size_t *count, rm_qinfo_error_detail *detail);
```

- **Inputs:** the first declaration uses `double` and `rm_qinfo_complex`. The `_f32` declaration has the same arguments with `float` and `rm_qinfo_complex_f32`. Buffer sizes in entries: `out: 16; count: 1` size_t.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `channel` | `int32_t` | code | the kind of noise (bit flip, phase flip, bit and phase flip, depolarizing, amplitude damping or phase damping). | - |
| `p` | `double` | none | the strength of the noise, without units, from 0 to 1. | - |
| `out` | `rm_qinfo_complex *` | none | room for at least 16 complex numbers. | Not null. Writable. |
| `out_len` | `size_t` | entries | Number of entries in `out` (not bytes). | At least the entry count in the buffer size line. |
| `count` | `size_t * *` | none | Output: number of operators or the dimension, written only on code 0. | Not null. Writable. Must not overlap another buffer. |
| `detail` | `rm_qinfo_error_detail * *` | none | Caller-owned error detail, or null. | May be null. Never code 3. |

  `channel`: the kind of noise (bit flip, phase flip, bit and phase flip, depolarizing, amplitude damping or phase damping). `p`: the strength of the noise, without units, from 0 to 1. `out`: room for at least 16 complex numbers.

- **Result:** the function returns an `int32_t` status. Zero means success. The number of operators (2 to 4). The operators are written into `out`, each as 4 numbers, row-major. Real values have no unit. Operator count; first `4 * count` entries written.
- **Single precision:** `rm_qinfo_qubit_channel_kraus_f32` does the same work in `float`. Its result has the same kind of unit.
- **Errors:** a non-zero status is `kind + 256 * (position + 1)`. Kind 1 (`RM_QINFO_INVALID_INPUT`) comes when `p` is not finite or is outside 0 to 1, or `out` has fewer than 16 entries. Correct the argument at the position in the code. Kind 3 (`RM_QINFO_NULL_POINTER`) comes when a pointer other than `detail` is null, even when its length is zero. Pass a valid pointer. Kind 4 (`RM_QINFO_PANIC`) means a caught panic. Read `detail->reason` for the cause.
- **Example:** the code runs inside the frame that is shown in [Quick start](#quick-start). The text block after it is the real output.

```c
cx out[16];
size_t count;
OK(rm_qinfo_qubit_channel_kraus(RM_QINFO_CHANNEL_DEPOLARIZING, 0.3, out, N(out), &count, NULL));
printf("count %zu\n", count);
showc(out, 4 * count);
```

```text
count 4
(0.880341,0) (0,0) (0,0) (0.880341,0) (0,0) (0.273861,0) (0.273861,0) (0,0) (0,0) (0,-0.273861) (0,0.273861) (0,0) (0.273861,0) (0,0) (0,0) (-0.273861,0)
```

- **Method:** It writes the standard operators of the chosen noise, scaled by the square roots of `p` and 1 - `p`.

### `apply_kraus`

**In plain words:** Applies a channel to a state and gives you the new state. You need it to see what a noise does to a state.

- **Call:**

```c
int32_t rm_qinfo_apply_kraus(size_t d, const rm_qinfo_complex *kraus, size_t kraus_len, const rm_qinfo_complex *rho, size_t rho_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_complex *work, size_t work_len, rm_qinfo_error_detail *detail);
int32_t rm_qinfo_apply_kraus_f32(size_t d, const rm_qinfo_complex_f32 *kraus, size_t kraus_len, const rm_qinfo_complex_f32 *rho, size_t rho_len, rm_qinfo_complex_f32 *out, size_t out_len, rm_qinfo_complex_f32 *work, size_t work_len, rm_qinfo_error_detail *detail);
```

- **Inputs:** the first declaration uses `double` and `rm_qinfo_complex`. The `_f32` declaration has the same arguments with `float` and `rm_qinfo_complex_f32`. Buffer sizes in entries: `kraus: nonempty multiple of d²; rho, out, work: d²`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | none | the dimension, from 1 to 64. | - |
| `kraus` | `const rm_qinfo_complex *` | none | the operators, one after the other, each `d` times `d` complex numbers, row-major, finite. | Not null. |
| `kraus_len` | `size_t` | entries | Number of entries in `kraus` (not bytes). | Exactly the entry count in the buffer size line. |
| `rho` | `const rm_qinfo_complex *` | none | the state, `d*d` finite complex numbers. | Not null. |
| `rho_len` | `size_t` | entries | Number of entries in `rho` (not bytes). | Exactly the entry count in the buffer size line. |
| `out` | `rm_qinfo_complex *` | none | room for `d*d` entries. | Not null. Writable. |
| `out_len` | `size_t` | entries | Number of entries in `out` (not bytes). | At least the entry count in the buffer size line. |
| `work` | `rm_qinfo_complex * *` | none | Scratch space. The function overwrites it. | Not null. Writable. Size in the buffer size line. |
| `work_len` | `size_t` | entries | Number of entries in `work` (not bytes). | At least the entry count in the buffer size line. |
| `detail` | `rm_qinfo_error_detail * *` | none | Caller-owned error detail, or null. | May be null. Never code 3. |

  `d`: the dimension, from 1 to 64. `kraus`: the operators, one after the other, each `d` times `d` complex numbers, row-major, finite. `rho`: the state, `d*d` finite complex numbers. `out`: room for `d*d` entries. `work`: work space of at least `d*d` entries.

- **Result:** the function returns an `int32_t` status. Zero means success. The new table, written into `out`, row-major. Real values have no unit. Channel output.
- **Single precision:** `rm_qinfo_apply_kraus_f32` does the same work in `float`. Its result has the same kind of unit.
- **Errors:** a non-zero status is `kind + 256 * (position + 1)`. Kind 1 (`RM_QINFO_INVALID_INPUT`) comes when `d` is outside 1 to 64, `kraus` is empty, is not a whole number of blocks, or has an entry that is not finite, `rho` has the wrong size or an entry that is not finite, or `out` or `work` is too short. Correct the argument at the position in the code. Kind 3 (`RM_QINFO_NULL_POINTER`) comes when a pointer other than `detail` is null, even when its length is zero. Pass a valid pointer. Kind 4 (`RM_QINFO_PANIC`) means a caught panic. Read `detail->reason` for the cause.
- **Example:** the code runs inside the frame that is shown in [Quick start](#quick-start). The text block after it is the real output.

```c
cx kraus[16];
size_t count;
OK(rm_qinfo_qubit_channel_kraus(RM_QINFO_CHANNEL_BIT_FLIP, 0.1, kraus, N(kraus), &count, NULL));
cx rho1[4] = {{1, 0}, {0, 0}, {0, 0}, {0, 0}};
cx out[4], work[4];
OK(rm_qinfo_apply_kraus(2, kraus, 4 * count, rho1, N(rho1), out, N(out), work, N(work), NULL));
showc(out, 4);
```

```text
(0.9,0) (0,0) (0,0) (0.1,0)
```

- **Method:** It sums K times `rho` times the conjugate transpose of K, for each operator K.

### `depolarize`

**In plain words:** Mixes a state with pure noise. You need it to model white noise on a system of any size.

- **Call:**

```c
int32_t rm_qinfo_depolarize(size_t d, double p, const rm_qinfo_complex *rho, size_t rho_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_error_detail *detail);
int32_t rm_qinfo_depolarize_f32(size_t d, float p, const rm_qinfo_complex_f32 *rho, size_t rho_len, rm_qinfo_complex_f32 *out, size_t out_len, rm_qinfo_error_detail *detail);
```

- **Inputs:** the first declaration uses `double` and `rm_qinfo_complex`. The `_f32` declaration has the same arguments with `float` and `rm_qinfo_complex_f32`. Buffer sizes in entries: `rho, out: d²`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | none | the dimension, from 1 to 64. | - |
| `p` | `double` | none | the share of noise, without units, from 0 to 1. | 0 keeps the state and 1 gives the fully mixed state. |
| `rho` | `const rm_qinfo_complex *` | none | the state, `d*d` finite complex numbers. | Not null. |
| `rho_len` | `size_t` | entries | Number of entries in `rho` (not bytes). | Exactly the entry count in the buffer size line. |
| `out` | `rm_qinfo_complex *` | none | room for `d*d` entries. | Not null. Writable. |
| `out_len` | `size_t` | entries | Number of entries in `out` (not bytes). | At least the entry count in the buffer size line. |
| `detail` | `rm_qinfo_error_detail * *` | none | Caller-owned error detail, or null. | May be null. Never code 3. |

  `d`: the dimension, from 1 to 64. `p`: the share of noise, without units, from 0 to 1. 0 keeps the state and 1 gives the fully mixed state. `rho`: the state, `d*d` finite complex numbers. `out`: room for `d*d` entries.

- **Result:** the function returns an `int32_t` status. Zero means success. The new table, written into `out`, row-major. Real values have no unit. Depolarized matrix.
- **Single precision:** `rm_qinfo_depolarize_f32` does the same work in `float`. Its result has the same kind of unit.
- **Errors:** a non-zero status is `kind + 256 * (position + 1)`. Kind 1 (`RM_QINFO_INVALID_INPUT`) comes when `d` is outside 1 to 64, `p` is not finite or is outside 0 to 1, `rho` has the wrong size or an entry that is not finite, or `out` is too short. Correct the argument at the position in the code. Kind 3 (`RM_QINFO_NULL_POINTER`) comes when a pointer other than `detail` is null, even when its length is zero. Pass a valid pointer. Kind 4 (`RM_QINFO_PANIC`) means a caught panic. Read `detail->reason` for the cause.
- **Example:** the code runs inside the frame that is shown in [Quick start](#quick-start). The text block after it is the real output.

```c
cx rho1[4] = {{1, 0}, {0, 0}, {0, 0}, {0, 0}};
cx out[4];
OK(rm_qinfo_depolarize(2, 0.3, rho1, N(rho1), out, N(out), NULL));
showc(out, 4);
```

```text
(0.85,0) (0,0) (0,0) (0.15,0)
```

- **Method:** It computes (1 - `p`) times `rho` plus `p` times the trace of `rho` times the identity divided by `d`.

### `choi_from_kraus`

**In plain words:** Turns the Kraus operators of a channel into one big table, the Choi matrix. You need it to study a channel as one table.

- **Call:**

```c
int32_t rm_qinfo_choi_from_kraus(size_t d, const rm_qinfo_complex *kraus, size_t kraus_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_error_detail *detail);
int32_t rm_qinfo_choi_from_kraus_f32(size_t d, const rm_qinfo_complex_f32 *kraus, size_t kraus_len, rm_qinfo_complex_f32 *out, size_t out_len, rm_qinfo_error_detail *detail);
```

- **Inputs:** the first declaration uses `double` and `rm_qinfo_complex`. The `_f32` declaration has the same arguments with `float` and `rm_qinfo_complex_f32`. Buffer sizes in entries: `kraus: nonempty multiple of d²; out: d⁴; d² <= 64`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | none | the dimension, from 1 to 8 (`d*d` at most 64). | - |
| `kraus` | `const rm_qinfo_complex *` | none | the operators, each `d*d` finite complex numbers, row-major. | Not null. |
| `kraus_len` | `size_t` | entries | Number of entries in `kraus` (not bytes). | Exactly the entry count in the buffer size line. |
| `out` | `rm_qinfo_complex *` | none | room for `d` to the fourth power entries. | Not null. Writable. |
| `out_len` | `size_t` | entries | Number of entries in `out` (not bytes). | At least the entry count in the buffer size line. |
| `detail` | `rm_qinfo_error_detail * *` | none | Caller-owned error detail, or null. | May be null. Never code 3. |

  `d`: the dimension, from 1 to 8 (`d*d` at most 64). `kraus`: the operators, each `d*d` finite complex numbers, row-major. `out`: room for `d` to the fourth power entries.

- **Result:** the function returns an `int32_t` status. Zero means success. The Choi matrix, written into `out`, row-major. It is not divided by `d`. Real values have no unit. Choi matrix.
- **Single precision:** `rm_qinfo_choi_from_kraus_f32` does the same work in `float`. Its result has the same kind of unit.
- **Errors:** a non-zero status is `kind + 256 * (position + 1)`. Kind 1 (`RM_QINFO_INVALID_INPUT`) comes when `d` is less than 1 or `d*d` is more than 64, `kraus` is empty, incomplete or not finite, or `out` is too short. Correct the argument at the position in the code. Kind 3 (`RM_QINFO_NULL_POINTER`) comes when a pointer other than `detail` is null, even when its length is zero. Pass a valid pointer. Kind 4 (`RM_QINFO_PANIC`) means a caught panic. Read `detail->reason` for the cause.
- **Example:** the code runs inside the frame that is shown in [Quick start](#quick-start). The text block after it is the real output.

```c
cx kraus[16];
size_t count;
OK(rm_qinfo_qubit_channel_kraus(RM_QINFO_CHANNEL_BIT_FLIP, 0.1, kraus, N(kraus), &count, NULL));
cx out[16];
OK(rm_qinfo_choi_from_kraus(2, kraus, 4 * count, out, N(out), NULL));
showc(out, 16);
```

```text
(0.9,0) (0,0) (0,0) (0.9,0) (0,0) (0.1,0) (0.1,0) (0,0) (0,0) (0.1,0) (0.1,0) (0,0) (0.9,0) (0,0) (0,0) (0.9,0)
```

- **Method:** It sums, for each operator, the outer product of the operator with its conjugate.

### `superoperator_from_kraus`

**In plain words:** Turns the Kraus operators of a channel into a table that you can multiply by a state. You need it when you want to apply a channel as one multiplication.

- **Call:**

```c
int32_t rm_qinfo_superoperator_from_kraus(size_t d, const rm_qinfo_complex *kraus, size_t kraus_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_error_detail *detail);
int32_t rm_qinfo_superoperator_from_kraus_f32(size_t d, const rm_qinfo_complex_f32 *kraus, size_t kraus_len, rm_qinfo_complex_f32 *out, size_t out_len, rm_qinfo_error_detail *detail);
```

- **Inputs:** the first declaration uses `double` and `rm_qinfo_complex`. The `_f32` declaration has the same arguments with `float` and `rm_qinfo_complex_f32`. Buffer sizes in entries: `kraus: nonempty multiple of d²; out: d⁴; d² <= 64`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | none | the dimension, from 1 to 8 (`d*d` at most 64). | - |
| `kraus` | `const rm_qinfo_complex *` | none | the operators, each `d*d` finite complex numbers, row-major. | Not null. |
| `kraus_len` | `size_t` | entries | Number of entries in `kraus` (not bytes). | Exactly the entry count in the buffer size line. |
| `out` | `rm_qinfo_complex *` | none | room for `d` to the fourth power entries. | Not null. Writable. |
| `out_len` | `size_t` | entries | Number of entries in `out` (not bytes). | At least the entry count in the buffer size line. |
| `detail` | `rm_qinfo_error_detail * *` | none | Caller-owned error detail, or null. | May be null. Never code 3. |

  `d`: the dimension, from 1 to 8 (`d*d` at most 64). `kraus`: the operators, each `d*d` finite complex numbers, row-major. `out`: room for `d` to the fourth power entries.

- **Result:** the function returns an `int32_t` status. Zero means success. The table, written into `out`, row-major. It works on a state that is stored column by column. Real values have no unit. Superoperator.
- **Single precision:** `rm_qinfo_superoperator_from_kraus_f32` does the same work in `float`. Its result has the same kind of unit.
- **Errors:** a non-zero status is `kind + 256 * (position + 1)`. Kind 1 (`RM_QINFO_INVALID_INPUT`) comes when `d` is less than 1 or `d*d` is more than 64, `kraus` is empty, incomplete or not finite, or `out` is too short. Correct the argument at the position in the code. Kind 3 (`RM_QINFO_NULL_POINTER`) comes when a pointer other than `detail` is null, even when its length is zero. Pass a valid pointer. Kind 4 (`RM_QINFO_PANIC`) means a caught panic. Read `detail->reason` for the cause.
- **Example:** the code runs inside the frame that is shown in [Quick start](#quick-start). The text block after it is the real output.

```c
cx kraus[16];
size_t count;
OK(rm_qinfo_qubit_channel_kraus(RM_QINFO_CHANNEL_BIT_FLIP, 0.1, kraus, N(kraus), &count, NULL));
cx out[16];
OK(rm_qinfo_superoperator_from_kraus(2, kraus, 4 * count, out, N(out), NULL));
showc(out, 16);
```

```text
(0.9,0) (0,0) (0,0) (0.1,0) (0,0) (0.9,0) (0.1,0) (0,0) (0,0) (0.1,0) (0.9,0) (0,0) (0.1,0) (0,0) (0,0) (0.9,0)
```

- **Method:** It sums, for each operator, the product of the conjugate of the operator and the operator.

### `ptm_from_kraus`

**In plain words:** Turns the Kraus operators of a channel on qubits into a table of real numbers, the Pauli transfer matrix. You need it to see what a channel does to X, Y and Z.

- **Call:**

```c
int32_t rm_qinfo_ptm_from_kraus(size_t n_qubits, const rm_qinfo_complex *kraus, size_t kraus_len, double *out, size_t out_len, rm_qinfo_complex *work, size_t work_len, rm_qinfo_error_detail *detail);
int32_t rm_qinfo_ptm_from_kraus_f32(size_t n_qubits, const rm_qinfo_complex_f32 *kraus, size_t kraus_len, float *out, size_t out_len, rm_qinfo_complex_f32 *work, size_t work_len, rm_qinfo_error_detail *detail);
```

- **Inputs:** the first declaration uses `double` and `rm_qinfo_complex`. The `_f32` declaration has the same arguments with `float` and `rm_qinfo_complex_f32`. Buffer sizes in entries: `1 <= n_qubits <= 3; d = 2^n_qubits; kraus: nonempty multiple of d²; out: d⁴` real; `work: 3d²`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n_qubits` | `size_t` | none | the number of qubits, from 1 to 3. | - |
| `kraus` | `const rm_qinfo_complex *` | none | the operators, each `2^n` by `2^n` finite complex numbers. | Not null. |
| `kraus_len` | `size_t` | entries | Number of entries in `kraus` (not bytes). | Exactly the entry count in the buffer size line. |
| `out` | `double *` | none | room for `d` to the fourth power real numbers, with `d` = 2 to the power `n_qubits`. | Not null. Writable. |
| `out_len` | `size_t` | entries | Number of entries in `out` (not bytes). | At least the entry count in the buffer size line. |
| `work` | `rm_qinfo_complex * *` | none | Scratch space. The function overwrites it. | Not null. Writable. Size in the buffer size line. |
| `work_len` | `size_t` | entries | Number of entries in `work` (not bytes). | At least the entry count in the buffer size line. |
| `detail` | `rm_qinfo_error_detail * *` | none | Caller-owned error detail, or null. | May be null. Never code 3. |

  `n_qubits`: the number of qubits, from 1 to 3. `kraus`: the operators, each `2^n` by `2^n` finite complex numbers. `out`: room for `d` to the fourth power real numbers, with `d` = 2 to the power `n_qubits`. `work`: work space of `3*d*d` entries.

- **Result:** the function returns an `int32_t` status. Zero means success. The real table, written into `out`, row-major. Real values have no unit. Pauli transfer matrix.
- **Single precision:** `rm_qinfo_ptm_from_kraus_f32` does the same work in `float`. Its result has the same kind of unit.
- **Errors:** a non-zero status is `kind + 256 * (position + 1)`. Kind 1 (`RM_QINFO_INVALID_INPUT`) comes when `n_qubits` is outside 1 to 3, `kraus` is empty, incomplete or not finite, or `out` or `work` is too short. Correct the argument at the position in the code. Kind 3 (`RM_QINFO_NULL_POINTER`) comes when a pointer other than `detail` is null, even when its length is zero. Pass a valid pointer. Kind 4 (`RM_QINFO_PANIC`) means a caught panic. Read `detail->reason` for the cause.
- **Example:** the code runs inside the frame that is shown in [Quick start](#quick-start). The text block after it is the real output.

```c
cx kraus[16];
size_t count;
OK(rm_qinfo_qubit_channel_kraus(RM_QINFO_CHANNEL_BIT_FLIP, 0.1, kraus, N(kraus), &count, NULL));
double out[16];
cx work[12];
OK(rm_qinfo_ptm_from_kraus(1, kraus, 4 * count, out, N(out), work, N(work), NULL));
showr(out, 16);
```

```text
1 0 0 0 0 1 0 0 0 0 0.8 0 0 0 0 0.8
```

- **Method:** It applies the channel to each Pauli string and reads off the part of each Pauli string in the result.

### `kraus_from_choi`

**In plain words:** Turns the Choi matrix of a channel back into Kraus operators. You need it when you have the big table and want operators.

- **Call:**

```c
int32_t rm_qinfo_kraus_from_choi(size_t d, const rm_qinfo_complex *choi, size_t choi_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_complex *work, size_t work_len, size_t *count, rm_qinfo_error_detail *detail);
int32_t rm_qinfo_kraus_from_choi_f32(size_t d, const rm_qinfo_complex_f32 *choi, size_t choi_len, rm_qinfo_complex_f32 *out, size_t out_len, rm_qinfo_complex_f32 *work, size_t work_len, size_t *count, rm_qinfo_error_detail *detail);
```

- **Inputs:** the first declaration uses `double` and `rm_qinfo_complex`. The `_f32` declaration has the same arguments with `float` and `rm_qinfo_complex_f32`. Buffer sizes in entries: `choi, out: d⁴; work: 2d⁴; count: 1` size_t; `d² <= 64`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | none | the dimension, from 1 to 8 (`d*d` at most 64). | - |
| `choi` | `const rm_qinfo_complex *` | none | the Choi matrix, `d` to the fourth power finite complex numbers, Hermitian. | Not null. |
| `choi_len` | `size_t` | entries | Number of entries in `choi` (not bytes). | Exactly the entry count in the buffer size line. |
| `out` | `rm_qinfo_complex *` | none | room for `d` to the fourth power entries. | Not null. Writable. |
| `out_len` | `size_t` | entries | Number of entries in `out` (not bytes). | At least the entry count in the buffer size line. |
| `work` | `rm_qinfo_complex * *` | none | Scratch space. The function overwrites it. | Not null. Writable. Size in the buffer size line. |
| `work_len` | `size_t` | entries | Number of entries in `work` (not bytes). | At least the entry count in the buffer size line. |
| `count` | `size_t * *` | none | Output: number of operators or the dimension, written only on code 0. | Not null. Writable. Must not overlap another buffer. |
| `detail` | `rm_qinfo_error_detail * *` | none | Caller-owned error detail, or null. | May be null. Never code 3. |

  `d`: the dimension, from 1 to 8 (`d*d` at most 64). `choi`: the Choi matrix, `d` to the fourth power finite complex numbers, Hermitian. `out`: room for `d` to the fourth power entries. `work`: work space of twice that size.

- **Result:** the function returns an `int32_t` status. Zero means success. The number of operators, and the operators in `out`. The operators are not unique. Real values have no unit. Operator count; first `count * d²` entries written.
- **Single precision:** `rm_qinfo_kraus_from_choi_f32` does the same work in `float`. Its result has the same kind of unit.
- **Errors:** a non-zero status is `kind + 256 * (position + 1)`. Kind 1 (`RM_QINFO_INVALID_INPUT`) comes when `d` is less than 1 or `d*d` is more than 64, `choi` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `out` or `work` is too short, or the steps do not converge. Correct the argument at the position in the code. Kind 3 (`RM_QINFO_NULL_POINTER`) comes when a pointer other than `detail` is null, even when its length is zero. Pass a valid pointer. Kind 4 (`RM_QINFO_PANIC`) means a caught panic. Read `detail->reason` for the cause.
- **Example:** the code runs inside the frame that is shown in [Quick start](#quick-start). The text block after it is the real output.

```c
cx kraus[16];
size_t count;
OK(rm_qinfo_qubit_channel_kraus(RM_QINFO_CHANNEL_BIT_FLIP, 0.1, kraus, N(kraus), &count, NULL));
cx choi[16], out[16], work[32];
size_t n;
OK(rm_qinfo_choi_from_kraus(2, kraus, 4 * count, choi, N(choi), NULL));
OK(rm_qinfo_kraus_from_choi(2, choi, N(choi), out, N(out), work, N(work), &n, NULL));
printf("count %zu\n", n);
```

```text
count 2
```

- **Method:** It finds the eigenvalues and eigenvectors of the Choi matrix and scales each eigenvector by the root of its eigenvalue.

### `haar_state`

**In plain words:** Turns random numbers into a random pure state of a system. You need it to test a method on states that are chosen in the fairest way. The library makes no random numbers, so you give them.

- **Call:**

```c
int32_t rm_qinfo_haar_state(size_t d, const double *normals, size_t normals_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_error_detail *detail);
int32_t rm_qinfo_haar_state_f32(size_t d, const float *normals, size_t normals_len, rm_qinfo_complex_f32 *out, size_t out_len, rm_qinfo_error_detail *detail);
```

- **Inputs:** the first declaration uses `double` and `rm_qinfo_complex`. The `_f32` declaration has the same arguments with `float` and `rm_qinfo_complex_f32`. Buffer sizes in entries: `normals: 2d` real; `out: d`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | none | the dimension, from 1 to 64. | - |
| `normals` | `const double *` | none | exactly `2*d` finite random numbers from the standard normal distribution (mean 0, spread 1), without units. | Not null. |
| `normals_len` | `size_t` | entries | Number of entries in `normals` (not bytes). | Exactly the entry count in the buffer size line. |
| `out` | `rm_qinfo_complex *` | none | room for `d` complex numbers. | Not null. Writable. |
| `out_len` | `size_t` | entries | Number of entries in `out` (not bytes). | At least the entry count in the buffer size line. |
| `detail` | `rm_qinfo_error_detail * *` | none | Caller-owned error detail, or null. | May be null. Never code 3. |

  `d`: the dimension, from 1 to 64. `normals`: exactly `2*d` finite random numbers from the standard normal distribution (mean 0, spread 1), without units. `out`: room for `d` complex numbers.

- **Result:** the function returns an `int32_t` status. Zero means success. A ket of length 1, written into `out`. Real values have no unit. Haar state.
- **Single precision:** `rm_qinfo_haar_state_f32` does the same work in `float`. Its result has the same kind of unit.
- **Errors:** a non-zero status is `kind + 256 * (position + 1)`. Kind 1 (`RM_QINFO_INVALID_INPUT`) comes when `d` is outside 1 to 64, `normals` does not have exactly `2*d` finite numbers, `out` is too short, or all the numbers are zero. Correct the argument at the position in the code. Kind 3 (`RM_QINFO_NULL_POINTER`) comes when a pointer other than `detail` is null, even when its length is zero. Pass a valid pointer. Kind 4 (`RM_QINFO_PANIC`) means a caught panic. Read `detail->reason` for the cause.
- **Example:** the code runs inside the frame that is shown in [Quick start](#quick-start). The text block after it is the real output.

```c
double normals[4] = {0.3, -1.2, 0.8, 0.5};
cx out[2];
OK(rm_qinfo_haar_state(2, normals, N(normals), out, N(out), NULL));
showc(out, 2);
```

```text
(0.192847,-0.771389) (0.514259,0.321412)
```

- **Method:** It uses pairs of numbers as complex numbers and divides them by their total length.

### `haar_unitary`

**In plain words:** Turns random numbers into a random rotation of a system. A rotation is a table that keeps all lengths. You need it to test a method on rotations that are chosen in the fairest way.

- **Call:**

```c
int32_t rm_qinfo_haar_unitary(size_t d, const double *normals, size_t normals_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_error_detail *detail);
int32_t rm_qinfo_haar_unitary_f32(size_t d, const float *normals, size_t normals_len, rm_qinfo_complex_f32 *out, size_t out_len, rm_qinfo_error_detail *detail);
```

- **Inputs:** the first declaration uses `double` and `rm_qinfo_complex`. The `_f32` declaration has the same arguments with `float` and `rm_qinfo_complex_f32`. Buffer sizes in entries: `normals: 2d²` real; `out: d²`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | none | the dimension, from 1 to 64. | - |
| `normals` | `const double *` | none | exactly `2*d*d` finite random numbers from the standard normal distribution (mean 0, spread 1), without units. | Not null. |
| `normals_len` | `size_t` | entries | Number of entries in `normals` (not bytes). | Exactly the entry count in the buffer size line. |
| `out` | `rm_qinfo_complex *` | none | room for `d*d` complex numbers. | Not null. Writable. |
| `out_len` | `size_t` | entries | Number of entries in `out` (not bytes). | At least the entry count in the buffer size line. |
| `detail` | `rm_qinfo_error_detail * *` | none | Caller-owned error detail, or null. | May be null. Never code 3. |

  `d`: the dimension, from 1 to 64. `normals`: exactly `2*d*d` finite random numbers from the standard normal distribution (mean 0, spread 1), without units. `out`: room for `d*d` complex numbers.

- **Result:** the function returns an `int32_t` status. Zero means success. A unitary table, written into `out`, row-major. Real values have no unit. Haar unitary.
- **Single precision:** `rm_qinfo_haar_unitary_f32` does the same work in `float`. Its result has the same kind of unit.
- **Errors:** a non-zero status is `kind + 256 * (position + 1)`. Kind 1 (`RM_QINFO_INVALID_INPUT`) comes when `d` is outside 1 to 64, `normals` does not have exactly `2*d*d` finite numbers, `out` is too short, or two columns depend on each other, so that one has length zero after the other is removed. Correct the argument at the position in the code. Kind 3 (`RM_QINFO_NULL_POINTER`) comes when a pointer other than `detail` is null, even when its length is zero. Pass a valid pointer. Kind 4 (`RM_QINFO_PANIC`) means a caught panic. Read `detail->reason` for the cause.
- **Example:** the code runs inside the frame that is shown in [Quick start](#quick-start). The text block after it is the real output.

```c
double normals[8] = {0.3, -1.2, 0.8, 0.5, -0.4, 1.1, 0.9, -0.7};
cx out[4];
OK(rm_qinfo_haar_unitary(2, normals, N(normals), out, N(out), NULL));
showc(out, 4);
```

```text
(0.176166,-0.704664) (0.673942,-0.134965) (-0.234888,0.645942) (0.723154,-0.068072)
```

- **Method:** It makes the columns orthogonal one by one (the Gram-Schmidt method), with a positive real part on the diagonal of R.

### `gell_mann_vector`

**In plain words:** Tells you the coordinates of a state that has more than two levels. It does for a bigger system what the Bloch vector does for a qubit. This function is in the module `bloch`.

- **Call:**

```c
int32_t rm_qinfo_gell_mann_vector(size_t d, const rm_qinfo_complex *rho, size_t rho_len, double *out, size_t out_len, rm_qinfo_error_detail *detail);
int32_t rm_qinfo_gell_mann_vector_f32(size_t d, const rm_qinfo_complex_f32 *rho, size_t rho_len, float *out, size_t out_len, rm_qinfo_error_detail *detail);
```

- **Inputs:** the first declaration uses `double` and `rm_qinfo_complex`. The `_f32` declaration has the same arguments with `float` and `rm_qinfo_complex_f32`. Buffer sizes in entries: `rho: d²; out: d² - 1` real.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | none | the dimension, from 2 to 64. | - |
| `rho` | `const rm_qinfo_complex *` | none | the density matrix, `d` times `d` complex numbers, row-major, finite and Hermitian, without units. | Not null. |
| `rho_len` | `size_t` | entries | Number of entries in `rho` (not bytes). | Exactly the entry count in the buffer size line. |
| `out` | `double *` | none | room for `d*d-1` real numbers. | Not null. Writable. |
| `out_len` | `size_t` | entries | Number of entries in `out` (not bytes). | At least the entry count in the buffer size line. |
| `detail` | `rm_qinfo_error_detail * *` | none | Caller-owned error detail, or null. | May be null. Never code 3. |

  `d`: the dimension, from 2 to 64. `rho`: the density matrix, `d` times `d` complex numbers, row-major, finite and Hermitian, without units. `out`: room for `d*d-1` real numbers.

- **Result:** the function returns an `int32_t` status. Zero means success. `d*d-1` real numbers, written into `out`. For `d` = 2 they are the three Bloch numbers. Real values have no unit. Generalized Bloch coordinates, `2 <= d`.
- **Single precision:** `rm_qinfo_gell_mann_vector_f32` does the same work in `float`. Its result has the same kind of unit.
- **Errors:** a non-zero status is `kind + 256 * (position + 1)`. Kind 1 (`RM_QINFO_INVALID_INPUT`) comes when `d` is outside 2 to 64, `rho` has the wrong size, has an entry that is not finite, or is not Hermitian, or `out` is too short. Correct the argument at the position in the code. Kind 3 (`RM_QINFO_NULL_POINTER`) comes when a pointer other than `detail` is null, even when its length is zero. Pass a valid pointer. Kind 4 (`RM_QINFO_PANIC`) means a caught panic. Read `detail->reason` for the cause.
- **Example:** the code runs inside the frame that is shown in [Quick start](#quick-start). The text block after it is the real output.

```c
cx rho[4] = {{0.75, 0}, {0.25, 0}, {0.25, 0}, {0.25, 0}};
double out[3];
OK(rm_qinfo_gell_mann_vector(2, rho, N(rho), out, N(out), NULL));
showr(out, 3);
```

```text
0.5 0 0.5
```

- **Method:** It takes the trace of `rho` times each of the Gell-Mann matrices.

### `density_from_gell_mann`

**In plain words:** Builds a density matrix back from the coordinates of `gell_mann_vector`. You need it to return from the coordinates to the table. This function is in the module `bloch`.

- **Call:**

```c
int32_t rm_qinfo_density_from_gell_mann(size_t d, const double *r, size_t r_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_error_detail *detail);
int32_t rm_qinfo_density_from_gell_mann_f32(size_t d, const float *r, size_t r_len, rm_qinfo_complex_f32 *out, size_t out_len, rm_qinfo_error_detail *detail);
```

- **Inputs:** the first declaration uses `double` and `rm_qinfo_complex`. The `_f32` declaration has the same arguments with `float` and `rm_qinfo_complex_f32`. Buffer sizes in entries: `r: d² - 1` real; `out: d²`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | none | the dimension, from 2 to 64. | - |
| `r` | `const double *` | none | `d*d-1` finite real numbers, without units. | Not null. |
| `r_len` | `size_t` | entries | Number of entries in `r` (not bytes). | Exactly the entry count in the buffer size line. |
| `out` | `rm_qinfo_complex *` | none | room for `d*d` complex numbers. | Not null. Writable. |
| `out_len` | `size_t` | entries | Number of entries in `out` (not bytes). | At least the entry count in the buffer size line. |
| `detail` | `rm_qinfo_error_detail * *` | none | Caller-owned error detail, or null. | May be null. Never code 3. |

  `d`: the dimension, from 2 to 64. `r`: `d*d-1` finite real numbers, without units. `out`: room for `d*d` complex numbers.

- **Result:** the function returns an `int32_t` status. Zero means success. The density matrix with trace 1, written into `out`, row-major. Real values have no unit. Density matrix from Gell-Mann coordinates.
- **Single precision:** `rm_qinfo_density_from_gell_mann_f32` does the same work in `float`. Its result has the same kind of unit.
- **Errors:** a non-zero status is `kind + 256 * (position + 1)`. Kind 1 (`RM_QINFO_INVALID_INPUT`) comes when `d` is outside 2 to 64, `r` has the wrong length or an entry that is not finite, or `out` is too short. Correct the argument at the position in the code. Kind 3 (`RM_QINFO_NULL_POINTER`) comes when a pointer other than `detail` is null, even when its length is zero. Pass a valid pointer. Kind 4 (`RM_QINFO_PANIC`) means a caught panic. Read `detail->reason` for the cause.
- **Example:** the code runs inside the frame that is shown in [Quick start](#quick-start). The text block after it is the real output.

```c
double r[3] = {0.5, 0, 0.5};
cx out[4];
OK(rm_qinfo_density_from_gell_mann(2, r, N(r), out, N(out), NULL));
showc(out, 4);
```

```text
(0.75,0) (0.25,-0) (0.25,0) (0.25,0)
```

- **Method:** It adds the identity divided by `d` and each coordinate times its Gell-Mann matrix, halved.

### `pauli_channel_kraus`

**In plain words:** Gives you the Kraus operators of noise that flips a qubit by X, Y or Z with chances that you choose. You need it when the three chances differ. This function is in the module `channel`.

- **Call:**

```c
int32_t rm_qinfo_pauli_channel_kraus(double px, double py, double pz, rm_qinfo_complex *out, size_t out_len, size_t *count, rm_qinfo_error_detail *detail);
int32_t rm_qinfo_pauli_channel_kraus_f32(float px, float py, float pz, rm_qinfo_complex_f32 *out, size_t out_len, size_t *count, rm_qinfo_error_detail *detail);
```

- **Inputs:** the first declaration uses `double` and `rm_qinfo_complex`. The `_f32` declaration has the same arguments with `float` and `rm_qinfo_complex_f32`. Buffer sizes in entries: `out: 16; count: 1` size_t.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `px` | `double` | none | the chances of X, Y and Z errors, without units, each from 0 to 1. | Their sum must not be more than 1. |
| `py` | `double` | none | the chances of X, Y and Z errors, without units, each from 0 to 1. | Their sum must not be more than 1. |
| `pz` | `double` | none | the chances of X, Y and Z errors, without units, each from 0 to 1. | Their sum must not be more than 1. |
| `out` | `rm_qinfo_complex *` | none | room for 16 complex numbers. | Not null. Writable. |
| `out_len` | `size_t` | entries | Number of entries in `out` (not bytes). | At least the entry count in the buffer size line. |
| `count` | `size_t * *` | none | Output: number of operators or the dimension, written only on code 0. | Not null. Writable. Must not overlap another buffer. |
| `detail` | `rm_qinfo_error_detail * *` | none | Caller-owned error detail, or null. | May be null. Never code 3. |

  `px`, `py`, `pz`: the chances of X, Y and Z errors, without units, each from 0 to 1. Their sum must not be more than 1. `out`: room for 16 complex numbers.

- **Result:** the function returns an `int32_t` status. Zero means success. The number of operators (4). They are written into `out`, each as 4 numbers. Real values have no unit. Operator count; first `4 * count` entries written.
- **Single precision:** `rm_qinfo_pauli_channel_kraus_f32` does the same work in `float`. Its result has the same kind of unit.
- **Errors:** a non-zero status is `kind + 256 * (position + 1)`. Kind 1 (`RM_QINFO_INVALID_INPUT`) comes when a chance is not finite or is outside 0 to 1, the sum is more than 1, or `out` has fewer than 16 entries. Correct the argument at the position in the code. Kind 3 (`RM_QINFO_NULL_POINTER`) comes when a pointer other than `detail` is null, even when its length is zero. Pass a valid pointer. Kind 4 (`RM_QINFO_PANIC`) means a caught panic. Read `detail->reason` for the cause.
- **Example:** the code runs inside the frame that is shown in [Quick start](#quick-start). The text block after it is the real output.

```c
cx out[16];
size_t count;
OK(rm_qinfo_pauli_channel_kraus(0.1, 0.05, 0.2, out, N(out), &count, NULL));
printf("count %zu\n", count);
showc(out, 4 * count);
```

```text
count 4
(0.806226,0) (0,0) (0,0) (0.806226,0) (0,0) (0.316228,0) (0.316228,0) (0,0) (0,0) (0,-0.223607) (0,0.223607) (0,0) (0.447214,0) (0,0) (0,0) (-0.447214,0)
```

- **Method:** It scales the identity and the three Pauli matrices by the square roots of the chances.

### `generalized_amplitude_damping_kraus`

**In plain words:** Gives you the Kraus operators of a qubit that loses energy to a warm surrounding. You need it to model a qubit that relaxes toward a mixed state. This function is in the module `channel`.

- **Call:**

```c
int32_t rm_qinfo_generalized_amplitude_damping_kraus(double gamma, double p, rm_qinfo_complex *out, size_t out_len, size_t *count, rm_qinfo_error_detail *detail);
int32_t rm_qinfo_generalized_amplitude_damping_kraus_f32(float gamma, float p, rm_qinfo_complex_f32 *out, size_t out_len, size_t *count, rm_qinfo_error_detail *detail);
```

- **Inputs:** the first declaration uses `double` and `rm_qinfo_complex`. The `_f32` declaration has the same arguments with `float` and `rm_qinfo_complex_f32`. Buffer sizes in entries: `out: 16; count: 1` size_t.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `double` | none | the damping, without units, from 0 to 1. | - |
| `p` | `double` | none | the share of the first level in the final state, without units, from 0 to 1. | - |
| `out` | `rm_qinfo_complex *` | none | room for 16 complex numbers. | Not null. Writable. |
| `out_len` | `size_t` | entries | Number of entries in `out` (not bytes). | At least the entry count in the buffer size line. |
| `count` | `size_t * *` | none | Output: number of operators or the dimension, written only on code 0. | Not null. Writable. Must not overlap another buffer. |
| `detail` | `rm_qinfo_error_detail * *` | none | Caller-owned error detail, or null. | May be null. Never code 3. |

  `gamma`: the damping, without units, from 0 to 1. `p`: the share of the first level in the final state, without units, from 0 to 1. `out`: room for 16 complex numbers.

- **Result:** the function returns an `int32_t` status. Zero means success. The number of operators (4). They are written into `out`, each as 4 numbers. Real values have no unit. Operator count; first `4 * count` entries written.
- **Single precision:** `rm_qinfo_generalized_amplitude_damping_kraus_f32` does the same work in `float`. Its result has the same kind of unit.
- **Errors:** a non-zero status is `kind + 256 * (position + 1)`. Kind 1 (`RM_QINFO_INVALID_INPUT`) comes when `gamma` or `p` is not finite or is outside 0 to 1, or `out` has fewer than 16 entries. Correct the argument at the position in the code. Kind 3 (`RM_QINFO_NULL_POINTER`) comes when a pointer other than `detail` is null, even when its length is zero. Pass a valid pointer. Kind 4 (`RM_QINFO_PANIC`) means a caught panic. Read `detail->reason` for the cause.
- **Example:** the code runs inside the frame that is shown in [Quick start](#quick-start). The text block after it is the real output.

```c
cx out[16];
size_t count;
OK(rm_qinfo_generalized_amplitude_damping_kraus(0.2, 0.5, out, N(out), &count, NULL));
printf("count %zu\n", count);
showc(out, 4 * count);
```

```text
count 4
(0.707107,0) (0,0) (0,0) (0.632456,0) (0,0) (0.316228,0) (0,0) (0,0) (0.632456,0) (0,0) (0,0) (0.707107,0) (0,0) (0,0) (0.316228,0) (0,0)
```

- **Method:** It writes the four standard operators of this noise from `gamma` and `p`.

### `process_fidelity`

**In plain words:** Tells you how close a noisy channel is to the gate that you wanted. You need it to score a gate on real hardware. This function is in the module `channel`.

- **Call:**

```c
int32_t rm_qinfo_process_fidelity(size_t d, const rm_qinfo_complex *kraus, size_t kraus_len, const rm_qinfo_complex *target, size_t target_len, double *result, rm_qinfo_error_detail *detail);
int32_t rm_qinfo_process_fidelity_f32(size_t d, const rm_qinfo_complex_f32 *kraus, size_t kraus_len, const rm_qinfo_complex_f32 *target, size_t target_len, float *result, rm_qinfo_error_detail *detail);
```

- **Inputs:** the first declaration uses `double` and `rm_qinfo_complex`. The `_f32` declaration has the same arguments with `float` and `rm_qinfo_complex_f32`. Buffer sizes in entries: `kraus: nonempty multiple of d²; target: d²; result: 1` real.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | none | the dimension, from 1 to 64. | - |
| `kraus` | `const rm_qinfo_complex *` | none | the operators of the channel, `d` times `d` blocks, finite. | Not null. |
| `kraus_len` | `size_t` | entries | Number of entries in `kraus` (not bytes). | Exactly the entry count in the buffer size line. |
| `target` | `const rm_qinfo_complex *` | none | the table of the wanted gate, `d*d` finite complex numbers. | Not null. |
| `target_len` | `size_t` | entries | Number of entries in `target` (not bytes). | Exactly the entry count in the buffer size line. |
| `result` | `double * *` | none | Output: one value, written only on code 0. | Not null. Writable. Must not overlap another buffer. |
| `detail` | `rm_qinfo_error_detail * *` | none | Caller-owned error detail, or null. | May be null. Never code 3. |

  `d`: the dimension, from 1 to 64. `kraus`: the operators of the channel, `d` times `d` blocks, finite. `target`: the table of the wanted gate, `d*d` finite complex numbers.

- **Result:** the function returns an `int32_t` status. Zero means success. One real number, without units. 1 means the channel is the gate. Real values have no unit. Process fidelity.
- **Single precision:** `rm_qinfo_process_fidelity_f32` does the same work in `float`. Its result has the same kind of unit.
- **Errors:** a non-zero status is `kind + 256 * (position + 1)`. Kind 1 (`RM_QINFO_INVALID_INPUT`) comes when `d` is outside 1 to 64, `kraus` is empty, incomplete or not finite, or `target` has the wrong size or an entry that is not finite. Correct the argument at the position in the code. Kind 3 (`RM_QINFO_NULL_POINTER`) comes when a pointer other than `detail` is null, even when its length is zero. Pass a valid pointer. Kind 4 (`RM_QINFO_PANIC`) means a caught panic. Read `detail->reason` for the cause.
- **Example:** the code runs inside the frame that is shown in [Quick start](#quick-start). The text block after it is the real output.

```c
cx kraus[16];
size_t count;
OK(rm_qinfo_qubit_channel_kraus(RM_QINFO_CHANNEL_BIT_FLIP, 0.1, kraus, N(kraus), &count, NULL));
cx id[4] = {{1, 0}, {0, 0}, {0, 0}, {1, 0}};
double r;
OK(rm_qinfo_process_fidelity(2, kraus, 4 * count, id, N(id), &r, NULL));
showr(&r, 1);
```

```text
0.9
```

- **Method:** It sums the squared sizes of the traces of the target times each operator, and divides by `d` squared.

### `average_gate_fidelity`

**In plain words:** Tells you how well a channel acts on an average input, compared with the gate that you wanted. You need it when you want the usual score for a gate. This function is in the module `channel`.

- **Call:**

```c
int32_t rm_qinfo_average_gate_fidelity(size_t d, const rm_qinfo_complex *kraus, size_t kraus_len, const rm_qinfo_complex *target, size_t target_len, double *result, rm_qinfo_error_detail *detail);
int32_t rm_qinfo_average_gate_fidelity_f32(size_t d, const rm_qinfo_complex_f32 *kraus, size_t kraus_len, const rm_qinfo_complex_f32 *target, size_t target_len, float *result, rm_qinfo_error_detail *detail);
```

- **Inputs:** the first declaration uses `double` and `rm_qinfo_complex`. The `_f32` declaration has the same arguments with `float` and `rm_qinfo_complex_f32`. Buffer sizes in entries: `kraus: nonempty multiple of d²; target: d²; result: 1` real.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | none | The dimension. | - |
| `kraus` | `const rm_qinfo_complex *` | none | See the description above. | Not null. |
| `kraus_len` | `size_t` | entries | Number of entries in `kraus` (not bytes). | Exactly the entry count in the buffer size line. |
| `target` | `const rm_qinfo_complex *` | none | See the description above. | Not null. |
| `target_len` | `size_t` | entries | Number of entries in `target` (not bytes). | Exactly the entry count in the buffer size line. |
| `result` | `double * *` | none | Output: one value, written only on code 0. | Not null. Writable. Must not overlap another buffer. |
| `detail` | `rm_qinfo_error_detail * *` | none | Caller-owned error detail, or null. | May be null. Never code 3. |

  The same as `process_fidelity`: `d`, `kraus` and `target`.

- **Result:** the function returns an `int32_t` status. Zero means success. One real number, without units. 1 means a perfect gate. Real values have no unit. Average gate fidelity.
- **Single precision:** `rm_qinfo_average_gate_fidelity_f32` does the same work in `float`. Its result has the same kind of unit.
- **Errors:** a non-zero status is `kind + 256 * (position + 1)`. Kind 1 (`RM_QINFO_INVALID_INPUT`) comes when the same inputs are wrong as for `process_fidelity`. Correct the argument at the position in the code. Kind 3 (`RM_QINFO_NULL_POINTER`) comes when a pointer other than `detail` is null, even when its length is zero. Pass a valid pointer. Kind 4 (`RM_QINFO_PANIC`) means a caught panic. Read `detail->reason` for the cause.
- **Example:** the code runs inside the frame that is shown in [Quick start](#quick-start). The text block after it is the real output.

```c
cx kraus[16];
size_t count;
OK(rm_qinfo_qubit_channel_kraus(RM_QINFO_CHANNEL_BIT_FLIP, 0.1, kraus, N(kraus), &count, NULL));
cx id[4] = {{1, 0}, {0, 0}, {0, 0}, {1, 0}};
double r;
OK(rm_qinfo_average_gate_fidelity(2, kraus, 4 * count, id, N(id), &r, NULL));
showr(&r, 1);
```

```text
0.933333
```

- **Method:** It computes (`d` times the process fidelity + 1) divided by (`d` + 1).

### `partial_trace_multi`

**In plain words:** Cuts away any set of parts from a system that has many parts. You need it when you have three or more parts. This function is in the module `composite`.

- **Call:**

```c
int32_t rm_qinfo_partial_trace_multi(const size_t *dims, size_t dims_len, const int32_t *keep, size_t keep_len, const rm_qinfo_complex *rho, size_t rho_len, rm_qinfo_complex *out, size_t out_len, size_t *count, rm_qinfo_error_detail *detail);
int32_t rm_qinfo_partial_trace_multi_f32(const size_t *dims, size_t dims_len, const int32_t *keep, size_t keep_len, const rm_qinfo_complex_f32 *rho, size_t rho_len, rm_qinfo_complex_f32 *out, size_t out_len, size_t *count, rm_qinfo_error_detail *detail);
```

- **Inputs:** the first declaration uses `double` and `rm_qinfo_complex`. The `_f32` declaration has the same arguments with `float` and `rm_qinfo_complex_f32`. Buffer sizes in entries: `dims: k` size_t; `keep: k` integer codes 0 or 1, at most 64; `rho: n²; out: m²; count: 1` size_t.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dims` | `const size_t *` | none | the size of each part, each at least 1, with a product of at most 64. | Not null. |
| `dims_len` | `size_t` | entries | Number of entries in `dims` (not bytes). | Exactly the entry count in the buffer size line. |
| `keep` | `const int32_t *` | code | one yes or no for each part. | Not null. |
| `keep_len` | `size_t` | entries | Number of entries in `keep` (not bytes). | Exactly the entry count in the buffer size line. |
| `rho` | `const rm_qinfo_complex *` | none | the joint table, finite. | Not null. |
| `rho_len` | `size_t` | entries | Number of entries in `rho` (not bytes). | Exactly the entry count in the buffer size line. |
| `out` | `rm_qinfo_complex *` | none | room for the kept table. | Not null. Writable. |
| `out_len` | `size_t` | entries | Number of entries in `out` (not bytes). | At least the entry count in the buffer size line. |
| `count` | `size_t * *` | none | Output: number of operators or the dimension, written only on code 0. | Not null. Writable. Must not overlap another buffer. |
| `detail` | `rm_qinfo_error_detail * *` | none | Caller-owned error detail, or null. | May be null. Never code 3. |

  `dims`: the size of each part, each at least 1, with a product of at most 64. `keep`: one yes or no for each part. `rho`: the joint table, finite. `out`: room for the kept table.

- **Result:** the function returns an `int32_t` status. Zero means success. The size of the kept table, and the table itself in `out`, row-major. Real values have no unit. Output dimension `m`.
- **Single precision:** `rm_qinfo_partial_trace_multi_f32` does the same work in `float`. Its result has the same kind of unit.
- **Errors:** a non-zero status is `kind + 256 * (position + 1)`. Kind 1 (`RM_QINFO_INVALID_INPUT`) comes when `dims` is empty, has a zero, or has a product above 64, `keep` has a different length, `rho` has the wrong size or an entry that is not finite, or `out` is too short. Correct the argument at the position in the code. Kind 3 (`RM_QINFO_NULL_POINTER`) comes when a pointer other than `detail` is null, even when its length is zero. Pass a valid pointer. Kind 4 (`RM_QINFO_PANIC`) means a caught panic. Read `detail->reason` for the cause.
- **Example:** the code runs inside the frame that is shown in [Quick start](#quick-start). The text block after it is the real output.

```c
cx w[16] = {[0] = {0.4, 0}, [3] = {0.3, 0}, [5] = {0.1, 0}, [10] = {0.1, 0}, [12] = {0.3, 0}, [15] = {0.4, 0}};
size_t dims[2] = {2, 2};
int32_t keep[2] = {1, 0};
cx out[16];
size_t m;
OK(rm_qinfo_partial_trace_multi(dims, N(dims), keep, N(keep), w, N(w), out, N(out), &m, NULL));
printf("m %zu\n", m);
showc(out, m * m);
```

```text
m 2
(0.5,0) (0,0) (0,0) (0.5,0)
```

- **Method:** It sums over the parts that you drop.

### `permute_subsystems`

**In plain words:** Changes the order of the parts of a system. You need it when a function expects the parts in another order. This function is in the module `composite`.

- **Call:**

```c
int32_t rm_qinfo_permute_subsystems(const size_t *dims, size_t dims_len, const size_t *perm, size_t perm_len, const rm_qinfo_complex *rho, size_t rho_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_error_detail *detail);
int32_t rm_qinfo_permute_subsystems_f32(const size_t *dims, size_t dims_len, const size_t *perm, size_t perm_len, const rm_qinfo_complex_f32 *rho, size_t rho_len, rm_qinfo_complex_f32 *out, size_t out_len, rm_qinfo_error_detail *detail);
```

- **Inputs:** the first declaration uses `double` and `rm_qinfo_complex`. The `_f32` declaration has the same arguments with `float` and `rm_qinfo_complex_f32`. Buffer sizes in entries: `dims, perm: k` size_t; `rho, out: n²`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dims` | `const size_t *` | none | the size of each part, each at least 1, with a product of at most 64. | Not null. |
| `dims_len` | `size_t` | entries | Number of entries in `dims` (not bytes). | Exactly the entry count in the buffer size line. |
| `perm` | `const size_t *` | none | the new order. | Not null. Output part `s` is input part `perm[s]`. |
| `perm_len` | `size_t` | entries | Number of entries in `perm` (not bytes). | Exactly the entry count in the buffer size line. |
| `rho` | `const rm_qinfo_complex *` | none | the table, finite. | Not null. |
| `rho_len` | `size_t` | entries | Number of entries in `rho` (not bytes). | Exactly the entry count in the buffer size line. |
| `out` | `rm_qinfo_complex *` | none | room for the table. | Not null. Writable. |
| `out_len` | `size_t` | entries | Number of entries in `out` (not bytes). | At least the entry count in the buffer size line. |
| `detail` | `rm_qinfo_error_detail * *` | none | Caller-owned error detail, or null. | May be null. Never code 3. |

  `dims`: the size of each part, each at least 1, with a product of at most 64. `perm`: the new order. Output part `s` is input part `perm[s]`. `rho`: the table, finite. `out`: room for the table.

- **Result:** the function returns an `int32_t` status. Zero means success. The reordered table, written into `out`, row-major. Real values have no unit. Permuted matrix.
- **Single precision:** `rm_qinfo_permute_subsystems_f32` does the same work in `float`. Its result has the same kind of unit.
- **Errors:** a non-zero status is `kind + 256 * (position + 1)`. Kind 1 (`RM_QINFO_INVALID_INPUT`) comes when `dims` is empty, has a zero, or has a product above 64, `perm` is not a re-ordering of the numbers 0 up to the number of parts, `rho` has the wrong size or an entry that is not finite, or `out` is too short. Correct the argument at the position in the code. Kind 3 (`RM_QINFO_NULL_POINTER`) comes when a pointer other than `detail` is null, even when its length is zero. Pass a valid pointer. Kind 4 (`RM_QINFO_PANIC`) means a caught panic. Read `detail->reason` for the cause.
- **Example:** the code runs inside the frame that is shown in [Quick start](#quick-start). The text block after it is the real output.

```c
cx rho[16] = {[0] = {0.5, 0}, [5] = {0.3, 0}, [10] = {0.2, 0}};
size_t dims[2] = {2, 2}, perm[2] = {1, 0};
cx out[16];
OK(rm_qinfo_permute_subsystems(dims, N(dims), perm, N(perm), rho, N(rho), out, N(out), NULL));
showc(out, 16);
```

```text
(0.5,0) (0,0) (0,0) (0,0) (0,0) (0.2,0) (0,0) (0,0) (0,0) (0,0) (0.3,0) (0,0) (0,0) (0,0) (0,0) (0,0)
```

- **Method:** It moves each entry to the place that the new order gives.

### `concurrence_pure`

**In plain words:** Tells you how strongly two qubits are linked when you know their pure state exactly. You need it for a ket of two qubits. This function is in the module `concurrence`.

- **Call:**

```c
int32_t rm_qinfo_concurrence_pure(const rm_qinfo_complex *psi, size_t psi_len, double *result, rm_qinfo_error_detail *detail);
int32_t rm_qinfo_concurrence_pure_f32(const rm_qinfo_complex_f32 *psi, size_t psi_len, float *result, rm_qinfo_error_detail *detail);
```

- **Inputs:** the first declaration uses `double` and `rm_qinfo_complex`. The `_f32` declaration has the same arguments with `float` and `rm_qinfo_complex_f32`. Buffer sizes in entries: `psi: 4; result: 1` real.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `psi` | `const rm_qinfo_complex *` | none | the ket of two qubits, 4 finite complex numbers. | Not null. They need not be normal. |
| `psi_len` | `size_t` | entries | Number of entries in `psi` (not bytes). | Exactly the entry count in the buffer size line. |
| `result` | `double * *` | none | Output: one value, written only on code 0. | Not null. Writable. Must not overlap another buffer. |
| `detail` | `rm_qinfo_error_detail * *` | none | Caller-owned error detail, or null. | May be null. Never code 3. |

  `psi`: the ket of two qubits, 4 finite complex numbers. They need not be normal.

- **Result:** the function returns an `int32_t` status. Zero means success. One real number from 0 to 1. Real values have no unit. Pure-state concurrence.
- **Single precision:** `rm_qinfo_concurrence_pure_f32` does the same work in `float`. Its result has the same kind of unit.
- **Errors:** a non-zero status is `kind + 256 * (position + 1)`. Kind 1 (`RM_QINFO_INVALID_INPUT`) comes when `psi` does not have 4 entries, has an entry that is not finite, or has length zero. Correct the argument at the position in the code. Kind 3 (`RM_QINFO_NULL_POINTER`) comes when a pointer other than `detail` is null, even when its length is zero. Pass a valid pointer. Kind 4 (`RM_QINFO_PANIC`) means a caught panic. Read `detail->reason` for the cause.
- **Example:** the code runs inside the frame that is shown in [Quick start](#quick-start). The text block after it is the real output.

```c
cx psi[4] = {{0.7071067811865476, 0}, {0, 0}, {0, 0}, {0.7071067811865476, 0}};
double r;
OK(rm_qinfo_concurrence_pure(psi, N(psi), &r, NULL));
showr(&r, 1);
```

```text
1
```

- **Method:** It computes twice the size of (first times last minus the two middle entries), divided by the squared length.

### `i_concurrence`

**In plain words:** Tells you how strongly the two parts of a pure state are linked, when the parts can be larger than a qubit. This function is in the module `concurrence`.

- **Call:**

```c
int32_t rm_qinfo_i_concurrence(size_t da, size_t db, const rm_qinfo_complex *psi, size_t psi_len, double *result, rm_qinfo_error_detail *detail);
int32_t rm_qinfo_i_concurrence_f32(size_t da, size_t db, const rm_qinfo_complex_f32 *psi, size_t psi_len, float *result, rm_qinfo_error_detail *detail);
```

- **Inputs:** the first declaration uses `double` and `rm_qinfo_complex`. The `_f32` declaration has the same arguments with `float` and `rm_qinfo_complex_f32`. Buffer sizes in entries: `psi: da db; result: 1` real.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `da` | `size_t` | none | the sizes of the two parts, at least 1. | - |
| `db` | `size_t` | none | the sizes of the two parts, at least 1. | - |
| `psi` | `const rm_qinfo_complex *` | none | the ket, `da*db` finite complex numbers. | Not null. |
| `psi_len` | `size_t` | entries | Number of entries in `psi` (not bytes). | Exactly the entry count in the buffer size line. |
| `result` | `double * *` | none | Output: one value, written only on code 0. | Not null. Writable. Must not overlap another buffer. |
| `detail` | `rm_qinfo_error_detail * *` | none | Caller-owned error detail, or null. | May be null. Never code 3. |

  `da`, `db`: the sizes of the two parts, at least 1. `psi`: the ket, `da*db` finite complex numbers.

- **Result:** the function returns an `int32_t` status. Zero means success. One real number, without units. Real values have no unit. I-concurrence.
- **Single precision:** `rm_qinfo_i_concurrence_f32` does the same work in `float`. Its result has the same kind of unit.
- **Errors:** a non-zero status is `kind + 256 * (position + 1)`. Kind 1 (`RM_QINFO_INVALID_INPUT`) comes when a size is not valid, or `psi` has the wrong length, has an entry that is not finite, or has length zero. Correct the argument at the position in the code. Kind 3 (`RM_QINFO_NULL_POINTER`) comes when a pointer other than `detail` is null, even when its length is zero. Pass a valid pointer. Kind 4 (`RM_QINFO_PANIC`) means a caught panic. Read `detail->reason` for the cause.
- **Example:** the code runs inside the frame that is shown in [Quick start](#quick-start). The text block after it is the real output.

```c
cx psi[4] = {{0.7071067811865476, 0}, {0, 0}, {0, 0}, {0.7071067811865476, 0}};
double r;
OK(rm_qinfo_i_concurrence(2, 2, psi, N(psi), &r, NULL));
showr(&r, 1);
```

```text
1
```

- **Method:** It sums the squares of all 2 by 2 minors of the ket written as a table.

### `conditional_entropy`

**In plain words:** Tells you how much uncertainty is left in part A when you know part B. The result can be negative for entangled states. This function is in the module `entropy`.

- **Call:**

```c
int32_t rm_qinfo_conditional_entropy(size_t da, size_t db, const rm_qinfo_complex *rho, size_t rho_len, rm_qinfo_complex *work, size_t work_len, double *result, rm_qinfo_error_detail *detail);
int32_t rm_qinfo_conditional_entropy_f32(size_t da, size_t db, const rm_qinfo_complex_f32 *rho, size_t rho_len, rm_qinfo_complex_f32 *work, size_t work_len, float *result, rm_qinfo_error_detail *detail);
```

- **Inputs:** the first declaration uses `double` and `rm_qinfo_complex`. The `_f32` declaration has the same arguments with `float` and `rm_qinfo_complex_f32`. Buffer sizes in entries: `rho: n²; work: 3n²; result: 1` real.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `da` | `size_t` | none | the sizes of the two parts, at least 1, with a product of at most 64. | - |
| `db` | `size_t` | none | the sizes of the two parts, at least 1, with a product of at most 64. | - |
| `rho` | `const rm_qinfo_complex *` | none | the joint density matrix, finite, Hermitian and positive semidefinite. | Not null. |
| `rho_len` | `size_t` | entries | Number of entries in `rho` (not bytes). | Exactly the entry count in the buffer size line. |
| `work` | `rm_qinfo_complex * *` | none | Scratch space. The function overwrites it. | Not null. Writable. Size in the buffer size line. |
| `work_len` | `size_t` | entries | Number of entries in `work` (not bytes). | At least the entry count in the buffer size line. |
| `result` | `double * *` | bits | Output: one value, written only on code 0. | Not null. Writable. Must not overlap another buffer. |
| `detail` | `rm_qinfo_error_detail * *` | none | Caller-owned error detail, or null. | May be null. Never code 3. |

  `da`, `db`: the sizes of the two parts, at least 1, with a product of at most 64. `rho`: the joint density matrix, finite, Hermitian and positive semidefinite. `work`: work space for three full tables.

- **Result:** the function returns an `int32_t` status. Zero means success. One real number, in bits. Real values have bits. Conditional entropy, bits.
- **Single precision:** `rm_qinfo_conditional_entropy_f32` does the same work in `float`. Its result has the same kind of unit.
- **Errors:** a non-zero status is `kind + 256 * (position + 1)`. Kind 1 (`RM_QINFO_INVALID_INPUT`) comes when a size is not valid, `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the steps do not converge. Correct the argument at the position in the code. Kind 3 (`RM_QINFO_NULL_POINTER`) comes when a pointer other than `detail` is null, even when its length is zero. Pass a valid pointer. Kind 4 (`RM_QINFO_PANIC`) means a caught panic. Read `detail->reason` for the cause.
- **Example:** the code runs inside the frame that is shown in [Quick start](#quick-start). The text block after it is the real output.

```c
cx w[16] = {[0] = {0.4, 0}, [3] = {0.3, 0}, [5] = {0.1, 0}, [10] = {0.1, 0}, [12] = {0.3, 0}, [15] = {0.4, 0}};
cx work[48];
double r;
OK(rm_qinfo_conditional_entropy(2, 2, w, N(w), work, N(work), &r, NULL));
showr(&r, 1);
```

```text
0.35678
```

- **Method:** It takes the entropy of the whole state minus the entropy of part B.

### `mutual_information`

**In plain words:** Tells you how much part A and part B know about each other. You need it to measure all links between two parts. This function is in the module `entropy`.

- **Call:**

```c
int32_t rm_qinfo_mutual_information(size_t da, size_t db, const rm_qinfo_complex *rho, size_t rho_len, rm_qinfo_complex *work, size_t work_len, double *result, rm_qinfo_error_detail *detail);
int32_t rm_qinfo_mutual_information_f32(size_t da, size_t db, const rm_qinfo_complex_f32 *rho, size_t rho_len, rm_qinfo_complex_f32 *work, size_t work_len, float *result, rm_qinfo_error_detail *detail);
```

- **Inputs:** the first declaration uses `double` and `rm_qinfo_complex`. The `_f32` declaration has the same arguments with `float` and `rm_qinfo_complex_f32`. Buffer sizes in entries: `rho: n²; work: 3n²; result: 1` real.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `da` | `size_t` | none | See the description above. | - |
| `db` | `size_t` | none | See the description above. | - |
| `rho` | `const rm_qinfo_complex *` | none | See the description above. | Not null. |
| `rho_len` | `size_t` | entries | Number of entries in `rho` (not bytes). | Exactly the entry count in the buffer size line. |
| `work` | `rm_qinfo_complex * *` | none | Scratch space. The function overwrites it. | Not null. Writable. Size in the buffer size line. |
| `work_len` | `size_t` | entries | Number of entries in `work` (not bytes). | At least the entry count in the buffer size line. |
| `result` | `double * *` | bits | Output: one value, written only on code 0. | Not null. Writable. Must not overlap another buffer. |
| `detail` | `rm_qinfo_error_detail * *` | none | Caller-owned error detail, or null. | May be null. Never code 3. |

  The same as `conditional_entropy`: `da`, `db`, `rho` and `work`.

- **Result:** the function returns an `int32_t` status. Zero means success. One real number, 0 or more, in bits. Real values have bits. Mutual information, bits.
- **Single precision:** `rm_qinfo_mutual_information_f32` does the same work in `float`. Its result has the same kind of unit.
- **Errors:** a non-zero status is `kind + 256 * (position + 1)`. Kind 1 (`RM_QINFO_INVALID_INPUT`) comes when the same inputs are wrong as for `conditional_entropy`. Correct the argument at the position in the code. Kind 3 (`RM_QINFO_NULL_POINTER`) comes when a pointer other than `detail` is null, even when its length is zero. Pass a valid pointer. Kind 4 (`RM_QINFO_PANIC`) means a caught panic. Read `detail->reason` for the cause.
- **Example:** the code runs inside the frame that is shown in [Quick start](#quick-start). The text block after it is the real output.

```c
cx w[16] = {[0] = {0.4, 0}, [3] = {0.3, 0}, [5] = {0.1, 0}, [10] = {0.1, 0}, [12] = {0.3, 0}, [15] = {0.4, 0}};
cx work[48];
double r;
OK(rm_qinfo_mutual_information(2, 2, w, N(w), work, N(work), &r, NULL));
showr(&r, 1);
```

```text
0.64322
```

- **Method:** It adds the entropies of the two parts and subtracts the entropy of the whole state.

### `hilbert_schmidt_distance`

**In plain words:** Tells you how far apart two tables are, entry by entry. You need it for a quick distance without work space. This function is in the module `distance`.

- **Call:**

```c
int32_t rm_qinfo_hilbert_schmidt_distance(size_t d, const rm_qinfo_complex *rho, size_t rho_len, const rm_qinfo_complex *sigma, size_t sigma_len, double *result, rm_qinfo_error_detail *detail);
int32_t rm_qinfo_hilbert_schmidt_distance_f32(size_t d, const rm_qinfo_complex_f32 *rho, size_t rho_len, const rm_qinfo_complex_f32 *sigma, size_t sigma_len, float *result, rm_qinfo_error_detail *detail);
```

- **Inputs:** the first declaration uses `double` and `rm_qinfo_complex`. The `_f32` declaration has the same arguments with `float` and `rm_qinfo_complex_f32`. Buffer sizes in entries: `rho, sigma: d²; result: 1` real.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | none | the dimension, from 1 to 64. | - |
| `rho` | `const rm_qinfo_complex *` | none | two Hermitian tables, `d*d` finite complex numbers each, without units. | Not null. |
| `rho_len` | `size_t` | entries | Number of entries in `rho` (not bytes). | Exactly the entry count in the buffer size line. |
| `sigma` | `const rm_qinfo_complex *` | none | two Hermitian tables, `d*d` finite complex numbers each, without units. | Not null. |
| `sigma_len` | `size_t` | entries | Number of entries in `sigma` (not bytes). | Exactly the entry count in the buffer size line. |
| `result` | `double * *` | none | Output: one value, written only on code 0. | Not null. Writable. Must not overlap another buffer. |
| `detail` | `rm_qinfo_error_detail * *` | none | Caller-owned error detail, or null. | May be null. Never code 3. |

  `d`: the dimension, from 1 to 64. `rho`, `sigma`: two Hermitian tables, `d*d` finite complex numbers each, without units.

- **Result:** the function returns an `int32_t` status. Zero means success. One real number, 0 or more. 0 means that the tables are equal. Real values have no unit. Hilbert-Schmidt distance.
- **Single precision:** `rm_qinfo_hilbert_schmidt_distance_f32` does the same work in `float`. Its result has the same kind of unit.
- **Errors:** a non-zero status is `kind + 256 * (position + 1)`. Kind 1 (`RM_QINFO_INVALID_INPUT`) comes when `d` is not valid, or a table has the wrong size, has an entry that is not finite, or is not Hermitian. Correct the argument at the position in the code. Kind 3 (`RM_QINFO_NULL_POINTER`) comes when a pointer other than `detail` is null, even when its length is zero. Pass a valid pointer. Kind 4 (`RM_QINFO_PANIC`) means a caught panic. Read `detail->reason` for the cause.
- **Example:** the code runs inside the frame that is shown in [Quick start](#quick-start). The text block after it is the real output.

```c
cx rho[4] = {{0.75, 0}, {0.25, 0}, {0.25, 0}, {0.25, 0}};
cx sig[4] = {{0.5, 0}, {0, 0}, {0, 0}, {0.5, 0}};
double r;
OK(rm_qinfo_hilbert_schmidt_distance(2, rho, N(rho), sig, N(sig), &r, NULL));
showr(&r, 1);
```

```text
0.5
```

- **Method:** It takes the square root of the sum of the squared sizes of the differences, scaled to avoid overflow.

### `jensen_shannon_divergence`

**In plain words:** Tells you how different two states are, on a scale from 0 to 1 bit. You need it when you want a smooth number that is the same in both directions. This function is in the module `distance`.

- **Call:**

```c
int32_t rm_qinfo_jensen_shannon_divergence(size_t d, const rm_qinfo_complex *rho, size_t rho_len, const rm_qinfo_complex *sigma, size_t sigma_len, rm_qinfo_complex *work, size_t work_len, double *result, rm_qinfo_error_detail *detail);
int32_t rm_qinfo_jensen_shannon_divergence_f32(size_t d, const rm_qinfo_complex_f32 *rho, size_t rho_len, const rm_qinfo_complex_f32 *sigma, size_t sigma_len, rm_qinfo_complex_f32 *work, size_t work_len, float *result, rm_qinfo_error_detail *detail);
```

- **Inputs:** the first declaration uses `double` and `rm_qinfo_complex`. The `_f32` declaration has the same arguments with `float` and `rm_qinfo_complex_f32`. Buffer sizes in entries: `rho, sigma: d²; work: 2d²; result: 1` real.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | none | the dimension, from 1 to 64. | - |
| `rho` | `const rm_qinfo_complex *` | none | two density matrices, finite, Hermitian and positive semidefinite, without units. | Not null. |
| `rho_len` | `size_t` | entries | Number of entries in `rho` (not bytes). | Exactly the entry count in the buffer size line. |
| `sigma` | `const rm_qinfo_complex *` | none | two density matrices, finite, Hermitian and positive semidefinite, without units. | Not null. |
| `sigma_len` | `size_t` | entries | Number of entries in `sigma` (not bytes). | Exactly the entry count in the buffer size line. |
| `work` | `rm_qinfo_complex * *` | none | Scratch space. The function overwrites it. | Not null. Writable. Size in the buffer size line. |
| `work_len` | `size_t` | entries | Number of entries in `work` (not bytes). | At least the entry count in the buffer size line. |
| `result` | `double * *` | bits | Output: one value, written only on code 0. | Not null. Writable. Must not overlap another buffer. |
| `detail` | `rm_qinfo_error_detail * *` | none | Caller-owned error detail, or null. | May be null. Never code 3. |

  `d`: the dimension, from 1 to 64. `rho`, `sigma`: two density matrices, finite, Hermitian and positive semidefinite, without units. `work`: work space of at least `2*d*d` entries.

- **Result:** the function returns an `int32_t` status. Zero means success. One real number from 0 to 1, in bits. Real values have bits. Jensen-Shannon divergence, bits.
- **Single precision:** `rm_qinfo_jensen_shannon_divergence_f32` does the same work in `float`. Its result has the same kind of unit.
- **Errors:** a non-zero status is `kind + 256 * (position + 1)`. Kind 1 (`RM_QINFO_INVALID_INPUT`) comes when `d` is not valid, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the eigenvalue steps do not converge. Correct the argument at the position in the code. Kind 3 (`RM_QINFO_NULL_POINTER`) comes when a pointer other than `detail` is null, even when its length is zero. Pass a valid pointer. Kind 4 (`RM_QINFO_PANIC`) means a caught panic. Read `detail->reason` for the cause.
- **Example:** the code runs inside the frame that is shown in [Quick start](#quick-start). The text block after it is the real output.

```c
cx rho[4] = {{0.75, 0}, {0.25, 0}, {0.25, 0}, {0.25, 0}};
cx sig[4] = {{0.5, 0}, {0, 0}, {0, 0}, {0.5, 0}};
cx work[8];
double r;
OK(rm_qinfo_jensen_shannon_divergence(2, rho, N(rho), sig, N(sig), work, N(work), &r, NULL));
showr(&r, 1);
```

```text
0.107414
```

- **Method:** It takes the entropy of the mean of the two states, minus the mean of their two entropies.

### `realign`

**In plain words:** Rearranges the entries of a two-part state into a new table. You need it as the first step of the realignment test for entanglement. This function is in the module `ppt`.

- **Call:**

```c
int32_t rm_qinfo_realign(size_t da, size_t db, const rm_qinfo_complex *rho, size_t rho_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_error_detail *detail);
int32_t rm_qinfo_realign_f32(size_t da, size_t db, const rm_qinfo_complex_f32 *rho, size_t rho_len, rm_qinfo_complex_f32 *out, size_t out_len, rm_qinfo_error_detail *detail);
```

- **Inputs:** the first declaration uses `double` and `rm_qinfo_complex`. The `_f32` declaration has the same arguments with `float` and `rm_qinfo_complex_f32`. Buffer sizes in entries: `rho, out: n²`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `da` | `size_t` | none | the sizes of the two parts, at least 1, with `da*db` at most 64 and `da*da` at most 64. | - |
| `db` | `size_t` | none | the sizes of the two parts, at least 1, with `da*db` at most 64 and `da*da` at most 64. | - |
| `rho` | `const rm_qinfo_complex *` | none | the joint table, finite and Hermitian. | Not null. |
| `rho_len` | `size_t` | entries | Number of entries in `rho` (not bytes). | Exactly the entry count in the buffer size line. |
| `out` | `rm_qinfo_complex *` | none | room for `da*da*db*db` entries. | Not null. Writable. |
| `out_len` | `size_t` | entries | Number of entries in `out` (not bytes). | At least the entry count in the buffer size line. |
| `detail` | `rm_qinfo_error_detail * *` | none | Caller-owned error detail, or null. | May be null. Never code 3. |

  `da`, `db`: the sizes of the two parts, at least 1, with `da*db` at most 64 and `da*da` at most 64. `rho`: the joint table, finite and Hermitian. `out`: room for `da*da*db*db` entries.

- **Result:** the function returns an `int32_t` status. Zero means success. The new table, written into `out`, row-major. Real values have no unit. Realigned matrix.
- **Single precision:** `rm_qinfo_realign_f32` does the same work in `float`. Its result has the same kind of unit.
- **Errors:** a non-zero status is `kind + 256 * (position + 1)`. Kind 1 (`RM_QINFO_INVALID_INPUT`) comes when a size is not valid, `rho` has the wrong size, has an entry that is not finite, or is not Hermitian, or `out` is too short. Correct the argument at the position in the code. Kind 3 (`RM_QINFO_NULL_POINTER`) comes when a pointer other than `detail` is null, even when its length is zero. Pass a valid pointer. Kind 4 (`RM_QINFO_PANIC`) means a caught panic. Read `detail->reason` for the cause.
- **Example:** the code runs inside the frame that is shown in [Quick start](#quick-start). The text block after it is the real output.

```c
cx w[16] = {[0] = {0.4, 0}, [3] = {0.3, 0}, [5] = {0.1, 0}, [10] = {0.1, 0}, [12] = {0.3, 0}, [15] = {0.4, 0}};
cx out[16];
OK(rm_qinfo_realign(2, 2, w, N(w), out, N(out), NULL));
showc(out, 16);
```

```text
(0.4,0) (0,-0) (0,0) (0.1,0) (0,-0) (0.3,-0) (0,-0) (0,-0) (0,0) (0,0) (0.3,0) (0,0) (0.1,0) (0,-0) (0,0) (0.4,0)
```

- **Method:** It moves each entry to a new row and column by a fixed rule.

### `ccnr_norm`

**In plain words:** Gives you a number that can show that a state is entangled. If the number is more than 1 for a state with trace 1, the state is entangled. This function is in the module `ppt`.

- **Call:**

```c
int32_t rm_qinfo_ccnr_norm(size_t da, size_t db, const rm_qinfo_complex *rho, size_t rho_len, rm_qinfo_complex *work, size_t work_len, double *result, rm_qinfo_error_detail *detail);
int32_t rm_qinfo_ccnr_norm_f32(size_t da, size_t db, const rm_qinfo_complex_f32 *rho, size_t rho_len, rm_qinfo_complex_f32 *work, size_t work_len, float *result, rm_qinfo_error_detail *detail);
```

- **Inputs:** the first declaration uses `double` and `rm_qinfo_complex`. The `_f32` declaration has the same arguments with `float` and `rm_qinfo_complex_f32`. Buffer sizes in entries: `rho: n²; work: 2n²; result: 1` real.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `da` | `size_t` | none | as for `realign`. | - |
| `db` | `size_t` | none | as for `realign`. | - |
| `rho` | `const rm_qinfo_complex *` | none | as for `realign`. | Not null. |
| `rho_len` | `size_t` | entries | Number of entries in `rho` (not bytes). | Exactly the entry count in the buffer size line. |
| `work` | `rm_qinfo_complex * *` | none | Scratch space. The function overwrites it. | Not null. Writable. Size in the buffer size line. |
| `work_len` | `size_t` | entries | Number of entries in `work` (not bytes). | At least the entry count in the buffer size line. |
| `result` | `double * *` | none | Output: one value, written only on code 0. | Not null. Writable. Must not overlap another buffer. |
| `detail` | `rm_qinfo_error_detail * *` | none | Caller-owned error detail, or null. | May be null. Never code 3. |

  `da`, `db`, `rho`: as for `realign`. `work`: work space of at least `da*da*db*db + 2*da` to the fourth power entries.

- **Result:** the function returns an `int32_t` status. Zero means success. One real number, 0 or more, without units. Real values have no unit. CCNR norm.
- **Single precision:** `rm_qinfo_ccnr_norm_f32` does the same work in `float`. Its result has the same kind of unit.
- **Errors:** a non-zero status is `kind + 256 * (position + 1)`. Kind 1 (`RM_QINFO_INVALID_INPUT`) comes when a size or `rho` is not valid, `work` is too short, or the eigenvalue steps do not converge. Correct the argument at the position in the code. Kind 3 (`RM_QINFO_NULL_POINTER`) comes when a pointer other than `detail` is null, even when its length is zero. Pass a valid pointer. Kind 4 (`RM_QINFO_PANIC`) means a caught panic. Read `detail->reason` for the cause.
- **Example:** the code runs inside the frame that is shown in [Quick start](#quick-start). The text block after it is the real output.

```c
cx w[16] = {[0] = {0.4, 0}, [3] = {0.3, 0}, [5] = {0.1, 0}, [10] = {0.1, 0}, [12] = {0.3, 0}, [15] = {0.4, 0}};
cx work[32];
double r;
OK(rm_qinfo_ccnr_norm(2, 2, w, N(w), work, N(work), &r, NULL));
showr(&r, 1);
```

```text
code 1281
```

- **Method:** It sums the square roots of the eigenvalues of the realigned table times its conjugate transpose.

### `superoperator_from_choi`

**In plain words:** Changes the Choi matrix of a channel into its superoperator. You need it to move between the two forms. This function is in the module `represent`.

- **Call:**

```c
int32_t rm_qinfo_superoperator_from_choi(size_t d, const rm_qinfo_complex *choi, size_t choi_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_error_detail *detail);
int32_t rm_qinfo_superoperator_from_choi_f32(size_t d, const rm_qinfo_complex_f32 *choi, size_t choi_len, rm_qinfo_complex_f32 *out, size_t out_len, rm_qinfo_error_detail *detail);
```

- **Inputs:** the first declaration uses `double` and `rm_qinfo_complex`. The `_f32` declaration has the same arguments with `float` and `rm_qinfo_complex_f32`. Buffer sizes in entries: `choi, out: d⁴; d² <= 64`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | none | the dimension, from 1 to 8. | - |
| `choi` | `const rm_qinfo_complex *` | none | `d` to the fourth power finite complex numbers. | Not null. |
| `choi_len` | `size_t` | entries | Number of entries in `choi` (not bytes). | Exactly the entry count in the buffer size line. |
| `out` | `rm_qinfo_complex *` | none | room for the same number of entries. | Not null. Writable. |
| `out_len` | `size_t` | entries | Number of entries in `out` (not bytes). | At least the entry count in the buffer size line. |
| `detail` | `rm_qinfo_error_detail * *` | none | Caller-owned error detail, or null. | May be null. Never code 3. |

  `d`: the dimension, from 1 to 8. `choi`: `d` to the fourth power finite complex numbers. `out`: room for the same number of entries.

- **Result:** the function returns an `int32_t` status. Zero means success. The superoperator, written into `out`. Real values have no unit. Superoperator.
- **Single precision:** `rm_qinfo_superoperator_from_choi_f32` does the same work in `float`. Its result has the same kind of unit.
- **Errors:** a non-zero status is `kind + 256 * (position + 1)`. Kind 1 (`RM_QINFO_INVALID_INPUT`) comes when `d` is not valid, `choi` has the wrong size or an entry that is not finite, or `out` is too short. Correct the argument at the position in the code. Kind 3 (`RM_QINFO_NULL_POINTER`) comes when a pointer other than `detail` is null, even when its length is zero. Pass a valid pointer. Kind 4 (`RM_QINFO_PANIC`) means a caught panic. Read `detail->reason` for the cause.
- **Example:** the code runs inside the frame that is shown in [Quick start](#quick-start). The text block after it is the real output.

```c
cx kraus[16];
size_t count;
OK(rm_qinfo_qubit_channel_kraus(RM_QINFO_CHANNEL_BIT_FLIP, 0.1, kraus, N(kraus), &count, NULL));
cx choi[16], sup[16];
OK(rm_qinfo_choi_from_kraus(2, kraus, 4 * count, choi, N(choi), NULL));
OK(rm_qinfo_superoperator_from_choi(2, choi, N(choi), sup, N(sup), NULL));
showc(sup, 16);
```

```text
(0.9,0) (0,0) (0,0) (0.1,0) (0,0) (0.9,0) (0.1,0) (0,0) (0,0) (0.1,0) (0.9,0) (0,0) (0.1,0) (0,0) (0,0) (0.9,0)
```

- **Method:** It copies each entry to a new place by a fixed rule.

### `choi_from_superoperator`

**In plain words:** Changes the superoperator of a channel into its Choi matrix. It is the inverse of `superoperator_from_choi`. This function is in the module `represent`.

- **Call:**

```c
int32_t rm_qinfo_choi_from_superoperator(size_t d, const rm_qinfo_complex *superop, size_t superop_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_error_detail *detail);
int32_t rm_qinfo_choi_from_superoperator_f32(size_t d, const rm_qinfo_complex_f32 *superop, size_t superop_len, rm_qinfo_complex_f32 *out, size_t out_len, rm_qinfo_error_detail *detail);
```

- **Inputs:** the first declaration uses `double` and `rm_qinfo_complex`. The `_f32` declaration has the same arguments with `float` and `rm_qinfo_complex_f32`. Buffer sizes in entries: `superop, out: d⁴; d² <= 64`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | none | the dimension, from 1 to 8. | - |
| `superop` | `const rm_qinfo_complex *` | none | `d` to the fourth power finite complex numbers. | Not null. |
| `superop_len` | `size_t` | entries | Number of entries in `superop` (not bytes). | Exactly the entry count in the buffer size line. |
| `out` | `rm_qinfo_complex *` | none | room for the same number of entries. | Not null. Writable. |
| `out_len` | `size_t` | entries | Number of entries in `out` (not bytes). | At least the entry count in the buffer size line. |
| `detail` | `rm_qinfo_error_detail * *` | none | Caller-owned error detail, or null. | May be null. Never code 3. |

  `d`: the dimension, from 1 to 8. `superop`: `d` to the fourth power finite complex numbers. `out`: room for the same number of entries.

- **Result:** the function returns an `int32_t` status. Zero means success. The Choi matrix, written into `out`. Real values have no unit. Choi matrix.
- **Single precision:** `rm_qinfo_choi_from_superoperator_f32` does the same work in `float`. Its result has the same kind of unit.
- **Errors:** a non-zero status is `kind + 256 * (position + 1)`. Kind 1 (`RM_QINFO_INVALID_INPUT`) comes when `d` is not valid, `superop` has the wrong size or an entry that is not finite, or `out` is too short. Correct the argument at the position in the code. Kind 3 (`RM_QINFO_NULL_POINTER`) comes when a pointer other than `detail` is null, even when its length is zero. Pass a valid pointer. Kind 4 (`RM_QINFO_PANIC`) means a caught panic. Read `detail->reason` for the cause.
- **Example:** the code runs inside the frame that is shown in [Quick start](#quick-start). The text block after it is the real output.

```c
cx kraus[16];
size_t count;
OK(rm_qinfo_qubit_channel_kraus(RM_QINFO_CHANNEL_BIT_FLIP, 0.1, kraus, N(kraus), &count, NULL));
cx choi[16], sup[16];
OK(rm_qinfo_choi_from_kraus(2, kraus, 4 * count, choi, N(choi), NULL));
OK(rm_qinfo_superoperator_from_kraus(2, kraus, 4 * count, sup, N(sup), NULL));
OK(rm_qinfo_choi_from_superoperator(2, sup, N(sup), choi, N(choi), NULL));
showc(choi, 16);
```

```text
(0.9,0) (0,0) (0,0) (0.9,0) (0,0) (0.1,0) (0.1,0) (0,0) (0,0) (0.1,0) (0.1,0) (0,0) (0.9,0) (0,0) (0,0) (0.9,0)
```

- **Method:** It copies each entry to a new place by a fixed rule.

### `trace_preserving_defect`

**In plain words:** Tells you how far a channel is from keeping the total chance equal to 1. 0 means that the channel is exact. This function is in the module `represent`.

- **Call:**

```c
int32_t rm_qinfo_trace_preserving_defect(size_t d, const rm_qinfo_complex *choi, size_t choi_len, double *result, rm_qinfo_error_detail *detail);
int32_t rm_qinfo_trace_preserving_defect_f32(size_t d, const rm_qinfo_complex_f32 *choi, size_t choi_len, float *result, rm_qinfo_error_detail *detail);
```

- **Inputs:** the first declaration uses `double` and `rm_qinfo_complex`. The `_f32` declaration has the same arguments with `float` and `rm_qinfo_complex_f32`. Buffer sizes in entries: `choi: d⁴; result: 1` real.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | none | the dimension, from 1 to 8. | - |
| `choi` | `const rm_qinfo_complex *` | none | the Choi matrix, `d` to the fourth power finite complex numbers. | Not null. |
| `choi_len` | `size_t` | entries | Number of entries in `choi` (not bytes). | Exactly the entry count in the buffer size line. |
| `result` | `double * *` | none | Output: one value, written only on code 0. | Not null. Writable. Must not overlap another buffer. |
| `detail` | `rm_qinfo_error_detail * *` | none | Caller-owned error detail, or null. | May be null. Never code 3. |

  `d`: the dimension, from 1 to 8. `choi`: the Choi matrix, `d` to the fourth power finite complex numbers.

- **Result:** the function returns an `int32_t` status. Zero means success. One real number, 0 or more, without units. Real values have no unit. Trace-preserving defect.
- **Single precision:** `rm_qinfo_trace_preserving_defect_f32` does the same work in `float`. Its result has the same kind of unit.
- **Errors:** a non-zero status is `kind + 256 * (position + 1)`. Kind 1 (`RM_QINFO_INVALID_INPUT`) comes when `d` is not valid, or `choi` has the wrong size or an entry that is not finite. Correct the argument at the position in the code. Kind 3 (`RM_QINFO_NULL_POINTER`) comes when a pointer other than `detail` is null, even when its length is zero. Pass a valid pointer. Kind 4 (`RM_QINFO_PANIC`) means a caught panic. Read `detail->reason` for the cause.
- **Example:** the code runs inside the frame that is shown in [Quick start](#quick-start). The text block after it is the real output.

```c
cx kraus[16];
size_t count;
OK(rm_qinfo_qubit_channel_kraus(RM_QINFO_CHANNEL_BIT_FLIP, 0.1, kraus, N(kraus), &count, NULL));
cx choi[16], sup[16];
OK(rm_qinfo_choi_from_kraus(2, kraus, 4 * count, choi, N(choi), NULL));
double r;
OK(rm_qinfo_trace_preserving_defect(2, choi, N(choi), &r, NULL));
showr(&r, 1);
```

```text
1.11022e-16
```

- **Method:** It takes the output partial trace of the Choi matrix, subtracts the identity and reports the largest entry size.

### `unital_defect`

**In plain words:** Tells you how far a channel is from keeping the fully mixed state unchanged. 0 means that it does. This function is in the module `represent`.

- **Call:**

```c
int32_t rm_qinfo_unital_defect(size_t d, const rm_qinfo_complex *choi, size_t choi_len, double *result, rm_qinfo_error_detail *detail);
int32_t rm_qinfo_unital_defect_f32(size_t d, const rm_qinfo_complex_f32 *choi, size_t choi_len, float *result, rm_qinfo_error_detail *detail);
```

- **Inputs:** the first declaration uses `double` and `rm_qinfo_complex`. The `_f32` declaration has the same arguments with `float` and `rm_qinfo_complex_f32`. Buffer sizes in entries: `choi: d⁴; result: 1` real.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | none | the dimension, from 1 to 8. | - |
| `choi` | `const rm_qinfo_complex *` | none | the Choi matrix, `d` to the fourth power finite complex numbers. | Not null. |
| `choi_len` | `size_t` | entries | Number of entries in `choi` (not bytes). | Exactly the entry count in the buffer size line. |
| `result` | `double * *` | none | Output: one value, written only on code 0. | Not null. Writable. Must not overlap another buffer. |
| `detail` | `rm_qinfo_error_detail * *` | none | Caller-owned error detail, or null. | May be null. Never code 3. |

  `d`: the dimension, from 1 to 8. `choi`: the Choi matrix, `d` to the fourth power finite complex numbers.

- **Result:** the function returns an `int32_t` status. Zero means success. One real number, 0 or more, without units. Real values have no unit. Unital defect.
- **Single precision:** `rm_qinfo_unital_defect_f32` does the same work in `float`. Its result has the same kind of unit.
- **Errors:** a non-zero status is `kind + 256 * (position + 1)`. Kind 1 (`RM_QINFO_INVALID_INPUT`) comes when `d` is not valid, or `choi` has the wrong size or an entry that is not finite. Correct the argument at the position in the code. Kind 3 (`RM_QINFO_NULL_POINTER`) comes when a pointer other than `detail` is null, even when its length is zero. Pass a valid pointer. Kind 4 (`RM_QINFO_PANIC`) means a caught panic. Read `detail->reason` for the cause.
- **Example:** the code runs inside the frame that is shown in [Quick start](#quick-start). The text block after it is the real output.

```c
cx kraus[16];
size_t count;
OK(rm_qinfo_qubit_channel_kraus(RM_QINFO_CHANNEL_BIT_FLIP, 0.1, kraus, N(kraus), &count, NULL));
cx choi[16], sup[16];
OK(rm_qinfo_choi_from_kraus(2, kraus, 4 * count, choi, N(choi), NULL));
double r;
OK(rm_qinfo_unital_defect(2, choi, N(choi), &r, NULL));
showr(&r, 1);
```

```text
1.11022e-16
```

- **Method:** It takes the input partial trace of the Choi matrix, subtracts the identity and reports the largest entry size.

### `stinespring_from_kraus`

**In plain words:** Packs the Kraus operators of a channel into one tall table. The tall table shows the channel as a rotation of a larger system. This function is in the module `represent`.

- **Call:**

```c
int32_t rm_qinfo_stinespring_from_kraus(size_t d, const rm_qinfo_complex *kraus, size_t kraus_len, rm_qinfo_complex *out, size_t out_len, size_t *count, rm_qinfo_error_detail *detail);
int32_t rm_qinfo_stinespring_from_kraus_f32(size_t d, const rm_qinfo_complex_f32 *kraus, size_t kraus_len, rm_qinfo_complex_f32 *out, size_t out_len, size_t *count, rm_qinfo_error_detail *detail);
```

- **Inputs:** the first declaration uses `double` and `rm_qinfo_complex`. The `_f32` declaration has the same arguments with `float` and `rm_qinfo_complex_f32`. Buffer sizes in entries: `kraus, out: same length, a nonempty multiple of d²; count: 1` size_t.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | none | the dimension. | - |
| `kraus` | `const rm_qinfo_complex *` | none | the operators, each `d*d` finite complex numbers. | Not null. |
| `kraus_len` | `size_t` | entries | Number of entries in `kraus` (not bytes). | Exactly the entry count in the buffer size line. |
| `out` | `rm_qinfo_complex *` | none | room for one entry for each entry of `kraus`. | Not null. Writable. |
| `out_len` | `size_t` | entries | Number of entries in `out` (not bytes). | At least the entry count in the buffer size line. |
| `count` | `size_t * *` | none | Output: number of operators or the dimension, written only on code 0. | Not null. Writable. Must not overlap another buffer. |
| `detail` | `rm_qinfo_error_detail * *` | none | Caller-owned error detail, or null. | May be null. Never code 3. |

  `d`: the dimension. `kraus`: the operators, each `d*d` finite complex numbers. `out`: room for one entry for each entry of `kraus`.

- **Result:** the function returns an `int32_t` status. Zero means success. The number of operators, and the tall table in `out`. Real values have no unit. Operator count.
- **Single precision:** `rm_qinfo_stinespring_from_kraus_f32` does the same work in `float`. Its result has the same kind of unit.
- **Errors:** a non-zero status is `kind + 256 * (position + 1)`. Kind 1 (`RM_QINFO_INVALID_INPUT`) comes when `d` is not valid, `kraus` is empty, incomplete or not finite, or `out` is too short. Correct the argument at the position in the code. Kind 3 (`RM_QINFO_NULL_POINTER`) comes when a pointer other than `detail` is null, even when its length is zero. Pass a valid pointer. Kind 4 (`RM_QINFO_PANIC`) means a caught panic. Read `detail->reason` for the cause.
- **Example:** the code runs inside the frame that is shown in [Quick start](#quick-start). The text block after it is the real output.

```c
cx kraus[16];
size_t count;
OK(rm_qinfo_qubit_channel_kraus(RM_QINFO_CHANNEL_BIT_FLIP, 0.1, kraus, N(kraus), &count, NULL));
cx v[16];
size_t n;
OK(rm_qinfo_stinespring_from_kraus(2, kraus, 4 * count, v, N(v), &n, NULL));
printf("n %zu\n", n);
showc(v, 4 * n);
```

```text
n 2
(0.948683,0) (0,0) (0,0) (0.316228,0) (0,0) (0.948683,0) (0.316228,0) (0,0)
```

- **Method:** It places the operators one above the other in a fixed order.

### `kraus_from_stinespring`

**In plain words:** Takes the Kraus operators back out of the tall table of `stinespring_from_kraus`. This function is in the module `represent`.

- **Call:**

```c
int32_t rm_qinfo_kraus_from_stinespring(size_t d, size_t n, const rm_qinfo_complex *v, size_t v_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_error_detail *detail);
int32_t rm_qinfo_kraus_from_stinespring_f32(size_t d, size_t n, const rm_qinfo_complex_f32 *v, size_t v_len, rm_qinfo_complex_f32 *out, size_t out_len, rm_qinfo_error_detail *detail);
```

- **Inputs:** the first declaration uses `double` and `rm_qinfo_complex`. The `_f32` declaration has the same arguments with `float` and `rm_qinfo_complex_f32`. Buffer sizes in entries: `v, out: n d²`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | none | the dimension. | - |
| `n` | `size_t` | none | the number of operators. | - |
| `v` | `const rm_qinfo_complex *` | none | the tall table, `n*d` by `d`, finite. | Not null. |
| `v_len` | `size_t` | entries | Number of entries in `v` (not bytes). | Exactly the entry count in the buffer size line. |
| `out` | `rm_qinfo_complex *` | none | room for `n*d*d` entries. | Not null. Writable. |
| `out_len` | `size_t` | entries | Number of entries in `out` (not bytes). | At least the entry count in the buffer size line. |
| `detail` | `rm_qinfo_error_detail * *` | none | Caller-owned error detail, or null. | May be null. Never code 3. |

  `d`: the dimension. `n`: the number of operators. `v`: the tall table, `n*d` by `d`, finite. `out`: room for `n*d*d` entries.

- **Result:** the function returns an `int32_t` status. Zero means success. The `n` operators, written into `out`. Real values have no unit. Kraus operators.
- **Single precision:** `rm_qinfo_kraus_from_stinespring_f32` does the same work in `float`. Its result has the same kind of unit.
- **Errors:** a non-zero status is `kind + 256 * (position + 1)`. Kind 1 (`RM_QINFO_INVALID_INPUT`) comes when `d` or `n` is not valid, `v` has the wrong size or an entry that is not finite, or `out` is too short. Correct the argument at the position in the code. Kind 3 (`RM_QINFO_NULL_POINTER`) comes when a pointer other than `detail` is null, even when its length is zero. Pass a valid pointer. Kind 4 (`RM_QINFO_PANIC`) means a caught panic. Read `detail->reason` for the cause.
- **Example:** the code runs inside the frame that is shown in [Quick start](#quick-start). The text block after it is the real output.

```c
cx kraus[16];
size_t count;
OK(rm_qinfo_qubit_channel_kraus(RM_QINFO_CHANNEL_BIT_FLIP, 0.1, kraus, N(kraus), &count, NULL));
cx v[16], out[16];
size_t n;
OK(rm_qinfo_stinespring_from_kraus(2, kraus, 4 * count, v, N(v), &n, NULL));
OK(rm_qinfo_kraus_from_stinespring(2, n, v, 4 * n, out, 4 * n, NULL));
showc(out, 4 * n);
```

```text
(0.948683,0) (0,0) (0,0) (0.948683,0) (0,0) (0.316228,0) (0.316228,0) (0,0)
```

- **Method:** It cuts the tall table into blocks of `d` rows.

### `complementary_channel`

**In plain words:** Tells you what the surroundings of a system learn when a channel acts on it. This function is in the module `represent`.

- **Call:**

```c
int32_t rm_qinfo_complementary_channel(size_t d, const rm_qinfo_complex *kraus, size_t kraus_len, const rm_qinfo_complex *rho, size_t rho_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_complex *work, size_t work_len, size_t *count, rm_qinfo_error_detail *detail);
int32_t rm_qinfo_complementary_channel_f32(size_t d, const rm_qinfo_complex_f32 *kraus, size_t kraus_len, const rm_qinfo_complex_f32 *rho, size_t rho_len, rm_qinfo_complex_f32 *out, size_t out_len, rm_qinfo_complex_f32 *work, size_t work_len, size_t *count, rm_qinfo_error_detail *detail);
```

- **Inputs:** the first declaration uses `double` and `rm_qinfo_complex`. The `_f32` declaration has the same arguments with `float` and `rm_qinfo_complex_f32`. Buffer sizes in entries: `rho: d²; out: n²; work: kraus length; count: 1` size_t.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `size_t` | none | the dimension. | - |
| `kraus` | `const rm_qinfo_complex *` | none | the operators, finite. | Not null. |
| `kraus_len` | `size_t` | entries | Number of entries in `kraus` (not bytes). | Exactly the entry count in the buffer size line. |
| `rho` | `const rm_qinfo_complex *` | none | the state, `d*d` finite complex numbers. | Not null. |
| `rho_len` | `size_t` | entries | Number of entries in `rho` (not bytes). | Exactly the entry count in the buffer size line. |
| `out` | `rm_qinfo_complex *` | none | room for `n*n` entries, with `n` the number of operators. | Not null. Writable. |
| `out_len` | `size_t` | entries | Number of entries in `out` (not bytes). | At least the entry count in the buffer size line. |
| `work` | `rm_qinfo_complex * *` | none | Scratch space. The function overwrites it. | Not null. Writable. Size in the buffer size line. |
| `work_len` | `size_t` | entries | Number of entries in `work` (not bytes). | At least the entry count in the buffer size line. |
| `count` | `size_t * *` | none | Output: number of operators or the dimension, written only on code 0. | Not null. Writable. Must not overlap another buffer. |
| `detail` | `rm_qinfo_error_detail * *` | none | Caller-owned error detail, or null. | May be null. Never code 3. |

  `d`: the dimension. `kraus`: the operators, finite. `rho`: the state, `d*d` finite complex numbers. `out`: room for `n*n` entries, with `n` the number of operators. `work`: work space of `n*d*d` entries.

- **Result:** the function returns an `int32_t` status. Zero means success. The number of operators `n`, and the `n` by `n` table in `out`. Real values have no unit. Output dimension `n`, the operator count.
- **Single precision:** `rm_qinfo_complementary_channel_f32` does the same work in `float`. Its result has the same kind of unit.
- **Errors:** a non-zero status is `kind + 256 * (position + 1)`. Kind 1 (`RM_QINFO_INVALID_INPUT`) comes when an input is not valid, or `out` or `work` is too short. Correct the argument at the position in the code. Kind 3 (`RM_QINFO_NULL_POINTER`) comes when a pointer other than `detail` is null, even when its length is zero. Pass a valid pointer. Kind 4 (`RM_QINFO_PANIC`) means a caught panic. Read `detail->reason` for the cause.
- **Example:** the code runs inside the frame that is shown in [Quick start](#quick-start). The text block after it is the real output.

```c
cx kraus[16];
size_t count;
OK(rm_qinfo_qubit_channel_kraus(RM_QINFO_CHANNEL_BIT_FLIP, 0.1, kraus, N(kraus), &count, NULL));
cx rho1[4] = {{1, 0}, {0, 0}, {0, 0}, {0, 0}};
cx out[16], work[8];
size_t n;
OK(rm_qinfo_complementary_channel(2, kraus, 4 * count, rho1, N(rho1), out, N(out), work, 4 * count, &n, NULL));
printf("n %zu\n", n);
showc(out, n * n);
```

```text
n 2
(0.9,0) (0,0) (0,0) (0.1,0)
```

- **Method:** It computes the trace of K_m times `rho` times the conjugate transpose of K_l for each pair of operators.


## Errors

All 108 computation exports return `int32_t`. Zero (`RM_QINFO_OK`) means success.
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

## Number types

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

## Accuracy

The C functions have no formulas of their own. The test suite replays every test row of the Rust core through the C functions, for `f64` and for `f32`, and compares the result bits with the Rust result. They are the same.

The Rust core was compared with high-precision calculations at 60 digits and with numpy and scipy in `float64`. The [validation report](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/validation-report.json) covers 31 functions. For each function and precision it lists the number of test rows, the largest error that was measured (`worst`) and the allowed limit (`k`), both in units of the tolerance of the test. The largest measured error is 13.3 percent of its limit (the function `fidelity`, precision f64). The numbers describe the test rows. They are not a guarantee for all inputs. The distance of Bures between states that are nearly equal has larger limits. Renyi orders near 1, other than exactly 1, were not measured.

## Release notes

The newest release is first. Only the changes that a C user can see are here. For the full list, read [CHANGELOG.md](https://github.com/ricemath/ricemath-qinfo/blob/main/CHANGELOG.md).

### Unreleased

- C library: a static and a shared library with a header file. Each function is there for `f64` and for `f32`. Errors come back in a struct that you own. It is in this repository and in no package registry. Build it from a checkout.

### Core library 0.1.1 (2026-12-08)

- The C library follows the functions of the Rust crate `ricemath-qinfo`. This release has a new README for users. It has no change in the functions.

### Core library 0.1.0 (2026-12-08)

- First release of `ricemath-qinfo` on crates.io. It works with `f32` and `f64`, uses no unsafe code and no allocation, and has the functions that the C library calls.

## Help

If you find an error or you have a question, open an issue on the [issues page](https://github.com/ricemath/ricemath-qinfo/issues).

## Technical notes

- The header `capi/include/ricemath_qinfo.h` is generated from the exports. The gate checks that it is current. To make it again, run `python3 -I tools/gen_capi.py`.
- The core forbids unsafe code and allocates nothing. `capi/` uses unsafe code only at the C boundary, to borrow the storage of the caller.
- The no_std archive supplies a panic handler that does not return; it loops. Firmware must link only one Rust static library. Without `std`, the panic handler returns no error code.
- The gate compiles `capi/examples/example.c` against the static and the shared library and compares the output with the block in Quick start. A Rust test, `capi/tests/page_examples.rs`, compiles and runs every example block of this page and compares its output with the text block after it.
- The library has no state between calls: no thread-local storage, no static mutable storage, no locks.
- For the full preconditions of each function, read the Rust functions in `src/` and their specs in `spec/`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-qinfo/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-qinfo/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
