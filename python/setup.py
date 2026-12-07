#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Build the C library with cargo and put it in the platform wheel of pyrmqinfo."""

import os
import shutil
import sys
from pathlib import Path

from setuptools import Distribution, setup
from setuptools.command.bdist_wheel import bdist_wheel
from setuptools.command.build_py import build_py

ROOT = Path(__file__).resolve().parent.parent
NAMES = {"darwin": "libricemath_qinfo_capi.dylib", "win32": "ricemath_qinfo_capi.dll"}


def library_name() -> str:
    """Return the file name of the shared C library on this platform."""
    return NAMES.get(sys.platform, "libricemath_qinfo_capi.so")


class BuildWithLibrary(build_py):
    """Run cargo, then copy the shared C library into the build copy of `pyrmqinfo/_lib/`."""

    def run(self) -> None:
        """Build the Python files and the C library."""
        super().run()
        cargo = shutil.which("cargo") or "cargo"
        command = [cargo, "build", "--release", "--locked", "-p", "ricemath-qinfo-capi"]
        here = Path.cwd()
        os.chdir(ROOT)
        try:
            self.spawn(command)
        finally:
            os.chdir(here)
        triple = os.environ.get("CARGO_BUILD_TARGET", "")
        release = ROOT / "target" / triple / "release" if triple else ROOT / "target/release"
        target = Path(self.build_lib) / "pyrmqinfo" / "_lib"
        target.mkdir(parents=True, exist_ok=True)
        shutil.copy2(release / library_name(), target / library_name())


class PlatformWheel(bdist_wheel):
    """Tag the wheel `py3-none-<platform>`: ctypes needs no Python ABI, the C library a platform."""

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag; use `py3` and `none` for the Python and ABI tags."""
        return ("py3", "none", super().get_tag()[2])


class PlatformDistribution(Distribution):
    """Mark the wheel as platform specific, so it is never tagged `-any`."""

    def has_ext_modules(self) -> bool:
        """Report a native part: the C library in `_lib/`."""
        return True


# Build files go under the repository `target/`, never into `python/`.
BUILD = ROOT / "target" / "python-wheel"
BUILD.mkdir(parents=True, exist_ok=True)
setup(
    cmdclass={"build_py": BuildWithLibrary, "bdist_wheel": PlatformWheel},
    distclass=PlatformDistribution,
    options={"build": {"build_base": str(BUILD / "build")}, "egg_info": {"egg_base": str(BUILD)}},
)
