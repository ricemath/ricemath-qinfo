Implement the assigned bipartite entropy row within its named file set.
Read the plan, provenance rules, and existing entropy/composite helpers first.
Add failing Rust coverage and independently generated oracle data before implementation.
Validate both float types, error order, physical identities, and the project gate.
Added Rust replay and property tests first; focused test fails because both APIs and their generated data are absent, as expected.
Oracle generator now covers ten state cases per API plus argument errors; investigating an O/S agreement failure before saving data.
Implemented both APIs and spec. Fixed exact Hermitian input generation and numpy scalar serialization; running focused replay and gate checks next.
Focused replay passes for both float types. Tightening source size and adding a non-Hermitian error case before the final gate run.
First complete gate ended GATE GREEN. Reduced duplicated test and marginal logic to respect the row size; rerunning final focused tests and gate after those edits.
Final focused tests pass in 0.01 s; strict ruff passes. Final gate is running; verifying protected paths against the original checkout.
Complete: final gate ended GATE GREEN, strict ruff and focused tests pass, regeneration is byte-identical, and composite.rs/lib.rs/tests/fixtures remain unchanged from the original checkout.
