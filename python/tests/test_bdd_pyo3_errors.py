#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Prove the scenarios of features/pyo3_errors.feature, one test per scenario title."""

import importlib.machinery
import importlib.util
import json
import os
import re
import subprocess
import tomllib
from pathlib import Path
from types import ModuleType

import pytest
from pyrmqinfo import _native

ROOT = Path(__file__).resolve().parents[2]
FEATURE = Path(__file__).resolve().parent / "features" / "pyo3_errors.feature"
CLASSES = ("LibraryNotFoundError", "QinfoError", "InvalidInputError", "NoValueError")
KNOWN = (1, 2, (1 << 8) | 1, (3 << 8) | 1, (2 << 8) | 2)
UNKNOWN = (3, 4, 5, 6, 99, 255, (2 << 8) | 7)


def native_pyo3() -> ModuleType:
    """Load the built module from RICEMATH_QINFO_PYO3 as pyrmqinfo._native_pyo3."""
    path = os.environ.get("RICEMATH_QINFO_PYO3")
    if not path:
        pytest.skip("RICEMATH_QINFO_PYO3 names no built pyo3 module")
    loader = importlib.machinery.ExtensionFileLoader("pyrmqinfo._native_pyo3", path)
    spec = importlib.util.spec_from_loader("pyrmqinfo._native_pyo3", loader)
    assert spec is not None
    module = importlib.util.module_from_spec(spec)
    loader.exec_module(module)
    return module


def raised(function: object, *arguments: object) -> BaseException:
    """Return the exception that function(*arguments) raises."""
    with pytest.raises(Exception) as info:  # noqa: PT011 - the class is what the test compares
        function(*arguments)  # type: ignore[operator]
    return info.value


def test_every_scenario_has_a_test() -> None:
    """Each scenario title of the feature file names a test of this module."""
    titles = re.findall(r"^\s*Scenario: (.+)$", FEATURE.read_text(encoding="utf-8"), re.MULTILINE)
    assert len(titles) == 5
    for title in titles:
        assert "test_" + re.sub(r"\W+", "_", title.lower()).strip("_") in globals(), title


def test_pyo3_package_is_excluded_from_the_root_workspace() -> None:
    """The root workspace has no member under python/pyo3 and one exclude line."""
    result = subprocess.run(
        ["cargo", "metadata", "--offline", "--no-deps", "--format-version", "1"],  # noqa: S607
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
    )
    metadata = json.loads(result.stdout)
    members = set(metadata["workspace_members"])
    paths = [p["manifest_path"] for p in metadata["packages"] if p["id"] in members]
    assert paths
    assert not any("python/pyo3" in path for path in paths)
    root = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    assert [line for line in root.splitlines() if "exclude" in line] == [
        'exclude = ["python/pyo3"]'
    ]
    assert tomllib.loads(root)["workspace"]["exclude"] == ["python/pyo3"]


def test_pyo3_package_manifest_is_correct() -> None:
    """The manifest builds a cdylib with exact pyo3 and the root lint tables."""
    manifest = tomllib.loads((ROOT / "python/pyo3/Cargo.toml").read_text(encoding="utf-8"))
    root = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    assert manifest["lib"]["crate-type"] == ["cdylib"]
    pyo3 = manifest["dependencies"]["pyo3"]
    assert re.fullmatch(r"=\d+\.\d+\.\d+", pyo3["version"])
    assert sorted(pyo3["features"]) == ["abi3-py311", "extension-module"]
    assert manifest["dependencies"]["ricemath-qinfo"] == {"path": "../.."}
    assert manifest["workspace"]["lints"] == root["workspace"]["lints"]
    assert manifest["lints"] == {"workspace": True}
    assert (ROOT / "python/pyo3/Cargo.lock").is_file()


def test_pyo3_exception_classes_match_the_ctypes_error_classes() -> None:
    """Each ctypes class has a pyo3 twin with the same name, bases and fields."""
    module = native_pyo3()
    for name in CLASSES:
        ours, theirs = getattr(module, name), getattr(_native, name)
        assert ours.__name__ == theirs.__name__ == name
        assert ours.__module__ == "pyrmqinfo._native_pyo3"
        assert [b.__name__ for b in ours.__bases__] == [b.__name__ for b in theirs.__bases__]
        for base in ours.__bases__:
            assert base is getattr(module, base.__name__, base)
    for code in KNOWN + UNKNOWN:
        ours = raised(module.check, code)
        theirs = raised(_native.check, code, _native.Detail())
        assert vars(ours) == vars(theirs)
        assert str(ours) == str(theirs)


def test_each_status_maps_to_the_same_class() -> None:
    """A known status raises the class of the ctypes layer with the same status field."""
    module = native_pyo3()
    module.check(0)
    for code in KNOWN:
        ours = raised(module.check, code, "rho", "is not valid")
        theirs = raised(_native.check, code, _native.Detail(field=b"rho", reason=b"is not valid"))
        assert type(ours).__name__ == type(theirs).__name__ != "QinfoError"
        assert isinstance(ours, module.QinfoError)
        assert ours.code == theirs.code == code
        assert vars(ours) == vars(theirs)
    error = raised(module.raise_core, "invalid_input", "rho", 2)
    assert type(error) is module.InvalidInputError
    assert isinstance(error, ValueError)
    assert (error.code, error.kind, error.position) == ((3 << 8) | 1, 1, 2)
    error = raised(module.raise_core, "no_value")
    assert type(error) is module.NoValueError
    assert isinstance(error, ArithmeticError)
    assert (error.code, error.position) == (2, -1)


def test_unknown_status_uses_the_fallback_class() -> None:
    """An unknown status raises the fallback class QinfoError, as the ctypes layer does."""
    module = native_pyo3()
    for code in UNKNOWN:
        ours = raised(module.check, code)
        theirs = raised(_native.check, code, _native.Detail())
        assert type(ours) is module.QinfoError
        assert type(theirs) is _native.QinfoError
        assert ours.code == theirs.code == code
        assert ours.kind_name == theirs.kind_name
