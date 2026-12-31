Implement the exact-number checker and in-memory regression cases.
Build a sorted scope from existing hand-written Rust sources without changing them.
Add the gate step, the two repository rules, and the change-log part.
Run the focused self-test, scope check, and strict Ruff checks; leave the full gate to the factory.
Repository has 23 tracked Rust sources outside generated folders; CodeGraph has no indexed symbols, so direct reads are necessary. Begin with failing in-memory regression tests.
Required memory-only cases pass. Scope scan found usize mistaken for an exponent; fixed integer-suffix handling and added regression cases. Strict Ruff passes without exceptions.
All 23 hand-written Rust sources pass; scope, gate step, two AGENTS lines, and change-log part are written. Expanded lexer regressions pass; corrected strict Ruff string-concatenation formatting. Next verify CLI diagnostics and gate-step execution.
- 2026-12-31T21:55:05Z launcher: no commit for 60 s; 277 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.d/exact-numbers.md, docs/worker-notes/demand-021dbc0e85c247a797b769dcfe3d8e4c.md, tools/check_exact_numbers.py, tools/exact_scope.txt, tools/gate.d/15-exact-numbers.sh.
CLI diagnostic, fraction replacement, and missing-file tests pass. Isolated gate step passes. Preserved the supplied full repository rules and appended only the two requested lines. Verified all protected paths remain unchanged.
Final isolated gate step, strict Ruff, and joined-parts checks pass. Additional repository-basics check reports a missing generated bibliography page linked from unchanged README; checking its gate prerequisite without changing protected files.
Complete: self-test, scope check, CLI integration, isolated gate step, strict Ruff, formatting, parts check, and repository-basics check pass. The bibliography prerequisite generated the missing ignored page. All 23 hand-written sources are covered; task files and this required worker note contain the changes. Full gate is reserved for factory execution.
