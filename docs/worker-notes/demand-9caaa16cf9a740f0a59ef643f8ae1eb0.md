I will resolve the retained README export-reader failure for generated number forms.
I will preserve the existing function implementations and task scope.
I will reproduce the failing focused test, update the reader, and run affected tests and lint checks.
The full gate is reserved for the factory under this session's explicit instructions.
Reproduced the retained panic in readme_index_covers_root_function_exports; updated its reader to exclude declarations from src/generated/ while preserving all plain-function checks.
All 18 documentation-example tests now pass; number-form generation and bibliography checks pass. Rustfmt requested layout changes, which are applied; lint and affected number-form/fixture tests are next.
