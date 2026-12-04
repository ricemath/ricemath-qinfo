Mutants not caught before this row: 4; killed by this row: 4; listed as equivalent: 0.

cargo-mutants was not run on this machine; each kill below is by reasoning from the code, checked against the new tests in `capi/tests/mutants_1_precheck_error.rs`.

| Location | Mutation | Killed by |
|---|---|---|
| `precheck`, `n > 0` | `>` to `>=` | `zero_length_out_inside_other_buffer_is_no_overlap`: a zero-length `out` inside `rho` would report an overlap. |
| `precheck`, `m > 0` | `>` to `>=` | `zero_length_input_inside_out_is_no_overlap`: a zero-length `rho` inside `out` would report an overlap. |
| `esz` | return 1 | `length_check_uses_entry_size`: a length of `isize::MAX / 16 + 1` complex f64 entries passes the size check with entry size 1; the real code answers "the length is too large". |
| `rm_qinfo_error_kind` | return 1 | `kind_is_code_masked_to_low_byte` checks the kind of codes 0, 5, 255, 256 and others. |

## Timeout

| Location | Mutation | Loop limit |
|---|---|---|
| `copy_text`, `while !s.is_char_boundary(n)` | delete `!` | In the real code the loop ends because index 0 is always a character boundary and `n` only goes down. With `!` deleted, for any text the loop runs while `n` is a boundary; at `n` = 0 it never ends, because `saturating_sub(0)` stays 0. This is an unbounded loop in the mutant only. The code is not changed in this row. Every exported call that copies a field or reason text (`detail_text_is_nul_terminated`) would hang with the mutant, so the test run fails or times out. |
