# worker notes demand-ceccdc2a1d154a64a93f5c842fe63eab
- Plan: add .github/cross.toml (exact text), set CROSS_CONFIG in release-ci.yml job emulated, add a test in capi/tests/ reading both files.
- Check AGENTS.md rules, then edit. Run only the focused test, not the full gate.
- Done: cross.toml, release-ci CROSS_CONFIG, capi/tests/cross_config.rs passes (3 tests). Committing; full gate not run (time limit).
