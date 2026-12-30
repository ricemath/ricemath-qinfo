"""Print the state of the GIL before and after the import of the package, in a fresh process.

Usage: python gil_probe.py. Output: two words, `True` or `False`, on one line.
"""

import sys


def main() -> None:
    """Read the GIL state, import the package, read it again."""
    before = sys._is_gil_enabled()  # noqa: SLF001
    import pyrmathqinfo  # noqa: F401, PLC0415

    after = sys._is_gil_enabled()  # noqa: SLF001
    print(before, after)


if __name__ == "__main__":
    main()
