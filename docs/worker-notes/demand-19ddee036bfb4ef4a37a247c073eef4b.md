Implement the remaining C exports using the existing export macro and error-detail boundary.
Read the plan, provenance rules, and core contracts before changing capi/src/lib.rs.
Add parity, invalid-input, error-detail, and export-address tests before the exports.
Run focused C API tests and tools/gate.sh; keep the implementation within the task scope.
Read the boundary macro and core contracts; new shapes can reuse precheck, run, and finish.
- 2026-12-02T08:28:50Z launcher: no commit for 60 s; 121 s elapsed. Files changed so far: docs/worker-notes/demand-19ddee036bfb4ef4a37a247c073eef4b.md.
Added parity and ABI tests first; the base fails to compile for missing exports. Extended export kinds and added all 26 pairs; focused compilation now checks the implementation.
All 19 focused tests pass; both parity tests and all typed ABI checks pass. Gate clippy and lint checks passed. Clarified pointer widths and documented units; vector output uses normal overlap checks.
