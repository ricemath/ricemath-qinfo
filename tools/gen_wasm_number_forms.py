"""Generate JavaScript number-form metadata and declarations from the shared index."""

import argparse
import csv
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
JS = ROOT / "wasm/js/qinfo.js"
DTS = ROOT / "wasm/js/qinfo.d.ts"
START = "// @generated number forms: begin\n"
END = "// @generated number forms: end\n"


def replace(text: str, content: str) -> str:
    """Replace the generated section while preserving the existing binding."""
    block = START + content + END
    if START in text:
        return text[: text.index(START)] + block + text[text.index(END) + len(END) :]
    return text + "\n" + block


def generate() -> dict[Path, str]:
    """Read the index and existing signatures, then render the supported forms."""
    source, declarations = JS.read_text(), DTS.read_text()
    with (ROOT / "docs/number-forms.tsv").open() as file:
        index = {r["function"]: r for r in csv.DictReader(file, delimiter="\t")}
    bindings = re.findall(r'\["(\w+)", "(\w+)", "(\w+)", "(\w+)"\]', source)
    metadata = ["const NUMBER_FORMS = ["]
    methods = []
    omitted = []
    for member, name, kinds, _ in bindings:
        row = index[name]
        if row["ratio"] == "-":
            omitted.append(f"`{member}`")
        signature = re.search(rf"^  {member}\(([^\n]*)\): ([^;]+);", declarations, re.MULTILINE)
        if signature is None:
            message = f"missing declaration: {member}"
            raise SystemExit(message)
        params = signature[1].split(", ")
        for column, suffix in (("f32", "F32"), ("ratio", "Ratio")):
            if row[column] == "-":
                continue
            if column == "ratio" and row[column] == "exact":
                message = f"exact formula needs an exact binding: {name}"
                raise SystemExit(message)
            metadata.append(f'  ["{member}", "{suffix}", "{kinds}"],')
            converted = [
                re.sub(r": (number|Matrix)$", ": RatioInput" if kind == "f" else ": RatioList", p)
                if column == "ratio" and kind in "fv" else p
                for p, kind in zip(params, kinds, strict=True)
            ]
            methods.append(f"  {member}{suffix}({', '.join(converted)}): {signature[2]};")
    metadata.append("];")
    types = [
        "export interface Ratio { num: bigint; den: bigint }",
        "export type RatioInput = bigint | Ratio;",
        "export type RatioList = ArrayLike<RatioInput>;",
        "export interface Functions {",
        *methods,
        "}",
    ]
    page = ROOT / "wasm/js/README.md"
    text = page.read_text()
    start, end = "<!-- number forms: begin -->\n", "<!-- number forms: end -->"
    explanation = (
        "Ratio and integer inputs are unavailable for the following functions. Their real values "
        "are inside complex arrays or fixed structures which the shared index does not convert:\n\n"
        + ", ".join(omitted) + ".\n"
    )
    text = text[:text.index(start) + len(start)] + explanation + text[text.index(end):]
    return {
        page: text,
        JS: replace(source, "\n".join(metadata) + "\n"),
        DTS: replace(declarations, "\n".join(types) + "\n"),
    }


def main() -> None:
    """Write generated sections, or fail if either section is stale."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    for path, text in generate().items():
        if args.check:
            if path.read_text() != text:
                message = f"stale number forms: {path.relative_to(ROOT)}"
                raise SystemExit(message)
        else:
            path.write_text(text)
    print("wasm number forms: good")


if __name__ == "__main__":
    main()
