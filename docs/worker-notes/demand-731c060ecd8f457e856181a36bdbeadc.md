Fix the reported static type errors in the Python fixture replay test.
Keep replay behavior and the existing task plan unchanged.
Run Python lint, focused replay tests, and the declared project gate.
Added layout-specific result casts and explicit None narrowing; Pyright reports zero errors.
All 15 Python tests passed in 0.27 seconds, including replay of 1010 rows; fixed a new Ruff line-length error before the gate.
