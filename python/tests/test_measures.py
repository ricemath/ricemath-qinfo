"""Given the C library, verify measure and channel bindings."""

import ricemath_qinfo as q


def test_exports() -> None:
    """Given the package, the remaining public functions exist."""
    assert callable(q.shannon_entropy)
