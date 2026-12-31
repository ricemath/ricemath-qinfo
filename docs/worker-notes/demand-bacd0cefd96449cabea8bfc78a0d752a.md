Inspect the pinned base and named test files for Unix-only APIs.
Guard shell-script tests as a whole because they require Unix shells and symlinks.
Inspect current tests for any other explicit Unix dependencies from the task.
Run the focused Rust test if available; do not run the blocked full gate.
