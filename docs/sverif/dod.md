SVERIF definitions of done, written from the inputs only, 2026-12-06, base 1516dec

## Input limits

Read: PLAN.md ("Scope of release 0.1", design points C1 to C11, "Later, not in 0.1"), AGENTS.md, PROVENANCE.md,
the names in spec/*.yaml (21 files), the `pub use` and `pub mod` lines of src/lib.rs, the macro names of
capi/include/ricemath_qinfo.h, and counts of public names in wasm/, go/, go/cgo/ and python/.
Not read: function bodies, tests/, capi/tests/, go/*_test.go, python tests, tools/oracle/. No test was run.
SKIPPED: upstream toqito at a pinned version. PROVENANCE.md does not list it, it is not on the machine, and no
download was tried. The upstream function list is taken from the spec `functions` fields and PLAN.md only (D1.8).
No reference value is typed here. "Fresh point" means a point that SVERIF-2 draws with tools/oracle and that is
not in tests/fixtures/. On the base, src/ has 11 public modules (bloch, channel, composite, concurrence, distance,
eigen, entropy, haar, ppt, represent, state), but spec/ has 21 files. The 10 specs without a module on the base
are: bipartite_entropy, choi_superop, gate_fidelity, gell_mann, hs_jensen_shannon, multipartite, pauli_channels,
pure_concurrence, realignment, stinespring. D1.9 handles them.

## Statements

| Id | Statement | Input | Check by SVERIF-2 |
|---|---|---|---|
| D1.1 | Every function of the PLAN.md scope list for eigen, state, composite and ppt exists with the spec signature: hermitian_eigenvalues, hermitian_eigen, psd_sqrt, density_from_ket, purity, kron, partial_trace, partial_transpose, negativity, log_negativity. | PLAN.md scope; spec/eigen, state, composite, ppt | `grep -n 'pub fn' src/<module>.rs`, compare with spec `signatures` |
| D1.2 | shannon_entropy, von_neumann_entropy, renyi_entropy, relative_entropy, fidelity, trace_distance, bures_distance exist. | PLAN.md scope; spec/entropy, distance | same grep |
| D1.3 | concurrence and entanglement_of_formation (two qubits) exist. | PLAN.md scope; spec/concurrence | same grep |
| D1.4 | bloch_vector, density_from_bloch, pauli_expectation exist (Pauli string up to 6 qubits). | PLAN.md scope; spec/bloch | same grep |
| D1.5 | qubit_channel_kraus (six channels), apply_kraus, depolarize exist. | PLAN.md scope; spec/channel | same grep |
| D1.6 | choi_from_kraus, superoperator_from_kraus, ptm_from_kraus, kraus_from_choi exist. | PLAN.md scope; spec/represent | same grep |
| D1.7 | haar_state and haar_unitary exist and take caller-supplied standard normal samples. | PLAN.md adjustment 4; spec/haar | same grep, read signature |
| D1.8 | The types and constants of the design points exist: Float (sealed, f32 and f64 only), Complex<T> (new, real, zero, one, conj, norm_sqr, abs, scale, is_finite, + - * and unary -), Error (non_exhaustive; InvalidInput{name,reason}, NoValue{reason}; Display; core::error::Error), MAX_DIM = 64, Subsystem, Pauli, QubitChannel. The upstream toqito list was not available: scope is judged from PLAN.md and spec only. | PLAN.md C1-C3, C5 | `grep -n 'pub ' src/{float,complex,error,types}.rs` |
| D1.9 | Each spec with `status: implemented` has its module on the base, or its row is open and named. The 10 specs listed under input limits have no src/ module on the base: each is reported as a finding or as an open row. | spec `module` and `status`; src/lib.rs `pub mod` | `ls src`; compare with spec `module` fields |
| D1.10 | Stinespring (stinespring_from_kraus, kraus_from_stinespring, complementary_channel) is in spec/ as implemented, but PLAN.md adjustment 2 says it is not in 0.1. SVERIF-2 reports the conflict as a doc finding if it persists. | PLAN.md adjustment 2; spec/stinespring | read both; `grep -rn stinespring src` |
| D1.11 | Items in PLAN.md "Later" (multipartite partial traces, general Pauli channels, generalized amplitude damping, diamond norm, unitary decompositions) that exist in src/ are plan-versus-code findings, not defects. | PLAN.md "Later, not in 0.1"; spec/multipartite, pauli_channels | grep names in src/ |
| D1.12 | Every function named in the spec `functions` fields on the base is reachable from the crate root or a `pub mod` path. | src/lib.rs l.64-92 | compile a probe `use` for each name |
| D1.13 | No `todo!`, `unimplemented!` or stub error remains in src/, and no spec has `status: planned`. | spec/*.yaml | `grep -rn 'todo!\|unimplemented!' src; grep -L 'status: implemented' spec/*.yaml` |
| D1.14 | Each function that the spec names for f32 and f64 compiles and runs for both types. | spec `signatures`; PLAN.md C1 | compile probe with f32 and f64 |
| D2.1 | hermitian_eigenvalues agree with the oracle at 8 fresh points (d = 1 to 8, degenerate and not) within the spec tolerance k eps scale. | spec/eigen; PLAN.md C9 | route O compare |
| D2.2 | hermitian_eigen: A v_i = lambda_i v_i, V is unitary, eigenvalues ascend, at 5 fresh matrices per type. | spec/eigen formula | residual and order check |
| D2.3 | psd_sqrt: S*S equals A, S is Hermitian PSD; agrees with scipy.linalg.sqrtm (route X) at fresh points. | spec/eigen; PROVENANCE.md scipy | route X compare |
| D2.4 | density_from_ket equals the outer product |psi><psi|; purity equals Tr rho^2. | spec/state formula | route O at fresh points |
| D2.5 | kron and partial_trace agree with the oracle for fresh (da, db), including da = 1 and db = 1. | spec/composite | route O |
| D2.6 | partial_transpose, negativity, log_negativity agree with the oracle at fresh states (Bell, Werner at fresh p, random rank 2). | spec/ppt; Peres 1996; Vidal-Werner 2002 | route O and X |
| D2.7 | shannon_entropy and von_neumann_entropy (in bits) agree with the oracle at fresh points. | spec/entropy | route O |
| D2.8 | renyi_entropy agrees with the oracle for fresh alpha (0.3, 0.5, 2, 7) and fresh states. | spec/entropy | route O |
| D2.9 | relative_entropy agrees with the oracle and with scipy logm (route X) at fresh pairs. | spec/entropy; PLAN.md adjustment 6 | route O and X |
| D2.10 | fidelity, trace_distance, bures_distance agree with the oracle at fresh pairs in the convention of the spec formula. | spec/distance; Uhlmann 1976 | route O and X |
| D2.11 | concurrence and entanglement_of_formation agree with the oracle at fresh two-qubit states (pure, Werner, rank 2). | spec/concurrence; Wootters 1998 | route O |
| D2.12 | bloch_vector, density_from_bloch, pauli_expectation agree with the oracle at fresh points for 1 to 6 qubits. | spec/bloch | route O |
| D2.13 | The six qubit channels' Kraus operators and apply_kraus agree with the oracle at fresh p; depolarize agrees for fresh d up to MAX_DIM. | spec/channel | route O |
| D2.14 | The four representation functions agree with the oracle at fresh channels within the spec tolerance. | spec/represent; Watrous | route O |
| D2.15 | haar_state and haar_unitary agree with the oracle given the same normals at fresh inputs. | spec/haar; Mezzadri 2007 | route O |
| D2.16 | The tolerance in each comparison is the one in the spec and PLAN.md C9 (k eps scale, eps = 2^-52 or 2^-23), never wider. | spec tolerance fields; PLAN.md C9 | print the limit used and compare |
| D2.17 | For the functions of the 10 specs that have code on a later base, the same comparison is made (not a finding if the module is absent on this base). | spec/*.yaml | repeat D2 per spec |
| D3.1 | Each spec `range_note` end is tested: d = 1 and the upper bound pass; d = 0 and bound + 1 give InvalidInput with the name d (or da, db). | spec `range_note` | call with edge values; check name |
| D3.2 | Each float input of each function gives InvalidInput with the argument name for NaN, +inf, -inf. | spec range_note; PLAN.md C3 | table-driven probe per function |
| D3.3 | Argument checks run in argument order: with two bad arguments the error names the first. | PLAN.md C3 | probe with two bad arguments |
| D3.4 | renyi_entropy: alpha = 0, negative, NaN, inf give InvalidInput alpha; alpha = 1 branch equals von_neumann_entropy; alpha = 1 +- 1e-6 is continuous. | spec/entropy range_note | probe alpha grid |
| D3.5 | shannon_entropy: empty p, a negative entry or a NaN entry give InvalidInput p; an entry 0 adds 0. | spec/entropy range_note | probe |
| D3.6 | A computed eigenvalue below -c gives InvalidInput; one in [-c, c] counts as 0, for psd_sqrt, entropies, fidelity, concurrence. | PLAN.md C7 | probe with -c/2 and -2c |
| D3.7 | A non-Hermitian input beyond 64 eps m gives InvalidInput; one within the bound passes and the lower triangle is used. | PLAN.md C6 | probe at 32 eps m and 128 eps m |
| D3.8 | NoValue is reachable: a trace norm of 0 in the ppt negativities, and a failed Jacobi sweep limit (64) or a zero vector in haar_state. If a variant cannot be reached, it is a finding. | spec/ppt, eigen, haar range_note | probe each |
| D3.9 | Every variant of Error (InvalidInput, NoValue) is reachable from a public call. | PLAN.md C3 | probes of D3.2 and D3.8 |
| D3.10 | Subnormal and largest finite entries: scaling by a power of two (C8) keeps eigen results finite (f64 at 1e-310 and 1e300; f32 at 1e-40 and 1e38), or the call errors. No Ok with NaN output. | PLAN.md C8 | probe and scan the output |
| D3.11 | An f32 input whose f64 result is finite but overflows in f32 (entries near 1e19 squared) either gives a result within tolerance or a stated error. | PLAN.md C1, C9 | compare f32 with f64 route O |
| D3.12 | A too-short out or work slice gives InvalidInput with the slice name; a longer slice leaves the tail untouched. | spec range_note (out, work) | probe with len-1 and len+3 |
| D3.13 | kraus of length 0 or not a multiple of d*d, ket of length d-1, rho of d*d-1 give InvalidInput with the slice name. | spec/channel, represent, state | probe |
| D3.14 | p = 0 and p = 1 pass for channels and depolarize; p = -0.0 passes; p just above 1 gives InvalidInput p. | spec/channel range_note | probe |
| D3.15 | pauli_expectation accepts 1 to 6 paulis and rejects 0 and 7 (InvalidInput paulis); ptm_from_kraus accepts n_qubits 1 to 3 only. | spec/bloch, represent | probe |
| D3.16 | Each branch switch named in specs or PLAN.md (Jacobi stop rule, alpha = 1 in Renyi, rank-deficient rho in fidelity and concurrence) has a probe on both sides. | spec formula fields; PLAN.md C8 | read each spec; probe |
| D3.17 | The zero matrix and negative zero entries give the stated result (value or error by spec), never NaN with Ok. | spec range_note | probe |
| D4.1 | Eigenvalues are real, ascend, sum to the trace, and their product equals the determinant at 3 fresh points. | PLAN.md C8 | property check |
| D4.2 | purity is in [1/d, 1] for unit-trace states, 1 for pure, 1/d for the maximally mixed state. | definition | property |
| D4.3 | von_neumann_entropy is in [0, log2 d]; 0 for pure; log2 d for I/d; additive on kron(rho, sigma). | Nielsen-Chuang ch. 11 | property |
| D4.4 | renyi_entropy is non-increasing in alpha, tends to von_neumann_entropy at alpha = 1, and equals log2 d for I/d at every alpha. | definition | alpha grid |
| D4.5 | relative_entropy(rho, rho) = 0; it is non-negative; additive on kron products. | Nielsen-Chuang, Klein inequality | property |
| D4.6 | fidelity is in [0, 1], symmetric, 1 for equal states, and invariant under a common unitary. | Uhlmann 1976 | property |
| D4.7 | trace_distance is in [0, 1], symmetric, obeys the triangle inequality, and 1 - sqrt(F) <= T <= sqrt(1 - F). | Nielsen-Chuang ch. 9 | property at fresh triples |
| D4.8 | bures_distance is symmetric, 0 only for equal states, and obeys the triangle inequality. | spec/distance | property |
| D4.9 | Partial trace of kron(a, b) with unit traces gives a (or b); the partial trace keeps the trace. | definition | round trip |
| D4.10 | partial_transpose is an involution, and the partial trace of the result equals the partial trace of the input. | Peres 1996 | property |
| D4.11 | negativity is 0 for a separable state and 1/2 for a Bell state; log_negativity = log2(1 + 2 N). | Vidal-Werner 2002 | identity |
| D4.12 | concurrence is in [0, 1], 1 for Bell states, 0 for product states; entanglement_of_formation is in [0, 1] and monotone in concurrence. | Wootters 1998 | grid |
| D4.13 | bloch_vector has norm <= 1 (exactly 1 if pure), and density_from_bloch(bloch_vector(rho)) = rho. | definition | round trip |
| D4.14 | pauli_expectation lies in [-1, 1] and equals Tr(rho P); the identity string gives Tr rho. | definition | property |
| D4.15 | Each qubit channel satisfies sum K^dag K = I; apply_kraus keeps trace and positivity; depolarize at p = 0 is the identity and at p = 1 gives I/d. | Nielsen-Chuang ch. 8 | property |
| D4.16 | Conservation: the Choi matrix of a trace-preserving channel has the output partial trace equal to I. | Watrous ch. 2 | property |
| D4.17 | Round trip: kraus_from_choi(choi_from_kraus(K)) acts like K (same Choi matrix) for fresh channels. | Watrous | round trip |
| D4.18 | superoperator_from_kraus and choi_from_kraus agree through the reshuffling identity; the first row of the PTM of a trace-preserving channel is (1, 0, ..., 0). | Watrous; spec/represent | identity |
| D4.19 | haar_state has unit norm; haar_unitary satisfies U^dag U = I within k eps; the same normals give the same output; the mean of |amplitude|^2 over many oracle-made normals is near 1/d. | Mezzadri 2007 | property with oracle normals |
| D4.20 | Spectral functions give the same result (within tolerance) for a state and its unitary rotation, and f32 agrees with f64 within the f32 tolerance. | definition | property |
| D5.1 | Surfaces present on the base: C (capi/), wasm (wasm/), Go pure (go/), Go cgo (go/cgo/), Python ctypes (python/ricemath_qinfo/). pyo3, SIMD and other absent surfaces are not findings. | task text | `ls` each folder |
| D5.2 | The C header declares one f32 and one f64 entry per public Rust function present on the base (114 `rm_qinfo_` names found by a name count). | capi/include/ricemath_qinfo.h | list names; diff with the Rust function list |
| D5.3 | C error codes: OK 0, INVALID_INPUT 1, NO_VALUE 2, NULL_POINTER 3, PANIC 4, UNKNOWN_ERROR 5. Each Rust Error variant maps to its code; a null pointer gives 3. | capi header l.19-24 | C probe per code |
| D5.4 | The C enums RM_QINFO_SUBSYSTEM_*, PAULI_*, CHANNEL_* equal the Rust enum order; out-of-range values give INVALID_INPUT. | capi header | probe |
| D5.5 | In C, the result is written only on code 0; the detail struct holds the argument name for codes 1 and 2. | capi header l.14-16 | probe |
| D5.6 | wasm: the JS module and qinfo.d.ts expose every public function (f64 and f32) and throw errors with kind and argument name. | wasm/js/qinfo.js, qinfo.d.ts | grep exports; diff with D5.2 list |
| D5.7 | Go pure: every public function is a Go function (58 `func [A-Z]` found); ErrInvalidInput and ErrNoValue exist; InvalidInputError{Name, Reason} and NoValueError{Reason} work with errors.Is and errors.As. | go/errors.go | `grep -n '^func [A-Z]' go/*.go`; probe |
| D5.8 | Go cgo wraps every C entry (114 `func [A-Z]` found) and maps C codes 1 to 5 to the Go errors. | go/cgo/qinfocgo.go | grep; compare with D5.2 list |
| D5.9 | Python ctypes has one wrapper per C entry and maps each C error code to an exception. | python/ricemath_qinfo/ | grep names against the C list |
| D5.10 | All five surfaces give the same value as Rust at 5 fresh points per function group, within the route tolerance (f64 k eps, f32 k eps_f32). | tests/fixtures; fresh points | run each surface on the same inputs |
| D5.11 | All five surfaces replay values.tsv and values_f32.tsv within the row tolerance. | tests/fixtures/MANIFEST | run each replay; read pass counts |
| D5.12 | Surfaces give the same error argument name as Rust for the same bad input. | PLAN.md C3 | same probe on each surface |
| D5.13 | A PLAN.md sentence that calls the C library, wasm, Go or Python "later" while the code exists is a doc finding only. | task text (owner decisions plans 13, 41) | grep PLAN.md "Later" |
| D6.1 | Every public item (function, type, constant, variant) has a doc comment. | AGENTS.md lint rule | `RUSTDOCFLAGS='-D missing_docs' cargo doc` |
| D6.2 | Each function doc states units (entropies in bits), the valid range (spec range_note) and a citation. | spec `citations`, `range_note` | read the docs, tick each function |
| D6.3 | Each function doc says which f32 rule applies (D45): published f64 coefficients compute in f64 and round once; general algorithms use the caller's type. | task text D45 | read docs |
| D6.4 | Each public function has one example that compiles and runs. | task text D6 | `cargo test --doc`; count against functions |
| D6.5 | Each citation locator (page, theorem, equation) in docs and specs exists in the named source; an unverifiable one is marked unverified. | AGENTS.md citation rule; PROVENANCE.md | read each locator |
| D6.6 | Spec `summary`, `formula`, `signatures` agree with the docs of the function in src/. | spec/*.yaml | compare |
| D6.7 | Code, comments and docs name no build machine, no development branch and no absolute machine path. | AGENTS.md section 1 | `grep -rn '/home/\|/Users/' docs src README*` |
| D7.1 | Fixtures come from tools/oracle/gen_fixtures.py; tools/check_fixtures.py passes; MANIFEST hashes match. | AGENTS.md section 2 | run `python3 tools/check_fixtures.py` |
| D7.2 | The oracle does not import the crate or a binding. | AGENTS.md 2.4 | `grep -rn 'ricemath' tools/oracle` |
| D7.3 | No test tolerance is wider than the spec or the fixture row `k eps scale`, unless the row states a reason. | PLAN.md C9; spec tolerance | grep tolerances; compare |
| D7.4 | No `#[ignore]` or skipped test (Rust, Go, C, Python, wasm) lacks a reason. | task text D7 | `grep -rn 'ignore\|t.Skip\|skip' tests capi go python wasm` |
| D7.5 | values.tsv and values_f32.tsv hold the same inputs and at least one row per function of each spec on the base. | PLAN.md C10 | count rows per function |
| D7.6 | Each function has at least one test that fails when its formula is changed (mutants report at the bar). | docs/mutants/ | read the report; sample 5 functions |
| D7.7 | `tools/gate.sh` exits 0, its last line is GATE GREEN, and lint tables are not weaker than the base. | AGENTS.md; CLAUDE.md | run the gate with run-local TMPDIR and XDG_CACHE_HOME |
