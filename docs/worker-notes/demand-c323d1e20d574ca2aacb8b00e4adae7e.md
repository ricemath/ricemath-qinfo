Will add C smoke assertions for error-detail layout, flags, error texts, null detail, and clearing after success.
Will preserve existing checks and limit smoke.c additions to 40 lines.
Will try the requested temporary generator/header mutation, restore it, and run the declared gate.
Only smoke.c and this required worker record will remain changed; the launcher handles commits.
Added 32 smoke.c lines without changing existing checks; both precision suites now cover the requested detail errors and success clearing, with unconditional layout and flag checks in main. Focused release build is running.
Focused C99 smoke passed: 486 checks (49 new). Temporarily changed generator code field to int64_t and regenerated header: smoke exited 1 and caught size/offset/detail mismatches. Generator and header restored byte-for-byte; header --check and restored smoke passed. No difference from Rust mapping found.
Full gate passed Rust formatting/clippy and lint baseline checks, and is running C lint v1. Reviewed smoke change: 32 additions, zero removals; existing null-detail checks remain unchanged. Launcher snapshot has recorded smoke.c.
Gate found clang-tidy suspicious-memory-comparison on direct struct memcmp. Changed operands to explicit const unsigned char pointers and documented intentional byte comparison; now 33 added lines. Next run focused C lint, then the full gate.
Focused clang-tidy passed after the byte-pointer change. Full gate rerun is underway; no lint suppression or library change was needed.
C lint v1 and ASan/UBSan passed. Verified all original smoke.c lines survive in order, with exactly 33 additions; scoped diff shows only smoke.c and required notes. Full gate is compiling/running the Rust workspace tests.
Commit-message facts for launcher: C smoke now has 486 checks (49 new); int64_t-code generator mutation produced smoke exit 1 as expected; generator/header restored; no Rust mapping discrepancy. Byte comparison intentionally uses unsigned char pointers to satisfy C lint while testing complete clearing.
Workspace tests, C API unit/replay/thread tests, doctests, and validation report passed. Gate is compiling no-default-features tests next; no implementation changes remain.
No-default-features build is still running without errors; waiting for the gate to finish. The requested mutation result and 486-check count are recorded above for the launcher commit message.
No-default-features tests, warning-free docs, microcontroller core build, generated-header check, and C99 smoke (486 checks) passed. Gate is completing the no_std C static library and documented C examples.
Finished: tools/gate.sh exited 0 with last line GATE GREEN, including C lint v1, ASan/UBSan, C99 smoke with 486 checks, and both documented C examples. Final smoke change is 33 additions and no existing check changed; temporary generator/header mutation was restored. Launcher handles commits; no git writes performed.
