Implement the remaining C exports using the existing export macro and error-detail boundary.
Read the plan, provenance rules, and core contracts before changing capi/src/lib.rs.
Add parity, invalid-input, error-detail, and export-address tests before the exports.
Run focused C API tests and tools/gate.sh; keep the implementation within the task scope.
Read the boundary macro and core contracts; new shapes can reuse precheck, run, and finish.
