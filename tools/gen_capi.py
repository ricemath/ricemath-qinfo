"""Generate the C99 interface from capi/src/lib.rs using only the standard library."""

import argparse
import pathlib
import re
import sys
from typing import NoReturn

ROOT = pathlib.Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi/include/ricemath_qinfo.h"
FIXED = {"rm_qinfo_error_kind", "rm_qinfo_error_kind_name", "rm_qinfo_version"}
TYPES = {"i32": "int32_t", "u32": "uint32_t", "u64": "uint64_t", "f64": "double",
         "*const c_char": "const char *", "": "void"}
COMMENT = """/* Status: 0 succeeds; else kind + 256 * (position + 1), all C positions from 0,
 * or kind alone. Kinds: 1 invalid_input, 2 no_value, 3 null_pointer, 4 panic, 5 unknown_error.
 * rm_qinfo_error_kind extracts the kind; rm_qinfo_error_kind_name names it.
 * Row-major d x d complex matrices, d <= RM_QINFO_MAX_DIM; Kraus blocks d * d; entry lengths.
 * vec3: 3 reals; result/count: 1 scalar. Pointers: aligned, valid for lengths, outputs writable.
 * Null: code 3 even at length 0; mutable overlap: code 1 at its position. Excludes detail:
 * null detail allowed, never code 3; else one aligned writable struct per active call,
 * disjoint (unchecked). Errors may leave partial buffers; result/count written only on code 0.
 * Entropies: bits. Enums: RM_QINFO_SUBSYSTEM_*, RM_QINFO_PAULI_*, RM_QINFO_CHANNEL_*.
 * Stateless: concurrent calls on any thread. Returned strings: static, never free. */"""


def fail(line: str) -> NoReturn:
    """Reject an unmappable source line with a consistent diagnostic."""
    msg = f"cannot map: {line}"
    raise ValueError(msg)


def mapped(kind: str, name: str) -> str:
    """Map one Rust scalar or fixed-array field, rejecting unknown types."""
    if kind in {"[c_char; 32]", "[c_char; 128]"}:
        return f"char {name}[{kind[9:-1]}]"
    if kind not in TYPES:
        fail(f"{name}: {kind}")
    return f"{TYPES[kind]} {name}".strip()


def arguments(text: str, real: str, complex_type: str) -> list[str]:
    """Map the argument kinds of an export macro invocation."""
    templates = {"dim": "size_t {0}", "real": f"{real} {{0}}",
                 "subsystem": "int32_t {0}", "channel": "int32_t {0}",
                 "vec3": f"const {real} *{{0}}", "paulis": "const int32_t *{0}, size_t {1}",
                 "flags": "const int32_t *{0}, size_t {1}", "uin": "const size_t *{0}, size_t {1}"}
    for kind, element in (("cin", f"const {complex_type}"), ("cout", complex_type),
                          ("rin", f"const {real}"), ("rout", real)):
        templates[kind] = f"{element} *{{0}}, size_t {{1}}"
    out = []
    for arg in text.split(","):
        kind, *names = arg.split()
        if kind not in templates or len(names) != (2 if "{1}" in templates[kind] else 1):
            fail(f"argument: {arg}")
        out.append(templates[kind].format(*names))
    return out


