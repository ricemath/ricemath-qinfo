# ricemath-qinfo, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-qinfo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-qinfo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-qinfo/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-qinfo/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-qinfo/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-qinfo/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-qinfo/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-qinfo/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-qinfo/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-qinfo/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-qinfo/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-qinfo/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-qinfo/blob/main/vb/README.md)

ricemath-qinfo is a library of ready-made calculations about quantum information. Quantum information is the science of storing and moving data in very small physical systems, such as a single atom or a particle of light. A person who builds or tests such a system needs numbers that say what state it is in, how much noise hurts it, and how strongly its parts are linked. This library gives those numbers. Students, researchers and engineers use it, and so do programmers who write tools for them. For example, you can give the library the description of two atoms and ask how strongly they are linked. The library gives you one number between 0 and 1. The library does not make random numbers and does not use a network. You give it plain lists of numbers, and it gives you plain numbers back.

This page covers the C library of ricemath-qinfo. It has 54 functions. Each function is there for `double` (`f64`) and for `float` (`f32`). The header `ricemath_qinfo.h` also works in C++: it has an `extern "C"` block.

## Install

The C library is in this repository and in no package registry. Build it from a checkout. You need git, a C compiler (a C99 compiler is enough) and Rust 1.85 or newer.

```sh
git clone https://github.com/ricemath/ricemath-qinfo
cd ricemath-qinfo
cargo build --release -p ricemath-qinfo-capi
```

This makes a static library `target/release/libricemath_qinfo_capi.a` and a shared library `target/release/libricemath_qinfo_capi.so`. The steps on this page are for Linux. The header is `capi/include/ricemath_qinfo.h`.

Import line:

```c
#include "ricemath_qinfo.h"
```

Compile and link a program `prog.c` with the static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_qinfo_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link the shared library and tell the system where it is when you run the program:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_qinfo_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

The shared library records its short name (`libricemath_qinfo_capi.so`), not the build folder. A program finds it in the folder you give with `-L`, in `LD_LIBRARY_PATH`, or in a standard system folder once it is installed there.

## Quick start

The first program reduces a Bell state to one qubit and prints the result. A Bell state is a state of two qubits that are fully linked. The reduced state of one qubit is the maximally mixed state, so the entropy is 1 bit.

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    rm_qinfo_complex rho[16] = {{0}};
    rho[0].re = 0.5; rho[3].re = 0.5; rho[12].re = 0.5; rho[15].re = 0.5;
    rm_qinfo_complex part[4] = {{0}};
    rm_qinfo_complex work[4] = {{0}};
    double entropy = 0;
    int32_t rc = rm_qinfo_partial_trace(2, 2, RM_QINFO_SUBSYSTEM_A, rho, 16, part, 4, NULL);
    if (rc == RM_QINFO_OK) {
        rc = rm_qinfo_von_neumann_entropy(2, part, 4, work, 4, &entropy, NULL);
    }
    printf("code %d, entropy %g bits\n", (int)rc, entropy);
    return 0;
}
```

```text
code 0, entropy 1 bits
```

The second program gives a wrong dimension (0) to `rm_qinfo_purity`. The call returns a code, not a crash. The error detail says which input is wrong and why.

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    rm_qinfo_complex rho[4] = {{1, 0}, {0, 0}, {0, 0}, {0, 0}};
    double purity = 0;
    rm_qinfo_error_detail detail;
    int32_t rc = rm_qinfo_purity(0, rho, 4, &purity, &detail);
    if (rc != RM_QINFO_OK) {
        printf("code=%d kind=%s position=%d field=%s reason=%s\n", (int)rc,
               rm_qinfo_error_kind_name(rc), (int)(rc / 256 - 1), detail.field, detail.reason);
    }
    return 0;
}
```

```text
code=257 kind=invalid_input position=0 field=d reason=must be in 1 ..= MAX_DIM
```


## Prebuilt archives

Prebuilt C archives are on GitHub Releases: https://github.com/ricemath/ricemath-qinfo/releases

Each archive is named `ricemath-qinfo-capi-<version>-<target>.tar.gz`.
On Windows, the name ends in `.zip`.
Archives for a fixed processor level have the level at the end of the name:
`ricemath-qinfo-capi-<version>-<target>-<level>`.

Use the normal archive (the first row of each target) unless you know that all your processors have a higher level.
Every normal archive is built for the baseline processor of its target.
The level builds have no fused multiply-add, so their results have the same bits as the normal archive.

| Archive | Target | Level | Use |
| --- | --- | --- | --- |
| `ricemath-qinfo-capi-<version>-x86_64-unknown-linux-gnu` | Linux, x86-64 | baseline | normal, recommended |
| `ricemath-qinfo-capi-<version>-aarch64-unknown-linux-gnu` | Linux, ARM64 | baseline | normal, recommended |
| `ricemath-qinfo-capi-<version>-x86_64-apple-darwin` | macOS, Intel | baseline | normal, recommended |
| `ricemath-qinfo-capi-<version>-aarch64-apple-darwin` | macOS, Apple silicon | baseline | normal, recommended |
| `ricemath-qinfo-capi-<version>-x86_64-pc-windows-msvc` | Windows, x86-64 | baseline | normal, recommended |
| `ricemath-qinfo-capi-<version>-aarch64-pc-windows-msvc` | Windows, ARM64 | baseline | normal, recommended |
| `ricemath-qinfo-capi-<version>-x86_64-unknown-linux-gnu-x86-64-v3` | Linux, x86-64 | x86-64-v3 | processors with AVX2 |
| `ricemath-qinfo-capi-<version>-x86_64-unknown-linux-gnu-x86-64-v4` | Linux, x86-64 | x86-64-v4 | processors with AVX-512 |
| `ricemath-qinfo-capi-<version>-x86_64-pc-windows-msvc-x86-64-v3` | Windows, x86-64 | x86-64-v3 | processors with AVX2 |
| `ricemath-qinfo-capi-<version>-x86_64-pc-windows-msvc-x86-64-v4` | Windows, x86-64 | x86-64-v4 | processors with AVX-512 |

To see the level of a Linux processor, run `/lib64/ld-linux-x86-64.so.2 --help`.
The end of the output lists `x86-64-v2`, `x86-64-v3` and `x86-64-v4` with the word `supported` for each level that the processor has.

A program stops on a processor that is below the level of its archive.
Do not use a level archive on a processor that you have not checked.
A level build that the release runner could not run is marked `built and not run` in the release text.

The supported targets are:

- `x86_64-unknown-linux-gnu`
- `aarch64-unknown-linux-gnu`
- `x86_64-apple-darwin`
- `aarch64-apple-darwin`
- `x86_64-pc-windows-msvc`
- `aarch64-pc-windows-msvc`

Each archive holds `include/ricemath_qinfo.h`, the shared and static libraries in `lib/`, and the license files.

Each release has a `SHA256SUMS.txt` file.
Download it with the archives.
Run this command to verify them:

```sh
sha256sum -c SHA256SUMS.txt
```

## Functions

Each name links to its section. The sections follow the same order.

