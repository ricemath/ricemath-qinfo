Not caught before this row: 11. Killed by this row: 2. Listed as equivalent: 9.

| Location | Mutation | Reason |
|---|---|---|
| src/bloch.rs:310 `density_from_gell_mann` col 40 | `*` to `+` | The zeroing loop is redundant: every entry of the d*d block is set afterwards (diagonal and both triangles), and for d=2 `d+d` equals `d*d`. |
| src/bloch.rs:310 `density_from_gell_mann` col 40 | `*` to `/` | Same fact: all d*d entries are overwritten later, so zeroing only the first entry changes nothing. |
| src/channel.rs:418 `process_fidelity` col 29 | `/` to `*` | Indices past the slice read as zero through `get`, so extra loop passes add 0 to the sum. |
| src/complex.rs:77 `Complex::zero` | body to `Default::default()` | `Complex` derives `Default`, which is the zero value. |
| src/concurrence.rs:210 `spin_flip` col 51 | `*` to `/` | `si` and `sj` are each exactly 1 or -1, so their product and quotient are bit-equal. |
| src/concurrence.rs:265 `entanglement_of_formation` col 10 | `>` to `>=` | `x = (1 + r) / 2` with `r >= 0`, so `x >= 0.5` and is never 0. |
| src/entropy.rs:183 `renyi_entropy` col 14 | `>` to `>=` | `alpha > 0` is checked first, so `0.powf(alpha)` is exactly 0 and adds nothing to the sum. |
| src/represent.rs:326 `add_choi` col 29 | `/` to `*` | Extra Kraus indices read as zero through `get`, so every extra term is 0. |
| src/represent.rs:343 `add_super` col 29 | `/` to `*` | Extra Kraus indices read as zero through `get`, so every extra term is 0. |

Killed: src/channel.rs:422 by the two `process_fidelity` tests and src/entropy.rs:249 by the `relative_entropy` test, all in `tests/mutants_11_bloch_channel.rs`.
