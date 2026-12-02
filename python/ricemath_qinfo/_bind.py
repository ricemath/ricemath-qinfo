# Copyright (c) 2026 Kevin J. Rice
"""Table-driven Python adapters for eigen, state, composite, and PPT calls."""

from __future__ import annotations

import ctypes as ct
import inspect
from collections.abc import Callable, Sequence
from dataclasses import dataclass
from enum import IntEnum

from ._native import LIB, Complex, ComplexF32, Detail, check


class Subsystem(IntEnum):
    """Subsystem to retain or transpose."""

    A = 0
    B = 1


@dataclass(frozen=True)
class Eigen:
    """Eigenvalues and row-major eigenvector columns."""

    values: tuple[float, ...]
    vectors: tuple[complex, ...]


# Name, public input names, result kind, number of work matrices.
MAX_DIM = 64
FUNCTIONS = (
    ("hermitian_eigenvalues", "d a", "values", 1),
    ("hermitian_eigen", "d a", "eigen", 1),
    ("psd_sqrt", "d a", "matrix", 2),
    ("density_from_ket", "d ket", "matrix", 0),
    ("purity", "d rho", "scalar", 0),
    ("kron", "da a db b", "matrix", 0),
    ("partial_trace", "da db keep rho", "matrix", 0),
    ("partial_transpose", "da db which rho", "matrix", 0),
    ("negativity", "da db rho", "scalar", 2),
    ("log_negativity", "da db rho", "scalar", 2),
)


def pack(values: Sequence[complex | float], entry: type[ct.Structure]) -> ct.Array:
    """Pack a sequence, including an empty sequence, into valid native storage."""
    return (entry * len(values))(*(entry(complex(z).real, complex(z).imag) for z in values))


def make(name: str, parameters: str, result: str, work: int, suffix: str) -> Callable:
    """Create a signature-checked adapter with fresh storage for every call."""
    annotations = {
        "d": int,
        "da": int,
        "db": int,
        "keep": Subsystem | int,
        "which": Subsystem | int,
    }
    returns = {
        "scalar": float,
        "values": tuple[float, ...],
        "eigen": Eigen,
        "matrix": tuple[complex, ...],
    }
    signature = inspect.Signature(
        [
            inspect.Parameter(
                key,
                inspect.Parameter.POSITIONAL_OR_KEYWORD,
                annotation=annotations.get(key, Sequence[complex]),
            )
            for key in parameters.split()
        ],
        return_annotation=returns[result],
    )
    entry, real = (ComplexF32, ct.c_float) if suffix else (Complex, ct.c_double)

    def invoke(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs).arguments
        dimensions = [bound[key] for key in ("d", "da", "db") if key in bound]
        n = dimensions[0] if len(dimensions) == 1 else dimensions[0] * dimensions[1]
        valid = all(0 <= dim <= MAX_DIM for dim in dimensions) and n <= MAX_DIM
        n = n if valid else 0
        size = n * n
        if name == "partial_trace":
            size = bound["da" if bound["keep"] == 0 else "db"] ** 2 if valid else 0
        native = []
        for key in parameters.split():
            value = bound[key]
            if key in annotations:
                native.append(value)
            else:
                array = pack(value, entry)
                native.extend((array, len(array)))
        values, matrix = (real * (n if valid else 0))(), (entry * size)()
        if result in {"values", "eigen"}:
            native.extend((values, len(values)))
        if result in {"matrix", "eigen"}:
            native.extend((matrix, len(matrix)))
        if work:
            scratch = (entry * (work * n * n))()
            native.extend((scratch, len(scratch)))
        scalar, detail = real(), Detail()
        if result == "scalar":
            native.append(ct.byref(scalar))
        check(getattr(LIB, "rm_qinfo_" + name + suffix)(*native, ct.byref(detail)), detail)
        if result == "scalar":
            return scalar.value
        output = tuple(complex(z.re, z.im) for z in matrix)
        return {"values": tuple(values), "eigen": Eigen(tuple(values), output)}.get(result, output)

    invoke.__name__, invoke.__qualname__ = name + suffix, name + suffix
    invoke.__doc__ = (
        f"Compute {name.replace('_', ' ')}; matrices are row-major, dimension <= MAX_DIM."
    )
    invoke.__signature__ = signature
    invoke.__annotations__ = {p.name: p.annotation for p in signature.parameters.values()}
    invoke.__annotations__["return"] = returns[result]
    return invoke


EXPORTS = {
    name + suffix: make(name, params, result, work, suffix)
    for name, params, result, work in FUNCTIONS
    for suffix in ("", "_f32")
}
