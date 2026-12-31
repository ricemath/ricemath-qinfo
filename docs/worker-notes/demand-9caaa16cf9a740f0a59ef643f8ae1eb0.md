I will resolve the retained README export-reader failure for generated number forms.
I will preserve the existing function implementations and task scope.
I will reproduce the failing focused test, update the reader, and run affected tests and lint checks.
The full gate is reserved for the factory under this session's explicit instructions.
Reproduced the retained panic in readme_index_covers_root_function_exports; updated its reader to exclude declarations from src/generated/ while preserving all plain-function checks.
All 18 documentation-example tests now pass; number-form generation and bibliography checks pass. Rustfmt requested layout changes, which are applied; lint and affected number-form/fixture tests are next.
Workspace Clippy with -D warnings, lint policy/self-test, Ruff and fixture MANIFEST checks pass. The focused module and generated-form test run is compiling; full gate remains reserved for factory validation.
Completed: all 160 focused tests pass, including the retained README regression, generated-form unit tests, number-form bit checks, and fixture replays for all assigned modules. Cargo fmt and diff checks pass; the factory must run the full gate. Only the documentation export reader and this required work note were changed.
