# Copyright (c) 2026 Kevin J. Rice
"""Given the installed maturin wheel, check the pyo3 module, both layers and the build files.

tools/gate.sh runs this file in the wheel virtual environment, with RICEMATH_QINFO_WHEEL
set to the built wheel. It is not under python/tests, so the source run does not collect it.
"""

import importlib.resources
import os
import struct
import sys
import sysconfig
import tomllib
import zipfile
from pathlib import Path

import pyrmathqinfo as q
import pytest
from pyrmathqinfo import _bind, _measures

ROOT = Path(__file__).resolve().parents[3]
PLATFORMS = (
    "ubuntu-24.04",
    "ubuntu-24.04-arm",
    "macos-15-intel",
    "macos-15",
    "windows-2025",
    "windows-11-arm",
)


def ensure(condition: object, message: str) -> None:
    """Fail with a message without an assert statement."""
    if not condition:
        pytest.fail(message)


def is_abi3_module(file_name: str) -> bool:
    """Return True for an abi3 module file name: Linux and macOS use .abi3., Windows uses .pyd."""
    return ".abi3." in file_name or file_name == "_native_pyo3.pyd"


def wheel_names() -> list[str]:
    """Return the file list of the wheel that RICEMATH_QINFO_WHEEL names."""
    path = os.environ.get("RICEMATH_QINFO_WHEEL")
    if not path:
        pytest.fail("RICEMATH_QINFO_WHEEL must name the built wheel (tools/gate.sh sets it)")
    return zipfile.ZipFile(path).namelist()


def test_installed_wheel_uses_the_pyo3_module() -> None:
    """Given the installed wheel, when pyrmathqinfo is imported, then _native_pyo3 is in use."""
    module = sys.modules.get("pyrmathqinfo._native_pyo3")
    if module is None:
        pytest.fail("pyrmathqinfo._native_pyo3 is not imported")
    module_file = module.__file__
    if module_file is None:
        pytest.fail("pyrmathqinfo._native_pyo3 has no module file")
    ensure(
        q.__dict__["NATIVE_PYO3"] is module,
        "pyrmathqinfo.NATIVE_PYO3 is not the compiled module",
    )
    ensure(
        is_abi3_module(Path(module_file).name),
        f"not an abi3 module: {module_file}",
    )
    venv = Path(sys.prefix).resolve()
    ensure(venv in Path(module_file).resolve().parents, "module not from the venv")
    names = [
        name
        for name in q.__dict__["__all__"]
        if hasattr(module, name) and callable(getattr(q, name))
    ]
    names = [name for name in names if name not in {e.__name__ for e in q.__dict__["ERRORS"]}]
    ensure(names, "the pyo3 module gives no public function")
    for name in names:
        adapter = getattr(q, name)
        backend = getattr(adapter, "__dict__", {}).get("_number_backend", adapter)
        ensure(getattr(backend, "__self__", None) is module, f"{name} does not use pyo3")
        if backend is not adapter:
            ensure(adapter.__dict__["_number_backend_name"] == "pyo3", "wrong backend name")
    ensure(
        Path(sysconfig.get_path("platlib")).resolve() in Path(module_file).resolve().parents,
        "compiled module is not in the installed site-packages",
    )
    ensure(
        struct.pack("d", q.shannon_entropy((0.25, 0.75)))
        == struct.pack("d", module.shannon_entropy((0.25, 0.75))),
        "plain adapter call differs from the compiled module",
    )


def test_replay_runs_through_the_pyo3_module() -> None:
    """Given the installed wheel, when a replayed function is called, then pyo3 runs it."""
    ensure(
        q.__dict__["purity"].__self__ is q.__dict__["NATIVE_PYO3"],
        "purity is not the pyo3 function",
    )
    ensure(
        q.__dict__["purity_f32"].__self__ is q.__dict__["NATIVE_PYO3"],
        "purity_f32 is not the pyo3 function",
    )
    rho = (0.5, 0, 0, 0.5)
    ensure(q.purity(2, rho) == _bind.EXPORTS["purity"](2, rho), "f64 bits differ")
    ensure(q.purity_f32(2, rho) == _bind.EXPORTS["purity_f32"](2, rho), "f32 bits differ")