| Module | Function | Result |
|---|---|---|
| bloch | [`bloch_vector`](#bloch_vector) | Bloch coordinates |
| bloch | [`density_from_bloch`](#density_from_bloch) | Qubit density matrix |
| bloch | [`pauli_expectation`](#pauli_expectation) | Pauli string expectation |
| bloch | [`gell_mann_vector`](#gell_mann_vector) | Generalized Bloch coordinates, `2 <= d` |
| bloch | [`density_from_gell_mann`](#density_from_gell_mann) | Density matrix from Gell-Mann coordinates |
| channel | [`qubit_channel_kraus`](#qubit_channel_kraus) | Operator count; first `4 * count` entries written |
| channel | [`pauli_channel_kraus`](#pauli_channel_kraus) | Operator count; first `4 * count` entries written |
| channel | [`generalized_amplitude_damping_kraus`](#generalized_amplitude_damping_kraus) | Operator count; first `4 * count` entries written |
| channel | [`apply_kraus`](#apply_kraus) | Channel output |
| channel | [`depolarize`](#depolarize) | Depolarized matrix |
| channel | [`process_fidelity`](#process_fidelity) | Process fidelity |
| channel | [`average_gate_fidelity`](#average_gate_fidelity) | Average gate fidelity |
| composite | [`kron`](#kron) | Kronecker product |
| composite | [`partial_trace`](#partial_trace) | Reduced matrix |
| composite | [`partial_trace_multi`](#partial_trace_multi) | Output dimension `m` |
| composite | [`permute_subsystems`](#permute_subsystems) | Permuted matrix |
| concurrence | [`concurrence`](#concurrence) | Two-qubit concurrence |
| concurrence | [`entanglement_of_formation`](#entanglement_of_formation) | Two-qubit entanglement, bits |
| concurrence | [`concurrence_pure`](#concurrence_pure) | Pure-state concurrence |
| concurrence | [`i_concurrence`](#i_concurrence) | I-concurrence |
| ppt | [`partial_transpose`](#partial_transpose) | Partial transpose |
| ppt | [`negativity`](#negativity) | Negativity |
| ppt | [`log_negativity`](#log_negativity) | Log negativity, bits |
| ppt | [`realign`](#realign) | Realigned matrix |
| ppt | [`ccnr_norm`](#ccnr_norm) | CCNR norm |
| distance | [`fidelity`](#fidelity) | Squared Uhlmann fidelity |
| distance | [`trace_distance`](#trace_distance) | Trace distance |
| distance | [`bures_distance`](#bures_distance) | Bures distance |
| distance | [`hilbert_schmidt_distance`](#hilbert_schmidt_distance) | Hilbert-Schmidt distance |
| distance | [`jensen_shannon_divergence`](#jensen_shannon_divergence) | Jensen-Shannon divergence, bits |
| eigen | [`hermitian_eigenvalues`](#hermitian_eigenvalues) | Ascending eigenvalues |
| eigen | [`hermitian_eigen`](#hermitian_eigen) | Eigenvalues and eigenvectors as columns |
| eigen | [`psd_sqrt`](#psd_sqrt) | Positive semidefinite square root |
| entropy | [`shannon_entropy`](#shannon_entropy) | Shannon entropy, bits |
| entropy | [`von_neumann_entropy`](#von_neumann_entropy) | von Neumann entropy, bits |
| entropy | [`renyi_entropy`](#renyi_entropy) | Renyi entropy, bits |
| entropy | [`relative_entropy`](#relative_entropy) | Relative entropy, bits |
| entropy | [`conditional_entropy`](#conditional_entropy) | Conditional entropy, bits |
| entropy | [`mutual_information`](#mutual_information) | Mutual information, bits |
| haar | [`haar_state`](#haar_state) | Haar state |
| haar | [`haar_unitary`](#haar_unitary) | Haar unitary |
| represent | [`choi_from_kraus`](#choi_from_kraus) | Choi matrix |
| represent | [`superoperator_from_kraus`](#superoperator_from_kraus) | Superoperator |
| represent | [`ptm_from_kraus`](#ptm_from_kraus) | Pauli transfer matrix |
| represent | [`kraus_from_choi`](#kraus_from_choi) | Operator count; first `count * d²` entries written |
| represent | [`superoperator_from_choi`](#superoperator_from_choi) | Superoperator |
| represent | [`choi_from_superoperator`](#choi_from_superoperator) | Choi matrix |
| represent | [`trace_preserving_defect`](#trace_preserving_defect) | Trace-preserving defect |
| represent | [`unital_defect`](#unital_defect) | Unital defect |
| represent | [`stinespring_from_kraus`](#stinespring_from_kraus) | Operator count |
| represent | [`kraus_from_stinespring`](#kraus_from_stinespring) | Kraus operators |
| represent | [`complementary_channel`](#complementary_channel) | Output dimension `n`, the operator count |
| state | [`density_from_ket`](#density_from_ket) | Density matrix |
| state | [`purity`](#purity) | Purity |

### `bloch_vector`

- **In plain words:** Tells you where the state of one qubit sits in the Bloch ball. You need it when you want to see a qubit state as three simple numbers.

- **Call:** `int32_t rm_qinfo_bloch_vector(const rm_qinfo_complex *rho, size_t rho_len, double *result, rm_qinfo_error_detail *detail);`
  Single precision: `int32_t rm_qinfo_bloch_vector_f32(const rm_qinfo_complex_f32 *rho, size_t rho_len, float *result, rm_qinfo_error_detail *detail);`
  Both precisions have the same arguments and the same entry counts.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | `const rm_qinfo_complex *` | none | the density matrix of one qubit, 4 complex numbers, row-major, without units. All numbers must be finite. The table must be Hermitian. | 4 entries; `rho_len` gives the length; not null |
  | `rho_len` | `size_t` | entries | Number of entries of `rho`, not bytes. | Exact for inputs; at least the size for scratch |
  | `detail` | `rm_qinfo_error_detail *` | none | Caller-owned error detail. | May be null |

  Entry counts: `rho: 4; result: 3` real (no length).
- **Result:** Three real numbers (x, y, z), without units. For a normal state each one is between -1 and 1. The function writes it to `result` (`double *`). It returns `RM_QINFO_OK` (0) on success. Summary: Bloch coordinates.
- **Errors:**
  - `RM_QINFO_INVALID_INPUT` (1): `rho` does not have 4 entries, an entry is not a finite number, or the table is not Hermitian. Correct the input that `detail->field` names. The code gives the argument position.
  - `RM_QINFO_NULL_POINTER` (3): a pointer other than `detail` is null. Give a valid pointer, even when a length is zero.
  - `RM_QINFO_INVALID_INPUT` (1) at an output position: an output buffer overlaps another buffer. Use separate storage.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    rm_qinfo_complex rho[4] = {{1, 0}, {0, 0}, {0, 0}, {0, 0}};
    double result[3] = {0, 0, 0};
    int32_t rc = rm_qinfo_bloch_vector(rho, 4, result, NULL);
    printf("code %d\n", (int)rc);
    for (size_t i = 0; i < 3; i++) printf("%g ", result[i]);
    printf("\n");
    return 0;
}
```

```text
code 0
0 0 1
```

- **Method:** It reads the Pauli X, Y and Z values straight from the entries of the table.

### `density_from_bloch`

- **In plain words:** Builds the density matrix of one qubit from its three Bloch numbers. You need it when you start from a point in the Bloch ball.

- **Call:** `int32_t rm_qinfo_density_from_bloch(const double *r, rm_qinfo_complex *out, size_t out_len, rm_qinfo_error_detail *detail);`
  Single precision: `int32_t rm_qinfo_density_from_bloch_f32(const float *r, rm_qinfo_complex_f32 *out, size_t out_len, rm_qinfo_error_detail *detail);`
  Both precisions have the same arguments and the same entry counts.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r` | `const double *` | none | three finite real numbers (x, y, z), without units. A normal state has a length of at most 1, but the function does not check this. | see meaning |
  | `detail` | `rm_qinfo_error_detail *` | none | Caller-owned error detail. | May be null |

  Entry counts: `r: 3` real (no length); `out: 4`.
- **Result:** The 4 entries of the 2 by 2 density matrix, written into `out`, row-major. The function writes it to `out` (`rm_qinfo_complex *`). It returns `RM_QINFO_OK` (0) on success. Summary: Qubit density matrix.
- **Errors:**
  - `RM_QINFO_INVALID_INPUT` (1): a number of `r` is not finite, or `out` has fewer than 4 entries. Correct the input that `detail->field` names. The code gives the argument position.
  - `RM_QINFO_NULL_POINTER` (3): a pointer other than `detail` is null. Give a valid pointer, even when a length is zero.
  - `RM_QINFO_INVALID_INPUT` (1) at an output position: an output buffer overlaps another buffer. Use separate storage.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    double r[3] = {0, 0, 1};
    rm_qinfo_complex out[4] = {{0, 0}};
    int32_t rc = rm_qinfo_density_from_bloch(r, out, 4, NULL);
    printf("code %d\n", (int)rc);
    for (size_t i = 0; i < 4; i++) printf("%g%+gi ", out[i].re, out[i].im);
    printf("\n");
    return 0;
}
```

```text
code 0
1+0i 0-0i 0+0i 0+0i
```

- **Method:** It adds the identity and x, y and z times the Pauli matrices, and halves the sum.

### `pauli_expectation`

- **In plain words:** Tells you the average result of a Pauli measurement on a state. You need it when you measure X, Y or Z on each qubit and want the mean value.

- **Call:** `int32_t rm_qinfo_pauli_expectation(const int32_t *paulis, size_t paulis_len, const rm_qinfo_complex *rho, size_t rho_len, double *result, rm_qinfo_error_detail *detail);`
  Single precision: `int32_t rm_qinfo_pauli_expectation_f32(const int32_t *paulis, size_t paulis_len, const rm_qinfo_complex_f32 *rho, size_t rho_len, float *result, rm_qinfo_error_detail *detail);`
  Both precisions have the same arguments and the same entry counts.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `paulis` | `const int32_t *` | none | a list of 1 to 6 Pauli letters (I, X, Y or Z), one for each qubit. The first letter acts on the first qubit. | q integer codes, 1 <= q <= 6 entries; `paulis_len` gives the length; not null |
  | `paulis_len` | `size_t` | entries | Number of entries of `paulis`, not bytes. | Exact for inputs; at least the size for scratch |
  | `rho` | `const rm_qinfo_complex *` | none | the density matrix, with 2 to the power of the list length on each side, row-major, finite and Hermitian, without units. | (2^q)² entries; `rho_len` gives the length; not null |
  | `rho_len` | `size_t` | entries | Number of entries of `rho`, not bytes. | Exact for inputs; at least the size for scratch |
  | `detail` | `rm_qinfo_error_detail *` | none | Caller-owned error detail. | May be null |

  Entry counts: `paulis: q` integer codes, `1 <= q <= 6; rho: (2^q)²; result: 1` real.
- **Result:** One real number, without units. For a normal state it is between -1 and 1. The function writes it to `result` (`double *`). It returns `RM_QINFO_OK` (0) on success. Summary: Pauli string expectation.
- **Errors:**
  - `RM_QINFO_INVALID_INPUT` (1): the list of Pauli letters is empty or longer than 6, or `rho` has the wrong size, has an entry that is not finite, or is not Hermitian. Correct the input that `detail->field` names. The code gives the argument position.
  - `RM_QINFO_NULL_POINTER` (3): a pointer other than `detail` is null. Give a valid pointer, even when a length is zero.
  - `RM_QINFO_INVALID_INPUT` (1) at an output position: an output buffer overlaps another buffer. Use separate storage.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    int32_t paulis[1] = {RM_QINFO_PAULI_Z};
    rm_qinfo_complex rho[4] = {{1, 0}, {0, 0}, {0, 0}, {0, 0}};
    double result = 0;
    int32_t rc = rm_qinfo_pauli_expectation(paulis, 1, rho, 4, &result, NULL);
    printf("code %d, result %g\n", (int)rc, result);
    return 0;
}
```

```text
code 0, result 1
```

- **Method:** It sums the matching entries of `rho` with their signs, and it never builds the big Pauli table.

### `gell_mann_vector`

- **In plain words:** Tells you the coordinates of a state that has more than two levels. It does for a bigger system what the Bloch vector does for a qubit. This function is in the module `bloch`.

- **Call:** `int32_t rm_qinfo_gell_mann_vector(size_t d, const rm_qinfo_complex *rho, size_t rho_len, double *out, size_t out_len, rm_qinfo_error_detail *detail);`
  Single precision: `int32_t rm_qinfo_gell_mann_vector_f32(size_t d, const rm_qinfo_complex_f32 *rho, size_t rho_len, float *out, size_t out_len, rm_qinfo_error_detail *detail);`
  Both precisions have the same arguments and the same entry counts.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `size_t` | none | the dimension, from 2 to 64. | 1 to 64 |
  | `rho` | `const rm_qinfo_complex *` | none | the density matrix, `d` times `d` complex numbers, row-major, finite and Hermitian, without units. | d² entries; `rho_len` gives the length; not null |
  | `rho_len` | `size_t` | entries | Number of entries of `rho`, not bytes. | Exact for inputs; at least the size for scratch |
  | `detail` | `rm_qinfo_error_detail *` | none | Caller-owned error detail. | May be null |

  Entry counts: `rho: d²; out: d² - 1` real.
- **Result:** `d*d-1` real numbers, written into `out`. For `d` = 2 they are the three Bloch numbers. The function writes it to `out` (`double *`). It returns `RM_QINFO_OK` (0) on success. Summary: Generalized Bloch coordinates, `2 <= d`.
- **Errors:**
  - `RM_QINFO_INVALID_INPUT` (1): `d` is outside 2 to 64, `rho` has the wrong size, has an entry that is not finite, or is not Hermitian, or `out` is too short. Correct the input that `detail->field` names. The code gives the argument position.
  - `RM_QINFO_NULL_POINTER` (3): a pointer other than `detail` is null. Give a valid pointer, even when a length is zero.
  - `RM_QINFO_INVALID_INPUT` (1) at an output position: an output buffer overlaps another buffer. Use separate storage.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    rm_qinfo_complex rho[4] = {{1, 0}, {0, 0}, {0, 0}, {0, 0}};
    double out[3] = {0, 0, 0};
    int32_t rc = rm_qinfo_gell_mann_vector(2, rho, 4, out, 3, NULL);
    printf("code %d\n", (int)rc);
    for (size_t i = 0; i < 3; i++) printf("%g ", out[i]);
    printf("\n");
    return 0;
}
```

```text
code 0
0 0 1
```

- **Method:** It takes the trace of `rho` times each of the Gell-Mann matrices.

### `density_from_gell_mann`

- **In plain words:** Builds a density matrix back from the coordinates of `gell_mann_vector`. You need it to return from the coordinates to the table. This function is in the module `bloch`.

- **Call:** `int32_t rm_qinfo_density_from_gell_mann(size_t d, const double *r, size_t r_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_error_detail *detail);`
  Single precision: `int32_t rm_qinfo_density_from_gell_mann_f32(size_t d, const float *r, size_t r_len, rm_qinfo_complex_f32 *out, size_t out_len, rm_qinfo_error_detail *detail);`
  Both precisions have the same arguments and the same entry counts.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `size_t` | none | the dimension, from 2 to 64. | 1 to 64 |
  | `r` | `const double *` | none | `d*d-1` finite real numbers, without units. | d² - 1 real entries; `r_len` gives the length; not null |
  | `r_len` | `size_t` | entries | Number of entries of `r`, not bytes. | Exact for inputs; at least the size for scratch |
  | `detail` | `rm_qinfo_error_detail *` | none | Caller-owned error detail. | May be null |

  Entry counts: `r: d² - 1` real; `out: d²`.
- **Result:** The density matrix with trace 1, written into `out`, row-major. The function writes it to `out` (`rm_qinfo_complex *`). It returns `RM_QINFO_OK` (0) on success. Summary: Density matrix from Gell-Mann coordinates.
- **Errors:**
  - `RM_QINFO_INVALID_INPUT` (1): `d` is outside 2 to 64, `r` has the wrong length or an entry that is not finite, or `out` is too short. Correct the input that `detail->field` names. The code gives the argument position.
  - `RM_QINFO_NULL_POINTER` (3): a pointer other than `detail` is null. Give a valid pointer, even when a length is zero.
  - `RM_QINFO_INVALID_INPUT` (1) at an output position: an output buffer overlaps another buffer. Use separate storage.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    double r[3] = {0, 0, 1};
    rm_qinfo_complex out[4] = {{0, 0}};
    int32_t rc = rm_qinfo_density_from_gell_mann(2, r, 3, out, 4, NULL);
    printf("code %d\n", (int)rc);
    for (size_t i = 0; i < 4; i++) printf("%g%+gi ", out[i].re, out[i].im);
    printf("\n");
    return 0;
}
```

```text
code 0
1+0i 0-0i 0+0i 0+0i
```

- **Method:** It adds the identity divided by `d` and each coordinate times its Gell-Mann matrix, halved.

### `qubit_channel_kraus`

- **In plain words:** Gives you the Kraus operators of a common kind of noise on one qubit. You need them when you want to apply that noise to a state.

- **Call:** `int32_t rm_qinfo_qubit_channel_kraus(int32_t channel, double p, rm_qinfo_complex *out, size_t out_len, size_t *count, rm_qinfo_error_detail *detail);`
  Single precision: `int32_t rm_qinfo_qubit_channel_kraus_f32(int32_t channel, float p, rm_qinfo_complex_f32 *out, size_t out_len, size_t *count, rm_qinfo_error_detail *detail);`
  Both precisions have the same arguments and the same entry counts.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `channel` | `int32_t` | none | the kind of noise (bit flip, phase flip, bit and phase flip, depolarizing, amplitude damping or phase damping). | see meaning |
  | `p` | `double` | none | the strength of the noise, without units, from 0 to 1. | see meaning |
  | `detail` | `rm_qinfo_error_detail *` | none | Caller-owned error detail. | May be null |

  Entry counts: `out: 16; count: 1` size_t.
- **Result:** The number of operators (2 to 4). The operators are written into `out`, each as 4 numbers, row-major. The function writes it to `out` (`rm_qinfo_complex *`); `count` (`size_t *`). It returns `RM_QINFO_OK` (0) on success. Summary: Operator count; first `4 * count` entries written.
- **Errors:**
  - `RM_QINFO_INVALID_INPUT` (1): `p` is not finite or is outside 0 to 1, or `out` has fewer than 16 entries. Correct the input that `detail->field` names. The code gives the argument position.
  - `RM_QINFO_NULL_POINTER` (3): a pointer other than `detail` is null. Give a valid pointer, even when a length is zero.
  - `RM_QINFO_INVALID_INPUT` (1) at an output position: an output buffer overlaps another buffer. Use separate storage.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    rm_qinfo_complex out[16] = {{0, 0}};
    size_t count = 0;
    int32_t rc = rm_qinfo_qubit_channel_kraus(RM_QINFO_CHANNEL_DEPOLARIZING, 0.1, out, 16, &count, NULL);
    printf("code %d, count %zu\n", (int)rc, count);
    for (size_t i = 0; i < 4; i++) printf("%g%+gi ", out[i].re, out[i].im);
    printf("\n");
    return 0;
}
```

```text
code 0, count 4
0.961769+0i 0+0i 0+0i 0.961769+0i
```

- **Method:** It writes the standard operators of the chosen noise, scaled by the square roots of `p` and 1 - `p`.

### `pauli_channel_kraus`

- **In plain words:** Gives you the Kraus operators of noise that flips a qubit by X, Y or Z with chances that you choose. You need it when the three chances differ. This function is in the module `channel`.

- **Call:** `int32_t rm_qinfo_pauli_channel_kraus(double px, double py, double pz, rm_qinfo_complex *out, size_t out_len, size_t *count, rm_qinfo_error_detail *detail);`
  Single precision: `int32_t rm_qinfo_pauli_channel_kraus_f32(float px, float py, float pz, rm_qinfo_complex_f32 *out, size_t out_len, size_t *count, rm_qinfo_error_detail *detail);`
  Both precisions have the same arguments and the same entry counts.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `px` | `double` | none | the chances of X, Y and Z errors, without units, each from 0 to 1. Their sum must not be more than 1. | see meaning |
  | `py` | `double` | none | the chances of X, Y and Z errors, without units, each from 0 to 1. Their sum must not be more than 1. | see meaning |
  | `pz` | `double` | none | the chances of X, Y and Z errors, without units, each from 0 to 1. Their sum must not be more than 1. | see meaning |
  | `detail` | `rm_qinfo_error_detail *` | none | Caller-owned error detail. | May be null |

  Entry counts: `out: 16; count: 1` size_t.
- **Result:** The number of operators (4). They are written into `out`, each as 4 numbers. The function writes it to `out` (`rm_qinfo_complex *`); `count` (`size_t *`). It returns `RM_QINFO_OK` (0) on success. Summary: Operator count; first `4 * count` entries written.
- **Errors:**
  - `RM_QINFO_INVALID_INPUT` (1): a chance is not finite or is outside 0 to 1, the sum is more than 1, or `out` has fewer than 16 entries. Correct the input that `detail->field` names. The code gives the argument position.
  - `RM_QINFO_NULL_POINTER` (3): a pointer other than `detail` is null. Give a valid pointer, even when a length is zero.
  - `RM_QINFO_INVALID_INPUT` (1) at an output position: an output buffer overlaps another buffer. Use separate storage.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    rm_qinfo_complex out[16] = {{0, 0}};
    size_t count = 0;
    int32_t rc = rm_qinfo_pauli_channel_kraus(0.0, 0.0, 0.1, out, 16, &count, NULL);
    printf("code %d, count %zu\n", (int)rc, count);
    for (size_t i = 0; i < 8; i++) printf("%g%+gi ", out[i].re, out[i].im);
    printf("\n");
    return 0;
}
```

```text
code 0, count 4
0.948683+0i 0+0i 0+0i 0.948683+0i 0+0i 0+0i 0+0i 0+0i
```

- **Method:** It scales the identity and the three Pauli matrices by the square roots of the chances.

### `generalized_amplitude_damping_kraus`

- **In plain words:** Gives you the Kraus operators of a qubit that loses energy to a warm surrounding. You need it to model a qubit that relaxes toward a mixed state. This function is in the module `channel`.

- **Call:** `int32_t rm_qinfo_generalized_amplitude_damping_kraus(double gamma, double p, rm_qinfo_complex *out, size_t out_len, size_t *count, rm_qinfo_error_detail *detail);`
  Single precision: `int32_t rm_qinfo_generalized_amplitude_damping_kraus_f32(float gamma, float p, rm_qinfo_complex_f32 *out, size_t out_len, size_t *count, rm_qinfo_error_detail *detail);`
  Both precisions have the same arguments and the same entry counts.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` | none | the damping, without units, from 0 to 1. | see meaning |
  | `p` | `double` | none | the share of the first level in the final state, without units, from 0 to 1. | see meaning |
  | `detail` | `rm_qinfo_error_detail *` | none | Caller-owned error detail. | May be null |

  Entry counts: `out: 16; count: 1` size_t.
- **Result:** The number of operators (4). They are written into `out`, each as 4 numbers. The function writes it to `out` (`rm_qinfo_complex *`); `count` (`size_t *`). It returns `RM_QINFO_OK` (0) on success. Summary: Operator count; first `4 * count` entries written.
- **Errors:**
  - `RM_QINFO_INVALID_INPUT` (1): `gamma` or `p` is not finite or is outside 0 to 1, or `out` has fewer than 16 entries. Correct the input that `detail->field` names. The code gives the argument position.
  - `RM_QINFO_NULL_POINTER` (3): a pointer other than `detail` is null. Give a valid pointer, even when a length is zero.
  - `RM_QINFO_INVALID_INPUT` (1) at an output position: an output buffer overlaps another buffer. Use separate storage.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    rm_qinfo_complex out[16] = {{0, 0}};
    size_t count = 0;
    int32_t rc = rm_qinfo_generalized_amplitude_damping_kraus(0.3, 0.5, out, 16, &count, NULL);
    printf("code %d, count %zu\n", (int)rc, count);
    for (size_t i = 0; i < 4; i++) printf("%g%+gi ", out[i].re, out[i].im);
    printf("\n");
    return 0;
}
```

```text
code 0, count 4
0.707107+0i 0+0i 0+0i 0.591608+0i
```

- **Method:** It writes the four standard operators of this noise from `gamma` and `p`.

### `apply_kraus`

- **In plain words:** Applies a channel to a state and gives you the new state. You need it to see what a noise does to a state.

- **Call:** `int32_t rm_qinfo_apply_kraus(size_t d, const rm_qinfo_complex *kraus, size_t kraus_len, const rm_qinfo_complex *rho, size_t rho_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_complex *work, size_t work_len, rm_qinfo_error_detail *detail);`
  Single precision: `int32_t rm_qinfo_apply_kraus_f32(size_t d, const rm_qinfo_complex_f32 *kraus, size_t kraus_len, const rm_qinfo_complex_f32 *rho, size_t rho_len, rm_qinfo_complex_f32 *out, size_t out_len, rm_qinfo_complex_f32 *work, size_t work_len, rm_qinfo_error_detail *detail);`
  Both precisions have the same arguments and the same entry counts.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `size_t` | none | the dimension, from 1 to 64. | 1 to 64 |
  | `kraus` | `const rm_qinfo_complex *` | none | the operators, one after the other, each `d` times `d` complex numbers, row-major, finite. | nonempty multiple of d² entries; `kraus_len` gives the length; not null |
  | `kraus_len` | `size_t` | entries | Number of entries of `kraus`, not bytes. | Exact for inputs; at least the size for scratch |
  | `rho` | `const rm_qinfo_complex *` | none | the state, `d*d` finite complex numbers. | d² entries; `rho_len` gives the length; not null |
  | `rho_len` | `size_t` | entries | Number of entries of `rho`, not bytes. | Exact for inputs; at least the size for scratch |
  | `work` | `rm_qinfo_complex *` | none | Scratch storage. The function overwrites it. | d² entries; `work_len` gives the length; not null |
  | `work_len` | `size_t` | entries | Number of entries of `work`, not bytes. | Exact for inputs; at least the size for scratch |
  | `detail` | `rm_qinfo_error_detail *` | none | Caller-owned error detail. | May be null |

  Entry counts: `kraus: nonempty multiple of d²; rho, out, work: d²`.
- **Result:** The new table, written into `out`, row-major. The function writes it to `out` (`rm_qinfo_complex *`). It returns `RM_QINFO_OK` (0) on success. Summary: Channel output.
- **Errors:**
  - `RM_QINFO_INVALID_INPUT` (1): `d` is outside 1 to 64, `kraus` is empty, is not a whole number of blocks, or has an entry that is not finite, `rho` has the wrong size or an entry that is not finite, or `out` or `work` is too short. Correct the input that `detail->field` names. The code gives the argument position.
  - `RM_QINFO_NULL_POINTER` (3): a pointer other than `detail` is null. Give a valid pointer, even when a length is zero.
  - `RM_QINFO_INVALID_INPUT` (1) at an output position: an output buffer overlaps another buffer. Use separate storage.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    rm_qinfo_complex kraus[4] = {{0, 0}, {1, 0}, {1, 0}, {0, 0}};
    rm_qinfo_complex rho[4] = {{1, 0}, {0, 0}, {0, 0}, {0, 0}};
    rm_qinfo_complex out[4] = {{0, 0}};
    rm_qinfo_complex work[4] = {{0, 0}};
    int32_t rc = rm_qinfo_apply_kraus(2, kraus, 4, rho, 4, out, 4, work, 4, NULL);
    printf("code %d\n", (int)rc);
    for (size_t i = 0; i < 4; i++) printf("%g%+gi ", out[i].re, out[i].im);
    printf("\n");
    return 0;
}
```

```text
code 0
0+0i 0+0i 0+0i 1+0i
```

- **Method:** It sums K times `rho` times the conjugate transpose of K, for each operator K.

### `depolarize`

- **In plain words:** Mixes a state with pure noise. You need it to model white noise on a system of any size.

- **Call:** `int32_t rm_qinfo_depolarize(size_t d, double p, const rm_qinfo_complex *rho, size_t rho_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_error_detail *detail);`
  Single precision: `int32_t rm_qinfo_depolarize_f32(size_t d, float p, const rm_qinfo_complex_f32 *rho, size_t rho_len, rm_qinfo_complex_f32 *out, size_t out_len, rm_qinfo_error_detail *detail);`
  Both precisions have the same arguments and the same entry counts.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `size_t` | none | the dimension, from 1 to 64. | 1 to 64 |
  | `p` | `double` | none | the share of noise, without units, from 0 to 1. 0 keeps the state and 1 gives the fully mixed state. | see meaning |
  | `rho` | `const rm_qinfo_complex *` | none | the state, `d*d` finite complex numbers. | d² entries; `rho_len` gives the length; not null |
  | `rho_len` | `size_t` | entries | Number of entries of `rho`, not bytes. | Exact for inputs; at least the size for scratch |
  | `detail` | `rm_qinfo_error_detail *` | none | Caller-owned error detail. | May be null |

  Entry counts: `rho, out: d²`.
- **Result:** The new table, written into `out`, row-major. The function writes it to `out` (`rm_qinfo_complex *`). It returns `RM_QINFO_OK` (0) on success. Summary: Depolarized matrix.
- **Errors:**
  - `RM_QINFO_INVALID_INPUT` (1): `d` is outside 1 to 64, `p` is not finite or is outside 0 to 1, `rho` has the wrong size or an entry that is not finite, or `out` is too short. Correct the input that `detail->field` names. The code gives the argument position.
  - `RM_QINFO_NULL_POINTER` (3): a pointer other than `detail` is null. Give a valid pointer, even when a length is zero.
  - `RM_QINFO_INVALID_INPUT` (1) at an output position: an output buffer overlaps another buffer. Use separate storage.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    rm_qinfo_complex rho[4] = {{1, 0}, {0, 0}, {0, 0}, {0, 0}};
    rm_qinfo_complex out[4] = {{0, 0}};
    int32_t rc = rm_qinfo_depolarize(2, 0.5, rho, 4, out, 4, NULL);
    printf("code %d\n", (int)rc);
    for (size_t i = 0; i < 4; i++) printf("%g%+gi ", out[i].re, out[i].im);
    printf("\n");
    return 0;
}
```

```text
code 0
0.75+0i 0+0i 0+0i 0.25+0i
```

- **Method:** It computes (1 - `p`) times `rho` plus `p` times the trace of `rho` times the identity divided by `d`.

### `process_fidelity`

- **In plain words:** Tells you how close a noisy channel is to the gate that you wanted. You need it to score a gate on real hardware. This function is in the module `channel`.

- **Call:** `int32_t rm_qinfo_process_fidelity(size_t d, const rm_qinfo_complex *kraus, size_t kraus_len, const rm_qinfo_complex *target, size_t target_len, double *result, rm_qinfo_error_detail *detail);`
  Single precision: `int32_t rm_qinfo_process_fidelity_f32(size_t d, const rm_qinfo_complex_f32 *kraus, size_t kraus_len, const rm_qinfo_complex_f32 *target, size_t target_len, float *result, rm_qinfo_error_detail *detail);`
  Both precisions have the same arguments and the same entry counts.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `size_t` | none | the dimension, from 1 to 64. | 1 to 64 |
  | `kraus` | `const rm_qinfo_complex *` | none | the operators of the channel, `d` times `d` blocks, finite. | nonempty multiple of d² entries; `kraus_len` gives the length; not null |
  | `kraus_len` | `size_t` | entries | Number of entries of `kraus`, not bytes. | Exact for inputs; at least the size for scratch |
  | `target` | `const rm_qinfo_complex *` | none | the table of the wanted gate, `d*d` finite complex numbers. | d² entries; `target_len` gives the length; not null |
  | `target_len` | `size_t` | entries | Number of entries of `target`, not bytes. | Exact for inputs; at least the size for scratch |
  | `detail` | `rm_qinfo_error_detail *` | none | Caller-owned error detail. | May be null |

  Entry counts: `kraus: nonempty multiple of d²; target: d²; result: 1` real.
- **Result:** One real number, without units. 1 means the channel is the gate. The function writes it to `result` (`double *`). It returns `RM_QINFO_OK` (0) on success. Summary: Process fidelity.
- **Errors:**
  - `RM_QINFO_INVALID_INPUT` (1): `d` is outside 1 to 64, `kraus` is empty, incomplete or not finite, or `target` has the wrong size or an entry that is not finite. Correct the input that `detail->field` names. The code gives the argument position.
  - `RM_QINFO_NULL_POINTER` (3): a pointer other than `detail` is null. Give a valid pointer, even when a length is zero.
  - `RM_QINFO_INVALID_INPUT` (1) at an output position: an output buffer overlaps another buffer. Use separate storage.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    rm_qinfo_complex kraus[4] = {{1, 0}, {0, 0}, {0, 0}, {1, 0}};
    rm_qinfo_complex target[4] = {{1, 0}, {0, 0}, {0, 0}, {1, 0}};
    double result = 0;
    int32_t rc = rm_qinfo_process_fidelity(2, kraus, 4, target, 4, &result, NULL);
    printf("code %d, result %g\n", (int)rc, result);
    return 0;
}
```

```text
code 0, result 1
```

- **Method:** It sums the squared sizes of the traces of the target times each operator, and divides by `d` squared.

### `average_gate_fidelity`

- **In plain words:** Tells you how well a channel acts on an average input, compared with the gate that you wanted. You need it when you want the usual score for a gate. This function is in the module `channel`.

- **Call:** `int32_t rm_qinfo_average_gate_fidelity(size_t d, const rm_qinfo_complex *kraus, size_t kraus_len, const rm_qinfo_complex *target, size_t target_len, double *result, rm_qinfo_error_detail *detail);`
  Single precision: `int32_t rm_qinfo_average_gate_fidelity_f32(size_t d, const rm_qinfo_complex_f32 *kraus, size_t kraus_len, const rm_qinfo_complex_f32 *target, size_t target_len, float *result, rm_qinfo_error_detail *detail);`
  Both precisions have the same arguments and the same entry counts.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `size_t` | none | Dimension of the matrices. | 1 to 64 |
  | `kraus` | `const rm_qinfo_complex *` | none | See the Inputs rules of the call. | nonempty multiple of d² entries; `kraus_len` gives the length; not null |
  | `kraus_len` | `size_t` | entries | Number of entries of `kraus`, not bytes. | Exact for inputs; at least the size for scratch |
  | `target` | `const rm_qinfo_complex *` | none | See the Inputs rules of the call. | d² entries; `target_len` gives the length; not null |
  | `target_len` | `size_t` | entries | Number of entries of `target`, not bytes. | Exact for inputs; at least the size for scratch |
  | `detail` | `rm_qinfo_error_detail *` | none | Caller-owned error detail. | May be null |

  Entry counts: `kraus: nonempty multiple of d²; target: d²; result: 1` real.
- **Result:** One real number, without units. 1 means a perfect gate. The function writes it to `result` (`double *`). It returns `RM_QINFO_OK` (0) on success. Summary: Average gate fidelity.
- **Errors:**
  - `RM_QINFO_INVALID_INPUT` (1): the same inputs are wrong as for `process_fidelity`. Correct the input that `detail->field` names. The code gives the argument position.
  - `RM_QINFO_NULL_POINTER` (3): a pointer other than `detail` is null. Give a valid pointer, even when a length is zero.
  - `RM_QINFO_INVALID_INPUT` (1) at an output position: an output buffer overlaps another buffer. Use separate storage.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    rm_qinfo_complex kraus[4] = {{0, 0}, {1, 0}, {1, 0}, {0, 0}};
    rm_qinfo_complex target[4] = {{1, 0}, {0, 0}, {0, 0}, {1, 0}};
    double result = 0;
    int32_t rc = rm_qinfo_average_gate_fidelity(2, kraus, 4, target, 4, &result, NULL);
    printf("code %d, result %g\n", (int)rc, result);
    return 0;
}
```

```text
code 0, result 0.333333
```

- **Method:** It computes (`d` times the process fidelity + 1) divided by (`d` + 1).

### `kron`

- **In plain words:** Joins two systems into one bigger system. You need it to describe two qubits when you know each qubit alone.

- **Call:** `int32_t rm_qinfo_kron(size_t da, const rm_qinfo_complex *a, size_t a_len, size_t db, const rm_qinfo_complex *b, size_t b_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_error_detail *detail);`
  Single precision: `int32_t rm_qinfo_kron_f32(size_t da, const rm_qinfo_complex_f32 *a, size_t a_len, size_t db, const rm_qinfo_complex_f32 *b, size_t b_len, rm_qinfo_complex_f32 *out, size_t out_len, rm_qinfo_error_detail *detail);`
  Both precisions have the same arguments and the same entry counts.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `da` | `size_t` | none | the sizes of the two tables, at least 1, with `da*db` at most 64. A qubit has size 2. | 1 to 64 |
  | `a` | `const rm_qinfo_complex *` | none | the two tables, row-major, finite. | da² entries; `a_len` gives the length; not null |
  | `a_len` | `size_t` | entries | Number of entries of `a`, not bytes. | Exact for inputs; at least the size for scratch |
  | `db` | `size_t` | none | the sizes of the two tables, at least 1, with `da*db` at most 64. A qubit has size 2. | 1 to 64 |
  | `b` | `const rm_qinfo_complex *` | none | the two tables, row-major, finite. | db² entries; `b_len` gives the length; not null |
  | `b_len` | `size_t` | entries | Number of entries of `b`, not bytes. | Exact for inputs; at least the size for scratch |
  | `detail` | `rm_qinfo_error_detail *` | none | Caller-owned error detail. | May be null |

  Entry counts: `a: da²; b: db²; out: (da db)²`.
- **Result:** The joint table, written into `out`, row-major. The first system is the most significant. The function writes it to `out` (`rm_qinfo_complex *`). It returns `RM_QINFO_OK` (0) on success. Summary: Kronecker product.
- **Errors:**
  - `RM_QINFO_INVALID_INPUT` (1): `da` or `db` is outside its range, `a` or `b` has the wrong size or an entry that is not finite, or `out` is too short. Correct the input that `detail->field` names. The code gives the argument position.
  - `RM_QINFO_NULL_POINTER` (3): a pointer other than `detail` is null. Give a valid pointer, even when a length is zero.
  - `RM_QINFO_INVALID_INPUT` (1) at an output position: an output buffer overlaps another buffer. Use separate storage.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    rm_qinfo_complex a[4] = {{0, 0}, {1, 0}, {1, 0}, {0, 0}};
    rm_qinfo_complex b[4] = {{1, 0}, {0, 0}, {0, 0}, {-1, 0}};
    rm_qinfo_complex out[16] = {{0, 0}};
    int32_t rc = rm_qinfo_kron(2, a, 4, 2, b, 4, out, 16, NULL);
    printf("code %d\n", (int)rc);
    for (size_t i = 0; i < 16; i++) printf("%g%+gi ", out[i].re, out[i].im);
    printf("\n");
    return 0;
}
```

```text
code 0
0+0i 0+0i 1+0i 0+0i 0+0i -0+0i 0+0i -1+0i 1+0i 0+0i 0+0i 0+0i 0+0i -1+0i 0+0i -0+0i
```

- **Method:** It multiplies each entry of `a` by the whole table `b`.

### `partial_trace`

- **In plain words:** Cuts one part away from a two-part system and keeps the other. You need it to ask what the state of one part is when you ignore the other.

- **Call:** `int32_t rm_qinfo_partial_trace(size_t da, size_t db, int32_t keep, const rm_qinfo_complex *rho, size_t rho_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_error_detail *detail);`
  Single precision: `int32_t rm_qinfo_partial_trace_f32(size_t da, size_t db, int32_t keep, const rm_qinfo_complex_f32 *rho, size_t rho_len, rm_qinfo_complex_f32 *out, size_t out_len, rm_qinfo_error_detail *detail);`
  Both precisions have the same arguments and the same entry counts.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `da` | `size_t` | none | the sizes of part A and part B, at least 1, with `da*db` at most 64. | 1 to 64 |
  | `db` | `size_t` | none | the sizes of part A and part B, at least 1, with `da*db` at most 64. | 1 to 64 |
  | `keep` | `int32_t` | none | the part to keep (A or B). | see meaning |
  | `rho` | `const rm_qinfo_complex *` | none | the joint table, `(da*db)` squared finite complex numbers. | n² entries; `rho_len` gives the length; not null |
  | `rho_len` | `size_t` | entries | Number of entries of `rho`, not bytes. | Exact for inputs; at least the size for scratch |
  | `detail` | `rm_qinfo_error_detail *` | none | Caller-owned error detail. | May be null |

  Entry counts: `rho: n²; out: da²` keeping A, `db²` keeping B.
- **Result:** The table of the kept part, written into `out`, row-major. The function writes it to `out` (`rm_qinfo_complex *`). It returns `RM_QINFO_OK` (0) on success. Summary: Reduced matrix.
- **Errors:**
  - `RM_QINFO_INVALID_INPUT` (1): `da` or `db` is outside its range, `rho` has the wrong size or an entry that is not finite, or `out` is too short. Correct the input that `detail->field` names. The code gives the argument position.
  - `RM_QINFO_NULL_POINTER` (3): a pointer other than `detail` is null. Give a valid pointer, even when a length is zero.
  - `RM_QINFO_INVALID_INPUT` (1) at an output position: an output buffer overlaps another buffer. Use separate storage.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    rm_qinfo_complex rho[16] = {{0.5, 0}, {0, 0}, {0, 0}, {0.5, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0.5, 0}, {0, 0}, {0, 0}, {0.5, 0}};
    rm_qinfo_complex out[4] = {{0, 0}};
    int32_t rc = rm_qinfo_partial_trace(2, 2, RM_QINFO_SUBSYSTEM_A, rho, 16, out, 4, NULL);
    printf("code %d\n", (int)rc);
    for (size_t i = 0; i < 4; i++) printf("%g%+gi ", out[i].re, out[i].im);
    printf("\n");
    return 0;
}
```

```text
code 0
0.5+0i 0+0i 0+0i 0.5+0i
```

- **Method:** It sums the entries that have the same position in the part that you drop.

### `partial_trace_multi`

- **In plain words:** Cuts away any set of parts from a system that has many parts. You need it when you have three or more parts. This function is in the module `composite`.

- **Call:** `int32_t rm_qinfo_partial_trace_multi(const size_t *dims, size_t dims_len, const int32_t *keep, size_t keep_len, const rm_qinfo_complex *rho, size_t rho_len, rm_qinfo_complex *out, size_t out_len, size_t *count, rm_qinfo_error_detail *detail);`
  Single precision: `int32_t rm_qinfo_partial_trace_multi_f32(const size_t *dims, size_t dims_len, const int32_t *keep, size_t keep_len, const rm_qinfo_complex_f32 *rho, size_t rho_len, rm_qinfo_complex_f32 *out, size_t out_len, size_t *count, rm_qinfo_error_detail *detail);`
  Both precisions have the same arguments and the same entry counts.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `dims` | `const size_t *` | none | the size of each part, each at least 1, with a product of at most 64. | k size_t entries; `dims_len` gives the length; not null |
  | `dims_len` | `size_t` | entries | Number of entries of `dims`, not bytes. | Exact for inputs; at least the size for scratch |
  | `keep` | `const int32_t *` | none | one yes or no for each part. | k integer codes 0 or 1, at most 64 entries; `keep_len` gives the length; not null |
  | `keep_len` | `size_t` | entries | Number of entries of `keep`, not bytes. | Exact for inputs; at least the size for scratch |
  | `rho` | `const rm_qinfo_complex *` | none | the joint table, finite. | n² entries; `rho_len` gives the length; not null |
  | `rho_len` | `size_t` | entries | Number of entries of `rho`, not bytes. | Exact for inputs; at least the size for scratch |
  | `detail` | `rm_qinfo_error_detail *` | none | Caller-owned error detail. | May be null |

  Entry counts: `dims: k` size_t; `keep: k` integer codes 0 or 1, at most 64; `rho: n²; out: m²; count: 1` size_t.
- **Result:** The size of the kept table, and the table itself in `out`, row-major. The function writes it to `out` (`rm_qinfo_complex *`); `count` (`size_t *`). It returns `RM_QINFO_OK` (0) on success. Summary: Output dimension `m`.
- **Errors:**
  - `RM_QINFO_INVALID_INPUT` (1): `dims` is empty, has a zero, or has a product above 64, `keep` has a different length, `rho` has the wrong size or an entry that is not finite, or `out` is too short. Correct the input that `detail->field` names. The code gives the argument position.
  - `RM_QINFO_NULL_POINTER` (3): a pointer other than `detail` is null. Give a valid pointer, even when a length is zero.
  - `RM_QINFO_INVALID_INPUT` (1) at an output position: an output buffer overlaps another buffer. Use separate storage.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    rm_qinfo_complex rho[16] = {{0.5, 0}, {0, 0}, {0, 0}, {0.5, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0.5, 0}, {0, 0}, {0, 0}, {0.5, 0}};
    size_t dims[2] = {2, 2};
    int32_t keep[2] = {1, 0};
    rm_qinfo_complex out[4] = {{0, 0}};
    size_t count = 0;
    int32_t rc = rm_qinfo_partial_trace_multi(dims, 2, keep, 2, rho, 16, out, 4, &count, NULL);
    printf("code %d, count %zu\n", (int)rc, count);
    for (size_t i = 0; i < 4; i++) printf("%g%+gi ", out[i].re, out[i].im);
    printf("\n");
    return 0;
}
```

```text
code 0, count 2
0.5+0i 0+0i 0+0i 0.5+0i
```

- **Method:** It sums over the parts that you drop.

### `permute_subsystems`

- **In plain words:** Changes the order of the parts of a system. You need it when a function expects the parts in another order. This function is in the module `composite`.

- **Call:** `int32_t rm_qinfo_permute_subsystems(const size_t *dims, size_t dims_len, const size_t *perm, size_t perm_len, const rm_qinfo_complex *rho, size_t rho_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_error_detail *detail);`
  Single precision: `int32_t rm_qinfo_permute_subsystems_f32(const size_t *dims, size_t dims_len, const size_t *perm, size_t perm_len, const rm_qinfo_complex_f32 *rho, size_t rho_len, rm_qinfo_complex_f32 *out, size_t out_len, rm_qinfo_error_detail *detail);`
  Both precisions have the same arguments and the same entry counts.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `dims` | `const size_t *` | none | the size of each part, each at least 1, with a product of at most 64. | k size_t entries; `dims_len` gives the length; not null |
  | `dims_len` | `size_t` | entries | Number of entries of `dims`, not bytes. | Exact for inputs; at least the size for scratch |
  | `perm` | `const size_t *` | none | the new order. Output part `s` is input part `perm[s]`. | k size_t entries; `perm_len` gives the length; not null |
  | `perm_len` | `size_t` | entries | Number of entries of `perm`, not bytes. | Exact for inputs; at least the size for scratch |
  | `rho` | `const rm_qinfo_complex *` | none | the table, finite. | n² entries; `rho_len` gives the length; not null |
  | `rho_len` | `size_t` | entries | Number of entries of `rho`, not bytes. | Exact for inputs; at least the size for scratch |
  | `detail` | `rm_qinfo_error_detail *` | none | Caller-owned error detail. | May be null |

  Entry counts: `dims, perm: k` size_t; `rho, out: n²`.
- **Result:** The reordered table, written into `out`, row-major. The function writes it to `out` (`rm_qinfo_complex *`). It returns `RM_QINFO_OK` (0) on success. Summary: Permuted matrix.
- **Errors:**
  - `RM_QINFO_INVALID_INPUT` (1): `dims` is empty, has a zero, or has a product above 64, `perm` is not a re-ordering of the numbers 0 up to the number of parts, `rho` has the wrong size or an entry that is not finite, or `out` is too short. Correct the input that `detail->field` names. The code gives the argument position.
  - `RM_QINFO_NULL_POINTER` (3): a pointer other than `detail` is null. Give a valid pointer, even when a length is zero.
  - `RM_QINFO_INVALID_INPUT` (1) at an output position: an output buffer overlaps another buffer. Use separate storage.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    rm_qinfo_complex rho[16] = {{0.1, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0.4, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0.3, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0.2, 0}};
    size_t dims[2] = {2, 2};
    size_t perm[2] = {1, 0};
    rm_qinfo_complex out[16] = {{0, 0}};
    int32_t rc = rm_qinfo_permute_subsystems(dims, 2, perm, 2, rho, 16, out, 16, NULL);
    printf("code %d\n", (int)rc);
    for (size_t i = 0; i < 16; i++) printf("%g%+gi ", out[i].re, out[i].im);
    printf("\n");
    return 0;
}
```

```text
code 0
0.1+0i 0+0i 0+0i 0+0i 0+0i 0.3+0i 0+0i 0+0i 0+0i 0+0i 0.4+0i 0+0i 0+0i 0+0i 0+0i 0.2+0i
```

- **Method:** It moves each entry to the place that the new order gives.

### `concurrence`

- **In plain words:** Tells you how strongly two qubits are linked. You need it to check whether two qubits are entangled.

- **Call:** `int32_t rm_qinfo_concurrence(const rm_qinfo_complex *rho, size_t rho_len, rm_qinfo_complex *work, size_t work_len, double *result, rm_qinfo_error_detail *detail);`
  Single precision: `int32_t rm_qinfo_concurrence_f32(const rm_qinfo_complex_f32 *rho, size_t rho_len, rm_qinfo_complex_f32 *work, size_t work_len, float *result, rm_qinfo_error_detail *detail);`
  Both precisions have the same arguments and the same entry counts.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | `const rm_qinfo_complex *` | bits | the density matrix of two qubits, 16 complex numbers, row-major, finite and Hermitian, without units. | 16 entries; `rho_len` gives the length; not null |
  | `rho_len` | `size_t` | entries | Number of entries of `rho`, not bytes. | Exact for inputs; at least the size for scratch |
  | `work` | `rm_qinfo_complex *` | none | Scratch storage. The function overwrites it. | 64 entries; `work_len` gives the length; not null |
  | `work_len` | `size_t` | entries | Number of entries of `work`, not bytes. | Exact for inputs; at least the size for scratch |
  | `detail` | `rm_qinfo_error_detail *` | none | Caller-owned error detail. | May be null |

  Entry counts: `rho: 16; work: 64; result: 1` real.
- **Result:** One real number from 0 to 1. 0 means no entanglement and 1 means the strongest link. The function writes it to `result` (`double *`). It returns `RM_QINFO_OK` (0) on success. Summary: Two-qubit concurrence.
- **Errors:**
  - `RM_QINFO_NO_VALUE` (2) or `RM_QINFO_INVALID_INPUT` (1): `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has an eigenvalue that is clearly negative, `work` is too short, or the eigenvalue steps do not converge. Correct the input that `detail->field` names. The code gives the argument position.
  - `RM_QINFO_NULL_POINTER` (3): a pointer other than `detail` is null. Give a valid pointer, even when a length is zero.
  - `RM_QINFO_INVALID_INPUT` (1) at an output position: an output buffer overlaps another buffer. Use separate storage.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    rm_qinfo_complex rho[16] = {{0.5, 0}, {0, 0}, {0, 0}, {0.5, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0.5, 0}, {0, 0}, {0, 0}, {0.5, 0}};
    rm_qinfo_complex work[64] = {{0, 0}};
    double result = 0;
    int32_t rc = rm_qinfo_concurrence(rho, 16, work, 64, &result, NULL);
    printf("code %d, result %g\n", (int)rc, result);
    return 0;
}
```

```text
code 0, result 1
```

- **Method:** It uses the formula of Wootters, which takes the four square roots of the eigenvalues of a product with the flipped state.

### `entanglement_of_formation`

- **In plain words:** Tells you how many bits of entanglement two qubits hold. You need it when you want the link measured in bits.

- **Call:** `int32_t rm_qinfo_entanglement_of_formation(const rm_qinfo_complex *rho, size_t rho_len, rm_qinfo_complex *work, size_t work_len, double *result, rm_qinfo_error_detail *detail);`
  Single precision: `int32_t rm_qinfo_entanglement_of_formation_f32(const rm_qinfo_complex_f32 *rho, size_t rho_len, rm_qinfo_complex_f32 *work, size_t work_len, float *result, rm_qinfo_error_detail *detail);`
  Both precisions have the same arguments and the same entry counts.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | `const rm_qinfo_complex *` | bits | the density matrix of two qubits, 16 complex numbers, row-major, finite and Hermitian, without units. | 16 entries; `rho_len` gives the length; not null |
  | `rho_len` | `size_t` | entries | Number of entries of `rho`, not bytes. | Exact for inputs; at least the size for scratch |
  | `work` | `rm_qinfo_complex *` | none | Scratch storage. The function overwrites it. | 64 entries; `work_len` gives the length; not null |
  | `work_len` | `size_t` | entries | Number of entries of `work`, not bytes. | Exact for inputs; at least the size for scratch |
  | `detail` | `rm_qinfo_error_detail *` | none | Caller-owned error detail. | May be null |

  Entry counts: `rho: 16; work: 64; result: 1` real.
- **Result:** One real number from 0 to 1, in bits. The function writes it to `result` (`double *`). It returns `RM_QINFO_OK` (0) on success. Summary: Two-qubit entanglement, bits.
- **Errors:**
  - `RM_QINFO_NO_VALUE` (2) or `RM_QINFO_INVALID_INPUT` (1): `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has an eigenvalue that is clearly negative, `work` is too short, or the eigenvalue steps do not converge. Correct the input that `detail->field` names. The code gives the argument position.
  - `RM_QINFO_NULL_POINTER` (3): a pointer other than `detail` is null. Give a valid pointer, even when a length is zero.
  - `RM_QINFO_INVALID_INPUT` (1) at an output position: an output buffer overlaps another buffer. Use separate storage.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    rm_qinfo_complex rho[16] = {{0.5, 0}, {0, 0}, {0, 0}, {0.5, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0.5, 0}, {0, 0}, {0, 0}, {0.5, 0}};
    rm_qinfo_complex work[64] = {{0, 0}};
    double result = 0;
    int32_t rc = rm_qinfo_entanglement_of_formation(rho, 16, work, 64, &result, NULL);
    printf("code %d, result %g\n", (int)rc, result);
    return 0;
}
```

```text
code 0, result 1
```

- **Method:** It computes the concurrence and puts it into the binary entropy formula of Wootters.

### `concurrence_pure`

- **In plain words:** Tells you how strongly two qubits are linked when you know their pure state exactly. You need it for a ket of two qubits. This function is in the module `concurrence`.

- **Call:** `int32_t rm_qinfo_concurrence_pure(const rm_qinfo_complex *psi, size_t psi_len, double *result, rm_qinfo_error_detail *detail);`
  Single precision: `int32_t rm_qinfo_concurrence_pure_f32(const rm_qinfo_complex_f32 *psi, size_t psi_len, float *result, rm_qinfo_error_detail *detail);`
  Both precisions have the same arguments and the same entry counts.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `psi` | `const rm_qinfo_complex *` | bits | the ket of two qubits, 4 finite complex numbers. They need not be normal. | 4 entries; `psi_len` gives the length; not null |
  | `psi_len` | `size_t` | entries | Number of entries of `psi`, not bytes. | Exact for inputs; at least the size for scratch |
  | `detail` | `rm_qinfo_error_detail *` | none | Caller-owned error detail. | May be null |

  Entry counts: `psi: 4; result: 1` real.
- **Result:** One real number from 0 to 1. The function writes it to `result` (`double *`). It returns `RM_QINFO_OK` (0) on success. Summary: Pure-state concurrence.
- **Errors:**
  - `RM_QINFO_INVALID_INPUT` (1): `psi` does not have 4 entries, has an entry that is not finite, or has length zero. Correct the input that `detail->field` names. The code gives the argument position.
  - `RM_QINFO_NULL_POINTER` (3): a pointer other than `detail` is null. Give a valid pointer, even when a length is zero.
  - `RM_QINFO_INVALID_INPUT` (1) at an output position: an output buffer overlaps another buffer. Use separate storage.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    rm_qinfo_complex psi[4] = {{0.7071067811865476, 0}, {0, 0}, {0, 0}, {0.7071067811865476, 0}};
    double result = 0;
    int32_t rc = rm_qinfo_concurrence_pure(psi, 4, &result, NULL);
    printf("code %d, result %g\n", (int)rc, result);
    return 0;
}
```

```text
code 0, result 1
```

- **Method:** It computes twice the size of (first times last minus the two middle entries), divided by the squared length.

### `i_concurrence`

- **In plain words:** Tells you how strongly the two parts of a pure state are linked, when the parts can be larger than a qubit. This function is in the module `concurrence`.

- **Call:** `int32_t rm_qinfo_i_concurrence(size_t da, size_t db, const rm_qinfo_complex *psi, size_t psi_len, double *result, rm_qinfo_error_detail *detail);`
  Single precision: `int32_t rm_qinfo_i_concurrence_f32(size_t da, size_t db, const rm_qinfo_complex_f32 *psi, size_t psi_len, float *result, rm_qinfo_error_detail *detail);`
  Both precisions have the same arguments and the same entry counts.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `da` | `size_t` | none | the sizes of the two parts, at least 1. | 1 to 64 |
  | `db` | `size_t` | none | the sizes of the two parts, at least 1. | 1 to 64 |
  | `psi` | `const rm_qinfo_complex *` | none | the ket, `da*db` finite complex numbers. | da db entries; `psi_len` gives the length; not null |
  | `psi_len` | `size_t` | entries | Number of entries of `psi`, not bytes. | Exact for inputs; at least the size for scratch |
  | `detail` | `rm_qinfo_error_detail *` | none | Caller-owned error detail. | May be null |

  Entry counts: `psi: da db; result: 1` real.
- **Result:** One real number, without units. The function writes it to `result` (`double *`). It returns `RM_QINFO_OK` (0) on success. Summary: I-concurrence.
- **Errors:**
  - `RM_QINFO_INVALID_INPUT` (1): a size is not valid, or `psi` has the wrong length, has an entry that is not finite, or has length zero. Correct the input that `detail->field` names. The code gives the argument position.
  - `RM_QINFO_NULL_POINTER` (3): a pointer other than `detail` is null. Give a valid pointer, even when a length is zero.
  - `RM_QINFO_INVALID_INPUT` (1) at an output position: an output buffer overlaps another buffer. Use separate storage.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    rm_qinfo_complex psi[4] = {{0.7071067811865476, 0}, {0, 0}, {0, 0}, {0.7071067811865476, 0}};
    double result = 0;
    int32_t rc = rm_qinfo_i_concurrence(2, 2, psi, 4, &result, NULL);
    printf("code %d, result %g\n", (int)rc, result);
    return 0;
}
```

```text
code 0, result 1
```

- **Method:** It sums the squares of all 2 by 2 minors of the ket written as a table.

### `partial_transpose`

- **In plain words:** Flips one part of a two-part state and keeps the other. You need it as the first step of a test for entanglement.

- **Call:** `int32_t rm_qinfo_partial_transpose(size_t da, size_t db, int32_t which, const rm_qinfo_complex *rho, size_t rho_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_error_detail *detail);`
  Single precision: `int32_t rm_qinfo_partial_transpose_f32(size_t da, size_t db, int32_t which, const rm_qinfo_complex_f32 *rho, size_t rho_len, rm_qinfo_complex_f32 *out, size_t out_len, rm_qinfo_error_detail *detail);`
  Both precisions have the same arguments and the same entry counts.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `da` | `size_t` | none | the sizes of part A and part B, at least 1, with `da*db` at most 64. | 1 to 64 |
  | `db` | `size_t` | none | the sizes of part A and part B, at least 1, with `da*db` at most 64. | 1 to 64 |
  | `which` | `int32_t` | none | the part to flip (A or B). | see meaning |
  | `rho` | `const rm_qinfo_complex *` | none | the joint table, `(da*db)` squared finite complex numbers. | n² entries; `rho_len` gives the length; not null |
  | `rho_len` | `size_t` | entries | Number of entries of `rho`, not bytes. | Exact for inputs; at least the size for scratch |
  | `detail` | `rm_qinfo_error_detail *` | none | Caller-owned error detail. | May be null |

  Entry counts: `rho, out: n²`.
- **Result:** The flipped table, written into `out`, row-major. The function writes it to `out` (`rm_qinfo_complex *`). It returns `RM_QINFO_OK` (0) on success. Summary: Partial transpose.
- **Errors:**
  - `RM_QINFO_INVALID_INPUT` (1): `da` or `db` is outside its range, `rho` has the wrong size or an entry that is not finite, or `out` is too short. Correct the input that `detail->field` names. The code gives the argument position.
  - `RM_QINFO_NULL_POINTER` (3): a pointer other than `detail` is null. Give a valid pointer, even when a length is zero.
  - `RM_QINFO_INVALID_INPUT` (1) at an output position: an output buffer overlaps another buffer. Use separate storage.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    rm_qinfo_complex rho[16] = {{0.5, 0}, {0, 0}, {0, 0}, {0.5, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0.5, 0}, {0, 0}, {0, 0}, {0.5, 0}};
    rm_qinfo_complex out[16] = {{0, 0}};
    int32_t rc = rm_qinfo_partial_transpose(2, 2, RM_QINFO_SUBSYSTEM_B, rho, 16, out, 16, NULL);
    printf("code %d\n", (int)rc);
    for (size_t i = 0; i < 16; i++) printf("%g%+gi ", out[i].re, out[i].im);
    printf("\n");
    return 0;
}
```

```text
code 0
0.5+0i 0+0i 0+0i 0+0i 0+0i 0+0i 0.5+0i 0+0i 0+0i 0.5+0i 0+0i 0+0i 0+0i 0+0i 0+0i 0.5+0i
```

- **Method:** It swaps the row and column positions inside the chosen part.

### `negativity`

- **In plain words:** Tells you how entangled two parts are, for parts of any size. You need it when the concurrence does not apply, for example for two parts that are larger than a qubit.

- **Call:** `int32_t rm_qinfo_negativity(size_t da, size_t db, const rm_qinfo_complex *rho, size_t rho_len, rm_qinfo_complex *work, size_t work_len, double *result, rm_qinfo_error_detail *detail);`
  Single precision: `int32_t rm_qinfo_negativity_f32(size_t da, size_t db, const rm_qinfo_complex_f32 *rho, size_t rho_len, rm_qinfo_complex_f32 *work, size_t work_len, float *result, rm_qinfo_error_detail *detail);`
  Both precisions have the same arguments and the same entry counts.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `da` | `size_t` | none | the sizes of the two parts, at least 1, with `da*db` at most 64. | 1 to 64 |
  | `db` | `size_t` | none | the sizes of the two parts, at least 1, with `da*db` at most 64. | 1 to 64 |
  | `rho` | `const rm_qinfo_complex *` | none | the joint density matrix, finite and Hermitian, without units. | n² entries; `rho_len` gives the length; not null |
  | `rho_len` | `size_t` | entries | Number of entries of `rho`, not bytes. | Exact for inputs; at least the size for scratch |
  | `work` | `rm_qinfo_complex *` | none | Scratch storage. The function overwrites it. | 2n² entries; `work_len` gives the length; not null |
  | `work_len` | `size_t` | entries | Number of entries of `work`, not bytes. | Exact for inputs; at least the size for scratch |
  | `detail` | `rm_qinfo_error_detail *` | none | Caller-owned error detail. | May be null |

  Entry counts: `rho: n²; work: 2n²; result: 1` real.
- **Result:** One real number, 0 or more, without units. 0 means that the test finds no entanglement. The function writes it to `result` (`double *`). It returns `RM_QINFO_OK` (0) on success. Summary: Negativity.
- **Errors:**
  - `RM_QINFO_NO_VALUE` (2) or `RM_QINFO_INVALID_INPUT` (1): a size is outside its range, `rho` has the wrong size, has an entry that is not finite, or is not Hermitian, `work` is too short, or the eigenvalue steps do not converge. Correct the input that `detail->field` names. The code gives the argument position.
  - `RM_QINFO_NULL_POINTER` (3): a pointer other than `detail` is null. Give a valid pointer, even when a length is zero.
  - `RM_QINFO_INVALID_INPUT` (1) at an output position: an output buffer overlaps another buffer. Use separate storage.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    rm_qinfo_complex rho[16] = {{0.5, 0}, {0, 0}, {0, 0}, {0.5, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0.5, 0}, {0, 0}, {0, 0}, {0.5, 0}};
    rm_qinfo_complex work[32] = {{0, 0}};
    double result = 0;
    int32_t rc = rm_qinfo_negativity(2, 2, rho, 16, work, 32, &result, NULL);
    printf("code %d, result %g\n", (int)rc, result);
    return 0;
}
```

```text
code 0, result 0.5
```

- **Method:** It sums the sizes of the negative eigenvalues of the partial transpose.

### `log_negativity`

- **In plain words:** Tells you the entanglement of two parts as a number of bits. You need it when you want a measure that adds up for independent pairs.

- **Call:** `int32_t rm_qinfo_log_negativity(size_t da, size_t db, const rm_qinfo_complex *rho, size_t rho_len, rm_qinfo_complex *work, size_t work_len, double *result, rm_qinfo_error_detail *detail);`
  Single precision: `int32_t rm_qinfo_log_negativity_f32(size_t da, size_t db, const rm_qinfo_complex_f32 *rho, size_t rho_len, rm_qinfo_complex_f32 *work, size_t work_len, float *result, rm_qinfo_error_detail *detail);`
  Both precisions have the same arguments and the same entry counts.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `da` | `size_t` | none | Dimension of part A. | 1 to 64 |
  | `db` | `size_t` | none | Dimension of part B. | 1 to 64 |
  | `rho` | `const rm_qinfo_complex *` | none | See the Inputs rules of the call. | n² entries; `rho_len` gives the length; not null |
  | `rho_len` | `size_t` | entries | Number of entries of `rho`, not bytes. | Exact for inputs; at least the size for scratch |
  | `work` | `rm_qinfo_complex *` | none | Scratch storage. The function overwrites it. | 2n² entries; `work_len` gives the length; not null |
  | `work_len` | `size_t` | entries | Number of entries of `work`, not bytes. | Exact for inputs; at least the size for scratch |
  | `detail` | `rm_qinfo_error_detail *` | none | Caller-owned error detail. | May be null |

  Entry counts: `rho: n²; work: 2n²; result: 1` real.
- **Result:** One real number, 0 or more, in bits. The function writes it to `result` (`double *`). It returns `RM_QINFO_OK` (0) on success. Summary: Log negativity, bits.
- **Errors:**
  - `RM_QINFO_INVALID_INPUT` (1): the same inputs are wrong as for `negativity`, or when the total size of all eigenvalues is zero. Correct the input that `detail->field` names. The code gives the argument position.
  - `RM_QINFO_NULL_POINTER` (3): a pointer other than `detail` is null. Give a valid pointer, even when a length is zero.
  - `RM_QINFO_INVALID_INPUT` (1) at an output position: an output buffer overlaps another buffer. Use separate storage.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    rm_qinfo_complex rho[16] = {{0.5, 0}, {0, 0}, {0, 0}, {0.5, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0.5, 0}, {0, 0}, {0, 0}, {0.5, 0}};
    rm_qinfo_complex work[32] = {{0, 0}};
    double result = 0;
    int32_t rc = rm_qinfo_log_negativity(2, 2, rho, 16, work, 32, &result, NULL);
    printf("code %d, result %g\n", (int)rc, result);
    return 0;
}
```

```text
code 0, result 1
```

- **Method:** It takes the base-2 logarithm of the sum of the sizes of the eigenvalues of the partial transpose.

### `realign`

- **In plain words:** Rearranges the entries of a two-part state into a new table. You need it as the first step of the realignment test for entanglement. This function is in the module `ppt`.

- **Call:** `int32_t rm_qinfo_realign(size_t da, size_t db, const rm_qinfo_complex *rho, size_t rho_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_error_detail *detail);`
  Single precision: `int32_t rm_qinfo_realign_f32(size_t da, size_t db, const rm_qinfo_complex_f32 *rho, size_t rho_len, rm_qinfo_complex_f32 *out, size_t out_len, rm_qinfo_error_detail *detail);`
  Both precisions have the same arguments and the same entry counts.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `da` | `size_t` | none | the sizes of the two parts, at least 1, with `da*db` at most 64 and `da*da` at most 64. | 1 to 64 |
  | `db` | `size_t` | none | the sizes of the two parts, at least 1, with `da*db` at most 64 and `da*da` at most 64. | 1 to 64 |
  | `rho` | `const rm_qinfo_complex *` | none | the joint table, finite and Hermitian. | n² entries; `rho_len` gives the length; not null |
  | `rho_len` | `size_t` | entries | Number of entries of `rho`, not bytes. | Exact for inputs; at least the size for scratch |
  | `detail` | `rm_qinfo_error_detail *` | none | Caller-owned error detail. | May be null |

  Entry counts: `rho, out: n²`.
- **Result:** The new table, written into `out`, row-major. The function writes it to `out` (`rm_qinfo_complex *`). It returns `RM_QINFO_OK` (0) on success. Summary: Realigned matrix.
- **Errors:**
  - `RM_QINFO_INVALID_INPUT` (1): a size is not valid, `rho` has the wrong size, has an entry that is not finite, or is not Hermitian, or `out` is too short. Correct the input that `detail->field` names. The code gives the argument position.
  - `RM_QINFO_NULL_POINTER` (3): a pointer other than `detail` is null. Give a valid pointer, even when a length is zero.
  - `RM_QINFO_INVALID_INPUT` (1) at an output position: an output buffer overlaps another buffer. Use separate storage.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    rm_qinfo_complex rho[16] = {{0.5, 0}, {0, 0}, {0, 0}, {0.5, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0.5, 0}, {0, 0}, {0, 0}, {0.5, 0}};
    rm_qinfo_complex out[16] = {{0, 0}};
    int32_t rc = rm_qinfo_realign(2, 2, rho, 16, out, 16, NULL);
    printf("code %d\n", (int)rc);
    for (size_t i = 0; i < 16; i++) printf("%g%+gi ", out[i].re, out[i].im);
    printf("\n");
    return 0;
}
```

```text
code 0
0.5+0i 0-0i 0+0i 0+0i 0-0i 0.5-0i 0-0i 0-0i 0+0i 0+0i 0.5+0i 0+0i 0+0i 0-0i 0+0i 0.5+0i
```

- **Method:** It moves each entry to a new row and column by a fixed rule.

### `ccnr_norm`

- **In plain words:** Gives you a number that can show that a state is entangled. If the number is more than 1 for a state with trace 1, the state is entangled. This function is in the module `ppt`.

- **Call:** `int32_t rm_qinfo_ccnr_norm(size_t da, size_t db, const rm_qinfo_complex *rho, size_t rho_len, rm_qinfo_complex *work, size_t work_len, double *result, rm_qinfo_error_detail *detail);`
  Single precision: `int32_t rm_qinfo_ccnr_norm_f32(size_t da, size_t db, const rm_qinfo_complex_f32 *rho, size_t rho_len, rm_qinfo_complex_f32 *work, size_t work_len, float *result, rm_qinfo_error_detail *detail);`
  Both precisions have the same arguments and the same entry counts.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `da` | `size_t` | none | as for `realign`. | 1 to 64 |
  | `db` | `size_t` | none | as for `realign`. | 1 to 64 |
  | `rho` | `const rm_qinfo_complex *` | none | as for `realign`. | n² entries; `rho_len` gives the length; not null |
  | `rho_len` | `size_t` | entries | Number of entries of `rho`, not bytes. | Exact for inputs; at least the size for scratch |
  | `work` | `rm_qinfo_complex *` | none | Scratch storage. The function overwrites it. | 3n² entries; `work_len` gives the length; not null |
  | `work_len` | `size_t` | entries | Number of entries of `work`, not bytes. | Exact for inputs; at least the size for scratch |
  | `detail` | `rm_qinfo_error_detail *` | none | Caller-owned error detail. | May be null |

  Entry counts: `rho: n²; work: 3n²; result: 1` real.
- **Result:** One real number, 0 or more, without units. The function writes it to `result` (`double *`). It returns `RM_QINFO_OK` (0) on success. Summary: CCNR norm.
- **Errors:**
  - `RM_QINFO_NO_VALUE` (2) or `RM_QINFO_INVALID_INPUT` (1): a size or `rho` is not valid, `work` is too short, or the eigenvalue steps do not converge. Correct the input that `detail->field` names. The code gives the argument position.
  - `RM_QINFO_NULL_POINTER` (3): a pointer other than `detail` is null. Give a valid pointer, even when a length is zero.
  - `RM_QINFO_INVALID_INPUT` (1) at an output position: an output buffer overlaps another buffer. Use separate storage.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    rm_qinfo_complex rho[16] = {{0.5, 0}, {0, 0}, {0, 0}, {0.5, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0.5, 0}, {0, 0}, {0, 0}, {0.5, 0}};
    rm_qinfo_complex work[48] = {{0, 0}};
    double result = 0;
    int32_t rc = rm_qinfo_ccnr_norm(2, 2, rho, 16, work, 48, &result, NULL);
    printf("code %d, result %g\n", (int)rc, result);
    return 0;
}
```

```text
code 0, result 2
```

- **Method:** It sums the square roots of the eigenvalues of the realigned table times its conjugate transpose.

### `fidelity`

- **In plain words:** Tells you how much two states look alike. You need it to compare the state that you made with the state that you wanted.

- **Call:** `int32_t rm_qinfo_fidelity(size_t d, const rm_qinfo_complex *rho, size_t rho_len, const rm_qinfo_complex *sigma, size_t sigma_len, rm_qinfo_complex *work, size_t work_len, double *result, rm_qinfo_error_detail *detail);`
  Single precision: `int32_t rm_qinfo_fidelity_f32(size_t d, const rm_qinfo_complex_f32 *rho, size_t rho_len, const rm_qinfo_complex_f32 *sigma, size_t sigma_len, rm_qinfo_complex_f32 *work, size_t work_len, float *result, rm_qinfo_error_detail *detail);`
  Both precisions have the same arguments and the same entry counts.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `size_t` | none | the dimension, from 1 to 64. | 1 to 64 |
  | `rho` | `const rm_qinfo_complex *` | none | two density matrices, `d*d` complex numbers each, finite, Hermitian and positive semidefinite, without units. | d² entries; `rho_len` gives the length; not null |
  | `rho_len` | `size_t` | entries | Number of entries of `rho`, not bytes. | Exact for inputs; at least the size for scratch |
  | `sigma` | `const rm_qinfo_complex *` | none | two density matrices, `d*d` complex numbers each, finite, Hermitian and positive semidefinite, without units. | d² entries; `sigma_len` gives the length; not null |
  | `sigma_len` | `size_t` | entries | Number of entries of `sigma`, not bytes. | Exact for inputs; at least the size for scratch |
  | `work` | `rm_qinfo_complex *` | none | Scratch storage. The function overwrites it. | 4d² entries; `work_len` gives the length; not null |
  | `work_len` | `size_t` | entries | Number of entries of `work`, not bytes. | Exact for inputs; at least the size for scratch |
  | `detail` | `rm_qinfo_error_detail *` | none | Caller-owned error detail. | May be null |

  Entry counts: `rho, sigma: d²; work: 4d²; result: 1` real.
- **Result:** One real number from 0 to 1. 1 means that the states are equal. The function writes it to `result` (`double *`). It returns `RM_QINFO_OK` (0) on success. Summary: Squared Uhlmann fidelity.
- **Errors:**
  - `RM_QINFO_NO_VALUE` (2) or `RM_QINFO_INVALID_INPUT` (1): `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the eigenvalue steps do not converge. Correct the input that `detail->field` names. The code gives the argument position.
  - `RM_QINFO_NULL_POINTER` (3): a pointer other than `detail` is null. Give a valid pointer, even when a length is zero.
  - `RM_QINFO_INVALID_INPUT` (1) at an output position: an output buffer overlaps another buffer. Use separate storage.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    rm_qinfo_complex rho[4] = {{0.5, 0}, {0, 0}, {0, 0}, {0.5, 0}};
    rm_qinfo_complex sigma[4] = {{1, 0}, {0, 0}, {0, 0}, {0, 0}};
    rm_qinfo_complex work[16] = {{0, 0}};
    double result = 0;
    int32_t rc = rm_qinfo_fidelity(2, rho, 4, sigma, 4, work, 16, &result, NULL);
    printf("code %d, result %g\n", (int)rc, result);
    return 0;
}
```

```text
code 0, result 0.5
```

- **Method:** It uses the formula of Uhlmann: the square of the trace of the square root of the product that has the square root of `rho` on both sides of `sigma`.

### `trace_distance`

- **In plain words:** Tells you how well an observer can tell two states apart. You need it when you want the best chance to see a difference.

- **Call:** `int32_t rm_qinfo_trace_distance(size_t d, const rm_qinfo_complex *rho, size_t rho_len, const rm_qinfo_complex *sigma, size_t sigma_len, rm_qinfo_complex *work, size_t work_len, double *result, rm_qinfo_error_detail *detail);`
  Single precision: `int32_t rm_qinfo_trace_distance_f32(size_t d, const rm_qinfo_complex_f32 *rho, size_t rho_len, const rm_qinfo_complex_f32 *sigma, size_t sigma_len, rm_qinfo_complex_f32 *work, size_t work_len, float *result, rm_qinfo_error_detail *detail);`
  Both precisions have the same arguments and the same entry counts.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `size_t` | none | the dimension, from 1 to 64. | 1 to 64 |
  | `rho` | `const rm_qinfo_complex *` | none | two Hermitian tables, `d*d` finite complex numbers each, without units. | d² entries; `rho_len` gives the length; not null |
  | `rho_len` | `size_t` | entries | Number of entries of `rho`, not bytes. | Exact for inputs; at least the size for scratch |
  | `sigma` | `const rm_qinfo_complex *` | none | two Hermitian tables, `d*d` finite complex numbers each, without units. | d² entries; `sigma_len` gives the length; not null |
  | `sigma_len` | `size_t` | entries | Number of entries of `sigma`, not bytes. | Exact for inputs; at least the size for scratch |
  | `work` | `rm_qinfo_complex *` | none | Scratch storage. The function overwrites it. | 2d² entries; `work_len` gives the length; not null |
  | `work_len` | `size_t` | entries | Number of entries of `work`, not bytes. | Exact for inputs; at least the size for scratch |
  | `detail` | `rm_qinfo_error_detail *` | none | Caller-owned error detail. | May be null |

  Entry counts: `rho, sigma: d²; work: 2d²; result: 1` real.
- **Result:** One real number from 0 to 1 for states. 0 means that the states are equal. The function writes it to `result` (`double *`). It returns `RM_QINFO_OK` (0) on success. Summary: Trace distance.
- **Errors:**
  - `RM_QINFO_NO_VALUE` (2) or `RM_QINFO_INVALID_INPUT` (1): `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, or is not Hermitian, `work` is too short, or the eigenvalue steps do not converge. Correct the input that `detail->field` names. The code gives the argument position.
  - `RM_QINFO_NULL_POINTER` (3): a pointer other than `detail` is null. Give a valid pointer, even when a length is zero.
  - `RM_QINFO_INVALID_INPUT` (1) at an output position: an output buffer overlaps another buffer. Use separate storage.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    rm_qinfo_complex rho[4] = {{0.5, 0}, {0, 0}, {0, 0}, {0.5, 0}};
    rm_qinfo_complex sigma[4] = {{1, 0}, {0, 0}, {0, 0}, {0, 0}};
    rm_qinfo_complex work[8] = {{0, 0}};
    double result = 0;
    int32_t rc = rm_qinfo_trace_distance(2, rho, 4, sigma, 4, work, 8, &result, NULL);
    printf("code %d, result %g\n", (int)rc, result);
    return 0;
}
```

```text
code 0, result 0.5
```

- **Method:** It takes half of the sum of the sizes of the eigenvalues of the difference.

### `bures_distance`

- **In plain words:** Tells you how far apart two states are, as a true distance that comes from the fidelity. You need it when you want a distance that follows how much states look alike.

- **Call:** `int32_t rm_qinfo_bures_distance(size_t d, const rm_qinfo_complex *rho, size_t rho_len, const rm_qinfo_complex *sigma, size_t sigma_len, rm_qinfo_complex *work, size_t work_len, double *result, rm_qinfo_error_detail *detail);`
  Single precision: `int32_t rm_qinfo_bures_distance_f32(size_t d, const rm_qinfo_complex_f32 *rho, size_t rho_len, const rm_qinfo_complex_f32 *sigma, size_t sigma_len, rm_qinfo_complex_f32 *work, size_t work_len, float *result, rm_qinfo_error_detail *detail);`
  Both precisions have the same arguments and the same entry counts.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `size_t` | none | the dimension, from 1 to 64. | 1 to 64 |
  | `rho` | `const rm_qinfo_complex *` | none | two density matrices, finite, Hermitian and positive semidefinite, without units. | d² entries; `rho_len` gives the length; not null |
  | `rho_len` | `size_t` | entries | Number of entries of `rho`, not bytes. | Exact for inputs; at least the size for scratch |
  | `sigma` | `const rm_qinfo_complex *` | none | two density matrices, finite, Hermitian and positive semidefinite, without units. | d² entries; `sigma_len` gives the length; not null |
  | `sigma_len` | `size_t` | entries | Number of entries of `sigma`, not bytes. | Exact for inputs; at least the size for scratch |
  | `work` | `rm_qinfo_complex *` | none | Scratch storage. The function overwrites it. | 4d² entries; `work_len` gives the length; not null |
  | `work_len` | `size_t` | entries | Number of entries of `work`, not bytes. | Exact for inputs; at least the size for scratch |
  | `detail` | `rm_qinfo_error_detail *` | none | Caller-owned error detail. | May be null |

  Entry counts: `rho, sigma: d²; work: 4d²; result: 1` real.
- **Result:** One real number from 0 to the square root of 2. 0 means that the states are equal. The function writes it to `result` (`double *`). It returns `RM_QINFO_OK` (0) on success. Summary: Bures distance.
- **Errors:**
  - `RM_QINFO_NO_VALUE` (2) or `RM_QINFO_INVALID_INPUT` (1): `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the eigenvalue steps do not converge. Correct the input that `detail->field` names. The code gives the argument position.
  - `RM_QINFO_NULL_POINTER` (3): a pointer other than `detail` is null. Give a valid pointer, even when a length is zero.
  - `RM_QINFO_INVALID_INPUT` (1) at an output position: an output buffer overlaps another buffer. Use separate storage.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    rm_qinfo_complex rho[4] = {{0.5, 0}, {0, 0}, {0, 0}, {0.5, 0}};
    rm_qinfo_complex sigma[4] = {{1, 0}, {0, 0}, {0, 0}, {0, 0}};
    rm_qinfo_complex work[16] = {{0, 0}};
    double result = 0;
    int32_t rc = rm_qinfo_bures_distance(2, rho, 4, sigma, 4, work, 16, &result, NULL);
    printf("code %d, result %g\n", (int)rc, result);
    return 0;
}
```

```text
code 0, result 0.765367
```

- **Method:** It computes the square root of (trace of `rho` + trace of `sigma` - 2 times the square root of the fidelity).

### `hilbert_schmidt_distance`

- **In plain words:** Tells you how far apart two tables are, entry by entry. You need it for a quick distance without work space. This function is in the module `distance`.

- **Call:** `int32_t rm_qinfo_hilbert_schmidt_distance(size_t d, const rm_qinfo_complex *rho, size_t rho_len, const rm_qinfo_complex *sigma, size_t sigma_len, double *result, rm_qinfo_error_detail *detail);`
  Single precision: `int32_t rm_qinfo_hilbert_schmidt_distance_f32(size_t d, const rm_qinfo_complex_f32 *rho, size_t rho_len, const rm_qinfo_complex_f32 *sigma, size_t sigma_len, float *result, rm_qinfo_error_detail *detail);`
  Both precisions have the same arguments and the same entry counts.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `size_t` | none | the dimension, from 1 to 64. | 1 to 64 |
  | `rho` | `const rm_qinfo_complex *` | none | two Hermitian tables, `d*d` finite complex numbers each, without units. | d² entries; `rho_len` gives the length; not null |
  | `rho_len` | `size_t` | entries | Number of entries of `rho`, not bytes. | Exact for inputs; at least the size for scratch |
  | `sigma` | `const rm_qinfo_complex *` | none | two Hermitian tables, `d*d` finite complex numbers each, without units. | d² entries; `sigma_len` gives the length; not null |
  | `sigma_len` | `size_t` | entries | Number of entries of `sigma`, not bytes. | Exact for inputs; at least the size for scratch |
  | `detail` | `rm_qinfo_error_detail *` | none | Caller-owned error detail. | May be null |

  Entry counts: `rho, sigma: d²; result: 1` real.
- **Result:** One real number, 0 or more. 0 means that the tables are equal. The function writes it to `result` (`double *`). It returns `RM_QINFO_OK` (0) on success. Summary: Hilbert-Schmidt distance.
- **Errors:**
  - `RM_QINFO_INVALID_INPUT` (1): `d` is not valid, or a table has the wrong size, has an entry that is not finite, or is not Hermitian. Correct the input that `detail->field` names. The code gives the argument position.
  - `RM_QINFO_NULL_POINTER` (3): a pointer other than `detail` is null. Give a valid pointer, even when a length is zero.
  - `RM_QINFO_INVALID_INPUT` (1) at an output position: an output buffer overlaps another buffer. Use separate storage.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    rm_qinfo_complex rho[4] = {{0.5, 0}, {0, 0}, {0, 0}, {0.5, 0}};
    rm_qinfo_complex sigma[4] = {{1, 0}, {0, 0}, {0, 0}, {0, 0}};
    double result = 0;
    int32_t rc = rm_qinfo_hilbert_schmidt_distance(2, rho, 4, sigma, 4, &result, NULL);
    printf("code %d, result %g\n", (int)rc, result);
    return 0;
}
```

```text
code 0, result 0.707107
```

- **Method:** It takes the square root of the sum of the squared sizes of the differences, scaled to avoid overflow.

### `jensen_shannon_divergence`

- **In plain words:** Tells you how different two states are, on a scale from 0 to 1 bit. You need it when you want a smooth number that is the same in both directions. This function is in the module `distance`.

- **Call:** `int32_t rm_qinfo_jensen_shannon_divergence(size_t d, const rm_qinfo_complex *rho, size_t rho_len, const rm_qinfo_complex *sigma, size_t sigma_len, rm_qinfo_complex *work, size_t work_len, double *result, rm_qinfo_error_detail *detail);`
  Single precision: `int32_t rm_qinfo_jensen_shannon_divergence_f32(size_t d, const rm_qinfo_complex_f32 *rho, size_t rho_len, const rm_qinfo_complex_f32 *sigma, size_t sigma_len, rm_qinfo_complex_f32 *work, size_t work_len, float *result, rm_qinfo_error_detail *detail);`
  Both precisions have the same arguments and the same entry counts.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `size_t` | none | the dimension, from 1 to 64. | 1 to 64 |
  | `rho` | `const rm_qinfo_complex *` | none | two density matrices, finite, Hermitian and positive semidefinite, without units. | d² entries; `rho_len` gives the length; not null |
  | `rho_len` | `size_t` | entries | Number of entries of `rho`, not bytes. | Exact for inputs; at least the size for scratch |
  | `sigma` | `const rm_qinfo_complex *` | none | two density matrices, finite, Hermitian and positive semidefinite, without units. | d² entries; `sigma_len` gives the length; not null |
  | `sigma_len` | `size_t` | entries | Number of entries of `sigma`, not bytes. | Exact for inputs; at least the size for scratch |
  | `work` | `rm_qinfo_complex *` | none | Scratch storage. The function overwrites it. | 2d² entries; `work_len` gives the length; not null |
  | `work_len` | `size_t` | entries | Number of entries of `work`, not bytes. | Exact for inputs; at least the size for scratch |
  | `detail` | `rm_qinfo_error_detail *` | none | Caller-owned error detail. | May be null |

  Entry counts: `rho, sigma: d²; work: 2d²; result: 1` real.
- **Result:** One real number from 0 to 1, in bits. The function writes it to `result` (`double *`). It returns `RM_QINFO_OK` (0) on success. Summary: Jensen-Shannon divergence, bits.
- **Errors:**
  - `RM_QINFO_NO_VALUE` (2) or `RM_QINFO_INVALID_INPUT` (1): `d` is not valid, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the eigenvalue steps do not converge. Correct the input that `detail->field` names. The code gives the argument position.
  - `RM_QINFO_NULL_POINTER` (3): a pointer other than `detail` is null. Give a valid pointer, even when a length is zero.
  - `RM_QINFO_INVALID_INPUT` (1) at an output position: an output buffer overlaps another buffer. Use separate storage.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    rm_qinfo_complex rho[4] = {{0.5, 0}, {0, 0}, {0, 0}, {0.5, 0}};
    rm_qinfo_complex sigma[4] = {{1, 0}, {0, 0}, {0, 0}, {0, 0}};
    rm_qinfo_complex work[8] = {{0, 0}};
    double result = 0;
    int32_t rc = rm_qinfo_jensen_shannon_divergence(2, rho, 4, sigma, 4, work, 8, &result, NULL);
    printf("code %d, result %g\n", (int)rc, result);
    return 0;
}
```

```text
code 0, result 0.311278
```

- **Method:** It takes the entropy of the mean of the two states, minus the mean of their two entropies.

### `hermitian_eigenvalues`

- **In plain words:** Gives you the eigenvalues of a Hermitian table, from small to large. You need it when you want only the numbers and not the directions.

- **Call:** `int32_t rm_qinfo_hermitian_eigenvalues(size_t d, const rm_qinfo_complex *a, size_t a_len, double *values, size_t values_len, rm_qinfo_complex *work, size_t work_len, rm_qinfo_error_detail *detail);`
  Single precision: `int32_t rm_qinfo_hermitian_eigenvalues_f32(size_t d, const rm_qinfo_complex_f32 *a, size_t a_len, float *values, size_t values_len, rm_qinfo_complex_f32 *work, size_t work_len, rm_qinfo_error_detail *detail);`
  Both precisions have the same arguments and the same entry counts.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `size_t` | none | the size, from 1 to 64. | 1 to 64 |
  | `a` | `const rm_qinfo_complex *` | none | the Hermitian table, `d*d` finite complex numbers, row-major. | d² entries; `a_len` gives the length; not null |
  | `a_len` | `size_t` | entries | Number of entries of `a`, not bytes. | Exact for inputs; at least the size for scratch |
  | `work` | `rm_qinfo_complex *` | none | Scratch storage. The function overwrites it. | d² entries; `work_len` gives the length; not null |
  | `work_len` | `size_t` | entries | Number of entries of `work`, not bytes. | Exact for inputs; at least the size for scratch |
  | `detail` | `rm_qinfo_error_detail *` | none | Caller-owned error detail. | May be null |

  Entry counts: `a: d²; values: d` real; `work: d²`.
- **Result:** The `d` eigenvalues, in `values`, from small to large. They have the same unit as the entries of `a`. The function writes it to `values` (`double *`). It returns `RM_QINFO_OK` (0) on success. Summary: Ascending eigenvalues.
- **Errors:**
  - `RM_QINFO_NO_VALUE` (2) or `RM_QINFO_INVALID_INPUT` (1): `d` is outside 1 to 64, `a` has the wrong size, has an entry that is not finite, or is not Hermitian, `values` or `work` is too short, or the steps do not converge. Correct the input that `detail->field` names. The code gives the argument position.
  - `RM_QINFO_NULL_POINTER` (3): a pointer other than `detail` is null. Give a valid pointer, even when a length is zero.
  - `RM_QINFO_INVALID_INPUT` (1) at an output position: an output buffer overlaps another buffer. Use separate storage.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    rm_qinfo_complex a[4] = {{2, 0}, {0, 0}, {0, 0}, {1, 0}};
    rm_qinfo_complex work[4] = {{0, 0}};
    double values[2] = {0, 0};
    int32_t rc = rm_qinfo_hermitian_eigenvalues(2, a, 4, values, 2, work, 4, NULL);
    printf("code %d\n", (int)rc);
    for (size_t i = 0; i < 2; i++) printf("%g ", values[i]);
    printf("\n");
    return 0;
}
```

```text
code 0
1 2
```

- **Method:** It uses the Jacobi rotation method on the Hermitian table.

### `hermitian_eigen`

- **In plain words:** Gives you the eigenvalues and the eigenvectors of a Hermitian table. You need it when you also want the special directions.

- **Call:** `int32_t rm_qinfo_hermitian_eigen(size_t d, const rm_qinfo_complex *a, size_t a_len, double *values, size_t values_len, rm_qinfo_complex *vectors, size_t vectors_len, rm_qinfo_complex *work, size_t work_len, rm_qinfo_error_detail *detail);`
  Single precision: `int32_t rm_qinfo_hermitian_eigen_f32(size_t d, const rm_qinfo_complex_f32 *a, size_t a_len, float *values, size_t values_len, rm_qinfo_complex_f32 *vectors, size_t vectors_len, rm_qinfo_complex_f32 *work, size_t work_len, rm_qinfo_error_detail *detail);`
  Both precisions have the same arguments and the same entry counts.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `size_t` | none | the size, from 1 to 64. | 1 to 64 |
  | `a` | `const rm_qinfo_complex *` | none | the Hermitian table, `d*d` finite complex numbers. | d² entries; `a_len` gives the length; not null |
  | `a_len` | `size_t` | entries | Number of entries of `a`, not bytes. | Exact for inputs; at least the size for scratch |
  | `work` | `rm_qinfo_complex *` | none | Scratch storage. The function overwrites it. | d² each entries; `work_len` gives the length; not null |
  | `work_len` | `size_t` | entries | Number of entries of `work`, not bytes. | Exact for inputs; at least the size for scratch |
  | `detail` | `rm_qinfo_error_detail *` | none | Caller-owned error detail. | May be null |

  Entry counts: `a: d²; values: d` real; `vectors, work: d²` each.
- **Result:** The eigenvalues in `values`, from small to large. The eigenvectors are the columns of `vectors`. The function writes it to `values` (`double *`); `vectors` (`rm_qinfo_complex *`). It returns `RM_QINFO_OK` (0) on success. Summary: Eigenvalues and eigenvectors as columns.
- **Errors:**
  - `RM_QINFO_NO_VALUE` (2) or `RM_QINFO_INVALID_INPUT` (1): `d` is outside 1 to 64, `a` has the wrong size, has an entry that is not finite, or is not Hermitian, one of the output lists is too short, or the steps do not converge. Correct the input that `detail->field` names. The code gives the argument position.
  - `RM_QINFO_NULL_POINTER` (3): a pointer other than `detail` is null. Give a valid pointer, even when a length is zero.
  - `RM_QINFO_INVALID_INPUT` (1) at an output position: an output buffer overlaps another buffer. Use separate storage.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    rm_qinfo_complex a[4] = {{2, 0}, {0, 0}, {0, 0}, {1, 0}};
    rm_qinfo_complex vectors[4] = {{0, 0}};
    rm_qinfo_complex work[4] = {{0, 0}};
    double values[2] = {0, 0};
    int32_t rc = rm_qinfo_hermitian_eigen(2, a, 4, values, 2, vectors, 4, work, 4, NULL);
    printf("code %d\n", (int)rc);
    for (size_t i = 0; i < 2; i++) printf("%g ", values[i]);
    printf("\n");
    for (size_t i = 0; i < 4; i++) printf("%g%+gi ", vectors[i].re, vectors[i].im);
    printf("\n");
    return 0;
}
```

```text
code 0
1 2 
0+0i 1+0i 1+0i 0+0i
```

- **Method:** It uses the Jacobi rotation method and keeps the rotations as the eigenvectors.

### `psd_sqrt`

- **In plain words:** Gives you the square root of a table that has no negative eigenvalue. You need it for formulas that use the square root of a state.

- **Call:** `int32_t rm_qinfo_psd_sqrt(size_t d, const rm_qinfo_complex *a, size_t a_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_complex *work, size_t work_len, rm_qinfo_error_detail *detail);`
  Single precision: `int32_t rm_qinfo_psd_sqrt_f32(size_t d, const rm_qinfo_complex_f32 *a, size_t a_len, rm_qinfo_complex_f32 *out, size_t out_len, rm_qinfo_complex_f32 *work, size_t work_len, rm_qinfo_error_detail *detail);`
  Both precisions have the same arguments and the same entry counts.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `size_t` | none | the size, from 1 to 64. | 1 to 64 |
  | `a` | `const rm_qinfo_complex *` | none | the Hermitian table, `d*d` finite complex numbers, positive semidefinite. | d² entries; `a_len` gives the length; not null |
  | `a_len` | `size_t` | entries | Number of entries of `a`, not bytes. | Exact for inputs; at least the size for scratch |
  | `work` | `rm_qinfo_complex *` | none | Scratch storage. The function overwrites it. | 2d² entries; `work_len` gives the length; not null |
  | `work_len` | `size_t` | entries | Number of entries of `work`, not bytes. | Exact for inputs; at least the size for scratch |
  | `detail` | `rm_qinfo_error_detail *` | none | Caller-owned error detail. | May be null |

  Entry counts: `a, out: d²; work: 2d²`.
- **Result:** The square root table, written into `out`, row-major. Multiplied by itself, it gives `a`. The function writes it to `out` (`rm_qinfo_complex *`). It returns `RM_QINFO_OK` (0) on success. Summary: Positive semidefinite square root.
- **Errors:**
  - `RM_QINFO_NO_VALUE` (2) or `RM_QINFO_INVALID_INPUT` (1): `d` is outside 1 to 64, `a` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `out` or `work` is too short, or the steps do not converge. Correct the input that `detail->field` names. The code gives the argument position.
  - `RM_QINFO_NULL_POINTER` (3): a pointer other than `detail` is null. Give a valid pointer, even when a length is zero.
  - `RM_QINFO_INVALID_INPUT` (1) at an output position: an output buffer overlaps another buffer. Use separate storage.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    rm_qinfo_complex a[4] = {{4, 0}, {0, 0}, {0, 0}, {9, 0}};
    rm_qinfo_complex out[4] = {{0, 0}};
    rm_qinfo_complex work[8] = {{0, 0}};
    int32_t rc = rm_qinfo_psd_sqrt(2, a, 4, out, 4, work, 8, NULL);
    printf("code %d\n", (int)rc);
    for (size_t i = 0; i < 4; i++) printf("%g%+gi ", out[i].re, out[i].im);
    printf("\n");
    return 0;
}
```

```text
code 0
2+0i 0+0i 0+0i 3+0i
```

- **Method:** It finds the eigenvalues and eigenvectors, and rebuilds the table with the square roots of the eigenvalues.

### `shannon_entropy`

- **In plain words:** Tells you how uncertain a set of chances is. You need it for ordinary chances, for example the results of a measurement.

- **Call:** `int32_t rm_qinfo_shannon_entropy(const double *p, size_t p_len, double *result, rm_qinfo_error_detail *detail);`
  Single precision: `int32_t rm_qinfo_shannon_entropy_f32(const float *p, size_t p_len, float *result, rm_qinfo_error_detail *detail);`
  Both precisions have the same arguments and the same entry counts.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `const double *` | none | a list of chances, finite, not negative, without units. The list must not be empty. They should add up to 1, but the function does not check this. | nonempty real entries; `p_len` gives the length; not null |
  | `p_len` | `size_t` | entries | Number of entries of `p`, not bytes. | Exact for inputs; at least the size for scratch |
  | `detail` | `rm_qinfo_error_detail *` | none | Caller-owned error detail. | May be null |

  Entry counts: `p: nonempty` real; `result: 1` real.
- **Result:** One real number, 0 or more, in bits. The function writes it to `result` (`double *`). It returns `RM_QINFO_OK` (0) on success. Summary: Shannon entropy, bits.
- **Errors:**
  - `RM_QINFO_INVALID_INPUT` (1): `p` is empty, has an entry that is not finite, or has a negative entry. Correct the input that `detail->field` names. The code gives the argument position.
  - `RM_QINFO_NULL_POINTER` (3): a pointer other than `detail` is null. Give a valid pointer, even when a length is zero.
  - `RM_QINFO_INVALID_INPUT` (1) at an output position: an output buffer overlaps another buffer. Use separate storage.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    double p[3] = {0.5, 0.25, 0.25};
    double result = 0;
    int32_t rc = rm_qinfo_shannon_entropy(p, 3, &result, NULL);
    printf("code %d, result %g\n", (int)rc, result);
    return 0;
}
```

```text
code 0, result 1.5
```

- **Method:** It sums minus each chance times the base-2 logarithm of the chance, and skips the zeros.

### `von_neumann_entropy`

- **In plain words:** Tells you how mixed a quantum state is. 0 means that you know the state exactly. You need it to measure how much information a state lacks.

- **Call:** `int32_t rm_qinfo_von_neumann_entropy(size_t d, const rm_qinfo_complex *rho, size_t rho_len, rm_qinfo_complex *work, size_t work_len, double *result, rm_qinfo_error_detail *detail);`
  Single precision: `int32_t rm_qinfo_von_neumann_entropy_f32(size_t d, const rm_qinfo_complex_f32 *rho, size_t rho_len, rm_qinfo_complex_f32 *work, size_t work_len, float *result, rm_qinfo_error_detail *detail);`
  Both precisions have the same arguments and the same entry counts.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `size_t` | none | the size, from 1 to 64. | 1 to 64 |
  | `rho` | `const rm_qinfo_complex *` | none | the density matrix, `d*d` finite complex numbers, Hermitian, without units. | d² entries; `rho_len` gives the length; not null |
  | `rho_len` | `size_t` | entries | Number of entries of `rho`, not bytes. | Exact for inputs; at least the size for scratch |
  | `work` | `rm_qinfo_complex *` | none | Scratch storage. The function overwrites it. | d² entries; `work_len` gives the length; not null |
  | `work_len` | `size_t` | entries | Number of entries of `work`, not bytes. | Exact for inputs; at least the size for scratch |
  | `detail` | `rm_qinfo_error_detail *` | none | Caller-owned error detail. | May be null |

  Entry counts: `rho, work: d²; result: 1` real.
- **Result:** One real number, 0 or more, in bits. The function writes it to `result` (`double *`). It returns `RM_QINFO_OK` (0) on success. Summary: von Neumann entropy, bits.
- **Errors:**
  - `RM_QINFO_NO_VALUE` (2) or `RM_QINFO_INVALID_INPUT` (1): `d` is outside 1 to 64, `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the steps do not converge. Correct the input that `detail->field` names. The code gives the argument position.
  - `RM_QINFO_NULL_POINTER` (3): a pointer other than `detail` is null. Give a valid pointer, even when a length is zero.
  - `RM_QINFO_INVALID_INPUT` (1) at an output position: an output buffer overlaps another buffer. Use separate storage.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    rm_qinfo_complex rho[4] = {{0.5, 0}, {0, 0}, {0, 0}, {0.5, 0}};
    rm_qinfo_complex work[4] = {{0, 0}};
    double result = 0;
    int32_t rc = rm_qinfo_von_neumann_entropy(2, rho, 4, work, 4, &result, NULL);
    printf("code %d, result %g\n", (int)rc, result);
    return 0;
}
```

```text
code 0, result 1
```

- **Method:** It finds the eigenvalues and takes their Shannon entropy.

### `renyi_entropy`

- **In plain words:** Tells you how mixed a state is, with a setting that you choose. A high setting looks at the biggest eigenvalues. A low setting looks at all of them. You need it when one number is not enough.

- **Call:** `int32_t rm_qinfo_renyi_entropy(size_t d, double alpha, const rm_qinfo_complex *rho, size_t rho_len, rm_qinfo_complex *work, size_t work_len, double *result, rm_qinfo_error_detail *detail);`
  Single precision: `int32_t rm_qinfo_renyi_entropy_f32(size_t d, float alpha, const rm_qinfo_complex_f32 *rho, size_t rho_len, rm_qinfo_complex_f32 *work, size_t work_len, float *result, rm_qinfo_error_detail *detail);`
  Both precisions have the same arguments and the same entry counts.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `size_t` | none | the size, from 1 to 64. | 1 to 64 |
  | `alpha` | `double` | none | the setting, finite and more than 0, without units. | see meaning |
  | `rho` | `const rm_qinfo_complex *` | none | the density matrix, `d*d` finite complex numbers, Hermitian. | d² entries; `rho_len` gives the length; not null |
  | `rho_len` | `size_t` | entries | Number of entries of `rho`, not bytes. | Exact for inputs; at least the size for scratch |
  | `work` | `rm_qinfo_complex *` | none | Scratch storage. The function overwrites it. | d² entries; `work_len` gives the length; not null |
  | `work_len` | `size_t` | entries | Number of entries of `work`, not bytes. | Exact for inputs; at least the size for scratch |
  | `detail` | `rm_qinfo_error_detail *` | none | Caller-owned error detail. | May be null |

  Entry counts: `rho, work: d²; result: 1` real.
- **Result:** One real number, 0 or more, in bits. For `alpha` = 1 it is the von Neumann entropy. The function writes it to `result` (`double *`). It returns `RM_QINFO_OK` (0) on success. Summary: Renyi entropy, bits.
- **Errors:**
  - `RM_QINFO_NO_VALUE` (2) or `RM_QINFO_INVALID_INPUT` (1): `d` is outside 1 to 64, `alpha` is not finite or is 0 or less, `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the steps do not converge. Correct the input that `detail->field` names. The code gives the argument position.
  - `RM_QINFO_NULL_POINTER` (3): a pointer other than `detail` is null. Give a valid pointer, even when a length is zero.
  - `RM_QINFO_INVALID_INPUT` (1) at an output position: an output buffer overlaps another buffer. Use separate storage.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    rm_qinfo_complex rho[4] = {{0.5, 0}, {0, 0}, {0, 0}, {0.5, 0}};
    rm_qinfo_complex work[4] = {{0, 0}};
    double result = 0;
    int32_t rc = rm_qinfo_renyi_entropy(2, 2.0, rho, 4, work, 4, &result, NULL);
    printf("code %d, result %g\n", (int)rc, result);
    return 0;
}
```

```text
code 0, result 1
```

- **Method:** It takes the base-2 logarithm of the sum of the eigenvalues to the power `alpha`, and divides by 1 - `alpha`.

### `relative_entropy`

- **In plain words:** Tells you how bad it is to take one state for another. You need it to compare a real state with a model of it. The order of the two states matters.

- **Call:** `int32_t rm_qinfo_relative_entropy(size_t d, const rm_qinfo_complex *rho, size_t rho_len, const rm_qinfo_complex *sigma, size_t sigma_len, rm_qinfo_complex *work, size_t work_len, double *result, rm_qinfo_error_detail *detail);`
  Single precision: `int32_t rm_qinfo_relative_entropy_f32(size_t d, const rm_qinfo_complex_f32 *rho, size_t rho_len, const rm_qinfo_complex_f32 *sigma, size_t sigma_len, rm_qinfo_complex_f32 *work, size_t work_len, float *result, rm_qinfo_error_detail *detail);`
  Both precisions have the same arguments and the same entry counts.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `size_t` | none | the size, from 1 to 64. | 1 to 64 |
  | `rho` | `const rm_qinfo_complex *` | none | two density matrices, `d*d` finite complex numbers each, Hermitian, without units. | d² entries; `rho_len` gives the length; not null |
  | `rho_len` | `size_t` | entries | Number of entries of `rho`, not bytes. | Exact for inputs; at least the size for scratch |
  | `sigma` | `const rm_qinfo_complex *` | none | two density matrices, `d*d` finite complex numbers each, Hermitian, without units. | d² entries; `sigma_len` gives the length; not null |
  | `sigma_len` | `size_t` | entries | Number of entries of `sigma`, not bytes. | Exact for inputs; at least the size for scratch |
  | `work` | `rm_qinfo_complex *` | none | Scratch storage. The function overwrites it. | 3d² entries; `work_len` gives the length; not null |
  | `work_len` | `size_t` | entries | Number of entries of `work`, not bytes. | Exact for inputs; at least the size for scratch |
  | `detail` | `rm_qinfo_error_detail *` | none | Caller-owned error detail. | May be null |

  Entry counts: `rho, sigma: d²; work: 3d²; result: 1` real.
- **Result:** One real number, 0 or more, in bits. It can be infinite when `rho` has weight where `sigma` has none. The function writes it to `result` (`double *`). It returns `RM_QINFO_OK` (0) on success. Summary: Relative entropy, bits.
- **Errors:**
  - `RM_QINFO_NO_VALUE` (2) or `RM_QINFO_INVALID_INPUT` (1): `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the steps do not converge. Correct the input that `detail->field` names. The code gives the argument position.
  - `RM_QINFO_NULL_POINTER` (3): a pointer other than `detail` is null. Give a valid pointer, even when a length is zero.
  - `RM_QINFO_INVALID_INPUT` (1) at an output position: an output buffer overlaps another buffer. Use separate storage.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    rm_qinfo_complex rho[4] = {{0.5, 0}, {0, 0}, {0, 0}, {0.5, 0}};
    rm_qinfo_complex sigma[4] = {{0.75, 0}, {0, 0}, {0, 0}, {0.25, 0}};
    rm_qinfo_complex work[12] = {{0, 0}};
    double result = 0;
    int32_t rc = rm_qinfo_relative_entropy(2, rho, 4, sigma, 4, work, 12, &result, NULL);
    printf("code %d, result %g\n", (int)rc, result);
    return 0;
}
```

```text
code 0, result 0.207519
```

- **Method:** It finds the eigenvalues and eigenvectors of both tables and sums `rho` times the difference of the logarithms.

### `conditional_entropy`

- **In plain words:** Tells you how much uncertainty is left in part A when you know part B. The result can be negative for entangled states. This function is in the module `entropy`.

- **Call:** `int32_t rm_qinfo_conditional_entropy(size_t da, size_t db, const rm_qinfo_complex *rho, size_t rho_len, rm_qinfo_complex *work, size_t work_len, double *result, rm_qinfo_error_detail *detail);`
  Single precision: `int32_t rm_qinfo_conditional_entropy_f32(size_t da, size_t db, const rm_qinfo_complex_f32 *rho, size_t rho_len, rm_qinfo_complex_f32 *work, size_t work_len, float *result, rm_qinfo_error_detail *detail);`
  Both precisions have the same arguments and the same entry counts.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `da` | `size_t` | none | the sizes of the two parts, at least 1, with a product of at most 64. | 1 to 64 |
  | `db` | `size_t` | none | the sizes of the two parts, at least 1, with a product of at most 64. | 1 to 64 |
  | `rho` | `const rm_qinfo_complex *` | none | the joint density matrix, finite, Hermitian and positive semidefinite. | n² entries; `rho_len` gives the length; not null |
  | `rho_len` | `size_t` | entries | Number of entries of `rho`, not bytes. | Exact for inputs; at least the size for scratch |
  | `work` | `rm_qinfo_complex *` | none | Scratch storage. The function overwrites it. | 3n² entries; `work_len` gives the length; not null |
  | `work_len` | `size_t` | entries | Number of entries of `work`, not bytes. | Exact for inputs; at least the size for scratch |
  | `detail` | `rm_qinfo_error_detail *` | none | Caller-owned error detail. | May be null |

  Entry counts: `rho: n²; work: 3n²; result: 1` real.
- **Result:** One real number, in bits. The function writes it to `result` (`double *`). It returns `RM_QINFO_OK` (0) on success. Summary: Conditional entropy, bits.
- **Errors:**
  - `RM_QINFO_NO_VALUE` (2) or `RM_QINFO_INVALID_INPUT` (1): a size is not valid, `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the steps do not converge. Correct the input that `detail->field` names. The code gives the argument position.
  - `RM_QINFO_NULL_POINTER` (3): a pointer other than `detail` is null. Give a valid pointer, even when a length is zero.
  - `RM_QINFO_INVALID_INPUT` (1) at an output position: an output buffer overlaps another buffer. Use separate storage.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    rm_qinfo_complex rho[16] = {{0.5, 0}, {0, 0}, {0, 0}, {0.5, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0.5, 0}, {0, 0}, {0, 0}, {0.5, 0}};
    rm_qinfo_complex work[48] = {{0, 0}};
    double result = 0;
    int32_t rc = rm_qinfo_conditional_entropy(2, 2, rho, 16, work, 48, &result, NULL);
    printf("code %d, result %g\n", (int)rc, result);
    return 0;
}
```

```text
code 0, result -1
```

- **Method:** It takes the entropy of the whole state minus the entropy of part B.

### `mutual_information`

- **In plain words:** Tells you how much part A and part B know about each other. You need it to measure all links between two parts. This function is in the module `entropy`.

- **Call:** `int32_t rm_qinfo_mutual_information(size_t da, size_t db, const rm_qinfo_complex *rho, size_t rho_len, rm_qinfo_complex *work, size_t work_len, double *result, rm_qinfo_error_detail *detail);`
  Single precision: `int32_t rm_qinfo_mutual_information_f32(size_t da, size_t db, const rm_qinfo_complex_f32 *rho, size_t rho_len, rm_qinfo_complex_f32 *work, size_t work_len, float *result, rm_qinfo_error_detail *detail);`
  Both precisions have the same arguments and the same entry counts.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `da` | `size_t` | none | Dimension of part A. | 1 to 64 |
  | `db` | `size_t` | none | Dimension of part B. | 1 to 64 |
  | `rho` | `const rm_qinfo_complex *` | none | See the Inputs rules of the call. | n² entries; `rho_len` gives the length; not null |
  | `rho_len` | `size_t` | entries | Number of entries of `rho`, not bytes. | Exact for inputs; at least the size for scratch |
  | `work` | `rm_qinfo_complex *` | none | Scratch storage. The function overwrites it. | 3n² entries; `work_len` gives the length; not null |
  | `work_len` | `size_t` | entries | Number of entries of `work`, not bytes. | Exact for inputs; at least the size for scratch |
  | `detail` | `rm_qinfo_error_detail *` | none | Caller-owned error detail. | May be null |

  Entry counts: `rho: n²; work: 3n²; result: 1` real.
- **Result:** One real number, 0 or more, in bits. The function writes it to `result` (`double *`). It returns `RM_QINFO_OK` (0) on success. Summary: Mutual information, bits.
- **Errors:**
  - `RM_QINFO_INVALID_INPUT` (1): the same inputs are wrong as for `conditional_entropy`. Correct the input that `detail->field` names. The code gives the argument position.
  - `RM_QINFO_NULL_POINTER` (3): a pointer other than `detail` is null. Give a valid pointer, even when a length is zero.
  - `RM_QINFO_INVALID_INPUT` (1) at an output position: an output buffer overlaps another buffer. Use separate storage.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    rm_qinfo_complex rho[16] = {{0.5, 0}, {0, 0}, {0, 0}, {0.5, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0.5, 0}, {0, 0}, {0, 0}, {0.5, 0}};
    rm_qinfo_complex work[48] = {{0, 0}};
    double result = 0;
    int32_t rc = rm_qinfo_mutual_information(2, 2, rho, 16, work, 48, &result, NULL);
    printf("code %d, result %g\n", (int)rc, result);
    return 0;
}
```

```text
code 0, result 2
```

- **Method:** It adds the entropies of the two parts and subtracts the entropy of the whole state.

### `haar_state`

- **In plain words:** Turns random numbers into a random pure state of a system. You need it to test a method on states that are chosen in the fairest way. The library makes no random numbers, so you give them.

- **Call:** `int32_t rm_qinfo_haar_state(size_t d, const double *normals, size_t normals_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_error_detail *detail);`
  Single precision: `int32_t rm_qinfo_haar_state_f32(size_t d, const float *normals, size_t normals_len, rm_qinfo_complex_f32 *out, size_t out_len, rm_qinfo_error_detail *detail);`
  Both precisions have the same arguments and the same entry counts.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `size_t` | none | the dimension, from 1 to 64. | 1 to 64 |
  | `normals` | `const double *` | none | exactly `2*d` finite random numbers from the standard normal distribution (mean 0, spread 1), without units. | 2d real entries; `normals_len` gives the length; not null |
  | `normals_len` | `size_t` | entries | Number of entries of `normals`, not bytes. | Exact for inputs; at least the size for scratch |
  | `detail` | `rm_qinfo_error_detail *` | none | Caller-owned error detail. | May be null |

  Entry counts: `normals: 2d` real; `out: d`.
- **Result:** A ket of length 1, written into `out`. The function writes it to `out` (`rm_qinfo_complex *`). It returns `RM_QINFO_OK` (0) on success. Summary: Haar state.
- **Errors:**
  - `RM_QINFO_INVALID_INPUT` (1): `d` is outside 1 to 64, `normals` does not have exactly `2*d` finite numbers, `out` is too short, or all the numbers are zero. Correct the input that `detail->field` names. The code gives the argument position.
  - `RM_QINFO_NULL_POINTER` (3): a pointer other than `detail` is null. Give a valid pointer, even when a length is zero.
  - `RM_QINFO_INVALID_INPUT` (1) at an output position: an output buffer overlaps another buffer. Use separate storage.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    double normals[4] = {3, 0, 4, 0};
    rm_qinfo_complex out[2] = {{0, 0}};
    int32_t rc = rm_qinfo_haar_state(2, normals, 4, out, 2, NULL);
    printf("code %d\n", (int)rc);
    for (size_t i = 0; i < 2; i++) printf("%g%+gi ", out[i].re, out[i].im);
    printf("\n");
    return 0;
}
```

```text
code 0
0.6+0i 0.8+0i
```

- **Method:** It uses pairs of numbers as complex numbers and divides them by their total length.

### `haar_unitary`

- **In plain words:** Turns random numbers into a random rotation of a system. A rotation is a table that keeps all lengths. You need it to test a method on rotations that are chosen in the fairest way.

- **Call:** `int32_t rm_qinfo_haar_unitary(size_t d, const double *normals, size_t normals_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_error_detail *detail);`
  Single precision: `int32_t rm_qinfo_haar_unitary_f32(size_t d, const float *normals, size_t normals_len, rm_qinfo_complex_f32 *out, size_t out_len, rm_qinfo_error_detail *detail);`
  Both precisions have the same arguments and the same entry counts.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `size_t` | none | the dimension, from 1 to 64. | 1 to 64 |
  | `normals` | `const double *` | none | exactly `2*d*d` finite random numbers from the standard normal distribution (mean 0, spread 1), without units. | 2d² real entries; `normals_len` gives the length; not null |
  | `normals_len` | `size_t` | entries | Number of entries of `normals`, not bytes. | Exact for inputs; at least the size for scratch |
  | `detail` | `rm_qinfo_error_detail *` | none | Caller-owned error detail. | May be null |

  Entry counts: `normals: 2d²` real; `out: d²`.
- **Result:** A unitary table, written into `out`, row-major. The function writes it to `out` (`rm_qinfo_complex *`). It returns `RM_QINFO_OK` (0) on success. Summary: Haar unitary.
- **Errors:**
  - `RM_QINFO_INVALID_INPUT` (1): `d` is outside 1 to 64, `normals` does not have exactly `2*d*d` finite numbers, `out` is too short, or two columns depend on each other, so that one has length zero after the other is removed. Correct the input that `detail->field` names. The code gives the argument position.
  - `RM_QINFO_NULL_POINTER` (3): a pointer other than `detail` is null. Give a valid pointer, even when a length is zero.
  - `RM_QINFO_INVALID_INPUT` (1) at an output position: an output buffer overlaps another buffer. Use separate storage.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    double normals[8] = {1, 0, 0, 1, 1, 0, 2, 0};
    rm_qinfo_complex out[4] = {{0, 0}};
    int32_t rc = rm_qinfo_haar_unitary(2, normals, 8, out, 4, NULL);
    printf("code %d\n", (int)rc);
    for (size_t i = 0; i < 4; i++) printf("%g%+gi ", out[i].re, out[i].im);
    printf("\n");
    return 0;
}
```

```text
code 0
0.707107+0i -0.632456+0.316228i 0.707107+0i 0.632456-0.316228i
```

- **Method:** It makes the columns orthogonal one by one (the Gram-Schmidt method), with a positive real part on the diagonal of R.

### `choi_from_kraus`

- **In plain words:** Turns the Kraus operators of a channel into one big table, the Choi matrix. You need it to study a channel as one table.

- **Call:** `int32_t rm_qinfo_choi_from_kraus(size_t d, const rm_qinfo_complex *kraus, size_t kraus_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_error_detail *detail);`
  Single precision: `int32_t rm_qinfo_choi_from_kraus_f32(size_t d, const rm_qinfo_complex_f32 *kraus, size_t kraus_len, rm_qinfo_complex_f32 *out, size_t out_len, rm_qinfo_error_detail *detail);`
  Both precisions have the same arguments and the same entry counts.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `size_t` | none | the dimension, from 1 to 8 (`d*d` at most 64). | 1 to 64 |
  | `kraus` | `const rm_qinfo_complex *` | none | the operators, each `d*d` finite complex numbers, row-major. | nonempty multiple of d² entries; `kraus_len` gives the length; not null |
  | `kraus_len` | `size_t` | entries | Number of entries of `kraus`, not bytes. | Exact for inputs; at least the size for scratch |
  | `detail` | `rm_qinfo_error_detail *` | none | Caller-owned error detail. | May be null |

  Entry counts: `kraus: nonempty multiple of d²; out: d⁴; d² <= 64`.
- **Result:** The Choi matrix, written into `out`, row-major. It is not divided by `d`. The function writes it to `out` (`rm_qinfo_complex *`). It returns `RM_QINFO_OK` (0) on success. Summary: Choi matrix.
- **Errors:**
  - `RM_QINFO_INVALID_INPUT` (1): `d` is less than 1 or `d*d` is more than 64, `kraus` is empty, incomplete or not finite, or `out` is too short. Correct the input that `detail->field` names. The code gives the argument position.
  - `RM_QINFO_NULL_POINTER` (3): a pointer other than `detail` is null. Give a valid pointer, even when a length is zero.
  - `RM_QINFO_INVALID_INPUT` (1) at an output position: an output buffer overlaps another buffer. Use separate storage.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    rm_qinfo_complex kraus[4] = {{1, 0}, {0, 0}, {0, 0}, {1, 0}};
    rm_qinfo_complex out[16] = {{0, 0}};
    int32_t rc = rm_qinfo_choi_from_kraus(2, kraus, 4, out, 16, NULL);
    printf("code %d\n", (int)rc);
    for (size_t i = 0; i < 16; i++) printf("%g%+gi ", out[i].re, out[i].im);
    printf("\n");
    return 0;
}
```

```text
code 0
1+0i 0+0i 0+0i 1+0i 0+0i 0+0i 0+0i 0+0i 0+0i 0+0i 0+0i 0+0i 1+0i 0+0i 0+0i 1+0i
```

- **Method:** It sums, for each operator, the outer product of the operator with its conjugate.

### `superoperator_from_kraus`

- **In plain words:** Turns the Kraus operators of a channel into a table that you can multiply by a state. You need it when you want to apply a channel as one multiplication.

- **Call:** `int32_t rm_qinfo_superoperator_from_kraus(size_t d, const rm_qinfo_complex *kraus, size_t kraus_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_error_detail *detail);`
  Single precision: `int32_t rm_qinfo_superoperator_from_kraus_f32(size_t d, const rm_qinfo_complex_f32 *kraus, size_t kraus_len, rm_qinfo_complex_f32 *out, size_t out_len, rm_qinfo_error_detail *detail);`
  Both precisions have the same arguments and the same entry counts.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `size_t` | none | the dimension, from 1 to 8 (`d*d` at most 64). | 1 to 64 |
  | `kraus` | `const rm_qinfo_complex *` | none | the operators, each `d*d` finite complex numbers, row-major. | nonempty multiple of d² entries; `kraus_len` gives the length; not null |
  | `kraus_len` | `size_t` | entries | Number of entries of `kraus`, not bytes. | Exact for inputs; at least the size for scratch |
  | `detail` | `rm_qinfo_error_detail *` | none | Caller-owned error detail. | May be null |

  Entry counts: `kraus: nonempty multiple of d²; out: d⁴; d² <= 64`.
- **Result:** The table, written into `out`, row-major. It works on a state that is stored column by column. The function writes it to `out` (`rm_qinfo_complex *`). It returns `RM_QINFO_OK` (0) on success. Summary: Superoperator.
- **Errors:**
  - `RM_QINFO_INVALID_INPUT` (1): `d` is less than 1 or `d*d` is more than 64, `kraus` is empty, incomplete or not finite, or `out` is too short. Correct the input that `detail->field` names. The code gives the argument position.
  - `RM_QINFO_NULL_POINTER` (3): a pointer other than `detail` is null. Give a valid pointer, even when a length is zero.
  - `RM_QINFO_INVALID_INPUT` (1) at an output position: an output buffer overlaps another buffer. Use separate storage.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    rm_qinfo_complex kraus[4] = {{1, 0}, {0, 0}, {0, 0}, {1, 0}};
    rm_qinfo_complex out[16] = {{0, 0}};
    int32_t rc = rm_qinfo_superoperator_from_kraus(2, kraus, 4, out, 16, NULL);
    printf("code %d\n", (int)rc);
    for (size_t i = 0; i < 16; i++) printf("%g%+gi ", out[i].re, out[i].im);
    printf("\n");
    return 0;
}
```

```text
code 0
1+0i 0+0i 0+0i 0+0i 0+0i 1+0i 0+0i 0+0i 0+0i 0+0i 1+0i 0+0i 0+0i 0+0i 0+0i 1+0i
```

- **Method:** It sums, for each operator, the product of the conjugate of the operator and the operator.

### `ptm_from_kraus`

- **In plain words:** Turns the Kraus operators of a channel on qubits into a table of real numbers, the Pauli transfer matrix. You need it to see what a channel does to X, Y and Z.

- **Call:** `int32_t rm_qinfo_ptm_from_kraus(size_t n_qubits, const rm_qinfo_complex *kraus, size_t kraus_len, double *out, size_t out_len, rm_qinfo_complex *work, size_t work_len, rm_qinfo_error_detail *detail);`
  Single precision: `int32_t rm_qinfo_ptm_from_kraus_f32(size_t n_qubits, const rm_qinfo_complex_f32 *kraus, size_t kraus_len, float *out, size_t out_len, rm_qinfo_complex_f32 *work, size_t work_len, rm_qinfo_error_detail *detail);`
  Both precisions have the same arguments and the same entry counts.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n_qubits` | `size_t` | bits | the number of qubits, from 1 to 3. | see meaning |
  | `kraus` | `const rm_qinfo_complex *` | none | the operators, each `2^n` by `2^n` finite complex numbers. | nonempty multiple of d² entries; `kraus_len` gives the length; not null |
  | `kraus_len` | `size_t` | entries | Number of entries of `kraus`, not bytes. | Exact for inputs; at least the size for scratch |
  | `work` | `rm_qinfo_complex *` | none | Scratch storage. The function overwrites it. | 3d² entries; `work_len` gives the length; not null |
  | `work_len` | `size_t` | entries | Number of entries of `work`, not bytes. | Exact for inputs; at least the size for scratch |
  | `detail` | `rm_qinfo_error_detail *` | none | Caller-owned error detail. | May be null |

  Entry counts: `1 <= n_qubits <= 3; d = 2^n_qubits; kraus: nonempty multiple of d²; out: d⁴` real; `work: 3d²`.
- **Result:** The real table, written into `out`, row-major. The function writes it to `out` (`double *`). It returns `RM_QINFO_OK` (0) on success. Summary: Pauli transfer matrix.
- **Errors:**
  - `RM_QINFO_INVALID_INPUT` (1): `n_qubits` is outside 1 to 3, `kraus` is empty, incomplete or not finite, or `out` or `work` is too short. Correct the input that `detail->field` names. The code gives the argument position.
  - `RM_QINFO_NULL_POINTER` (3): a pointer other than `detail` is null. Give a valid pointer, even when a length is zero.
  - `RM_QINFO_INVALID_INPUT` (1) at an output position: an output buffer overlaps another buffer. Use separate storage.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    rm_qinfo_complex kraus[4] = {{1, 0}, {0, 0}, {0, 0}, {1, 0}};
    double out[16] = {0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0};
    rm_qinfo_complex work[12] = {{0, 0}};
    int32_t rc = rm_qinfo_ptm_from_kraus(1, kraus, 4, out, 16, work, 12, NULL);
    printf("code %d\n", (int)rc);
    for (size_t i = 0; i < 16; i++) printf("%g ", out[i]);
    printf("\n");
    return 0;
}
```

```text
code 0
1 0 0 0 0 1 0 0 0 0 1 0 0 0 0 1
```

- **Method:** It applies the channel to each Pauli string and reads off the part of each Pauli string in the result.

### `kraus_from_choi`

- **In plain words:** Turns the Choi matrix of a channel back into Kraus operators. You need it when you have the big table and want operators.

- **Call:** `int32_t rm_qinfo_kraus_from_choi(size_t d, const rm_qinfo_complex *choi, size_t choi_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_complex *work, size_t work_len, size_t *count, rm_qinfo_error_detail *detail);`
  Single precision: `int32_t rm_qinfo_kraus_from_choi_f32(size_t d, const rm_qinfo_complex_f32 *choi, size_t choi_len, rm_qinfo_complex_f32 *out, size_t out_len, rm_qinfo_complex_f32 *work, size_t work_len, size_t *count, rm_qinfo_error_detail *detail);`
  Both precisions have the same arguments and the same entry counts.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `size_t` | none | the dimension, from 1 to 8 (`d*d` at most 64). | 1 to 64 |
  | `choi` | `const rm_qinfo_complex *` | none | the Choi matrix, `d` to the fourth power finite complex numbers, Hermitian. | d⁴ entries; `choi_len` gives the length; not null |
  | `choi_len` | `size_t` | entries | Number of entries of `choi`, not bytes. | Exact for inputs; at least the size for scratch |
  | `work` | `rm_qinfo_complex *` | none | Scratch storage. The function overwrites it. | 2d⁴ entries; `work_len` gives the length; not null |
  | `work_len` | `size_t` | entries | Number of entries of `work`, not bytes. | Exact for inputs; at least the size for scratch |
  | `detail` | `rm_qinfo_error_detail *` | none | Caller-owned error detail. | May be null |

  Entry counts: `choi, out: d⁴; work: 2d⁴; count: 1` size_t; `d² <= 64`.
- **Result:** The number of operators, and the operators in `out`. The operators are not unique. The function writes it to `out` (`rm_qinfo_complex *`); `count` (`size_t *`). It returns `RM_QINFO_OK` (0) on success. Summary: Operator count; first `count * d²` entries written.
- **Errors:**
  - `RM_QINFO_NO_VALUE` (2) or `RM_QINFO_INVALID_INPUT` (1): `d` is less than 1 or `d*d` is more than 64, `choi` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `out` or `work` is too short, or the steps do not converge. Correct the input that `detail->field` names. The code gives the argument position.
  - `RM_QINFO_NULL_POINTER` (3): a pointer other than `detail` is null. Give a valid pointer, even when a length is zero.
  - `RM_QINFO_INVALID_INPUT` (1) at an output position: an output buffer overlaps another buffer. Use separate storage.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    rm_qinfo_complex choi[16] = {{1, 0}, {0, 0}, {0, 0}, {1, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {1, 0}, {0, 0}, {0, 0}, {1, 0}};
    rm_qinfo_complex out[16] = {{0, 0}};
    rm_qinfo_complex work[32] = {{0, 0}};
    size_t count = 0;
    int32_t rc = rm_qinfo_kraus_from_choi(2, choi, 16, out, 16, work, 32, &count, NULL);
    printf("code %d, count %zu\n", (int)rc, count);
    for (size_t i = 0; i < 4; i++) printf("%g%+gi ", out[i].re, out[i].im);
    printf("\n");
    return 0;
}
```

```text
code 0, count 1
1+0i 0+0i 0+0i 1+0i
```

- **Method:** It finds the eigenvalues and eigenvectors of the Choi matrix and scales each eigenvector by the root of its eigenvalue.

### `superoperator_from_choi`

- **In plain words:** Changes the Choi matrix of a channel into its superoperator. You need it to move between the two forms. This function is in the module `represent`.

- **Call:** `int32_t rm_qinfo_superoperator_from_choi(size_t d, const rm_qinfo_complex *choi, size_t choi_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_error_detail *detail);`
  Single precision: `int32_t rm_qinfo_superoperator_from_choi_f32(size_t d, const rm_qinfo_complex_f32 *choi, size_t choi_len, rm_qinfo_complex_f32 *out, size_t out_len, rm_qinfo_error_detail *detail);`
  Both precisions have the same arguments and the same entry counts.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `size_t` | none | the dimension, from 1 to 8. | 1 to 64 |
  | `choi` | `const rm_qinfo_complex *` | none | `d` to the fourth power finite complex numbers. | d⁴ entries; `choi_len` gives the length; not null |
  | `choi_len` | `size_t` | entries | Number of entries of `choi`, not bytes. | Exact for inputs; at least the size for scratch |
  | `detail` | `rm_qinfo_error_detail *` | none | Caller-owned error detail. | May be null |

  Entry counts: `choi, out: d⁴; d² <= 64`.
- **Result:** The superoperator, written into `out`. The function writes it to `out` (`rm_qinfo_complex *`). It returns `RM_QINFO_OK` (0) on success. Summary: Superoperator.
- **Errors:**
  - `RM_QINFO_INVALID_INPUT` (1): `d` is not valid, `choi` has the wrong size or an entry that is not finite, or `out` is too short. Correct the input that `detail->field` names. The code gives the argument position.
  - `RM_QINFO_NULL_POINTER` (3): a pointer other than `detail` is null. Give a valid pointer, even when a length is zero.
  - `RM_QINFO_INVALID_INPUT` (1) at an output position: an output buffer overlaps another buffer. Use separate storage.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    rm_qinfo_complex choi[16] = {{1, 0}, {0, 0}, {0, 0}, {1, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {1, 0}, {0, 0}, {0, 0}, {1, 0}};
    rm_qinfo_complex out[16] = {{0, 0}};
    int32_t rc = rm_qinfo_superoperator_from_choi(2, choi, 16, out, 16, NULL);
    printf("code %d\n", (int)rc);
    for (size_t i = 0; i < 16; i++) printf("%g%+gi ", out[i].re, out[i].im);
    printf("\n");
    return 0;
}
```

```text
code 0
1+0i 0+0i 0+0i 0+0i 0+0i 1+0i 0+0i 0+0i 0+0i 0+0i 1+0i 0+0i 0+0i 0+0i 0+0i 1+0i
```

- **Method:** It copies each entry to a new place by a fixed rule.

### `choi_from_superoperator`

- **In plain words:** Changes the superoperator of a channel into its Choi matrix. It is the inverse of `superoperator_from_choi`. This function is in the module `represent`.

- **Call:** `int32_t rm_qinfo_choi_from_superoperator(size_t d, const rm_qinfo_complex *superop, size_t superop_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_error_detail *detail);`
  Single precision: `int32_t rm_qinfo_choi_from_superoperator_f32(size_t d, const rm_qinfo_complex_f32 *superop, size_t superop_len, rm_qinfo_complex_f32 *out, size_t out_len, rm_qinfo_error_detail *detail);`
  Both precisions have the same arguments and the same entry counts.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `size_t` | none | the dimension, from 1 to 8. | 1 to 64 |
  | `superop` | `const rm_qinfo_complex *` | none | `d` to the fourth power finite complex numbers. | d⁴ entries; `superop_len` gives the length; not null |
  | `superop_len` | `size_t` | entries | Number of entries of `superop`, not bytes. | Exact for inputs; at least the size for scratch |
  | `detail` | `rm_qinfo_error_detail *` | none | Caller-owned error detail. | May be null |

  Entry counts: `superop, out: d⁴; d² <= 64`.
- **Result:** The Choi matrix, written into `out`. The function writes it to `out` (`rm_qinfo_complex *`). It returns `RM_QINFO_OK` (0) on success. Summary: Choi matrix.
- **Errors:**
  - `RM_QINFO_INVALID_INPUT` (1): `d` is not valid, `superop` has the wrong size or an entry that is not finite, or `out` is too short. Correct the input that `detail->field` names. The code gives the argument position.
  - `RM_QINFO_NULL_POINTER` (3): a pointer other than `detail` is null. Give a valid pointer, even when a length is zero.
  - `RM_QINFO_INVALID_INPUT` (1) at an output position: an output buffer overlaps another buffer. Use separate storage.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    rm_qinfo_complex superop[16] = {{1, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {1, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {1, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {1, 0}};
    rm_qinfo_complex out[16] = {{0, 0}};
    int32_t rc = rm_qinfo_choi_from_superoperator(2, superop, 16, out, 16, NULL);
    printf("code %d\n", (int)rc);
    for (size_t i = 0; i < 16; i++) printf("%g%+gi ", out[i].re, out[i].im);
    printf("\n");
    return 0;
}
```

```text
code 0
1+0i 0+0i 0+0i 1+0i 0+0i 0+0i 0+0i 0+0i 0+0i 0+0i 0+0i 0+0i 1+0i 0+0i 0+0i 1+0i
```

- **Method:** It copies each entry to a new place by a fixed rule.

### `trace_preserving_defect`

- **In plain words:** Tells you how far a channel is from keeping the total chance equal to 1. 0 means that the channel is exact. This function is in the module `represent`.

- **Call:** `int32_t rm_qinfo_trace_preserving_defect(size_t d, const rm_qinfo_complex *choi, size_t choi_len, double *result, rm_qinfo_error_detail *detail);`
  Single precision: `int32_t rm_qinfo_trace_preserving_defect_f32(size_t d, const rm_qinfo_complex_f32 *choi, size_t choi_len, float *result, rm_qinfo_error_detail *detail);`
  Both precisions have the same arguments and the same entry counts.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `size_t` | none | the dimension, from 1 to 8. | 1 to 64 |
  | `choi` | `const rm_qinfo_complex *` | none | the Choi matrix, `d` to the fourth power finite complex numbers. | d⁴ entries; `choi_len` gives the length; not null |
  | `choi_len` | `size_t` | entries | Number of entries of `choi`, not bytes. | Exact for inputs; at least the size for scratch |
  | `detail` | `rm_qinfo_error_detail *` | none | Caller-owned error detail. | May be null |

  Entry counts: `choi: d⁴; result: 1` real.
- **Result:** One real number, 0 or more, without units. The function writes it to `result` (`double *`). It returns `RM_QINFO_OK` (0) on success. Summary: Trace-preserving defect.
- **Errors:**
  - `RM_QINFO_INVALID_INPUT` (1): `d` is not valid, or `choi` has the wrong size or an entry that is not finite. Correct the input that `detail->field` names. The code gives the argument position.
  - `RM_QINFO_NULL_POINTER` (3): a pointer other than `detail` is null. Give a valid pointer, even when a length is zero.
  - `RM_QINFO_INVALID_INPUT` (1) at an output position: an output buffer overlaps another buffer. Use separate storage.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    rm_qinfo_complex choi[16] = {{1, 0}, {0, 0}, {0, 0}, {1, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {1, 0}, {0, 0}, {0, 0}, {1, 0}};
    double result = 0;
    int32_t rc = rm_qinfo_trace_preserving_defect(2, choi, 16, &result, NULL);
    printf("code %d, result %g\n", (int)rc, result);
    return 0;
}
```

```text
code 0, result 0
```

- **Method:** It takes the output partial trace of the Choi matrix, subtracts the identity and reports the largest entry size.

### `unital_defect`

- **In plain words:** Tells you how far a channel is from keeping the fully mixed state unchanged. 0 means that it does. This function is in the module `represent`.

- **Call:** `int32_t rm_qinfo_unital_defect(size_t d, const rm_qinfo_complex *choi, size_t choi_len, double *result, rm_qinfo_error_detail *detail);`
  Single precision: `int32_t rm_qinfo_unital_defect_f32(size_t d, const rm_qinfo_complex_f32 *choi, size_t choi_len, float *result, rm_qinfo_error_detail *detail);`
  Both precisions have the same arguments and the same entry counts.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `size_t` | none | the dimension, from 1 to 8. | 1 to 64 |
  | `choi` | `const rm_qinfo_complex *` | none | the Choi matrix, `d` to the fourth power finite complex numbers. | d⁴ entries; `choi_len` gives the length; not null |
  | `choi_len` | `size_t` | entries | Number of entries of `choi`, not bytes. | Exact for inputs; at least the size for scratch |
  | `detail` | `rm_qinfo_error_detail *` | none | Caller-owned error detail. | May be null |

  Entry counts: `choi: d⁴; result: 1` real.
- **Result:** One real number, 0 or more, without units. The function writes it to `result` (`double *`). It returns `RM_QINFO_OK` (0) on success. Summary: Unital defect.
- **Errors:**
  - `RM_QINFO_INVALID_INPUT` (1): `d` is not valid, or `choi` has the wrong size or an entry that is not finite. Correct the input that `detail->field` names. The code gives the argument position.
  - `RM_QINFO_NULL_POINTER` (3): a pointer other than `detail` is null. Give a valid pointer, even when a length is zero.
  - `RM_QINFO_INVALID_INPUT` (1) at an output position: an output buffer overlaps another buffer. Use separate storage.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    rm_qinfo_complex choi[16] = {{1, 0}, {0, 0}, {0, 0}, {1, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {1, 0}, {0, 0}, {0, 0}, {1, 0}};
    double result = 0;
    int32_t rc = rm_qinfo_unital_defect(2, choi, 16, &result, NULL);
    printf("code %d, result %g\n", (int)rc, result);
    return 0;
}
```

```text
code 0, result 0
```

- **Method:** It takes the input partial trace of the Choi matrix, subtracts the identity and reports the largest entry size.

### `stinespring_from_kraus`

- **In plain words:** Packs the Kraus operators of a channel into one tall table. The tall table shows the channel as a rotation of a larger system. This function is in the module `represent`.

- **Call:** `int32_t rm_qinfo_stinespring_from_kraus(size_t d, const rm_qinfo_complex *kraus, size_t kraus_len, rm_qinfo_complex *out, size_t out_len, size_t *count, rm_qinfo_error_detail *detail);`
  Single precision: `int32_t rm_qinfo_stinespring_from_kraus_f32(size_t d, const rm_qinfo_complex_f32 *kraus, size_t kraus_len, rm_qinfo_complex_f32 *out, size_t out_len, size_t *count, rm_qinfo_error_detail *detail);`
  Both precisions have the same arguments and the same entry counts.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `size_t` | none | the dimension. | 1 to 64 |
  | `kraus` | `const rm_qinfo_complex *` | none | the operators, each `d*d` finite complex numbers. | same length, a nonempty multiple of d² entries; `kraus_len` gives the length; not null |
  | `kraus_len` | `size_t` | entries | Number of entries of `kraus`, not bytes. | Exact for inputs; at least the size for scratch |
  | `detail` | `rm_qinfo_error_detail *` | none | Caller-owned error detail. | May be null |

  Entry counts: `kraus, out: same length, a nonempty multiple of d²; count: 1` size_t.
- **Result:** The number of operators, and the tall table in `out`. The function writes it to `out` (`rm_qinfo_complex *`); `count` (`size_t *`). It returns `RM_QINFO_OK` (0) on success. Summary: Operator count.
- **Errors:**
  - `RM_QINFO_INVALID_INPUT` (1): `d` is not valid, `kraus` is empty, incomplete or not finite, or `out` is too short. Correct the input that `detail->field` names. The code gives the argument position.
  - `RM_QINFO_NULL_POINTER` (3): a pointer other than `detail` is null. Give a valid pointer, even when a length is zero.
  - `RM_QINFO_INVALID_INPUT` (1) at an output position: an output buffer overlaps another buffer. Use separate storage.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    rm_qinfo_complex kraus[4] = {{1, 0}, {0, 0}, {0, 0}, {1, 0}};
    rm_qinfo_complex out[4] = {{0, 0}};
    size_t count = 0;
    int32_t rc = rm_qinfo_stinespring_from_kraus(2, kraus, 4, out, 4, &count, NULL);
    printf("code %d, count %zu\n", (int)rc, count);
    for (size_t i = 0; i < 4; i++) printf("%g%+gi ", out[i].re, out[i].im);
    printf("\n");
    return 0;
}
```

```text
code 0, count 1
1+0i 0+0i 0+0i 1+0i
```

- **Method:** It places the operators one above the other in a fixed order.

### `kraus_from_stinespring`

- **In plain words:** Takes the Kraus operators back out of the tall table of `stinespring_from_kraus`. This function is in the module `represent`.

- **Call:** `int32_t rm_qinfo_kraus_from_stinespring(size_t d, size_t n, const rm_qinfo_complex *v, size_t v_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_error_detail *detail);`
  Single precision: `int32_t rm_qinfo_kraus_from_stinespring_f32(size_t d, size_t n, const rm_qinfo_complex_f32 *v, size_t v_len, rm_qinfo_complex_f32 *out, size_t out_len, rm_qinfo_error_detail *detail);`
  Both precisions have the same arguments and the same entry counts.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `size_t` | none | the dimension. | 1 to 64 |
  | `n` | `size_t` | none | the number of operators. | see meaning |
  | `v` | `const rm_qinfo_complex *` | none | the tall table, `n*d` by `d`, finite. | n d² entries; `v_len` gives the length; not null |
  | `v_len` | `size_t` | entries | Number of entries of `v`, not bytes. | Exact for inputs; at least the size for scratch |
  | `detail` | `rm_qinfo_error_detail *` | none | Caller-owned error detail. | May be null |

  Entry counts: `v, out: n d²`.
- **Result:** The `n` operators, written into `out`. The function writes it to `out` (`rm_qinfo_complex *`). It returns `RM_QINFO_OK` (0) on success. Summary: Kraus operators.
- **Errors:**
  - `RM_QINFO_INVALID_INPUT` (1): `d` or `n` is not valid, `v` has the wrong size or an entry that is not finite, or `out` is too short. Correct the input that `detail->field` names. The code gives the argument position.
  - `RM_QINFO_NULL_POINTER` (3): a pointer other than `detail` is null. Give a valid pointer, even when a length is zero.
  - `RM_QINFO_INVALID_INPUT` (1) at an output position: an output buffer overlaps another buffer. Use separate storage.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    rm_qinfo_complex v[4] = {{1, 0}, {0, 0}, {0, 0}, {1, 0}};
    rm_qinfo_complex out[4] = {{0, 0}};
    int32_t rc = rm_qinfo_kraus_from_stinespring(2, 1, v, 4, out, 4, NULL);
    printf("code %d\n", (int)rc);
    for (size_t i = 0; i < 4; i++) printf("%g%+gi ", out[i].re, out[i].im);
    printf("\n");
    return 0;
}
```

```text
code 0
1+0i 0+0i 0+0i 1+0i
```

- **Method:** It cuts the tall table into blocks of `d` rows.

### `complementary_channel`

- **In plain words:** Tells you what the surroundings of a system learn when a channel acts on it. This function is in the module `represent`.

- **Call:** `int32_t rm_qinfo_complementary_channel(size_t d, const rm_qinfo_complex *kraus, size_t kraus_len, const rm_qinfo_complex *rho, size_t rho_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_complex *work, size_t work_len, size_t *count, rm_qinfo_error_detail *detail);`
  Single precision: `int32_t rm_qinfo_complementary_channel_f32(size_t d, const rm_qinfo_complex_f32 *kraus, size_t kraus_len, const rm_qinfo_complex_f32 *rho, size_t rho_len, rm_qinfo_complex_f32 *out, size_t out_len, rm_qinfo_complex_f32 *work, size_t work_len, size_t *count, rm_qinfo_error_detail *detail);`
  Both precisions have the same arguments and the same entry counts.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `size_t` | none | the dimension. | 1 to 64 |
  | `kraus` | `const rm_qinfo_complex *` | none | the operators, finite. | `kraus_len` gives the length; not null |
  | `kraus_len` | `size_t` | entries | Number of entries of `kraus`, not bytes. | Exact for inputs; at least the size for scratch |
  | `rho` | `const rm_qinfo_complex *` | none | the state, `d*d` finite complex numbers. | d² entries; `rho_len` gives the length; not null |
  | `rho_len` | `size_t` | entries | Number of entries of `rho`, not bytes. | Exact for inputs; at least the size for scratch |
  | `work` | `rm_qinfo_complex *` | none | Scratch storage. The function overwrites it. | kraus length entries; `work_len` gives the length; not null |
  | `work_len` | `size_t` | entries | Number of entries of `work`, not bytes. | Exact for inputs; at least the size for scratch |
  | `detail` | `rm_qinfo_error_detail *` | none | Caller-owned error detail. | May be null |

  Entry counts: `rho: d²; out: n²; work: kraus length; count: 1` size_t.
- **Result:** The number of operators `n`, and the `n` by `n` table in `out`. The function writes it to `out` (`rm_qinfo_complex *`); `count` (`size_t *`). It returns `RM_QINFO_OK` (0) on success. Summary: Output dimension `n`, the operator count.
- **Errors:**
  - `RM_QINFO_INVALID_INPUT` (1): an input is not valid, or `out` or `work` is too short. Correct the input that `detail->field` names. The code gives the argument position.
  - `RM_QINFO_NULL_POINTER` (3): a pointer other than `detail` is null. Give a valid pointer, even when a length is zero.
  - `RM_QINFO_INVALID_INPUT` (1) at an output position: an output buffer overlaps another buffer. Use separate storage.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    rm_qinfo_complex kraus[4] = {{1, 0}, {0, 0}, {0, 0}, {1, 0}};
    rm_qinfo_complex rho[4] = {{1, 0}, {0, 0}, {0, 0}, {0, 0}};
    rm_qinfo_complex out[4] = {{0, 0}};
    rm_qinfo_complex work[4] = {{0, 0}};
    size_t count = 0;
    int32_t rc = rm_qinfo_complementary_channel(2, kraus, 4, rho, 4, out, 4, work, 4, &count, NULL);
    printf("code %d, count %zu\n", (int)rc, count);
    for (size_t i = 0; i < 1; i++) printf("%g%+gi ", out[i].re, out[i].im);
    printf("\n");
    return 0;
}
```

```text
code 0, count 1
1+0i
```

- **Method:** It computes the trace of K_m times `rho` times the conjugate transpose of K_l for each pair of operators.

### `density_from_ket`

- **In plain words:** Turns the list of numbers of a pure state into its density matrix. You need it when other functions ask for a density matrix and you have a ket.

- **Call:** `int32_t rm_qinfo_density_from_ket(size_t d, const rm_qinfo_complex *ket, size_t ket_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_error_detail *detail);`
  Single precision: `int32_t rm_qinfo_density_from_ket_f32(size_t d, const rm_qinfo_complex_f32 *ket, size_t ket_len, rm_qinfo_complex_f32 *out, size_t out_len, rm_qinfo_error_detail *detail);`
  Both precisions have the same arguments and the same entry counts.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `size_t` | none | the dimension, from 1 to 64. | 1 to 64 |
  | `ket` | `const rm_qinfo_complex *` | none | exactly `d` finite complex numbers, without units. Make the length 1 first if you want trace 1. | d entries; `ket_len` gives the length; not null |
  | `ket_len` | `size_t` | entries | Number of entries of `ket`, not bytes. | Exact for inputs; at least the size for scratch |
  | `detail` | `rm_qinfo_error_detail *` | none | Caller-owned error detail. | May be null |

  Entry counts: `ket: d; out: d²`.
- **Result:** The density matrix, written into `out`, row-major. The function writes it to `out` (`rm_qinfo_complex *`). It returns `RM_QINFO_OK` (0) on success. Summary: Density matrix.
- **Errors:**
  - `RM_QINFO_INVALID_INPUT` (1): `d` is outside 1 to 64, `ket` does not have `d` entries or has an entry that is not finite, or `out` is too short. Correct the input that `detail->field` names. The code gives the argument position.
  - `RM_QINFO_NULL_POINTER` (3): a pointer other than `detail` is null. Give a valid pointer, even when a length is zero.
  - `RM_QINFO_INVALID_INPUT` (1) at an output position: an output buffer overlaps another buffer. Use separate storage.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    rm_qinfo_complex ket[2] = {{0.6, 0}, {0.8, 0}};
    rm_qinfo_complex out[4] = {{0, 0}};
    int32_t rc = rm_qinfo_density_from_ket(2, ket, 2, out, 4, NULL);
    printf("code %d\n", (int)rc);
    for (size_t i = 0; i < 4; i++) printf("%g%+gi ", out[i].re, out[i].im);
    printf("\n");
    return 0;
}
```

```text
code 0
0.36+0i 0.48+0i 0.48+0i 0.64+0i
```

- **Method:** It multiplies the ket by its own conjugate, entry by entry.

### `purity`

- **In plain words:** Tells you how pure a state is. 1 means that you know the state exactly. You need it as a quick check of how much noise a state has.

- **Call:** `int32_t rm_qinfo_purity(size_t d, const rm_qinfo_complex *rho, size_t rho_len, double *result, rm_qinfo_error_detail *detail);`
  Single precision: `int32_t rm_qinfo_purity_f32(size_t d, const rm_qinfo_complex_f32 *rho, size_t rho_len, float *result, rm_qinfo_error_detail *detail);`
  Both precisions have the same arguments and the same entry counts.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `size_t` | none | the dimension, from 1 to 64. | 1 to 64 |
  | `rho` | `const rm_qinfo_complex *` | none | the density matrix, `d*d` finite complex numbers, Hermitian, without units. | d² entries; `rho_len` gives the length; not null |
  | `rho_len` | `size_t` | entries | Number of entries of `rho`, not bytes. | Exact for inputs; at least the size for scratch |
  | `detail` | `rm_qinfo_error_detail *` | none | Caller-owned error detail. | May be null |

  Entry counts: `rho: d²; result: 1` real.
- **Result:** One real number. For a normal state it is from 1 divided by `d` up to 1. The function writes it to `result` (`double *`). It returns `RM_QINFO_OK` (0) on success. Summary: Purity.
- **Errors:**
  - `RM_QINFO_INVALID_INPUT` (1): `d` is outside 1 to 64, or `rho` has the wrong size, has an entry that is not finite, or is not Hermitian. Correct the input that `detail->field` names. The code gives the argument position.
  - `RM_QINFO_NULL_POINTER` (3): a pointer other than `detail` is null. Give a valid pointer, even when a length is zero.
  - `RM_QINFO_INVALID_INPUT` (1) at an output position: an output buffer overlaps another buffer. Use separate storage.
- **Example:**

```c
#include <stdio.h>
#include "ricemath_qinfo.h"

int main(void) {
    rm_qinfo_complex rho[4] = {{0.5, 0}, {0, 0}, {0, 0}, {0.5, 0}};
    double result = 0;
    int32_t rc = rm_qinfo_purity(2, rho, 4, &result, NULL);
    printf("code %d, result %g\n", (int)rc, result);
    return 0;
}
```

```text
code 0, result 0.5
```

- **Method:** It takes the trace of `rho` times `rho`.

## Errors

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

The C library has no formulas of its own. For the same inputs, each result has the same bits as the Rust result, in `f64` or in `f32`.

Each function was compared with a high-precision calculation (60 digits) made in a different way. The comparison also used a second numeric library, and tests of identities and round trips. The [validation report](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/validation-report.json) lists, for each function and each precision, the number of comparisons and the largest error that was measured. These measurements describe the test cases. They are not a global accuracy guarantee. The Bures distance between two nearly equal states has larger error bounds. Renyi orders very near 1, other than exactly 1, were not measured.

## Release notes

Newest first. These notes list only what a user of the C library can see. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-qinfo/blob/main/CHANGELOG.md).

### Unreleased

- C library: a static and a shared library with a header file. Each function is there for `f64` and for `f32`. Errors come back in a struct that you own.
- The library is in this repository and in no package registry. Build it from a checkout.

### Rust 0.1.1 and 0.1.0 (2026-12-08)

- The functions that the C library wraps first came in the Rust crate `ricemath-qinfo` on crates.io. The C library gives the same results, bit for bit.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-qinfo/issues).

## Technical notes

These notes are for people who build or maintain the library.

### Firmware build

For firmware, with the Rust target installed, build a no_std static library:

```sh
cargo rustc --release -p ricemath-qinfo-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

The archive is `target/thumbv7em-none-eabihf/release/libricemath_qinfo_capi.a`.
It supplies a panic handler, so firmware must link only one Rust static library.
The no_std panic handler does not return; it loops.

### The header

The header at `capi/include/ricemath_qinfo.h` is generated from the exports, and the gate checks that it is current:

```sh
python3 -I tools/gen_capi.py
```

### The older example program

The C99 program [capi/examples/example.c](https://github.com/ricemath/ricemath-qinfo/blob/main/capi/examples/example.c) reduces a Bell state, measures the Werner state `0.7 B + 0.075 I`, and prints channel and error information. The gate compiles it against both static and shared libraries and compares each output with the block below.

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

### Argument table

This table uses names without `rm_qinfo_` or `_f32`; both precisions have the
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
| distance | `jensen_shannon_divergence` | `d, rho, sigma, work, result` | `rho, sigma: d²; work: 2d²; result: 1` real | Jensen-Shannon divergence, bits |
| ppt | `realign` | `da, db, rho, out` | `rho, out: n²` | Realigned matrix |
| ppt | `ccnr_norm` | `da, db, rho, work, result` | `rho: n²; work: 3n²; result: 1` real | CCNR norm |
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

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-qinfo/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-qinfo/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Number types

The plain functions take `double`. The `_f32` functions take `float`, including the real and
imaginary parts of complex buffers, and return `float` results. For example,
`rm_qinfo_shannon_entropy_f32` with probabilities `{0.5f, 0.5f}` returns `1.0f` bit.
An input above the range of `float` becomes infinity in C; the library rejects it as a nonfinite input.

The `_ratio` functions take `rm_ratio { int64_t num; int64_t den; }` for each scalar real input.
A denominator of zero is an error. Nonintegral ratios are rounded once to `double`; integral ratios
must be representable without rounding. Their results use the plain function's output type because
these indexed functions have rounded results. For example, `rm_qinfo_qubit_channel_kraus_ratio`
with channel `RM_QINFO_CHANNEL_BIT_FLIP` and probability `{1, 4}` returns count `2` and Kraus matrices
`sqrt(3/4) I` and `0.5 X`. Supply storage for 16 complex entries, as for the plain function.

The `_i64` functions take `int64_t` for each scalar real input and use the same result type as `_ratio`.
C silently converts an `int64_t` to `double`, including values above 2^53; these forms check that
conversion. An `int32_t` fits in `_i64` without loss. For example,
`rm_qinfo_qubit_channel_kraus_i64` with bit flip and probability `1` returns count `2`, a zero matrix
and `X`. The integer 9007199254740993 is rejected, also when supplied as `{9007199254740993, 1}`.

The generated [C form table](c-number-forms.tsv) lists availability and the reason for each omission.
Ratio and integer forms are absent for `shannon_entropy`, `haar_state`, `haar_unitary` and
`density_from_gell_mann`: their real input lists need conversion workspace that the present C
binding cannot carry. Functions whose index says `-` have no ratio or integer form; complex matrix
inputs and fixed arrays keep their native float forms. `bloch_vector_batch`,
`concurrence_pure_batch` and `batch_kernel` have no C binding. The measured-number forms belong
to a separate binding task. The generator reads `docs/number-forms.tsv` and checks this table.

```c
#include "ricemath_qinfo.h"
#include <stdio.h>
int main(void) {
    rm_qinfo_complex out[16];
    size_t count = 0;
    float probabilities[2] = {0.5f, 0.5f}, entropy = 0.0f;
    rm_ratio quarter = {1, 4};
    if (rm_qinfo_shannon_entropy_f32(probabilities, 2, &entropy, NULL) != 0) return 1;
    if (rm_qinfo_qubit_channel_kraus_ratio(RM_QINFO_CHANNEL_BIT_FLIP, quarter,
                                          out, 16, &count, NULL) != 0) return 1;
    printf("float %.1f bit; ratio %zu operators; ", (double)entropy, count);
    if (rm_qinfo_qubit_channel_kraus_i64(RM_QINFO_CHANNEL_BIT_FLIP, INT64_C(1),
                                        out, 16, &count, NULL) != 0) return 1;
    printf("integer %zu operators\n", count);
    return 0;
}
```

```text
float 1.0 bit; ratio 2 operators; integer 2 operators
```
