# demand-a3e7bd31 worker notes
Fix ruff C901 in python/pyrmqinfo/_bind.py make() by splitting invoke into module helpers.
Then run gate.
- ruff C901 fixed by splitting make() into sizes/inputs/outputs/convert; also fixed TRY003/EM101/N818/S603/ISC004 lint-only (owner rule 3). Running gate.
- 2026-12-07T21:35:17Z launcher: no commit for 60 s; 152 s elapsed. Files changed so far: docs/worker-notes/demand-a3e7bd31dc744c70a9d26ddbc2bced0c.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/bind.rs, python/pyo3/src/lib.rs, python/pyrmqinfo/_bind.py, python/pyrmqinfo/_types.py, python/tests/test_bdd_pyo3_errors.py.
- 2026-12-07T21:36:18Z launcher: no commit for 60 s; 212 s elapsed. Files changed so far: docs/worker-notes/demand-a3e7bd31dc744c70a9d26ddbc2bced0c.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/bind.rs, python/pyo3/src/lib.rs, python/pyrmqinfo/_bind.py, python/pyrmqinfo/_types.py, python/tests/test_bdd_pyo3_errors.py.
- 2026-12-07T21:37:20Z launcher: no commit for 61 s; 274 s elapsed. Files changed so far: docs/worker-notes/demand-a3e7bd31dc744c70a9d26ddbc2bced0c.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/bind.rs, python/pyo3/src/lib.rs, python/pyrmqinfo/_bind.py, python/pyrmqinfo/_types.py, python/tests/test_bdd_pyo3_errors.py.
- gate exit 0, GATE GREEN. Done.
