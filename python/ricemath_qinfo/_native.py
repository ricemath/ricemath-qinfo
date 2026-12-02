# Copyright (c) 2026 Kevin J. Rice
"""C ABI types, prototypes, loading, and per-call errors."""

from __future__ import annotations

import ctypes as ct
import os
import sys
from pathlib import Path


class Complex(ct.Structure):
    """Row-major complex entry."""

    _fields_ = [("re", ct.c_double), ("im", ct.c_double)]


class ComplexF32(ct.Structure):
    """Single-precision complex entry."""

    _fields_ = [("re", ct.c_float), ("im", ct.c_float)]


class Detail(ct.Structure):
    """Caller-owned error details; never shared by active calls."""

    _fields_ = (
        [("code", ct.c_int32), ("set", ct.c_uint32)]
        + [(name, ct.c_uint64) for name in ("expected", "found", "index")]
        + [
            ("expected_value", ct.c_double),
            ("found_value", ct.c_double),
            ("field", ct.c_char * 32),
            ("reason", ct.c_char * 128),
        ]
    )


class LibraryNotFoundError(OSError):
    """The selected shared library could not be loaded."""


class QinfoError(Exception):
    """Native failure with the argument position and core explanation."""

    def __init__(self, code: int, detail: Detail) -> None:
        self.code, self.kind, self.position = code, code & 255, (code >> 8) - 1
        self.kind_name = LIB.rm_qinfo_error_kind_name(self.kind).decode()
        self.field, self.reason = detail.field.decode(), detail.reason.decode()
        super().__init__(f"{self.kind_name}: {self.field}: {self.reason} (code {code})")


class InvalidInputError(QinfoError, ValueError):
    """Invalid native input (kind 1)."""


class NoValueError(QinfoError, ArithmeticError):
    """The requested value does not exist (kind 2)."""


PROTOTYPES = dict(
    item.split(":")
    for item in [
        "hermitian_eigenvalues:zCzRzCzE",
        "hermitian_eigen:zCzRzCzCzE",
        "psd_sqrt:zCzCzCzE",
        "density_from_ket:zCzCzE",
        "purity:zCzRE",
        "kron:zCzzCzCzE",
        "partial_trace:zziCzCzE",
        "partial_transpose:zziCzCzE",
        "negativity:zzCzCzRE",
        "log_negativity:zzCzCzRE",
        "shannon_entropy:RzRE",
        "von_neumann_entropy:zCzCzRE",
        "renyi_entropy:zrCzCzRE",
        "relative_entropy:zCzCzCzRE",
        "fidelity:zCzCzCzRE",
        "trace_distance:zCzCzCzRE",
        "bures_distance:zCzCzCzRE",
        "concurrence:CzCzRE",
        "entanglement_of_formation:CzCzRE",
        "bloch_vector:CzRE",
        "density_from_bloch:RCzE",
        "pauli_expectation:IzCzRE",
        "qubit_channel_kraus:irCzZE",
        "apply_kraus:zCzCzCzCzE",
        "depolarize:zrCzCzE",
        "choi_from_kraus:zCzCzE",
        "superoperator_from_kraus:zCzCzE",
        "ptm_from_kraus:zCzRzCzE",
        "kraus_from_choi:zCzCzCzZE",
        "haar_state:zRzCzE",
        "haar_unitary:zRzCzE",
    ]
)


def load() -> ct.CDLL:
    """Load the override, or the repository release library, and declare every ABI."""
    filename = {"darwin": "libricemath_qinfo_capi.dylib", "win32": "ricemath_qinfo_capi.dll"}
    root = Path(__file__).resolve().parents[2] / "target/release"
    fallback = root / filename.get(sys.platform, "libricemath_qinfo_capi.so")
    override = os.environ.get("RICEMATH_QINFO_LIB")
    try:
        library = ct.CDLL(str(override or fallback))
    except OSError as exc:
        message = f"RICEMATH_QINFO_LIB={override!r}; repository library: {fallback}: {exc}"
        raise LibraryNotFoundError(message) from exc
    for suffix, real, entry in (("", ct.c_double, Complex), ("_f32", ct.c_float, ComplexF32)):
        types = {"z": ct.c_size_t, "i": ct.c_int32, "r": real, "c": entry, "e": Detail}
        types.update({key.upper(): ct.POINTER(value) for key, value in tuple(types.items())})
        for name, arguments in PROTOTYPES.items():
            function = getattr(library, "rm_qinfo_" + name + suffix)
            function.argtypes, function.restype = [types[key] for key in arguments], ct.c_int32
    for name, arguments, result in (
        ("error_kind", [ct.c_int32], ct.c_int32),
        ("error_kind_name", [ct.c_int32], ct.c_char_p),
        ("version", [], ct.c_char_p),
    ):
        function = getattr(library, "rm_qinfo_" + name)
        function.argtypes, function.restype = arguments, result
    return library


LIB = load()


def check(code: int, detail: Detail) -> None:
    """Raise the appropriate exception using only this call's details."""
    if code:
        raise {1: InvalidInputError, 2: NoValueError}.get(code & 255, QinfoError)(code, detail)
