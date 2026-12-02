#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the C ABI, prove exact results, errors, loading, and public signatures."""

from __future__ import annotations

import ast
import inspect
import os
import struct
import subprocess
import sys
from pathlib import Path

import pytest
import ricemath_qinfo as q

ROOT = Path(__file__).resolve().parents[2]
# Exact hex bits from one Rust core fixture_results run; letters index this shared palette.
BITS = [
    "0000000000000000",
    "3fd0000000000000",
    "3fd3000000000000",
    "3fdfffffe0000000",
    "3fdffffffffffffe",
    "3fe0000000000000",
    "3fefffffe0000000",
    "3fefffffe984b2a2",
    "3ff0000000000000",
    "3ff75c6feedd6c00",
    "3ff75c7000000000",
    "3ffe94a5efbe42c0",
    "3ffe94a600000000",
    "8000000000000000",
    "bfd0000000000000",
    "bfd09921ad4bcd80",
    "bfd09921c0000000",
    "bff06eddc0000000",
    "bff06eddd23988a0",
    "bff522e14cf10f78",
    "bff522e160000000",
    "bff5b41100000000",
    "bff5b41121c05f80",
    "bfff5f4e728c88e0",
    "bfff5f4e80000000",
    "c003b5279cc443e8",
    "c003b527a0000000",
]
ALPHABET = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz"
GOLDEN = {
    25: ("8888", "8888"),
    30: ("000", "000"),
    49: ("888880000000008000000000800000000080", "888880000000008000000000800000000080"),
    54: ("000800000008000000080", "000800000008000000080"),
    66: ("40000040000000000000000040000040", "30000030000000000000000030000030"),
    73: ("00000000", "00000000"),
    77: ("70", "60"),
    82: ("100EED1001100E01E00110E0100EED10", "100EED1001100E01E00110E0100EED10"),
    87: ("8", "8"),
    93: ("2", "2"),
    100: ("9FIJNMPB", "AGHKOLQC"),
    105: ("100E100E01100110100E100E01100110", "100E100E01100110100E100E01100110"),
    114: ("50000050", "50000050"),
    125: ("50000050", "50000050"),
    135: ("50000000000050000050000000000050", "50000000000050000050000000000050"),
    144: ("50000000000050000050000000000050", "50000000000050000050000000000050"),
    151: ("0", "0"),
    155: ("5", "5"),
    164: ("0", "0"),
    168: ("8", "8"),
}


def test_core_bits() -> None:
    """Given two valid inputs per export, match Rust bits, including exact f32 values."""
    path = os.environ.get("RICEMATH_QINFO_RESULTS", ROOT / "target/python/fixture_results.tsv")
    found = set()
    for line in Path(path).read_text().splitlines():
        if not line.startswith("R\t"):
            continue
        _, precision, name, case, dims, inputs, _, _, _ = line.split("\t")
        case_id = int(case.split(":")[1])
        if case_id not in GOLDEN:
            continue
        integers = [int(x) for x in dims.split(",")]
        raw = [struct.unpack(">d", bytes.fromhex(x))[0] for x in inputs.split(",")]
        matrix = tuple(complex(*raw[i : i + 2]) for i in range(0, len(raw), 2))
        args = [*integers, matrix]
        if name == "kron":
            da, db = integers
            args = [da, matrix[: da * da], db, matrix[da * da :]]
        value = getattr(q, name + ("_f32" if precision == "f32" else ""))(*args)
        if isinstance(value, q.Eigen):
            value = (*value.values, *value.vectors)
        values = (value,) if isinstance(value, float) else value
        flat = [v for z in values for v in ((z.real, z.imag) if isinstance(z, complex) else (z,))]
        want = [
            struct.unpack(">d", bytes.fromhex(BITS[ALPHABET.index(c)]))[0]
            for c in GOLDEN[case_id][precision == "f32"]
        ]
        fmt = "<f" if precision == "f32" else "<d"
        if [struct.pack(fmt, v) for v in flat] != [
            struct.pack(fmt, v) for v in want
        ] or flat != want:
            pytest.fail(f"{name} {precision} {case}")
        found.add((case_id, precision))
    if len(found) != 2 * len(GOLDEN):
        pytest.fail("Missing core cases")


def test_errors_and_example() -> None:
    """Given Bell and invalid inputs, match the documented result and per-call errors."""
    bell = tuple(0.5 if i in (0, 3, 12, 15) else 0 for i in range(16))
    line = "partial_trace: " + " ".join(
        f"{z.real:.15g}" for z in q.partial_trace(2, 2, q.Subsystem.A, bell)
    )
    if line not in (ROOT / "docs/c-api.md").read_text():
        pytest.fail(line)
    for suffix in ("", "_f32"):
        with pytest.raises(q.InvalidInputError) as error:
            getattr(q, "purity" + suffix)(0, ())
        e = error.value
        if (e.code, e.position, e.field, e.reason) != (257, 0, "d", "must be in 1 ..= MAX_DIM"):
            pytest.fail(str(e))
        for name, args, field in (
            ("partial_trace", (2, 2, 2, bell), "keep"),
            ("hermitian_eigenvalues", (1, (1j,)), "a"),
            ("psd_sqrt", (65, ()), "d"),
        ):
            with pytest.raises(q.InvalidInputError) as error:
                getattr(q, name + suffix)(*args)
            if error.value.field != field:
                pytest.fail(str(error.value))


def test_package() -> None:
    """Given exports, version, and a missing override, match typing and loading."""
    tree = ast.parse((ROOT / "python/ricemath_qinfo/__init__.pyi").read_text())
    functions = {n.name: n for n in tree.body if isinstance(n, ast.FunctionDef)}
    imported = {a.asname for n in tree.body if isinstance(n, ast.ImportFrom) for a in n.names}
    for name in q.__all__:
        if name in functions:
            if list(inspect.signature(getattr(q, name)).parameters) != [
                a.arg for a in functions[name].args.args
            ]:
                pytest.fail(name)
        elif name not in imported | {"__version__"}:
            pytest.fail(name)
    if f'version = "{q.__version__}"' not in (ROOT / "Cargo.toml").read_text():
        pytest.fail("Version mismatch")
    env = dict(os.environ, RICEMATH_QINFO_LIB=str(ROOT / "target/missing-qinfo-library"))
    result = subprocess.run(
        [sys.executable, "-c", "import ricemath_qinfo"],
        env=env,
        capture_output=True,
        text=True,
        check=False,
    )
    if result.returncode == 0 or "LibraryNotFoundError" not in result.stderr:
        pytest.fail(result.stderr)
