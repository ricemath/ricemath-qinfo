# Copyright (c) 2026 Kevin J. Rice
"""Table-driven Python adapters for eigen, state, composite, and PPT calls."""

import ctypes as ct
import inspect
from collections.abc import Callable, Sequence
from enum import IntEnum

from ._native import LIB, Complex, ComplexF32, Detail, check
from ._types import Eigen

Entry = type[Complex] | type[ComplexF32] | type[ct.c_double] | type[ct.c_float]
Real = type[ct.c_double] | type[ct.c_float]
Scalar = ct.c_double | ct.c_float


class Subsystem(IntEnum):
    """Subsystem to retain or transpose."""

    A = 0
    B = 1


# Results: v = eigenvalues, e = Eigen, m = matrix, r = real; final column is work matrices.
MAX_DIM = 64
FUNCTIONS = (
    ("hermitian_eigenvalues", "d a", "v", 1),
    ("hermitian_eigen", "d a", "e", 1),
    ("psd_sqrt", "d a", "m", 2),
    ("density_from_ket", "d ket", "m", 0),
    ("purity", "d rho", "r", 0),
    ("kron", "da a db b", "m", 0),
    ("partial_trace", "da db keep rho", "m", 0),
    ("partial_transpose", "da db which rho", "m", 0),
    ("negativity", "da db rho", "r", 2),
    ("log_negativity", "da db rho", "r", 2),
)


def pack(values: Sequence[complex | float], entry: Entry) -> ct.Array:
    """Pack a sequence, including an empty sequence, into valid native storage."""
    if issubclass(entry, ct.Structure):
        pairs = [entry(complex(z).real, complex(z).imag) for z in values]
        return (entry * len(values))(*pairs)
    return (entry * len(values))(*values)


DIMENSIONS = ("d", "da", "db")


def sizes(name: str, bound: dict) -> tuple[int, int]:
    """Return the side n and the output matrix size, both 0 for an invalid dimension."""
    dimensions = [bound[key] for key in DIMENSIONS if key in bound]
    n = dimensions[0] if len(dimensions) == 1 else dimensions[0] * dimensions[1]
    if not (all(0 <= dim <= MAX_DIM for dim in dimensions) and n <= MAX_DIM):
        return 0, 0
    if name == "partial_trace":
        return n, bound["da" if bound["keep"] == 0 else "db"] ** 2
    return n, n * n


def inputs(names: list[str], bound: dict, entry: Entry) -> list:
    """Return the native input arguments: integers as is, sequences as (array, length)."""
    native: list = []
    for key in names:
        if key in DIMENSIONS or key in {"keep", "which"}:
            native.append(bound[key])
        else:
            array = pack(bound[key], entry)
            native.extend((array, len(array)))
    return native


def outputs(result: str, n: int, size: int, work: int, kinds: tuple[Entry, Real]) -> tuple:
    """Return (output arguments, values, matrix, scalar) with fresh storage."""
    entry, real = kinds
    values, matrix, scalar = (real * n)(), (entry * size)(), real()
    native: list = []
    if result in {"v", "e"}:
        native.extend((values, len(values)))
    if result in {"m", "e"}:
        native.extend((matrix, len(matrix)))
    if work:
        scratch = (entry * (work * n * n))()
        native.extend((scratch, len(scratch)))
    if result == "r":
        native.append(ct.byref(scalar))
    return native, values, matrix, scalar


def convert(result: str, values: ct.Array, matrix: ct.Array, scalar: Scalar) -> object:
    """Convert the native outputs to the Python result."""
    output = tuple(complex(z.re, z.im) for z in matrix)
    if result == "v":
        return tuple(values)
    if result == "e":
        return Eigen(tuple(values), output)
    return scalar.value if result == "r" else output


def make(name: str, parameters: str, result: str, work: int, suffix: str) -> Callable:
    """Create a signature-checked adapter with fresh storage for every call."""
    annotations: dict[str, object] = dict.fromkeys(DIMENSIONS, int)
    annotations.update(keep=Subsystem | int, which=Subsystem | int)
    returns = {"r": float, "v": tuple[float, ...], "e": Eigen, "m": tuple[complex, ...]}
    param, names = inspect.Parameter, parameters.split()
    kind = param.POSITIONAL_OR_KEYWORD
    params = [param(k, kind, annotation=annotations.get(k, Sequence[complex])) for k in names]
    signature = inspect.Signature(params, return_annotation=returns[result])
    kinds = (ComplexF32, ct.c_float) if suffix else (Complex, ct.c_double)
    function = getattr(LIB, "rm_qinfo_" + name + suffix)

    def invoke(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs).arguments
        n, size = sizes(name, bound)
        extra, values, matrix, scalar = outputs(result, n, size, work, kinds)
        detail = Detail()
        check(function(*inputs(names, bound, kinds[0]), *extra, ct.byref(detail)), detail)
        return convert(result, values, matrix, scalar)

    invoke.__name__, invoke.__qualname__ = name + suffix, name + suffix
    invoke.__doc__ = f"Compute {name}; matrices are row-major, dimensions at most {MAX_DIM}."
    invoke.__signature__ = signature
    invoke.__annotations__ = {**{p.name: p.annotation for p in params}, "return": returns[result]}
    return invoke


EXPORTS = {
    name + suffix: make(name, params, result, work, suffix)
    for name, params, result, work in FUNCTIONS
    for suffix in ("", "_f32")
}
