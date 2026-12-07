KEY_TAIL: SVERIF-FIX-R2-1-ERROR-PROBES-D3
TITLE: Qinfo SVERIF fix R2 1: probe the error variants that are still unchecked (F2)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md, statements D3.2, D3.3, D3.6 to D3.11, D3.13, D3.15 to D3.17. Add tests for Cutoff, NoValue and the other error variants, and the D4 properties not yet written. Ignored tests it turns on: none. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `cargo test --offline --test sverif` passes and `tools/gate.sh` exits 0 with last line GATE GREEN.
CRITERIA:
1. Given a call that must return Cutoff, when it is made, then the error variant is Cutoff (tests/sverif.rs).
2. Given a call that must return NoValue, when it is made, then the error variant is NoValue.
3. Given the D4 properties not listed as yes in the report, when each test runs, then it passes in under 5 seconds.

KEY_TAIL: SVERIF-FIX-R2-2-MODULE-LISTS-D1-D6
TITLE: Qinfo SVERIF fix R2 2: compare item lists, spec modules and docs (F2)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md, statements D1.8, D1.9, D6.1 to D6.6, D7.2 to D7.6. Compare the item lists of src/{float,complex,error,types}.rs and the spec `module` fields with dod.md, and record each statement as yes or no with a command and its output. Ignored tests it turns on: none. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `cargo test --offline --test sverif` passes and `tools/gate.sh` exits 0 with last line GATE GREEN.
CRITERIA:
1. Given src/{float,complex,error,types}.rs, when the item lists are compared with D1.8, then the report marks D1.8 yes or no with the output.
2. Given the spec files, when each `module` field is compared with D1.9, then the report marks D1.9 yes or no.
3. Given D6.1 to D6.6 and D7.2 to D7.6, when each is checked with a command, then the report holds its result and evidence.

KEY_TAIL: SVERIF-FIX-R2-3-BINDING-REPLAY-D5
TITLE: Qinfo SVERIF fix R2 3: check the binding replay tests D5 (F2)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md, statements D5.1 to D5.13. Python tests name none of 23 functions and the error variants InvalidInput and NoValue; go tests do not name the variants. Run the replay tests of each binding and record the result. Ignored tests it turns on: none. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `cargo test --offline --test sverif` passes and `tools/gate.sh` exits 0 with last line GATE GREEN.
CRITERIA:
1. Given each binding, when its replay tests run, then the report holds the count of rows replayed.
2. Given each function or error variant that a binding test does not name, when the report is read, then it is listed with the grade effect.

KEY_TAIL: SVERIF-FIX-R2-4-ROUTE-X-AND-WINE
TITLE: Qinfo SVERIF fix R2 4: route X oracle and the XLL Wine harness (F2)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md, route X (scipy) and D7.7. Run the oracle with scipy on a box where it is present, and rerun the gate on a box with a writable Wine runtime. Ignored tests it turns on: none. Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given scipy is importable, when the route X rows are drawn, then tests/sverif/generated/fresh_points.tsv holds them and `cargo test --offline --test sverif` passes.
2. Given a writable Wine runtime, when `tools/gate.sh` runs, then it exits 0 and its last line is GATE GREEN.
