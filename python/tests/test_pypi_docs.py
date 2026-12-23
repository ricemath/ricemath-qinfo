# Copyright (c) 2026 Kevin J. Rice
"""Check the three PyPI page documents, the project URLs and the README links."""

import contextlib
import io
import re
import runpy
import tomllib
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
PYTHON_DIR = ROOT / "python"
DOCS = {name: ROOT / "docs" / f"python-{name}.md" for name in ("install", "wheels", "notes")}
BASE = "https://github.com/ricemath/ricemath-qinfo/blob/main/"
URL_KEYS = {
    "Install": BASE + "docs/python-install.md",
    "Wheels": BASE + "docs/python-wheels.md",
    "Python notes": BASE + "docs/python-notes.md",
    "Changelog": BASE + "CHANGELOG.md",
}
FENCE = re.compile(r"```(\w+)\n(.*?)```", re.DOTALL)
LINK = re.compile(r"\]\(([^)]*)\)")
BANNED = ("factory-progress", "dev-0", "owner", "path/to/")


def verify(condition: object, message: object) -> None:
    """Fail with a useful diagnostic without lint exceptions."""
    if not condition:
        pytest.fail(str(message))


def text_of(name: str) -> str:
    """Return the text of one document."""
    return DOCS[name].read_text(encoding="utf-8")


@pytest.mark.parametrize("name", list(DOCS))
def test_document_exists_and_starts_with_a_title(name: str) -> None:
    """Given a document, when it is read, then it exists and its first line is a title."""
    verify(DOCS[name].is_file(), "Check failed: DOCS[name].is_file()")
    verify(text_of(name).startswith("# "), 'Check failed: text_of(name).startswith("# ")')


@pytest.mark.parametrize("name", list(DOCS))
def test_relative_links_point_to_files(name: str) -> None:
    """Given a document, when its links are read, then each relative link has a target."""
    for target in LINK.findall(text_of(name)):
        if target.startswith(("https://", "#")):
            continue
        verify((DOCS[name].parent / target.split("#")[0]).is_file(), target)


def test_project_urls_are_absolute() -> None:
    """Given pyproject.toml, when it is read, then it has the URL keys with https URLs."""
    urls = tomllib.loads((PYTHON_DIR / "pyproject.toml").read_text(encoding="utf-8"))["project"][
        "urls"
    ]
    for key, value in URL_KEYS.items():
        verify(urls[key] == value, "Check failed: urls[key] == value")


def test_readme_links_the_documents() -> None:
    """Given python/README.md, when it is read, then it links the three documents."""
    readme = (PYTHON_DIR / "README.md").read_text(encoding="utf-8")
    for key in ("Install", "Wheels", "Python notes"):
        verify(f"]({URL_KEYS[key]})" in readme, 'Check failed: f"]({URL_KEYS[key]})" in readme')


@pytest.mark.parametrize("name", list(DOCS))
def test_no_banned_text(name: str) -> None:
    """Given a document, when it is read, then no work text is in it."""
    for banned in BANNED:
        verify(banned not in text_of(name), "Check failed: banned not in text_of(name)")


@pytest.mark.parametrize("name", ["install", "notes"])
def test_python_blocks_run(name: str, tmp_path: Path) -> None:
    """Given a python block, when it runs, then it ends without an error."""
    blocks = [code for kind, code in FENCE.findall(text_of(name)) if kind == "python"]
    verify(blocks, "Check failed: blocks")
    for index, code in enumerate(blocks):
        if code.startswith("# not run"):
            continue
        script = tmp_path / f"block_{name}_{index}.py"
        script.write_text(code, encoding="utf-8")
        with contextlib.redirect_stdout(io.StringIO()):
            runpy.run_path(str(script))
