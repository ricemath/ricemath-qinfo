# Exact numbers stay integer ratios; decimal literals must be dyadic unless marked.
# cited:/cited-begin:/cited-end mark measurements; exact-ok: marks algorithm limits.
# exact-ok-begin:/exact-ok-end mark constant tables with a formula or generator.
"""Check scoped Rust code for rounded decimal literals using only the standard library."""

from __future__ import annotations

import re
import sys
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
NONCODE = re.compile(
    r'//[^\n]*|/\*|(?:br|cr|r)(?P<hashes>\#*)"'
    r'|(?:b|c)?"(?:\\[\s\S]|[^"\\])*"'
    r"|b?'(?:\\(?:u\{[\da-fA-F_]+\}|x[\da-fA-F]{2}|[^\n])|[^'\\\n])'"
    r"|[A-Za-z_][A-Za-z_0-9]*"
)
NUMBER = re.compile(
    r"(?P<identifier>[A-Za-z_][A-Za-z_0-9]*)"
    r"|(?P<base>0[xob][A-Za-z_0-9]+)"
    r"|(?P<number>\d[\d_]*(?:\.(?![.A-Za-z_])[\d_]*)?"
    r"(?:[eE][+-]?_*\d[\d_]*)?(?:f(?:32|64)|[iu](?:8|16|32|64|128|size))?)"
)
MARK = re.compile(r"(cited|exact-ok)(-begin)?:\s*(.*)")


def block_end(text: str, start: int) -> int:
    """Find the end of a Rust block comment, including nested block comments."""
    depth = 1
    position = start + 2
    while depth:
        match = re.search(r"/\*|\*/", text[position:])
        if match is None:
            return len(text)
        position += match.end()
        depth += 1 if match.group() == "/*" else -1
    return position


def mask_noncode(text: str) -> tuple[str, dict[int, str]]:
    """Blank comments and literals, preserving newlines and real line comments."""
    chunks: list[str] = []
    comments: dict[int, str] = {}
    position = 0
    while (match := NONCODE.search(text, position)) is not None:
        start, end = match.span()
        spelling = match.group()
        chunks.append(text[position:start])
        if spelling == "/*":
            end = block_end(text, start)
        elif match.group("hashes") is not None:
            closing = '"' + match.group("hashes")
            found = text.find(closing, end)
            end = len(text) if found == -1 else found + len(closing)
        elif spelling.startswith("//"):
            comments[text.count("\n", 0, start) + 1] = spelling[2:].strip()
        elif re.fullmatch(r"[A-Za-z_][A-Za-z_0-9]*", spelling):
            chunks.append(spelling)
            position = end
            continue
        chunks.append(re.sub(r"[^\n]", " ", text[start:end]))
        position = end
    chunks.append(text[position:])
    return "".join(chunks), comments


def rounded_literals(code: str) -> list[str]:
    """Return decimal number tokens whose exact rational denominator is not dyadic."""
    rounded: list[str] = []
    for match in NUMBER.finditer(code):
        literal = match.group("number")
        if literal is None:
            continue
        if re.search(r"[iu](?:8|16|32|64|128|size)$", literal):
            continue
        prefix = code[: match.start()].rstrip()
        if prefix.endswith(".") and not prefix.endswith(".."):
            continue
        if not any(char in literal for char in ".eEf"):
            continue
        value = re.sub(r"f(?:32|64)$", "", literal).replace("_", "")
        denominator = Fraction(value).denominator
        if denominator & (denominator - 1):
            rounded.append(literal)
    return rounded


def apply_mark(comment: str, active: set[str], where: str, errors: list[str]) -> bool:
    """Update marked regions and report empty citations or reasons."""
    match = MARK.fullmatch(comment)
    if match is not None:
        kind, begin, reason = match.groups()
        if not reason.strip():
            errors.append(f"{where}: {kind}{begin or ''}: needs text after the colon")
        elif begin:
            active.add(kind)
        else:
            return True
    elif comment in {"cited-end", "exact-ok-end"}:
        active.discard(comment.removesuffix("-end"))
    return False


