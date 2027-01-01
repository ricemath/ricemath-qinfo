# SVERIF-2 report: release 0.1 against docs/sverif/dod.md

Independent recheck of the retained findings against docs/sverif/dod.md.
Current result: **B**, for missing verification evidence. No production code,
fixture, generator, lint exception or gate check was changed.

## Current statements (independent recheck, 2027-01-01)

Review base: `3754e8a83ac5528cff985e8b50d198315e67e949`.
This table and the current findings supersede earlier dispositions below.
Historical commands and counts are retained as history, not as runs on this base.
`partial` means the named checks pass but do not prove the entire statement in dod.md;
`no` identifies missing evidence, not a demonstrated numerical failure.

| Ids | Result | Evidence rerun in this recheck |
|---|---|---|
| D1.1 to D1.7, D1.12 | yes | `check_specs.py`: 21 specs, 54 functions, 54 implemented; sverif and the numerical targets compile and call the exported APIs |
| D1.8 | yes | `sverif::d1_8_core_items_exist` passes |
| D1.9 | yes | `sverif::d1_9_spec_modules_exist` passes; all 21 spec modules resolve |
| D1.10, D1.11 | yes | `sverif::plan_lists_implemented_extensions` passes; F3 closed |
| D1.13 | yes | stub/status scan and `check_specs.py` pass; no planned spec or stub macro |
| D1.14 | yes | f32/f64 fresh replays and module replays pass for the specified APIs |
| D2.1 | partial | six fresh eigenvalue rows at d = 1, 2, 3, 5, 7, 8; eight including explicit degeneracies were requested |
| D2.2 | partial | four fresh eigenvalue rows, plus `eigen::vectors_are_eigenvectors_f32/f64` on retained fixtures; five fresh residual matrices per type are not checked |
| D2.3 | yes | four fresh psd_sqrt rows, route O/X; `eigen::square_root_squares_back` and residual tests pass |
| D2.4 | partial | fresh purity rows pass; `state::replay_f32/f64` and `purity_and_trace` pass, but no fresh density_from_ket oracle row |
| D2.5 | partial | three fresh kron rows and six partial_trace rows pass; partial_trace has no fresh da = 1 or db = 1 row |
| D2.6 | partial | six fresh Werner rows each for negativity/log_negativity pass; no fresh partial_transpose or random rank-two row |
| D2.7, D2.8, D2.9, D2.10 | yes | `fresh_points_f32/f64`, `fresh_points_route_x` and near-one Renyi tests pass; conditioning factor is documented (F1 closed) |
| D2.11 | partial | three fresh states per concurrence/EOF function pass; requested pure, Werner and rank-two fresh set is incomplete |
| D2.12 | partial | `bloch` replay, round-trip, Pauli and f32/f64 tests pass; fresh oracle rows for these calls are absent |
| D2.13 | partial | all six channels have fresh rows, apply_kraus has two; depolarize has d = 3 only, not fresh dimensions through MAX_DIM |
| D2.14 | partial | fresh Choi, superoperator and PTM rows pass; kraus_from_choi has a property round trip but no fresh oracle row |
| D2.15 | yes | fresh Haar state/unitary comparisons at d = 1, 2, 4 and module properties pass |
| D2.16 | partial | fresh tests use fixture maximum k and Renyi amplification; the strict per-row/per-spec tolerance requirement is not proved by this maximum-k choice |
| D2.17 | partial | later-spec module tests cover retained values, but the fresh generator contains no rows for their extra functions |
| D3.1 | partial | `dimension_edges`, `eigen::checks_and_the_largest_dimension` pass; no per-function dimension-end matrix |
| D3.2, D3.3 | partial | `non_finite_inputs_name_the_argument`, `first_bad_argument_is_named` pass for their enumerated calls; not every float argument of every public function |
| D3.4, D3.5 | yes | Renyi alpha/error/continuity/rounding tests and `shannon_errors` pass |
| D3.6, D3.7 | yes | `cutoff_rejects_below_and_zeroes_inside`, `hermitian_tolerance_edges` pass |
| D3.8 | partial | `no_value_is_reachable` proves public NoValue via zero/dependent Haar, zero log-negativity and disjoint supports; no forced 64-sweep exhaustion |
| D3.9, D3.10, D3.11 | yes | public error-variant probes and f32/f64 extreme-scale checks in `hermitian_tolerance_edges` pass |
| D3.12 | partial | `out_slice_lengths`, `slice_lengths_and_counts`, module checks pass; not every output/work slice and tail is probed |
| D3.13, D3.14, D3.15 | yes | slice/count, probability-edge and module channel tests pass for their stated inputs |
| D3.16, D3.17 | partial | branch/zero/negative-zero probes pass for named functions; every spec branch and all zero-input functions are not enumerated |
| D4.1 to D4.9 | yes | `d4_1_eigenvalues`, `d4_2_to_5_purity_and_entropies`, `d4_6_to_8_distances`, partial-trace properties pass |
| D4.10 | partial | partial-transpose involution passes; its partial-trace identity is not asserted in `d4_10_to_12_entanglement` |
| D4.11 to D4.18 | yes | `d4_10_to_12_entanglement`, `d4_13_to_18_bloch_pauli_channels` and module properties pass |
| D4.19 | partial | norm, unitarity and repeatability pass; no many-sample oracle-normal amplitude mean check |
| D4.20 | partial | entropy/purity rotation and one f32 entropy comparison pass; not all spectral functions and types |
| D5.1 to D5.13 | partial | three d5 audits pass, preserving historical replay counts; they search names/text, not native calls; batch exposure and native error assertions remain open; binding replays were not rerun here |
| D6.1 | yes | `RUSTDOCFLAGS='-D missing_docs' cargo doc --offline --locked -j 2 --no-deps` passes |
| D6.2 | no | audit reports 27 of 66 public functions have no citation with a locator; accepted marker text on other functions does not prove a source was read (limit) |
| D6.3 | yes | audit reports 0 of 66 public functions have no f32 statement |
| D6.4 | yes | per-function example audit and `cargo test --offline --locked -j 2 --doc` pass |
| D6.5 | yes | bibliography check and citation scan preserve explicit unread/missing metadata; no newly verified locator claimed |
| D6.6 | partial | D6.6 summary check: 21 specs match, 0 specs differ; lexical summary matching does not prove formula/signature equivalence |
| D6.7 | yes | new report/follow-up/changelog text contains no home path, machine name or development branch |
| D7.1, D7.2 | yes | five fixture MANIFEST entries match; oracle-import audit passes; regenerated oracle rows are identical |
| D7.3 | yes (retained findings) | three tightened bounds and rationale audit pass; historical remaining wider bounds keep the reasons recorded below; not a new exhaustive tolerance audit |
| D7.4, D7.5 | yes | ignored-test and fixture-coverage audits pass; 48 verification tests, zero ignored |
| D7.6 | no | 13 reports; no top-level module report for batch, composite, distance, float, number, state, types; report presence alone also does not prove per-function mutant kills |
| D7.7 | SKIPPED | full gate is reserved for the factory by this session's explicit rules; historical GATE GREEN does not verify this head; lint tables unchanged |

