I will inspect the retained package notice implementation and identify the missing wheel check.
I will use the current checkout index first, then inspect only relevant package and gate code.
I will repair the wheel path handling and prove NOTICE/package criteria with focused checks and gate.
- 2026-12-27T14:05:21Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/worker-notes/demand-9f7b058782dd4bcdb146c9b73f2a3f8c.md, python/pyproject.toml, python/pyrmathqinfo/_native.py, tools/gate.sh.
- 2026-12-27T14:06:21Z launcher: no commit for 60 s; 212 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/worker-notes/demand-9f7b058782dd4bcdb146c9b73f2a3f8c.md, python/pyproject.toml, python/pyrmathqinfo/_native.py, tools/gate.sh.
- 2026-12-27T14:07:22Z launcher: no commit for 60 s; 273 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/worker-notes/demand-9f7b058782dd4bcdb146c9b73f2a3f8c.md, python/pyproject.toml, python/pyrmathqinfo/_native.py, tools/gate.sh.
The first full gate found and localized the wheel archive verifier bug: absolute root paths need basename matching inside the wheel. Updated the verifier; rebuilt wheel and focused checks pass. Rerunning the full gate for final evidence.
- 2026-12-27T14:09:24Z launcher: no commit for 60 s; 395 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/worker-notes/demand-9f7b058782dd4bcdb146c9b73f2a3f8c.md, python/pyproject.toml, python/pyrmathqinfo/_native.py, tools/gate.sh.
Full gate found a shell continuation that fed the next venv command to the wheel verifier. Removed it; direct wheel comparison and venv creation pass. Final full gate running.
- 2026-12-27T14:11:26Z launcher: no commit for 60 s; 517 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/worker-notes/demand-9f7b058782dd4bcdb146c9b73f2a3f8c.md, python/pyproject.toml, python/pyrmathqinfo/_native.py, tools/gate.sh.
