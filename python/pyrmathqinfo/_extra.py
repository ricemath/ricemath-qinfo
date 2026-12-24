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


def storage(name: str, bound: dict) -> tuple[int, int]:
    """Return the output and work lengths; a bad dimension gives 0 for native validation."""
    sides = {"d": ("d",), "da": ("da", "db"), "dims": ()}
    if "dims" in bound:
        dims = bound["dims"]
        n = math.prod(dims) if all(1 <= v <= MAX_DIM for v in dims) and dims else 0
        n = n if n <= MAX_DIM else 0
        return n * n, 0
    key = "da" if "da" in bound else "d"
    n = _side(bound, sides[key]) if key in bound else 0
    if name in {"ccnr_norm", "conditional_entropy", "mutual_information"}:
        return 0, 4 * n * n + 4
    if name == "realign":
        return n * n + 1, 0
    if name == "jensen_shannon_divergence":
        return 0, 4 * n * n + 4
    if name == "gell_mann_vector":
        return max(n * n - 1, 0), 0
    if name == "density_from_gell_mann":
        return n * n, 0
    if name in {"choi_from_superoperator", "superoperator_from_choi"}:
        return (n**4, 0) if n and n * n <= MAX_DIM else (0, 0)
    if name == "complementary_channel":
        blocks = _blocks(bound, "kraus")
        return blocks * blocks, blocks * n * n
    if name == "stinespring_from_kraus":
        return len(bound["kraus"]), 0
    if name == "kraus_from_stinespring":
        count = bound["n"]
        return (count * n * n, 0) if 1 <= count <= MAX_DIM else (0, 0)
    if name in {"generalized_amplitude_damping_kraus", "pauli_channel_kraus"}:
        return KRAUS_OPERATORS * OPERATOR_SIZE, 0
    return 0, 0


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
    counted = name in {
        "complementary_channel",
        "stinespring_from_kraus",
        "partial_trace_multi",
        "pauli_channel_kraus",
        "generalized_amplitude_damping_kraus",
    }

    def invoke(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs).arguments
        native = []
        for key, value in bound.items():
            kind = kinds[key]
            if kind in {"n", "x"}:
                native.append(value)
            else:
                array = pack(value, array_kinds[kind])
                native.extend((array, len(array)))
        out_size, work_size = storage(name, bound)
        out = ((real if result == "vector" else entry) * out_size)()
        if result != "scalar":
            native.extend((out, len(out)))
        if work_size:
            work = (entry * work_size)()
            native.extend((work, len(work)))
        scalar, count, detail = real(), ct.c_size_t(), Detail()
        if counted:
            native.append(ct.byref(count))
        elif result == "scalar":
            native.append(ct.byref(scalar))
        check(getattr(LIB, "rm_qinfo_" + name + suffix)(*native, ct.byref(detail)), detail)
        if result == "scalar":
            return scalar.value
        if result == "vector":
            return tuple(out)
        values = tuple(complex(z.re, z.im) for z in out)
        if result == "operators":
            return tuple(
                values[i * OPERATOR_SIZE : (i + 1) * OPERATOR_SIZE] for i in range(count.value)
            )
        if name in {"complementary_channel", "partial_trace_multi"}:
            return values[: count.value**2]
        return values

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
