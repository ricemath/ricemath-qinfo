# Open follow-ups after independent recheck 5

Date: 2027-01-01. Review base: `3754e8a83ac5528cff985e8b50d198315e67e949`.
Grade B. This replaces the historical follow-up list. Details and executed
commands are in report.md, Current statements and Recheck 5.
No numerical repair is inferred from a missing check.

| Finding | Grade | Open work and observable completion |
|---|---|---|
| F2-fresh | B | Given D2's requested fresh cases, when the independent generator and f32/f64 replays run, then every case/count/type and strict spec tolerance is covered. Add missing density, transpose, Bloch/Pauli, reverse-Choi and later-spec functions; degenerate/rank-two/pure cases; required dimensions; fresh eigenvector residuals. Upstream toqito comparison needs a permitted pinned input; it was not run offline. |
| F2-edges | B | Given every public argument and specified branch, when error/edge/slice probes run, then the expected error name or finite output and preserved tail are asserted per function. Existing selected probes pass. A finite public input forcing 64 Jacobi sweeps is absent; provide it or document a justified reachability limit. |
| F2-properties | B | Given D4.10, D4.19 and D4.20 in full, when their property tests run, then the partial-transpose partial-trace identity, oracle-normal amplitude mean, and required spectral/type invariances are asserted. Current tests establish only the subset in the report. |
| F2-bindings | B | Given Rust batch functions and each binding surface, when exposure and native tests run, then batch APIs and native error details are verified. Existing bindings expose scalar APIs; adding names to tests is insufficient. Perl NoValue and XLL error assertions remain unproved. MATLAB already asserts both variants; recognize lowercase names without claiming a new native run. Reexecute current-head binding replays; source/name/count audits alone cannot close D5. |
| F2-citations | B | Limit: no verified source text is available in this offline recheck. Given permitted sources with recorded provenance, when each function's units/range/citation is audited, then actual read locators are recorded or honestly left missing. The 27-of-66 marker gap understates unread-source work. Never use denied/nonfree sources or invent a locator. |
| F2-spec | B | Given all 21 specs, when formula and signature semantics are compared with public docs, then every discrepancy is resolved or reported. The summary-word test passes 21/21 but does not prove these remaining fields. |
| F2-mutants | B | Given each function/module, when authorized mutation checks and reports are available, then formula mutations have test evidence. Current 13-report inventory has no report for batch, composite, distance, float, number, state or types. Report presence alone is insufficient for per-function closure. |
| F2-gate | B | Given this head, when the factory runs tools/gate.sh, then exit status is 0 and the last line is GATE GREEN. Full gate execution is expressly reserved for the factory; earlier green runs do not verify this head. |

Closed in this recheck: F1 (documented near-one Renyi conditioning), F3 (plan
inventory), D1.8/D1.9 core/spec inventory, D6.3 per-function f32 statements,
D6.6 summary wording only, and D7.3's three retained unexplained tolerance bounds.
The 48 verification tests and 85 additional focused tests pass; no ignored test
was enabled because none was ignored. No production code or generated data changed.
