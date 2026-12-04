#!/usr/bin/env python3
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
    "bures_distance": 4, "purity": 0, "hilbert_schmidt_distance": 0,
}
# Fixed-size functions: (entries of the first input, scratch entries, out entries).
FIXED = {
    "concurrence": (16, 64, 1), "entanglement_of_formation": (16, 64, 1),
    "bloch_vector": (4, 0, 3), "density_from_bloch": (3, 0, 4),
}
ACCEPT = {"d", "detail", "out", "work", "result", "values"}


def parse(text):
    """Return (name, [(ctype, pname)]) for each f64 export."""
    found = []
    for line in text.splitlines():
        m = PROTO.match(line)
        if not m or m.group(1).endswith("_f32"):
            continue
        params = []
        for part in m.group(2).split(","):
            part = part.strip()
            ctype, pname = part.rsplit(" ", 1)
            if pname.startswith("*"):
                ctype, pname = ctype + " *", pname[1:]
            params.append((ctype.replace("  ", " "), pname))
        found.append((m.group(1), params))
    return found


def describe(name, params):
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
        return {"ins": ins, "s": scalars, "rule": 0, "a": a, "w": w, "o": o, "oc": name == "density_from_bloch"}
    if name not in WORK:
        return None
    names = [p for _, p in params]
    real_in = ins[0][1] == 1
    outc = "out" in names
    outv = "values" in names
    return {"ins": ins, "s": scalars, "rule": 2 if real_in else 1, "a": 0, "w": WORK[name],
            "o": 0, "oc": outc, "ov": outv, "ocount": "d*d" if outc else ("d" if outv else "1")}


def call_text(params, sp):
    args = []
    slot = 0
    for ctype, pname in params:
        if pname == "d":
            args.append("d")
        elif pname == "detail":
            args.append("det")
        elif pname.endswith("_len"):
            args.append(["alen", "blen"][slot - 1] if not pname.startswith(("out", "work", "values")) else pname)
        elif ctype.startswith("const rm_qinfo_complex") or ctype.startswith("const double"):
            args.append(["a", "b"][slot])
            slot += 1
        elif ctype == "double":
            args.append("s")
        elif pname in ("out", "work", "values", "result"):
            args.append(pname if pname in ("out", "work") else "res")
    del sp
    return args


def thunk(name, params, d):
    lines = []
    for sp in (0, 1):
        t = "float" if sp else "double"
        c = "rm_qinfo_complex_f32" if sp else "rm_qinfo_complex"
        suffix = "_f32" if sp else ""
        args = []
        slot = 0
        for ctype, pname in params:
            if pname == "d":
                args.append("d")
            elif pname == "detail":
                args.append("det")
            elif pname.endswith("_len"):
                args.append({"out_len": "olen", "work_len": "wlen", "values_len": "olen"}.get(
                    pname, "ilen[%d]" % (slot - 1)))
            elif ctype.startswith("const rm_qinfo_complex"):
                args.append("(const %s *)in[%d]" % (c, slot))
                slot += 1
            elif ctype.startswith("const double"):
                args.append("(const %s *)in[%d]" % (t, slot))
                slot += 1
            elif ctype == "double":
                args.append("(%s)s" % t)
            elif pname == "out":
                args.append("(%s *)out" % c)
            elif pname == "work":
                args.append("(%s *)work" % c)
            else:
                args.append("(%s *)out" % t)
        lines.append("    if (sp == %d) {\n        return rm_qinfo_%s%s(%s);\n    }" % (
            sp, name, suffix, ", ".join(args)))
    del d
    return ("static int32_t call_%s(int sp, size_t d, const void *const *in, const size_t *ilen,\n"
            "                       double s, void *out, size_t olen, void *work, size_t wlen,\n"
            "                       rm_qinfo_error_detail *det)\n{\n%s\n    return RM_QINFO_UNKNOWN_ERROR;\n}\n"
            % (name, "\n".join(lines)))


