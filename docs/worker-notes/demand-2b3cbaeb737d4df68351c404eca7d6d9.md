# Notes: QINFO-PYPI-MACOS-RUNNERS-THAT-EXIST

- Plan: replace the two retired runners with macos-15-intel (x86_64) and macos-15 (arm64) in wheels.yml, python/pyo3/tests/test_wheel.py, docs/python-wheels.md. Done.
- Added a retired-runner check to tools/check_wheels_workflow.py (all .github/workflows/*.yml) plus a self-test mutation. Self-test passes (17), real workflow passes.
- Run tools/gate.sh last (may not run fully on this machine; report what happens).
- Gate run: GATE GREEN after wrapping one line that failed ruff E501. Committed; no push.
- 2026-12-08T22:43:54Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python-wheels.md, docs/worker-notes/demand-2b3cbaeb737d4df68351c404eca7d6d9.md, python/pyo3/tests/test_wheel.py, tools/check_wheels_workflow.py.
- 2026-12-08T22:44:54Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python-wheels.md, docs/worker-notes/demand-2b3cbaeb737d4df68351c404eca7d6d9.md, python/pyo3/tests/test_wheel.py, tools/check_wheels_workflow.py.
- 2026-12-08T22:45:55Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python-wheels.md, docs/worker-notes/demand-2b3cbaeb737d4df68351c404eca7d6d9.md, python/pyo3/tests/test_wheel.py, tools/check_wheels_workflow.py.
- 2026-12-08T22:46:55Z launcher: no commit for 60 s; 301 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python-wheels.md, docs/worker-notes/demand-2b3cbaeb737d4df68351c404eca7d6d9.md, python/pyo3/tests/test_wheel.py, tools/check_wheels_workflow.py.
- 2026-12-08T22:47:55Z launcher: no commit for 60 s; 362 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python-wheels.md, docs/worker-notes/demand-2b3cbaeb737d4df68351c404eca7d6d9.md, python/pyo3/tests/test_wheel.py, tools/check_wheels_workflow.py.
