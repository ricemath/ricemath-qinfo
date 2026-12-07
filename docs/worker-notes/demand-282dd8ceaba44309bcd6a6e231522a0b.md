# Worker notes: deconflict tests/sverif.rs (QINFO-SVERIF-FIX-R2-2-MODULE-LISTS-D1-D6)

Plan: resolve the one conflict hunk in tests/sverif.rs (lines 671-1324) by keeping both sides'
tests, deduplicating any function both sides define, then run `cargo test --test sverif`.
- Found one hunk: HEAD 671-933, dev-001 933-1324. Reading both sides next.
