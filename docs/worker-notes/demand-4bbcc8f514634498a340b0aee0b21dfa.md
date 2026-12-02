Read the repository plan and rules before changing the generator.
Fix the reported unbound-variable and iterable-style findings with a small refactor.
Run focused fidelity tests and the declared project gate to verify the change.
Changed error-row handling to return before value calculations and replaced the fixed error-case list with a tuple; focused Rust tests and Pyright pass, with fixture equivalence and gate checks next.
