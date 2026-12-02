# Copyright (c) 2026 Kevin J. Rice

from collections.abc import Sequence
from typing import TypeAlias

from ._bind import Eigen as Eigen
from ._bind import Subsystem as Subsystem
from ._native import (
    InvalidInputError as InvalidInputError,
)
from ._native import (
    LibraryNotFoundError as LibraryNotFoundError,
)
from ._native import (
    NoValueError as NoValueError,
)
from ._native import (
    QinfoError as QinfoError,
)

_Matrix: TypeAlias = Sequence[complex]
_Subsystem: TypeAlias = Subsystem | int
__version__: str

def hermitian_eigenvalues(d: int, a: _Matrix) -> tuple[float, ...]: ...
def hermitian_eigenvalues_f32(d: int, a: _Matrix) -> tuple[float, ...]: ...
def hermitian_eigen(d: int, a: _Matrix) -> Eigen: ...
def hermitian_eigen_f32(d: int, a: _Matrix) -> Eigen: ...
def psd_sqrt(d: int, a: _Matrix) -> tuple[complex, ...]: ...
def psd_sqrt_f32(d: int, a: _Matrix) -> tuple[complex, ...]: ...
def density_from_ket(d: int, ket: _Matrix) -> tuple[complex, ...]: ...
def density_from_ket_f32(d: int, ket: _Matrix) -> tuple[complex, ...]: ...
def purity(d: int, rho: _Matrix) -> float: ...
def purity_f32(d: int, rho: _Matrix) -> float: ...
def kron(da: int, a: _Matrix, db: int, b: _Matrix) -> tuple[complex, ...]: ...
def kron_f32(
    da: int,
    a: _Matrix,
    db: int,
    b: _Matrix,
) -> tuple[complex, ...]: ...
def partial_trace(
    da: int,
    db: int,
    keep: _Subsystem,
    rho: _Matrix,
) -> tuple[complex, ...]: ...
def partial_trace_f32(
    da: int,
    db: int,
    keep: _Subsystem,
    rho: _Matrix,
) -> tuple[complex, ...]: ...
def partial_transpose(
    da: int,
    db: int,
    which: _Subsystem,
    rho: _Matrix,
) -> tuple[complex, ...]: ...
def partial_transpose_f32(
    da: int,
    db: int,
    which: _Subsystem,
    rho: _Matrix,
) -> tuple[complex, ...]: ...
def negativity(da: int, db: int, rho: _Matrix) -> float: ...
def negativity_f32(da: int, db: int, rho: _Matrix) -> float: ...
def log_negativity(da: int, db: int, rho: _Matrix) -> float: ...
def log_negativity_f32(da: int, db: int, rho: _Matrix) -> float: ...
