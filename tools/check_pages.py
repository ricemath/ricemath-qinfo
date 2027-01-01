"""Check the user pages: docs/pages/functions.md and every page with the user-page line."""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
B = "https://github.com/ricemath/ricemath-qinfo/blob/main/"
U = B + "docs/pages/under-construction.md#"
_LANGS = [
    ("Rust", B + "README.md"),
    ("Go", B + "go/README.md"),
    ("Python", B + "python/README.md"),
    ("JavaScript and TypeScript", B + "wasm/js/README.md"),
    ("C", B + "docs/c-api.md"),
    ("R", B + "r/README.md"),
    ("Perl", B + "docs/perl.md"),
    ("Java", B + "java/README.md"),
    ("Ada (under construction)", U + "ada"),
    ("Kotlin", B + "kotlin/README.md"),
    ("Fortran", B + "fortran/README.md"),
    ("COBOL", B + "cobol/README.md"),
    ("MATLAB and Octave", B + "docs/matlab.md"),
    ("C# and .NET", B + "csharp/README.md"),
    ("Excel", B + "docs/excel.md"),
    ("PHP", B + "php/README.md"),
    ("Swift", B + "swift/README.md"),
    ("Visual Basic", B + "vb/README.md"),
]
LANGUAGES = "**Languages:** " + " | ".join(f"[{n}]({u})" for n, u in _LANGS)
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence]("
    + B
    + "LICENSE-MIT) or the "
    "[Apache Licence 2.0](" + B + "LICENSE-APACHE), at your option.\n\n"
    "<!-- user-page -->"
)
BANNED = [
    "factory-progress",
    "dev-0",
    "PLAN.md",
    "mutants",
    "lint standard",
    "fixture",
    "route O",
    "route X",
    "not yet published",
    "names no overlap",
]
MARK = "<!-- user-page -->"
PLAIN = "**In plain words:**"
NO_RELEASE = ("functions.md", "under-construction.md")
STRICT_PAGES = ["java/README.md", "csharp/README.md"]
PREP = "<!-- package: in preparation -->"
PREP_PAGES = ["kotlin/README.md", "php/README.md", "swift/README.md", "vb/README.md"]
PAGES = [
    "README.md",
    "python/README.md",
    "wasm/js/README.md",
    "go/README.md",
    "r/README.md",
    "csharp/README.md",
    "fortran/README.md",
    "cobol/README.md",
]
PAGES += PREP_PAGES


def norm(name: str) -> str:
    """Return a name without case, underscores and a leading New."""
    name = name.strip("`* ").replace("_", "").lower()
    return name.removeprefix("new")


def root_functions(lib: str) -> list[str]:
    """Return the function names that src/lib.rs re-exports."""
    names = []
    for group in re.findall(r"^pub use \w+::\{([^}]*)\};", lib, re.MULTILINE):
        names += [
            n.strip() for n in group.split(",") if n.strip() and n.strip()[0].islower()
        ]
    # Generated forms inherit the page section of their plain functions.
    generated = {
        name
        for path in (ROOT / "src/generated").glob("*.rs")
        for name in re.findall(r"^pub fn (\w+)", path.read_text(), re.MULTILINE)
    }
    return [name for name in names if name not in generated]


def sections(text: str) -> dict:
    """Map the normalized name of each `###` header to its plain-words paragraph (or None)."""
    found = {}
    for part in re.split(r"^### ", text, flags=re.MULTILINE)[1:]:
        head, _, body = part.partition("\n")
        m = re.search(re.escape(PLAIN) + r"[ \t]*(.*?)(?:\n\s*\n|\Z)", body, re.DOTALL)
        found[norm(head)] = (
            head.strip("` "),
            re.sub(r"\s+", " ", m.group(1)).strip() if m else None,
        )
    return found


def check_functions(text: str, names: list[str]) -> list[str]:
    """Return the faults of docs/pages/functions.md."""
    faults = []
    found = sections(text)
    for n in names:
        if norm(n) not in found:
            faults.append(f"no ### header for function {n}")
        elif not found[norm(n)][1]:
            faults.append(f"no 'In plain words' paragraph for function {n}")
    return faults


def check_names(text: str, mine: dict, ref: dict, names: list[str]) -> list[str]:
    """Return the faults of the function sections of one page."""
    faults = []
    skipped = {
        norm(n)
        for m in re.finditer(r"^Not in this language:(.*)$", text, re.MULTILINE)
        for n in re.split(r"[,\s]+", m.group(1).strip().rstrip("."))
        if n
    }
    for n in names:
        k = norm(n)
        if k in mine:
            if mine[k][1] != ref.get(k, (None, None))[1]:
                faults.append(f"plain words of {n} differ from functions.md")
        elif k not in skipped:
            faults.append(
                f"function {n} has no section and is not in 'Not in this language'"
            )
    return faults


