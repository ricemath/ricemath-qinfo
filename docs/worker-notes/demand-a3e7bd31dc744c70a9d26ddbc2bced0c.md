# demand-a3e7bd31
Fix review finding: check_lints counts 1 lint exception in python/pyo3/src/lib.rs, baseline 0.
Plan: find the allow/expect attribute in lib.rs, remove it with a code fix (not by editing the baseline), rerun gate.
- replaced #[expect] cast in Real for f32 with Float::from_f64; running gate
