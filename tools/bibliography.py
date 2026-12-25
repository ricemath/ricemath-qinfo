"""Source and method register of the public functions (standard library only).

python3 -I tools/bibliography.py --check   fail, with the name and what to write, on a fault
python3 -I tools/bibliography.py --write   write the generated files
Optional: --root DIR checks another tree (the tests use a small sample).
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
FN = re.compile(r"^(\s*)pub\s+(?:(?:const|unsafe)\s+)*fn\s+(\w+)")
IMPL = re.compile(r"^impl(?:<[^>]*>)?\s+(\w+)(?:<[^>]*>)?\s*\{")


def slug(heading: str) -> str:
    """Return the anchor of a Markdown heading."""
    return re.sub(r"[^a-z0-9_-]", "", heading.strip().lower().replace(" ", "-"))


def read_text(path: Path) -> str:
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
    gaps = {}
    for line in read_text(path).splitlines():
        if line.strip():
            name, _, reason = line.partition("\t")
            gaps[name.strip()] = reason.strip()
    return gaps


class Register:
    """The register files of one tree."""

    def __init__(self, root: Path):
        self.root = root
        bib = root / "docs/bibliography"
        self.works = tomllib.loads(read_text(bib / "works.toml") or "")
        self.funcs = tomllib.loads(read_text(bib / "functions.toml") or "")
        self.gaps = load_gaps(root / "docs/missing-citations.txt")
        self.first = set(load_gaps(bib / "first-gaps.txt"))
        self.pub = public_functions(root)

    def entry(self, name: str):
        if name in self.funcs:
            return self.funcs[name]
        return self.funcs.get(name.split("::")[0] + "::*") if "::" in name else None

    def section(self, entry) -> str | None:
        """Return the text of the method section, or None when it is missing."""
        file, _, anchor = entry.get("method", "").partition("#")
        lines = read_text(self.root / file).splitlines()
        for i, line in enumerate(lines):
            if line.startswith("## ") and slug(line[3:]) == anchor:
                end = next((j for j in range(i + 1, len(lines)) if lines[j].startswith("## ")), len(lines))
                return "\n".join(lines[i:end])
        return None

    def faults_of(self, name: str, seen=()) -> list[str]:
        """Return why a function is not complete (empty list: complete)."""
        e = self.entry(name)
        if e is None:
            return ["has no entry"]
        kind = e.get("kind")
        if kind not in KINDS:
            return [f"kind must be one of {sorted(KINDS)}"]
        if kind == "same-as":
            of = e.get("of")
            if of not in self.pub or of in seen or e.get("refs"):
                return ["same-as needs `of` = an existing plain function and no refs"]
            inner = self.faults_of(of, (*seen, name))
            return [f"same-as {of}: {inner[0]}"] if inner else []
        sec = self.section(e)
        if sec is None:
            return ["method heading is missing: write the section named by `method`"]
        if kind in ("definition", "derived"):
            word = "Definition:" if kind == "definition" else "Derivation:"
            return [] if word in sec else [f"section needs a line with {word}"]
        good = [r for r in e.get("refs", []) if r.get("read") in ("direct", "via")
                and r.get("locator", "missing") not in ("", "missing") and r.get("role") != "see-also"]
        return [] if good else ["no ref with a locator that was read"]

    def complete(self, name: str) -> bool:
        return not self.faults_of(name)

    def work_read(self, key: str) -> int:
        ranks = [READ.get(r.get("read"), 0) for e in self.funcs.values() for r in e.get("refs", []) if r.get("work") == key]
        return max(ranks, default=0)

    def users(self, key: str):
        for name in sorted(self.funcs):
            for r in self.funcs[name].get("refs", []):
                if r.get("work") == key:
                    yield name, r


def short(work: dict) -> str:
    names = [a.split(",")[0] for a in work.get("authors", [])]
    who = names[0] if len(names) == 1 else f"{names[0]} and {names[1]}" if len(names) == 2 else f"{names[0]} et al."
    year = str(work.get("year", ""))
    return who if year in ("", "unknown") else f"{who} ({year})"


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
    faults = []
    for spec in sorted((reg.root / "spec").glob("*.yaml")):
        for c in spec_cites(read_text(spec)):
            key = c["work"]
            if key is None:
                faults.append(f"{spec.name}: citation {c['line'][:60]!r} needs `work: <key>`")
            elif key not in reg.works:
                faults.append(f"{spec.name}: citation names work {key}, not in works.toml")
            elif READ.get(c["read"], 9) > reg.work_read(key):
                faults.append(f"{spec.name}: read {c['read']} for {key} says more than the register")
    return faults


def check(reg: Register) -> list[str]:
    faults = []
    for key, w in reg.works.items():
        if w.get("kind") not in WORK_KINDS or not w.get("authors") or not w.get("title") or "year" not in w or "checked" not in w:
            faults.append(f"work {key}: needs kind, authors, title, year and checked")
    for name, e in reg.funcs.items():
        probe = name[:-1] if name.endswith("::*") else name
        if not any(p.startswith(probe) if name.endswith("::*") else p == probe for p in reg.pub):
            faults.append(f"{name}: does not exist in src/; remove the entry")
        for r in e.get("refs", []):
            if r.get("work") not in reg.works:
                faults.append(f"{name}: ref names work {r.get('work')!r}, not in works.toml")
            if r.get("read") not in READ or r.get("role") not in ROLES:
                faults.append(f"{name}: ref needs read (direct, via, none) and role ({sorted(ROLES)})")
            if r.get("read") == "via" and r.get("via") not in reg.works:
                faults.append(f"{name}: via ref needs `via` = the key of a work that was read")
            if r.get("read") in ("direct", "via") and r.get("locator", "missing") in ("", "missing"):
                faults.append(f"{name}: a direct or via ref needs a locator")
    for name in sorted(reg.pub):
        e, bad, ingap = reg.entry(name), reg.faults_of(name), name in reg.gaps
        if e is None:
            if not ingap:
                faults.append(f"{name}: has no entry and is not in the gap list; write an entry in functions.toml and a "
                              f"method section, or add `{name}<TAB>reason` to docs/missing-citations.txt")
            continue
        if e.get("kind") != "same-as" and reg.section(e) is None:
            faults.append(f"{name}: method heading {e.get('method')!r} is missing; write the section")
        elif bad and not ingap:
            faults.append(f"{name}: incomplete ({bad[0]}); fix it or add `{name}<TAB>reason` to docs/missing-citations.txt")
        if not bad and ingap:
            faults.append(f"{name}: complete, remove it from docs/missing-citations.txt")
        if e.get("refs") and ingap and all(reg.works.get(r.get("work"), {}).get("kind") == "standard" for r in e["refs"]) \
                and OWNER_WORDS not in reg.gaps[name]:
            faults.append(f"{name}: only a paid standard; the reason must be {OWNER_WORDS!r}")
    for name in sorted(reg.gaps):
        if name not in reg.pub:
            faults.append(f"{name}: gap name does not exist in src/; remove it")
        if name not in reg.first:
            faults.append(f"{name}: gap name is not in docs/bibliography/first-gaps.txt; the file only gets shorter, fix the function instead")
    faults += check_specs(reg)
    return faults


def bib_name(key: str) -> str:
    return re.sub(r"\W", "_", key)


def render_bib(reg: Register) -> str:
    out = []
    for key, w in reg.works.items():
        typ = "book" if w["kind"] == "book" else "article" if w["kind"] == "paper" and "container" in w else "misc"
        fields = {"author": " and ".join(w["authors"]), "title": w["title"], "year": w["year"]}
        for src, dst in (("container", "journal"), ("volume", "volume"), ("issue", "number"), ("pages", "pages"),
                         ("publisher", "publisher"), ("edition", "edition"), ("doi", "doi"), ("url", "url")):
            if src in w:
                fields[dst] = w[src]
        fields["note"] = f"checked: {w['checked']}"
        body = ",\n".join(f"  {k} = {{{v}}}" for k, v in fields.items())
        out.append(f"@{typ}{{{bib_name(key)},\n{body}\n}}\n")
    return "\n".join(out)


def state_words(reg: Register, name: str) -> str:
    bad = reg.faults_of(name)
    return "complete" if not bad else f"not complete ({bad[0]}); reason: {reg.gaps.get(name, 'none written')}"


def render_page(reg: Register) -> str:
    done = sum(reg.complete(n) for n in reg.pub)
    out = ["# Sources of the methods", "",
           f"This page is written by `tools/bibliography.py --write`. {done} of {len(reg.pub)} public functions are complete: "
           "a function is complete when its method is a definition or a derivation written in `docs/methods/`, or when a "
           "source that was read gives it. The other functions are in `docs/missing-citations.txt` with a reason.", ""]
    for key, w in reg.works.items():
        out += [f"## {key}", "", f"{short(w)}: {w['title']} ({w['kind']}).", "",
                f"Checked: {w['checked']}.", "",
                f"Read state: {['not read', 'read through another work', 'read directly'][reg.work_read(key)]}.", ""]
        used = list(reg.users(key))
        out += ["Used by:" if used else "Used by: no function.", ""] if True else []
        out += [f"- `{n}`: role {r['role']}, locator {r.get('locator', 'missing')}, {READ_WORDS[r['read']]}" for n, r in used]
        out += [""] if used else []
    return "\n".join(out).rstrip("\n") + "\n"


def refs_lines(reg: Register, name: str) -> list[str]:
    e = reg.entry(name)
    link = e.get("method", "")
    if e["kind"] == "same-as":
        lines = [f"Method: the same as `{e['of']}`."]
    else:
        lines = [f"Method: `{link}`.", f"Kind: {e['kind']}."]
    for r in e.get("refs", []):
        w = reg.works.get(r["work"], {})
        lines.append(f"{short(w) if w else r['work']}: {r['role']}, locator {r.get('locator', 'missing')}, {READ_WORDS.get(r['read'], r['read'])}.")
    if "note" in e:
        lines.append(f"Note: {e['note']}")
    lines.append("Complete." if reg.complete(name) else f"Gap: {reg.gaps.get(name, 'no reason written')}.")
    return lines


def rewrite_rust(reg: Register, path: Path, text: str, names: list[str]) -> str:
    lines = text.split("\n")
    for name in names:
        fn = name.split("::")[-1]
        idx = next((i for i, l in enumerate(lines) if (m := FN.match(l)) and m.group(2) == fn
                    and (("::" in name) == bool(m.group(1)))), None)
        if idx is None:
            continue
        pad = FN.match(lines[idx]).group(1)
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
                end_cut = i - 1 if lines[i - 1].strip() == "///" else i
                del lines[end_cut:end + 1]
                end = end_cut - 1
                break
        block = [f"{pad}///", f"{pad}/// # References", f"{pad}///"] + [f"{pad}/// {l}" for l in refs_lines(reg, name)]
        lines[end + 1:end + 1] = block
    return "\n".join(lines)


def sources_line(reg: Register, name: str, rel: str) -> str:
    e = reg.entry(name)
    parts = []
    if e["kind"] == "same-as":
        parts.append(f"same as `{e['of']}`")
    for r in e.get("refs", []):
        w = reg.works.get(r["work"], {})
        parts.append(f"{short(w)} ({r['role']}; {READ_WORDS[r['read']]})")
    link = e.get("method", "").replace("docs/", "../", 1)
    return (f"**Sources:** {'; '.join(parts) if parts else 'a definition'}. "
            f"[How the function works](" + link + "). " + ("Complete." if reg.complete(name) else "Not complete: " + reg.gaps.get(name, "no reason written") + "."))


def rewrite_page(reg: Register, text: str) -> str:
    lines = text.split("\n")
    for name in sorted(reg.funcs):
        if "::" in name:
            continue
        idx = next((i for i, l in enumerate(lines) if l.strip("` ") == f"### {name}".strip("` ") or l == f"### {name}"), None)
        if idx is None:
            continue
        end = next((j for j in range(idx + 1, len(lines)) if lines[j].startswith("#")), len(lines))
        new = sources_line(reg, name, "")
        at = next((j for j in range(idx, end) if lines[j].startswith("**Sources:**")), None)
        if at is not None:
            lines[at] = new
            continue
        m = next((j for j in range(idx, end) if lines[j].startswith("**Method:**")), None)
        pos = m + 1 if m is not None else end
        while m is None and pos > idx + 1 and lines[pos - 1] == "":
            pos -= 1
        lines[pos:pos] = ["", new]
    return "\n".join(lines)


def generate(reg: Register) -> dict[Path, str]:
    root = reg.root
    out = {root / "docs/bibliography/works.bib": render_bib(reg), root / "docs/pages/bibliography.md": render_page(reg)}
    by_file: dict[Path, list[str]] = {}
    for name, path in reg.pub.items():
        if reg.entry(name) is not None and name in reg.funcs:
            by_file.setdefault(path, []).append(name)
    for path, names in by_file.items():
        old = read_text(path)
        new = rewrite_rust(reg, path, old, names)
        if new != old:
            out[path] = new
    page = root / "docs/pages/functions.md"
    if page.is_file():
        out[page] = rewrite_page(reg, read_text(page))
    readme = root / "README.md"
    if readme.is_file():
        done = sum(reg.complete(n) for n in reg.pub)
        line = (f"- Sources: {done} of {len(reg.pub)} public functions have a complete method record; "
                "the rest are listed with a reason in [the bibliography]"
                "(https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/bibliography.md).")
        lines = [l for l in read_text(readme).split("\n") if not l.startswith("- Sources: ")]
        at = next((i for i, l in enumerate(lines) if l.startswith("- Same bits")), None)
        if at is not None:
            lines.insert(at + 1, line)
            out[readme] = "\n".join(lines)
    return {p: t for p, t in out.items() if read_text(p) != t}


def main(argv: list[str]) -> int:
    root = Path(argv[argv.index("--root") + 1]).resolve() if "--root" in argv else DEFAULT_ROOT
    reg = Register(root)
    if "--write" in argv:
        for _ in range(2):
            for path, text in generate(Register(root)).items():
                path.write_text(text, encoding="utf-8")
        return 0
    if "--check" not in argv:
        print(__doc__)
        return 2
    faults = check(reg)
    for path in sorted(generate(reg)):
        faults.append(f"{path.relative_to(root)} differs from `--write`; run python3 -I tools/bibliography.py --write")
    for f in dict.fromkeys(faults):
        print("bibliography:", f)
    print(f"bibliography: {'FAIL' if faults else 'ok'}")
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
