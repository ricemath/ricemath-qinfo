# Copyright (c) 2026 Kevin J. Rice
"""Check that the package carries assistant.json and that it equals docs/assistant/functions.json."""

import importlib.resources
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def test_package_has_assistant_json() -> None:
    """The installed package opens assistant.json and each function has an entry."""
    import pyrmathqinfo  # noqa: PLC0415

    text = importlib.resources.files("pyrmathqinfo").joinpath("assistant.json").read_text("utf-8")
    entries = {e["function"] for e in json.loads(text)["functions"]}
    assert text == (ROOT / "docs/assistant/functions.json").read_text("utf-8")
    assert {n for n in pyrmathqinfo.__all__ if n[0].islower() and not n.endswith("_f32")} <= (
        entries | {"__version__"}
    )
