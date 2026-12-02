"""Generate the C99 interface from capi/src/lib.rs using only the standard library."""

import argparse
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi/include/ricemath_qinfo.h"
FIXED = {"rm_qinfo_error_kind", "rm_qinfo_error_kind_name", "rm_qinfo_version"}
TYPES = {"i32": "int32_t", "u32": "uint32_t", "u64": "uint64_t", "f64": "double",
         "*const c_char": "const char *", "": "void"}
COMMENT = """/* Status: 0 succeeds; otherwise kind + 256 * (position + 1), counting every
 * C argument from position 0, or kind alone if no argument applies. Kinds:
 * 1 invalid_input, 2 no_value, 3 null_pointer, 4 panic, 5 unknown_error.
 * rm_qinfo_error_kind extracts the kind; rm_qinfo_error_kind_name names it.
 * Matrices are row-major d x d complex arrays; Kraus operators are blocks of
 * d * d entries. d is at most RM_QINFO_MAX_DIM. Buffers carry entry lengths;
 * vec3 inputs/results hold three real values, scalar result/count one value.
 * Pointers must be aligned and valid for their lengths; outputs writable.
 * A null pointer is code 3 even at length 0. Mutable buffers must not overlap
 * another buffer (code 1 at the mutable buffer's position). These null and
 * overlap checks mean pointer arguments other than detail. A null detail is
 * allowed and never gives code 3; otherwise it must be writable, aligned and
 * disjoint from every other argument (not checked), one struct per active call.
 * After an error buffers may hold partial values; result and count are written
 * only on code 0. Entropies are in bits. Enum codes are the RM_QINFO_SUBSYSTEM_*,
 * RM_QINFO_PAULI_* and RM_QINFO_CHANNEL_* defines below.
 * Calls have no shared state and may run concurrently on any thread.
 * Returned strings are static and must not be freed. */"""


def mapped(kind: str, name: str) -> str:
    """Map one Rust scalar or fixed-array field, rejecting unknown types."""
    if kind in TYPES:
        return f"{TYPES[kind]} {name}".strip()
    array = re.fullmatch(r"\[c_char; (32|128)\]", kind)
    if array:
        return f"char {name}[{array[1]}]"
    msg = f"cannot map: {name}: {kind}"
    raise ValueError(msg)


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
            msg = f"cannot map argument: {arg}"
            raise ValueError(msg)
    return out


def checked_signatures(source: str) -> list[re.Match[str]]:
    """Reject an unknown export or a missing final detail argument."""
    signature = re.compile(r'pub (?:unsafe )?extern "C" fn (\w+|\$n)\(([^\n]*)\) -> ([^{]+)')
    signatures = list(signature.finditer(source))
    for match in signatures:
        if match[1] not in FIXED and not match[2].endswith("detail: *mut RmQinfoErrorDetail"):
            msg = f"export has no last argument detail: {match[0]}"
            raise ValueError(msg)
    if len(signatures) != 4 or {m[1] for m in signatures} != FIXED | {"$n"}:
        msg = "cannot map exported function signatures: " + "; ".join(m[0] for m in signatures)
        raise ValueError(msg)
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
        msg = f"cannot map export: {bad}"
        raise ValueError(msg)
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
                msg = f"cannot map result: {match[0]}"
                raise ValueError(msg)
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
                msg = f"cannot map constant: {line}"
                raise ValueError(msg)
            value = match[2]
            if value == "ricemath_qinfo::MAX_DIM":
                core = (ROOT / "src/types.rs").read_text(encoding="utf-8")
                value = re.search(r"pub const MAX_DIM: usize = (\d+);", core)[1]
            if not value.isdecimal():
                msg = f"cannot map constant: {line}"
                raise ValueError(msg)
            out.append(f"#define {match[1]} {value}")
    return out


def generate(source: str) -> str:
    """Render the header, including the shared repr(C) error detail struct."""
    detail = re.search(r"#\[repr\(C\)\]\s*#\[derive\([^\n]+\)\]\s*"
                       r"pub struct RmQinfoErrorDetail \{([^}]+)\}", source)
    if detail is None:
        msg = "cannot map #[repr(C)] pub struct RmQinfoErrorDetail"
        raise ValueError(msg)
    fields = []
    for line in detail[1].splitlines():
        if line.strip() and not line.strip().startswith("///"):
            field = re.fullmatch(r"\s*pub (\w+): (.+),", line)
            if field is None:
                msg = f"cannot map detail field: {line}"
                raise ValueError(msg)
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
