# Worker notes: QINFO-PYPI-VERSION-0-1-1-IN-THE-WHOLE-TREE

Plan: set every current package version to 0.1.1 (Cargo.toml files, lock entries of own packages,
pyproject, CITATION.cff, language folders, gate wheel name, docs, VERSION tests). Keep 0.1.0 history text.
Add a gate check that python/pyproject.toml version equals root Cargo.toml version.
Update docs/python-release.md (Python follows crate, first PyPI release 0.1.1, tag py-v0.1.1).

- start: grep for 0.1.0 across the tree.
- 2026-12-09T00:52:27Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: CITATION.cff, Cargo.lock, Cargo.toml, capi/Cargo.toml, capi/src/lib.rs, docs/perl.md, docs/python-release.md, docs/python-wheels.md, docs/worker-notes/commit-msg.txt, docs/worker-notes/demand-3da6512e1eee4018bced487e7bc750e7.md, excel/manifest.xml, excel/package.json.
- 2026-12-09T00:53:27Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: CITATION.cff, Cargo.lock, Cargo.toml, capi/Cargo.toml, capi/src/lib.rs, docs/perl.md, docs/python-release.md, docs/python-wheels.md, docs/worker-notes/commit-msg.txt, docs/worker-notes/demand-3da6512e1eee4018bced487e7bc750e7.md, excel/manifest.xml, excel/package.json.
- 2026-12-09T00:54:28Z launcher: no commit for 60 s; 331 s elapsed. Files changed so far: CITATION.cff, Cargo.lock, Cargo.toml, capi/Cargo.toml, capi/src/lib.rs, docs/perl.md, docs/python-release.md, docs/python-wheels.md, docs/worker-notes/commit-msg.txt, docs/worker-notes/demand-3da6512e1eee4018bced487e7bc750e7.md, excel/manifest.xml, excel/package.json.
