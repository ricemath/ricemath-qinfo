Inspect the pinned base and named test files for Unix-only APIs.
Guard shell-script tests as a whole because they require Unix shells and symlinks.
Inspect current tests for any other explicit Unix dependencies from the task.
Run the focused Rust test if available; do not run the blocked full gate.
Confirmed the pinned test has no Unix guard; added a file-level Unix cfg because all cases execute sh and create Unix symlinks.
Next run the focused lint_script integration test and inspect the diff.
Focused command `cargo test --offline --locked --test lint_script` passed all 4 tests.
The full gate is explicitly blocked by this run's instructions; final review confirms only the test guard and required notes changed.
