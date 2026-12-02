#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the C ABI, prove Python results, errors, loading, and typing agree."""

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
# Hex outputs copied from one run of the Rust core fixture_results example.
GOLDEN = {
    ("hermitian_eigenvalues", "f64", "values.tsv:13"): "bfd75eefa0000000",
    ("hermitian_eigenvalues", "f64", "values.tsv:14"): "bffeb44fa7e066e2,40067dbb9af03371",
    ("hermitian_eigenvalues", "f32", "values_f32.tsv:13"): "bfd75eefa0000000",
    ("hermitian_eigenvalues", "f32", "values_f32.tsv:14"): "bffeb44fa0000000,40067dbba0000000",
    (
        "hermitian_eigen",
        "f64",
        "values.tsv:37",
    ): "3f8ac4a260000000,3ff0000000000000,0000000000000000",
    (
        "hermitian_eigen",
        "f64",
        "values.tsv:38",
    ): "bfe5ecb8a860516c,3fe4f3449860516c,bfdbf4e33c860b23,8000000000000000,3fecc9190fcb028c,0000000000000000,bfec35f41d361a2f,bfc6e50b7d1c62a1,bfdb65fb0db1dc23,bfb63c43338851f6",
    (
        "hermitian_eigen",
        "f32",
        "values_f32.tsv:37",
    ): "3f8ac4a260000000,3ff0000000000000,0000000000000000",
    (
        "hermitian_eigen",
        "f32",
        "values_f32.tsv:38",
    ): "bfe5ecb8c0000000,3fe4f344a0000000,bfdbf4e360000000,8000000000000000,3fecc91920000000,0000000000000000,bfec35f420000000,bfc6e50b80000000,bfdb65fb20000000,bfb63c4340000000",
    (
        "psd_sqrt",
        "f64",
        "values.tsv:61",
    ): "3fea2f9cdaf7e38d,0000000000000000,bfa01c6dd9368a42,bfb934eb663a8c60,bfa01c6dd9368a42,3fb934eb663a8c60,3fe1c9b62c3a87a4,0000000000000000",
    (
        "psd_sqrt",
        "f64",
        "values.tsv:67",
    ): "3fdffffffffffffe,0000000000000000,3fdffffffffffffe,0000000000000000,3fdffffffffffffe,0000000000000000,3fdffffffffffffe,0000000000000000",
    (
        "psd_sqrt",
        "f32",
        "values_f32.tsv:61",
    ): "3fea2f9ca0000000,0000000000000000,bfa01c6dc0000000,bfb934eb40000000,bfa01c6dc0000000,3fb934eb40000000,3fe1c9b600000000,0000000000000000",
    (
        "psd_sqrt",
        "f32",
        "values_f32.tsv:67",
    ): "3fdfffffe0000000,0000000000000000,3fdfffffe0000000,0000000000000000,3fdfffffe0000000,0000000000000000,3fdfffffe0000000,0000000000000000",
    ("density_from_ket", "f64", "values.tsv:77"): "3fefffffe984b2a2,0000000000000000",
    (
        "density_from_ket",
        "f64",
        "values.tsv:78",
    ): "3feb887376774b20,0000000000000000,bfd3eba3281864d0,bfc381e11a77fa38,bfd3eba3281864d0,3fc381e11a77fa38,3fc1de329d1ff014,0000000000000000",
    ("density_from_ket", "f32", "values_f32.tsv:77"): "3fefffffe0000000,0000000000000000",
    (
        "density_from_ket",
        "f32",
        "values_f32.tsv:78",
    ): "3feb887380000000,0000000000000000,bfd3eba320000000,bfc381e100000000,bfd3eba320000000,3fc381e100000000,3fc1de32a0000000,0000000000000000",
    ("purity", "f64", "values.tsv:87"): "3ff0000000000000",
    ("purity", "f64", "values.tsv:88"): "3fe9de6f0b67d8a0",
    ("purity", "f32", "values_f32.tsv:87"): "3ff0000000000000",
    ("purity", "f32", "values_f32.tsv:88"): "3fe9de6f00000000",
    (
        "kron",
        "f64",
        "values.tsv:100",
    ): "3ff75c6feedd6c00,bfd09921ad4bcd80,bff06eddd23988a0,bff522e14cf10f78,bfff5f4e728c88e0,bff5b41121c05f80,c003b5279cc443e8,3ffe94a5efbe42c0",
    (
        "kron",
        "f64",
        "values.tsv:101",
    ): "bf9735d661041400,bfedcc8dd5d3e190,bfeebd36f4635340,bfe654cc2b2382c0,3fa2d69f45457a00,3fea98c3803a4850,3febd896b5b4e840,3fe3650a973929c0,bff963c343e75a30,bfdb0b1284412680,bfe3a23edb7e6e00,bfc05be8f73ef0c0,3ff6cadac4c04c70,3fd657ee83d4ca80,3fe19ae4d6be5e80,3fba6c93da8bbb80,bfd131a79fcfee60,bfe9f2a7859c1500,bff0774cadcdb460,bfd6c1d540f56780,3fea0f8e9831b640,bfe10f0068f59570,3fb72cb69c7cae00,bff3cc4abd94e460,bff814609b5cd480,3fab4158197f6200,bfe2510aa3da20d0,3faa843709235e00,bfdfedf40d24f740,bffa44e5c7ae9440,bfccbbf76ee92680,bfe3afd0c1151310",
    (
        "kron",
        "f32",
        "values_f32.tsv:100",
    ): "3ff75c7000000000,bfd09921c0000000,bff06eddc0000000,bff522e160000000,bfff5f4e80000000,bff5b41100000000,c003b527a0000000,3ffe94a600000000",
    (
        "kron",
        "f32",
        "values_f32.tsv:101",
    ): "bf9735d600000000,bfedcc8dc0000000,bfeebd3700000000,bfe654cc20000000,3fa2d69f00000000,3fea98c380000000,3febd896c0000000,3fe3650aa0000000,bff963c340000000,bfdb0b1280000000,bfe3a23ee0000000,bfc05be920000000,3ff6cadac0000000,3fd657ee80000000,3fe19ae4e0000000,3fba6c93c0000000,bfd131a7c0000000,bfe9f2a780000000,bff0774cc0000000,bfd6c1d540000000,3fea0f8e80000000,bfe10f0080000000,3fb72cb700000000,bff3cc4ac0000000,bff81460a0000000,3fab415800000000,bfe2510aa0000000,3faa843700000000,bfdfedf400000000,bffa44e5c0000000,bfccbbf780000000,bfe3afd0c0000000",
    (
        "partial_trace",
        "f64",
        "values.tsv:109",
    ): "bff5d37dd8000000,3ffb9f7dc0000000,3ff51279d0000000,bfd4816d10000000,3ff2e3c9b8000000,bfddcc4430000000,3fcc2811d0000000,bfd0cf6000000000",
    (
        "partial_trace",
        "f64",
        "values.tsv:110",
    ): "3ff6703974000000,bffb9dcfdc000000,3ff9feabc8000000,bffcbea680000000,bff0322d04000000,3fc0725d40000000,3fe9bf6f90000000,bfc3a4ba54000000",
    (
        "partial_trace",
        "f32",
        "values_f32.tsv:109",
    ): "bff5d37de0000000,3ffb9f7dc0000000,3ff51279c0000000,bfd4816d00000000,3ff2e3c9c0000000,bfddcc4440000000,3fcc2811c0000000,bfd0cf6000000000",
    (
        "partial_trace",
        "f32",
        "values_f32.tsv:110",
    ): "3ff6703980000000,bffb9dcfc0000000,3ff9feabc0000000,bffcbea680000000,bff0322d00000000,3fc0725d40000000,3fe9bf6f80000000,bfc3a4ba80000000",
    (
        "partial_transpose",
        "f64",
        "values.tsv:130",
    ): "bff09d19e0000000,3fb05feb60000000,3fe0f719e0000000,bff5ef0740000000,3fdbbd8200000000,3fef0aeda0000000,bfd8f88f00000000,bfb0f12b40000000,3fbda46200000000,bff2b5af60000000,bfe81e01e0000000,3ff7349340000000,3fe71db080000000,3fb2671640000000,bfd952d580000000,3fe4846d80000000,3ff315cee0000000,bfef0bf420000000,bffb8eebe0000000,3f80ab8a40000000,3fed9e1660000000,3ff7f8c9e0000000,3fe8c7b460000000,3fc8214c20000000,bfef223440000000,bfe5b800e0000000,3fd62e65a0000000,bff0d5e7e0000000,3fc7c627a0000000,3fd5b553a0000000,3fe22f2900000000,3f720cd500000000",
    (
        "partial_transpose",
        "f64",
        "values.tsv:135",
    ): "3fe0000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,3fe0000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,3fe0000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,3fe0000000000000,0000000000000000",
    (
        "partial_transpose",
        "f32",
        "values_f32.tsv:130",
    ): "bff09d19e0000000,3fb05feb60000000,3fe0f719e0000000,bff5ef0740000000,3fdbbd8200000000,3fef0aeda0000000,bfd8f88f00000000,bfb0f12b40000000,3fbda46200000000,bff2b5af60000000,bfe81e01e0000000,3ff7349340000000,3fe71db080000000,3fb2671640000000,bfd952d580000000,3fe4846d80000000,3ff315cee0000000,bfef0bf420000000,bffb8eebe0000000,3f80ab8a40000000,3fed9e1660000000,3ff7f8c9e0000000,3fe8c7b460000000,3fc8214c20000000,bfef223440000000,bfe5b800e0000000,3fd62e65a0000000,bff0d5e7e0000000,3fc7c627a0000000,3fd5b553a0000000,3fe22f2900000000,3f720cd500000000",
    (
        "partial_transpose",
        "f32",
        "values_f32.tsv:135",
    ): "3fe0000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,3fe0000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,3fe0000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,3fe0000000000000,0000000000000000",
    ("negativity", "f64", "values.tsv:151"): "0000000000000000",
    ("negativity", "f64", "values.tsv:152"): "0000000000000000",
    ("negativity", "f32", "values_f32.tsv:151"): "0000000000000000",
    ("negativity", "f32", "values_f32.tsv:152"): "0000000000000000",
    ("log_negativity", "f64", "values.tsv:164"): "0000000000000000",
    ("log_negativity", "f64", "values.tsv:165"): "0000000000000000",
    ("log_negativity", "f32", "values_f32.tsv:164"): "0000000000000000",
    ("log_negativity", "f32", "values_f32.tsv:165"): "0000000000000000",
}


