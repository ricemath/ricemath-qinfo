Mutants not caught before this row: 40; killed by this row: 33; listed as equivalent: 6 (1 more, `src/eigen.rs` line 291, is open and listed below).

The mutation tool was not run on this machine; each kill was derived from the code by hand and is checked by a test in `tests/mutants_1_entropy_represent.rs` or in the `#[cfg(test)]` module of `src/eigen.rs` (`cutoff_is_eight_d_eps_top`).

## Equivalent mutants

| Location | Mutation | Why it is equal |
|---|---|---|
| `src/eigen.rs` line 315 (iterate) | `sweep += 1` to `sweep *= 1` | The counter only guards `MAX_SWEEPS`, which a convergent Jacobi iteration never reaches, so every input that returns gives the same result. |
| `src/eigen.rs` line 343 (rotate) | `r == p \|\| r == q` to `&&` | For `r` equal to `p` or `q` the loop writes only entries of the 2 x 2 block `(p, q)`, and the four block entries are all overwritten after the loop. |
| `src/entropy.rs` line 176 (renyi_entropy) | `x > 0` to `x >= 0` | For `x = 0` and `alpha > 0` the term `0^alpha` is exactly 0, so the sum does not change. |
| `src/represent.rs` line 319 (apply_ops) | `/` to `*` in the operator count | The extra operators read outside `kraus`, where `get` returns 0, so they add exact zeros to an image that never holds `-0.0`. |
| `src/represent.rs` line 326 (add_choi) | `/` to `*` in the operator count | The extra operators read outside `kraus`, where `get` returns 0, so they add exact zeros to an output that never holds `-0.0`. |
| `src/represent.rs` line 343 (add_super) | `/` to `*` in the operator count | The extra operators read outside `kraus`, where `get` returns 0, so they add exact zeros to an output that never holds `-0.0`. |

## Open

| Location | Mutation | Note |
|---|---|---|
| `src/eigen.rs` line 291 (iterate) | `eps * eps * fro2` to `eps * eps / fro2` | Changes the stop tolerance by the factor `fro2^2` only; no input was found in this row that stops after a different sweep, so it is neither killed nor shown equal. |
