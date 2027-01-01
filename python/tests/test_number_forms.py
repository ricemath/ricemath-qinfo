# Copyright (c) 2026 Kevin J. Rice
"""Given the shared form index, verify Python dispatch and checked conversions."""

import csv
import inspect
import os
import struct
import subprocess
import sys
from fractions import Fraction
from pathlib import Path

import pyrmathqinfo as q
import pytest

ROOT = Path(__file__).resolve().parents[2]


def test_rounded_integer_is_refused() -> None:
    """Given an unrepresentable integer, when a rounded form runs, then it fails."""
    with pytest.raises(ValueError, match="represent"):
        q.renyi_entropy(2, 2**53 + 1, (0.5, 0, 0, 0.5))


def test_fraction_and_mixed_inputs() -> None:
    """Given exact and mixed real inputs, when called, then checked f64 results agree."""
    assert q.pauli_channel_kraus(Fraction(1, 4), Fraction(1, 8), Fraction(1, 8)) == (
        q.pauli_channel_kraus(0.25, 0.125, 0.125)
    )
    assert q.pauli_channel_kraus(0, 0.0, Fraction(1, 4)) == (q.pauli_channel_kraus(0.0, 0.0, 0.25))
    with pytest.raises(ValueError, match="represent"):
        q.pauli_channel_kraus(2**53 + 1, 0.0, 0.0)
    with pytest.raises(ZeroDivisionError):
        q.renyi_entropy(2, Fraction(1, 0), (0.5, 0, 0, 0.5))


@pytest.mark.parametrize("value", [True, False])
def test_bool_is_refused(value: bool) -> None:
    """Given a bool in a real parameter, when called, then it is refused."""
    with pytest.raises(TypeError, match="bool"):
        q.renyi_entropy(2, value, (0.5, 0, 0, 0.5))
    with pytest.raises(TypeError, match="bool"):
        q.shannon_entropy([value, 0.0])


def test_numpy_dispatch() -> None:
    """Given float32 real inputs, when called, then the explicit f32 bits agree."""
    np = pytest.importorskip("numpy")
    a = np.float32(0.1)
    assert q.pauli_channel_kraus(a, a, a) == q.pauli_channel_kraus_f32(a, a, a)
    p = np.array([0.1, 0.2, 0.7], dtype=np.float32)
    assert struct.pack("d", q.shannon_entropy(p)) == struct.pack("d", q.shannon_entropy_f32(p))
    with np.errstate(over="ignore"), pytest.raises(ValueError):
        q.pauli_channel_kraus(np.float32(1e39), a, a)


def test_import_does_not_load_numpy() -> None:
    """Given an interpreter without numpy loaded, when imported, then it stays unloaded."""
    subprocess.run(
        [
            sys.executable,
            "-c",
            "import pyrmathqinfo; import sys; assert 'numpy' not in sys.modules",
        ],
        env=os.environ.copy(),
        check=True,
        timeout=10,
    )


def test_generated_coverage() -> None:
    """Given the index, when coverage runs, then every form is bound or explained."""
    from pyrmathqinfo._number_forms import FORMS

    with (ROOT / "docs/number-forms.tsv").open() as file:
        rows = list(csv.DictReader(file, delimiter="\t"))
    page = (ROOT / "python/README.md").read_text()
    for row in rows:
        name = row["function"]
        if row["f64"] == "-" or name.endswith("_batch"):
            assert name in page
            continue
        assert name in FORMS
        assert callable(getattr(q, name))
        if row["f32"] != "-":
            assert callable(getattr(q, name + "_f32"))
        assert FORMS[name][2] == row["ratio"]
    signature = inspect.signature(q.renyi_entropy)
    assert "Fraction" in str(signature.parameters["alpha"].annotation)
