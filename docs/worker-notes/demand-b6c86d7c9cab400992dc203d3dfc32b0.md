Implement the assigned bipartite entropy row within its named file set.
Read the plan, provenance rules, and existing entropy/composite helpers first.
Add failing Rust coverage and independently generated oracle data before implementation.
Validate both float types, error order, physical identities, and the project gate.
Added Rust replay and property tests first; focused test fails because both APIs and their generated data are absent, as expected.
Oracle generator now covers ten state cases per API plus argument errors; investigating an O/S agreement failure before saving data.
Implemented both APIs and spec. Fixed exact Hermitian input generation and numpy scalar serialization; running focused replay and gate checks next.
Focused replay passes for both float types. Tightening source size and adding a non-Hermitian error case before the final gate run.
