# Bibliography register

This folder records where the method of each public function comes from. `tools/bibliography.py --check` runs in `tools/gate.sh`. `--write` makes `works.bib`, `docs/pages/bibliography.md`, the `# References` part of each rustdoc, a `Sources` line in `docs/pages/functions.md` and one line in the README.

## Files

- `works.toml`: one table for each work, `[brent1973]` (first author and year). Keys: `kind` (paper, book, standard, report, dataset, web, code), `authors` (list), `title`, `year`, and when they exist `container`, `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`. `checked` says where the data were checked and the date, or "no". An unknown year is written `"unknown"`.
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`; `["Type::*"]` covers the plain accessors of a type. Keys: `kind`, `method` = `docs/methods/<module>.md#<heading>`, `refs`, `note`, and `of` for `same-as`.
- A ref is `{work, locator, read, via, role}`. `read` is `direct`, `via` (then `via` is the key of the work that was read) or `none`. `role` is `formula`, `algorithm`, `constants`, `range` or `see-also`. A work that nobody read has `read = "none"` and `locator = "missing"`.
- `kind` is `published`, `textbook`, `derived`, `definition`, `algorithm`, `constants` or `same-as` (a bulk, `_u`, `_into` or typed form of the plain function `of`; it has no refs).
- `docs/methods/<module>.md`: one `##` section for each function that is not `same-as`: what it calculates, the equation, the steps of the code, the valid range and errors, and the source or derivation. A `definition` section has a line `**Definition:**`; a `derived` section has a line `**Derivation:**`.
- `docs/missing-citations.txt`: `name<TAB>reason`, one line for each function that is not complete. `first-gaps.txt`: the names at the start; it only gets shorter.

## Complete

A function is complete when it is `definition` or `derived` and its section has the definition or a full derivation from stated starting equations; or it has a ref with a locator and `read` `direct` or `via` (not `see-also`); or it is `same-as` a complete function. Fitted coefficients cannot be derived. A function whose only source is a paid standard stays in the gap list with the reason "only a paid standard; closed by the owner's decision of 2026-12-25".

## Spec citations

Each citation in `spec/*.yaml` has `work: <key>`. Its `read` may not say more than the register: the highest `read` of the refs to that work.

## Rule for a new public function

A new public function comes with its entry in `functions.toml` and its method section in the same change, or a line in `docs/missing-citations.txt` (and `first-gaps.txt` is not extended).
