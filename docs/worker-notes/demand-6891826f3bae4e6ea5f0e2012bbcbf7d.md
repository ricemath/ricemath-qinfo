# demand-6891826f3bae4e6ea5f0e2012bbcbf7d
Prior attempt is on the branch, but its include list adds repository paths (docs, PLAN.md, tools, spec).
The owner hint says: keep the step 1 list; leave out with "!/tests/<file>.rs" each test that reads repository files.
src/lib.rs unit test include_str!s two docs files: these stay as EXTRA (task step 1 names src include_str!).
Plan: rework Cargo.toml include, EXTRA in tools/gate.sh, the checklist section; rerun step 7 proof and the gate.
