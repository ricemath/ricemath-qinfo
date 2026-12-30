"""Source and method register of the public functions (standard library only).

python3 -I tools/bibliography.py --check   fail, with the name and what to write, on a fault
python3 -I tools/bibliography.py --write   write the generated files
Optional: --root DIR checks another tree (tests/bibliography.rs uses a small sample).
The form is in docs/bibliography/README.md.
"""

import re
import sys
import tomllib
from pathlib import Path

DEFAULT_ROOT = Path(__file__).resolve().parents[1]
READ = {"direct": 2, "via": 1, "none": 0}
KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
WORK_KINDS = {"paper", "book", "standard", "report", "dataset", "web", "code"}
OWNER_WORDS = "only a paid standard; closed by the owner's decision of 2026-12-25"
READ_WORDS = {"direct": "read directly", "via": "read through another work", "none": "not read"}
STATE_WORDS = ["not read", "read through another work", "read directly"]
FN = re.compile(r"^(\s*)pub\s+(?:(?:const|unsafe)\s+)*fn\s+(\w+)")
IMPL = re.compile(r"^impl(?:<[^>]*>)?\s+(\w+)(?:<[^>]*>)?\s*\{")
BIB_FIELDS = (
    ("container", "journal"),
    ("volume", "volume"),
    ("issue", "number"),
    ("pages", "pages"),
    ("publisher", "publisher"),
    ("edition", "edition"),
    ("doi", "doi"),
    ("url", "url"),
)


def slug(heading: str) -> str:
    """Return the anchor of a Markdown heading."""
    return re.sub(r"[^a-z0-9_-]", "", heading.strip().lower().replace(" ", "-"))


def read_text(path: Path) -> str:
    """Return the text of a file, or an empty text when the file is missing."""
    return path.read_text(encoding="utf-8") if path.is_file() else ""


def public_functions(root: Path) -> dict[str, Path]:
    """Return the public function names of src/ (`Type::name` inside an inherent impl)."""
    found = {}
    for path in sorted((root / "src").rglob("*.rs")):
        text = read_text(path).split("#[cfg(test)]")[0]
        owner = None
        for line in text.splitlines():
            if line.startswith("}"):
                owner = None
            if m := IMPL.match(line):
                owner = m.group(1)
            if m := FN.match(line):
                if not m.group(1):
                    found[m.group(2)] = path
                elif owner:
                    found[f"{owner}::{m.group(2)}"] = path
    return found


def load_gaps(path: Path) -> dict[str, str]:
    """Return `name<TAB>reason` lines as a dict."""
    gaps = {}
    for line in read_text(path).splitlines():
        if line.strip():
            name, _, reason = line.partition("\t")
            gaps[name.strip()] = reason.strip()
    return gaps


def short(work: dict) -> str:
    """Return the short name of a work: authors and year."""
    names = [a.split(",")[0] for a in work.get("authors", [])]
    who = f"{names[0]} et al." if len(names) > 2 else " and ".join(names)
    year = str(work.get("year", ""))
    return who if year in ("", "unknown") else f"{who} ({year})"


class Register:
    """The register files of one tree."""

    def __init__(self, root: Path) -> None:
        """Read the register files of the tree at `root`."""
        self.root = root
        bib = root / "docs/bibliography"
        self.works = tomllib.loads(read_text(bib / "works.toml"))
        self.funcs = tomllib.loads(read_text(bib / "functions.toml"))
        self.gaps = load_gaps(root / "docs/missing-citations.txt")
        self.first = set(load_gaps(bib / "first-gaps.txt"))
        self.pub = public_functions(root)

    def entry(self, name: str) -> dict | None:
        """Return the entry of a function, or the `Type::*` entry of its type."""
        if name in self.funcs:
            return self.funcs[name]
        return self.funcs.get(name.split("::", maxsplit=1)[0] + "::*") if "::" in name else None

    def need(self, name: str) -> dict:
        """Return the entry of a function that must exist."""
        e = self.entry(name)
        if e is None:
            msg = f"no entry for {name}"
            raise KeyError(msg)
        return e

    def section(self, entry: dict) -> str | None:
        """Return the text of the method section, or None when it is missing."""
        file, _, anchor = entry.get("method", "").partition("#")
        lines = read_text(self.root / file).splitlines()
        for i, line in enumerate(lines):
            if line.startswith("## ") and slug(line[3:]) == anchor:
                end = len(lines)
                for j in range(i + 1, len(lines)):
                    if lines[j].startswith("## "):
                        end = j
                        break
                return "\n".join(lines[i:end])
        return None

    def same_as_fault(self, name: str, entry: dict, seen: tuple) -> str | None:
        """Return why a same-as entry is not complete, or None."""
        of = entry.get("of")
        if of not in self.pub or of in seen or entry.get("refs"):
            return "same-as needs `of` = an existing plain function and no refs"
        inner = self.fault_of(of, (*seen, name))
        return f"same-as {of}: {inner}" if inner else None

    def fault_of(self, name: str, seen: tuple = ()) -> str | None:
        """Return why a function is not complete, or None when it is complete."""
        e = self.entry(name)
        if e is None:
            return "has no entry"
        kind = e.get("kind")
        if kind not in KINDS:
            return f"kind must be one of {sorted(KINDS)}"
        if kind == "same-as":
            return self.same_as_fault(name, e, seen)
        sec = self.section(e)
        if sec is None:
            return "method heading is missing: write the section named by `method`"
        if kind in ("definition", "derived"):
            word = "Definition:" if kind == "definition" else "Derivation:"
            return None if word in sec else f"section needs a line with {word}"
        good = [
            r
            for r in e.get("refs", [])
            if r.get("read") in ("direct", "via")
            and r.get("role") != "see-also"
            and r.get("locator", "missing") not in ("", "missing")
        ]
        return None if good else "no ref with a locator that was read"

    def complete(self, name: str) -> bool:
        """Return True when the function is complete."""
        return self.fault_of(name) is None

    def work_read(self, key: str) -> int:
        """Return the highest read rank of the refs to a work."""
        ranks = [READ.get(str(r.get("read")), 0) for _, r in self.users(key)]
        return max(ranks, default=0)

    def users(self, key: str) -> list[tuple[str, dict]]:
        """Return the (function, ref) pairs that use a work."""
        return [
            (name, r)
            for name in sorted(self.funcs)
            for r in self.funcs[name].get("refs", [])
            if r.get("work") == key
        ]


