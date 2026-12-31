Implement the exact-number checker and in-memory regression cases.
Build a sorted scope from existing hand-written Rust sources without changing them.
Add the gate step, the two repository rules, and the change-log part.
Run the focused self-test, scope check, and strict Ruff checks; leave the full gate to the factory.
Repository has 23 tracked Rust sources outside generated folders; CodeGraph has no indexed symbols, so direct reads are necessary. Begin with failing in-memory regression tests.
Required memory-only cases pass. Scope scan found usize mistaken for an exponent; fixed integer-suffix handling and added regression cases. Strict Ruff passes without exceptions.
All 23 hand-written Rust sources pass; scope, gate step, two AGENTS lines, and change-log part are written. Expanded lexer regressions pass; corrected strict Ruff string-concatenation formatting. Next verify CLI diagnostics and gate-step execution.
