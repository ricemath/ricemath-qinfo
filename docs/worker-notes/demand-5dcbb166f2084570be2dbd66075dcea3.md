Implement the ctypes package, typed public API, and focused tests within the authorized paths.
Read repository rules and C ABI before writing; preserve existing gate steps.
Run Python lint/tests and the full gate; record results and any blockers here.
Initial test failed as required. Added the ABI table and adapters; built the C library and native core bit stream. Next: typed API and bit/error tests.
Bindings import successfully. Native bit stream is available; adding generated golden bits, error details, and stub signature coverage.
