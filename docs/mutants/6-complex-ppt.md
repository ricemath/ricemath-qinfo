Mutants not caught before this row: 2; killed by this row: 0; listed as equivalent: 2.

Both mutants give the same result bits as the real code for every input, so no test can kill
them. `tests/mutants_6_complex_ppt.rs` pins the facts that make them equivalent: `Complex::zero`
is `+0.0 + 0.0 i` bit for bit for `f32` and `f64`, and zero eigenvalues (`+0.0` and `-0.0`)
next to a negative eigenvalue change no bit of the negativity.

## Equivalent mutants

| Location | Mutation | Reason |
| --- | --- | --- |
| `src/complex.rs` line 77 (`Complex::zero`) | replace body `Self::real(T::ZERO)` with `Default::default()` | `Complex` derives `Default` (line 13), so the result is `{ re: T::default(), im: T::default() }`, and `T::default()` for `f32` and `f64` is `+0.0`, the same bits as `T::ZERO` and the `im` part that `Self::real` sets. |
| `src/ppt.rs` line 187 (`negativity`) | `*lambda < T::ZERO` to `*lambda <= T::ZERO` | The extra case adds a zero eigenvalue (`+0.0` or `-0.0`) to `sum`, which starts at `+0.0`, and in round-to-nearest `x + 0.0` and `x + (-0.0)` give `x` back for every `x` that `sum` can hold (`+0.0 + -0.0` is `+0.0`), so the returned bits do not change. |

## Mutation check

`cargo mutants` was not run in this session (the session could not get approval to run it).
As the row allows, each mutant was made by hand on line 77 of `src/complex.rs` and line 187 of
`src/ppt.rs`, `cargo test --offline` was run with each mutant (all tests passed both times), and
each change was undone.