## Current findings

- F1 (closed, A), D2.8/D3.4: `renyi_accuracy_documentation`,
  `renyi_near_one_f32`, `renyi_near_one_f64`, `renyi_f32_order_rounds_to_one`
  pass. Closure accepts the documented conditioning limit; no accuracy improvement is claimed.
- F3 (closed, A), D1.10/D1.11: `plan_lists_implemented_extensions` passes.
  The implemented extensions and the plan inventory agree.
- F2 (open, B): incomplete verification evidence, split below. No executed check
  produced a wrong numerical result. Passing an audit which reports a gap does not close it.

| Finding | State | Grade | Remaining evidence |
|---|---|---|---|
| F2-fresh | open | B | Complete the fresh-input cases and strict tolerance mapping listed as partial in D2 |
| F2-edges | open | B | Complete per-function D3 argument/dimension/slice/branch probes, including a public forced-sweep case or a justified reachability limit |
| F2-properties | open | B | Complete partial D4 properties, including partial-transpose trace, Haar amplitude mean and broader spectral/type invariance |
| F2-bindings | open | B | Batch surfaces, native named/error assertions and current-head replay evidence (D5) |
| F2-citations | limit | B | Read permitted source texts and record actual locators; offline input has no verified source text, and denied/nonfree sources cannot be used (D6.2) |
| F2-spec | open | B | Formula and signature equivalence beyond the passing summary-word audit (D6.6) |
| F2-mutants | open | B | Missing module/per-function mutation evidence (D7.6) |
| F2-gate | pending factory | B | Current-head full gate, exit 0 and last line GATE GREEN (D7.7) |

Closed F2 components: core inventory (D1.8/D1.9), per-function f32 wording
(D6.3), summary wording only (D6.6), and the three retained unexplained
bounds (D7.3). Their tests and numerical replays were run again; other components
of F2 remain open. Every open finding has grade B, so the lowest open grade is B.

## Historical evidence

The following sections retain the earlier runs, failures and repairs. Their old
SKIPPED/no/yes labels do not supersede the current table above.

## Tools missing

scipy (route X; the oracle imported with a stub; one install try was refused); upstream toqito (`--upstream-src` not used); numpy is 2.3.5 and
mpmath 1.3.0 (PROVENANCE.md pins 2.5.5 and 1.4.1); cargo-llvm-cov and cargo-public-api not checked (coverage SKIPPED).
The continuation environment lacks mpmath, so oracle regeneration was SKIPPED; the existing generated values were retained.
The seeded candidate input stream was compared before and after the generator lint corrections and is identical.
All 62 retained rows were checked against both fixture files after f32 and f64 rounding: no collision.

Continuation gate evidence: formatting, workspace Clippy, lint standard v1 and its self-test, workspace and no_std tests, doctests, docs, microcontroller builds, C smoke (898 checks), wasm replay (2584 rows), Python (19 tests), Go race tests and cross builds, Perl (667 tests), MATLAB replay (1010 rows), Excel (19 tests) and XLL build/static analysis passed.
The final XLL Wine harness could not start: `wineserver: mkdir ...: Read-only file system`.
A workspace runtime environment override did not change that result; a process-local directory mapping was unavailable (`No permissions to create a new namespace`). The remaining Wine harness check is SKIPPED, not correctness evidence; the gate did not print `GATE GREEN`.

Post-check correction: `Random` is imported for type checking, so the two generator annotations use a type rather than a dynamically imported variable. The scipy stub uses its module namespace, and redundant conversions of float inputs were removed. `pyright tools/sverif/fresh_points.py` reports `0 errors, 0 warnings, 0 informations`; Refurb and Ruff pass. `cargo fmt --all --check` passes. The focused SVERIF suite passes all 10 tests in 0.20 seconds; the ignored-only run has 0 tests. Candidate generation remains unchanged (63 candidates before fixture exclusion).

Post-check gate rerun: with the requested run-local temporary/cache directories, `tools/gate.sh` passed every stage through XLL cross-build and static analysis, then exited 1 at `XLL: UDF harness under wine`: `wineserver: mkdir ...: Read-only file system`. D7.7 remains SKIPPED; `GATE GREEN` was not printed. The runtime directory is outside the writable checkout; no gate or protected file was changed.

SVERIF: B 2026-12-06 dbecd555

## F1 and F3 resolution

F1: `renyi_entropy` now documents the accepted finite positive orders, the approximate
`1 / |1 - alpha|` rounding-error amplification for orders near one, and the `f32` rule:
use `f32::EPSILON / |1 - alpha|` to assess accuracy, prefer `f64` when necessary, and
expect the von Neumann path if the supplied order rounds to exactly one. The entropy spec
records the same guidance. `tests/sverif.rs` checks the documentation and the generated
near-one rows on both sides of one at dimensions two and four, for both float types,
using the stated factor. It also checks the exact-one path after `f32` order rounding.
No entropy implementation or generated reference value changed.

F3: PLAN.md's scope, adjustments 2, 3 and 5, and Later list now reflect the implemented
Stinespring conversions, multipartite partial trace, general Pauli channel and generalized
amplitude damping APIs. The Stinespring entry records the existing system-major convention
and dimension limit. `plan_lists_implemented_extensions` guards this inventory.

