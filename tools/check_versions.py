"""Check that python/pyproject.toml has the version of the root Cargo.toml (standard library only).

The Python package version follows the crate version. Run with --self-test to check that the
rule rejects a pyproject.toml whose version differs from the version of the root Cargo.toml.
"""

import pathlib
import re
import sys

CARGO = pathlib.Path("Cargo.toml")
PYPROJECT = pathlib.Path("python/pyproject.toml")
VERSION = re.compile(r'^version\s*=\s*"([^"]+)"\s*$', re.MULTILINE)


def section_version(text: str, section: str) -> str | None:
    """Return the version line of the [section] table, or None when there is none."""
    match = re.search(rf"^\[{re.escape(section)}\]\s*$", text, re.MULTILINE)
    if match is None:
        return None
    rest = text[match.end() :]
    end = re.search(r"^\[", rest, re.MULTILINE)
    found = VERSION.search(rest[: end.start()] if end else rest)
    return found.group(1) if found else None


def check(cargo: str, pyproject: str) -> list[str]:
    """Return the errors (empty when both files state the same version)."""
    crate = section_version(cargo, "package")
    python = section_version(pyproject, "project")
    errors = []
    if crate is None:
        errors.append(f"{CARGO}: no version in [package]")
    if python is None:
        errors.append(f"{PYPROJECT}: no version in [project]")
    if crate is not None and python is not None and crate != python:
        errors.append(f"{PYPROJECT} version {python} differs from {CARGO} version {crate}")
    return errors


def self_test(cargo: str, pyproject: str) -> list[str]:
    """Return the failures: the real files must pass and each changed version must fail."""
    failures = []
    if check(cargo, pyproject):
        failures.append("the real files do not pass")
    python = section_version(pyproject, "project") or ""
    crate = section_version(cargo, "package") or ""
    mutations = (
        (cargo, pyproject.replace(f'version = "{python}"', 'version = "9.9.9"', 1)),
        (cargo.replace(f'version = "{crate}"', 'version = "9.9.9"', 1), pyproject),
        (cargo, pyproject.replace(f'version = "{python}"', "", 1)),
    )
    for number, (bad_cargo, bad_pyproject) in enumerate(mutations, 1):
        if not check(bad_cargo, bad_pyproject):
            failures.append(f"mutation {number} not rejected")
    return failures


def main() -> int:
    """Check the versions, or run the self-test with --self-test."""
    cargo = CARGO.read_text(encoding="utf-8")
    pyproject = PYPROJECT.read_text(encoding="utf-8")
    if "--self-test" in sys.argv[1:]:
        failures = self_test(cargo, pyproject)
        for failure in failures:
            print(f"check_versions self-test: {failure}", file=sys.stderr)
        if failures:
            return 1
        print("check_versions self-test: 3 mutations rejected")
        return 0
    errors = check(cargo, pyproject)
    for error in errors:
        print(f"gate: ERROR: {error}", file=sys.stderr)
    if errors:
        return 1
    print(f"{PYPROJECT} and {CARGO} state the same version")
    return 0


if __name__ == "__main__":
    sys.exit(main())
