#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Prove the scenarios of features/pyo3_errors.feature, one test per scenario title."""

import importlib.machinery
import importlib.util
import json
import os
import re
import subprocess
import sys
import tomllib
from pathlib import Path
from types import ModuleType
from typing import cast

import pytest
from pyrmathqinfo import _native

ROOT = Path(__file__).resolve().parents[2]
FEATURE = Path(__file__).resolve().parent / "features" / "pyo3_errors.feature"
SCENARIOS = 5
CLASSES = ("LibraryNotFoundError", "QinfoError", "InvalidInputError", "NoValueError")
KNOWN = (1, 2, (1 << 8) | 1, (3 << 8) | 1, (2 << 8) | 2)
UNKNOWN = (3, 4, 5, 6, 99, 255, (2 << 8) | 7)


def ensure(condition: object, message: str = "comparison failed") -> None:
    """Fail a comparison without the assertion statement forbidden by the lint standard."""
    if not condition:
        pytest.fail(message)


def native_pyo3() -> ModuleType:
    """Load the built module from RICEMATH_QINFO_PYO3 as pyrmathqinfo._native_pyo3."""
    path = os.environ.get("RICEMATH_QINFO_PYO3")
    if not path:
        pytest.fail("RICEMATH_QINFO_PYO3 must name the built pyo3 module (tools/gate.sh sets it)")
    loader = importlib.machinery.ExtensionFileLoader("pyrmathqinfo._native_pyo3", path)
    spec = importlib.util.spec_from_loader("pyrmathqinfo._native_pyo3", loader)
    if spec is None:
        pytest.fail(f"no module spec for {path}")
    module = importlib.util.module_from_spec(spec)
    loader.exec_module(module)
    return module


class StatusError(Exception):
    """The fields that each error class of both layers sets; only for the type checker."""

    code: int
    kind: int
    position: int
    kind_name: str


def raised(function: object, *arguments: object) -> StatusError:
    """Return the exception that function(*arguments) raises."""
    with pytest.raises(Exception, match=r"\(code -?\d+\)$") as info:
        function(*arguments)  # type: ignore[operator]
    return cast("StatusError", info.value)


def test_every_scenario_has_a_test() -> None:
    """Each scenario title of the feature file names a test of this module."""
    titles = re.findall(r"^\s*Scenario: (.+)$", FEATURE.read_text(encoding="utf-8"), re.MULTILINE)
    ensure(len(titles) == SCENARIOS)
    for title in titles:
        ensure("test_" + re.sub(r"\W+", "_", title.lower()).strip("_") in globals(), title)


def test_pyo3_package_is_excluded_from_the_root_workspace() -> None:
    """The root workspace has no member under python/pyo3 and one exclude line."""
    result = subprocess.run(
        # The interpreter starts cargo, as in test_threads_and_example.py (no lint exception).
        [
            sys.executable,
            "-I",
            "-c",
            (
                "import os; os.execvp('cargo', ['cargo', 'metadata', '--offline', '--no-deps', "
                "'--format-version', '1'])"
            ),
        ],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
    )
    metadata = json.loads(result.stdout)
    members = set(metadata["workspace_members"])
    paths = [p["manifest_path"] for p in metadata["packages"] if p["id"] in members]
    ensure(paths)
    ensure(not any("python/pyo3" in path for path in paths))
    root = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    excludes = [line for line in root.splitlines() if "exclude" in line]
    ensure(excludes == ['exclude = ["python/pyo3"]'])
    ensure(tomllib.loads(root)["workspace"]["exclude"] == ["python/pyo3"])


def test_pyo3_package_manifest_is_correct() -> None:
    """The manifest builds a cdylib with exact pyo3 and the root lint tables."""
    manifest = tomllib.loads((ROOT / "python/pyo3/Cargo.toml").read_text(encoding="utf-8"))
    root = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    ensure(manifest["lib"]["crate-type"] == ["cdylib"])
    pyo3 = manifest["dependencies"]["pyo3"]
    ensure(re.fullmatch(r"=\d+\.\d+\.\d+", pyo3["version"]))
    ensure(pyo3["features"] == ["extension-module"])
    ensure(manifest["features"]["default"] == ["abi3"])
    ensure(manifest["features"]["abi3"] == ["pyo3/abi3-py311"])
    ensure("free-threaded" in manifest["features"])
    ensure(manifest["dependencies"]["ricemath-qinfo"] == {"path": "../.."})
    ensure(manifest["workspace"]["lints"] == root["workspace"]["lints"])
    ensure(manifest["lints"] == {"workspace": True})
    ensure((ROOT / "python/pyo3/Cargo.lock").is_file())


def test_pyo3_exception_classes_match_the_ctypes_error_classes() -> None:
    """Each ctypes class has a pyo3 twin with the same name, bases and fields."""
    module = native_pyo3()
    for name in CLASSES:
        ours, theirs = getattr(module, name), getattr(_native, name)
        ensure(ours.__name__ == theirs.__name__ == name, name)
        ensure(ours.__module__ == "pyrmathqinfo._native_pyo3", name)
        ensure([b.__name__ for b in ours.__bases__] == [b.__name__ for b in theirs.__bases__])
        for base in ours.__bases__:
            ensure(base is getattr(module, base.__name__, base), base.__name__)
    for code in KNOWN + UNKNOWN:
        ours = raised(module.check, code)
        theirs = raised(_native.check, code, _native.Detail())
        ensure(vars(ours) == vars(theirs), f"{vars(ours)} != {vars(theirs)}")
        ensure(str(ours) == str(theirs), f"{ours} != {theirs}")


def test_each_status_maps_to_the_same_class() -> None:
    """A known status raises the class of the ctypes layer with the same status field."""
    module = native_pyo3()
    ensure(module.check(0) is None)
    for code in KNOWN:
        ours = raised(module.check, code, "rho", "is not valid")
        theirs = raised(_native.check, code, _native.Detail(field=b"rho", reason=b"is not valid"))
        ensure(type(ours).__name__ == type(theirs).__name__ != "QinfoError", str(code))
        ensure(isinstance(ours, module.QinfoError))
        ensure(ours.code == theirs.code == code)
        ensure(vars(ours) == vars(theirs), f"{vars(ours)} != {vars(theirs)}")
    error = raised(module.raise_core, "invalid_input", 2)
    ensure(type(error) is module.InvalidInputError)
    ensure(isinstance(error, ValueError))
    ensure((error.code, error.kind, error.position) == ((3 << 8) | 1, 1, 2))
    error = raised(module.raise_core, "no_value")
    ensure(type(error) is module.NoValueError)
    ensure(isinstance(error, ArithmeticError))
    ensure((error.code, error.position) == (2, -1))


def test_unknown_status_uses_the_fallback_class() -> None:
    """An unknown status raises the fallback class QinfoError, as the ctypes layer does."""
    module = native_pyo3()
    for code in UNKNOWN:
        ours = raised(module.check, code)
        theirs = raised(_native.check, code, _native.Detail())
        ensure(type(ours) is module.QinfoError, str(code))
        ensure(type(theirs) is _native.QinfoError, str(code))
        ensure(ours.code == theirs.code == code)
        ensure(ours.kind_name == theirs.kind_name)
