# Expansion plan for ricemath-qinfo after release 0.1

This document scopes functions to add after release 0.1. It writes no code. Shelf row: QUANTUM-2.
Sources read: PLAN.md, PROVENANCE.md, spec/, the `pub use` lines of src/lib.rs.
`SKIPPED: upstream docstrings of toqito and Qiskit (not in the oracle environment; owner rule: no installs)`.
Names of upstream functions come from PLAN.md and the catalog row only. toqito is MIT (catalog row);
no upstream code is read or copied. No reference value is typed here: fixtures come from the
tools/oracle generators.

Size is in rows of size m. "Binding" is the done-bar work for C, wasm, Go, ctypes and pyo3 (about 1 row
per function family). Routes O, X, P are as in spec/.

## Candidates

| # | Kind | Name and signature sketch | Why a user wants it (source) | Source and licence | Route | Size | Needs |
|---|---|---|---|---|---|---|---|
| 1 | Convenience | `fidelity_pure<T>(d, psi, sigma) -> Result<T>`: `<psi\|sigma\|psi>` | Pure-state fidelity without a density matrix (N&C ch. 9) | N&C book; no code | O, P | 1 + 1 binding | none |
| 2 | Convenience | `trace_distance_pure<T>(d, psi, phi) -> Result<T>` | Users hold two kets (N&C ch. 9) | N&C book | O, P | 1 | none |
| 3 | Convenience | `entanglement_entropy_ket<T>(da, db, psi, work) -> Result<T>` | Users hold kets, not reduced states (N&C ch. 2) | N&C book | O, P | 1 + 1 binding | none |
| 4 | Convenience | `von_neumann_entropy_base<T>(d, rho, base, work)` | The other common unit (bits or nats; check spec/entropy.yaml for the 0.1 unit) | N&C book | O, P | 1 | owner decision on the base argument |
| 5 | Convenience | `choi_from_superoperator`, `superoperator_from_choi` | Inverse forms of the 0.1 representations (Watrous ch. 2) | Watrous book (free) | O, P | 1 + 1 binding | none |
| 6 | Convenience | `apply_choi<T>(d, choi, rho, out)` | Users hold a Choi matrix, not Kraus operators (Watrous ch. 2) | Watrous book | O, P | 1 | none |
| 7 | Sibling | `stinespring_isometry<T>(d, k, kraus, out)` | PLAN.md item 2: needs an environment basis convention. The reason still holds until the owner fixes it | Watrous book | O, P | 2 + 1 binding | owner decision |
| 8 | Sibling | `partial_trace_multi<T>(dims, keep, rho, work)` | PLAN.md item 3: two subsystems only. Still holds; grouping by hand is error-prone | N&C book | O, P | 2 + 1 binding | a limit on the number of parts |
| 9 | Sibling | `pauli_channel_kraus<T>(p, out)` | PLAN.md item 5: general Pauli channels are later. Still holds | N&C ch. 8 | O, P | 1 + 1 binding | none |
| 10 | Sibling | `generalized_amplitude_damping_kraus<T>(gamma, n, out)` | PLAN.md item 5, same reason, still holds | N&C ch. 8 | O, P | 1 | none |
| 11 | Sibling | `diamond_norm<T>(...)` and other SDP measures | PLAN.md: SDP is plan row QUANTUM-5. Still holds (needs an SDP solver; owner rule: no dependency) | Watrous book | O | 4 or more | another crate (QUANTUM-5), research |
| 12 | Adjacent | `schmidt_decomposition<T>(da, db, psi, ...)` | Next topic after entanglement entropy; this crate | N&C ch. 2 | O, P | 2 | an SVD through `hermitian_eigen` |
| 13 | Adjacent | `mutual_information<T>(da, db, rho, work)` | Frequent use; made of `partial_trace` and `von_neumann_entropy` | N&C book | O, P | 1 + 1 binding | none |
| 14 | Adjacent | `conditional_entropy<T>(da, db, rho, work)` | Frequent use, same parts as 13 | N&C book | O, P | 1 | none |
| 15 | Adjacent | `quantum_discord_2qubit` | Next topic after concurrence; this crate | a paper, to be named by research | P, X | 3 | research, licence check |
| 16 | Adjacent | `kak_decomposition`, unitary decompositions | Plan row QUANTUM-3 owns it | N&C book; a paper | P | 4 or more | another crate (QUANTUM-3) |
| 17 | Adjacent | Stabilizer and Clifford tools | Next topic for circuits; a later quantum crate, not this one | a paper | P | 4 or more | research, another crate |
| 18 | Adjacent | `werner_state`, `isotropic_state` builders | Test states users often need | N&C book | O, P | 1 | none |
| 19 | Convenience | `linear_entropy<T>(d, rho)`: `1 - Tr rho^2` | A common measure next to `purity` | N&C book | O, P | 1 | none |
| 20 | Adjacent | `random_density_matrix<T>(d, rank, normals, out)` | Same pattern as `haar_state` (caller samples) | a paper, to be named by research | P | 1 + 1 binding | research on the measure |

No candidate uses data with its own source terms, so no owner check of data is needed.

## Draft specs

In docs/sverif/proposed/, in the form of the spec/ files with `status: proposed`. They are not in
spec/, so tools/check_specs.py does not see them.

## Ranked list (best first)

1. #1, #2: proposed/pure_state_measures.yaml. Decide first: one spec for both functions, and the norm tolerance of kets.
2. #13, #14: proposed/mutual_information.yaml. Decide first: the entropy unit, the same as the 0.1 entropy functions.
3. #19: proposed/linear_entropy.yaml. Decide first: whether it earns a function next to `purity`.
4. #9: proposed/pauli_channel.yaml. Decide first: the order of the probabilities and the tolerance of their sum.
5. #5, #6: no draft. Decide first: the vectorisation order (same as `superoperator_from_kraus`).
6. #7: no draft. Decide first: the environment basis convention (owner).
7. #3, #12: no draft. Decide first: an SVD route through Hermitian eigen decompositions.
8. #8: no draft. Decide first: the limit on the number of subsystems.
9. #4, #10, #11, #15 to #18, #20: no draft. Decide first: owner scope, research, or the owning crate.
