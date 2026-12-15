# pyrmathqinfo

**Languages:** [Rust](https://github.com/ricemath/ricemath-qinfo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-qinfo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-qinfo/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-qinfo/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#vb)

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

print(q.pauli_expectation('Z', (1, 0, 0, 0)))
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

- Inputs are sequences of Python `complex` or real numbers, for example a `tuple` or a `list`.
- A scalar result is a Python `float`.
- A vector or matrix result is a `tuple`.
- A matrix has a flat row-major layout.
- All entropy values and the entanglement of formation use bits.
- The `_f32` functions round the inputs to f32 and give a Python `float` or `tuple`, like the f64 functions.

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
