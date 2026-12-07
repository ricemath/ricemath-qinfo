# demand-6891826f3bae4e6ea5f0e2012bbcbf7d
Prior attempt is on the branch, but its include list adds repository paths (docs, PLAN.md, tools, spec).
The owner hint says: keep the step 1 list; leave out with "!/tests/<file>.rs" each test that reads repository files.
src/lib.rs unit test include_str!s two docs files: these stay as EXTRA (task step 1 names src include_str!).
Plan: rework Cargo.toml include, EXTRA in tools/gate.sh, the checklist section; rerun step 7 proof and the gate.
- 2026-12-07T19:47:34Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-6891826f3bae4e6ea5f0e2012bbcbf7d.md, tools/gate.sh.
- step 7 passes in packed copy (exit 0); checklist rewritten; next: gate-prerequisites tests + full gate
- 2026-12-07T19:49:34Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: Cargo.toml, docs/release-checklist-0.1.md, docs/worker-notes/demand-6891826f3bae4e6ea5f0e2012bbcbf7d.md, tools/gate.sh.
- 2026-12-07T19:50:35Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: Cargo.toml, docs/release-checklist-0.1.md, docs/worker-notes/demand-6891826f3bae4e6ea5f0e2012bbcbf7d.md, tools/gate.sh.
- 2026-12-07T19:51:35Z launcher: no commit for 60 s; 331 s elapsed. Files changed so far: Cargo.toml, docs/release-checklist-0.1.md, docs/worker-notes/demand-6891826f3bae4e6ea5f0e2012bbcbf7d.md, tools/gate.sh.
- 2026-12-07T19:52:36Z launcher: no commit for 60 s; 392 s elapsed. Files changed so far: Cargo.toml, docs/release-checklist-0.1.md, docs/worker-notes/demand-6891826f3bae4e6ea5f0e2012bbcbf7d.md, tools/gate.sh.
- 2026-12-07T19:53:37Z launcher: no commit for 60 s; 453 s elapsed. Files changed so far: Cargo.toml, docs/release-checklist-0.1.md, docs/worker-notes/demand-6891826f3bae4e6ea5f0e2012bbcbf7d.md, tools/gate.sh.
- 2026-12-07T19:54:37Z launcher: no commit for 60 s; 513 s elapsed. Files changed so far: Cargo.toml, docs/release-checklist-0.1.md, docs/worker-notes/demand-6891826f3bae4e6ea5f0e2012bbcbf7d.md, tools/gate.sh.
- 2026-12-07T19:55:38Z launcher: no commit for 60 s; 574 s elapsed. Files changed so far: Cargo.toml, docs/release-checklist-0.1.md, docs/worker-notes/demand-6891826f3bae4e6ea5f0e2012bbcbf7d.md, tools/gate.sh.
- full gate: GATE GREEN; gate line recorded in checklist. Done.
