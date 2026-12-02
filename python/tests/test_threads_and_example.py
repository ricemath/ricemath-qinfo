#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Check concurrent calls and the documented Python example."""

import ctypes as ct
import re
import struct
import subprocess
import sys
from concurrent.futures import Future, ThreadPoolExecutor
from pathlib import Path
from threading import Barrier
from time import monotonic

import ricemath_qinfo as q
from ricemath_qinfo._native import LIB, Complex
from test_replay import FUNCTIONS, decode, encode, fixture_lines, items, verify

ROOT = Path(__file__).resolve().parents[2]
THREAD_SECONDS = 20


def outcome(line: str) -> tuple:
    """Record serial or concurrent output without losing signed zero or error class."""
    _, precision, name, _, ints, args, _, _, _ = line.split("\t")
    function, inputs, output = FUNCTIONS[name]
    if precision == "f32":
        function = getattr(q, name + "_f32")
    dimensions = [int(value) for value in items(ints)]
    values = [struct.unpack(">d", bytes.fromhex(value))[0] for value in items(args)]
    try:
        result = function(*decode(inputs, dimensions, values))
    except q.QinfoError as error:
        return type(error), error.code, error.field
    return tuple(struct.pack(">d", value) for value in encode(output, result))


def test_threads_equal_serial_bits() -> None:
    """Given eight workers, when all R rows run four times, then serial bits match in 20 s."""
    start = monotonic()
    rows, _ = fixture_lines()
    serial = [outcome(line) for line in rows]
    # docs/c-api.md: the C library has no state; each Python call owns its detail
    # struct. ctypes releases the Python lock during the CDLL C call.
    with ThreadPoolExecutor(max_workers=8) as pool:
        for index, actual in enumerate(pool.map(outcome, rows * 4)):
            verify(actual == serial[index % len(rows)], f"Thread result differs: row {index}")
    verify(monotonic() - start < THREAD_SECONDS, "Replay must finish in under 20 s")


def test_code_decodes_on_another_thread() -> None:
    """Given null detail, when another failing thread decodes a code, then origin survives."""
    barrier = Barrier(2, timeout=5)

    def first_call() -> int:
        scalar = ct.c_double()
        code = LIB.rm_qinfo_purity(2, None, 4, ct.byref(scalar), None)
        barrier.wait()
        return code

    def decode_elsewhere(first: Future) -> tuple[int, int]:
        matrix = (Complex * 4)()
        other = LIB.rm_qinfo_purity(2, matrix, 4, None, None)
        barrier.wait()
        code = first.result(timeout=5)
        verify(other != code, "The second thread must make a different failing call")
        return LIB.rm_qinfo_error_kind(code), (code >> 8) - 1

    with ThreadPoolExecutor(max_workers=2) as pool:
        first = pool.submit(first_call)
        decoded = pool.submit(decode_elsewhere, first).result(timeout=10)
    verify(decoded == (3, 1), "The original null rho error must keep kind 3 and position 1")


def expected_output(document: str, example: str) -> str:
    """Extract the marked text block using the C gate's line-based rule."""
    marked = block = False
    lines = []
    for line in (ROOT / document).read_text(encoding="utf-8").splitlines():
        if line == f"<!-- expected output of {example} -->":
            marked = True
            continue
        if marked and line == "```text":
            block, marked = True, False
            continue
        if block and line == "```":
            break
        if block:
            lines.append(line)
    verify(lines, f"Missing or empty expected output in {document}")
    return "\n".join(lines) + "\n"


def test_example_matches_documents() -> None:
    """Given the example, when run, then stdout matches both Python and C documents."""
    expected = expected_output("docs/python.md", "python/examples/example.py")
    verify(expected == expected_output("docs/c-api.md", "capi/examples/example.c"), "C mismatch")
    result = subprocess.run(
        [sys.executable, "python/examples/example.py"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
        timeout=10,
    )
    verify(result.stdout == expected, f"Example output differs: {result.stdout!r}")
    verify(not result.stderr, f"Unexpected example stderr: {result.stderr}")


def test_document_covers_public_api() -> None:
    """Given the document, when checked, then required sections and all exports appear."""
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    for section in ("Status", "Why ctypes", "Setup", "API", "Threads", "Equal bits", "Example"):
        verify(f"## {section}\n" in document, f"Missing section: {section}")
    table = "\n".join(line for line in document.splitlines() if line.startswith("|"))
    names = set(re.findall(r"`([A-Za-z_][A-Za-z_0-9]*)`", table))
    exports = set(vars(q)["__all__"])
    verify(exports <= names, f"Undocumented exports: {exports - names}")
