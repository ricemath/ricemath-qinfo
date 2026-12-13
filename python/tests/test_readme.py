"""Check python/README.md, the PyPI page of the package: examples, links, sections and banned text."""

import contextlib
import io
import re
import runpy
import tomllib
from pathlib import Path

import pytest

PYTHON_DIR = Path(__file__).resolve().parent.parent
ROOT = PYTHON_DIR.parent
README = (PYTHON_DIR / "README.md").read_text(encoding="utf-8")
FENCE = re.compile(r"```(\w+)\n(.*?)```", re.DOTALL)
PAIR = re.compile(
    r"```python\n((?:(?!```).)*)```\n\nThe program prints:\n\n```text\n((?:(?!```).)*)```", re.DOTALL
)
FOOT = "<!-- user-page -->"


def stub_functions() -> list[str]:
    """Return the names of the public f64 functions in the type stubs."""
    stub = (PYTHON_DIR / "pyrmathqinfo" / "__init__.pyi").read_text(encoding="utf-8")
    names = re.findall(r"^def (\w+)\(", stub, re.MULTILINE)
    return [n for n in names if not n.endswith("_f32")]


def section_of(name: str) -> str:
    """Return the text of the section of one function."""
    part = README.split(f"### `{name}`\n", 1)[1]
    return re.split(r"^##+ ", part, maxsplit=1, flags=re.MULTILINE)[0]


def test_first_line_and_section_order() -> None:
    """Given the page, when the headings are read, then they are in the planned order."""
    assert README.splitlines()[0] == "# pyrmathqinfo"
    headings = re.findall(r"^## (.*)$", README, re.MULTILINE)
    assert headings == [
        "Install",
        "Quick start",
        "Functions",
        "Errors",
        "Number types",
        "Accuracy",
        "Release notes",
        "Help",
    ]
    assert "pip install pyrmathqinfo" in README
    assert "import pyrmathqinfo as q" in README


@pytest.mark.parametrize("name", stub_functions())
def test_each_function_has_its_section(name: str) -> None:
    """Given a public function, when the page is read, then its section has every part."""
    text = section_of(name)
    for label in ("In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"):
        assert f"**{label}:**" in text, (name, label)
    assert f"`{name}_f32`" in text
    assert f"[`{name}`](#{name})" in README


def test_every_example_runs_and_prints_the_documented_output(tmp_path: Path) -> None:
    """Given each example block, when it runs, then its output is the block after it."""
    pairs = PAIR.findall(README)
    assert len(pairs) >= 2 + len(stub_functions())
    for index, (code, expected) in enumerate(pairs):
        script = tmp_path / f"readme_example_{index}.py"
        script.write_text(code, encoding="utf-8")
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            runpy.run_path(str(script))
        assert out.getvalue() == expected, code


def test_pyproject_has_plain_description_keywords_and_urls() -> None:
    """Given pyproject.toml, when it is read, then the page fields are good."""
    text = (PYTHON_DIR / "pyproject.toml").read_text(encoding="utf-8")
    assert 'readme = "README.md"' in text
    project = tomllib.loads(text)["project"]
    assert len(project["description"]) <= 120
    assert project["keywords"]
    assert not any(c.startswith("License ::") for c in project["classifiers"])
    base = "https://github.com/ricemath/ricemath-qinfo"
    urls = project["urls"]
    assert urls["Homepage"] == base
    assert urls["Repository"] == base
    assert urls["Issues"] == base + "/issues"
    assert urls["Changelog"] == base + "/blob/main/CHANGELOG.md"
    assert urls["Documentation"].startswith(base + "/blob/main/docs/")


def test_every_link_is_absolute_or_in_page() -> None:
    """Given the page, when its links are read, then each is https or a # link."""
    targets = re.findall(r"\]\(([^)]*)\)", README)
    assert targets
    headings = {h.strip("`") for h in re.findall(r"^#+ (.*)$", README, re.MULTILINE)}
    for target in targets:
        if target.startswith("#"):
            assert target[1:] in headings, target
        else:
            assert target.startswith("https://"), target
    assert not re.search(r"\]\((?!https://|#)", README)


def test_footer_release_notes_and_help() -> None:
    """Given the page, when it is searched, then the footer and the notes are there."""
    assert README.rstrip().endswith(FOOT)
    assert "[justanyone.com](https://justanyone.com)" in README
    assert "Copyright (c) 2026 Kevin J. Rice" in README
    assert "LICENSE-MIT" in README
    assert "LICENSE-APACHE" in README
    assert "## Release notes" in README
    assert "/blob/main/CHANGELOG.md)" in README
    assert "https://github.com/ricemath/ricemath-qinfo/issues" in README


def test_no_repository_work_text() -> None:
    """Given the page, when it is searched, then no text about work on the repository is in it."""
    for banned in ("factory-progress", "dev-0", "owner", "path/to/", "ctypes", "pyo3", "PLAN.md"):
        assert banned not in README
