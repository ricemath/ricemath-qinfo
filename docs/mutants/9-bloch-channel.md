Mutants not caught before this row: 11; killed by this row: 0; listed as equivalent: 11.

| Location | Mutation | Why it is equal |
|---|---|---|
| src/bloch.rs `density_from_gell_mann`, `take(d * d)` | `*` to `+` | The loops after the clearing set every entry `j*d+k` of `out` (diagonal and both off-diagonal halves) with `set`, so the clearing is dead and a shorter clear gives the same bits. |
| src/bloch.rs `density_from_gell_mann`, `take(d * d)` | `*` to `/` | Same fact: every entry of the `d*d` block is overwritten by `set` before it is read. |
| src/channel.rs `process_fidelity`, `kraus.len() / size` | `/` to `*` | `get` returns zero for an index past the slice, so the extra Kraus blocks add a zero trace and `sum` is unchanged. |
| src/channel.rs `process_fidelity`, `trace + conj(target) * kraus` | `+` to `-` | `trace` starts at zero, so the mutant gives `-trace`, and `norm_sqr` of `-trace` equals `norm_sqr` of `trace` bit for bit. |
| src/complex.rs `Complex::zero` | body to `Default::default()` | `Complex` derives `Default`, and the default of each real field is `+0.0`, the same as `T::ZERO`. |
| src/concurrence.rs `spin_flip`, `si * sj` | `*` to `/` | `si` and `sj` are each `-1` or `1`, and division of such values gives the same exact result as the product. |
| src/concurrence.rs `entanglement_of_formation`, `x > T::ZERO` | `>` to `>=` | `x = (1 + r) / 2` with `r >= 0`, so `x >= 0.5` and never zero. |
| src/entropy.rs `renyi_entropy`, `x > T::ZERO` | `>` to `>=` | `alpha > 0` is checked first, and a trimmed zero eigenvalue gives `0.powf(alpha) = 0`, which adds nothing to `sum`. |
| src/entropy.rs `relative_entropy`, `overlap + conj(v) * w` | `+` to `-` | `overlap` starts at zero, so the mutant gives `-overlap`, and only `norm_sqr` of it is used. |
| src/represent.rs `add_choi`, `kraus.len() / block` | `/` to `*` | `get` returns zero past the slice, so extra blocks add a zero term to `out`, and `out` starts as `+0.0` so no sign bit changes. |
| src/represent.rs `add_super`, `kraus.len() / block` | `/` to `*` | Same fact as `add_choi`: the extra blocks read zero from `get` and add zero. |
