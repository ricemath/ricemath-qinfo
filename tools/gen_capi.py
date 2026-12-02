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
COMMENT = """/* Status: 0 succeeds; else kind + 256 * (position + 1), counting every C argument
 * from 0, or kind alone. Kinds: 1 invalid_input, 2 no_value, 3 null_pointer,
 * 4 panic, 5 unknown_error. rm_qinfo_error_kind extracts it; rm_qinfo_error_kind_name names it.
 * Matrices: row-major d x d complex entries, d <= RM_QINFO_MAX_DIM; Kraus blocks: d * d.
 * Buffers carry entry lengths; vec3 holds three reals, result/count one scalar.
 * Pointers must be aligned, valid for their lengths, outputs writable. Null is code 3
 * even at length 0; mutable overlap with another buffer is code 1 at its position.
 * Null/overlap checks exclude detail: null detail is allowed, never code 3; otherwise
 * provide one writable, aligned struct per active call, disjoint from all arguments (unchecked).
 * Errors may leave partial buffers; result/count are written only on success. Entropies: bits.
 * Enums: RM_QINFO_SUBSYSTEM_*, RM_QINFO_PAULI_*, RM_QINFO_CHANNEL_* below.
 * No shared state: concurrent calls on any thread. Returned strings are static; never free. */"""


def fail(line: str) -> NoReturn:
    """Reject an unmappable source line with a consistent diagnostic."""
    msg = f"cannot map: {line}"
    raise ValueError(msg)


def mapped(kind: str, name: str) -> str:
    """Map one Rust scalar or fixed-array field, rejecting unknown types."""
    if kind in TYPES:
        return f"{TYPES[kind]} {name}".strip()
    array = re.fullmatch(r"\[c_char; (32|128)\]", kind)
    if array:
        return f"char {name}[{array[1]}]"
    fail(f"{name}: {kind}")


def arguments(text: str, real: str, complex_type: str) -> list[str]:
    """Map the argument kinds of an export macro invocation."""
    scalar = {"dim": "size_t", "real": real, "subsystem": "int32_t", "channel": "int32_t",
              "vec3": f"const {real} *"}
    buffers = {"cin": f"const {complex_type} *", "cout": f"{complex_type} *",
               "rin": f"const {real} *", "rout": f"{real} *", "paulis": "const int32_t *"}
    out = []
    for arg in text.split(","):
        parts = arg.split()
        if len(parts) == 2 and parts[0] in scalar:
            out.append(f"{scalar[parts[0]]} {parts[1]}")
        elif len(parts) == 3 and parts[0] in buffers:
            out.extend((f"{buffers[parts[0]]}{parts[1]}", f"size_t {parts[2]}"))
        else:
            fail(f"argument: {arg}")
    return out


def checked_signatures(source: str) -> list[re.Match[str]]:
    """Reject an unknown export or a missing final detail argument."""
    signature = re.compile(r'pub (?:unsafe )?extern "C" fn (\w+|\$n)\(([^\n]*)\) -> ([^{]+)')
    signatures = list(signature.finditer(source))
    for match in signatures:
        if match[1] not in FIXED and not match[2].endswith("detail: *mut RmQinfoErrorDetail"):
            fail(f"export has no last argument detail: {match[0]}")
    if len(signatures) != 4 or {m[1] for m in signatures} != FIXED | {"$n"}:
        fail("exported function signatures: " + "; ".join(m[0] for m in signatures))
    return signatures


def declarations(source: str) -> list[str]:
    """Read ordered macro exports and fixed functions, checking the detail suffix."""
    signatures = checked_signatures(source)
    pattern = re.compile(r'export!\("[^"\n]*",\s*(\w+),\s*(\w+),\s*(\w+)::\w+,\s*'
                         r'\(([^)]*)\) -> (\w+)\);')
    exports = list(pattern.finditer(source))
    if len(exports) != len(re.findall(r"^export!\(", source, re.MULTILINE)):
        bad = next(line for line in source.splitlines() if line.startswith("export!(")
                   and not any(m.start() == source.index(line) for m in exports))
        fail(f"export: {bad}")
    out, previous = [], ""
    for match in exports:
        if match[3] != previous:
            out.append(f"/* {match[3]} */")
            previous = match[3]
        for name, real, suffix in ((match[1], "double", ""), (match[2], "float", "_f32")):
            try:
                args = arguments(match[4], real, f"rm_qinfo_complex{suffix}")
            except ValueError as error:
                msg = f"{error}: {match[0]}"
                raise ValueError(msg) from error
            results = {"unit": [], "value": [f"{real} *result"], "vec3": [f"{real} *result"],
                       "count": ["size_t *count"]}
            if match[5] not in results:
                fail(f"result: {match[0]}")
            args += results[match[5]] + ["rm_qinfo_error_detail *detail"]
            out.append(f"int32_t {name}({', '.join(args)});")
    for match in signatures:
        if match[1] in FIXED:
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
                dimension = re.search(r"pub const MAX_DIM: usize = (\d+);", core)
                if dimension is None:
                    fail(f"MAX_DIM: {core}")
                value = dimension[1]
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
        "/* Generated by python3 -I tools/gen_capi.py. Do not edit by hand. */",
        "#ifndef RICEMATH_QINFO_H", "#define RICEMATH_QINFO_H",
        "#include <stddef.h>", "#include <stdint.h>",
        "#ifdef __cplusplus", 'extern "C" {', "#endif", COMMENT, *constants(source),
        "typedef struct rm_qinfo_complex { double re; double im; } rm_qinfo_complex;",
        "typedef struct rm_qinfo_complex_f32 { float re; float im; } rm_qinfo_complex_f32;",
        "typedef struct rm_qinfo_error_detail { " + " ".join(fields) + " } rm_qinfo_error_detail;",
        *declarations(source), "#ifdef __cplusplus", "}", "#endif", "#endif", "",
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
    if args.check:
        if not HEADER.is_file() or HEADER.read_text(encoding="utf-8") != output:
            print("stale: capi/include/ricemath_qinfo.h")
            return 1
    else:
        HEADER.write_text(output, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
