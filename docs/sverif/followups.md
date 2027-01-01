KEY_TAIL: SVERIF-FIX-R4-1-DOC-CITATIONS-F32-SPEC
TITLE: Qinfo SVERIF fix R4 1: add citations, the f32 rule and spec words to function docs (F2)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md, statements D6.2, D6.3, D6.6. Ignored tests it turns on: none; the tests d6_2_functions_without_a_read_citation_are_reported, d6_3_functions_without_an_f32_statement_are_reported and d6_6_spec_summary_is_compared_with_the_docs report the gaps and must report none. Add to the doc of each public function a citation with a locator that was read, one f32 sentence, and the spec summary words. Files it may change: src/*.rs doc comments only, tests/sverif.rs, docs/sverif/report.md. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the doc of each public function, when d6_2 runs, then no function is reported without a located citation.
2. Given the doc of each public function, when d6_3 runs, then no function is reported without an f32 statement.
3. Given each spec summary, when d6_6 runs, then no spec differs from its docs.

KEY_TAIL: SVERIF-FIX-R4-2-TOLERANCE-MUTANTS
TITLE: Qinfo SVERIF fix R4 2: give reasons for wide tolerances and add mutants reports (F2)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md, statements D7.3, D7.6. Ignored tests it turns on: none. Write a reason comment for tests/eigen.rs:172, tests/hs_jensen_shannon.rs:91 and tests/mutants_3_concurrence_entropy.rs:37, or tighten them to k eps; add a mutants report for composite, distance, state, float and types. Files it may change: tests/eigen.rs, tests/hs_jensen_shannon.rs, tests/mutants_3_concurrence_entropy.rs, docs/mutants/, tests/sverif.rs, docs/sverif/report.md. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each literal tolerance wider than k eps, when it is read, then a reason is written next to it or it is within k eps.
2. Given docs/mutants/, when each module of src/ is listed, then each one has a report.

KEY_TAIL: SVERIF-FIX-R4-3-BINDING-NAMED-PROBES
TITLE: Qinfo SVERIF fix R4 3: name the missing functions and error variants in bindings (F2)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md, statements D5.1 to D5.13. Ignored tests it turns on: none. Add named probes for the functions and the InvalidInput and NoValue variants that the lists of Fix R2-3 show as not named. Files it may change: tests/sverif.rs, python/tests/, docs/sverif/report.md. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the lists of Fix R2-3, when test d5_binding_names_listed_in_report runs, then no entry remains.
2. Given each binding, when its replay runs, then it still passes.

STATUS OF THE FINDINGS (QINFO-SVERIF-FIX-OPEN-FINDINGS)

The report preserves historical checks. The dispositions below supersede its old
SKIPPED/no entries; they do not assign a grade. Commands use offline, locked cargo
with two jobs. No numerical implementation or generated reference value changed.

- F1 / D2.8, D3.4: repaired previously; `renyi_near_one_f32`,
  `renyi_near_one_f64`, `renyi_f32_order_rounds_to_one` check the documented
  conditioning limit and exact-one branch.
- F3 / D1.10, D1.11: repaired previously; `plan_lists_implemented_extensions`
  checks the implemented extensions against the plan inventory.
- F2 / D1.8, D1.9: repaired previously; `d1_8_core_items_exist` and
  `d1_9_spec_modules_exist` compare the core items and all 21 spec modules.
- F2 / D2: repaired previously for the generated fresh-point coverage;
  `fresh_points_f32`, `fresh_points_f64`, `fresh_points_route_x` and the
  eigen/Haar property tests provide independent values and residual checks.
  Upstream toqito comparison remains open: no authorized upstream source is
  present. The task forbids fetching a page; no upstream comparison is claimed.
- F2 / D3: repaired previously for the tested branches; `cutoff_rejects_below_and_zeroes_inside`,
  `no_value_is_reachable`, `hermitian_tolerance_edges`,
  `non_finite_inputs_name_the_argument`, `first_bad_argument_is_named`, and
  the dimension, probability, work-slice and support probes in `tests/sverif.rs`
  cover the retained error findings. A forced Jacobi 64-sweep exhaustion remains
  unproved: no finite public input forcing it is supplied by the check. The
  zero-normal Haar call proves the public NoValue variant without that input.
- F2 / D4: repaired previously for the stated properties; the tests
  `d4_1_eigenvalues` through `d4_19_20_haar_and_invariance` carry the checks.
- SVERIF-FIX-R4-1 / D6.3: repaired; the per-function f32 audit now asserts
  zero missing statements, in addition to checking the report count.
- SVERIF-FIX-R4-1 / D6.2: open, source reading required. The old audit reports
  27 functions without a source/locator marker, but accepts the honest text
  "locator missing, not read" on other functions. It does not prove that any
  source was read. Actual located citations require reading the cited sources
  and recording provenance first; fetching pages is forbidden for this task.
  No locator or claim of source reading has been invented.
- SVERIF-FIX-R4-1 / D6.6: repaired for summary wording; test
  `d6_6_spec_summary_is_compared_with_the_docs` now asserts 21 matching specs
  and zero differences. Six method descriptions were added to function docs.
  This lexical check does not prove equivalence of formulas or signatures;
  `tools/check_specs.py` and numerical tests remain the separate checks.
- SVERIF-FIX-R4-2 / D7.3: repaired for the three retained unexplained bounds.
  `tests/eigen.rs::checks_and_the_largest_dimension` uses 32 eps times trace
  scale times dimension for accumulated eigenvalues;
  `tests/hs_jensen_shannon.rs::boundaries` uses 32 eps after scaling to unit
  magnitude; `tests/mutants_3_concurrence_entropy.rs::mutual_information_rejects_short_work`
  uses 32 eps times the sum of the three entropy magnitudes (4 bits).
  `d7_3_retained_tolerances_have_reasons` failed before these repairs.
- SVERIF-FIX-R4-2 / D7.6: open. Mutation reports for composite, distance,
  state, float and types require a cargo-mutants run. This task explicitly
  forbids running mutation tests; no synthetic report or coverage claim is made.
- SVERIF-FIX-R4-3 / D5: open for the Rust-only `bloch_vector_batch` and
  `concurrence_pure_batch` names in every listed binding. `src/batch.rs` defines
  these calls, but the bindings expose the scalar API; there is no binding call
  to probe. Closing this requires implementing and specifying batch bindings,
  not inserting names in replay tests. Scalar replays remain the evidence
  recorded in Fix R2-3; this continuation changes no binding implementation.
  MATLAB error-variant names are a false name-search gap: existing
  `matlab/tests/test_errors.m` tests both `invalid_input` and `no_value` with
  native calls, status and detail assertions. The search only recognizes
  InvalidInput/NoValue or uppercase spellings. Perl NoValue and XLL variant
  probes remain open: add native error-specific assertions and run their
  binding harnesses; source-name searches alone cannot close them.
- D6.1, D6.4, D6.5, D7.1, D7.2, D7.4, D7.5: repaired previously; function
  docs/spec/lint/fixture checks and the corresponding `tests/sverif.rs` audits
  retain their existing evidence. No ignored verification test was present.
- D7.7: open for this head until the factory runs the full gate. Earlier Wine
  filesystem failures are historical; Fix R2-4 records a successful full gate.
  This session explicitly forbids a whole-gate run, so no new GATE GREEN claim
  is made. Focused Rust tests, Clippy and generator checks are run instead.
- Packaged-crate regression: repaired. Verification and documentation audits
  read repository files at run time and return with a printed reason when their
  input folder is absent. Neither test file embeds repository files with
  include_str!. Numerical tests continue to run. The package manifest already
  excludes these repository audits; their source can now compile without the
  excluded documentation as well.
