# Copyright (c) 2026 Kevin J. Rice
"""Print the state of the GIL before and after the import of the package, in a fresh process.

Usage: python gil_probe.py. Output: two words, `True` or `False`, on one line.
"""

import importlib
import sys


def enabled() -> bool:
    """Return True when the lock is on (a Python before 3.13 always has it)."""
    return getattr(sys, "_is_gil_enabled", lambda: True)()


def main() -> None:
    """Read the GIL state, import the package, read it again."""
    before = enabled()
    importlib.import_module("pyrmathqinfo")
    sys.stdout.write(f"{before} {enabled()}\n")


if __name__ == "__main__":
    main()
