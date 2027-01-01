# Copyright (c) 2026 Kevin J. Rice
"""Given the shared form index, verify Python dispatch and checked conversions."""

import csv
import inspect
import os
import struct
import subprocess
import sys
from fractions import Fraction
from operator import itemgetter
from pathlib import Path

import pyrmathqinfo as q
import pytest
from pyrmathqinfo._number_forms import FORMS

ROOT = Path(__file__).resolve().parents[2]


def test_rounded_integer_is_refused() -> None:
    """Given an unrepresentable integer, when a rounded form runs, then it fails."""
    with pytest.raises(ValueError, match="represent"):
        q.renyi_entropy(2, 2**53 + 1, (0.5, 0, 0, 0.5))


def test_fraction_and_mixed_inputs() -> None:
    """Given exact and mixed real inputs, when called, then checked f64 results agree."""
    if q.pauli_channel_kraus(
        Fraction(1, 4),
        Fraction(1, 8),
        Fraction(1, 8),
    ) != q.pauli_channel_kraus(0.25, 0.125, 0.125):
        pytest.fail("number form check failed")
    if q.pauli_channel_kraus(0, 0.0, Fraction(1, 4)) != q.pauli_channel_kraus(0.0, 0.0, 0.25):
        pytest.fail("number form check failed")
    with pytest.raises(ValueError, match="represent"):
        q.pauli_channel_kraus(2**53 + 1, 0.0, 0.0)
    with pytest.raises(ZeroDivisionError):
        q.renyi_entropy(2, Fraction(1, 0), (0.5, 0, 0, 0.5))


@pytest.mark.parametrize("value", [True, False])
def test_bool_is_refused(*, value: bool) -> None:
    """Given a bool in a real parameter, when called, then it is refused."""
    with pytest.raises(TypeError, match="bool"):
        q.renyi_entropy(2, value, (0.5, 0, 0, 0.5))
    with pytest.raises(TypeError, match="bool"):
        q.shannon_entropy([value, 0.0])


def test_numpy_dispatch() -> None:
    """Given float32 real inputs, when called, then the explicit f32 bits agree."""
    np = pytest.importorskip("numpy")
    a = np.float32(0.1)
    if q.pauli_channel_kraus(a, a, a) != q.pauli_channel_kraus_f32(a, a, a):
        pytest.fail("number form check failed")
    p = np.array([0.1, 0.2, 0.7], dtype=np.float32)
    if struct.pack("d", q.shannon_entropy(p)) != struct.pack("d", q.shannon_entropy_f32(p)):
        pytest.fail("number form check failed")
    with np.errstate(over="ignore"), pytest.raises(ValueError, match=r"finite|range|probabil"):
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
    with (ROOT / "docs/number-forms.tsv").open() as file:
        rows = list(csv.DictReader(file, delimiter="\t"))
    page = (ROOT / "python/README.md").read_text()
    for row in rows:
        name = row["function"]
        if row["f64"] == "-" or name.endswith("_batch"):
            if name not in page:
                pytest.fail("number form check failed")
            continue
        if name not in FORMS:
            pytest.fail("number form check failed")
        if not (callable(getattr(q, name))):
            pytest.fail("number form check failed")
        if row["f32"] != "-" and not (callable(getattr(q, name + "_f32"))):
            pytest.fail("number form check failed")
        if FORMS[name][2] != row["ratio"]:
            pytest.fail("number form check failed")
    signature = inspect.signature(q.renyi_entropy)
    if "Fraction" not in str(signature.parameters["alpha"].annotation):
        pytest.fail("number form check failed")


def _split(text: str) -> list[str]:
    """Split Rust example arguments only at the outer nesting level."""
    parts, start, depth = [], 0, 0
    for at, char in enumerate(text):
        depth += (char in "([") - (char in ")]")
        if char == "," and depth == 0:
            parts.append(text[start:at].strip())
            start = at + 1
    return [*parts, text[start:].strip()]


def _value(text: str) -> object:
    """Decode only the constructors and numeric literals used in the index examples."""
    if text.startswith("&["):
        inner = text[2:-1]
        if ";" in inner:
            value, count = inner.split(";")
            return [_value(value)] * int(count)
        return [_value(value) for value in _split(inner)]
    fixed = {"Complex::one()": complex(1), "Complex::zero()": complex(0)}
    if text in fixed:
        return fixed[text]
    if text.startswith("Complex::real("):
        return complex(float(text[len("Complex::real(") : -1]))
    if text == "QubitChannel::BitFlip":
        return q.QubitChannel.BIT_FLIP
    return float(text) if "." in text else int(text)


def _rows() -> list[dict]:
    """Read every available ratio form directly from the shared table."""
    with (ROOT / "docs/number-forms.tsv").open() as file:
        return [row for row in csv.DictReader(file, delimiter="\t") if row["ratio"] != "-"]


@pytest.mark.parametrize("row", _rows(), ids=itemgetter("function"))
@pytest.mark.parametrize("form", ["float", "ratio", "integer", "f32"])
def test_each_index_example(row: dict, form: str) -> None:
    """Given each listed example and form, when called, then its native result agrees."""
    name = row["function"]
    args = [_value(v) for v in _split(row["example"]) if not v.startswith("&mut ")]
    scalar, arrays, _ = FORMS[name]
    bound = inspect.signature(getattr(q, name)).bind(*args)
    converter = float
    if form == "ratio":
        converter = Fraction
    elif form == "integer":
        converter = int
    elif form == "f32":
        converter = pytest.importorskip("numpy").float32
    for key in scalar:
        bound.arguments[key] = converter(bound.arguments[key])
    for key in arrays:
        bound.arguments[key] = [converter(v) for v in bound.arguments[key]]
    if form == "integer" and name == "shannon_entropy":
        bound.arguments["p"] = [1, 0]
    plain = bound.arguments.copy()
    for key in scalar:
        plain[key] = float(plain[key])
    for key in arrays:
        plain[key] = [float(v) for v in plain[key]]
    native = (
        getattr(q, name + "_f32")
        if form == "f32"
        else (getattr(q, name).__dict__["_number_backend"])
    )
    if getattr(q, name)(**bound.arguments) != native(**plain):
        pytest.fail("number form check failed")


@pytest.mark.parametrize("row", _rows(), ids=itemgetter("function"))
def test_every_rounded_form_refuses_large_integer(row: dict) -> None:
    """Given each rounded form, when a real input is 2^53+1, then conversion fails."""
    name = row["function"]
    args = [_value(v) for v in _split(row["example"]) if not v.startswith("&mut ")]
    bound = inspect.signature(getattr(q, name)).bind(*args)
    scalars, arrays, _ = FORMS[name]
    if scalars:
        bound.arguments[scalars[0]] = 2**53 + 1
    else:
        bound.arguments[arrays[0]][0] = 2**53 + 1
    with pytest.raises(ValueError, match="represent"):
        getattr(q, name)(**bound.arguments)


def test_unavailable_fixed_array_ratio() -> None:
    """Given a fixed array without a listed ratio form, when passed a Fraction, then it fails."""
    with pytest.raises(TypeError, match="no ratio form"):
        q.__dict__["density_from_bloch"]([Fraction(0), Fraction(0), Fraction(1)])
