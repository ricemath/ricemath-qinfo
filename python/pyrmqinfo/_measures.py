# Copyright (c) 2026 Kevin J. Rice
"""Table-driven measure, channel, representation and Haar adapters."""

import ctypes as ct
import inspect
from collections.abc import Callable, Sequence
from enum import IntEnum

from ._bind import MAX_DIM, pack
from ._native import LIB, Complex, ComplexF32, Detail, check


class QubitChannel(IntEnum):
    """The six one-parameter qubit channels of the C API."""

    BIT_FLIP = 0
    PHASE_FLIP = 1
    BIT_PHASE_FLIP = 2
    DEPOLARIZING = 3
    AMPLITUDE_DAMPING = 4
    PHASE_DAMPING = 5


MAX_QUBITS = 6
BLOCH_COORDINATES = 3

# Result: scalar, real vector, complex matrix, or counted operators; work in matrices.
FUNCTIONS = (
    ("shannon_entropy", "p", "scalar", 0),
    ("von_neumann_entropy", "d rho", "scalar", 1),
    ("renyi_entropy", "d alpha rho", "scalar", 1),
    ("relative_entropy", "d rho sigma", "scalar", 3),
    ("fidelity", "d rho sigma", "scalar", 4),
    ("trace_distance", "d rho sigma", "scalar", 2),
    ("bures_distance", "d rho sigma", "scalar", 4),
    ("concurrence", "rho", "scalar", 4),
    ("entanglement_of_formation", "rho", "scalar", 4),
    ("bloch_vector", "rho", "vector", 0),
    ("density_from_bloch", "r", "matrix", 0),
    ("pauli_expectation", "paulis rho", "scalar", 0),
    ("qubit_channel_kraus", "channel p", "operators", 0),
    ("apply_kraus", "d kraus rho", "matrix", 1),
    ("depolarize", "d p rho", "matrix", 0),
    ("choi_from_kraus", "d kraus", "matrix", 0),
    ("superoperator_from_kraus", "d kraus", "matrix", 0),
    ("ptm_from_kraus", "n_qubits kraus", "vector", 3),
    ("kraus_from_choi", "d choi", "operators", 2),
    ("haar_state", "d normals", "matrix", 0),
    ("haar_unitary", "d normals", "matrix", 0),
)


def capacities(name: str, bound: dict, work: int) -> tuple[int, int, int]:
    """Bound storage sizes before passing dimensions to native validation."""
    n = bound.get("d", 4 if work else 2)
    if "n_qubits" in bound:
        qubits = bound["n_qubits"]
        n = 2**qubits if 0 <= qubits <= MAX_QUBITS else 0
    n = n if 0 <= n <= MAX_DIM else 0
    size = n * n
    out_size = size
    if name in {
        "choi_from_kraus",
        "superoperator_from_kraus",
        "kraus_from_choi",
        "ptm_from_kraus",
    }:
        out_size = size * size
    if name == "kraus_from_choi":
        size = out_size
    if name == "qubit_channel_kraus":
        out_size, size = 16, 4
    if name == "haar_state":
        out_size = n
    if name == "bloch_vector":
        out_size = 3
    return n, size, out_size


def arguments(name: str, bound: dict, entry: type, real: type) -> list:
    """Pack inputs in ABI order, leaving semantic validation to the core."""
    native = []
    for key, value in bound.items():
        if key in {"d", "n_qubits", "channel", "alpha"} or (
            key == "p" and name != "shannon_entropy"
        ):
            native.append(value)
            continue
        if key == "r" and len(value) != BLOCH_COORDINATES:
            message = "r must contain exactly 3 floats"
            raise ValueError(message)
        values = value
        kind = real if key in {"p", "r", "normals"} else entry
        if key == "paulis":
            kind, values = ct.c_int32, ["IXYZ".find(c) if c in "IXYZ" else 4 for c in value]
        array = pack(values, kind)
        native.append(array)
        if key != "r":
            native.append(len(array))
    return native


def make(name: str, parameters: str, result: str, work: int, suffix: str) -> Callable:
    """Build a signature-checked adapter with private output, work and detail buffers."""
    annotations = {"d": int, "n_qubits": int, "channel": QubitChannel | int, "paulis": str}
    annotations.update(
        alpha=float,
        p=float if "channel" in parameters or "d p" in parameters else Sequence[float],
        r=Sequence[float],
        normals=Sequence[float],
    )
    returns = {
        "scalar": float,
        "vector": tuple[float, ...],
        "matrix": tuple[complex, ...],
        "operators": tuple[tuple[complex, ...], ...],
    }
    param = inspect.Parameter
    params = [
        param(k, param.POSITIONAL_OR_KEYWORD, annotation=annotations.get(k, Sequence[complex]))
        for k in parameters.split()
    ]
    signature = inspect.Signature(params, return_annotation=returns[result])
    entry, real = (ComplexF32, ct.c_float) if suffix else (Complex, ct.c_double)

    def invoke(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs).arguments
        n, size, out_size = capacities(name, bound, work)
        native = arguments(name, bound, entry, real)
        output = ((real if result == "vector" else entry) * out_size)()
        if result != "scalar":
            native.append(output)
            if name != "bloch_vector":
                native.append(len(output))
        if work:
            scratch = (entry * (work * size))()
            native.extend((scratch, len(scratch)))
        scalar, count, detail = real(), ct.c_size_t(), Detail()
        if result in {"scalar", "operators"}:
            native.append(ct.byref(scalar if result == "scalar" else count))
        check(getattr(LIB, "rm_qinfo_" + name + suffix)(*native, ct.byref(detail)), detail)
        if result == "scalar":
            return scalar.value
        if result == "vector":
            return tuple(output)
        values = tuple(complex(z.re, z.im) for z in output)
        if result == "operators":
            block = n * n if name == "kraus_from_choi" else 4
            return tuple(values[i * block : (i + 1) * block] for i in range(count.value))
        return values

    invoke.__name__ = invoke.__qualname__ = name + suffix
    invoke.__doc__ = f"Compute {name}; row-major matrices, entropies in bits."
    invoke.__signature__ = signature
    invoke.__annotations__ = {**{p.name: p.annotation for p in params}, "return": returns[result]}
    return invoke


EXPORTS = {
    name + suffix: make(name, params, result, work, suffix)
    for name, params, result, work in FUNCTIONS
    for suffix in ("", "_f32")
}