_ABSENT_REGISTRY_RE = re.compile(
    r"\bnot (?:yet )?(?:on|in)\b.*\b(?:nuget(?:\.org)?|maven central|npm|cpan|pypi|crates\.io)\b",
    re.IGNORECASE,
)


def check_page(
    rel: str, text: str, ref: dict, names: list[str], *, strict: bool = False
) -> list[str]:
    """Return the faults of one page; a page without the user-page line is skipped.

    A strict page must have a section for each function, or the function name on
    the line "Not in this language:". Without sections it fails at once.
    """
    if MARK not in text:
        return []
    faults = []
    if rel in PREP_PAGES and PREP not in text:
        strict = True
    if LANGUAGES not in text:
        faults.append("Languages line missing or changed")
    if FOOTER not in text:
        faults.append("footer text missing or changed")
    if not rel.endswith(NO_RELEASE) and "## Release notes" not in text:
        faults.append("## Release notes missing")
    body = text.split("\n## Technical notes", 1)[0]
    faults += [f"banned text {b!r}" for b in BANNED if b in body]
    for line in body.splitlines():
        if not line.lstrip().startswith("|") and _ABSENT_REGISTRY_RE.search(line):
            faults.append(f"registry absence text: {line.strip()!r}")
    mine = sections(text)
    if strict and not mine:
        faults.append("page has no function sections")
    if mine or strict:
        faults += check_names(text, mine, ref, names)
    return [f"{rel}: {f}" for f in faults]


def run() -> list[str]:
    """Check every page and return all faults."""
    names = root_functions((ROOT / "src/lib.rs").read_text())
    ftext = (ROOT / "docs/pages/functions.md").read_text()
    faults = [f"docs/pages/functions.md: {f}" for f in check_functions(ftext, names)]
    ref = sections(ftext)
    all_names = [head for head, _ in ref.values()]
    files = PAGES + sorted(
        str(p.relative_to(ROOT))
        for pat in ("docs/*.md", "docs/pages/*.md")
        for p in ROOT.glob(pat)
    )
    for rel in dict.fromkeys(files):
        path = ROOT / rel
        if path.is_file():
            strict = rel in STRICT_PAGES
            page_names = all_names if strict else names
            faults += check_page(rel, path.read_text(), ref, page_names, strict=strict)
    return faults


def self_test() -> None:
    """Run each fault case once."""
    names = ["rafter_length", "kron"]
    funcs = f"### RafterLength\n{PLAIN} One.\n\n### kron\n{PLAIN} Two\nlines.\n\n"
    good = f"# t\n\n{LANGUAGES}\n\n## Release notes\n\nx\n\n{funcs}{FOOTER}\n"
    ref = sections(good)
    assert not check_functions(good, names)
    assert check_functions(good.replace("### kron", "### other"), names)
    assert check_functions(good.replace(PLAIN + " Two", "Two"), names)
    assert not check_page("a.md", good, ref, names)
    assert not check_page("a.md", "no mark", ref, names)
    cases = {
        "missing function": good.replace("### kron\n", "### x\n"),
        "changed words": good.replace("One.", "Uno."),
        "missing footer": good.replace("home page", "page"),
        "banned text": good.replace("x\n", "see PLAN.md\n", 1),
        "absent registry": good.replace("x\n", "The package is not on NuGet yet.\n", 1),
        "missing languages": good.replace("**Languages:**", "**Tongues:**"),
        "missing release notes": good.replace("## Release notes", "## News"),
    }
    for label, text in cases.items():
        res = check_page("a.md", text, ref, names)
        assert res, label
        assert res[0].startswith("a.md: "), label
    ok = good.replace("### kron\n", "Not in this language: Kron\n### x\n")
    assert not check_page("a.md", ok, ref, names)
    tech = good.replace(
        "## Release notes", "## Technical notes\nPLAN.md\n\n## Release notes"
    )
    assert not any("banned" in f for f in check_page("a.md", tech, ref, names))
    bare = f"# t\n\n{LANGUAGES}\n\n## Release notes\n\nx\n\n{FOOTER}\n"
    assert not check_page("a.md", bare, ref, names)
    assert check_page("a.md", bare, ref, names, strict=True)
    gone = good.replace("### kron\n", "### x\n")
    assert check_page("a.md", gone, ref, names, strict=True)
    line = gone.replace("### x\n", "Not in this language: `kron`.\n### x\n")
    assert not check_page("a.md", line, ref, names, strict=True)
    prep = bare.replace("x\n", f"{PREP}\nx\n", 1)
    kot = "kotlin/README.md"
    assert not check_page(kot, prep, ref, names)
    assert check_page(kot, bare, ref, names)
    print("check_pages self-test ok")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        self_test()
        sys.exit(0)
    bad = run()
    print("\n".join(bad) if bad else "check_pages ok")
    sys.exit(1 if bad else 0)
