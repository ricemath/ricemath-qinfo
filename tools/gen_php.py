"""Make the PHP package sources and the function parts of php/README.md from the C header.

Run `python3 -I tools/gen_php.py` to write the files and `--check` to find a stale file.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi/include/ricemath_qinfo.h"
SRC = ROOT / "php/src"
README = ROOT / "php/README.md"
FUNCTIONS_MD = ROOT / "docs/pages/functions.md"
NOTICE = "DO NOT EDIT: made by tools/gen_php.py from capi/include/ricemath_qinfo.h."
PREFIX = "rm_qinfo_"
BITS = {
    "shannon_entropy",
    "von_neumann_entropy",
    "renyi_entropy",
    "relative_entropy",
    "conditional_entropy",
    "mutual_information",
    "jensen_shannon_divergence",
    "log_negativity",
    "entanglement_of_formation",
}
PROTO = re.compile(r"^(int32_t|const char \*)\s*(rm_qinfo_\w+)\((.*)\);$")
PARAM = re.compile(r"^(const )?(\w+)\s*(\*)?\s*(\w+)$")


def read_header() -> tuple[str, list[dict]]:
    """Return the type declarations and the parsed functions of the header."""
    text = HEADER.read_text()
    types = []
    funcs = []
    for line in text.splitlines():
        if line.startswith("typedef "):
            types.append(line)
            continue
        m = PROTO.match(line)
        # The number forms of this language come with their own task.
        if m and any(m[2].endswith(suffix) and f" {m[2].removesuffix(suffix)}(" in text
                     for suffix in ("_ratio", "_i64")):
            continue
        if m:
            funcs.append(parse(m.group(1), m.group(2), m.group(3), line))
    return "\n".join(types), funcs


def parse(ret: str, name: str, args: str, line: str) -> dict:
    """Parse one prototype into slots (kind, name, c type)."""
    params = []
    if args.strip() != "void":
        for part in args.split(","):
            m = PARAM.match(part.strip())
            if not m:
                msg = f"cannot read parameter {part!r} of {name}"
                raise SystemExit(msg)
            params.append((bool(m.group(1)), m.group(2), bool(m.group(3)), m.group(4)))
    return {"name": name, "ret": ret, "line": line, "slots": slots_of(name, params)}


def slots_of(name: str, params: list[tuple]) -> list[tuple[str, str, str]]:
    """Turn the C parameters into slots: kind, name and C type."""
    slots = []
    i = 0
    while i < len(params):
        const, ctype, ptr, pname = params[i]
        if pname == "detail":
            break
        pair = i + 1 < len(params) and params[i + 1][3] == pname + "_len"
        real = ctype in ("double", "float")
        if not ptr:
            kind = "size" if ctype == "size_t" else "i32" if ctype == "int32_t" else "real"
        elif pair:
            kind = array_kind(ctype, const=const)
            i += 1
        elif ctype == "size_t":
            kind = "cnt"
        elif real:
            kind = "r3in" if const else "res"
        else:
            msg = f"unknown pointer parameter {pname} of {name}"
            raise SystemExit(msg)
        slots.append((kind, pname, ctype))
        i += 1
    return slots


def array_kind(ctype: str, *, const: bool) -> str:
    """Return the slot kind of a pointer with a length."""
    complex_type = ctype.startswith("rm_qinfo_complex")
    if const:
        if complex_type:
            return "cin"
        return {"int32_t": "i32in", "size_t": "sizein"}.get(ctype, "rin")
    return "cout" if complex_type else "rout"


def camel(name: str) -> str:
    """Return the PHP method name of a C name without the prefix."""
    full = name.removeprefix(PREFIX)
    f32 = full.endswith("_f32")
    parts = full.removesuffix("_f32").split("_")
    out = parts[0] + "".join(p.capitalize() for p in parts[1:])
    return out + ("F32" if f32 else "")


def php_params(fn: dict) -> list[tuple[str, str, str]]:
    """Return the PHP parameters: type, name and the C kind."""
    result = []
    for kind, name, _ in fn["slots"]:
        if kind in ("size", "i32"):
            enum = {"keep": "Subsystem", "which": "Subsystem", "channel": "QubitChannel"}
            result.append((enum.get(name, "int"), name, kind))
        elif kind == "real":
            result.append(("float", name, kind))
        elif kind in ("cin", "rin", "r3in", "i32in", "sizein"):
            result.append(("array", name, kind))
    return result


def outputs(fn: dict) -> list[tuple[str, str]]:
    """Return the returned outputs (kind, name); work buffers stay inside."""
    kinds = ("cout", "rout", "res", "cnt")
    return [(k, n) for k, n, _ in fn["slots"] if k in kinds and n != "work"]


def return_type(fn: dict) -> str:
    """Return the PHP return type of a function."""
    outs = [n for _, n in outputs(fn)]
    if "count" in outs:
        return "Counted"
    if "vectors" in outs:
        return "Eigen"
    if outs == ["result"]:
        return "array" if fn["name"].startswith(PREFIX + "bloch_vector") else "float"
    return "array"


def signature(fn: dict) -> str:
    """Return the PHP signature without the word function."""
    args = ", ".join(f"{t} ${n}" for t, n, _ in php_params(fn))
    return f"{camel(fn['name'])}({args}): {return_type(fn)}"


def slot_code(kind: str, name: str, fn: dict) -> str:
    """Return the PHP code of one slot."""
    arrays = {
        "paulis": "array_map(static fn (Pauli $p): int => $p->value, $paulis)",
        "keep": "array_map(static fn (bool $b): int => $b ? 1 : 0, $keep)",
    }
    if kind in ("size", "i32", "real"):
        value = f"${name}"
        if name in ("keep", "which", "channel") and kind == "i32":
            value += "->value"
        return f"['{kind}', '{name}', {value}]"
    if kind in ("cin", "rin", "r3in", "i32in", "sizein"):
        value = arrays.get(name, f"${name}") if kind == "i32in" else f"${name}"
        return f"['{kind}', '{name}', {value}]"
    if kind == "res":
        size = 3 if fn["name"].startswith(PREFIX + "bloch_vector") else 1
        return f"['res', 'result', {size}]"
    return f"['{kind}', '{name}']"


def method_code(fn: dict) -> str:
    """Return the PHP code of one method."""
    f32 = fn["name"].endswith("_f32")
    slots = ",\n".join(f"            {slot_code(k, n, fn)}" for k, n, _ in fn["slots"])
    outs = [n for _, n in outputs(fn)]
    rtype = return_type(fn)
    if rtype == "Counted":
        ret = "new Counted($o['count'], $o['arrays']['out'])"
    elif rtype == "Eigen":
        ret = "new Eigen($o['arrays']['values'], $o['arrays']['vectors'])"
    elif rtype == "float":
        ret = "$o['arrays']['result'][0]"
    else:
        ret = f"$o['arrays']['{outs[0]}']"
    prec = "single" if f32 else "double"
    doc = f"Call {fn['name']} ({prec} precision)."
    flag = "true" if f32 else "false"
    return (
        f"    /** {doc} */\n"
        f"    public static function {signature(fn)}\n    {{\n"
        f"        $o = Core::call('{fn['name']}', {flag}, [\n{slots},\n        ]);\n\n"
        f"        return {ret};\n    }}\n"
    )


def php_file(body: str) -> str:
    """Wrap a body in the head of a generated PHP file."""
    return (
        f"<?php\n// {NOTICE}\n\ndeclare(strict_types=1);\n\n"
        f"namespace RiceMath\\Qinfo;\n\n{body}"
    )


def qinfo_class(funcs: list[dict]) -> str:
    """Return the source of the class Qinfo."""
    methods = [method_code(f) for f in funcs if f["ret"] == "int32_t" and f["slots"] is not None
               and "detail" in f["line"]]
    body = (
        "/** The functions of the C library as static methods. */\n"
        "final class Qinfo\n{\n"
        "    /** Return the version of the native library. */\n"
        "    public static function version(): string\n    {\n"
        "        return Core::version(); // rm_qinfo_version\n    }\n\n"
        + "\n".join(methods)
        + "}\n"
    )
    return php_file(body)


def result_classes() -> dict[str, str]:
    """Return the source of the readonly result classes."""
    counted = (
        "/** Output entries and the count of the blocks that the library wrote. */\n"
        "final readonly class Counted\n{\n"
        "    /** @param list<float> $out */\n"
        "    public function __construct(public int $count, public array $out)\n    {\n    }\n}\n"
    )
    eigen = (
        "/** Eigenvalues and eigenvectors of a Hermitian matrix. */\n"
        "final readonly class Eigen\n{\n"
        "    /**\n     * @param list<float> $values\n     * @param list<float> $vectors\n     */\n"
        "    public function __construct(public array $values, public array $vectors)\n"
        "    {\n    }\n}\n"
    )
    return {"Counted.php": php_file(counted), "Eigen.php": php_file(eigen)}


def declarations(types: str, funcs: list[dict]) -> str:
    """Return the text of php/src/declarations.h."""
    lines = [f"/* {NOTICE} */"]
    lines += types.splitlines()
    lines += [f["line"] for f in funcs]
    return "\n".join(lines) + "\n"


def plain_words() -> dict[str, str]:
    """Return the plain-words paragraph of each section of docs/pages/functions.md."""
    found = {}
    for part in re.split(r"^### ", FUNCTIONS_MD.read_text(), flags=re.MULTILINE)[1:]:
        head, _, body = part.partition("\n")
        m = re.search(r"\*\*In plain words:\*\*[ \t]*(.*?)(?:\n\s*\n|\Z)", body, re.DOTALL)
        if m:
            found[head.strip("` ").lower()] = re.sub(r"\s+", " ", m.group(1)).strip()
    return found


def unit_of(fn: dict) -> str:
    """Return the unit of the result."""
    base = fn["name"].removeprefix(PREFIX).removesuffix("_f32")
    return "bits" if base in BITS else "no unit"


def input_text(fn: dict) -> str:
    """Describe the inputs with units."""
    notes = {
        "size": "`{n}`: a size, whole number",
        "i32": "`{n}`: a choice or a whole number",
        "real": "`{n}`: real number, no unit",
        "cin": "`{n}`: complex numbers as re, im pairs, no unit",
        "rin": "`{n}`: real numbers, no unit",
        "r3in": "`{n}`: real numbers, no unit",
        "i32in": "`{n}`: list of choices",
        "sizein": "`{n}`: list of sizes, whole numbers",
    }
    parts = [notes[k].format(n="$" + n) for _, n, k in php_params(fn)]
    return "; ".join(parts) if parts else "none"


def result_text(fn: dict) -> str:
    """Describe the result with its unit."""
    rtype = return_type(fn)
    unit = unit_of(fn)
    if rtype == "Counted":
        return "`Counted`: `count` and `out` (complex pairs), no unit"
    if rtype == "Eigen":
        return "`Eigen`: `values` and `vectors`, no unit"
    if rtype == "float":
        return f"float, {unit}"
    if fn["name"].startswith(PREFIX + "bloch_vector"):
        return "list of 3 floats, no unit"
    return f"list of floats ({unit})" if unit != "no unit" else "list of floats, no unit"


def bases(funcs: list[dict]) -> list[tuple[dict, dict]]:
    """Pair each double function with its float function."""
    byname = {f["name"]: f for f in funcs if "detail" in f["line"]}
    return [
        (f, byname[n + "_f32"])
        for n, f in byname.items()
        if not n.endswith("_f32") and n + "_f32" in byname
    ]


def table(funcs: list[dict]) -> str:
    """Return the function table of the page."""
    rows = ["| Method (and `F32` form) | Inputs | Result |", "| --- | --- | --- |"]
    for f, _ in bases(funcs):
        rows.append(f"| `{camel(f['name'])}` | {input_text(f)} | {result_text(f)} |")
    return "\n".join(rows)


def sections(funcs: list[dict]) -> str:
    """Return the function sections of the page."""
    plain = plain_words()
    out = []
    for f, _ in bases(funcs):
        key = f["name"].removeprefix(PREFIX)
        if key not in plain:
            continue
        out.append(
            f"### {camel(f['name'])}\n\n**In plain words:** {plain[key]}\n\n"
            f"**Call:** `Qinfo::{signature(f)}` and `Qinfo::{camel(f['name'])}F32`\n\n"
            f"**Inputs:** {input_text(f)}.\n\n**Result:** {result_text(f)}."
        )
    return "\n\n".join(out)


def splice(text: str, tag: str, content: str) -> str:
    """Put content between the two marker comments of a tag."""
    begin = f"<!-- {tag}:begin (made by tools/gen_php.py) -->"
    end = f"<!-- {tag}:end -->"
    head, found, rest = text.partition(begin)
    if not found:
        msg = f"marker {begin} is missing in php/README.md"
        raise SystemExit(msg)
    _, _, tail = rest.partition(end)
    return f"{head}{begin}\n{content}\n{end}{tail}"


def build() -> dict[Path, str]:
    """Return every generated file as path and text."""
    types, funcs = read_header()
    files = {
        SRC / "declarations.h": declarations(types, funcs),
        SRC / "Qinfo.php": qinfo_class(funcs),
    }
    for name, text in result_classes().items():
        files[SRC / name] = text
    page = README.read_text()
    page = splice(page, "table", table(funcs))
    page = splice(page, "sections", sections(funcs))
    files[README] = page
    return files


def main(argv: list[str]) -> int:
    """Write the files, or with --check compare them."""
    files = build()
    stale = [p for p, t in files.items() if not p.exists() or p.read_text() != t]
    if "--check" in argv:
        for p in stale:
            print(f"stale: {p.relative_to(ROOT)}")
        return 1 if stale else 0
    for p in stale:
        p.write_text(files[p])
        print(f"wrote {p.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
