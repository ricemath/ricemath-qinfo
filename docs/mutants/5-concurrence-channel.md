Not caught before this row: 18. Killed by this row: 5. Listed as equivalent: 13.

# Mutants of concurrence, channel, eigen, represent, bloch and entropy

## Killed

| Location | Mutation | Test |
|---|---|---|
| src/concurrence.rs:105 (`i_concurrence`) | `i + 1` to `i * 1` | `tests/mutants_5_concurrence_channel.rs` `i_concurrence_large_product_state_row` |
| src/concurrence.rs:107 (`i_concurrence`) | `k + 1` to `k * 1` | `tests/mutants_5_concurrence_channel.rs` `i_concurrence_large_product_state_column` |
| src/concurrence.rs:196 (`concurrence`) | `>` to `>=` | `tests/mutants_5_concurrence_channel.rs` `concurrence_eigenvalue_at_the_cutoff_counts_as_zero` |
| src/eigen.rs:291 (`iterate`) | `*` to `/` | `src/eigen.rs` `tests::iterate_tolerance_scales_with_a_small_matrix` |
| src/eigen.rs:315 (`iterate`) | `+=` to `*=` | `src/eigen.rs` `tests::iterate_stops_after_max_sweeps` (the mutant loops forever: TIMEOUT) |

## Equivalent

The helper `get` of `src/matrix.rs` returns zero for an index out of range, and `set` does
nothing for one; several entries below rely on this fact.

| Location | Mutation | Why it is equivalent |
|---|---|---|
| src/bloch.rs:310 (`density_from_gell_mann`) | `d * d` to `d + d` in `take` | Every entry `j*d+k` of the first `d*d` is written later (the diagonal, then both triangles), so the zero fill is never read. |
| src/bloch.rs:310 (`density_from_gell_mann`) | `d * d` to `d / d` in `take` | Same fact: the loops that follow write all `d*d` entries before any of them is read. |
| src/channel.rs:301 (`apply_kraus`) | `kraus.len() / size` to `kraus.len() * size` | The extra operators read past the end of `kraus`, where `get` gives zero, so each adds `+0` to `out` (a sum that starts at `+0` is never `-0`). |
| src/channel.rs:418 (`process_fidelity`) | `kraus.len() / size` to `kraus.len() * size` | The extra traces are zero (from `get`), and `sum + 0` is `sum`. |
| src/channel.rs:422 (`process_fidelity`) | `trace + x` to `trace - x` | `trace` starts at zero, so the mutant gives `-trace` exactly, and `norm_sqr` of `-z` equals that of `z`. |
| src/concurrence.rs:210 (`spin_flip`) | `si * sj` to `si / sj` | `si` and `sj` are each exactly `1` or `-1`, for which the quotient equals the product. |
| src/concurrence.rs:265 (`entanglement_of_formation`) | `x > 0` to `x >= 0` | `x = (1 + r) / 2` with `r = sqrt(...) >= 0`, so `x >= 1/2` and the test is always true. |
| src/eigen.rs:343 (`rotate`) | `r == p \|\| r == q` to `&&` | The loop then also writes the entries `(p,p)`, `(p,q)`, `(q,p)`, `(q,q)`, but the four `set` calls after the loop overwrite all of them, and no other row reads them. |
| src/entropy.rs:183 (`renyi_entropy`) | `x > 0` to `x >= 0` | After `trim` no value is negative, and `0.powf(alpha)` is `0` for the `alpha > 0` that the check requires. |
| src/entropy.rs:249 (`relative_entropy`) | `overlap + x` to `overlap - x` | `overlap` starts at zero, so the mutant gives `-overlap` exactly, and only `norm_sqr` of it is used. |
| src/represent.rs:319 (`apply_ops`) | `kraus.len() / block` to `kraus.len() * block` | The extra operators come from `get` past the end of `kraus` and are zero, so they add `+0` to `image`. |
| src/represent.rs:326 (`add_choi`) | `kraus.len() / block` to `kraus.len() * block` | Same fact: each extra term is a product of zeros from `get`, and `x + 0` is `x`. |
| src/represent.rs:343 (`add_super`) | `kraus.len() / block` to `kraus.len() * block` | Same fact: each extra term is a product of zeros from `get`, and `x + 0` is `x`. |

The extra loop turns of the four `kraus.len() * size` mutants only cost time (at most
`d^2` times the work); at `MAX_DIM` this stays under the test timeout, so no test sees it.
No mutant showed that the real code is wrong.