def test_core_bits() -> None:
    """Given two inputs per function/precision, return the exact Rust core bits."""
    rows = Path(
        os.environ.get("RICEMATH_QINFO_RESULTS", ROOT / "target/python/fixture_results.tsv"),
    )
    found = set()
    for line in rows.read_text().splitlines():
        if not line.startswith("R\t"):
            continue
        _, precision, name, case, dims, inputs, code, expected, _ = line.split("\t")
        key = (name, precision, case)
        if key not in GOLDEN:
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
        fmt = "<f" if precision == "f32" else "<d"
        actual = [struct.pack(fmt, v) for v in flat]
        want = [
            struct.pack(fmt, struct.unpack(">d", bytes.fromhex(x))[0])
            for x in GOLDEN[key].split(",")
        ]
        if actual != want or expected != GOLDEN[key] or code != "0":
            pytest.fail(str(key))
        found.add(key)
    if found != GOLDEN.keys():
        pytest.fail("Missing golden core cases")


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
        detail = error.value
        if (
            detail.code,
            detail.kind,
            detail.kind_name,
            detail.position,
            detail.field,
            detail.reason,
        ) != (
            257,
            1,
            "invalid_input",
            0,
            "d",
            "must be in 1 ..= MAX_DIM",
        ):
            pytest.fail(str(detail))
        with pytest.raises(q.InvalidInputError, match="keep"):
            getattr(q, "partial_trace" + suffix)(2, 2, 2, bell)
        with pytest.raises(q.InvalidInputError, match="a"):
            getattr(q, "hermitian_eigenvalues" + suffix)(1, (1j,))
        with pytest.raises(q.InvalidInputError):
            getattr(q, "psd_sqrt" + suffix)(65, ())


def test_package() -> None:
    """Given exports, version, and a missing override, match stubs and loader behavior."""
    tree = ast.parse((ROOT / "python/ricemath_qinfo/__init__.pyi").read_text())
    declarations = {node.name: node for node in tree.body if isinstance(node, ast.FunctionDef)}
    imported = {
        alias.asname
        for node in tree.body
        if isinstance(node, ast.ImportFrom)
        for alias in node.names
    }
    for name in q.__all__:
        if name in declarations:
            if list(inspect.signature(getattr(q, name)).parameters) != [
                a.arg for a in declarations[name].args.args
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
