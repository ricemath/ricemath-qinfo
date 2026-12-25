Plan: add methods/represent.md and methods/state.md, entries in functions.toml, drop "next part" lines in missing-citations.txt.
All 13 functions are definitions or derived from stated equations in the code; no work was read, so no `read` is raised.
Two batch fns (bloch_vector_batch, concurrence_pure_batch) also still say "next part": make them same-as of the plain function.
Check: python3 -I tools/bibliography.py --check, then --write.
done: sections, entries, gaps; check ok, tests pass
