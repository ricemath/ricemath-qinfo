# Copyright (c) 2026 Kevin J. Rice
"""Result types that the pyo3 module builds without loading the C library."""

from dataclasses import dataclass


@dataclass(frozen=True)
class Eigen:
    """Eigenvalues and row-major eigenvector columns."""

    values: tuple[float, ...]
    vectors: tuple[complex, ...]
