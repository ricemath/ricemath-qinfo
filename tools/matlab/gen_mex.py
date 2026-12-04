"""Write the MEX gateway table and the MATLAB wrappers from the C header.

Usage: python3 -I tools/matlab/gen_mex.py [--check | --list | --list-skipped]
"""

import difflib
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
HEADER = ROOT / "capi/include/ricemath_qinfo.h"
OUT = ROOT / "matlab/generated"
TABLE = OUT / "ricemath_qinfo_mex_table.h"
WRAP = OUT / "+ricemath/+qinfo"
COPYRIGHT = "% Copyright (c) 2026 Kevin J. Rice"
PROTO = re.compile(r"^int32_t rm_qinfo_(\w+)\((.*)\);$")
# Scratch complex entries as a multiple of d*d, from docs/c-api.md.
WORK = {
    "hermitian_eigenvalues": 1, "psd_sqrt": 2, "von_neumann_entropy": 1,
    "renyi_entropy": 1, "relative_entropy": 3, "fidelity": 4, "trace_distance": 2,
    "bures_distance": 4, "purity": 0, "shannon_entropy": 0, "hilbert_schmidt_distance": 0,
}
# Fixed-size functions: (entries of the first input, scratch entries, out entries).
FIXED = {
    "concurrence": (16, 64, 1), "entanglement_of_formation": (16, 64, 1),
    "bloch_vector": (4, 0, 3), "density_from_bloch": (3, 0, 4),
}
ACCEPT = {"d", "detail", "out", "work", "result", "values"}
LEN_NAMES = {"out_len": "olen", "work_len": "wlen", "values_len": "olen"}
Params = list[tuple[str, str]]


def parse(text: str) -> list[tuple[str, Params]]:
    """Return (name, [(ctype, pname)]) for each f64 export."""
    found = []
    for line in text.splitlines():
        m = PROTO.match(line)
        if not m or m.group(1).endswith("_f32"):
            continue
        params = []
        for part in m.group(2).split(","):
            ctype, pname = part.strip().rsplit(" ", 1)
            if pname.startswith("*"):
                ctype, pname = ctype + " *", pname[1:]
            params.append((ctype.replace("  ", " "), pname))
        found.append((m.group(1), params))
    return found


def describe(name: str, params: Params) -> dict | None:
    """Return a descriptor dict, or None when the function is left out."""
    ins = []
    scalars = 0
    for ctype, pname in params:
        if pname.endswith("_len") or pname in ACCEPT:
            continue
        if ctype.startswith("const rm_qinfo_complex"):
            ins.append((pname, 0))
        elif ctype.startswith("const double"):
            ins.append((pname, 1))
        elif ctype == "double":
            scalars += 1
        else:
            return None
    if not ins or len(ins) > 2 or scalars > 1:
        return None
    if name in FIXED:
        a, w, o = FIXED[name]
        return {"ins": ins, "s": scalars, "rule": 0, "a": a, "w": w, "o": o,
                "oc": name == "density_from_bloch"}
    if name not in WORK:
        return None
    names = [p for _, p in params]
    outc = "out" in names
    outv = "values" in names
    return {"ins": ins, "s": scalars, "rule": 2 if ins[0][1] == 1 else 1, "a": 0,
            "w": WORK[name], "o": 0, "oc": outc, "ov": outv}


def call_arg(ctype: str, pname: str, slot: int, *, single: bool) -> tuple[str, int]:
    """Return the C argument text for one parameter and the next input slot."""
    t = "float" if single else "double"
    c = "rm_qinfo_complex_f32" if single else "rm_qinfo_complex"
    fixed = {"d": "d", "detail": "det", "out": f"({c} *)out", "work": f"({c} *)work"}
    if pname in fixed:
        return fixed[pname], slot
    if pname.endswith("_len"):
        return LEN_NAMES.get(pname, f"ilen[{slot - 1}]"), slot
    if ctype.startswith("const rm_qinfo_complex"):
        return f"(const {c} *)in[{slot}]", slot + 1
    if ctype.startswith("const double"):
        return f"(const {t} *)in[{slot}]", slot + 1
    if ctype == "double":
        return f"({t})s", slot
    return f"({t} *)out", slot


def thunk(name: str, params: Params) -> str:
    """Return the C call function of one export."""
    lines = []
    for sp in (0, 1):
        args = []
        slot = 0
        for ctype, pname in params:
            text, slot = call_arg(ctype, pname, slot, single=bool(sp))
            args.append(text)
        suffix = "_f32" if sp else ""
        lines.append(f"    if (sp == {sp}) {{\n"
                     f"        return rm_qinfo_{name}{suffix}({', '.join(args)});\n    }}")
    body = "\n".join(lines)
    return (
        f"static int32_t call_{name}(int sp, size_t d, const void *const *in,"
        " const size_t *ilen,\n"
        "                       double s, void *out, size_t olen, void *work, size_t wlen,\n"
        "                       rm_qinfo_error_detail *det)\n{\n"
        "    (void)d;\n    (void)in;\n    (void)ilen;\n    (void)s;\n    (void)out;\n"
        "    (void)olen;\n    (void)work;\n    (void)wlen;\n"
        f"{body}\n    return RM_QINFO_UNKNOWN_ERROR;\n}}\n"
    )


