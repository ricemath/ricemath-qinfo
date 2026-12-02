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
]
__all__ += list(EXPORTS)
