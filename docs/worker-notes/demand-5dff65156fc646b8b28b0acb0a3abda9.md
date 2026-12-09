# Notes QINFO-PYPI-PUBLISH-ACTION-REAL-PIN
- Plan: replace the bad pypa/gh-action-pypi-publish pin in .github/workflows/wheels.yml with v1.14.3 commit 7245906f.
- Add tools/check_action_pins.py (with --self-test) that fails on the bad pin and on non-40-hex uses: shas; call it from tools/gate.sh.
- Verify with git grep and the gate.
