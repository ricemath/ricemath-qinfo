# Copyright (c) 2026 Kevin J. Rice
"""Check that tools/gen_keep.py --check finds an exported C function missing from keep.rs."""

import importlib.util
import subprocess
import sys
from pathlib import Path
from types import ModuleType

ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "tools/gen_keep.py"


def load_generator() -> ModuleType:
    """Load tools/gen_keep.py as a module."""
    spec = importlib.util.spec_from_file_location("gen_keep", SCRIPT)
    if spec is None or spec.loader is None:
        msg = "cannot load gen_keep"
        raise ImportError(msg)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def test_keep_file_is_current() -> None:
    """Given the header, when gen_keep runs with --check, then it exits 0."""
    done = subprocess.run(
        [sys.executable, "-I", "tools/gen_keep.py", "--check"],
        cwd=ROOT,
        check=False,
        timeout=60,
    )
    if done.returncode != 0:
        msg = "python/pyo3/src/keep.rs is stale"
        raise AssertionError(msg)


def test_new_c_function_makes_keep_stale() -> None:
    """Given a new C function in the header, when keep.rs is compared, then it differs."""
    generator = load_generator()
    header = (ROOT / "capi/include/ricemath_qinfo.h").read_text(encoding="utf-8")
    keep = (ROOT / "python/pyo3/src/keep.rs").read_text(encoding="utf-8")
    extra = header + "int32_t rm_qinfo_new_function(size_t n, rm_qinfo_error_detail *detail);\n"
    if generator.generate(header) != keep:
        msg = "the current header does not give keep.rs"
        raise AssertionError(msg)
    if (
        "rm_qinfo_new_function" not in generator.generate(extra)
        or generator.generate(extra) == keep
    ):
        msg = "a new function must change the generated file"
        raise AssertionError(msg)
