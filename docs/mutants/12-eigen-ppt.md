Mutants not caught before this row: 2; killed by this row: 0; listed as equivalent: 2.

| Location | Mutation | Reason |
|---|---|---|
| src/eigen.rs line 343 (rotate), col 19 | `\|\|` to `&&` | With `&&` the skip never fires, so the loop also runs for `r == p` and `r == q`, but every entry it writes ((p,p), (p,q), (q,p), (q,q)) is overwritten by the four `set` calls after the loop, and `app`, `aqq`, `h`, `c`, `s` are read before it, while the rows `r` other than p and q read only entries (r,p) and (r,q), which these writes never touch. |
| src/ppt.rs line 187 (negativity), col 20 | `<` to `<=` | The only extra case is `lambda == 0` (or -0.0), and `sum + 0` leaves `sum` unchanged (`0.0 + -0.0` is `+0.0`), so the result bits are the same. |

## Timeout

| Location | Mutation | Iteration limit? |
|---|---|---|
| src/eigen.rs line 315 (iterate), `sweep += 1` | `+=` to `*=` | `sweep` starts at 0, so `sweep *= 1` keeps it at 0 and the `sweep == MAX_SWEEPS` check never fires. The loop then ends only when `off2 <= tol`. For an input that does not converge (for example one with NaN entries) the mutated loop runs with no limit. The real code has the limit. The code is not changed in this row. |
