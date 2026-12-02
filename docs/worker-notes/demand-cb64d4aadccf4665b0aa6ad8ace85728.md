Implement the requested Gell-Mann conversions using the stated basis and validation order.
First add replay and property tests and confirm they fail on the base.
Generate independent mpmath/numpy data, then implement allocation-free Rust and its spec.
Run focused tests and the declared gate; preserve protected source and fixture paths.
Added replay and property tests before implementation; preparing independent generated data.
Generated-data tests now exist; base compilation must fail because both new module functions are absent.
Both conversions and spec are implemented; checking focused replay and lint before the full gate.
Replay count corrected; added non-Hermitian, imaginary-diagonal and excess-vector-length error rows. Clippy passes.
Focused tests pass in 0.01 seconds: 29 value and 15 error rows per precision, plus route P identities through d=64. Gate started.
Full standard-feature tests and doctests pass; gate continues through no_std and documentation. Reducing added source to the packet line limit.
Final source is within the 380-line implementation limit excluding generated data and required worker notes. Regenerated data after generator cleanup; preparing final gate.
Final focused tests pass in 0.01 seconds; generator is ruff-clean. Final gate is running after all implementation changes.
Complete: final gate ends GATE GREEN, including standard/no_std tests, docs and microcontroller build; base failure demonstrated; src/lib.rs and tests/fixtures remain equal to base.
