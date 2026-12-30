# Copyright (c) 2026 Kevin J. Rice
"""Adapters for the channel, entanglement, entropy, distance and representation routines."""

import ctypes as ct
import inspect
import math
from collections.abc import Callable, Sequence

from ._bind import MAX_DIM, pack
from ._native import LIB, Complex, ComplexF32, Detail, check

# Input kinds: n = size_t, x = real number, C = complex sequence, R = real sequence,
# Z = size_t sequence, I = int32 sequence.
# Result kinds: scalar, vector (real), matrix (complex), operators (blocks of 4).
FUNCTIONS = (
    ("average_gate_fidelity", "n:d C:kraus C:target", "scalar"),
    ("process_fidelity", "n:d C:kraus C:target", "scalar"),
    ("ccnr_norm", "n:da n:db C:rho", "scalar"),
    ("realign", "n:da n:db C:rho", "matrix"),
    ("choi_from_superoperator", "n:d C:superop", "matrix"),
    ("superoperator_from_choi", "n:d C:choi", "matrix"),
    ("trace_preserving_defect", "n:d C:choi", "scalar"),
    ("unital_defect", "n:d C:choi", "scalar"),
    ("complementary_channel", "n:d C:kraus C:rho", "matrix"),
    ("stinespring_from_kraus", "n:d C:kraus", "matrix"),
    ("kraus_from_stinespring", "n:d n:n C:v", "matrix"),
    ("concurrence_pure", "C:psi", "scalar"),
    ("i_concurrence", "n:da n:db C:psi", "scalar"),
    ("conditional_entropy", "n:da n:db C:rho", "scalar"),
    ("mutual_information", "n:da n:db C:rho", "scalar"),
    ("density_from_gell_mann", "n:d R:r", "matrix"),
    ("gell_mann_vector", "n:d C:rho", "vector"),
    ("generalized_amplitude_damping_kraus", "x:gamma x:p", "operators"),
    ("pauli_channel_kraus", "x:px x:py x:pz", "operators"),
    ("hilbert_schmidt_distance", "n:d C:rho C:sigma", "scalar"),
    ("jensen_shannon_divergence", "n:d C:rho C:sigma", "scalar"),
    ("partial_trace_multi", "Z:dims I:keep C:rho", "matrix"),
    ("permute_subsystems", "Z:dims Z:perm C:rho", "matrix"),
)
OPERATOR_SIZE = 4
KRAUS_OPERATORS = 4


def _side(bound: dict, names: tuple[str, ...]) -> int:
    """Return the product of valid dimensions, or 0 so that native validation reports them."""
    size = 1
    for key in names:
        value = bound[key]
        if not 1 <= value <= MAX_DIM:
            return 0
        size *= value
    return size if size <= MAX_DIM else 0


def _blocks(bound: dict, key: str) -> int:
    """Return the number of d*d operator blocks in a sequence."""
    d = bound["d"]
    return len(bound[key]) // (d * d) if 1 <= d <= MAX_DIM else 0


def _dims_size(bound: dict) -> int:
    """Return the dimension of a composite system, or 0 when a part is invalid."""
    dims = bound["dims"]
    n = math.prod(dims) if dims and all(1 <= v <= MAX_DIM for v in dims) else 0
    return n if n <= MAX_DIM else 0


def _choi_size(bound: dict) -> int:
    """Return d^4 for a valid d with d^2 at most MAX_DIM, else 0."""
    n = _side(bound, ("d",))
    return n**4 if n and n * n <= MAX_DIM else 0


def _complementary(bound: dict) -> tuple[int, int]:
    """Return the output and work lengths of the complementary channel."""
    blocks, n = _blocks(bound, "kraus"), _side(bound, ("d",))
    return blocks * blocks, blocks * n * n


def _stinespring_out(bound: dict) -> int:
    """Return n d^2 for the inverse dilation, or 0 for an invalid environment size."""
    n = _side(bound, ("d",))
    return bound["n"] * n * n if 1 <= bound["n"] <= MAX_DIM else 0


def _pair(bound: dict) -> int:
    """Return the size of a bipartite system."""
    return _side(bound, ("da", "db"))


