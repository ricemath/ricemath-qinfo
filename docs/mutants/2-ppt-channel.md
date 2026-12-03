Mutants not caught before this row: 27; killed by this row: 18; listed below: 9 (6 equivalent, 3 not killed).

The tool cargo-mutants was not run on the machine of this row; the kills are by reasoning from the code, not by a mutation run.

| Location | Mutation | Reason |
| --- | --- | --- |
| src/channel.rs 301 (apply_kraus) | `/` to `*` | Extra Kraus blocks are read past the slice, `get` returns zero there, and a zero block adds nothing to the sum. |
| src/channel.rs 418 (process_fidelity) | `/` to `*` | Extra blocks read past the slice give a zero trace, and `sum + 0` is `sum`. |
| src/channel.rs 422 (process_fidelity) | `+` to `-` | The trace starts at zero, so `-` gives the negated trace, and `norm_sqr` of a negated value is the same. |
| src/concurrence.rs 132 (spin_flip) | `*` to `/` | `si` and `sj` are each exactly +1 or -1, so `si / sj` equals `si * sj`. |
| src/concurrence.rs 187 (entanglement_of_formation) | `>` to `>=` | `x = (1 + r) / 2` with `r >= 0` is at least 0.5, so it is never zero. |
| src/ppt.rs 187 (negativity) | `<` to `<=` | A zero eigenvalue adds `0` to the sum, so the sum does not change. |
| src/concurrence.rs 118 (concurrence) | `>` to `>=` | Not killed: the eigenvalues of the test states cannot be built exactly equal to the cutoff `32 eps top` (the square roots of the state entries are inexact). |
| src/concurrence.rs 190 (entanglement_of_formation) | `>` to `>=` | Not killed: `tests/mutants_2_ppt_channel.rs` uses an `f32` state whose `C*C` should underflow, but its effect on this line was not checked. |
| src/ppt.rs 361 (ccnr_norm) | `>` to `>=` | Not killed: the eigen solver rounds the Gram eigenvalues, so none is exactly equal to the cutoff. |