def bind_all():
    bound, skipped = [], []
    for name, params in parse(HEADER.read_text()):
        desc = describe(name, params)
        if desc is None:
            skipped.append(name)
        else:
            bound.append((name, params, desc))
    return bound, skipped


def table_text(bound):
    out = ["/* Generated by python3 -I tools/matlab/gen_mex.py. Do not edit by hand. */",
           "#ifndef RICEMATH_QINFO_MEX_TABLE_H", "#define RICEMATH_QINFO_MEX_TABLE_H",
           '#include "ricemath_qinfo.h"', ""]
    out += [thunk(n, p, d) for n, p, d in bound]
    out.append("typedef int32_t (*call_fn)(int, size_t, const void *const *, const size_t *, double,\n"
               "                         void *, size_t, void *, size_t, rm_qinfo_error_detail *);")
    out.append("typedef struct {\n    const char *name;\n    call_fn call;\n    int nin;\n    int has_s;\n"
               "    int rule;\n    int a_real;\n    int out_cplx;\n    size_t a_fixed;\n    size_t w_mul;\n"
               "    size_t w_fixed;\n    size_t o_fixed;\n    int o_vec;\n} fn_desc;")
    out.append("static const fn_desc FN_TABLE[] = {")
    for n, _, d in bound:
        out.append('    {"%s", call_%s, %d, %d, %d, %d, %d, %du, %du, %du, %du, %d},' % (
            n, n, len(d["ins"]), d["s"], d["rule"], d["ins"][0][1], 1 if d["oc"] else 0,
            d["a"], d["w"] if d["rule"] else 0, d["w"] if not d["rule"] else 0, d["o"],
            1 if d.get("ov") else 0))
    out.append("};")
    out.append("#define FN_COUNT %d" % len(bound))
    out.append("#endif\n")
    return "\n".join(out)


def wrapper_text(name, params, desc):
    ins = [p for p, _ in desc["ins"]]
    s = ["alpha"] if desc["s"] and name == "renyi_entropy" else (["p"] if desc["s"] else [])
    args = ", ".join(ins + s)
    unit = " (bits)" if "entropy" in name else ""
    return "\n".join([
        "function result = %s(%s)" % (name, args),
        "% %s  Call rm_qinfo_%s of the C library." % (name.upper(), name),
        "%   result = ricemath.qinfo.%s(%s)" % (name, args),
        "%   Inputs: %s; a double or single array (matrices are d x d, unitless)." % ", ".join(ins + s),
        "%   Output: result, in the class of the inputs%s." % unit,
        "%   Errors: ricemath:qinfo:invalid_input, no_value, null_pointer, panic, unknown_error.",
        COPYRIGHT,
        "result = ricemath_qinfo_call('%s'%s);" % (name, "".join(", " + a for a in ins + s)),
        "end", ""])


def cfg_text():
    return "enable: false\n"


def render():
    bound, skipped = bind_all()
    files = {TABLE: table_text(bound), OUT / "miss_hit.cfg": cfg_text()}
    for n, p, d in bound:
        files[WRAP / (n + ".m")] = wrapper_text(n, p, d)
    return files, bound, skipped


def main(argv):
    files, bound, skipped = render()
    if "--list" in argv:
        print("\n".join(n for n, _, _ in bound))
    elif "--list-skipped" in argv:
        print("\n".join(skipped))
    elif "--check" in argv:
        bad = False
        for path, text in files.items():
            have = path.read_text() if path.exists() else ""
            if have != text:
                bad = True
                sys.stdout.writelines(difflib.unified_diff(
                    have.splitlines(True), text.splitlines(True), str(path), "generated"))
        stale = [p for p in WRAP.glob("*.m") if p not in files] if WRAP.exists() else []
        for p in stale:
            bad = True
            print("stale file: %s" % p)
        return 1 if bad else 0
    else:
        for path, text in files.items():
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