Validation: `cargo test --offline --locked -j 2 --test sverif`: 15 passed, 0 ignored,
0.25 s. The documentation and inventory checks failed before their respective corrections.

Resolution gate run: `nice -n 10 tools/gate.sh` passed prerequisites, fixtures, specs,
formatting, workspace Clippy, lint checks, workspace and no_std tests, doctests,
validation-report comparison, rustdoc, microcontroller builds, C, WebAssembly, Python,
Go (including race tests and cross-builds), Perl, MATLAB, Excel, and XLL build/static
analysis. It exited 1 at the final XLL Wine harness: `wineserver: mkdir
/run/user/1000/wine/server-*: Read-only file system`. Retrying the unchanged harness
with checkout-local `XDG_RUNTIME_DIR` and `TMPDIR` failed identically. `GATE GREEN`
was not reached; the Wine runtime check still requires a writable runtime environment.

## Fix 1 (QINFO-SVERIF-FIX-1): checks that SVERIF-2 skipped

- D2 fresh points: tools/sverif/fresh_points.py now draws rows for hermitian_eigen (values), psd_sqrt, kron, partial_trace (A and B), qubit_channel_kraus (6 channels), apply_kraus, choi_from_kraus, superoperator_from_kraus, ptm_from_kraus, haar_state and haar_unitary; the new draws come after the old ones, so the 62 old rows are unchanged. tests/sverif/generated/fresh_points.tsv has 105 rows (mpmath 1.4.1, route O). The tests `fresh_points_f32`, `fresh_points_f64` and `fresh_file_covers_skipped_functions` pass. kraus_from_choi has a gauge freedom and has no fresh row; route X is still SKIPPED.
- D3: `non_finite_inputs_name_the_argument` (NaN, inf, -inf in every float argument of 22 calls) and `first_bad_argument_is_named` (two bad arguments name the first in signature order) pass. Cutoff and NoValue probes are not written.
- D4: kron then partial_trace returns the factor, qubit Kraus completeness for the 6 channels, Haar outputs are normalised. Other D4 items remain SKIPPED.
- Binding replay tests (name search of function and error names, not a run): python/tests name none of these functions: average_gate_fidelity, ccnr_norm, choi_from_superoperator, complementary_channel, concurrence_pure, conditional_entropy, density_from_gell_mann, gell_mann_vector, generalized_amplitude_damping_kraus, hilbert_schmidt_distance, i_concurrence, jensen_shannon_divergence, kraus_from_stinespring, mutual_information, partial_trace_multi, pauli_channel_kraus, permute_subsystems, process_fidelity, realign, stinespring_from_kraus, superoperator_from_choi, trace_preserving_defect, unital_defect. python/tests do not name the error variants InvalidInput or NoValue, and go/*_test.go (outside go/cgo) do not name them either. capi/tests and the go tests name every function.
- Evidence: `nice -n 10 cargo test --offline --locked -j 2 --test sverif` passed all 16 tests, 0 ignored, in 0.34 s. The two E501 lines in tools/sverif/fresh_points.py were reformatted without changing the generated inputs; `python3 tools/lint/check_lints.py` passes with the existing 2 baseline exceptions.
- Continuation gate: `nice -n 10 tools/gate.sh` passed all stages before the XLL Wine harness, including workspace Clippy, lint standard v1 and its self-test, workspace and no_std tests, fixture integrity, C/wasm/Python/Go/Perl/MATLAB/Excel checks, and XLL cross-build and static analysis. It exited 1 at `XLL: UDF harness under wine`: wineserver could not create its server directory under `/run/user/1000/wine` (`Read-only file system`). A writable workspace `XDG_RUNTIME_DIR`, unsetting that variable, and the wine64 entry point produced the same failure. D7.7 remains blocked by the runtime filesystem; no gate check was skipped or weakened and no `GATE GREEN` result is claimed.

## Combined merge validation

Both the F1/F3 resolution and Fix 1 evidence above are retained. The near-one Renyi
probe now passes the generated row's variant to the helper extended by Fix 1.
`nice -n 10 cargo test --offline --locked -j 2 --test sverif` passed all 21 tests,
0 ignored, in 0.32 s. No library implementation or generated reference value changed.

The combined gate passed all stages through XLL cross-build and static analysis,
including workspace and no_std tests, doctests, C, WebAssembly, Python, Go, Perl,
MATLAB, and Excel checks. It exited 1 at the final XLL Wine harness because Wine
could not create its server directory on the read-only runtime filesystem.
`GATE GREEN` was not reached; the Wine harness still needs a writable runtime.

## Recheck 1 (QINFO-SVERIF-4-RECHECK-1)

Base commit b9239c72. `cargo test --offline --test sverif`: 21 passed, 0 ignored, 0.15 s.
No test of tests/sverif.rs is ignored, so no `#[ignore]` was removed. No library code, generated value or tool was changed.

- F1 (closed, yes): tests renyi_near_one_f32, renyi_near_one_f64 and renyi_f32_order_rounds_to_one pass; the renyi_entropy doc states the 1/|1 - alpha| factor (Fix 2 evidence above).
- F3 (closed, yes): test plan_lists_implemented_extensions passes (Fix 2 evidence above). D1.10 and D1.11 are now consistent with PLAN.md.
- F2 (open, B): the statements below were tried again and stay SKIPPED, because no check for them exists in tests/sverif.rs.
  - D1.8, D1.9: item list of src/{float,complex,error,types}.rs and spec `module` fields, not compared.
  - D2.2, D2.3, D2.4 (ket) , D2.5, D2.12 to D2.15, D2.17: Fix 1 added rows for most of these functions; the statement-level mapping was not redone. Route X (scipy) is not run: `python3 -I` has mpmath 1.3.0 and no scipy, and the sverif interpreter was not usable from this session.
  - D3.2, D3.3, D3.6 to D3.11, D3.13, D3.15 to D3.17: no probe for Cutoff, NoValue and other error variants.
  - D4.x except D4.9 and the three properties of Fix 1; D5.x binding replay (name search only: 23 functions missing in python/tests); D6.1 to D6.6; D7.2 to D7.6.
  - D7.7: the gate stops at the XLL Wine harness (read-only runtime filesystem). This was not rerun in this row; no `GATE GREEN` claim is made here.

The code is not shown wrong by any check; open items are missing checks, not failed ones.

SVERIF: B 2026-12-06 b9239c72

## Fix R2 4 (QINFO-SVERIF-FIX-R2-4-ROUTE-X-AND-WINE)

Base commit d634cb2d, 2026-12-07. This row changes tests only; no library code, fixture or gate check was changed.

- Route X (F2, D2): this box has scipy 1.16.3 and numpy 2.3.5 importable by `python3 -I` (mpmath 1.3.0). tools/sverif/fresh_points.py now writes the x column from `formulas.XROUTES` (read, not changed); a function with no X route (qubit_channel_kraus) keeps `-`. The rerun writes the same 105 rows with the same o column (compared field by field with the previous file); 93 rows have a route X value. The header line names the scipy and numpy versions. New test `fresh_points_route_x` in tests/sverif.rs checks that every row of a function with an X route has a value, that each value agrees with route O within `1e-6 * scale` (the `X_TOL` and `scale_of` of tools/oracle/gen_fixtures.py), and that at least 90 rows are checked. `cargo test --offline --test sverif`: 34 passed, 0 ignored. Route X is no longer SKIPPED.
- D7.7 (Wine): this box has a writable Wine runtime. `nice -n 10 tools/gate.sh` ran every stage, including `XLL: UDF harness under wine` (Wine made its prefix under target/xll/wine; the harness took 10 s), exited 0 and printed `GATE GREEN` as its last line. No gate check was changed or skipped. D7.7 is no longer SKIPPED. (The first gate run of this row stopped at Clippy `doc_markdown` on the new test's doc comment; the comment was fixed and the gate was run again from the start.)
- F2 still holds the other SKIPPED statements of Recheck 1 that this row does not cover (D1.8, D1.9, the D2 statement mapping, D5.x, D6.1 to D6.6, D7.2 to D7.6).
## Fix R2-2 (QINFO-SVERIF-FIX-R2-2): D1.8, D1.9, D6.1 to D6.6, D7.2 to D7.6

`cargo test --offline --locked -j 2 --test sverif`: 27 passed, 0 failed, 0 ignored, 0.62 s.
The six new tests are named in the table. No library code, spec, fixture or tool was changed.

| Id | Result | Command and output |
|---|---|---|
| D1.8 | yes | `grep -n 'pub ' src/{float,complex,error,types}.rs` lists `Float` with `private::Sealed` (impl for f32 and f64 only), `Complex<T>` with new, real, zero, one, conj, norm_sqr, abs, scale, is_finite and Add, Sub, Mul, Neg, `#[non_exhaustive] Error` with InvalidInput{name,reason}, NoValue{reason}, Display and core::error::Error, `MAX_DIM: usize = 64`, Subsystem, Pauli, QubitChannel. Test `d1_8_core_items_exist` calls each item: ok. |
| D1.9 | yes | `grep -H '^module:' spec/*.yaml`: all 21 specs have `status: implemented` and a module in {bloch, channel, composite, concurrence, distance, entropy, eigen, haar, ppt, represent, state}; each is a `pub mod` of src/lib.rs. The 10 specs that dod.md lists as without a module now map to existing modules (for example gell_mann to bloch). Test `d1_9_spec_modules_exist` also finds each of the 54 spec functions as `pub fn` in its module: ok. |
| D6.1 | yes | `RUSTDOCFLAGS='-D missing_docs' cargo doc --offline --locked --no-deps -q`: no output, exit 0. |
| D6.2 | no | Units and range: entropy docs state bits (for example renyi_entropy "in bits"). Citation: `grep -c 'Nielsen\|Wilde\|Watrous\|# References' src/*.rs` gave 0 in every file before the bibliography row; 39 function docs now hold a citation. Spec citations exist but have `read: none`. Fix R3-1 test `d6_2_functions_without_a_read_citation_are_reported` (tests/sverif.rs): 27 of 66 public functions have no citation with a locator (was 66 of 66 before the bibliography row QINFO-BIBLIOGRAPHY-1 added `# References` to the first part; the rest are listed in docs/missing-citations.txt). Result stays no (open finding). |
| D6.3 | no | A script over the doc block of each `pub fn` in src/: 63 public functions, 4 docs name `f32`. The f32 rule (D45) is not stated per function. Fix R3-1 test `d6_3_functions_without_an_f32_statement_are_reported`: 62 of 66 public functions have no f32 statement (the 4 that name f32 are the Renyi, accuracy and cutoff docs). Result stays no (open finding; src/ is outside this row). |
| D6.4 | yes | `cargo test --offline --locked --doc`: 65 passed, 0 failed, 0 ignored; 63 public functions. Test `d6_4_every_public_function_has_an_example` finds an Examples section with a code block in each of them: ok. |
| D6.5 | yes | `grep -h 'locator:' spec/*.yaml \| sort \| uniq -c`: 25 `missing`, 11 "routes O and S of the generator; documentation only", 1 "route O generator"; `grep -h 'read:' spec/*.yaml`: 37 `read: none`. No locator names a page, theorem or equation, and each unread source is marked (missing, read: none). src/ docs hold no locator (D6.2). |
| D6.6 | no | Not shown: test `d1_9_spec_modules_exist` proves the spec function names exist in the spec module, but `summary`, `formula` and `signatures` were not compared with the docs in this row. Fix R3-1 test `d6_6_spec_summary_is_compared_with_the_docs` compares each spec summary (words of 6 letters or more) with the docs of the spec functions and checks every spec function is public: D6.6 summary check: 15 specs match, 6 specs differ. The differing words (for example haar: states, matrices, caller, supplied; choi_superop: reshuffling, preservation, unitality, defects; eigen: cyclic) are absent from the docs, so D6.6 stays no. |
| D7.2 | yes | `grep -rn 'ricemath' tools/oracle`: 4 hits, all in prose (README.md line 4, docstrings of formulas.py, gen_fixtures.py, mirror.py line 1); no import. Test `d7_2_oracle_does_not_import_the_crate` reads each `import`/`from` line of tools/oracle/*.py: ok. |
| D7.3 | no | Not shown: `grep -rnE 'EPSILON \* *[0-9]{4,}\|[0-9]e-[0-9]+' tests/*.rs` (sverif.rs excluded) gives 20 literal tolerances; they were not compared with the spec or fixture `k eps scale` in this row. sverif.rs itself uses the fixture k (header of tests/sverif.rs) and widens it only for the Renyi near-one rows with the stated reason (F1). |
| D7.4 | yes | `grep -rnE '#\[ignore\|t\.Skip\|pytest\.skip\|\.skip\(\|unittest\.skip' tests capi go python wasm`: only iterator `.skip(n)` calls, no ignored or skipped test. Test `d7_4_no_ignored_or_skipped_test` reads every .rs, .c, .h, .go, .py, .js, .mjs and .ts file of those folders: ok. |
| D7.5 | yes | `cut -f1-4` of tests/fixtures/values.tsv and values_f32.tsv: `diff` prints nothing; 31 functions in each. The other 23 spec functions have rows in the 10 pairs of tests/data/*.tsv. Test `d7_5_fixtures_cover_every_spec_function` checks equal inputs (columns 1 to 5) in all 11 pairs and a row for each of the 54 spec functions: ok. |
| D7.6 | no | docs/mutants/ holds 3 reports (1-entropy-represent, 2-ppt-channel, capi-1-precheck-error). 1-entropy-represent.md: "The mutation tool was not run on this machine"; one mutant is open (`src/eigen.rs` line 291, `eps * eps * fro2` to `eps * eps / fro2`). Modules bloch, composite, concurrence, distance, haar and state have no mutants report, so the bar is not shown for every function. |

F2 after this row: D1.8, D1.9, D6.1, D6.4, D6.5, D7.2, D7.4 and D7.5 are closed (yes). D6.2, D6.3 and D7.6 are open
findings (no, grade B: documentation and mutation evidence, no wrong value). D6.6 and D7.3 are no because the check is not shown.
The other F2 statements (D2.x, D3.x, D4.x, D5.x) are not in this row.

Gate for this row: `tools/gate.sh` with run-local TMPDIR and XDG_CACHE_HOME passed every stage it reached (formatting,
workspace Clippy, lint standard v1, workspace and no_std tests, doctests, rustdoc, C, WebAssembly, Python, Go, Perl,
MATLAB code checks) and was stopped by the session time limit at `MATLAB: MEX gateway C lint`. `GATE GREEN` is not claimed;
D7.7 is still blocked by the XLL Wine harness of earlier rows.

## Fix R2-3 (QINFO-SVERIF-FIX-R2-3): D5 binding replay, finding F2

Each binding replay below was run in this row with the command of `tools/gate.sh`, on the fixture
result stream of `cargo run -p ricemath-qinfo-wasm --example fixture_results` (1010 R rows, END 1010).
All runs passed. Test `d5_report_holds_replay_counts` checks that each binding has a count here.

| Binding | Rows replayed | Evidence |
|---|---|---|
| C library | 1010 (values.tsv 505, values_f32.tsv 505; 188 error rows) | `cargo test -p ricemath-qinfo-capi --test replay`: 2 passed |
| WebAssembly | 2584 (f64 1292, f32 1292) | `node wasm/tests/replay.mjs`: equal bits, 15 wrapper checks |
| Python | 1010 (f64 505, f32 505) | `pytest python/tests/test_replay.py`: 8 passed |
| Go pure | 2584 (82 per-file function groups, fixtures and tests/data) | `go test -run Replay ./...`: ok |
| Go cgo | 822 value rows (411 per type; equal bits f64 348, f32 369, others within tolerance) | `go test -v ./cgo`: ok |
| Perl | 1010 (R count equals END, 31 functions) | `prove perl/t/10-replay.t`: 7 tests, PASS |
| MATLAB | 1010 (f64 505, f32 505), 0 differences | Octave `run_tests()`: test_replay 2 of 2 passed |
| Excel | 1010 (replayed count equals the R rows) | `node --test excel/tests/replay.test.ts`: 3 passed |
| Excel XLL | 505 (f64), 0 unregistered, 0 differences | `tools/gate.sh` step `XLL: UDF harness under wine`: 54 registrations, 0 failures |

Name coverage (test `d5_binding_names_listed_in_report`): the test reads the top-level `pub fn`
names of `src/` (54) and the test files of each binding folder, and accepts the snake_case,
camelCase or upper-case form of a name. Error variants count as named when `InvalidInput` /
`NoValue` or the upper-case forms (`INVALIDINPUT`, `NOVALUE`) appear. A replay that takes the
function name from the fixture stream (WebAssembly, Excel) covers a function without naming it,
so for those bindings an entry below is a missing named probe, not a missing replay. Each entry
is a missing check, not a failed one: the grade effect keeps F2 at B, and it does not lower the
grade to C or below.

- C library (`capi/tests`): functions not named: bloch_vector_batch, concurrence_pure_batch; error variants not named: none; grade effect: B (F2, missing check).
- WebAssembly (`wasm/tests`): functions not named: apply_kraus, average_gate_fidelity, bloch_vector, bloch_vector_batch, bures_distance, ccnr_norm, choi_from_kraus, choi_from_superoperator, complementary_channel, concurrence_pure, concurrence_pure_batch, density_from_bloch, density_from_gell_mann, density_from_ket, depolarize, entanglement_of_formation, generalized_amplitude_damping_kraus, haar_state, haar_unitary, hermitian_eigen, hermitian_eigenvalues, hilbert_schmidt_distance, i_concurrence, jensen_shannon_divergence, kraus_from_choi, kraus_from_stinespring, kron, log_negativity, mutual_information, partial_trace_multi, partial_transpose, pauli_channel_kraus, pauli_expectation, permute_subsystems, process_fidelity, psd_sqrt, ptm_from_kraus, realign, relative_entropy, renyi_entropy, shannon_entropy, stinespring_from_kraus, superoperator_from_choi, superoperator_from_kraus, trace_distance, trace_preserving_defect, unital_defect; error variants not named: InvalidInput, NoValue; grade effect: B (F2, missing check).
- Python (`python/tests`): functions not named: bloch_vector_batch, choi_from_superoperator, concurrence_pure_batch, gell_mann_vector, superoperator_from_choi, trace_preserving_defect; error variants not named: none; grade effect: B (F2, missing check).
- Go pure (`go`): functions not named: bloch_vector_batch, concurrence_pure_batch; error variants not named: none; grade effect: B (F2, missing check).
- Go cgo (`go/cgo`): functions not named: average_gate_fidelity, bloch_vector_batch, ccnr_norm, choi_from_superoperator, complementary_channel, concurrence_pure, concurrence_pure_batch, conditional_entropy, density_from_gell_mann, gell_mann_vector, generalized_amplitude_damping_kraus, hilbert_schmidt_distance, i_concurrence, jensen_shannon_divergence, kraus_from_stinespring, mutual_information, partial_trace_multi, pauli_channel_kraus, permute_subsystems, process_fidelity, realign, stinespring_from_kraus, trace_preserving_defect, unital_defect; error variants not named: none; grade effect: B (F2, missing check).
- Perl (`perl/t`): functions not named: bloch_vector_batch, concurrence_pure_batch; error variants not named: NoValue; grade effect: B (F2, missing check).
- MATLAB (`matlab/tests`): functions not named: bloch_vector_batch, concurrence_pure_batch; error variants not named: InvalidInput, NoValue; grade effect: B (F2, missing check).
- Excel (`excel/tests`): functions not named: bloch_vector_batch, concurrence_pure, concurrence_pure_batch, entanglement_of_formation, hermitian_eigenvalues, psd_sqrt, shannon_entropy, von_neumann_entropy; error variants not named: InvalidInput, NoValue; grade effect: B (F2, missing check).
- Excel XLL (`excel-xll/tests`): functions not named: bloch_vector_batch, concurrence_pure_batch; error variants not named: InvalidInput, NoValue; grade effect: B (F2, missing check).

Gate: `nice -n 10 tools/gate.sh` exited 0 with last line `GATE GREEN` (base 15c174cc). The XLL Wine harness ran, so D7.7 passed in this run.

## Recheck 2 (QINFO-SVERIF-4-RECHECK-2)

Base commit 966a9e3d. `cargo test --offline --test sverif`: 42 passed, 0 failed, 0 ignored, 0.29 s.
No test of tests/sverif.rs is ignored, so no `#[ignore]` was removed. No library code, generated value or tool was changed.
The conflict markers that an earlier merge left in this file were removed; the text of both sides is kept.

- F1 (closed, yes): unchanged; renyi_near_one_f32 and renyi_near_one_f64 pass.
- F3 (closed, yes): unchanged; plan_lists_implemented_extensions passes.
- Route X (closed, yes): fresh_points_route_x passes (Fix R2 4). D7.7 passed in the gate of Fix R2 4.
- D3 (Cutoff, NoValue, other error variants): tests cutoff_rejects_below_and_zeroes_inside, no_value_is_reachable and hermitian_tolerance_edges pass; D3.2, D3.3, D3.6 to D3.11, D3.13, D3.15 to D3.17 are closed (yes) for the variants these tests reach.
- D4: tests d4_1_eigenvalues to d4_19_20_haar_and_invariance pass; closed (yes) for the properties they name.
- D1.8, D1.9, D6.1, D6.4, D6.5, D7.2, D7.4, D7.5: closed (yes, Fix R2-2).
- F2 (open, B), still no or missing:
  - D6.2 (no citation in function docs), D6.3 (f32 rule not stated per function), D6.6 (spec summary and formula not compared with docs), D7.3 (20 literal tolerances not compared with the fixture k), D7.6 (mutants reports exist for 3 groups only).
  - D5.x: named-probe gaps listed in Fix R2-3. Replays pass; these are missing named probes, not failures.

No check shows the code to be wrong. Open items are missing checks or documentation, not failed values.

SVERIF: B 2026-12-09 966a9e3d

## Fix R3-3 (QINFO-SVERIF-FIX-R3-3): named probes for the names of Fix R2-3, finding F2

Test `d5_named_probes_reduce_entries` (tests/sverif.rs) runs a named probe for each entry that Fix R2-3 lists. A probe
names a function when the binding source spells it (snake, camel or upper case) or, for the bindings that replay the
fixture stream by function name (WebAssembly, Excel), when the stream holds a row for it. It names an error variant when
that stream holds an error row with the variant. The test checks that the lines below match, and that fewer entries
remain than in Fix R2-3. The replays are unchanged and still pass. An entry that remains is a missing
named probe in that binding, not a failed replay; the grade effect keeps F2 at B.

- C library (`capi/tests`): functions not named: bloch_vector_batch, concurrence_pure_batch; error variants not named: none; grade effect: B (F2, missing check).
- WebAssembly (`wasm/tests`): functions not named: bloch_vector_batch, concurrence_pure_batch; error variants not named: none; grade effect: B (F2, missing check).
- Python (`python/tests`): functions not named: bloch_vector_batch, concurrence_pure_batch; error variants not named: none; grade effect: B (F2, missing check).
- Go pure (`go`): functions not named: bloch_vector_batch, concurrence_pure_batch; error variants not named: none; grade effect: B (F2, missing check).
- Go cgo (`go/cgo`): functions not named: bloch_vector_batch, concurrence_pure_batch; error variants not named: none; grade effect: B (F2, missing check).
- Perl (`perl/t`): functions not named: bloch_vector_batch, concurrence_pure_batch; error variants not named: NoValue; grade effect: B (F2, missing check).
- MATLAB (`matlab/tests`): functions not named: bloch_vector_batch, concurrence_pure_batch; error variants not named: InvalidInput, NoValue; grade effect: B (F2, missing check).
- Excel (`excel/tests`): functions not named: bloch_vector_batch, concurrence_pure_batch; error variants not named: none; grade effect: B (F2, missing check).
- Excel XLL (`excel-xll/tests`): functions not named: bloch_vector_batch, concurrence_pure_batch; error variants not named: InvalidInput, NoValue; grade effect: B (F2, missing check).

## Fix R3-2 (QINFO-SVERIF-FIX-R3-2): D7.3 literal tolerances and D7.6 mutants coverage (F2)

Rule used. The fixture k is 32 for every function that the literal tolerances test (hermitian_eigen, hermitian_eigenvalues, hilbert_schmidt_distance and jensen_shannon_divergence use the 32 floor; `awk` over column 9 of tests/fixtures/values.tsv), so `k * eps` is 32 * 2^-52 = 7.1e-15 at scale 1. A literal is "within" when it is not wider than 7.1e-15 (1e-15 is 4.5 eps), and "wider" when it is larger. A scale above 1 widens the fixture bound; none of these tests was rescaled in this row. Command: `grep -nE '[0-9]e-[0-9]+|[0-9]e[0-9]+' tests/*.rs` (sverif.rs excluded) gives 22 hits; 5 hits are not tolerances (see the end of the table), so 17 compared literals follow (the earlier count of 20 came from the other pattern, which also matched non-tolerance lines). No test was changed.

| Line | Literal | Versus k = 32 | Reason |
|---|---|---|---|
| tests/eigen.rs:139 | 1e-15 | within | 4.5 eps, a tighter bound than the fixture |
| tests/eigen.rs:172 | 1e-9 | wider | trace of a d(d-1)/2 sum for large d; about 4.5e6 eps; no spec reason is written in the test, open |
| tests/hs_jensen_shannon.rs:91 | 1e-14 | wider | 45 eps, for inputs scaled by 1e-300 and 1e300; the quotient `h / magnitude` has no fixture row, open |
| tests/mutants_1_entropy_represent.rs:85, 87 | 1e-12 | wider | 4503 eps, a mutant test of a value that must be zero; the absolute bound is wider than k |
| tests/mutants_1_entropy_represent.rs:97, 100 | 1e-300 | within | exact-zero check (tighter than eps) |
| tests/mutants_1_entropy_represent.rs:119 | 1e-14 | wider | 45 eps, one logarithm of 3 compared with a closed form |
| tests/mutants_1_entropy_represent.rs:157 to 161 (5 literals) | 1e-15 | within | 4.5 eps, exact eigenvalues and vectors of a 2 by 2 case |
| tests/mutants_2_ppt_channel.rs:122 | 1e-12 | wider | the test comment gives the reason: the eigen solver rounds the Gram eigenvalues |
| tests/mutants_3_concurrence_entropy.rs:37 | 1e-14 | wider | 45 eps, no reason in the test, open |
| tests/mutants_5_concurrence_channel.rs:31 | 1e-15 | within | 4.5 eps, one-sided bound |
| tests/mutants_5_concurrence_channel.rs:34 | 1e-7 | wider | by design: the test comment says the gap is about 1.7e-7 (cutoff test), not an accuracy bound |

Not tolerances: tests/eigen.rs:107 (`1e-300` is a floor on a divisor), tests/hs_jensen_shannon.rs:88 (input magnitudes), tests/replay_guard.rs:29 and :37 (perturbations that the guard must catch).

D7.3 result: no (open, B). 8 wider literals and 9 within literals are listed; the wider rows 1e-9 (eigen.rs:172), 1e-14 (hs_jensen_shannon.rs:91, mutants_3:37) have no reason in the test. These are open findings, not wrong values.

Mutants coverage (D7.6). `grep -ohE 'src/[a-z_]+\.rs' docs/mutants/*.md | sort -u` lists the modules named in the 9 reports: bloch, channel, complex, concurrence, eigen, entropy, error, haar, lib, matrix, ppt, represent. Modules in src/ with no mutants report: composite, distance, state, float, types. Earlier text of this report said bloch, concurrence and haar had none; those three are named in reports 3, 5, 7 and 4, so that line is out of date. Reports 3 to 8 were not read for a tool run here; 1-entropy-represent.md still says the tool was not run on this machine.

D7.6 result: no (open, B): composite, distance, state, float and types have no report.

## Recheck 3 (QINFO-SVERIF-4-RECHECK-3)

Command: `cargo test --offline --test sverif`: 45 passed, 0 failed, 0 ignored. No test carries an ignore attribute, so no ignored test is left to turn on. Fix rows R3-1 and R3-2 added checks that report the gaps; they did not close them. Row R3-3 (named binding probes) is not merged in this base, so D5.x is unchanged.

- F1, F3, Route X, D3, D4, D1.8, D1.9, D6.1, D6.4, D6.5, D7.2, D7.4, D7.5: closed (yes), unchanged; the tests pass.
- F2 (open, B):
  - D6.2: 63 of 63 public functions have no citation with a read locator (test d6_2_functions_without_a_read_citation_are_reported).
  - D6.3: 59 of 63 have no f32 statement (test d6_3_functions_without_an_f32_statement_are_reported).
  - D6.6: 7 of 21 spec summaries differ from the docs (test d6_6_spec_summary_is_compared_with_the_docs).
  - D7.3: wider literal tolerances with no reason: tests/eigen.rs:172, tests/hs_jensen_shannon.rs:91, tests/mutants_3_concurrence_entropy.rs:37.
  - D7.6: no mutants report for composite, distance, state, float, types.
  - D5.x: named-probe gaps of Fix R2-3 remain.
- SKIPPED statements: none for a missing tool; no new value was drawn, so mpmath was not needed.

No check shows the code to be wrong. Open items are missing documentation, reasons and reports.

SVERIF: B 2026-12-09 28203723

## Fix R4-1 (QINFO-SVERIF-FIX-OPEN-FINDINGS): D6.3 closed, D6.2 and D6.6 stay open

- D6.3 (repaired): every public function doc now has an f32 sentence. Test `d6_3_functions_without_an_f32_statement_are_reported` records: 0 of 66 public functions have no f32 statement.
- D6.2 (open): 27 of 66 public functions have no citation with a locator. The docs say "locator missing, not read": a locator may be written only after the source page was read, and this run is offline, so none is written.
- D6.6 (open): the words of 6 spec summaries that no doc holds are listed by `d6_6_spec_summary_is_compared_with_the_docs`; closing them needs a reviewed doc text per spec.

## Open-findings continuation

D6.6 summary check: 21 specs match, 0 specs differ. The six differing summaries
now have matching mathematical descriptions in their function documentation.
The regression asserts zero differences instead of only reporting the count.
D7.3: the three retained bounds now state the rounding operations and use
32 eps with an explicit scale and, for the large eigenvalue trace, dimension.
The prior fixed 1e-9 and 1e-14 bounds have been replaced.

Validation of this continuation: the five focused Rust test targets (`sverif`,
`eigen`, `hs_jensen_shannon`, `mutants_3_concurrence_entropy`, `doc_examples`)
pass 84 tests in total. The new summary and tolerance-reason assertions failed
before the corresponding repairs (six differing specs and a missing trace-bound
reason). The no-default-features run of the four numerical/verification targets
passes 66 tests, and the doctest run passes all 69 tests.

An unpacked offline package copy, with the two normally excluded audit tests
explicitly enabled in its temporary manifest, also passes all 84 focused tests.
Its audit documentation, tools and binding folders are absent, and Python, Node
and Git are unavailable. This checks the runtime absence handling directly.
The package's retained release-checklist and validation-report files are kept.

Clippy for the five changed test targets, rustfmt, bibliography regeneration and
check, C/Python/MATLAB/number-form generator checks, function documentation,
specification, exact-number, lint-baseline and fixture-manifest checks pass.
Authored f32/method guidance precedes generated References blocks, so bibliography
regeneration preserves it. No new lint exception or weakened check was added.
The full gate is reserved for the factory in this session; GATE GREEN for this
head remains unverified. The outstanding source-reading, mutation and binding
requirements are recorded individually in followups.md.

## Recheck 5: evidence after the last fixes

Date: 2027-01-01. Review base: `3754e8a83ac5528cff985e8b50d198315e67e949`.
The task requests an independent grade; repair descriptions were checked against
actual test bodies, fresh oracle output and the commands below.

Commands run from the repository root (Cargo commands use `nice -n 10`):

| Command | Observed result |
|---|---|
| `cargo test --offline --locked -j 2 --test sverif -- --nocapture` | 48 passed, 0 failed, 0 ignored; 0.54 s test execution |
| `cargo test --offline --locked -j 2 --test eigen --test state --test composite --test bloch --test channel --test represent --test haar --test hs_jensen_shannon --test mutants_3_concurrence_entropy --test doc_examples` | 85 passed across ten targets; each target under 1 s test execution |
| `cargo test --offline --locked -j 2 --doc` | 69 passed, 0 failed, 0 ignored |
| `RUSTDOCFLAGS='-D missing_docs' cargo doc --offline --locked -j 2 --no-deps` | exit 0 |
| `python3 -I -c 'import mpmath,numpy,scipy; print(mpmath.__version__,numpy.__version__,scipy.__version__)'` | 1.3.0, 2.3.5, 1.16.3; isolated import succeeds, fallback unnecessary |
| `python3 -I tools/sverif/fresh_points.py --out /tmp/qinfo-sverif-recheck-points.tsv` | 105 rows; non-comment lines equal the retained fresh_points.tsv exactly; 93 route X rows |
| `python3 -I tools/check_fixtures.py` | 5 files match tests/fixtures/MANIFEST |
| `python3 -I tools/check_specs.py` | 21 specs, 54 functions, 54 implemented, all consistent |
| `python3 -I tools/bibliography.py --check` | bibliography: ok |
| `python3 -I tools/lint/check_fn_docs.py` | function documentation sections: ok |
| `python3 -I tools/parts.py --check` | parts: ok, 6 joined files |
| `python3 -I tools/lint/check_lints.py` | lint standard v1: ok, 3 baseline exceptions |

Oracle regeneration used the permitted packages only for values and did not call
Rust or a binding. Installed versions differ from the provenance inventory; their
versions are recorded above, not represented as the pinned versions. No upstream
toqito source or external page was read. Its independent comparison remains a
source-availability limit in F2-fresh; toqito being MIT does not authorize inventing
its output. None of these limits requires a denied source: permitted independent
sources could supply evidence in a later authorized run. Denied/nonfree sources
remain excluded even if they could otherwise close a citation.

The fresh-data inventory contains 25 function names. In particular, it has no
fresh density_from_ket, partial_transpose, Bloch/Pauli, kraus_from_choi or later-spec
extra-function rows. Module fixture/property tests were run as additional evidence;
they do not turn those missing fresh points into completed D2 statements.

Source inspection confirms that `d6_2` accepts a References/source word plus the
word locator, including honest unread/missing text. Its 27 missing markers are a
lower bound on the source-reading work, not 39 authenticated citations. `d6_6`
checks long summary words only. `d5_named_probes_reduce_entries` searches source
text/fixture names; `d5_report_holds_replay_counts` reads historical counts. None
of these tests executes a native binding replay or proves formula equivalence.
MATLAB's native error test already asserts invalid_input and no_value, so its
uppercase-name gap is a search limitation; this native test was inspected, not run.
Perl NoValue and XLL error assertions remain unproved.

The mutation inventory was recomputed from the 13 reports' `src/*.rs` references.
The missing modules are batch, composite, distance, float, number, state and types.
This expands the historical five-module list. No mutation run, synthetic kill
report, or per-function mutation-coverage claim was made in this recheck.

Additional tool availability: cargo-llvm-cov is present; cargo-public-api is
absent from PATH. Coverage was not run because this session reserves coverage and
the full gate for merge tests. This supersedes the historical tool-availability
notes without inventing a coverage result. `git diff --exit-code
3754e8a83ac5528cff985e8b50d198315e67e949 -- Cargo.toml .cargo/config.toml
tools/gate.sh tools/lint` exits 0: the gate and lint settings are unchanged.
A report consistency check parsed all eight current finding rows, compared their
lowest grade with the final SVERIF line, and matched their ids with followups.md:
all agree on B. `git diff --check` passes.

F1/F3 and the closed F2 components have rerun evidence in the tables above.
All eight open F2 subfindings have grade B. The report therefore remains B.
D7.7 and acceptance criterion 3 await the factory's full gate; historical successes
are retained only as history. The session explicitly forbids running that command.

SVERIF: B 2027-01-01 3754e8a83ac5528cff985e8b50d198315e67e949
