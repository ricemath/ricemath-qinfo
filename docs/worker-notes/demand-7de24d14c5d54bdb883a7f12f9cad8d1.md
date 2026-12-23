Implement the Java jar packaging and native resource loader within the assigned scope.
Read the plan and current binding before editing; preserve the public API and offline gate.
Add focused checks for bundled loading, unsupported platforms, POM metadata and workflow publishing guards.
Run the project gate and record the observed results before handing off.
Unsupported-platform test failed on the original loader as expected; implemented platform resource selection and private extraction with unload-before-delete cleanup.
Added five-platform native builds, jar assembly and replay, guarded Central publication, offline POM validation and regression tests; all 15 focused Node checks pass.
The initial standalone Java replay lacked a built C library; building that prerequisite. Full gate exposed an existing workflow inventory assertion that needs the new Maven workflow included.
Built the native prerequisite; direct and bundled Java replays both pass (497 f64 and 497 f32 rows), unsupported-platform error passes, and extraction directory is empty after exit. The gate failure was a broad forbidden-word assertion matching prose; corrected that message.
Added behavioral checks for Central 200/404/server errors, mismatched tags, each missing secret, platform aliases, and private extraction permissions. Actual Java replay is 505 rows including 94 error rows (correcting the earlier note). Javadoc generation succeeds.
Focused Java checks pass again with alias and permission assertions; all 23 Node tests pass. Full offline gate is progressing through Rust and SIMD checks with no current failure.
All 126 prerequisite/workflow regression tests passed. Full gate continues through SIMD builds; no code changes are pending.
- 2026-12-23T09:19:14Z launcher: no commit for 60 s; 482 s elapsed. Files changed so far: .github/workflows/maven.yml, docs/worker-notes/demand-7de24d14c5d54bdb883a7f12f9cad8d1.md, java/README.md, java/pom.xml, java/src/main/java/com/ricemath/qinfo/Loader.java, java/src/test/java/com/ricemath/qinfo/ErrorTest.java, tests/gate-java.mjs, tools/gate.sh.
Full gate has passed ARM64 NEON under QEMU and validation-report comparison; it is checking no_std and the remaining language bindings.
Full gate passed Java jar replay and cleanup in its own run, and is continuing through Python wheel builds and the other bindings.
Python wheel replay passed; the full gate is running Go validation. No new implementation changes were needed.
Go tests and benchmarks passed; gate continues with Go cross builds and the remaining bindings.
Go cross builds passed; Perl fixture replay is passing. Awaiting the final gate result.
Perl and MATLAB/Octave checks passed; the gate has reached Excel checks.
Excel checks passed; XLL harness under Wine is the final running check.
Final result: nice -n 10 tools/gate.sh exited 0 and ended with GATE GREEN. All 126 prerequisite/workflow tests and the bundled Java replay, unsupported-platform and cleanup checks passed. No publish, push or tag was performed.
