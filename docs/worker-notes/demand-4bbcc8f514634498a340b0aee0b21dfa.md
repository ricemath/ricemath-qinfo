Implement process and average gate fidelity in the channel module within the assigned file set.
Read the plan, provenance, existing channel validation and oracle conventions first.
Start with a failing integration test, generate independent reference data, then implement the formulas.
Run the focused Rust tests and the declared gate; record results and any blockers here.
- 2026-12-02T01:54:31Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-4bbcc8f514634498a340b0aee0b21dfa.md, tests/gate_fidelity.rs.
Read repository rules and existing Pauli/GAD data conventions; the initial Rust property test fails with unresolved imports for both new functions, as required. Next generate independent O/X data and implement the prescribed ordered sum.
Implemented both functions and generated 380 reference rows per precision. The first replay found empty error-row arguments needed the shared parser's '-' sentinel; corrected the generator and regenerated data. Focused replay and property tests now pass; next run the full gate.
The gate passed Rust formatting, clippy, fixture integrity and specs, then requested generator type annotations and iterable unpacking under the existing lint standard. Added these without changing oracle calculations; rerun the gate next.
Full Rust integration tests passed; two new doctests needed explicit f64 on their matrix constructors for inference. Corrected the examples and rerun the full gate, including no_std checks.
The full integration suite, all 53 doctests and the unchanged validation report pass. The gate is now checking no_std tests, documentation and the microcontroller target; no protected source or fixture files were edited.
Completed: focused tests pass (380 generated rows per precision plus route P); tools/gate.sh ended GATE GREEN, including full/default and no_std tests, rustdoc, lint checks and the thumbv7em-none-eabihf build. Both functions are documented and specified; base failure was demonstrated before implementation.
