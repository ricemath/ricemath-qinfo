I will inspect the retained Excel implementation and the repository gate configuration.
I will reproduce the reported XLL LoadLibrary failure and identify its cause without changing protected gate files.
I will preserve the Excel replay criteria, make only authorized fixes, and run the declared gate.
The retained source already has the 29 Excel bindings, extended fixture reader, and wasm extensions; the full declared gate is running to reproduce the review finding.
The gate has passed fixture/spec/documentation checks and clippy; Rust tests are compiling. The XLL harness passes a relative path with forward slashes directly to LoadLibraryW; I will test path handling once the gate builds its artifacts.
- 2026-12-04T13:57:27Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: README.md, docs/go.md, docs/worker-notes/demand-10dabe7a62ec4d599a72d69bcaf40f2d.md, go/docs_test.go, go/example_test.go, matlab/src/mex_core.c, matlab/tests/test_part1.m, tools/gate.sh, tools/matlab/gen_mex.py.
Rust, C, documentation, and Python checks passed. The gate skips wasm because wasm32-unknown-unknown is absent on this host; I will preserve that limitation in the final evidence and continue through XLL.
The first gate run stopped in Go staticcheck because its default cache is read-only. I will rerun with XDG_CACHE_HOME inside target/. The focused Excel negative test correctly fails when RICEMATH_QINFO_RESULTS is unset and its integer/enum test passes.
A minimal MinGW DLL using the same _Thread_local storage and shared-link flags imports libgcc_s_seh-1.dll; adding -static-libgcc removes that import. I am testing both DLLs under Wine to establish whether this explains loader error 126 before requesting any protected-path change.
