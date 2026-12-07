Mutants not caught before this row: 21; killed by this row: 4; listed as equivalent: 15 (2 more are not killed and are listed below).

The mutation tool could not be started in the session of this row. Each kill was checked by hand: the
mutation was applied to the source, `tests/mutants_3_concurrence_entropy.rs` failed, and the source was restored.
Line numbers are those of the mutation run; the current lines can differ by a few lines.

## Killed

| Location | Mutation | Test |
| --- | --- | --- |
| src/entropy.rs 354 (bipartite_entropies) | `3 * n * n` to `3 / n * n` | `mutual_information_rejects_short_work` (the split of `n * n` entries panics) |
| src/entropy.rs 354 (bipartite_entropies) | `3 * n * n` to `3 * n / n` | `mutual_information_rejects_short_work` |
| src/represent.rs 613 (kraus_from_choi) | `2 * wide` to `2 / wide` | `kraus_from_choi_rejects_short_work` |
| src/concurrence.rs 268 (entanglement_of_formation) | `y > 0` to `y >= 0` | `entanglement_of_formation_with_underflowing_square` (`C > 0` with `C * C == 0` gives `0 * log2(0)`, a NaN) |

## Equivalent

| Location | Mutation | Reason |
| --- | --- | --- |
| src/bloch.rs 310 (density_from_gell_mann) | `take(d * d)` to `take(d + d)` | The two loops after the zeroing `set` every diagonal and every off-diagonal entry before any read, so the zeroing of `out` has no visible effect. |
| src/bloch.rs 310 (density_from_gell_mann) | `take(d * d)` to `take(d / d)` | Same reason: all `d * d` entries are written by `set` after the zeroing loop. |
| src/channel.rs 301 (apply_kraus) | `/` to `*` in the operator count | The extra Kraus blocks are read past the slice, where `get` returns zero, and a zero block adds nothing to the sum. |
| src/channel.rs 418 (process_fidelity) | `/` to `*` in the operator count | The extra blocks read past the slice give a zero trace, and `sum + 0` is `sum`. |
| src/channel.rs 422 (process_fidelity) | `trace + ...` to `trace - ...` | The trace starts at zero, so `-` gives exactly the negated trace, and `norm_sqr` of a negated value is the same. |
| src/concurrence.rs 105 (i_concurrence) | `(i + 1)..da` to `(i * 1)..da` | The added term `j = i` is `a b - b a` with the same two complex factors, and `Complex::mul` uses the same products in both orders, so it is exactly 0. |
| src/concurrence.rs 107 (i_concurrence) | `(k + 1)..db` to `(k * 1)..db` | The added term `l = k` is the same product subtracted from itself, so it is exactly 0. |
| src/concurrence.rs 210 (spin_flip) | `si * sj` to `si / sj` | `si` and `sj` are each exactly +1 or -1, so `si / sj` equals `si * sj`. |
| src/concurrence.rs 265 (entanglement_of_formation) | `x > 0` to `x >= 0` | `x = (1 + r) / 2` with `r >= 0` is at least 0.5, so it is never zero. |
| src/eigen.rs 315 (iterate) | `sweep += 1` to `sweep *= 1` | The counter only guards `MAX_SWEEPS`, which the Jacobi iteration never reaches for the finite entries that every public entry point checks, so every input that returns gives the same result. |
| src/eigen.rs 343 (rotate) | `r == p \|\| r == q` to `&&` | For `r` equal to `p` or `q` the loop writes only entries of the 2 x 2 block `(p, q)`, and the four block entries are all overwritten after the loop. |
| src/entropy.rs 176 (renyi_entropy) | `x > 0` to `x >= 0` | For `x = 0` and `alpha > 0` the term `0^alpha` is exactly 0, so the sum does not change. |
| src/entropy.rs 242 (relative_entropy) | `overlap + ...` to `overlap - ...` | The overlap starts at zero, so `-` gives exactly the negated overlap, and `norm_sqr` of a negated value is the same. |
| src/represent.rs 319 (apply_ops) | `/` to `*` in the operator count | The extra operators read outside `kraus`, where `get` returns 0, so they add exact zeros to an image that never holds `-0.0`. |
| src/represent.rs 343 (add_super) | `/` to `*` in the operator count | The extra operators read outside `kraus`, where `get` returns 0, so they add exact zeros to an output that never holds `-0.0`. |

## Not killed

| Location | Mutation | Reason |
| --- | --- | --- |
| src/concurrence.rs 196 (concurrence) | `*v > c` to `*v >= c` | No test state was built with an eigenvalue of `R` exactly equal to the cutoff `32 eps top`: the eigenvalues of an entangled state come from inexact square roots and rotations. |
| src/eigen.rs 291 (iterate) | `eps * eps * fro2` to `eps * eps / fro2` | `eigen_lower` scales the matrix by a power of two first, so `fro2` is near 1 and the stop tolerance changes only by `fro2^2`; no input was found that stops after a different sweep. |

## Timeout

| Location | Mutation | Iteration limit |
| --- | --- | --- |
| src/represent.rs 326 (add_choi) | `/` to `*` in the operator count | The loop has a finite limit, `kraus.len() * block` operators, each reading zeros past the slice; the run is slow, not endless, and the result is the same as for 319 and 343. |
