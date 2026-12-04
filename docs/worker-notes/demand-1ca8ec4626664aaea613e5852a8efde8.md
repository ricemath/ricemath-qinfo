This run verifies the existing C API mutation coverage and documents the remaining gaps.
I will read the repository rules and current report, then add tests only within the authorized file set.
I will check each listed mutant, run focused tests, and finish with the project gate.
Existing integration and private tests already cover the four supplied survivors; the report still needs completed mutation evidence.
Focused C API tests pass: 22 unit tests, 7 regression tests, 2 replay tests, and 2 thread tests; regression tests finish in 0.00 seconds.
The first mutation command needed target/ to exist; after creating it, cargo-mutants found 64 mutants and passed its baseline.
Added f32 empty-buffer boundary coverage with nonzero output sentinels and checks that every unused detail-text byte is NUL.
The new f32 test first used a non-Hermitian sentinel, which correctly triggered input validation before output length; changed it to a Hermitian nonzero sentinel.
The supplied copy_text negation mutant timed out at the runner limit of 20 seconds, confirming the documented unbounded loop.
Mutation measurement and the full gate are still running; no production code has changed, and the f32 sentinel correction is ready for verification.
First mutation run completed: 64 tested, 55 caught, 8 unviable, 1 expected timeout, and no MISSED mutants.
The corrected eight-test regression suite passes in 0.03 seconds; the overlapping gate used the earlier test build, so it must be rerun.
Second mutation run passed its unmutated baseline; formatting and diff whitespace checks pass.
Structured mutation outcomes confirm all four supplied survivors are caught; added null checks before reading exported kind-name pointers.
Second measurement continues with the same expected copy_text timeout; all production files remain unchanged.
Second mutation run completed with identical results: 55 caught, 8 unviable, 1 timeout, no missed mutants. Final gate is running after the corrected tests.
Final gate passed formatting, clippy, fixture checks, lint checks, and workspace tests; it is now checking no_std and language bindings.
- 2026-12-04T05:49:18Z launcher: no commit for 60 s; 461 s elapsed. Files changed so far: capi/tests/mutants_1_precheck_error.rs, docs/mutants/capi-1-precheck-error.md, docs/worker-notes/demand-1ca8ec4626664aaea613e5852a8efde8.md.
