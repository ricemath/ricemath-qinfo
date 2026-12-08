# Notes: QINFO-PYPI-MACOS-RUNNERS-THAT-EXIST

- Plan: replace macos-13 with macos-15-intel and macos-14 with macos-15 in wheels.yml, python/pyo3/tests/test_wheel.py, docs/python-wheels.md.
- Add a gate check in tools/check_wheels_workflow.py that fails on macos-13/macos-14 under .github/workflows/.
- Run tools/gate.sh last (may not run fully on this machine; report what happens).
