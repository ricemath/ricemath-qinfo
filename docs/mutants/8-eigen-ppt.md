Mutants not caught before this row: 2; killed by this row: 0; listed as equivalent: 2.

Both mutants give the same result bits as the real code for every input, so no test can kill
them. `tests/mutants_8_eigen_ppt.rs` checks exact results next to the two places.

## Equivalent mutants

| Location | Mutation | Reason |
| --- | --- | --- |
| `src/eigen.rs` line 343 (`rotate`) | `r == p \|\| r == q` to `r == p && r == q` | Because `p < q` the rows `p` and `q` are no longer skipped, but their iterations write only the entries `(p,p)`, `(p,q)`, `(q,p)` and `(q,q)`, which the four `set` calls after the loop overwrite with values computed from `app`, `aqq` and `tg`, all read or computed before the loop. |
| `src/ppt.rs` line 187 (`negativity`) | `*lambda < T::ZERO` to `*lambda <= T::ZERO` | The extra case adds only `+0.0` or `-0.0` to `sum`, which starts at `+0.0` and is therefore `+0.0` or negative, and adding either zero to such a value keeps its bits. |

## Mutant with a test run over 120 seconds

| Location | Mutation | Iteration limit |
| --- | --- | --- |
| `src/eigen.rs` line 315 (`iterate`) | `sweep += 1` to `sweep *= 1` | No: `sweep` stays 0, so `sweep == MAX_SWEEPS` is never true and an input that never meets the tolerance (the NaN matrix of the unit test `iterate_stops_after_max_sweeps`) loops with no limit; the real code stops after `MAX_SWEEPS` (64) sweeps. |

## Mutation check

`cargo mutants` was not run for this row (the command was not approved in the session).
As the row allows, the two mutants of the first table were made by hand, one at a time,
`cargo test --offline` was run with each (all tests passed both times), and each change was
undone. The mutant of the second table was judged by reading the loop and was not run. The
list of mutants not caught is therefore the list of the row, not of a new run.
