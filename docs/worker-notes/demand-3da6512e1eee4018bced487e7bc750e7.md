# Worker notes: QINFO-PYPI-VERSION-0-1-1-IN-THE-WHOLE-TREE

Plan: set every current package version to 0.1.1 (Cargo.toml files, lock entries of own packages,
pyproject, CITATION.cff, language folders, gate wheel name, docs, VERSION tests). Keep 0.1.0 history text.
Add a gate check that python/pyproject.toml version equals root Cargo.toml version.
Update docs/python-release.md (Python follows crate, first PyPI release 0.1.1, tag py-v0.1.1).

- start: grep for 0.1.0 across the tree.
