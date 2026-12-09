Mutants not caught before this row: 13; killed by this row: 2; listed as equivalent: 11.

Killed (tests in `tests/mutants_7_channel_represent.rs`): `kraus.len() / size` to `*` in `apply_kraus`,
and `kraus.len() / block` to `*` in `apply_ops`. Both change what is left in the caller's workspace.

Line numbers are those of the head of this row. `get` (`src/matrix.rs`) returns zero out of range.

| Location | Mutation | Why it is equivalent |
|---|---|---|
| `src/bloch.rs:310` `density_from_gell_mann` | `d * d` to `d + d` in `take` | Every one of the `d * d` entries is written again by the diagonal loop or the pair loop before it is read. |
| `src/bloch.rs:310` `density_from_gell_mann` | `d * d` to `d / d` in `take` | Every one of the `d * d` entries is written again by the diagonal loop or the pair loop before it is read. |
| `src/channel.rs:418` `process_fidelity` | `/ size` to `* size` | The extra blocks read zeros from `get` and `target` is finite, so each adds a zero `norm_sqr` to `sum`. |
| `src/channel.rs:422` `process_fidelity` | `trace +` to `trace -` | The trace starts at zero and only changes sign, which `norm_sqr` removes. |
| `src/complex.rs:77` `Complex::zero` | body to `Default::default()` | `Float` is sealed to `f32` and `f64`, whose default is `+0.0`, and `Complex` derives `Default`. |
| `src/concurrence.rs:210` `spin_flip` | `si * sj` to `si / sj` | `sj` is exactly `1` or `-1`, so the quotient and the product have the same bits. |
| `src/concurrence.rs:265` `entanglement_of_formation` | `x > 0` to `x >= 0` | `x = (1 + r) / 2` with `r` a square root, so `x` is at least one half or is NaN, never zero. |
| `src/entropy.rs:183` `renyi_entropy` | `x > 0` to `x >= 0` | The extra term is zero to a positive power `alpha`, and adding it leaves `sum` unchanged. |
| `src/entropy.rs:249` `relative_entropy` | `overlap +` to `overlap -` | The overlap starts at zero and only changes sign, which `norm_sqr` removes. |
| `src/represent.rs:326` `add_choi` | `/ block` to `* block` | The extra blocks read zeros from `get`, so they add zero to entries of `out` and write nothing else. |
| `src/represent.rs:343` `add_super` | `/ block` to `* block` | The extra blocks read zeros from `get`, so they add zero to entries of `out` and write nothing else. |

`cargo mutants` was not run for this row because the session did not permit the command. The 13 mutants
come from the earlier run named in the task. The two killed ones were applied by hand and each new test
failed. The other 11 mutations were applied by hand (all together) and `cargo test --offline` passed.
