Read the repository plan and rules before changing the existing bipartite entropy work.
Reduce the reported added-line budget by reusing existing oracle helpers where appropriate.
Preserve the formulas, reference coverage, and allowed task file set.
Run the focused Rust tests and declared gate, and record the outcome here.
Focused Rust tests passed before edits; reduced generator duplication through existing oracle helpers and compact field assembly.
Regenerated references successfully with reused O/S helpers; merged duplicate precision test wrappers while retaining both replays.
- 2026-12-01T16:16:29Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-b6c86d7c9cab400992dc203d3dfc32b0.md, spec/bipartite_entropy.yaml, src/entropy.rs, tests/bipartite_entropy.rs, tests/data/bipartite_entropy.tsv, tests/data/bipartite_entropy_f32.tsv, tools/oracle/gen_bipartite_entropy.py.
Full gate reached GATE GREEN; final reduction now also reuses the existing von Neumann oracle routines and keeps all value/error rows.
Final verification: focused tests pass, references regenerate unchanged, protected paths are unchanged, and the complete gate passes.
