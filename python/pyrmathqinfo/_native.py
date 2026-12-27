# Copyright (c) 2026 Kevin J. Rice
"""C ABI types, prototypes, loading, and per-call errors."""

import ctypes as ct
import importlib.util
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
        + [(n, ct.c_uint64) for n in ("expected", "found", "index")]
        + [(n, ct.c_double) for n in ("expected_value", "found_value")]
        + [("field", ct.c_char * 32), ("reason", ct.c_char * 128)]
    )


class LibraryNotFoundError(OSError):
    """The selected shared library could not be loaded."""


class QinfoError(Exception):
    """Native failure with the argument position and core explanation."""

    # Set only when the ctypes path builds the error; the pyo3 path sets none of them.
    code: int
    kind: int
    position: int
    kind_name: str
    field: str
    reason: str

    def __init__(self, code: int | str, detail: Detail | None = None) -> None:
        if isinstance(code, str) or detail is None:
            # The pyo3 module gives the message and then sets the fields itself.
            super().__init__(code)
            return
        self.code, self.kind, self.position = code, code & 255, (code >> 8) - 1
        self.kind_name = LIB.rm_qinfo_error_kind_name(self.kind).decode()
        self.field, self.reason = detail.field.decode(), detail.reason.decode()
        super().__init__(f"{self.kind_name}: {self.field}: {self.reason} (code {code})")


class InvalidInputError(QinfoError, ValueError):
    """Invalid native input (kind 1)."""


class NoValueError(QinfoError, ArithmeticError):
    """The requested value does not exist (kind 2)."""


ABI_TABLE = """
hermitian_eigenvalues:zCzRzCzE hermitian_eigen:zCzRzCzCzE psd_sqrt:zCzCzCzE
density_from_ket:zCzCzE purity:zCzRE kron:zCzzCzCzE partial_trace:zziCzCzE
partial_transpose:zziCzCzE negativity:zzCzCzRE log_negativity:zzCzCzRE shannon_entropy:RzRE
von_neumann_entropy:zCzCzRE renyi_entropy:zrCzCzRE relative_entropy:zCzCzCzRE fidelity:zCzCzCzRE
trace_distance:zCzCzCzRE bures_distance:zCzCzCzRE concurrence:CzCzRE
entanglement_of_formation:CzCzRE bloch_vector:CzRE density_from_bloch:RCzE
pauli_expectation:IzCzRE qubit_channel_kraus:irCzZE apply_kraus:zCzCzCzCzE depolarize:zrCzCzE
choi_from_kraus:zCzCzE superoperator_from_kraus:zCzCzE ptm_from_kraus:zCzRzCzE
kraus_from_choi:zCzCzCzZE haar_state:zRzCzE haar_unitary:zRzCzE
average_gate_fidelity:zCzCzRE process_fidelity:zCzCzRE ccnr_norm:zzCzCzRE realign:zzCzCzE
choi_from_superoperator:zCzCzE superoperator_from_choi:zCzCzE trace_preserving_defect:zCzRE
unital_defect:zCzRE complementary_channel:zCzCzCzCzZE stinespring_from_kraus:zCzCzZE
kraus_from_stinespring:zzCzCzE concurrence_pure:CzRE i_concurrence:zzCzRE
conditional_entropy:zzCzCzRE mutual_information:zzCzCzRE density_from_gell_mann:zRzCzE
gell_mann_vector:zCzRzE generalized_amplitude_damping_kraus:rrCzZE pauli_channel_kraus:rrrCzZE
hilbert_schmidt_distance:zCzCzRE jensen_shannon_divergence:zCzCzCzRE
partial_trace_multi:ZzIzCzCzZE permute_subsystems:ZzZzCzCzE
"""
PROTOTYPES = dict(item.split(":") for item in ABI_TABLE.split())


def module_file() -> str | None:
    """Return the file of the pyo3 module, found without importing it, or None."""
    try:
        spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    except (ImportError, ValueError):
        return None
    return spec.origin if spec is not None else None


def load() -> ct.CDLL:
    """Load the override, the wheel library, the repository library or the pyo3 module file."""
    filename = {"darwin": "libricemath_qinfo_capi.dylib", "win32": "ricemath_qinfo_capi.dll"}
    name = filename.get(sys.platform, "libricemath_qinfo_capi.so")
    bundled = Path(__file__).resolve().parent / "_lib" / name
    fallback = Path(__file__).resolve().parents[2] / "target/release" / name
    override = os.environ.get("RICEMATH_QINFO_LIB")
    module = module_file()
    if override:
        path = override
    elif bundled.is_file():
        path = str(bundled)
    elif fallback.is_file() or module is None:
        path = str(fallback)
    else:
        # The source package has no separate C library: the module file exports the functions.
        path = module
    try:
        library = ct.CDLL(path)
    except OSError as exc:
        message = (
            f"RICEMATH_QINFO_LIB={override!r}; wheel library: {bundled}; "
            f"repository library: {fallback}; pyo3 module file: {module}: {exc}"
        )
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
