# demand-a3e7bd31 notes
- Plan: fix gate red (check_lints: python/pyo3/src/lib.rs has 1 lint exception, baseline says 0) and pyright findings in python/pyrmqinfo/_bind.py lines 72-93.
- Approach: remove the lint exception from lib.rs rather than weakening tools/lint; type-fix _bind.py.
- lint finding gone at head (check_lints ok); typed kinds/scalar as Any in _bind.py for pyright
- committed _bind.py typing fix; running tools/gate.sh
