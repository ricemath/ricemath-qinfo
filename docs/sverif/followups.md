KEY_TAIL: SVERIF-FIX-R3-1-DOC-CITATIONS-F32
TITLE: Qinfo SVERIF fix R3 1: cite sources and the f32 rule in function docs (F2)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md, statements D6.2, D6.3, D6.6. Ignored tests it turns on: none. Add a test in tests/sverif.rs that reads the doc block of each public function and checks a citation with a locator that was read, the f32 rule and the spec summary. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the doc block of each public function, when the new test reads it, then the test reports the functions with no f32 statement.
2. Given each spec summary, when it is compared with the doc, then the report marks D6.6 yes or no with the output.
3. Given the report, when it is read, then D6.2 and D6.3 hold a result with evidence.

KEY_TAIL: SVERIF-FIX-R3-2-TOLERANCE-MUTANTS
TITLE: Qinfo SVERIF fix R3 2: compare literal tolerances and list mutants coverage (F2)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md, statements D7.3, D7.6. Ignored tests it turns on: none. Compare the 20 literal tolerances of tests/*.rs with the fixture k eps scale, and record which modules have no mutants report. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each literal tolerance in tests/*.rs, when it is compared with the fixture k, then the report lists it as within or wider, with the reason.
2. Given docs/mutants/, when each module is listed, then the report names the modules with no report.

KEY_TAIL: SVERIF-FIX-R3-3-BINDING-NAMED-PROBES
TITLE: Qinfo SVERIF fix R3 3: name the missing functions and error variants in bindings (F2)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md, statements D5.1 to D5.13. Ignored tests it turns on: none. Add named probes for the functions and the InvalidInput and NoValue variants that the lists of Fix R2-3 show as not named. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the lists of Fix R2-3, when test d5_binding_names_listed_in_report runs, then fewer entries remain.
2. Given each binding, when its replay runs, then it still passes.
