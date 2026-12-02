Read the repository plan and rules before changing the generator.
Fix the reported unbound-variable and iterable-style findings with a small refactor.
Run focused fidelity tests and the declared project gate to verify the change.
Changed error-row handling to return before value calculations and replaced the fixed error-case list with a tuple; focused Rust tests and Pyright pass, with fixture equivalence and gate checks next.
Finished: Pyright, refurb, Ruff, focused Rust tests, and tools/gate.sh pass (GATE GREEN); all 380 generated rows per precision match existing data exactly, without rewriting data files.
