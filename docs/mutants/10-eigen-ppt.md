Mutants not caught before this row: 2; killed by this row: 0; listed as equivalent: 2.

Both mutants give the same result bits as the real code for every input, so no test can kill
them. Existing tests (`tests/mutants_8_eigen_ppt.rs`, `tests/eigen.rs`, `tests/ppt.rs`) check exact results.

## Equivalent mutants

| Location | Mutation | Reason |
| --- | --- | --- |
| `src/eigen.rs` line 343 (`rotate`) | `r == p \|\| r == q` to `r == p && r == q` | The rows `p` and `q` are no longer skipped, but their iterations write only the entries `(p,p)`, `(p,q)`, `(q,p)` and `(q,q)`, which the four `set` calls after the loop overwrite with values from `app`, `aqq` and `tg`, all computed before the loop. |
| `src/ppt.rs` line 187 (`negativity`) | `*lambda < T::ZERO` to `*lambda <= T::ZERO` | The extra case adds only `+0.0` or `-0.0` to `sum`, which starts at `+0.0` and is `+0.0` or negative, and adding either zero to such a value keeps its bits. |

## Mutant with a test run over 120 seconds

| Location | Mutation | Iteration limit |
| --- | --- | --- |
| `src/eigen.rs` line 315 (`iterate`) | `sweep += 1` to `sweep *= 1` | No: `sweep` starts at 0 and stays 0, so `sweep == MAX_SWEEPS` is never true and an input that never meets the tolerance (a NaN matrix) loops with no limit; the real code stops after `MAX_SWEEPS` (64) sweeps. The code is not changed in this row. |

## Mutation check

`cargo mutants` was not run (not approved in this session). The two mutants of the first table were
made by hand, `cargo test --offline` passed fully with each, and each change was undone. The timeout
mutant was judged by reading the loop.
