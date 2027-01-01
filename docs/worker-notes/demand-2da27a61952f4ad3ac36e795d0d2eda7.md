I will check the existing Rényi entropy API and number-form index before changing it.
I will preserve plain results and use the task's allowed reason if the matrix input requires correlations.
I will add a focused regression check for any missing requirement and run affected checks.
The full gate is reserved for the factory by the session instructions.
Confirmed that Rényi entropy takes a density matrix and has no existing measured form. Its index still says 'uncertain: to do'; I will replace that with the explicit matrix-correlation exception permitted by the task, leaving the API unchanged.
Replaced only the Rényi entropy reason, regenerated the combined index, and added the changelog part. The complete number-form check, bibliography check, and parts check pass; focused Rust tests are running through mw-test.
mw-test failed before running tests because it passed pytest's --collect-only option to Cargo. I will run the selected Cargo integration tests directly; no Rust source, generated API, or fixture changed.
All 87 selected root integration tests passed, including entropy fixture replay and bit preservation. Clippy, rustfmt, lint baseline, fixture manifest, bibliography, parts, and complete number-form checks passed. The named C user_page target does not exist here; I will run the existing page_examples target instead.
Complete: both C page_examples tests passed (39.92 s), for 89 selected integration tests passed in total. The final complete index check and whitespace check pass; src/ and fixtures have no changes against the supplied base. Full gate and workspace suite remain reserved for factory validation, as instructed.
