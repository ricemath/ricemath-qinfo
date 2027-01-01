# Copyright (c) 2026 Kevin J. Rice
"""Quantum-information routines over the stateless ricemath C library."""

from importlib import import_module
from types import ModuleType

from ._bind import EXPORTS, Eigen, Subsystem
from ._extra import EXPORTS as EXTRA
from ._measures import EXPORTS as MEASURES
from ._measures import QubitChannel
from ._native import (
    LIB,
    InvalidInputError,
    LibraryNotFoundError,
    NoValueError,
    QinfoError,
)
from ._number_forms import _install

ERRORS = (InvalidInputError, LibraryNotFoundError, NoValueError, QinfoError)


def _compiled_module() -> ModuleType | None:
    """Return the pyo3 module of the wheel, or None when the package has no compiled module.

    The pyo3 module raises the error classes of the ctypes layer, so one class
    hierarchy holds for every public function.
    """
    try:
        module = import_module("._native_pyo3", __name__)
    except ImportError:
        return None
    for error in ERRORS:
        setattr(module, error.__name__, error)
    return module


__version__ = LIB.rm_qinfo_version().decode()
globals().update(EXPORTS)
globals().update(MEASURES)
globals().update(EXTRA)
NATIVE_PYO3 = _compiled_module()
if NATIVE_PYO3 is not None:
    # The pyo3 function replaces the ctypes function of each name that it has.
    globals().update(
        {
            name: getattr(NATIVE_PYO3, name)
            for name in [*EXPORTS, *MEASURES, *EXTRA]
            if hasattr(NATIVE_PYO3, name)
        },
    )
__all__ = list(EXPORTS) + list(MEASURES) + list(EXTRA) + ["QubitChannel"]
__all__ += [c.__name__ for c in (Eigen, Subsystem, *ERRORS)]
__all__ += ["__version__"]

_install(globals())