def bind_all() -> tuple[list, list[str]]:
    """Return the bound functions and the names left out."""
    bound, skipped = [], []
    for name, params in parse(HEADER.read_text()):
        desc = describe(name, params)
        if desc is None:
            skipped.append(name)
        else:
            bound.append((name, params, desc))
    return bound, skipped


def table_row(n: str, d: dict) -> str:
    """Return the table row of one function."""
    w = d["w"]
    fields = [len(d["ins"]), d["s"], d["rule"], d["ins"][0][1], int(d["oc"])]
    head = ", ".join(str(f) for f in fields)
    tail = f"{d['a']}u, {w if d['rule'] else 0}u, {0 if d['rule'] else w}u, {d['o']}u"
    return f'    {{"{n}", call_{n}, {head}, {tail}, {int(bool(d.get("ov")))}}},'


def table_text(bound: list) -> str:
    """Return the text of the gateway table header."""
    out = ["/* Generated by python3 -I tools/matlab/gen_mex.py. Do not edit by hand. */",
           "#ifndef RICEMATH_QINFO_MEX_TABLE_H", "#define RICEMATH_QINFO_MEX_TABLE_H",
           '#include "ricemath_qinfo.h"', ""]
    out += [thunk(n, p) for n, p, _ in bound]
    out.extend((
        (
            "typedef int32_t (*call_fn)(int, size_t, const void *const *, const size_t *,"
            " double,\n"
            "                         void *, size_t, void *, size_t,"
            " rm_qinfo_error_detail *);"
        ),
        (
            "typedef struct {\n    const char *name;\n    call_fn call;\n    int nin;\n"
            "    int has_s;\n    int rule;\n    int a_real;\n    int out_cplx;\n"
            "    size_t a_fixed;\n    size_t w_mul;\n"
            "    size_t w_fixed;\n    size_t o_fixed;\n    int o_vec;\n} fn_desc;"
        ),
        "static const fn_desc FN_TABLE[] = {",
    ))
    out += [table_row(n, d) for n, _, d in bound]
    out.extend(("};", f"#define FN_COUNT {len(bound)}", "#endif\n"))
    return "\n".join(out)


def wrapper_text(name: str, desc: dict) -> str:
    """Return the text of one MATLAB wrapper."""
    ins = [p for p, _ in desc["ins"]]
    scalar = (["alpha"] if name == "renyi_entropy" else ["p"]) if desc["s"] else []
    names = ins + scalar
    args = ", ".join(names)
    unit = " (bits)" if "entropy" in name else ""
    calls = "".join(", " + a for a in names)
    return "\n".join([
        f"function result = {name}({args})",
        f"% {name.upper()}  Call rm_qinfo_{name} of the C library.",
        f"%   result = ricemath.qinfo.{name}({args})",
        f"%   Inputs: {args}; a double or single array (matrices are d x d, unitless).",
        f"%   Output: result, in the class of the inputs{unit}.",
        "%   Errors: ricemath:qinfo:invalid_input, no_value, null_pointer, panic, unknown_error.",
        COPYRIGHT,
        f"result = ricemath_qinfo_call('{name}'{calls});",
        "end", ""])


def version_text() -> str:
    """Return the text of the version wrapper."""
    lines = [
        "function text = version()",
        "% VERSION  Version text of the ricemath-qinfo core behind the C library.",
        "%   text = ricemath.qinfo.version()",
        "%   Output: text, a character row vector.",
        "%   Errors: none.",
        COPYRIGHT,
        "text = ricemath_qinfo_call('version');",
        "end", ""]
    return "\n".join(lines)


def render() -> tuple[dict, list, list[str]]:
    """Return the generated files (path to text), the bound list and the skipped names."""
    bound, skipped = bind_all()
    files = {TABLE: table_text(bound), OUT / "miss_hit.cfg": "enable: false\n",
             WRAP / "version.m": version_text()}
    for n, _, d in bound:
        files[WRAP / (n + ".m")] = wrapper_text(n, d)
    return files, bound, skipped


def check(files: dict) -> int:
    """Print a diff for each changed or stale file; return 1 when there is one."""
    bad = 0
    for path, text in files.items():
        have = path.read_text() if path.exists() else ""
        if have != text:
            bad = 1
            sys.stdout.writelines(difflib.unified_diff(
                have.splitlines(keepends=True), text.splitlines(keepends=True),
                str(path), "generated"))
    for p in WRAP.glob("*.m") if WRAP.exists() else []:
        if p not in files:
            bad = 1
            print(f"stale file: {p}")
    return bad


def main(argv: list[str]) -> int:
    """Run the command given in argv."""
    files, bound, skipped = render()
    if "--list" in argv:
        print(*(n for n, _, _ in bound), sep="\n")
    elif "--list-skipped" in argv:
        print(*skipped, sep="\n")
    elif "--check" in argv:
        return check(files)
    else:
        for path, text in files.items():
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
