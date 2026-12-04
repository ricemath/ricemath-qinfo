Mutants not caught before this row: 4; killed by this row: 4; listed as equivalent: 0.

The regression tests cover the four supplied survivors. Both cargo-mutants 27.1.0 runs
tested 64 mutants: 55 caught, 8 unviable, 1 timeout and no missed mutants. The four supplied
survivors were caught. The timeout is the supplied `copy_text` mutation described below;
it accounts for the mutation runner's exit status 3. Both runs used the requested command:

```sh
CARGO_NET_OFFLINE=true cargo mutants -p ricemath-qinfo-capi -f capi/src/lib.rs --no-shuffle -j 4 -o target/mutants-capi-1
```

| Location | Mutation | Observable difference |
|---|---|---|
| `capi/src/lib.rs:218`, `precheck`, `n > 0` | `>` to `>=` | `zero_length_out_inside_other_buffer_is_no_overlap` requires the exact core output-length error, whereas the mutant reports an overlap for an empty output inside the input. |
| `capi/src/lib.rs:218`, `precheck`, `m > 0` | `>` to `>=` | `zero_length_input_inside_out_is_no_overlap` requires the exact core input-length error, whereas the mutant reports an overlap for an empty input inside the output. |
| `capi/src/lib.rs:276`, `esz` | return 1 | `mutant_regressions::entry_sizes_match_pointer_types` checks complex, real and integer pointer sizes directly, so the mutant fails without constructing an oversized or aliased slice. |
| `capi/src/lib.rs:492`, `rm_qinfo_error_kind` | return 1 | `kind_is_code_masked_to_low_byte` requires exact low-byte values including success, positioned errors and negative codes, which a constant 1 cannot return. |

No supplied survivor is equivalent. The integration tests also check every exported kind name,
positioned status codes, all numeric detail fields, unchanged outputs on rejection in both
precisions, NUL padding throughout both detail text arrays, and adjacent
buffers against core result bits. Private text tests cover zero and one-byte buffers, exact and
short capacity, NUL padding, and UTF-8 truncation. Oversized pointers are deliberately avoided:
if the size check is mutated, those calls can construct invalid slices before any core validation.

The existing regression tests were present on the starting head of this redo. The redo adds
`mutant_regressions::detail_text_uses_exact_field_and_reason_capacities` and
`mutant_regressions::detail_text_preserves_utf8_at_both_capacity_boundaries`: these check
`Fault::detail()` against all bytes of the actual 32-byte and 128-byte arrays, covering
ASCII below, at and above the text limit and a multibyte character crossing each limit.
The five private regression tests and eight exported-function regression tests pass in
0.00 seconds per suite; focused C API clippy also passes.
Both redo mutation sweeps independently confirmed the same 55 caught, 8 unviable,
1 timeout and zero missed results, including all four supplied survivors caught.
`tools/gate.sh` exited 0 with final line `GATE GREEN`; `XDG_CACHE_HOME` and
`GOLANGCI_LINT_CACHE` pointed inside `target/` to keep lint caches writable.
The gate skipped XLL checks because the Windows Rust target was unavailable, and
skipped the absent Excel add-in build script and manifest checks.

The continuation also adds `mutant_regressions::empty_interior_ranges_do_not_overlap`,
which checks both supplied zero-length overlap mutations without constructing slices,
and `mutant_regressions::byte_length_limit_is_inclusive_and_multiplication_is_checked`,
which checks the exact `isize::MAX` byte limit, an excessive byte count, and multiplication
overflow using synthetic addresses that `precheck` never dereferences.
Both continuation sweeps also tested 64 mutants: 55 caught, 8 unviable,
1 timeout and zero missed. The seven private regression tests and eight exported
regression tests each completed their suite in 0.00 seconds.
The continuation gate exited 0 with last line `GATE GREEN`. It skipped checks
requiring unavailable `thumbv7em-none-eabihf`, `wasm32-unknown-unknown`, and
`x86_64-pc-windows-gnu` Rust targets, plus the absent Excel add-in script and manifest.

## Timeout

| Location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:155`, `copy_text` | delete `!` in `while !s.is_char_boundary(n)` | The real loop terminates at character boundary zero, but the mutant on ASCII text reaches zero and repeats `0.saturating_sub(1)` forever, with no iteration limit. |

The timeout mutation requires no production change in this tests-only row. The private tests
exercise the boundary behavior, and the mutation runner supplies the timeout for the infinite loop.
