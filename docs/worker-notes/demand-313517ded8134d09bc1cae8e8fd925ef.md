I will inspect the current shared-number dependency and Python source-package gate setup.
I will correct the retained packaging failure within the authorized files and preserve the existing number implementation.
I will run focused Rust checks and the relevant lint/package checks that this environment permits.
The initial locked check correctly rejected a stale pyo3 lock file after adding the direct path dependency; an offline unlocked check regenerated it and passed.
The focused number_types Rust tests passed (2/2). Next I am checking the lock diff, formatting, lint baseline, and pyo3 locked build.
