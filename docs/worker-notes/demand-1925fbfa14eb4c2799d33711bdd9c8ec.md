# Worker Notes: QINFO-INSTALL-TEXTS-STAY-TRUE-AFTER-A-RELEASE

Goal: Update install texts across user-facing pages (csharp, java, vb, wasm/js, and any others) so they are true before and after package publication. Add `<Authors>Kevin J. Rice</Authors>` to C# project file if missing. Add a gate check failing on "not on", "not yet on", or "not in" with NuGet, Maven Central, npm, CPAN, PyPI, or crates.io, and update any existing checks/tests.

Starting: searching for registry references and reading Cargo.toml and the four named READMEs.
Found:
- `csharp/README.md`: lines 17, 21, 856 have "not on nuget.org today", "Until a release is on nuget.org", "Not on nuget.org yet."
- `java/README.md`: lines 13, 39, 887 have "When the package is on Maven Central...", "Until then, build it from the source...", "Not on Maven Central yet."
- `vb/README.md`: line 11 has "The package is not on NuGet. Build it from the source..."
- `wasm/js/README.md`: line 2118 has "This part is in this repository and not in npm yet."
- `csharp/src/RiceMath.Qinfo.csproj` already has `<Authors>Kevin J. Rice</Authors>`.
- `python/README.md` lines 28-29 are in the platform table (stays as is).
Next: inspect `tools/check_pages.py` and add the new gate check + update the 4 READMEs.
Updated `csharp/README.md`, `java/README.md`, `vb/README.md`, `wasm/js/README.md`, and `tools/check_pages.py` (added `_ABSENT_REGISTRY_RE` check and `self_test` case).
Next: verify `check_pages.py` and `readme_for_users` test, then commit.
