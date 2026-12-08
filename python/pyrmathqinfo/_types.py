# Copyright (c) 2026 Kevin J. Rice
"""Result types that the pyo3 module builds without loading the C library."""

from dataclasses import dataclass


@dataclass(frozen=True)
class Eigen:
    """Eigenvalues and row-major eigenvector columns (d values, d * d vector entries)."""

    values: tuple[float, ...]
    vectors: tuple[complex, ...]

    def __post_init__(self) -> None:
        if len(self.vectors) != len(self.values) ** 2:
            message = "Eigen needs d * d vector entries for d values"
            raise ValueError(message)
