# Copyright (c) 2026 Kevin J. Rice
"""Quantum-information routines over the stateless ricemath C library."""

from ._bind import EXPORTS, Eigen, Subsystem
from ._measures import EXPORTS as MEASURES
from ._measures import QubitChannel
from ._native import LIB, InvalidInputError, LibraryNotFoundError, NoValueError, QinfoError

__version__ = LIB.rm_qinfo_version().decode()
globals().update(EXPORTS)
globals().update(MEASURES)
__all__ = list(EXPORTS) + list(MEASURES) + ["QubitChannel"]
__all__ += [
    c.__name__
    for c in (Eigen, Subsystem, InvalidInputError, LibraryNotFoundError, NoValueError, QinfoError)
]
__all__ += ["__version__"]