def check_text(text: str, path: str) -> list[str]:
    """Return diagnostics for nonexact decimals and empty marks in Rust text."""
    code, comments = mask_noncode(text)
    errors: list[str] = []
    active: set[str] = set()
    for line_number, line in enumerate(code.splitlines(), 1):
        if line.strip() == "#[cfg(test)]":
            break
        where = f"{path}:{line_number}"
        marked = bool(active)
        inline = apply_mark(comments.get(line_number, ""), active, where, errors)
        if not marked and not inline:
            errors.extend(
                f"{where}: literal {literal} is not exact; use a fraction or mark"
                for literal in rounded_literals(line)
            )
    return errors


def self_test() -> None:
    """Exercise every required Rust spelling and mark without reading the scope."""
    passes = (
        "1.0 / 3.0",
        "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
        "0.1; // cited: Smith 1990",
        "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
        "1e-18; // exact-ok: stop limit",
        "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
        "7 + 0xFF + 0b1 + 0o7 + 1_000 + 1usize + 2_isize + 3u128",
        "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8",
        '"0.1"; // 0.1\n/* 0.1 /* 0.1 */ 0.1 */ r#"0.3"#',
        "3f64 + 2_f32 + 1_000.5",
        "#[cfg(test)]\n0.3",
        "fn f<'a>(x: &'a f64) {}",
        'br###"0.1 " // cited: /* 0.2 */"###; c"0.1"; b\'0\'; \'\\n\'',
        '"first\n#[cfg(test)]\nlast"; 0.5',
        "0xdead_beef_u64 + 0o777u16 + 0b101_u32 + 1_0f64 + 4_f32 + 1e_3",
        "pair . 0 + pair.1 . 0; 1..=2; 1_u64.max(2); 1.evil()",
        "// exact-ok-begin: generator\n0.3\n// exact-ok-end\n0.5",
        (
            "// cited-begin: source\n// exact-ok-begin: formula\n0.3\n"
            "// cited-end\n0.1\n// exact-ok-end"
        ),
    )
    failures = (
        "0.3333333333333333",
        "0.1_f64",
        "0.1f32",
        "1e-7",
        "2.5e-3",
        "3.1_41",
        "1_000.1",
        "1.1e0",
        "0.1; // cited:",
        "0.1; // exact-ok:",
        "// cited-begin:",
        "// cited-begin: x\n0.1\n// cited-end\n0.1",
        "0.1; // note: cited: x",
        "1e-_7",
        "// exact-ok-begin:",
        "// cited:   ",
        "// exact-ok: \t",
        "0.1; /* cited: x */",
        '"// cited-begin: source"; 0.1',
        'r#"// cited-begin: source"#; 0.1',
        '"#[cfg(test)]";\n0.1',
        "/*\n#[cfg(test)]\n*/\n0.1",
        "1.max(0.1)",
        "1..0.1",
        "// exact-ok-begin: formula\n0.3\n// exact-ok-end\n0.1",
        "/* outer /* // cited-begin: source */ 0.1 */ 0.1",
    )
    for text in passes:
        assert not check_text(text, "case.rs"), text
    for text in failures:
        assert check_text(text, "case.rs"), text
    assert check_text("\n0.3333333333333333", "case.rs") == [
        "case.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    ]
    print("check_exact_numbers self-test: ok")


def check_scope() -> int:
    """Read repository-relative scope paths and return a failing status on any error."""
    errors: list[str] = []
    try:
        paths = (ROOT / "tools/exact_scope.txt").read_text(encoding="utf-8").splitlines()
        for entry in paths:
            if not entry.strip():
                continue
            path = ROOT / entry
            if Path(entry).is_absolute() or not path.resolve().is_relative_to(ROOT):
                errors.append(f"{entry}: scope path must be relative to the repository")
                break
            if not path.is_file():
                errors.append(f"{entry}: scope path is not a file")
                break
            errors.extend(check_text(path.read_text(encoding="utf-8"), entry))
    except OSError as error:
        errors.append(str(error))
    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 1
    print("check_exact_numbers: ok")
    return 0


def main() -> int:
    """Run the memory-only self-test or the scoped repository check."""
    if sys.argv[1:] == ["--self-test"]:
        self_test()
        return 0
    if sys.argv[1:]:
        print("usage: check_exact_numbers.py [--self-test]", file=sys.stderr)
        return 2
    return check_scope()


if __name__ == "__main__":
    sys.exit(main())
