# Notes: QINFO-PYPI-MACOS-RUNNERS-THAT-EXIST

- Plan: replace the two retired runners with macos-15-intel (x86_64) and macos-15 (arm64) in wheels.yml, python/pyo3/tests/test_wheel.py, docs/python-wheels.md. Done.
- Added a retired-runner check to tools/check_wheels_workflow.py (all .github/workflows/*.yml) plus a self-test mutation. Self-test passes (17), real workflow passes.
- Run tools/gate.sh last (may not run fully on this machine; report what happens).
