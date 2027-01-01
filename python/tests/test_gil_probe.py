# Copyright (c) 2026 Kevin J. Rice
"""The compiled module says gil_used = false: importing it does not turn the lock on."""

import subprocess
import sys
import sysconfig
from pathlib import Path

import pytest


def same(pair: tuple[bool, bool]) -> bool:
    """Return True when the import did not change the lock."""
    return pair[0] == pair[1]


def probe() -> tuple[bool, bool]:
    """Run the probe in a fresh process."""
    done = subprocess.run(
        ["/usr/bin/env", sys.executable, "python/tests/gil_probe.py"],
        cwd=Path(__file__).resolve().parents[2],
        capture_output=True,
        text=True,
        check=True,
    )
    before, after = (word == "True" for word in done.stdout.split())
    return before, after


def test_import_keeps_gil_state() -> None:
    """The import leaves the lock as it was."""
    before, after = probe()
    if not (same((before, after))):
        pytest.fail("check failed: 30")
    if sysconfig.get_config_var("Py_GIL_DISABLED") and (before, after) != (False, False):
        pytest.fail("check failed: 32")


def test_compare_finds_a_wrong_pair() -> None:
    """A pair with a changed lock is found."""
    if same((False, True)):
        pytest.fail("check failed: 37")
    if not (same((True, True))):
        pytest.fail("check failed: 38")
