Implement the Java jar packaging and native resource loader within the assigned scope.
Read the plan and current binding before editing; preserve the public API and offline gate.
Add focused checks for bundled loading, unsupported platforms, POM metadata and workflow publishing guards.
Run the project gate and record the observed results before handing off.
Unsupported-platform test failed on the original loader as expected; implemented platform resource selection and private extraction with unload-before-delete cleanup.