def declarations(source: str) -> list[str]:
    """Read ordered macro exports and fixed functions, checking the detail suffix."""
    signatures = list(re.finditer(
        r'pub (?:unsafe )?extern "C" fn (\w+|\$n)\(([^\n]*)\) -> ([^{]+)', source))
    if (len(signatures) != 4 or {m[1] for m in signatures} != FIXED | {"$n"}
            or any(m[1] not in FIXED and not m[2].endswith("detail: *mut RmQinfoErrorDetail")
                   for m in signatures)):
        fail("exports (last detail required): " + "; ".join(m[0] for m in signatures))
    pattern = re.compile(r'export!\("[^"\n]*",\s*(\w+),\s*(\w+),\s*(\w+)::\w+,\s*'
                         r'\(([^)]*)\) -> (\w+)\);')
    exports = list(pattern.finditer(source))
    for line in pattern.sub("", source).splitlines():
        if line.startswith("export!("):
            fail(f"export: {line}")
    out, previous = [], ""
    for match in exports:
        if match[3] != previous:
            previous = match[3]
            out.append(f"/* {previous} */")
        for name, real, suffix in ((match[1], "double", ""), (match[2], "float", "_f32")):
            args = arguments(match[4], real, f"rm_qinfo_complex{suffix}")
            results = {"unit": [], "value": [f"{real} *result"], "vec3": [f"{real} *result"],
                       "count": ["size_t *count"]}
            if match[5] not in results:
                fail(f"result: {match[0]}")
            args += results[match[5]] + ["rm_qinfo_error_detail *detail"]
            out.append(f"int32_t {name}({', '.join(args)});")
    for match in (m for m in signatures if m[1] in FIXED):
        args = [mapped(kind, name) for name, kind in
                (arg.split(": ") for arg in match[2].split(", ") if arg)]
        out.append(f"{mapped(match[3].strip(), match[1])}({', '.join(args) or 'void'});")
    return out


def constants(source: str) -> list[str]:
    """Read literal code macros and public constants, resolving the core dimension."""
    out = []
    for line in source.splitlines():
        if '" RM_QINFO_' in line or line.startswith("pub const RM_QINFO_"):
            match = re.search(r"(RM_QINFO_\w+)(?:: \w+)? = ([^;]+);$", line)
            if not match:
                fail(f"constant: {line}")
            value = match[2]
            if value == "ricemath_qinfo::MAX_DIM":
                core = (ROOT / "src/types.rs").read_text(encoding="utf-8")
                dimensions = re.findall(r"pub const MAX_DIM: usize = (\d+);", core)
                if len(dimensions) != 1:
                    fail(f"MAX_DIM: {core}")
                value = dimensions[0]
            if not value.isdecimal():
                fail(f"constant: {line}")
            out.append(f"#define {match[1]} {value}")
    return out


def generate(source: str) -> str:
    """Render the header, including the shared repr(C) error detail struct."""
    detail = re.search(r"#\[repr\(C\)\]\s*#\[derive\([^\n]+\)\]\s*"
                       r"pub struct RmQinfoErrorDetail \{([^}]+)\}", source)
    if detail is None:
        fail("#[repr(C)] pub struct RmQinfoErrorDetail")
    fields = []
    for line in detail[1].splitlines():
        if line.strip() and not line.strip().startswith("///"):
            field = re.fullmatch(r"\s*pub (\w+): (.+),", line)
            if field is None:
                fail(f"detail field: {line}")
            fields.append(mapped(field[2], field[1]) + ";")
    return "\n".join([
        "/* @generated by python3 -I tools/gen_capi.py. Do not edit by hand. */",
        "#ifndef RICEMATH_QINFO_H\n#define RICEMATH_QINFO_H\n#include <stddef.h>",
        '#include <stdint.h>\n#ifdef __cplusplus\nextern "C" {\n#endif',
        COMMENT, *constants(source),
        "typedef struct rm_qinfo_complex { double re; double im; } rm_qinfo_complex;",
        "typedef struct rm_qinfo_complex_f32 { float re; float im; } rm_qinfo_complex_f32;",
        "typedef struct rm_qinfo_error_detail { " + " ".join(fields) + " } rm_qinfo_error_detail;",
        "typedef struct rm_ratio { int64_t num; int64_t den; } rm_ratio;",
        *declarations(source),
        (ROOT / "capi/include/number_forms.inc").read_text().strip(),
        "#ifdef __cplusplus", "}", "#endif", "#endif", "",
    ])


def main() -> int:
    """Write the header, or check its contents without writing."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    try:
        output = generate((ROOT / "capi/src/lib.rs").read_text(encoding="utf-8"))
    except ValueError as error:
        print(f"gen_capi: {error}", file=sys.stderr)
        return 2
    if args.check and (not HEADER.is_file() or HEADER.read_text(encoding="utf-8") != output):
        print("stale: capi/include/ricemath_qinfo.h")
        return 1
    if not args.check:
        HEADER.write_text(output, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
