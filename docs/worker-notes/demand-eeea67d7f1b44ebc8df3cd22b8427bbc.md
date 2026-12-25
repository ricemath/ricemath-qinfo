Start: read AGENTS.md, then implement Cargo features, lib.rs cfg_attr, keep.rs, gen_keep, sdist script, workflow jobs.
keep.rs, gen_keep, Cargo features done; next: ctypes fallback, sdist script, workflow, gate
sdist builds (removed license-files from pyproject: collides with root licences). Testing install check.
workflow, checker, gate step, thread test done; verifying clippy/fmt/ft-check, then docs
- 2026-12-25T04:39:13Z launcher: no commit for 60 s; 454 s elapsed. Files changed so far: .github/workflows/wheels.yml, CHANGELOG.md, docs/python-notes.md, docs/worker-notes/demand-eeea67d7f1b44ebc8df3cd22b8427bbc.md, python/README.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/keep.rs, python/pyo3/src/lib.rs, python/pyproject.toml, python/pyrmathqinfo/_native.py, python/tests/test_bdd_pyo3_errors.py.
lint fixed; full gate running in background (target/gate-qinfo.log)
- 2026-12-25T04:41:14Z launcher: no commit for 60 s; 575 s elapsed. Files changed so far: .github/workflows/wheels.yml, CHANGELOG.md, docs/python-notes.md, docs/worker-notes/demand-eeea67d7f1b44ebc8df3cd22b8427bbc.md, python/README.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/keep.rs, python/pyo3/src/lib.rs, python/pyproject.toml, python/pyrmathqinfo/_native.py, python/tests/test_bdd_pyo3_errors.py.
