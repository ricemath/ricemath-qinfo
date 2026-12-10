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