COUNTED = {
    "complementary_channel",
    "stinespring_from_kraus",
    "partial_trace_multi",
    "pauli_channel_kraus",
    "generalized_amplitude_damping_kraus",
}
FIXED = KRAUS_OPERATORS * OPERATOR_SIZE
# Each entry gives (output length, work length) from the bound arguments.
STORAGE = {
    "ccnr_norm": lambda b: (0, 8 * _pair(b) ** 2 + 64),
    "conditional_entropy": lambda b: (0, 8 * _pair(b) ** 2 + 64),
    "mutual_information": lambda b: (0, 8 * _pair(b) ** 2 + 64),
    "realign": lambda b: (_pair(b) ** 2, 0),
    "jensen_shannon_divergence": lambda b: (0, 8 * _side(b, ("d",)) ** 2 + 64),
    "gell_mann_vector": lambda b: (max(_side(b, ("d",)) ** 2 - 1, 0), 0),
    "density_from_gell_mann": lambda b: (_side(b, ("d",)) ** 2, 0),
    "choi_from_superoperator": lambda b: (_choi_size(b), 0),
    "superoperator_from_choi": lambda b: (_choi_size(b), 0),
    "complementary_channel": _complementary,
    "stinespring_from_kraus": lambda b: (len(b["kraus"]), 0),
    "kraus_from_stinespring": lambda b: (_stinespring_out(b), 0),
    "generalized_amplitude_damping_kraus": lambda _: (FIXED, 0),
    "pauli_channel_kraus": lambda _: (FIXED, 0),
    "partial_trace_multi": lambda b: (_dims_size(b) ** 2, 0),
    "permute_subsystems": lambda b: (_dims_size(b) ** 2, 0),
}


def storage(name: str, bound: dict) -> tuple[int, int]:
    """Return the output and work lengths; a bad dimension gives 0 for native validation."""
    return STORAGE.get(name, lambda _: (0, 0))(bound)


def native_inputs(bound: dict, kinds: dict, array_kinds: dict) -> list:
    """Pack the inputs in ABI order."""
    native = []
    for key, value in bound.items():
        if kinds[key] in {"n", "x"}:
            native.append(value)
        else:
            array = pack(value, array_kinds[kinds[key]])
            native.extend((array, len(array)))
    return native


def unpack(name: str, result: str, out: ct.Array, count: int) -> tuple:
    """Convert the output buffer to Python values."""
    if result == "vector":
        return tuple(out)
    values = tuple(complex(z.re, z.im) for z in out)
    if result == "operators":
        return tuple(values[i * OPERATOR_SIZE : (i + 1) * OPERATOR_SIZE] for i in range(count))
    if name in {"complementary_channel", "partial_trace_multi"}:
        return values[: count**2]
    return values


def make(name: str, parameters: str, result: str, suffix: str) -> Callable:
    """Build a signature-checked adapter with private output, work and detail buffers."""
    kinds = dict(item.split(":")[::-1] for item in parameters.split())
    annotations = {"n": int, "x": float, "R": Sequence[float], "Z": Sequence[int]}
    annotations["I"] = Sequence[int]
    param = inspect.Parameter
    params = [
        param(key, param.POSITIONAL_OR_KEYWORD, annotation=annotations.get(kind, Sequence[complex]))
        for key, kind in kinds.items()
    ]
    returns = {
        "scalar": float,
        "vector": tuple[float, ...],
        "matrix": tuple[complex, ...],
        "operators": tuple[tuple[complex, ...], ...],
    }
    signature = inspect.Signature(params, return_annotation=returns[result])
    entry, real = (ComplexF32, ct.c_float) if suffix else (Complex, ct.c_double)
    array_kinds = {"C": entry, "R": real, "Z": ct.c_size_t, "I": ct.c_int32}
    counted = name in COUNTED

    def invoke(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs).arguments
        native = native_inputs(bound, kinds, array_kinds)
        out_size, work_size = storage(name, bound)
        out = ((real if result == "vector" else entry) * out_size)()
        if result != "scalar":
            native.extend((out, len(out)))
        if work_size:
            work = (entry * work_size)()
            native.extend((work, len(work)))
        scalar, count, detail = real(), ct.c_size_t(), Detail()
        if counted or result == "scalar":
            native.append(ct.byref(scalar if result == "scalar" else count))
        check(getattr(LIB, "rm_qinfo_" + name + suffix)(*native, ct.byref(detail)), detail)
        if result == "scalar":
            return scalar.value
        return unpack(name, result, out, count.value)

    invoke.__name__ = invoke.__qualname__ = name + suffix
    invoke.__doc__ = f"Compute {name}; row-major matrices, entropies in bits."
    invoke.__signature__ = signature
    invoke.__annotations__ = {**{p.name: p.annotation for p in params}, "return": returns[result]}
    return invoke


EXPORTS = {
    name + suffix: make(name, params, result, suffix)
    for name, params, result in FUNCTIONS
    for suffix in ("", "_f32")
}
