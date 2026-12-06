KEY_TAIL: SVERIF-FIX-1-CHECK-REMAINING-DOD
TITLE: Qinfo SVERIF fix 1: write the checks that SVERIF-2 skipped (F2)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md. Add fresh points to tools/sverif/fresh_points.py and tests to tests/sverif.rs for the SKIPPED statements of D2 (hermitian_eigen, psd_sqrt, kron, partial_trace, channels, representations, haar), D3 (NaN and inf per argument, argument order, cutoff, NoValue) and D4 (properties). No ignored test exists now. Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md. Limits: tests only. Pass when: `cargo test --offline --test sverif` passes and `tools/gate.sh` exits 0 with last line GATE GREEN.
CRITERIA:
1. Given tests/sverif/generated/fresh_points.tsv, when it is read, then it holds rows for hermitian_eigen, psd_sqrt, kron, partial_trace, qubit_channel_kraus, apply_kraus, the four representation functions, haar_state and haar_unitary.
2. Given each public function, when a float input is NaN, inf or -inf, then InvalidInput names that argument (tests/sverif.rs).
3. Given two bad arguments, when a function is called, then the error names the first argument in order.
4. Given the binding replay tests of capi/, go/ and python/, when read, then each function or error variant they miss is named in docs/sverif/report.md.

KEY_TAIL: SVERIF-FIX-2-RENYI-DOCS-PLAN
TITLE: Qinfo SVERIF fix 2: document Renyi near alpha 1 and the plan-versus-code items (F1, F3)
SIZE: m
DEPENDS_ON: none
TEXT: Findings F1 and F3 of docs/sverif/report.md. State in the doc of renyi_entropy (src/entropy.rs) the loss of accuracy of about 1/|1 - alpha| near alpha = 1 and the f32 rule; align PLAN.md adjustment 2 and the "Later" list with the Stinespring, multipartite and Pauli-channel code that exists. Files it may change: src/entropy.rs (doc comments only), spec/entropy.yaml, PLAN.md, tests/sverif.rs. Pass when: `tools/gate.sh` exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the doc of renyi_entropy, when read, then it states the amplification near alpha = 1 and the valid range of alpha.
2. Given PLAN.md, when read, then Stinespring, multipartite traces and Pauli channels are listed as present, not as later.
3. Given tests/sverif.rs, when `cargo test --offline --test sverif` runs, then the near-alpha-1 rows pass with the stated factor.
