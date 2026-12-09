# pyrmathqinfo

This package calculates quantum information quantities for Python users.
It gives density matrices, entropy in bits, Uhlmann fidelity, Wootters concurrence, Kraus channels and Haar sampling.
It is for engineers and scientists who work with qubits and small quantum systems.
A complex Jacobi eigen solver calculates the spectra.
Each function works in f64 and in f32 (the `_f32` names).

## Install

```sh
pip install pyrmathqinfo
```

- Python 3.11 or later is required (`requires-python = ">=3.11"`).
- The wheel is one abi3 file for each platform: Linux (x86_64 and aarch64), macOS (x86_64 and arm64) and Windows (amd64).
- The wheel has no runtime dependency.

Read the [install guide](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/python-wheels.md) and the [notes for Python users](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/python-notes.md).

## Example

```python
import pyrmathqinfo as q

rho = q.density_from_ket(2, (1, 0))
print(q.purity(2, rho))
mixed = (0.5, 0, 0, 0.5)
print(q.purity(2, mixed))
print(q.von_neumann_entropy(2, mixed))
try:
    q.purity(0, mixed)
except q.InvalidInputError as err:
    print(err.kind_name, err.field)
```

The program prints these lines:

```text
1.0
0.5
1.0
invalid_input d
```

## What you can calculate

Each name has an `_f32` form that rounds in f32.

- Eigenvalues and matrix functions: `hermitian_eigenvalues`, `hermitian_eigen`, `psd_sqrt`.
- States and products: `density_from_ket`, `purity`, `kron`, `bloch_vector`, `density_from_bloch`, `pauli_expectation`.
- Subsystems: `partial_trace`, `partial_transpose`.
- Entanglement: `negativity`, `log_negativity`, `concurrence`, `entanglement_of_formation`.
- Entropy: `shannon_entropy`, `von_neumann_entropy`, `renyi_entropy`, `relative_entropy`.
- Distance between states: `fidelity`, `trace_distance`, `bures_distance`.
- Kraus channels: `qubit_channel_kraus`, `apply_kraus`, `depolarize`, `choi_from_kraus`, `superoperator_from_kraus`, `ptm_from_kraus`, `kraus_from_choi`.
- Haar sampling: `haar_state`, `haar_unitary`.

A matrix is a flat row-major sequence of `d*d` complex entries, with `1 <= d <= 64`.
All entropy values and the entanglement of formation use bits.
A scalar result is a Python float.
A vector or matrix result is a tuple.

## Errors and number types

A native error raises `QinfoError` or one of its subclasses.

- `InvalidInputError` (kind 1) is also a `ValueError`.
- `NoValueError` (kind 2) is also an `ArithmeticError`.
- The kinds null pointer, panic and unknown error raise `QinfoError` itself.
- `LibraryNotFoundError` is an `OSError`, and it has no native fields.

An error has the fields `code`, `kind`, `kind_name`, `position`, `field` and `reason`.
Inputs are sequences of Python complex or real numbers.
The `_f32` functions round the inputs to f32.

## Accuracy

The validation report covers 31 functions.
It has 505 fixture rows for each precision, with 94 error rows and 373 route X comparisons.
Route O uses mpmath definitions at 60 digits.
Route S checks those values independently, and route X uses numpy and scipy at float64 where available.
The measurements describe the fixtures.
They are not a global accuracy guarantee.
Read the [validation report](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/validation-report.json) for the numbers.

## Rust core

The package calls the Rust crate `ricemath-qinfo` (https://crates.io/crates/ricemath-qinfo).
The [Python guide](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/python.md) describes the package in full.

## Licence

MIT OR Apache-2.0
