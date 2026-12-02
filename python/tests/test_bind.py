"""Tests for the ctypes package."""
import ricemath_qinfo as q


def test_public_api():
    assert callable(q.partial_trace)
