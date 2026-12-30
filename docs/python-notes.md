# pyrmathqinfo: notes for Python users

## Number types

Dimensions and counts are Python `int` values.
Scalar parameters such as `alpha` and `p` are Python `float` values.
Matrix and vector inputs are sequences of Python `complex` or real numbers.
A real number in a matrix gets the imaginary part 0.
Every function has an `_f32` form, for example `purity_f32`.
The `_f32` form rounds the inputs to f32.
It returns Python floats that hold the f32 results.

```python
import pyrmathqinfo as q

rho = (0.1, 0, 0, 0.9)
print(q.purity(2, rho))
print(q.purity_f32(2, rho))
```

## Sequences in and out

An input can be a list, a tuple or an `array.array`.
A `memoryview` of an `array.array('d')` also works.
A matrix is one flat row-major sequence of `d*d` entries, with `1 <= d <= 64`.
Scalar results are Python floats.
Vector and matrix results are tuples.
A matrix of results has complex entries.
Kraus functions return a tuple of operators, and each operator is a tuple.

```python
import array

import pyrmathqinfo as q

rho = array.array("d", (0.5, 0, 0, 0.5))
print(q.von_neumann_entropy(2, rho))
print(q.hermitian_eigenvalues(2, [1, 0, 0, 2]))
```

`hermitian_eigen` returns an `Eigen` object.
`Eigen` is a frozen dataclass with the fields `values` and `vectors`.
The package has no NumPy dependency.

## NaN and infinity

The core checks that every input entry is finite.
A NaN or an infinity in a matrix raises `InvalidInputError`.
The `field` of the error is the name of the argument, for example `rho`.

```python
import math

import pyrmathqinfo as q

try:
    q.purity(2, (math.nan, 0, 0, 0.5))
except q.InvalidInputError as err:
    print(err.field, err.reason)
```

## Exceptions

A native error raises `QinfoError` or a subclass of it.
The class follows the kind of the C status code (`code & 255`):

| Kind | Name | Python class | Also a |
|---|---|---|---|
| 1 | `invalid_input` | `InvalidInputError` | `ValueError` |
| 2 | `no_value` | `NoValueError` | `ArithmeticError` |
| 3, 4, 5 | `null_pointer`, `panic`, `unknown_error` | `QinfoError` | `Exception` |

An error has the fields `code`, `kind`, `kind_name`, `position`, `field` and `reason`.
The `position` is the zero-based position of the argument in the C function.
The Rust error `InvalidInput` becomes kind 1 and the Rust error `NoValue` becomes kind 2.
`LibraryNotFoundError` is an `OSError`.
It has none of these fields.
An argument of the wrong Python type raises an ordinary Python error, for example `TypeError`.
This error comes before the call enters native code.

```python
import pyrmathqinfo as q

try:
    q.purity(0, (0.5, 0, 0, 0.5))
except q.QinfoError as err:
    print(type(err).__name__, err.code, err.kind_name, err.position, err.field)
```

## Keyword arguments and defaults

Each function accepts its arguments by position or by keyword.
No argument has a default value.
Use `help(q.purity)` or the type stubs to see the argument names.

```python
import pyrmathqinfo as q

print(q.purity(d=2, rho=(0.5, 0, 0, 0.5)))
```

## Threads and the GIL

The C library has no state between calls.
Each call has its own output, scratch and error buffers.
The ctypes layer calls the C library through `ctypes.CDLL`, which releases the Python lock during the call.
The pyo3 module runs the core math with the GIL released.
Do not change an input sequence while a call reads it.

## ctypes layer and pyo3 module

The package has two layers.
The ctypes layer calls the bundled C library.
The compiled pyo3 module `pyrmathqinfo._native_pyo3` is in the wheel only.
When the module exists, `pyrmathqinfo.NATIVE_PYO3` is the module.
Its functions replace the ctypes functions of the same names.
The pyo3 module has the functions for eigenvalues, states, `kron`, partial trace, partial transpose and negativity.
All other functions use the ctypes layer.
A source checkout without the compiled module uses the ctypes layer only, and `pyrmathqinfo.NATIVE_PYO3` is `None`.
Both layers raise the same exception classes.

```python
import pyrmathqinfo as q

print(q.NATIVE_PYO3 is None)
print(q.purity.__module__)
```

The first line prints `False` for an installed wheel.
It prints `True` for a source checkout without the compiled module.

## Differences from the Rust API

The Rust functions take output slices and work slices.
The Python functions allocate these buffers and return the result.
The Python functions return tuples, floats and `Eigen` objects.
All entropy values and the entanglement of formation use bits.
`haar_state` and `haar_unitary` take real standard normal samples from the caller.
They have no random number generator.
`ptm_from_kraus` takes a number of qubits and not a matrix dimension.
`pauli_expectation` takes a string of 1 to 6 characters from `IXYZ`, such as `"XZ"`.
`partial_trace` and `partial_transpose` take a `Subsystem` value or the integer 0 or 1.

## Source package and free-threaded wheels

The source package holds the Rust sources of the root crate, `capi/` and `python/pyo3/`, and no built C library: the pyo3 module links the C crate as a Rust library and keeps every exported C function in its own file, so the ctypes layer loads the functions from the module file when it finds no other library. The free-threaded wheel is built with `--no-default-features --features free-threaded`, which leaves out abi3 and declares the module safe without the GIL, because PyO3 supports free-threaded Python only from 3.14 and only without abi3. The release workflow builds both as `extra-` artifacts, and the publish job does not take them.
