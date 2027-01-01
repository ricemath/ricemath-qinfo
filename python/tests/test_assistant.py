# Copyright (c) 2026 Kevin J. Rice
"""Check that the package has assistant.json and that it equals docs/assistant/functions.json."""

import importlib.resources
import json
from pathlib import Path

import pyrmathqinfo
import pytest

ROOT = Path(__file__).resolve().parents[2]


def test_package_has_assistant_json() -> None:
    """The installed package opens assistant.json, equal to the docs copy, with each function."""
    text = importlib.resources.files("pyrmathqinfo").joinpath("assistant.json").read_text("utf-8")
    entries = {e["function"] for e in json.loads(text)["functions"]}
    if text != (ROOT / "docs/assistant/functions.json").read_text("utf-8"):
        pytest.fail("check failed: 21")
    plain = {n for n in vars(pyrmathqinfo)["__all__"] if n.islower() and not n.endswith("_f32")}
    if not (plain - {"__version__"} <= entries):
        pytest.fail("check failed: 27")
