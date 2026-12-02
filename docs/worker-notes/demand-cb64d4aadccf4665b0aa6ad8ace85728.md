This attempt fixes the reported unresolved imports in the Gell-Mann oracle generator.
I will inspect existing import conventions and keep changes within the assigned file set.
I will run the focused Rust tests and the project gate, and record the validation results.
The checkout already contains the implementation and data. CodeGraph has an empty index, so I inspected the named generator directly.
Changed the two oracle-only imports to importlib loading, matching the existing dynamic mirror import without disabling diagnostics.
Pyright reports zero errors and warnings; Ruff passes; all three focused Gell-Mann Rust tests pass. Oracle regeneration and the full gate are running.
Oracle regeneration succeeded with byte-identical SHA-256 hashes for both data files. The full project gate completed with GATE GREEN.
Finished: both reported import findings are resolved; Pyright, Ruff, focused Rust tests, full gate, and generator reproducibility checks pass.
