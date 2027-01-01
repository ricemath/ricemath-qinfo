# pyrmathqinfo

**Languages:** [Rust](https://github.com/ricemath/ricemath-qinfo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-qinfo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-qinfo/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-qinfo/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-qinfo/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-qinfo/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-qinfo/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-qinfo/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-qinfo/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-qinfo/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-qinfo/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-qinfo/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-qinfo/blob/main/vb/README.md)

ricemath-qinfo is a library of ready-made calculations about quantum information. Quantum information is the science of storing and moving data in very small physical systems, such as a single atom or a particle of light. A person who builds or tests such a system needs numbers that say what state it is in, how much noise hurts it, and how strongly its parts are linked. This library gives those numbers. Students, researchers and engineers use it, and so do programmers who write tools for them. For example, you can give the library the description of two atoms and ask how strongly they are linked. The library gives you one number between 0 and 1. The library does not make random numbers and does not use a network. You give it plain lists of numbers, and it gives you plain numbers back.

`pyrmathqinfo` is the Python package of this library. It has no runtime dependency, and you need no knowledge of Rust to use it.

## Install

```sh
pip install pyrmathqinfo
```

- Version 0.1.2 is on PyPI (released on 2026-12-14).
- Python 3.11 or later is required.
- The wheel is one file for each platform: Linux (x86_64 and aarch64), macOS (x86_64 and arm64) and Windows (amd64).
- The wheel has no runtime dependency.
- In your program, use this import line:

```python
import pyrmathqinfo as q
```

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS, Windows (CPython 3.11 and later) | wheels | on PyPI |
| Any other platform with Rust (for example FreeBSD, riscv64, ppc64le) | source package | not on PyPI yet |
| Free-threaded Python 3.14t | free-threaded wheel | built by the release workflow, not on PyPI yet |

Read the [install guide](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/python-wheels.md) and the [notes for Python users](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/python-notes.md). The [Python guide](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/python.md) describes how the package works inside.

## Quick start

This program gets a result. It makes the state `|0>` of one qubit and prints its purity. Then it prints the purity and the entropy of a fully mixed state:

```python
import pyrmathqinfo as q

rho = q.density_from_ket(2, (1, 0))
print(q.purity(2, rho))
mixed = (0.5, 0, 0, 0.5)
print(q.purity(2, mixed))
print(q.von_neumann_entropy(2, mixed))
```

The program prints:

```text
1.0
0.5
1.0
```

This program shows an error. The size `d` is 0, so the call fails:

```python
import pyrmathqinfo as q

mixed = (0.5, 0, 0, 0.5)
try:
    q.purity(0, mixed)
except q.InvalidInputError as err:
    print(err.kind_name, err.field)
```

The program prints:

```text
invalid_input d
```

## Functions

A matrix is a flat row-major sequence of `d*d` complex numbers. Row-major means that the sequence holds the first row, then the second row, and so on. A density matrix is a square table of complex numbers that describes the state of a quantum system. The size `d` is called the dimension. It is from 1 to 64.

Each function has an `_f32` form with the same arguments. It rounds the inputs to f32 (a short decimal number) before the calculation. Use the plain name when you have no reason to use f32.

These are the functions:

- [`hermitian_eigenvalues`](#hermitian_eigenvalues), also `hermitian_eigenvalues_f32`
- [`hermitian_eigen`](#hermitian_eigen), also `hermitian_eigen_f32`
- [`psd_sqrt`](#psd_sqrt), also `psd_sqrt_f32`
- [`density_from_ket`](#density_from_ket), also `density_from_ket_f32`
- [`purity`](#purity), also `purity_f32`
- [`kron`](#kron), also `kron_f32`
- [`partial_trace`](#partial_trace), also `partial_trace_f32`
- [`partial_transpose`](#partial_transpose), also `partial_transpose_f32`
- [`negativity`](#negativity), also `negativity_f32`
- [`log_negativity`](#log_negativity), also `log_negativity_f32`
- [`concurrence`](#concurrence), also `concurrence_f32`
- [`entanglement_of_formation`](#entanglement_of_formation), also `entanglement_of_formation_f32`
- [`shannon_entropy`](#shannon_entropy), also `shannon_entropy_f32`
- [`von_neumann_entropy`](#von_neumann_entropy), also `von_neumann_entropy_f32`
- [`renyi_entropy`](#renyi_entropy), also `renyi_entropy_f32`
- [`relative_entropy`](#relative_entropy), also `relative_entropy_f32`
- [`fidelity`](#fidelity), also `fidelity_f32`
- [`trace_distance`](#trace_distance), also `trace_distance_f32`
- [`bures_distance`](#bures_distance), also `bures_distance_f32`
- [`bloch_vector`](#bloch_vector), also `bloch_vector_f32`
- [`density_from_bloch`](#density_from_bloch), also `density_from_bloch_f32`
- [`pauli_expectation`](#pauli_expectation), also `pauli_expectation_f32`
- [`qubit_channel_kraus`](#qubit_channel_kraus), also `qubit_channel_kraus_f32`
- [`apply_kraus`](#apply_kraus), also `apply_kraus_f32`
- [`depolarize`](#depolarize), also `depolarize_f32`
- [`choi_from_kraus`](#choi_from_kraus), also `choi_from_kraus_f32`
- [`superoperator_from_kraus`](#superoperator_from_kraus), also `superoperator_from_kraus_f32`
- [`ptm_from_kraus`](#ptm_from_kraus), also `ptm_from_kraus_f32`
- [`kraus_from_choi`](#kraus_from_choi), also `kraus_from_choi_f32`
- [`haar_state`](#haar_state), also `haar_state_f32`
- [`haar_unitary`](#haar_unitary), also `haar_unitary_f32`
- [`process_fidelity`](#process_fidelity), also `process_fidelity_f32`
- [`average_gate_fidelity`](#average_gate_fidelity), also `average_gate_fidelity_f32`
- [`ccnr_norm`](#ccnr_norm), also `ccnr_norm_f32`
- [`realign`](#realign), also `realign_f32`
- [`choi_from_superoperator`](#choi_from_superoperator), also `choi_from_superoperator_f32`
- [`superoperator_from_choi`](#superoperator_from_choi), also `superoperator_from_choi_f32`
- [`trace_preserving_defect`](#trace_preserving_defect), also `trace_preserving_defect_f32`
- [`unital_defect`](#unital_defect), also `unital_defect_f32`
- [`complementary_channel`](#complementary_channel), also `complementary_channel_f32`
- [`stinespring_from_kraus`](#stinespring_from_kraus), also `stinespring_from_kraus_f32`
- [`kraus_from_stinespring`](#kraus_from_stinespring), also `kraus_from_stinespring_f32`
- [`concurrence_pure`](#concurrence_pure), also `concurrence_pure_f32`
- [`i_concurrence`](#i_concurrence), also `i_concurrence_f32`
- [`conditional_entropy`](#conditional_entropy), also `conditional_entropy_f32`
- [`mutual_information`](#mutual_information), also `mutual_information_f32`
- [`density_from_gell_mann`](#density_from_gell_mann), also `density_from_gell_mann_f32`
- [`gell_mann_vector`](#gell_mann_vector), also `gell_mann_vector_f32`
- [`generalized_amplitude_damping_kraus`](#generalized_amplitude_damping_kraus), also `generalized_amplitude_damping_kraus_f32`
- [`pauli_channel_kraus`](#pauli_channel_kraus), also `pauli_channel_kraus_f32`
- [`hilbert_schmidt_distance`](#hilbert_schmidt_distance), also `hilbert_schmidt_distance_f32`
- [`jensen_shannon_divergence`](#jensen_shannon_divergence), also `jensen_shannon_divergence_f32`
- [`partial_trace_multi`](#partial_trace_multi), also `partial_trace_multi_f32`
- [`permute_subsystems`](#permute_subsystems), also `permute_subsystems_f32`

### `hermitian_eigenvalues`

- **In plain words:** Gives you the eigenvalues of a Hermitian table, from small to large. You need it when you want only the numbers and not the directions.

- **Call:** `hermitian_eigenvalues(d: int, a: Sequence[complex]) -> tuple[float, ...]`. The f32 form is `hermitian_eigenvalues_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | Size of one side of the table (the dimension). | 1 to 64 |
  | `a` | `Sequence[complex]` | none | The Hermitian matrix. | d*d entries, row-major, finite, Hermitian |

- **Result:** `tuple[float, ...]` with `d` eigenvalues, from small to large. They have the unit of the entries of `a`.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `d` is outside its range. Give `d` in the range of the table above.
  - `InvalidInputError` (also `ValueError`): a sequence has the wrong length. Give the number of entries that the table above shows.
  - `InvalidInputError` (also `ValueError`): an entry is NaN or infinity. Replace it with a finite number.
  - `InvalidInputError` (also `ValueError`): a matrix is not Hermitian. Give a matrix that equals its conjugate transpose.
  - `NoValueError` (also `ArithmeticError`): the Jacobi steps do not converge. Check the matrix for huge entries.

- **Example:**

```python
import pyrmathqinfo as q

print(q.hermitian_eigenvalues(2, (2, 0, 0, 1)))
```

The program prints:

```text
(1.0, 2.0)
```

- **Method:** It uses the Jacobi rotation method on the Hermitian table.

### `hermitian_eigen`

- **In plain words:** Gives you the eigenvalues and the eigenvectors of a Hermitian table. You need it when you also want the special directions.

- **Call:** `hermitian_eigen(d: int, a: Sequence[complex]) -> Eigen`. The f32 form is `hermitian_eigen_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | Size of one side of the table (the dimension). | 1 to 64 |
  | `a` | `Sequence[complex]` | none | The Hermitian matrix. | d*d entries, row-major, finite, Hermitian |

- **Result:** An `Eigen` object. `values` is a `tuple[float, ...]` of `d` eigenvalues from small to large. `vectors` is a `tuple[complex, ...]` of `d*d` entries, row-major. The eigenvectors are the columns.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `d` is outside its range. Give `d` in the range of the table above.
  - `InvalidInputError` (also `ValueError`): a sequence has the wrong length. Give the number of entries that the table above shows.
  - `InvalidInputError` (also `ValueError`): an entry is NaN or infinity. Replace it with a finite number.
  - `InvalidInputError` (also `ValueError`): a matrix is not Hermitian. Give a matrix that equals its conjugate transpose.
  - `NoValueError` (also `ArithmeticError`): the Jacobi steps do not converge. Check the matrix for huge entries.

The class `Eigen` is a frozen dataclass with two fields: `values` and `vectors`.

- **Example:**

```python
import pyrmathqinfo as q

result = q.hermitian_eigen(2, (2, 0, 0, 1))
print(result.values)
print(result.vectors)
```

The program prints:

```text
(1.0, 2.0)
(0j, (1+0j), (1+0j), 0j)
```

- **Method:** It uses the Jacobi rotation method and keeps the rotations as the eigenvectors.

### `psd_sqrt`

- **In plain words:** Gives you the square root of a table that has no negative eigenvalue. You need it for formulas that use the square root of a state.

- **Call:** `psd_sqrt(d: int, a: Sequence[complex]) -> tuple[complex, ...]`. The f32 form is `psd_sqrt_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | Size of one side of the table (the dimension). | 1 to 64 |
  | `a` | `Sequence[complex]` | none | The matrix. | d*d entries, row-major, finite, Hermitian, positive semidefinite |

- **Result:** `tuple[complex, ...]` with `d*d` entries, row-major. The matrix times itself gives `a`.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `d` is outside its range. Give `d` in the range of the table above.
  - `InvalidInputError` (also `ValueError`): a sequence has the wrong length. Give the number of entries that the table above shows.
  - `InvalidInputError` (also `ValueError`): an entry is NaN or infinity. Replace it with a finite number.
  - `InvalidInputError` (also `ValueError`): a matrix is not Hermitian. Give a matrix that equals its conjugate transpose.
  - `InvalidInputError` (also `ValueError`): a matrix has a clearly negative eigenvalue. Give a positive semidefinite matrix.
  - `NoValueError` (also `ArithmeticError`): the Jacobi steps do not converge. Check the matrix for huge entries.

- **Example:**

```python
import pyrmathqinfo as q

print(q.psd_sqrt(2, (4, 0, 0, 1)))
```

The program prints:

```text
((2+0j), 0j, 0j, (1+0j))
```

- **Method:** It finds the eigenvalues and eigenvectors, and rebuilds the table with the square roots of the eigenvalues.

### `density_from_ket`

- **In plain words:** Turns the list of numbers of a pure state into its density matrix. You need it when other functions ask for a density matrix and you have a ket.

- **Call:** `density_from_ket(d: int, ket: Sequence[complex]) -> tuple[complex, ...]`. The f32 form is `density_from_ket_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | Size of one side of the table (the dimension). | 1 to 64 |
  | `ket` | `Sequence[complex]` | none | The state vector. | exactly `d` finite entries; make its length 1 first if you want trace 1 |

- **Result:** `tuple[complex, ...]` with `d*d` entries, row-major: the outer product of the ket with itself.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `d` is outside its range. Give `d` in the range of the table above.
  - `InvalidInputError` (also `ValueError`): a sequence has the wrong length. Give the number of entries that the table above shows.
  - `InvalidInputError` (also `ValueError`): an entry is NaN or infinity. Replace it with a finite number.

- **Example:**

```python
import pyrmathqinfo as q

print(q.density_from_ket(2, (1, 0)))
```

The program prints:

```text
((1+0j), 0j, 0j, 0j)
```

- **Method:** It multiplies the ket by its own conjugate, entry by entry.

### `purity`

- **In plain words:** Tells you how pure a state is. 1 means that you know the state exactly. You need it as a quick check of how much noise a state has.

- **Call:** `purity(d: int, rho: Sequence[complex]) -> float`. The f32 form is `purity_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | Size of one side of the table (the dimension). | 1 to 64 |
  | `rho` | `Sequence[complex]` | none | The density matrix. | d*d entries, row-major, finite, Hermitian |

- **Result:** `float`, no unit. It is 1 for a pure state and `1/d` for the fully mixed state.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `d` is outside its range. Give `d` in the range of the table above.
  - `InvalidInputError` (also `ValueError`): a sequence has the wrong length. Give the number of entries that the table above shows.
  - `InvalidInputError` (also `ValueError`): an entry is NaN or infinity. Replace it with a finite number.
  - `InvalidInputError` (also `ValueError`): a matrix is not Hermitian. Give a matrix that equals its conjugate transpose.

- **Example:**

```python
import pyrmathqinfo as q

print(q.purity(2, (0.5, 0, 0, 0.5)))
```

The program prints:

```text
0.5
```

- **Method:** It takes the trace of `rho` times `rho`.

### `kron`

- **In plain words:** Joins two systems into one bigger system. You need it to describe two qubits when you know each qubit alone.

- **Call:** `kron(da: int, a: Sequence[complex], db: int, b: Sequence[complex]) -> tuple[complex, ...]`. The f32 form is `kron_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `da` | `int` | none | Size of matrix `a`. | at least 1; `da*db` at most 64 |
  | `a` | `Sequence[complex]` | none | The first matrix. | `da*da` entries, row-major, finite |
  | `db` | `int` | none | Size of matrix `b`. | at least 1; `da*db` at most 64 |
  | `b` | `Sequence[complex]` | none | The second matrix. | `db*db` entries, row-major, finite |

- **Result:** `tuple[complex, ...]` with `(da*db)*(da*db)` entries, row-major: the Kronecker product of `a` and `b`.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `da` or `db` is outside its range. Give sizes of at least 1 with `da*db` at most 64.
  - `InvalidInputError` (also `ValueError`): a sequence has the wrong length. Give the number of entries that the table above shows.
  - `InvalidInputError` (also `ValueError`): an entry is NaN or infinity. Replace it with a finite number.

- **Example:**

```python
import pyrmathqinfo as q

print(q.kron(1, (2,), 2, (1, 0, 0, 1)))
```

The program prints:

```text
((2+0j), 0j, 0j, (2+0j))
```

- **Method:** It multiplies each entry of `a` by the whole table `b`.

### `partial_trace`

- **In plain words:** Cuts one part away from a two-part system and keeps the other. You need it to ask what the state of one part is when you ignore the other.

- **Call:** `partial_trace(da: int, db: int, keep: Subsystem | int, rho: Sequence[complex]) -> tuple[complex, ...]`. The f32 form is `partial_trace_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `da` | `int` | none | Size of part A. | at least 1, and `da*db` at most 64 |
  | `db` | `int` | none | Size of part B. | at least 1, and `da*db` at most 64 |
  | `keep` | `Subsystem \| int` | none | The part to keep: `Subsystem.A` (0) or `Subsystem.B` (1). | 0 or 1 |
  | `rho` | `Sequence[complex]` | none | The joint matrix of both parts. | `(da*db)*(da*db)` entries, row-major, finite |

- **Result:** `tuple[complex, ...]` with the matrix of the kept part, row-major: `da*da` entries for A or `db*db` entries for B.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `da` or `db` is outside its range, or `keep` is not 0 or 1. Give valid sizes and `Subsystem.A` or `Subsystem.B`.
  - `InvalidInputError` (also `ValueError`): a sequence has the wrong length. Give the number of entries that the table above shows.
  - `InvalidInputError` (also `ValueError`): an entry is NaN or infinity. Replace it with a finite number.

The class `Subsystem` is an `IntEnum` with the members `A` (0) and `B` (1).

- **Example:**

```python
import pyrmathqinfo as q

bell = (0.5, 0, 0, 0.5, 0, 0, 0, 0, 0, 0, 0, 0, 0.5, 0, 0, 0.5)
print(q.partial_trace(2, 2, q.Subsystem.A, bell))
```

The program prints:

```text
((0.5+0j), 0j, 0j, (0.5+0j))
```

- **Method:** It sums the entries that have the same position in the part that you drop.

### `partial_transpose`

- **In plain words:** Flips one part of a two-part state and keeps the other. You need it as the first step of a test for entanglement.

- **Call:** `partial_transpose(da: int, db: int, which: Subsystem | int, rho: Sequence[complex]) -> tuple[complex, ...]`. The f32 form is `partial_transpose_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `da` | `int` | none | Size of part A. | at least 1, and `da*db` at most 64 |
  | `db` | `int` | none | Size of part B. | at least 1, and `da*db` at most 64 |
  | `which` | `Subsystem \| int` | none | The part to flip: `Subsystem.A` (0) or `Subsystem.B` (1). | 0 or 1 |
  | `rho` | `Sequence[complex]` | none | The joint matrix of both parts. | `(da*db)*(da*db)` entries, row-major, finite |

- **Result:** `tuple[complex, ...]` with `(da*db)*(da*db)` entries, row-major.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `da` or `db` is outside its range, or `which` is not 0 or 1. Give valid sizes and `Subsystem.A` or `Subsystem.B`.
  - `InvalidInputError` (also `ValueError`): a sequence has the wrong length. Give the number of entries that the table above shows.
  - `InvalidInputError` (also `ValueError`): an entry is NaN or infinity. Replace it with a finite number.

- **Example:**

```python
import pyrmathqinfo as q

mixed = (0.25,) + (0,) * 4 + (0.25,) + (0,) * 4 + (0.25,) + (0,) * 4 + (0.25,)
print(q.partial_transpose(2, 2, q.Subsystem.B, mixed)[:4])
```

The program prints:

```text
((0.25+0j), 0j, 0j, 0j)
```

- **Method:** It swaps the row and column positions inside the chosen part.

### `negativity`

- **In plain words:** Tells you how entangled two parts are, for parts of any size. You need it when the concurrence does not apply, for example for two parts that are larger than a qubit.

- **Call:** `negativity(da: int, db: int, rho: Sequence[complex]) -> float`. The f32 form is `negativity_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `da` | `int` | none | Size of part A. | at least 1, and `da*db` at most 64 |
  | `db` | `int` | none | Size of part B. | at least 1, and `da*db` at most 64 |
  | `rho` | `Sequence[complex]` | none | The joint density matrix of both parts. | `(da*db)*(da*db)` entries, row-major, finite, Hermitian |

- **Result:** `float`, no unit. It is 0 when the state has no entanglement that this test finds.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `da` or `db` is outside its range. Give sizes of at least 1 with `da*db` at most 64.
  - `InvalidInputError` (also `ValueError`): a sequence has the wrong length. Give the number of entries that the table above shows.
  - `InvalidInputError` (also `ValueError`): an entry is NaN or infinity. Replace it with a finite number.
  - `InvalidInputError` (also `ValueError`): a matrix is not Hermitian. Give a matrix that equals its conjugate transpose.
  - `NoValueError` (also `ArithmeticError`): the Jacobi steps do not converge. Check the matrix for huge entries.

- **Example:**

```python
import pyrmathqinfo as q

bell = (0.5, 0, 0, 0.5, 0, 0, 0, 0, 0, 0, 0, 0, 0.5, 0, 0, 0.5)
print(q.negativity(2, 2, bell))
```

The program prints:

```text
0.5
```

- **Method:** It sums the sizes of the negative eigenvalues of the partial transpose.

### `log_negativity`

- **In plain words:** Tells you the entanglement of two parts as a number of bits. You need it when you want a measure that adds up for independent pairs.

- **Call:** `log_negativity(da: int, db: int, rho: Sequence[complex]) -> float`. The f32 form is `log_negativity_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `da` | `int` | none | Size of part A. | at least 1, and `da*db` at most 64 |
  | `db` | `int` | none | Size of part B. | at least 1, and `da*db` at most 64 |
  | `rho` | `Sequence[complex]` | none | The joint density matrix of both parts. | `(da*db)*(da*db)` entries, row-major, finite, Hermitian |

- **Result:** `float` in bits.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `da` or `db` is outside its range. Give sizes of at least 1 with `da*db` at most 64.
  - `InvalidInputError` (also `ValueError`): a sequence has the wrong length. Give the number of entries that the table above shows.
  - `InvalidInputError` (also `ValueError`): an entry is NaN or infinity. Replace it with a finite number.
  - `InvalidInputError` (also `ValueError`): a matrix is not Hermitian. Give a matrix that equals its conjugate transpose.
  - `NoValueError` (also `ArithmeticError`): the trace norm is 0. Give a state with trace 1.

- **Example:**

```python
import pyrmathqinfo as q

bell = (0.5, 0, 0, 0.5, 0, 0, 0, 0, 0, 0, 0, 0, 0.5, 0, 0, 0.5)
print(q.log_negativity(2, 2, bell))
```

The program prints:

```text
1.0
```

- **Method:** It takes the base-2 logarithm of the sum of the sizes of the eigenvalues of the partial transpose.

### `concurrence`

- **In plain words:** Tells you how strongly two qubits are linked. You need it to check whether two qubits are entangled.

- **Call:** `concurrence(rho: Sequence[complex]) -> float`. The f32 form is `concurrence_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `rho` | `Sequence[complex]` | none | The density matrix of two qubits. | 16 entries, row-major, finite, Hermitian |

- **Result:** `float` from 0 to 1, no unit.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): a sequence has the wrong length. Give the number of entries that the table above shows.
  - `InvalidInputError` (also `ValueError`): an entry is NaN or infinity. Replace it with a finite number.
  - `InvalidInputError` (also `ValueError`): a matrix is not Hermitian. Give a matrix that equals its conjugate transpose.
  - `InvalidInputError` (also `ValueError`): a matrix has a clearly negative eigenvalue. Give a positive semidefinite matrix.
  - `NoValueError` (also `ArithmeticError`): the eigenvalue steps do not converge. Check the matrix for huge entries.

- **Example:**

```python
import pyrmathqinfo as q

bell = (0.5, 0, 0, 0.5, 0, 0, 0, 0, 0, 0, 0, 0, 0.5, 0, 0, 0.5)
print(q.concurrence(bell))
```

The program prints:

```text
0.9999999999999998
```

- **Method:** It uses the formula of Wootters, which takes the four square roots of the eigenvalues of a product with the flipped state.

### `entanglement_of_formation`

- **In plain words:** Tells you how many bits of entanglement two qubits hold. You need it when you want the link measured in bits.

- **Call:** `entanglement_of_formation(rho: Sequence[complex]) -> float`. The f32 form is `entanglement_of_formation_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `rho` | `Sequence[complex]` | none | The density matrix of two qubits. | 16 entries, row-major, finite, Hermitian |

- **Result:** `float` in bits, from 0 to 1.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): a sequence has the wrong length. Give the number of entries that the table above shows.
  - `InvalidInputError` (also `ValueError`): an entry is NaN or infinity. Replace it with a finite number.
  - `InvalidInputError` (also `ValueError`): a matrix is not Hermitian. Give a matrix that equals its conjugate transpose.
  - `InvalidInputError` (also `ValueError`): a matrix has a clearly negative eigenvalue. Give a positive semidefinite matrix.
  - `NoValueError` (also `ArithmeticError`): the eigenvalue steps do not converge. Check the matrix for huge entries.

- **Example:**

```python
import pyrmathqinfo as q

bell = (0.5, 0, 0, 0.5, 0, 0, 0, 0, 0, 0, 0, 0, 0.5, 0, 0, 0.5)
print(q.entanglement_of_formation(bell))
```

The program prints:

```text
0.9999999999999997
```

- **Method:** It computes the concurrence and puts it into the binary entropy formula of Wootters.

### `shannon_entropy`

- **In plain words:** Tells you how uncertain a set of chances is. You need it for ordinary chances, for example the results of a measurement.

- **Call:** `shannon_entropy(p: Sequence[float]) -> float`. The f32 form is `shannon_entropy_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p` | `Sequence[float]` | none | The chances. | not empty, finite, not negative; they should add up to 1 (not checked) |

- **Result:** `float` in bits.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `p` is empty, has a NaN or an infinity, or has a negative entry. Give a non-empty list of finite chances that are not negative.

- **Example:**

```python
import pyrmathqinfo as q

print(q.shannon_entropy((0.5, 0.5)))
```

The program prints:

```text
1.0
```

- **Method:** It sums minus each chance times the base-2 logarithm of the chance, and skips the zeros.

### `von_neumann_entropy`

- **In plain words:** Tells you how mixed a quantum state is. 0 means that you know the state exactly. You need it to measure how much information a state lacks.

- **Call:** `von_neumann_entropy(d: int, rho: Sequence[complex]) -> float`. The f32 form is `von_neumann_entropy_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | Size of one side of the table (the dimension). | 1 to 64 |
  | `rho` | `Sequence[complex]` | none | The density matrix. | d*d entries, row-major, finite, Hermitian |

- **Result:** `float` in bits.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `d` is outside its range. Give `d` in the range of the table above.
  - `InvalidInputError` (also `ValueError`): a sequence has the wrong length. Give the number of entries that the table above shows.
  - `InvalidInputError` (also `ValueError`): an entry is NaN or infinity. Replace it with a finite number.
  - `InvalidInputError` (also `ValueError`): a matrix is not Hermitian. Give a matrix that equals its conjugate transpose.
  - `InvalidInputError` (also `ValueError`): a matrix has a clearly negative eigenvalue. Give a positive semidefinite matrix.
  - `NoValueError` (also `ArithmeticError`): the Jacobi steps do not converge. Check the matrix for huge entries.

- **Example:**

```python
import pyrmathqinfo as q

print(q.von_neumann_entropy(2, (0.5, 0, 0, 0.5)))
```

The program prints:

```text
1.0
```

- **Method:** It finds the eigenvalues and takes their Shannon entropy.

### `renyi_entropy`

- **In plain words:** Tells you how mixed a state is, with a setting that you choose. A high setting looks at the biggest eigenvalues. A low setting looks at all of them. You need it when one number is not enough.

- **Call:** `renyi_entropy(d: int, alpha: float, rho: Sequence[complex]) -> float`. The f32 form is `renyi_entropy_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | Size of one side of the table (the dimension). | 1 to 64 |
  | `alpha` | `float` | none | The order of the entropy. | finite and more than 0 |
  | `rho` | `Sequence[complex]` | none | The density matrix. | d*d entries, row-major, finite, Hermitian |

- **Result:** `float` in bits.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `d` is outside its range. Give `d` in the range of the table above.
  - `InvalidInputError` (also `ValueError`): `alpha` is NaN, infinity, 0 or negative. Give a finite `alpha` more than 0.
  - `InvalidInputError` (also `ValueError`): a sequence has the wrong length. Give the number of entries that the table above shows.
  - `InvalidInputError` (also `ValueError`): an entry is NaN or infinity. Replace it with a finite number.
  - `InvalidInputError` (also `ValueError`): a matrix is not Hermitian. Give a matrix that equals its conjugate transpose.
  - `InvalidInputError` (also `ValueError`): a matrix has a clearly negative eigenvalue. Give a positive semidefinite matrix.

- **Example:**

```python
import pyrmathqinfo as q

print(q.renyi_entropy(2, 2.0, (0.5, 0, 0, 0.5)))
```

The program prints:

```text
1.0
```

- **Method:** It takes the base-2 logarithm of the sum of the eigenvalues to the power `alpha`, and divides by 1 - `alpha`.

### `relative_entropy`

- **In plain words:** Tells you how bad it is to take one state for another. You need it to compare a real state with a model of it. The order of the two states matters.

- **Call:** `relative_entropy(d: int, rho: Sequence[complex], sigma: Sequence[complex]) -> float`. The f32 form is `relative_entropy_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | Size of one side of the table (the dimension). | 1 to 64 |
  | `rho` | `Sequence[complex]` | none | The density matrix. | d*d entries, row-major, finite, Hermitian |
  | `sigma` | `Sequence[complex]` | none | The second density matrix. | d*d entries, row-major, finite, Hermitian |

- **Result:** `float` in bits.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `d` is outside its range. Give `d` in the range of the table above.
  - `InvalidInputError` (also `ValueError`): a sequence has the wrong length. Give the number of entries that the table above shows.
  - `InvalidInputError` (also `ValueError`): an entry is NaN or infinity. Replace it with a finite number.
  - `InvalidInputError` (also `ValueError`): a matrix is not Hermitian. Give a matrix that equals its conjugate transpose.
  - `InvalidInputError` (also `ValueError`): a matrix has a clearly negative eigenvalue. Give a positive semidefinite matrix.
  - `NoValueError` (also `ArithmeticError`): `rho` lies outside the support of `sigma`. Give a `sigma` that is not zero where `rho` is not zero.

- **Example:**

```python
import pyrmathqinfo as q

print(q.relative_entropy(2, (0.5, 0, 0, 0.5), (0.25, 0, 0, 0.75)))
```

The program prints:

```text
0.2075187496394219
```

- **Method:** It finds the eigenvalues and eigenvectors of both tables and sums `rho` times the difference of the logarithms.

### `fidelity`

- **In plain words:** Tells you how much two states look alike. You need it to compare the state that you made with the state that you wanted.

- **Call:** `fidelity(d: int, rho: Sequence[complex], sigma: Sequence[complex]) -> float`. The f32 form is `fidelity_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | Size of one side of the table (the dimension). | 1 to 64 |
  | `rho` | `Sequence[complex]` | none | The first density matrix. | d*d entries, row-major, finite, Hermitian, positive semidefinite |
  | `sigma` | `Sequence[complex]` | none | The second density matrix. | d*d entries, row-major, finite, Hermitian, positive semidefinite |

- **Result:** `float` from 0 to 1, no unit. 1 means the states are equal.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `d` is outside its range. Give `d` in the range of the table above.
  - `InvalidInputError` (also `ValueError`): a sequence has the wrong length. Give the number of entries that the table above shows.
  - `InvalidInputError` (also `ValueError`): an entry is NaN or infinity. Replace it with a finite number.
  - `InvalidInputError` (also `ValueError`): a matrix is not Hermitian. Give a matrix that equals its conjugate transpose.
  - `InvalidInputError` (also `ValueError`): a matrix has a clearly negative eigenvalue. Give a positive semidefinite matrix.
  - `NoValueError` (also `ArithmeticError`): the eigenvalue steps do not converge. Check the matrix for huge entries.

- **Example:**

```python
import pyrmathqinfo as q

print(q.fidelity(2, (1, 0, 0, 0), (0.5, 0, 0, 0.5)))
```

The program prints:

```text
0.5000000000000001
```

- **Method:** It uses the formula of Uhlmann: the square of the trace of the square root of the product that has the square root of `rho` on both sides of `sigma`.

### `trace_distance`

- **In plain words:** Tells you how well an observer can tell two states apart. You need it when you want the best chance to see a difference.

- **Call:** `trace_distance(d: int, rho: Sequence[complex], sigma: Sequence[complex]) -> float`. The f32 form is `trace_distance_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | Size of one side of the table (the dimension). | 1 to 64 |
  | `rho` | `Sequence[complex]` | none | The first matrix. | d*d entries, row-major, finite, Hermitian |
  | `sigma` | `Sequence[complex]` | none | The second matrix. | d*d entries, row-major, finite, Hermitian |

- **Result:** `float` from 0 to 1 for density matrices, no unit.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `d` is outside its range. Give `d` in the range of the table above.
  - `InvalidInputError` (also `ValueError`): a sequence has the wrong length. Give the number of entries that the table above shows.
  - `InvalidInputError` (also `ValueError`): an entry is NaN or infinity. Replace it with a finite number.
  - `InvalidInputError` (also `ValueError`): a matrix is not Hermitian. Give a matrix that equals its conjugate transpose.
  - `NoValueError` (also `ArithmeticError`): the eigenvalue steps do not converge. Check the matrix for huge entries.

- **Example:**

```python
import pyrmathqinfo as q

print(q.trace_distance(2, (1, 0, 0, 0), (0.5, 0, 0, 0.5)))
```

The program prints:

```text
0.5
```

- **Method:** It takes half of the sum of the sizes of the eigenvalues of the difference.

### `bures_distance`

- **In plain words:** Tells you how far apart two states are, as a true distance that comes from the fidelity. You need it when you want a distance that follows how much states look alike.

- **Call:** `bures_distance(d: int, rho: Sequence[complex], sigma: Sequence[complex]) -> float`. The f32 form is `bures_distance_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | Size of one side of the table (the dimension). | 1 to 64 |
  | `rho` | `Sequence[complex]` | none | The first density matrix. | d*d entries, row-major, finite, Hermitian, positive semidefinite |
  | `sigma` | `Sequence[complex]` | none | The second density matrix. | d*d entries, row-major, finite, Hermitian, positive semidefinite |

- **Result:** `float`, no unit. 0 means the states are equal.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `d` is outside its range. Give `d` in the range of the table above.
  - `InvalidInputError` (also `ValueError`): a sequence has the wrong length. Give the number of entries that the table above shows.
  - `InvalidInputError` (also `ValueError`): an entry is NaN or infinity. Replace it with a finite number.
  - `InvalidInputError` (also `ValueError`): a matrix is not Hermitian. Give a matrix that equals its conjugate transpose.
  - `InvalidInputError` (also `ValueError`): a matrix has a clearly negative eigenvalue. Give a positive semidefinite matrix.
  - `NoValueError` (also `ArithmeticError`): the eigenvalue steps do not converge. Check the matrix for huge entries.

- **Example:**

```python
import pyrmathqinfo as q

print(q.bures_distance(2, (1, 0, 0, 0), (0.5, 0, 0, 0.5)))
```

The program prints:

```text
0.7653668647301795
```

- **Method:** It computes the square root of (trace of `rho` + trace of `sigma` - 2 times the square root of the fidelity).

### `bloch_vector`

- **In plain words:** Tells you where the state of one qubit sits in the Bloch ball. You need it when you want to see a qubit state as three simple numbers.

- **Call:** `bloch_vector(rho: Sequence[complex]) -> tuple[float, ...]`. The f32 form is `bloch_vector_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `rho` | `Sequence[complex]` | none | The density matrix of one qubit. | 4 entries, row-major, finite, Hermitian |

- **Result:** `tuple[float, ...]` with 3 numbers (x, y, z), no unit. Each is from -1 to 1 for a normal state.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): a sequence has the wrong length. Give the number of entries that the table above shows.
  - `InvalidInputError` (also `ValueError`): an entry is NaN or infinity. Replace it with a finite number.
  - `InvalidInputError` (also `ValueError`): a matrix is not Hermitian. Give a matrix that equals its conjugate transpose.

- **Example:**

```python
import pyrmathqinfo as q

print(q.bloch_vector((0.5, 0.5, 0.5, 0.5)))
```

The program prints:

```text
(1.0, 0.0, 0.0)
```

- **Method:** It reads the Pauli X, Y and Z values straight from the entries of the table.

### `density_from_bloch`

- **In plain words:** Builds the density matrix of one qubit from its three Bloch numbers. You need it when you start from a point in the Bloch ball.

- **Call:** `density_from_bloch(r: Sequence[float]) -> tuple[complex, ...]`. The f32 form is `density_from_bloch_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r` | `Sequence[float]` | none | The Bloch numbers (x, y, z). | exactly 3 finite entries; a length of at most 1 is normal but not checked |

- **Result:** `tuple[complex, ...]` with 4 entries, row-major: the density matrix of one qubit.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): a sequence has the wrong length. Give the number of entries that the table above shows.
  - `InvalidInputError` (also `ValueError`): an entry is NaN or infinity. Replace it with a finite number.

- **Example:**

```python
import pyrmathqinfo as q

print(q.density_from_bloch((0, 0, 1)))
```

The program prints:

```text
((1+0j), -0j, 0j, 0j)
```

- **Method:** It adds the identity and x, y and z times the Pauli matrices, and halves the sum.

### `pauli_expectation`

- **In plain words:** Tells you the average result of a Pauli measurement on a state. You need it when you measure X, Y or Z on each qubit and want the mean value.

- **Call:** `pauli_expectation(paulis: str, rho: Sequence[complex]) -> float`. The f32 form is `pauli_expectation_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `paulis` | `str` | none | One Pauli letter for each qubit. The first letter acts on the first qubit. | 1 to 6 letters from `I`, `X`, `Y`, `Z` |
  | `rho` | `Sequence[complex]` | none | The density matrix. | `2**n * 2**n` entries, with `n` the number of letters, row-major, finite, Hermitian |

- **Result:** `float`, no unit, from -1 to 1 for a normal state.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `paulis` is empty, longer than 6 or holds a wrong letter. Use 1 to 6 letters from `IXYZ`.
  - `InvalidInputError` (also `ValueError`): a sequence has the wrong length. Give the number of entries that the table above shows.
  - `InvalidInputError` (also `ValueError`): an entry is NaN or infinity. Replace it with a finite number.
  - `InvalidInputError` (also `ValueError`): a matrix is not Hermitian. Give a matrix that equals its conjugate transpose.

- **Example:**

```python
import pyrmathqinfo as q

print(q.pauli_expectation("Z", (1, 0, 0, 0)))
```

The program prints:

```text
1.0
```

- **Method:** It sums the matching entries of `rho` with their signs, and it never builds the big Pauli table.

### `qubit_channel_kraus`

- **In plain words:** Gives you the Kraus operators of a common kind of noise on one qubit. You need them when you want to apply that noise to a state.

- **Call:** `qubit_channel_kraus(channel: QubitChannel | int, p: float) -> tuple[tuple[complex, ...], ...]`. The f32 form is `qubit_channel_kraus_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `channel` | `QubitChannel \| int` | none | The kind of noise: `BIT_FLIP` (0), `PHASE_FLIP` (1), `BIT_PHASE_FLIP` (2), `DEPOLARIZING` (3), `AMPLITUDE_DAMPING` (4) or `PHASE_DAMPING` (5). | 0 to 5 |
  | `p` | `float` | none | The strength of the noise. | finite, from 0 to 1 |

- **Result:** A tuple of Kraus operators. Each operator is a `tuple[complex, ...]` of 4 entries, row-major.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `channel` is not 0 to 5, or `p` is NaN, infinity or outside 0 to 1. Give a `QubitChannel` member and `p` from 0 to 1.

The class `QubitChannel` is an `IntEnum` with the six members that the `channel` row names.

- **Example:**

```python
import pyrmathqinfo as q

print(q.qubit_channel_kraus(q.QubitChannel.BIT_FLIP, 0.25))
```

The program prints:

```text
(((0.8660254037844386+0j), 0j, 0j, (0.8660254037844386+0j)), (0j, (0.5+0j), (0.5+0j), 0j))
```

- **Method:** It writes the standard operators of the chosen noise, scaled by the square roots of `p` and 1 - `p`.

### `apply_kraus`

- **In plain words:** Applies a channel to a state and gives you the new state. You need it to see what a noise does to a state.

- **Call:** `apply_kraus(d: int, kraus: Sequence[complex], rho: Sequence[complex]) -> tuple[complex, ...]`. The f32 form is `apply_kraus_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | Size of one side of the table (the dimension). | 1 to 64 |
  | `kraus` | `Sequence[complex]` | none | The Kraus operators, one after the other. | a whole number of `d*d` blocks, row-major, finite |
  | `rho` | `Sequence[complex]` | none | The state. | d*d entries, row-major, finite |

- **Result:** `tuple[complex, ...]` with `d*d` entries, row-major: the state after the channel.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `d` is outside its range. Give `d` in the range of the table above.
  - `InvalidInputError` (also `ValueError`): `kraus` is empty or not a whole number of blocks. Give at least one block of `d*d` entries.
  - `InvalidInputError` (also `ValueError`): a sequence has the wrong length. Give the number of entries that the table above shows.
  - `InvalidInputError` (also `ValueError`): an entry is NaN or infinity. Replace it with a finite number.

- **Example:**

```python
import pyrmathqinfo as q

flip = (0, 1, 1, 0)
print(q.apply_kraus(2, flip, (1, 0, 0, 0)))
```

The program prints:

```text
(0j, 0j, 0j, (1+0j))
```

- **Method:** It sums K times `rho` times the conjugate transpose of K, for each operator K.

### `depolarize`

- **In plain words:** Mixes a state with pure noise. You need it to model white noise on a system of any size.

- **Call:** `depolarize(d: int, p: float, rho: Sequence[complex]) -> tuple[complex, ...]`. The f32 form is `depolarize_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | Size of one side of the table (the dimension). | 1 to 64 |
  | `p` | `float` | none | The share of noise. 0 keeps the state. 1 gives the fully mixed state. | finite, from 0 to 1 |
  | `rho` | `Sequence[complex]` | none | The state. | d*d entries, row-major, finite |

- **Result:** `tuple[complex, ...]` with `d*d` entries, row-major.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `d` is outside its range. Give `d` in the range of the table above.
  - `InvalidInputError` (also `ValueError`): `p` is NaN, infinity or outside 0 to 1. Give `p` from 0 to 1.
  - `InvalidInputError` (also `ValueError`): a sequence has the wrong length. Give the number of entries that the table above shows.
  - `InvalidInputError` (also `ValueError`): an entry is NaN or infinity. Replace it with a finite number.

- **Example:**

```python
import pyrmathqinfo as q

print(q.depolarize(2, 0.5, (1, 0, 0, 0)))
```

The program prints:

```text
((0.75+0j), 0j, 0j, (0.25+0j))
```

- **Method:** It computes (1 - `p`) times `rho` plus `p` times the trace of `rho` times the identity divided by `d`.

### `choi_from_kraus`

- **In plain words:** Turns the Kraus operators of a channel into one big table, the Choi matrix. You need it to study a channel as one table.

- **Call:** `choi_from_kraus(d: int, kraus: Sequence[complex]) -> tuple[complex, ...]`. The f32 form is `choi_from_kraus_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | Size of one side of the table (the dimension). | 1 to 8 |
  | `kraus` | `Sequence[complex]` | none | The Kraus operators, one after the other. | a whole number of `d*d` blocks, row-major, finite |

- **Result:** `tuple[complex, ...]` with `d**4` entries, row-major: the Choi matrix.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `d` is outside 1 to 8. Give `d` from 1 to 8.
  - `InvalidInputError` (also `ValueError`): `kraus` is empty or not a whole number of blocks. Give at least one block of `d*d` entries.
  - `InvalidInputError` (also `ValueError`): a sequence has the wrong length. Give the number of entries that the table above shows.
  - `InvalidInputError` (also `ValueError`): an entry is NaN or infinity. Replace it with a finite number.

- **Example:**

```python
import pyrmathqinfo as q

print(q.choi_from_kraus(2, (1, 0, 0, 1)))
```

The program prints:

```text
((1+0j), 0j, 0j, (1+0j), 0j, 0j, 0j, 0j, 0j, 0j, 0j, 0j, (1+0j), 0j, 0j, (1+0j))
```

- **Method:** It sums, for each operator, the outer product of the operator with its conjugate.

### `superoperator_from_kraus`

- **In plain words:** Turns the Kraus operators of a channel into a table that you can multiply by a state. You need it when you want to apply a channel as one multiplication.

- **Call:** `superoperator_from_kraus(d: int, kraus: Sequence[complex]) -> tuple[complex, ...]`. The f32 form is `superoperator_from_kraus_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | Size of one side of the table (the dimension). | 1 to 8 |
  | `kraus` | `Sequence[complex]` | none | The Kraus operators, one after the other. | a whole number of `d*d` blocks, row-major, finite |

- **Result:** `tuple[complex, ...]` with `d**4` entries, row-major: the superoperator.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `d` is outside 1 to 8. Give `d` from 1 to 8.
  - `InvalidInputError` (also `ValueError`): `kraus` is empty or not a whole number of blocks. Give at least one block of `d*d` entries.
  - `InvalidInputError` (also `ValueError`): a sequence has the wrong length. Give the number of entries that the table above shows.
  - `InvalidInputError` (also `ValueError`): an entry is NaN or infinity. Replace it with a finite number.

- **Example:**

```python
import pyrmathqinfo as q

print(q.superoperator_from_kraus(2, (0, 1, 1, 0)))
```

The program prints:

```text
(0j, 0j, 0j, (1+0j), 0j, 0j, (1+0j), 0j, 0j, (1+0j), 0j, 0j, (1+0j), 0j, 0j, 0j)
```

- **Method:** It sums, for each operator, the product of the conjugate of the operator and the operator.

### `ptm_from_kraus`

- **In plain words:** Turns the Kraus operators of a channel on qubits into a table of real numbers, the Pauli transfer matrix. You need it to see what a channel does to X, Y and Z.

- **Call:** `ptm_from_kraus(n_qubits: int, kraus: Sequence[complex]) -> tuple[float, ...]`. The f32 form is `ptm_from_kraus_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n_qubits` | `int` | none | The number of qubits. | 1 to 3 |
  | `kraus` | `Sequence[complex]` | none | The Kraus operators, one after the other. | a whole number of blocks of `2**n * 2**n` entries, finite |

- **Result:** `tuple[float, ...]` with `d**4` entries, row-major, with `d = 2**n_qubits`: the Pauli transfer matrix.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `n_qubits` is outside 1 to 3. Give `n_qubits` from 1 to 3.
  - `InvalidInputError` (also `ValueError`): `kraus` is empty or not a whole number of blocks. Give at least one block of `d*d` entries.
  - `InvalidInputError` (also `ValueError`): a sequence has the wrong length. Give the number of entries that the table above shows.
  - `InvalidInputError` (also `ValueError`): an entry is NaN or infinity. Replace it with a finite number.

- **Example:**

```python
import pyrmathqinfo as q

print(q.ptm_from_kraus(1, (0, 1, 1, 0)))
```

The program prints:

```text
(1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0, 0.0, -1.0)
```

- **Method:** It applies the channel to each Pauli string and reads off the part of each Pauli string in the result.

### `kraus_from_choi`

- **In plain words:** Turns the Choi matrix of a channel back into Kraus operators. You need it when you have the big table and want operators.

- **Call:** `kraus_from_choi(d: int, choi: Sequence[complex]) -> tuple[tuple[complex, ...], ...]`. The f32 form is `kraus_from_choi_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | Size of one side of the table (the dimension). | 1 to 8 |
  | `choi` | `Sequence[complex]` | none | The Choi matrix. | `d**4` entries, row-major, finite, Hermitian, positive semidefinite |

- **Result:** A tuple of Kraus operators. Each operator is a `tuple[complex, ...]` of `d*d` entries, row-major.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `d` is outside 1 to 8. Give `d` from 1 to 8.
  - `InvalidInputError` (also `ValueError`): a sequence has the wrong length. Give the number of entries that the table above shows.
  - `InvalidInputError` (also `ValueError`): an entry is NaN or infinity. Replace it with a finite number.
  - `InvalidInputError` (also `ValueError`): a matrix is not Hermitian. Give a matrix that equals its conjugate transpose.
  - `InvalidInputError` (also `ValueError`): a matrix has a clearly negative eigenvalue. Give a positive semidefinite matrix.
  - `NoValueError` (also `ArithmeticError`): the eigenvalue steps do not converge. Check the matrix for huge entries.

- **Example:**

```python
import pyrmathqinfo as q

choi = q.choi_from_kraus(2, (1, 0, 0, 1))
print(len(q.kraus_from_choi(2, choi)))
```

The program prints:

```text
1
```

- **Method:** It finds the eigenvalues and eigenvectors of the Choi matrix and scales each eigenvector by the root of its eigenvalue.

### `haar_state`

- **In plain words:** Turns random numbers into a random pure state of a system. You need it to test a method on states that are chosen in the fairest way. The library makes no random numbers, so you give them.

- **Call:** `haar_state(d: int, normals: Sequence[float]) -> tuple[complex, ...]`. The f32 form is `haar_state_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | Size of one side of the table (the dimension). | 1 to 64 |
  | `normals` | `Sequence[float]` | none | Random numbers from the standard normal distribution (mean 0, spread 1). You make them. | exactly `2*d` finite entries |

- **Result:** `tuple[complex, ...]` with `d` entries: a random state of length 1.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `d` is outside its range. Give `d` in the range of the table above.
  - `InvalidInputError` (also `ValueError`): a sequence has the wrong length. Give the number of entries that the table above shows.
  - `InvalidInputError` (also `ValueError`): an entry is NaN or infinity. Replace it with a finite number.
  - `NoValueError` (also `ArithmeticError`): all the numbers are zero. Give other random numbers.

The library makes no random numbers. The same `normals` always give the same result.

- **Example:**

```python
import pyrmathqinfo as q

print(q.haar_state(2, (1, 0, 0, 1)))
```

The program prints:

```text
((0.7071067811865475+0j), 0.7071067811865475j)
```

- **Method:** It uses pairs of numbers as complex numbers and divides them by their total length.

### `haar_unitary`

- **In plain words:** Turns random numbers into a random rotation of a system. A rotation is a table that keeps all lengths. You need it to test a method on rotations that are chosen in the fairest way.

- **Call:** `haar_unitary(d: int, normals: Sequence[float]) -> tuple[complex, ...]`. The f32 form is `haar_unitary_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | Size of one side of the table (the dimension). | 1 to 64 |
  | `normals` | `Sequence[float]` | none | Random numbers from the standard normal distribution (mean 0, spread 1). You make them. | exactly `2*d*d` finite entries |

- **Result:** `tuple[complex, ...]` with `d*d` entries, row-major: a random unitary matrix.
- **Errors:**

  - `InvalidInputError` (also `ValueError`): `d` is outside its range. Give `d` in the range of the table above.
  - `InvalidInputError` (also `ValueError`): a sequence has the wrong length. Give the number of entries that the table above shows.
  - `InvalidInputError` (also `ValueError`): an entry is NaN or infinity. Replace it with a finite number.
  - `NoValueError` (also `ArithmeticError`): two columns depend on each other. Give other random numbers.

- **Example:**

```python
import pyrmathqinfo as q

print(q.haar_unitary(1, (1, 0)))
```

The program prints:

```text
((1+0j),)
```

- **Method:** It makes the columns orthogonal one by one (the Gram-Schmidt method), with a positive real part on the diagonal of R.

### `process_fidelity`

- **In plain words:** Tells you how close a noisy channel is to the gate that you wanted. You need it to score a gate on real hardware. This function is in the module `channel`.

- **Call:** `process_fidelity(d: int, kraus: Sequence[complex], target: Sequence[complex]) -> float`. The f32 form is `process_fidelity_f32` with the same arguments.
- **Inputs:** `d`: the dimension, 1 to 64. `kraus`: the operators, `d*d` entries each, row-major, one after the other. `target`: `d*d` entries.
- **Result:** `float`, without units.
- **Errors:** `InvalidInputError` (also `ValueError`): `d` is outside 1 to 64, `kraus` is empty, incomplete or not finite, or `target` has the wrong size or an entry that is not finite. `NoValueError` (also `ArithmeticError`): the steps give no value. The function sizes the output and work space by itself.
- **Example:**

```python
import pyrmathqinfo as q

print(q.process_fidelity(2, (1, 0, 0, 1), (1, 0, 0, 1)))
```

The program prints:

```text
1.0
```

- **Method:** It sums the squared sizes of the traces of the target times each operator, and divides by `d` squared.

### `average_gate_fidelity`

- **In plain words:** Tells you how well a channel acts on an average input, compared with the gate that you wanted. You need it when you want the usual score for a gate. This function is in the module `channel`.

- **Call:** `average_gate_fidelity(d: int, kraus: Sequence[complex], target: Sequence[complex]) -> float`. The f32 form is `average_gate_fidelity_f32` with the same arguments.
- **Inputs:** As for `process_fidelity`.
- **Result:** `float`, without units.
- **Errors:** `InvalidInputError` (also `ValueError`): the same inputs are wrong as for `process_fidelity`. `NoValueError` (also `ArithmeticError`): the steps give no value. The function sizes the output and work space by itself.
- **Example:**

```python
import pyrmathqinfo as q

k = sum(q.pauli_channel_kraus(0.25, 0, 0), ())
print(q.average_gate_fidelity(2, k, (1, 0, 0, 1)))
```

The program prints:

```text
0.8333333333333334
```

- **Method:** It computes (`d` times the process fidelity + 1) divided by (`d` + 1).

### `ccnr_norm`

- **In plain words:** Gives you a number that can show that a state is entangled. If the number is more than 1 for a state with trace 1, the state is entangled. This function is in the module `ppt`.

- **Call:** `ccnr_norm(da: int, db: int, rho: Sequence[complex]) -> float`. The f32 form is `ccnr_norm_f32` with the same arguments.
- **Inputs:** `da`, `db`: the sizes of the parts. `rho`: `(da*db)**2` entries, row-major.
- **Result:** `float`, 0 or more.
- **Errors:** `InvalidInputError` (also `ValueError`): a size or `rho` is not valid, `work` is too short, or the eigenvalue steps do not converge. `NoValueError` (also `ArithmeticError`): the steps give no value. The function sizes the output and work space by itself.
- **Example:**

```python
import pyrmathqinfo as q

bell = (0.5, 0, 0, 0.5, 0, 0, 0, 0, 0, 0, 0, 0, 0.5, 0, 0, 0.5)
print(q.ccnr_norm(2, 2, bell))
```

The program prints:

```text
2.0
```

- **Method:** It sums the square roots of the eigenvalues of the realigned table times its conjugate transpose.

### `realign`

- **In plain words:** Rearranges the entries of a two-part state into a new table. You need it as the first step of the realignment test for entanglement. This function is in the module `ppt`.

- **Call:** `realign(da: int, db: int, rho: Sequence[complex]) -> tuple[complex, ...]`. The f32 form is `realign_f32` with the same arguments.
- **Inputs:** `da`, `db`: the sizes of the parts. `rho`: `(da*db)**2` entries, row-major.
- **Result:** `tuple[complex, ...]` with `(da*db)**2` entries, row-major.
- **Errors:** `InvalidInputError` (also `ValueError`): a size is not valid, `rho` has the wrong size, has an entry that is not finite, or is not Hermitian, or `out` is too short. `NoValueError` (also `ArithmeticError`): the steps give no value. The function sizes the output and work space by itself.
- **Example:**

```python
import pyrmathqinfo as q

bell = (0.5, 0, 0, 0.5, 0, 0, 0, 0, 0, 0, 0, 0, 0.5, 0, 0, 0.5)
print([z.real for z in q.realign(2, 2, bell)])
```

The program prints:

```text
[0.5, 0.0, 0.0, 0.0, 0.0, 0.5, 0.0, 0.0, 0.0, 0.0, 0.5, 0.0, 0.0, 0.0, 0.0, 0.5]
```

- **Method:** It moves each entry to a new row and column by a fixed rule.

### `choi_from_superoperator`

- **In plain words:** Changes the superoperator of a channel into its Choi matrix. It is the inverse of `superoperator_from_choi`. This function is in the module `represent`.

- **Call:** `choi_from_superoperator(d: int, superop: Sequence[complex]) -> tuple[complex, ...]`. The f32 form is `choi_from_superoperator_f32` with the same arguments.
- **Inputs:** `d`: the dimension, 1 to 8. `superop`: `d**4` entries, row-major.
- **Result:** `tuple[complex, ...]` with `d**4` entries.
- **Errors:** `InvalidInputError` (also `ValueError`): `d` is not valid, `superop` has the wrong size or an entry that is not finite, or `out` is too short. `NoValueError` (also `ArithmeticError`): the steps give no value. The function sizes the output and work space by itself.
- **Example:**

```python
import pyrmathqinfo as q

s = q.superoperator_from_kraus(2, (1, 0, 0, 1))
c = q.choi_from_superoperator(2, s)
print([c[i * 5].real for i in range(4)])
```

The program prints:

```text
[1.0, 0.0, 0.0, 1.0]
```

- **Method:** It copies each entry to a new place by a fixed rule.

### `superoperator_from_choi`

- **In plain words:** Changes the Choi matrix of a channel into its superoperator. You need it to move between the two forms. This function is in the module `represent`.

- **Call:** `superoperator_from_choi(d: int, choi: Sequence[complex]) -> tuple[complex, ...]`. The f32 form is `superoperator_from_choi_f32` with the same arguments.
- **Inputs:** `d`: the dimension, 1 to 8. `choi`: `d**4` entries, row-major.
- **Result:** `tuple[complex, ...]` with `d**4` entries.
- **Errors:** `InvalidInputError` (also `ValueError`): `d` is not valid, `choi` has the wrong size or an entry that is not finite, or `out` is too short. `NoValueError` (also `ArithmeticError`): the steps give no value. The function sizes the output and work space by itself.
- **Example:**

```python
import pyrmathqinfo as q

choi = q.choi_from_kraus(2, (1, 0, 0, 1))
s = q.superoperator_from_choi(2, choi)
print([s[i * 5].real for i in range(4)])
```

The program prints:

```text
[1.0, 1.0, 1.0, 1.0]
```

- **Method:** It copies each entry to a new place by a fixed rule.

### `trace_preserving_defect`

- **In plain words:** Tells you how far a channel is from keeping the total chance equal to 1. 0 means that the channel is exact. This function is in the module `represent`.

- **Call:** `trace_preserving_defect(d: int, choi: Sequence[complex]) -> float`. The f32 form is `trace_preserving_defect_f32` with the same arguments.
- **Inputs:** `d`: the dimension, 1 to 8. `choi`: `d**4` entries.
- **Result:** `float`, 0 or more.
- **Errors:** `InvalidInputError` (also `ValueError`): `d` is not valid, or `choi` has the wrong size or an entry that is not finite. `NoValueError` (also `ArithmeticError`): the steps give no value. The function sizes the output and work space by itself.
- **Example:**

```python
import pyrmathqinfo as q

choi = q.choi_from_kraus(2, (1, 0, 0, 1))
print(q.trace_preserving_defect(2, choi))
```

The program prints:

```text
0.0
```

- **Method:** It takes the output partial trace of the Choi matrix, subtracts the identity and reports the largest entry size.

### `unital_defect`

- **In plain words:** Tells you how far a channel is from keeping the fully mixed state unchanged. 0 means that it does. This function is in the module `represent`.

- **Call:** `unital_defect(d: int, choi: Sequence[complex]) -> float`. The f32 form is `unital_defect_f32` with the same arguments.
- **Inputs:** `d`: the dimension, 1 to 8. `choi`: `d**4` entries.
- **Result:** `float`, 0 or more.
- **Errors:** `InvalidInputError` (also `ValueError`): `d` is not valid, or `choi` has the wrong size or an entry that is not finite. `NoValueError` (also `ArithmeticError`): the steps give no value. The function sizes the output and work space by itself.
- **Example:**

```python
import pyrmathqinfo as q

choi = q.choi_from_kraus(2, (1, 0, 0, 1))
print(q.unital_defect(2, choi))
```

The program prints:

```text
0.0
```

- **Method:** It takes the input partial trace of the Choi matrix, subtracts the identity and reports the largest entry size.

### `complementary_channel`

- **In plain words:** Tells you what the surroundings of a system learn when a channel acts on it. This function is in the module `represent`.

- **Call:** `complementary_channel(d: int, kraus: Sequence[complex], rho: Sequence[complex]) -> tuple[complex, ...]`. The f32 form is `complementary_channel_f32` with the same arguments.
- **Inputs:** `d`: the dimension. `kraus`: the operators, `d*d` entries each, one after the other. `rho`: `d*d` entries.
- **Result:** `tuple[complex, ...]` with `n*n` entries, row-major.
- **Errors:** `InvalidInputError` (also `ValueError`): an input is not valid, or `out` or `work` is too short. `NoValueError` (also `ArithmeticError`): the steps give no value. The function sizes the output and work space by itself.
- **Example:**

```python
import pyrmathqinfo as q

k = sum(q.pauli_channel_kraus(0.25, 0, 0), ())
zero = (1, 0, 0, 0)
out = q.complementary_channel(2, k, zero)
print([out[i * 5].real for i in range(4)])
```

The program prints:

```text
[0.7499999999999999, 0.25, 0.0, 0.0]
```

- **Method:** It computes the trace of K_m times `rho` times the conjugate transpose of K_l for each pair of operators.

### `stinespring_from_kraus`

- **In plain words:** Packs the Kraus operators of a channel into one tall table. The tall table shows the channel as a rotation of a larger system. This function is in the module `represent`.

- **Call:** `stinespring_from_kraus(d: int, kraus: Sequence[complex]) -> tuple[complex, ...]`. The f32 form is `stinespring_from_kraus_f32` with the same arguments.
- **Inputs:** `d`: the dimension. `kraus`: the operators, `d*d` entries each.
- **Result:** `tuple[complex, ...]` with one entry for each entry of `kraus`: the tall table, row-major.
- **Errors:** `InvalidInputError` (also `ValueError`): `d` is not valid, `kraus` is empty, incomplete or not finite, or `out` is too short. `NoValueError` (also `ArithmeticError`): the steps give no value. The function sizes the output and work space by itself.
- **Example:**

```python
import pyrmathqinfo as q

k = sum(q.pauli_channel_kraus(0.25, 0, 0), ())
print(len(q.stinespring_from_kraus(2, k)))
```

The program prints:

```text
16
```

- **Method:** It places the operators one above the other in a fixed order.

### `kraus_from_stinespring`

- **In plain words:** Takes the Kraus operators back out of the tall table of `stinespring_from_kraus`. This function is in the module `represent`.

- **Call:** `kraus_from_stinespring(d: int, n: int, v: Sequence[complex]) -> tuple[complex, ...]`. The f32 form is `kraus_from_stinespring_f32` with the same arguments.
- **Inputs:** `d`: the dimension. `n`: the number of operators. `v`: `n*d*d` entries, row-major.
- **Result:** `tuple[complex, ...]` with `n*d*d` entries: the operators one after the other.
- **Errors:** `InvalidInputError` (also `ValueError`): `d` or `n` is not valid, `v` has the wrong size or an entry that is not finite, or `out` is too short. `NoValueError` (also `ArithmeticError`): the steps give no value. The function sizes the output and work space by itself.
- **Example:**

```python
import pyrmathqinfo as q

k = sum(q.pauli_channel_kraus(0.25, 0, 0), ())
v = q.stinespring_from_kraus(2, k)
back = q.kraus_from_stinespring(2, 4, v)
print(len(back))
print([z.real for z in back[:4]])
```

The program prints:

```text
16
[0.8660254037844386, 0.0, 0.0, 0.8660254037844386]
```

- **Method:** It cuts the tall table into blocks of `d` rows.

### `concurrence_pure`

- **In plain words:** Tells you how strongly two qubits are linked when you know their pure state exactly. You need it for a ket of two qubits. This function is in the module `concurrence`.

- **Call:** `concurrence_pure(psi: Sequence[complex]) -> float`. The f32 form is `concurrence_pure_f32` with the same arguments.
- **Inputs:** `psi`: 4 entries.
- **Result:** `float` from 0 to 1.
- **Errors:** `InvalidInputError` (also `ValueError`): `psi` does not have 4 entries, has an entry that is not finite, or has length zero. `NoValueError` (also `ArithmeticError`): the steps give no value. The function sizes the output and work space by itself.
- **Example:**

```python
import pyrmathqinfo as q

print(q.concurrence_pure((0.7071067811865476, 0, 0, 0.7071067811865476)))
```

The program prints:

```text
1.0
```

- **Method:** It computes twice the size of (first times last minus the two middle entries), divided by the squared length.

### `i_concurrence`

- **In plain words:** Tells you how strongly the two parts of a pure state are linked, when the parts can be larger than a qubit. This function is in the module `concurrence`.

- **Call:** `i_concurrence(da: int, db: int, psi: Sequence[complex]) -> float`. The f32 form is `i_concurrence_f32` with the same arguments.
- **Inputs:** `da`, `db`: the sizes of the parts. `psi`: `da*db` entries.
- **Result:** `float`.
- **Errors:** `InvalidInputError` (also `ValueError`): a size is not valid, or `psi` has the wrong length, has an entry that is not finite, or has length zero. `NoValueError` (also `ArithmeticError`): the steps give no value. The function sizes the output and work space by itself.
- **Example:**

```python
import pyrmathqinfo as q

print(q.i_concurrence(2, 2, (0.7071067811865476, 0, 0, 0.7071067811865476)))
```

The program prints:

```text
1.0
```

- **Method:** It sums the squares of all 2 by 2 minors of the ket written as a table.

### `conditional_entropy`

- **In plain words:** Tells you how much uncertainty is left in part A when you know part B. The result can be negative for entangled states. This function is in the module `entropy`.

- **Call:** `conditional_entropy(da: int, db: int, rho: Sequence[complex]) -> float`. The f32 form is `conditional_entropy_f32` with the same arguments.
- **Inputs:** `da`, `db`: the sizes of the parts. `rho`: `(da*db)**2` entries.
- **Result:** `float`, in bits.
- **Errors:** `InvalidInputError` (also `ValueError`): a size is not valid, `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the steps do not converge. `NoValueError` (also `ArithmeticError`): the steps give no value. The function sizes the output and work space by itself.
- **Example:**

```python
import pyrmathqinfo as q

bell = (0.5, 0, 0, 0.5, 0, 0, 0, 0, 0, 0, 0, 0, 0.5, 0, 0, 0.5)
print(q.conditional_entropy(2, 2, bell))
```

The program prints:

```text
-1.0
```

- **Method:** It takes the entropy of the whole state minus the entropy of part B.

### `mutual_information`

- **In plain words:** Tells you how much part A and part B know about each other. You need it to measure all links between two parts. This function is in the module `entropy`.

- **Call:** `mutual_information(da: int, db: int, rho: Sequence[complex]) -> float`. The f32 form is `mutual_information_f32` with the same arguments.
- **Inputs:** `da`, `db`: the sizes of the parts. `rho`: `(da*db)**2` entries.
- **Result:** `float`, in bits.
- **Errors:** `InvalidInputError` (also `ValueError`): the same inputs are wrong as for `conditional_entropy`. `NoValueError` (also `ArithmeticError`): the steps give no value. The function sizes the output and work space by itself.
- **Example:**

```python
import pyrmathqinfo as q

bell = (0.5, 0, 0, 0.5, 0, 0, 0, 0, 0, 0, 0, 0, 0.5, 0, 0, 0.5)
print(q.mutual_information(2, 2, bell))
```

The program prints:

```text
2.0
```

- **Method:** It adds the entropies of the two parts and subtracts the entropy of the whole state.

### `density_from_gell_mann`

- **In plain words:** Builds a density matrix back from the coordinates of `gell_mann_vector`. You need it to return from the coordinates to the table. This function is in the module `bloch`.

- **Call:** `density_from_gell_mann(d: int, r: Sequence[float]) -> tuple[complex, ...]`. The f32 form is `density_from_gell_mann_f32` with the same arguments.
- **Inputs:** `d`: the dimension, 2 to 64. `r`: `d*d-1` real numbers.
- **Result:** `tuple[complex, ...]` with `d*d` entries, row-major.
- **Errors:** `InvalidInputError` (also `ValueError`): `d` is outside 2 to 64, `r` has the wrong length or an entry that is not finite, or `out` is too short. `NoValueError` (also `ArithmeticError`): the steps give no value. The function sizes the output and work space by itself.
- **Example:**

```python
import pyrmathqinfo as q

print(q.density_from_gell_mann(2, (0, 0, 1)))
```

The program prints:

```text
((1+0j), -0j, 0j, 0j)
```

- **Method:** It adds the identity divided by `d` and each coordinate times its Gell-Mann matrix, halved.

### `gell_mann_vector`

- **In plain words:** Tells you the coordinates of a state that has more than two levels. It does for a bigger system what the Bloch vector does for a qubit. This function is in the module `bloch`.

- **Call:** `gell_mann_vector(d: int, rho: Sequence[complex]) -> tuple[float, ...]`. The f32 form is `gell_mann_vector_f32` with the same arguments.
- **Inputs:** `d`: the dimension, 2 to 64. `rho`: `d*d` entries.
- **Result:** `tuple[float, ...]` with `d*d-1` entries.
- **Errors:** `InvalidInputError` (also `ValueError`): `d` is outside 2 to 64, `rho` has the wrong size, has an entry that is not finite, or is not Hermitian, or `out` is too short. `NoValueError` (also `ArithmeticError`): the steps give no value. The function sizes the output and work space by itself.
- **Example:**

```python
import pyrmathqinfo as q

zero = (1, 0, 0, 0)
print(q.gell_mann_vector(2, zero))
```

The program prints:

```text
(0.0, 0.0, 1.0)
```

- **Method:** It takes the trace of `rho` times each of the Gell-Mann matrices.

### `generalized_amplitude_damping_kraus`

- **In plain words:** Gives you the Kraus operators of a qubit that loses energy to a warm surrounding. You need it to model a qubit that relaxes toward a mixed state. This function is in the module `channel`.

- **Call:** `generalized_amplitude_damping_kraus(gamma: float, p: float) -> tuple[tuple[complex, ...], ...]`. The f32 form is `generalized_amplitude_damping_kraus_f32` with the same arguments.
- **Inputs:** `gamma`: the damping, 0 to 1. `p`: the share of the first level, 0 to 1.
- **Result:** 4 operators, each a tuple of 4 complex entries, row-major.
- **Errors:** `InvalidInputError` (also `ValueError`): `gamma` or `p` is not finite or is outside 0 to 1, or `out` has fewer than 16 entries. `NoValueError` (also `ArithmeticError`): the steps give no value. The function sizes the output and work space by itself.
- **Example:**

```python
import pyrmathqinfo as q

k = q.generalized_amplitude_damping_kraus(0.5, 0.5)
print(len(k))
print([z.real for z in k[0]])
```

The program prints:

```text
4
[0.7071067811865476, 0.0, 0.0, 0.5000000000000001]
```

- **Method:** It writes the four standard operators of this noise from `gamma` and `p`.

### `pauli_channel_kraus`

- **In plain words:** Gives you the Kraus operators of noise that flips a qubit by X, Y or Z with chances that you choose. You need it when the three chances differ. This function is in the module `channel`.

- **Call:** `pauli_channel_kraus(px: float, py: float, pz: float) -> tuple[tuple[complex, ...], ...]`. The f32 form is `pauli_channel_kraus_f32` with the same arguments.
- **Inputs:** `px`, `py`, `pz`: the chances of X, Y and Z errors, each 0 to 1, with a sum of at most 1.
- **Result:** 4 operators, each a tuple of 4 complex entries, row-major.
- **Errors:** `InvalidInputError` (also `ValueError`): a chance is not finite or is outside 0 to 1, the sum is more than 1, or `out` has fewer than 16 entries. `NoValueError` (also `ArithmeticError`): the steps give no value. The function sizes the output and work space by itself.
- **Example:**

```python
import pyrmathqinfo as q

k = q.pauli_channel_kraus(0.25, 0, 0)
print(len(k))
print([z.real for z in k[1]])
```

The program prints:

```text
4
[0.0, 0.5, 0.5, 0.0]
```

- **Method:** It scales the identity and the three Pauli matrices by the square roots of the chances.

### `hilbert_schmidt_distance`

- **In plain words:** Tells you how far apart two tables are, entry by entry. You need it for a quick distance without work space. This function is in the module `distance`.

- **Call:** `hilbert_schmidt_distance(d: int, rho: Sequence[complex], sigma: Sequence[complex]) -> float`. The f32 form is `hilbert_schmidt_distance_f32` with the same arguments.
- **Inputs:** `d`: the dimension, 1 to 64. `rho`, `sigma`: `d*d` entries each.
- **Result:** `float`, 0 or more.
- **Errors:** `InvalidInputError` (also `ValueError`): `d` is not valid, or a table has the wrong size, has an entry that is not finite, or is not Hermitian. `NoValueError` (also `ArithmeticError`): the steps give no value. The function sizes the output and work space by itself.
- **Example:**

```python
import pyrmathqinfo as q

zero = (1, 0, 0, 0)
print(q.hilbert_schmidt_distance(2, zero, (0.5, 0, 0, 0.5)))
```

The program prints:

```text
0.7071067811865476
```

- **Method:** It takes the square root of the sum of the squared sizes of the differences, scaled to avoid overflow.

### `jensen_shannon_divergence`

- **In plain words:** Tells you how different two states are, on a scale from 0 to 1 bit. You need it when you want a smooth number that is the same in both directions. This function is in the module `distance`.

- **Call:** `jensen_shannon_divergence(d: int, rho: Sequence[complex], sigma: Sequence[complex]) -> float`. The f32 form is `jensen_shannon_divergence_f32` with the same arguments.
- **Inputs:** `d`: the dimension, 1 to 64. `rho`, `sigma`: `d*d` entries each.
- **Result:** `float` from 0 to 1, in bits.
- **Errors:** `InvalidInputError` (also `ValueError`): `d` is not valid, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the eigenvalue steps do not converge. `NoValueError` (also `ArithmeticError`): the steps give no value. The function sizes the output and work space by itself.
- **Example:**

```python
import pyrmathqinfo as q

zero = (1, 0, 0, 0)
print(q.jensen_shannon_divergence(2, zero, (0, 0, 0, 1)))
```

The program prints:

```text
1.0
```

- **Method:** It takes the entropy of the mean of the two states, minus the mean of their two entropies.

### `partial_trace_multi`

- **In plain words:** Cuts away any set of parts from a system that has many parts. You need it when you have three or more parts. This function is in the module `composite`.

- **Call:** `partial_trace_multi(dims: Sequence[int], keep: Sequence[int], rho: Sequence[complex]) -> tuple[complex, ...]`. The f32 form is `partial_trace_multi_f32` with the same arguments.
- **Inputs:** `dims`: the size of each part. `keep`: one number for each part: not 0 keeps the part. `rho`: the joint table, row-major.
- **Result:** `tuple[complex, ...]`: the kept table, row-major.
- **Errors:** `InvalidInputError` (also `ValueError`): `dims` is empty, has a zero, or has a product above 64, `keep` has a different length, `rho` has the wrong size or an entry that is not finite, or `out` is too short. `NoValueError` (also `ArithmeticError`): the steps give no value. The function sizes the output and work space by itself.
- **Example:**

```python
import pyrmathqinfo as q

bell = (0.5, 0, 0, 0.5, 0, 0, 0, 0, 0, 0, 0, 0, 0.5, 0, 0, 0.5)
print(q.partial_trace_multi((2, 2), (1, 0), bell))
```

The program prints:

```text
((0.5+0j), 0j, 0j, (0.5+0j))
```

- **Method:** It sums over the parts that you drop.

### `permute_subsystems`

- **In plain words:** Changes the order of the parts of a system. You need it when a function expects the parts in another order. This function is in the module `composite`.

- **Call:** `permute_subsystems(dims: Sequence[int], perm: Sequence[int], rho: Sequence[complex]) -> tuple[complex, ...]`. The f32 form is `permute_subsystems_f32` with the same arguments.
- **Inputs:** `dims`: the size of each part. `perm`: the new order, counted from 0. `rho`: the table, row-major.
- **Result:** `tuple[complex, ...]`: the reordered table, row-major.
- **Errors:** `InvalidInputError` (also `ValueError`): `dims` is empty, has a zero, or has a product above 64, `perm` is not a re-ordering of the numbers 0 up to the number of parts, `rho` has the wrong size or an entry that is not finite, or `out` is too short. `NoValueError` (also `ArithmeticError`): the steps give no value. The function sizes the output and work space by itself.
- **Example:**

```python
import pyrmathqinfo as q

bell = (0.5, 0, 0, 0.5, 0, 0, 0, 0, 0, 0, 0, 0, 0.5, 0, 0, 0.5)
print([z.real for z in q.permute_subsystems((2, 2), (1, 0), bell)])
```

The program prints:

```text
[0.5, 0.0, 0.0, 0.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.5, 0.0, 0.0, 0.5]
```

- **Method:** It moves each entry to the place that the new order gives.

## Errors

A native error raises `QinfoError` or one of its subclasses. Catch the subclass that you need:

- `InvalidInputError` is also a `ValueError`. An argument is wrong.
- `NoValueError` is also an `ArithmeticError`. The inputs are valid, but the result has no value.
- A null pointer, a panic or an unknown error raises `QinfoError` itself.
- `LibraryNotFoundError` is also an `OSError`. The native library did not load. It has no native fields.

An error has these attributes:

- `code`: the number of the error.
- `kind`: the number of the kind (1 for invalid input, 2 for no value).
- `kind_name`: the kind as text, for example `invalid_input`.
- `position`: the index of the wrong entry, or -1 when no entry is the cause.
- `field`: the name of the argument that is wrong.
- `reason`: a short text that gives the cause.


```python
import pyrmathqinfo as q

try:
    q.renyi_entropy(2, 0.0, (0.5, 0, 0, 0.5))
except q.InvalidInputError as err:
    print(err.kind_name, err.field, err.position, err.reason, err.code)
except q.QinfoError as err:
    print("other error", err.kind_name)
```

The program prints:

```text
invalid_input alpha 1 must be finite and positive 513
```

## Number types

The same name selects the number type from its real arguments. Python `float` values
use double precision, with the same results as earlier releases. An `int` or
`fractions.Fraction` selects checked ratio input. Ratios round once to double precision;
integers must fit exactly in a double, including when mixed with floats. For example,
`2**53 + 1` raises `ValueError`. A zero denominator raises `ZeroDivisionError` when you
construct a `Fraction`. A `bool` in a real argument raises `TypeError`.

```python
from fractions import Fraction
import pyrmathqinfo as q

print(q.shannon_entropy([0.5, 0.5]))
print(q.shannon_entropy([1, 0]))
print(q.shannon_entropy([Fraction(1, 2), Fraction(1, 2)]))
```

The program prints:

```text
1.0
0.0
1.0
```

If you already use NumPy, pass `numpy.float32` for every real argument to select single
precision. For example, `q.shannon_entropy([numpy.float32(0.5), numpy.float32(0.5)])`
returns `1.0`. The package does not import NumPy. Mixing float32 with other real types
uses double precision. A value outside the single-precision range becomes infinity
when converted by NumPy and the native function rejects it.

The existing `_f32` names remain available for explicit single precision, including
complex matrices. For example, `q.shannon_entropy_f32([0.5, 0.5])` returns `1.0`.
Dimensions, channel codes and subsystem selectors do not select a number form.
Scalar results are Python `float` values; vectors and flat row-major matrices are tuples.
An exact-result form returns `fractions.Fraction`; the current shared list has no
exact-result functions for this package.

Ratio and integer forms exist for the real scalar and real sequence inputs in the
shared list. `density_from_bloch` has no ratio form because its fixed three-entry array is not
converted by the shared ratio interface. Complex matrix inputs have no ratio form: the current native binding
has no exact complex entry representation. Functions with no real input have no
inferred number form. `bloch_vector_batch`, `concurrence_pure_batch` and `batch_kernel`
have no Python binding because the package has no batch buffer interface.

## Accuracy

The validation report covers 31 functions. It has 505 test rows for each precision. 94 rows are error cases.
Each value was compared with a value from a high-precision calculation (60 digits), which a second route checked.
For 373 rows, a third calculation with numpy and scipy in float64 was also compared.
The report lists the largest error of each function.
The numbers describe the test rows. They are not a guarantee for all inputs.
Read the [validation report](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/validation-report.json) for the numbers.


## Release notes

Newest first. This list shows only what a user of the Python package can see.

- **Python 0.1.2 (2026-12-14):** New pages. Each function has a section in plain words with its inputs, its result, its errors and an example. No change to the functions or their results.
- **Python 0.1.1 (2026-12-12):** first release of `pyrmathqinfo` on PyPI. It has all 31 functions of the Rust crate, for Python, in wheels that you install with `pip`.

Read the [full change log](https://github.com/ricemath/ricemath-qinfo/blob/main/CHANGELOG.md) for all releases.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-qinfo/issues).


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-qinfo/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-qinfo/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
