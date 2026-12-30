"""The compiled module says gil_used = false: importing it does not turn the lock on."""

import subprocess
import sys
import sysconfig
from pathlib import Path

PROBE = Path(__file__).with_name("gil_probe.py")


def same(pair: tuple[bool, bool]) -> bool:
    """Return True when the import did not change the lock."""
    return pair[0] == pair[1]


def probe() -> tuple[bool, bool]:
    """Run the probe in a fresh process."""
    done = subprocess.run(
        ["/usr/bin/env", sys.executable, "gil_probe.py"],
        cwd=PROBE.parent,
        capture_output=True,
        text=True,
        check=True,
    )
    before, after = (word == "True" for word in done.stdout.split())
    return before, after


def test_import_keeps_gil_state() -> None:
    """The import leaves the lock as it was."""
    before, after = probe()
    assert same((before, after))
    if sysconfig.get_config_var("Py_GIL_DISABLED"):
        assert (before, after) == (False, False)


def test_compare_finds_a_wrong_pair() -> None:
    """A pair with a changed lock is found."""
    assert not same((False, True))
    assert same((True, True))
