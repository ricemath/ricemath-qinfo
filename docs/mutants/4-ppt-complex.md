Mutants not caught before this row: 5; killed by this row: 3; listed as equivalent: 2.

Kills: `src/haar.rs` `haar_unitary` (`d * d` to `d / d` in the size check of `out`) and
`src/ppt.rs` `ccnr_norm` (`>` to `>=` at the cutoff) are killed by
`tests/mutants_4_ppt_complex.rs`; `src/error.rs` `check_hermitian` (`64 eps * m` to
`64 eps / m`) is killed by `hermitian_tolerance_scales_with_the_largest_part` in the
`#[cfg(test)]` module of `src/error.rs`.

## Equivalent mutants

| Location | Mutation | Reason |
| --- | --- | --- |
| `src/complex.rs` line 77 (`Complex::zero`) | replace body with `Default::default()` | `Complex` derives `Default`, so the result is `{ re: T::default(), im: T::default() }`, and `T::default()` for `f32` and `f64` is `+0.0`, the same bits as `T::ZERO`. |
| `src/ppt.rs` line 187 (`negativity`) | `*lambda < T::ZERO` to `<=` | The extra case adds a zero eigenvalue to `sum`, which starts at `+0.0`, and in round-to-nearest `x + 0.0` and `x + (-0.0)` give `x` back (`+0.0 + -0.0` is `+0.0`), so the result bits do not change. |

## Mutation run

A run of cargo-mutants 27.1.0 on the head of this row, limited with
`--re 'complex.rs:77|error.rs:90|haar.rs:125|ppt.rs:187|ppt.rs:361'`, tested 13 mutants:
10 caught, 2 missed (the two equivalent mutants above) and 1 timeout. The timeout is
`src/error.rs` line 90 col 31 (`64 * eps` to `64 / eps`); it was not in the list of this row.
A full run of the four files was stopped by the session time limit after 63 mutants; its only
MISSED line was the `Complex::zero` mutant above.
