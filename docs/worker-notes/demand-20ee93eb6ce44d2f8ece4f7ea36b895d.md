I will improve the existing Perl user page while preserving useful examples and binding facts.
I will use the shared function descriptions and Perl API as the source of user-facing details.
I will add executable document checks under perl/t and run the focused checks and project gate.
Only the Perl page, its tests, any required existing page-text test, and this work record will change.
Expanded the document test first; it fails on missing sections and examples, as expected. Checking local Perl tool paths before generating example output.
- 2026-12-14T00:15:29Z launcher: no commit for 60 s; 121 s elapsed. Files changed so far: docs/worker-notes/demand-20ee93eb6ce44d2f8ece4f7ea36b895d.md, perl/t/20-docs.t.
Built the page from the shared descriptions and binding signatures, with outputs captured by running the Perl calls rather than typed values. The expanded test covers all 54 function pairs.
All documented calls run successfully. Correcting section-matching whitespace in the test and clarifying inherited limits and NoValue cases. The full gate is running.
The page checker passes and all 56 example programs execute. Fixing Perl extended-regex heading escapes and splitting patterns to meet perlcritic without lint exceptions.
The focused document test now passes (774 assertions, 6 seconds). Reviewed dimensions, corrected zero-ket errors to InvalidInput, and made the Stinespring layout explicit from the binding contract.
Verified that all 54 single precision examples give the same displayed output. Adding that check to the document test, with the existing 50-second limit.
Final content review completed: all examples cover both precisions; the page explains each exception class, code limits, Rust minimum version, and native matrix conventions. Focused checks pass in 10 seconds.
Final focused check: 936 assertions pass, including both precisions, all required fields, preserved quick start, and the final footer. The full gate has reached the Python binding build; no task-related failures so far.
Diff whitespace, exact Languages/footer text, and link targets pass the final audit. Waiting for the remaining full-gate language checks.
The full gate passed Python package tests (43 tests) and is building the wheel. All changes remain limited to the Perl page, its existing document test, and this work record.
The wheel checks passed (17 tests), and the gate has moved to Go checks. No further edits are needed unless the gate finds a task-related failure.
Go build and formatting checks passed. The gate is running Go static analysis before the Perl checks.
Go static analysis reports zero issues. The gate is running Go race tests and benchmarks; the Perl document work remains unchanged.
The full gate is still in the Go race-test stage. No failure has been reported; waiting for the authorized gate to complete.
Go race tests and benchmarks passed. The full gate now runs its cross-platform builds before the remaining language checks.
Cross-platform gate builds continue without a reported failure. The changed page and test are complete and have passed their focused checks.
The full gate stopped in the unrelated Go standalone-module copy: tar reported that the input was not a tar archive. Investigating the gate command and local tool path without changing protected project files.
The default git command is a launcher shim. Retrying the unchanged gate with system tools on PATH so its read-only git archive step can produce a real archive.
System Git produced the expected Go archive. The second full-gate run is using the unchanged project command with a system-tool PATH; cached build results should shorten the rerun.
The gate rerun passed its page and Rust checks with the final files. Cached builds are in use, and the run is approaching the Go archive check that failed under the launcher shim.
The second gate passed the standalone Go archive check using system Git. Perl syntax checks passed, and the gate is now checking Perl lint, formatting, and tests.
Perl syntax, POD, perlcritic, perltidy, and existing replay tests passed in the full gate. The gate is finishing the document and distribution tests before its final language checks.
Full Perl suite passed: 6 files, 1485 assertions, 21 seconds. MATLAB style, lint, and metrics passed; the full gate is checking the remaining bindings.
MATLAB replay passed with zero differences, and all MATLAB tests passed. The full gate has reached Excel type, lint, formatting, and binding checks.
Excel tests passed (19 tests), and the Windows static library built successfully. The full gate is in its final XLL cross-build and validation stage.
The second gate passed all checks through XLL lint, then Wine failed because /run/user/1000 is read-only. Testing a writable XDG_RUNTIME_DIR under target without changing repository configuration.
Finished: all requested Perl page content and executable example checks are written. The full Perl suite passed 1485 assertions; the full gate passed through XLL lint, then its final Wine harness was blocked by read-only /run/user/1000 even with a writable runtime override. No GATE GREEN was obtained in this sandbox.
