# Notes QINFO-PYPI-PUBLISH-ACTION-REAL-PIN
- Plan: replace the bad pypa/gh-action-pypi-publish pin in .github/workflows/wheels.yml with v1.14.3 commit 7245906f.
- Add tools/check_action_pins.py (with --self-test) that fails on the bad pin and on non-40-hex uses: shas; call it from tools/gate.sh.
- Verify with git grep and the gate.
- 2026-12-09T01:49:58Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/worker-notes/demand-5dff65156fc646b8b28b0acb0a3abda9.md, tools/check_wheels_workflow.py.
- 2026-12-09T01:50:58Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/worker-notes/demand-5dff65156fc646b8b28b0acb0a3abda9.md, tools/check_wheels_workflow.py.
- 2026-12-09T01:51:58Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/worker-notes/demand-5dff65156fc646b8b28b0acb0a3abda9.md, tools/check_wheels_workflow.py.