def spec_cites(text: str) -> list[dict]:
    """Return the citations of a spec text: source line, work key and read value."""
    cites, cur = [], None
    for line in text.splitlines():
        if re.match(r"\s+- source:", line):
            cur = {"line": line.strip(), "work": None, "read": "none"}
            cites.append(cur)
        elif cur is not None and (m := re.match(r"\s{4}(work|read):\s*(\S+)", line)):
            cur[m.group(1)] = m.group(2).strip('"')
        elif re.match(r"\S", line):
            cur = None
    return cites


def check_specs(reg: Register) -> list[str]:
    """Check the `work` key and the `read` value of each spec citation."""
    faults = []
    for spec in sorted((reg.root / "spec").glob("*.yaml")):
        for c in spec_cites(read_text(spec)):
            key = c["work"]
            if key is None:
                faults.append(f"{spec.name}: citation {c['line'][:60]!r} needs `work: <key>`")
            elif key not in reg.works:
                faults.append(f"{spec.name}: citation names work {key}, not in works.toml")
            elif READ.get(c["read"], 9) > reg.work_read(key):
                faults.append(
                    f"{spec.name}: read {c['read']} for {key} says more than the register"
                )
    return faults


def check_works(reg: Register) -> list[str]:
    """Check the keys of each work."""
    need = ("kind", "authors", "title", "year", "checked")
    return [
        f"work {key}: needs {', '.join(need)} and a kind of {sorted(WORK_KINDS)}"
        for key, w in reg.works.items()
        if w.get("kind") not in WORK_KINDS or any(k not in w for k in need)
    ]


def check_refs(reg: Register, name: str, entry: dict) -> list[str]:
    """Check the refs of one entry."""
    faults = []
    for r in entry.get("refs", []):
        if r.get("work") not in reg.works:
            faults.append(f"{name}: ref names work {r.get('work')!r}, not in works.toml")
        if r.get("read") not in READ or r.get("role") not in ROLES:
            faults.append(f"{name}: ref needs read (direct, via, none) and role ({sorted(ROLES)})")
        if r.get("read") == "via" and r.get("via") not in reg.works:
            faults.append(f"{name}: a via ref needs `via` = the key of a work that was read")
        if r.get("read") in ("direct", "via") and r.get("locator", "missing") in ("", "missing"):
            faults.append(f"{name}: a direct or via ref needs a locator")
    return faults


def check_entries(reg: Register) -> list[str]:
    """Check that each entry names a function of src/ and has good refs."""
    faults = []
    for name, e in reg.funcs.items():
        if name.endswith("::*"):
            found = any(p.startswith(name[:-1]) for p in reg.pub)
        else:
            found = name in reg.pub
        if not found:
            faults.append(f"{name}: does not exist in src/; remove the entry")
        faults += check_refs(reg, name, e)
    return faults


