Fix the reported static type errors in the Python fixture replay test.
Keep replay behavior and the existing task plan unchanged.
Run Python lint, focused replay tests, and the declared project gate.
Added layout-specific result casts and explicit None narrowing; Pyright reports zero errors.
All 15 Python tests passed in 0.27 seconds, including replay of 1010 rows; fixed a new Ruff line-length error before the gate.
Final verification: Pyright has zero errors; Ruff check and format pass; gate exited 0 with GATE GREEN.
The gate Python step passed all 15 tests in 0.26 seconds and replayed all 1010 fixture rows. No Git writes were run; the launcher records the change.
