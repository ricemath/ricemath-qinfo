# Copyright (c) 2026 Kevin J. Rice
"""Quantum-information routines over the stateless ricemath C library."""

from ._bind import EXPORTS, Eigen, Subsystem
from ._native import LIB, InvalidInputError, LibraryNotFoundError, NoValueError, QinfoError

__version__ = LIB.rm_qinfo_version().decode()
globals().update(EXPORTS)
__all__ = [
    "Eigen",
    "InvalidInputError",
    "LibraryNotFoundError",
    "NoValueError",
    "QinfoError",
    "Subsystem",
    "__version__",
    "density_from_ket",
    "density_from_ket_f32",
    "hermitian_eigen",
    "hermitian_eigen_f32",
    "hermitian_eigenvalues",
    "hermitian_eigenvalues_f32",
    "kron",
    "kron_f32",
    "log_negativity",
    "log_negativity_f32",
    "negativity",
    "negativity_f32",
    "partial_trace",
    "partial_trace_f32",
    "partial_transpose",
    "partial_transpose_f32",
    "psd_sqrt",
    "psd_sqrt_f32",
    "purity",
    "purity_f32",
]
