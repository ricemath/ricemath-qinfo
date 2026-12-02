Implement the ctypes package, typed public API, and focused tests within the authorized paths.
Read repository rules and C ABI before writing; preserve existing gate steps.
Run Python lint/tests and the full gate; record results and any blockers here.
Initial test failed as required. Added the ABI table and adapters; built the C library and native core bit stream. Next: typed API and bit/error tests.
Bindings import successfully. Native bit stream is available; adding generated golden bits, error details, and stub signature coverage.
- 2026-12-02T14:50:58Z launcher: no commit for 60 s; 240 s elapsed. Files changed so far: docs/worker-notes/demand-5dcbb166f2084570be2dbd66075dcea3.md, python/ricemath_qinfo/__init__.py, python/ricemath_qinfo/_bind.py, python/ricemath_qinfo/_native.py, python/ricemath_qinfo/py.typed, python/tests/test_bind.py, tools/gate.sh.
- 2026-12-02T14:52:28Z launcher: no commit for 60 s; 330 s elapsed. Files changed so far: docs/worker-notes/demand-5dcbb166f2084570be2dbd66075dcea3.md, python/ricemath_qinfo/__init__.py, python/ricemath_qinfo/__init__.pyi, python/ricemath_qinfo/_bind.py, python/ricemath_qinfo/_native.py, python/ricemath_qinfo/py.typed, python/tests/test_bind.py, tools/gate.sh.
Focused tests pass (3 tests, 0.14 seconds). Tightening all-rule Ruff compliance and reducing the source line count before the full gate.
Forty independent Rust-bit cases pass, including complex outputs. Ruff autofixes expanded tables; compressing those without changing behavior or lint settings.
Full gate started. Focused tests pass in 0.13 seconds; finishing one export-list lint and the line-budget reduction.
Full gate reached GATE GREEN; all Rust/C/Wasm checks passed. Resolving Python lint findings and enforcing the row line budget before final rerun.
Python all-rule lint and format checks are clean; 40 core-bit cases and loader/error/stub tests pass. Running the final full gate.
Complete: final full gate exited 0 with GATE GREEN; Ruff/format clean, 3 pytest tests passed in 0.13 seconds, all 62 ABI prototypes matched, Cargo.lock unchanged; 397 added lines including these notes. No git writes or publishing performed.
