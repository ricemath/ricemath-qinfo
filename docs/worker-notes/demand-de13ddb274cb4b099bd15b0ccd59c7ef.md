Implement the Excel part 2 bindings and fixture replay after inspecting the existing plan and wrappers.
Write replay tests first and prove failures before adding missing implementation.
Use the explicitly authorized wasm scope extension only where existing bindings lack required functions.
Run focused Node checks and the repository gate; preserve generated fixtures and existing APIs.

Replay test written first: confirmed missing bindings and missing results fail; adding implementation next.
Added 25 Excel functions and eleven appended wasm bindings; preparing independent native fixture adapters.
Native extra fixture adapters added; first build checks all new Rust calls compile.
Focused Node replay executed against rebuilt wasm; resolving replay or lint findings next.
Focused replay and clippy are running; native stream coverage includes six additional fixture pairs.
Fixed malformed subsystem-list handling and TypeScript signatures; formatting and focused replay rerun.
Fixed exported wasm function count to include appended bindings; updated count and unknown-function unit assertions.
Excel replay passes 878 f64 bound rows and reports 171 unbound rows; added fractional/invalid integer and enum coverage, and fixture caching across all 22 files.
Strict Excel lint and types passed; validating expanded replay and gate while preserving default stream compatibility.
Preserved the original 1010-row native stream for existing language consumers; --extended adds the new fixture pairs for Excel and wasm replay.
Checked TypeScript parses compact JSDoc tags; kept descriptions and complete parameter units while reducing the Excel change size.
Full Rust workspace tests passed; no_std gate step is compiling. Rerunning final focused replay against the completed native stream.
Expanded wasm replay passed all 2098 rows in both precisions; corrected Excel error assertions to match Error string formatting.
Native results retain fixture inputs and internal-buffer semantics; extended replay has all 43 function names in both precisions.
Verified extended wasm bits and seven focused Node tests; base-stream fallback preserves supplied rows and appends only new fixture results.
