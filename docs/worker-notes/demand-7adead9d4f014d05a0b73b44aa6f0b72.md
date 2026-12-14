I will improve the existing Go user page using the repository's function descriptions and Go API.
I will retain useful installation, accuracy, and technical details and add a section for every function.
I will add executable documentation checks so displayed outputs come from Go calls.
I will run the focused Go tests and the declared project gate, without changing binding code.
The inherited page already covers all 54 calculations. I found missing accuracy maxima, incorrect release wording, stale install advice in docs/go.md, and an older link test that rejects section anchors; focused checks are running.
Focused tests exposed a second inherited failure: the example regex swallowed the import-only block and produced invalid Go. I constrained it to one fence and added a failing check for missing accuracy and corrected release facts.
All replay checks pass. Their measured maxima are 498203.9615535736 and 7.771063111152342 rounding units times scale, both from Bures distance; its near-equal-state subtraction explains the larger double-precision ratio. I also found malformed input rows and missing NoValue classifications for Haar and mutual information.
I repaired the argument tables, separate invalid-input from no-value causes, and explain both precisions in every section. The page now has Go-only release notes and measured accuracy; docs/go.md now uses checkout installation. I am adding signature and measured-accuracy regression checks before the gate.
The page checker passes. The full project gate is running; focused tests now cover exact signatures, all 56 example outputs, section anchors, and the two accuracy figures. I am checking lint output and the final documentation diff.
The full pure-Go suite passes in about 3 seconds. Lint found inherited subprocess-helper issues (deprecated runtime.GOROOT and a dynamic executable); I replaced the helper with the literal go command. I use a temporary lint cache because the default cache is read-only here. The project gate continues.
Go lint reports zero issues and the full pure-Go suite passes in 2.778 seconds. Documentation and test edits are complete. I am waiting for the full gate, which has passed page checks, formatting, Rust clippy, and the C, JavaScript, Python and shell lint stages.
The gate is still compiling the Rust workspace tests; no failure has been reported. The final page check and whitespace check pass after the last wording correction.
The Rust workspace tests and all 66 Rust/WebAssembly documentation examples pass. The validation report is current. The gate has advanced to the no_std host test build.
The no_std test binaries are still compiling. No additional change is needed; I am keeping the completed documentation stable while the mandatory gate finishes.
The mandatory no_std build remains in progress without new output or failure. The completed Go documentation and executable checks remain unchanged.
The no_std host tests, warnings-as-errors rustdoc build, microcontroller core build, and C99 smoke test (898 checks) pass. The gate is now building the remaining target libraries and bindings.
C documentation examples and WebAssembly replay pass (2584 rows with equal bits). The gate printed pre-existing Python lint findings and continued to the Python extension build; I have left those files outside the Go task unchanged.
The Python extension build and its 43 package tests pass. The gate is building the wheel for its installation replay, then will reach Go and the remaining bindings.
The wheel built successfully. Its installation replay is still running; the gate has not exited or reported a new failure.
The installed-wheel replay passes all 17 tests. The gate has reached Go: build, vet, formatting, staticcheck and golangci-lint all pass with zero issues. Race-enabled tests and benchmarks are running.
Race-enabled Go tests pass: the main package took 29.745 seconds and cgo took 1.464 seconds. The gate is proceeding through benchmarks and platform builds.
Go benchmarks pass. Cross builds are running for Linux ARM64, macOS ARM64, Windows AMD64, WebAssembly and big-endian Linux s390x. No documentation or source changes remain pending.
The gate stopped at the standalone Go module copy: git archive did not produce a tar stream. All Go platform builds passed. I am diagnosing the checkout's read-only git archive support without changing the gate or protected project files.
The checkout Git shim truncates binary stdout (12 KB), but --output writes a valid 1.35 MB archive with 61 entries. I added a temporary /tmp command adapter that streams the exact git-created archive from disk, and will rerun the unchanged gate with that adapter and a writable lint cache.
- 2026-12-14T00:01:07Z launcher: no commit for 60 s; 1260 s elapsed. Files changed so far: docs/go.md, docs/worker-notes/demand-7adead9d4f014d05a0b73b44aa6f0b72.md, go/README.md, go/docs_test.go, go/readme_page_test.go.