def check_function(reg: Register, name: str) -> list[str]:
    """Check one public function against the entries and the gap list."""
    e, bad, ingap = reg.entry(name), reg.fault_of(name), name in reg.gaps
    if e is None:
        if ingap:
            return []
        return [
            (
                f"{name}: has no entry and is not in the gap list; write an entry in "
                f"functions.toml and a method section, or add `{name}<TAB>reason` "
                "to docs/missing-citations.txt"
            ),
        ]
    faults = []
    if e.get("kind") != "same-as" and reg.section(e) is None:
        faults.append(f"{name}: method heading {e.get('method')!r} is missing; write the section")
    elif bad and not ingap:
        faults.append(
            f"{name}: incomplete ({bad}); fix it or add `{name}<TAB>reason` "
            "to docs/missing-citations.txt",
        )
    if not bad and ingap:
        faults.append(f"{name}: complete, remove it from docs/missing-citations.txt")
    kinds = [reg.works.get(r.get("work"), {}).get("kind") for r in e.get("refs", [])]
    if ingap and kinds and set(kinds) == {"standard"} and OWNER_WORDS not in reg.gaps[name]:
        faults.append(f"{name}: only a paid standard; the reason must be {OWNER_WORDS!r}")
    return faults


def check_gaps(reg: Register) -> list[str]:
    """Check the names of the gap list."""
    faults = []
    for name in sorted(reg.gaps):
        if name not in reg.pub:
            faults.append(f"{name}: gap name does not exist in src/; remove it")
        if name not in reg.first:
            faults.append(
                f"{name}: gap name is not in docs/bibliography/first-gaps.txt; "
                "the file only gets shorter, so fix the function instead",
            )
    return faults


def check(reg: Register) -> list[str]:
    """Return the faults of the register."""
    faults = check_works(reg) + check_entries(reg)
    for name in sorted(reg.pub):
        faults += check_function(reg, name)
    return faults + check_gaps(reg) + check_specs(reg)


def render_bib(reg: Register) -> str:
    """Return works.bib."""
    out = []
    for key, w in reg.works.items():
        typ = "misc"
        if w["kind"] == "book":
            typ = "book"
        elif w["kind"] == "paper" and "container" in w:
            typ = "article"
        fields = {"author": " and ".join(w["authors"]), "title": w["title"], "year": w["year"]}
        fields.update({dst: w[src] for src, dst in BIB_FIELDS if src in w})
        fields["note"] = f"checked: {w['checked']}"
        body = ",\n".join(f"  {k} = {{{v}}}" for k, v in fields.items())
        out.append(f"@{typ}{{{re.sub(r'\W', '_', key)},\n{body}\n}}\n")
    return "\n".join(out)


def render_page(reg: Register) -> str:
    """Return docs/pages/bibliography.md."""
    done = sum(reg.complete(n) for n in reg.pub)
    out = [
        "# Sources of the methods",
        "",
        (
            f"This page is written by `tools/bibliography.py --write`. {done} of {len(reg.pub)} "
            "public functions are complete: a function is complete when its method is a definition "
            "or a derivation written in `docs/methods/`, or when a source that was read gives it. "
            "The other functions are in `docs/missing-citations.txt` with a reason."
        ),
        "",
    ]
    for key, w in reg.works.items():
        used = reg.users(key)
        out += [
            f"## {key}",
            "",
            f"{short(w)}: {w['title']} ({w['kind']}).",
            "",
            f"Checked: {w['checked']}.",
            "",
            f"Read state: {STATE_WORDS[reg.work_read(key)]}.",
            "",
            "Used by:" if used else "Used by: no function.",
            "",
        ]
        for n, r in used:
            out.append(
                f"- `{n}`: role {r['role']}, locator {r.get('locator', 'missing')}, "
                f"{READ_WORDS[r['read']]}",
            )
        out += [""] if used else []
    return "\n".join(out).rstrip("\n") + "\n"


def refs_lines(reg: Register, name: str) -> list[str]:
    """Return the text lines of the `# References` part of a function."""
    e = reg.need(name)
    if e["kind"] == "same-as":
        lines = [f"Method: the same as `{e['of']}`."]
    else:
        lines = [f"Method: `{e.get('method', '')}`.", f"Kind: {e['kind']}."]
    for r in e.get("refs", []):
        w = reg.works.get(r["work"], {})
        who = short(w) if w else r["work"]
        lines.append(
            f"{who}: {r['role']}, locator {r.get('locator', 'missing')}, {READ_WORDS[r['read']]}.",
        )
    if "note" in e:
        lines.append(f"Note: {e['note']}")
    lines.append("Complete." if reg.complete(name) else f"Gap: {reg.gaps.get(name, 'no reason')}.")
    return lines


def find_fn(lines: list[str], name: str) -> int | None:
    """Return the line index of the definition of a public function."""
    fn = name.rsplit("::", maxsplit=1)[-1]
    for i, line in enumerate(lines):
        m = FN.match(line)
        if m and m.group(2) == fn and ("::" in name) == bool(m.group(1)):
            return i
    return None


