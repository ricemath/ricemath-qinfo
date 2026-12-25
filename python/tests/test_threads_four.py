# Copyright (c) 2026 Kevin J. Rice
"""Check four threads on the replay rows, and that the import keeps the GIL state."""

import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from threading import Barrier

from .test_replay import fixture_lines, verify
from .test_threads_and_example import outcome

THREADS = 4


def test_four_threads_equal_one_thread_bits() -> None:
    """Given four threads, when each runs all R rows, then every result has the serial bits."""
    rows, _ = fixture_lines()
    serial = [outcome(line) for line in rows]
    barrier = Barrier(THREADS, timeout=30)

    def run(_: int) -> list[tuple]:
        barrier.wait()
        return [outcome(line) for line in rows]

    with ThreadPoolExecutor(max_workers=THREADS) as pool:
        results = list(pool.map(run, range(THREADS)))
    for number, result in enumerate(results):
        verify(result == serial, f"Thread {number} differs from the run in one thread")


def test_import_keeps_the_gil_state() -> None:
    """Given the GIL is off before the import, when the package loads, then it stays off."""
    done = subprocess.run(
        [
            sys.executable,
            "-c",
            (
                "import sys\n"
                "check = getattr(sys, '_is_gil_enabled', None)\n"
                "before = check() if check else None\n"
                "import pyrmathqinfo\n"
                "if before is False:\n"
                "    assert not sys._is_gil_enabled()\n"
            ),
        ],
        capture_output=True,
        text=True,
        check=False,
        timeout=60,
    )
    verify(done.returncode == 0, f"The import changed the GIL state: {done.stderr}")