@pytest.mark.parametrize("name", ["purity", "purity_f32", "negativity"])
def test_errors_use_the_same_classes(name: str) -> None:
    """Given a bad input, when pyo3 and ctypes run it, then class, code and field are equal."""
    args = (2, 2, (1.0,)) if name == "negativity" else (2, (1.0,))
    with pytest.raises(q.QinfoError) as compiled:
        getattr(q, name)(*args)
    exports = {**_bind.EXPORTS, **_measures.EXPORTS}
    with pytest.raises(q.QinfoError) as layer:
        exports[name](*args)
    ours, theirs = compiled.value, layer.value
    ensure(type(ours) is type(theirs), f"{name}: {type(ours)} != {type(theirs)}")
    ensure((ours.code, ours.field) == (theirs.code, theirs.field), f"{name}: status differs")


def test_wheel_holds_both_layers() -> None:
    """Given the built wheel, when its file list is read, then both layers are in it."""
    names = wheel_names()
    ensure(
        any(
            n.startswith("pyrmathqinfo/_native_pyo3.") and is_abi3_module(Path(n).name)
            for n in names
        ),
        f"no abi3 module in the wheel: {names}",
    )
    library = [n for n in names if n.startswith("pyrmathqinfo/_lib/") and "qinfo_capi" in n]
    ensure(library, f"no C library in the wheel: {names}")
    for part in ("_native.py", "_bind.py", "_measures.py", "_types.py", "__init__.py"):
        ensure(f"pyrmathqinfo/{part}" in names, f"the wheel has no pyrmathqinfo/{part}")


def test_installed_wheel_has_assistant_json() -> None:
    """Given the installed wheel, when its assistant data is opened, then it matches the docs."""
    resource = importlib.resources.files("pyrmathqinfo").joinpath("assistant.json")
    ensure(
        Path(sys.prefix).resolve() in Path(str(resource)).resolve().parents,
        "assistant.json is not from the installed wheel",
    )
    expected = (ROOT / "docs/assistant/functions.json").read_bytes()
    ensure(resource.read_bytes() == expected, "installed assistant.json differs from the docs")
    wheel = os.environ.get("RICEMATH_QINFO_WHEEL")
    ensure(wheel, "RICEMATH_QINFO_WHEEL must name the built wheel")
    with zipfile.ZipFile(str(wheel)) as archive:
        ensure(
            archive.read("pyrmathqinfo/assistant.json") == expected,
            "wheel assistant.json differs from the docs",
        )


def test_pyproject_uses_maturin() -> None:
    """Given python/pyproject.toml, when it is read, then maturin builds the abi3 pyo3 module."""
    data = tomllib.loads((ROOT / "python/pyproject.toml").read_text(encoding="utf-8"))
    ensure(data["build-system"]["build-backend"] == "maturin", "backend is not maturin")
    tool = data["tool"]["maturin"]
    ensure(tool["bindings"] == "pyo3", "bindings is not pyo3")
    ensure(tool["module-name"] == "pyrmathqinfo._native_pyo3", "wrong module-name")
    cargo = tomllib.loads((ROOT / "python/pyo3/Cargo.toml").read_text(encoding="utf-8"))
    ensure("features" not in tool, "free-threaded builds need no feature list here")
    ensure(cargo["features"]["default"] == ["abi3"], "abi3 is not the default feature")


def test_wheels_workflow_publishes_on_py_tag() -> None:
    """Given wheels.yml, when it is read, then maturin builds and a py-v tag publishes."""
    text = (ROOT / ".github/workflows/wheels.yml").read_text(encoding="utf-8")
    ensure("maturin build" in text, "the workflow does not build with maturin")
    ensure("pypa/gh-action-pypi-publish@" in text, "the workflow has no publish step")
    ensure("tags: ['py-v*']" in text, "the workflow does not run on a py-v tag")
    ensure(text.count("id-token: write") == 1, "id-token: write is not set exactly once")
    ensure("secrets." not in text, "the workflow names a secret")
    for platform in PLATFORMS:
        ensure(f"os: {platform}" in text, f"platform {platform} is missing")


def test_docs_name_the_compiled_module() -> None:
    """Given docs/python.md, when it is read, then it names pyo3 and the call overhead."""
    text = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    ensure("pyrmathqinfo._native_pyo3" in text, "docs/python.md does not name the pyo3 module")
    ensure("call overhead" in text, "docs/python.md has no call-overhead note")