def rewrite_rust(reg: Register, text: str, names: list[str]) -> str:
    """Return the Rust text with the `# References` part of each named function."""
    lines = text.split("\n")
    for name in names:
        idx = find_fn(lines, name)
        if idx is None:
            continue
        hit = FN.match(lines[idx])
        if hit is None:
            continue
        pad = hit.group(1)
        top = idx
        while top > 0 and lines[top - 1].lstrip().startswith("#["):
            top -= 1
        end = top - 1
        if end < 0 or not lines[end].lstrip().startswith("///"):
            continue
        start = end
        while start > 0 and lines[start - 1].lstrip().startswith("///"):
            start -= 1
        for i in range(start, end + 1):
            if lines[i].strip() == "/// # References":
                cut = i - 1 if lines[i - 1].strip() == "///" else i
                del lines[cut : end + 1]
                end = cut - 1
                break
        block = [f"{pad}///", f"{pad}/// # References", f"{pad}///"]
        block += [f"{pad}/// {t}" for t in refs_lines(reg, name)]
        lines[end + 1 : end + 1] = block
    return "\n".join(lines)


def sources_line(reg: Register, name: str) -> str:
    """Return the `Sources` paragraph of a function for docs/pages/functions.md."""
    e = reg.need(name)
    parts = [f"same as `{e['of']}`"] if e["kind"] == "same-as" else []
    parts += [
        f"{short(reg.works.get(r['work'], {}))} ({r['role']}; {READ_WORDS[r['read']]})"
        for r in e.get("refs", [])
    ]
    link = e.get("method", "").replace("docs/", "../", 1)
    state = (
        "Complete." if reg.complete(name) else f"Not complete: {reg.gaps.get(name, 'no reason')}."
    )
    said = "; ".join(parts) or "a definition"
    return f"**Sources:** {said}. [How the function works]({link}). {state}"


def rewrite_page(reg: Register, text: str) -> str:
    """Return docs/pages/functions.md with a Sources paragraph for each function."""
    lines = text.split("\n")
    for name in sorted(reg.funcs):
        idx = next((i for i, t in enumerate(lines) if t == f"### {name}"), None)
        if idx is None:
            continue
        end = next((j for j in range(idx + 1, len(lines)) if lines[j].startswith("#")), len(lines))
        new = sources_line(reg, name)
        at = next((j for j in range(idx, end) if lines[j].startswith("**Sources:**")), None)
        method = next((j for j in range(idx, end) if lines[j].startswith("**Method:**")), None)
        if at is not None:
            lines[at] = new
        elif method is not None:
            lines[method + 1 : method + 1] = ["", new]
        else:
            lines[end:end] = [new, ""]
    return "\n".join(lines)


def rewrite_readme(reg: Register, text: str) -> str:
    """Return the README with the one `Sources` line."""
    done = sum(reg.complete(n) for n in reg.pub)
    line = (
        f"- Sources: {done} of {len(reg.pub)} public functions have a complete method record; "
        "the rest are listed with a reason in [the bibliography]"
        "(https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/bibliography.md)."
    )
    lines = [t for t in text.split("\n") if not t.startswith("- Sources: ")]
    at = next((i for i, t in enumerate(lines) if t.startswith("- Same bits")), None)
    if at is None:
        return text
    lines.insert(at + 1, line)
    return "\n".join(lines)


def generate(reg: Register) -> dict[Path, str]:
    """Return the generated files that differ from the files on disk."""
    root = reg.root
    out = {
        root / "docs/bibliography/works.bib": render_bib(reg),
        root / "docs/pages/bibliography.md": render_page(reg),
    }
    by_file: dict[Path, list[str]] = {}
    for name, path in reg.pub.items():
        if name in reg.funcs:
            by_file.setdefault(path, []).append(name)
    for path, names in by_file.items():
        out[path] = rewrite_rust(reg, read_text(path), names)
    for rel, func in (("docs/pages/functions.md", rewrite_page), ("README.md", rewrite_readme)):
        if (root / rel).is_file():
            out[root / rel] = func(reg, read_text(root / rel))
    return {p: t for p, t in out.items() if read_text(p) != t}


def main(argv: list[str]) -> int:
    """Run `--check` or `--write` and return the exit code."""
    root = Path(argv[argv.index("--root") + 1]).resolve() if "--root" in argv else DEFAULT_ROOT
    if "--write" in argv:
        for _ in range(2):
            for path, text in generate(Register(root)).items():
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(text, encoding="utf-8")
        return 0
    if "--check" not in argv:
        print(__doc__)
        return 2
    reg = Register(root)
    faults = check(reg)
    faults += [
        f"{p.relative_to(root)} differs from `--write`; run tools/bibliography.py --write"
        for p in sorted(generate(reg))
    ]
    for f in dict.fromkeys(faults):
        print("bibliography:", f)
    print(f"bibliography: {'FAIL' if faults else 'ok'}")
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
