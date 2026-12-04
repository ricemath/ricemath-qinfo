I will inspect the repository rules and existing C API mutation report.
I will add tests for the listed boundary, element-size and error-kind survivors within the authorized paths.
I will verify the mutations with the available tool or temporary manual changes, restore production code, and run the project gate.
The named integration tests, private regressions and report already exist on the base; I will preserve them and verify their claims, adding exact-capacity detail-text coverage in the permitted test module. The mutation command initially needed its target parent directory created; it is now running.
Added two private regression tests for the actual 32-byte field and 128-byte reason arrays, including exact ASCII capacity and UTF-8 truncation. The first mutation run and focused tests are in progress.
All five private mutation regression tests pass in 0.00 seconds, including both additions, and focused C API clippy passes. The integration run is waiting on the shared cargo build lock; the full mutation sweep remains active.
The eight exported-function regression tests pass in 0.00 seconds. The report now distinguishes existing base coverage from the two redo additions. Gate formatting, specification checks and workspace clippy have passed; mutation verification continues.
The mutation runner reproduced the supplied copy_text timeout (delete ! at line 155); its saturating decrement can repeat at zero without a limit. No production fix is made. Gate lint baseline checks and C release compilation have passed.
- 2026-12-04T13:12:23Z launcher: no commit for 60 s; 337 s elapsed. Files changed so far: capi/src/lib.rs, docs/mutants/capi-1-precheck-error.md, docs/worker-notes/demand-f937dd03a61941cabe52fd0b84a1f1b4.md.
First cargo-mutants 27.1.0 sweep completed: 64 tested, 55 caught, 8 unviable, 1 timeout, no missed mutants (exit 3 from the known timeout). Starting the required second sweep; the full gate continues.
Verified structured mutation outcomes: both precheck >= mutations, esz returning 1 and error_kind returning 1 are CaughtMutant. Workspace tests including C API and wasm consumers passed; the gate has reached no_std host testing.
Second mutation sweep passed its unmutated baseline and is testing 64 mutations with a 20-second per-test timeout. The gate is still running no_std host compilation; no new failure has appeared.
Both validation processes remain active without a new failure: second mutation sweep after its baseline, and gate no_std host compilation. Production code and existing integration tests remain unchanged.
The second sweep reproduced only the known copy_text timeout so far. Gate no_std host tests and rustdoc have passed; it has moved to the microcontroller target build.
Gate passed the microcontroller core and C static-library builds, C smoke test (898 checks), generated header check and static/shared C documentation examples. It is compiling the WebAssembly wrapper; second mutation sweep remains active.
Second sweep completed identically: 64 tested, 55 caught, 8 unviable, 1 known timeout, zero missed. The four named survivors are caught again. Gate also passed WebAssembly 1010-row bit replay and Python binding tests and has reached Go checks.
Gate stopped at Go staticcheck because its default cache is outside writable roots. I will rerun the unchanged gate with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE inside target/, after the completed second mutation sweep.
Rechecked second-run outcomes for each requested mutation: all four are CaughtMutant. Gate retry uses only target-local cache directories and has passed its initial checks again.
Target-local caches resolved the gate failure: staticcheck and golangci-lint now report 0 issues. The retry has repeated Rust/no_std/C/wasm/Python checks successfully and is running Go race tests and benchmarks.
Go race tests and the benchmark invocation passed. The gate is checking Go cross builds; no source changes were needed for the cache workaround.
Go cross builds passed. The gate is running Perl syntax and policy checks, with syntax checks passing so far; all requested mutation verification is complete.
Perl policy checks and all 667 Perl tests passed despite existing portability warnings. MATLAB generated-file and style/lint/metric checks passed; the gate continues through MEX and Excel checks.
