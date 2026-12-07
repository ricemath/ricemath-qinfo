# Release 0.1.0 checklist (owner publishes)

The dry run prepares 0.1.0 with `publish = false`. No publication, tag or push was performed.
The steps below are for the owner, after review; they were not run by this row.

## Owner steps

1. Licence and provenance check:
   `cat LICENSE-MIT LICENSE-APACHE NOTICE PROVENANCE.md` and
   `cargo tree --offline --locked`.
   Expected: MIT OR Apache-2.0 terms, the copyright holder Kevin J. Rice, provenance consistent
   with the source policy, and only `libm` as a library dependency. Review dependency licence
   metadata and the terms of any included material before publishing.
2. Review the package contents:
   `cargo package --list --allow-dirty --offline`.
   Expected: a successful list including both fixture TSV files, their MANIFEST, test helpers,
   specifications, licences, the validation example and `docs/validation-report.json`.
   Check the final clean release tree again with `cargo package --list --offline`.
3. Remove the publication guard: edit `Cargo.toml` to remove `publish = false`, then run
   `git diff -- Cargo.toml`.
   Also remove the dry-run-only `publish = false` assertion from the `version_is_set` test in
   `src/lib.rs` and review it with `git diff -- src/lib.rs`.
   Expected: the reviewed diffs remove the guard and its assertion, retaining version `0.1.0`.
   This is an owner action; the prepared tree keeps the guard.
4. Verify the final owner tree: `nice -n 10 tools/gate.sh`.
   Expected: exit 0, last line `GATE GREEN`; inspect any skipped optional checks.
5. Check packaging and registry readiness: `nice -n 10 cargo publish --dry-run -j 2`.
   Expected: package verification succeeds and Cargo reports that upload was aborted because
   of dry-run mode. This may require registry/network access and was not run here.
6. After reviewing and committing the owner changes, tag: `git tag -a v0.1.0 -m '0.1.0'`,
   then `git tag --list v0.1.0`.
   Expected: tag creation exits 0 without output; the list prints `v0.1.0`.
7. Push through the owner's approved release process: `git push` and
   `git push origin v0.1.0`.
   Expected: the reviewed release commit and `v0.1.0` tag reach the intended remote.
   These commands are owner instructions only; this row does not deploy or push.
8. When the owner approves publication: `nice -n 10 cargo publish -j 2`.
   Expected: Cargo reports a successful upload of `ricemath-qinfo` version `0.1.0`.
   This command is documented only; it was not executed in the dry run.

## Owner decisions from PLAN.md

The seven adjustments remain recorded in `PLAN.md`; marking implementation rows done does not
approve a wider scope or change these decisions:

1. Keep the internal complex type and Hermitian Jacobi solver, with `libm` as the only dependency;
   no general non-Hermitian solver. The original dense linear-algebra dependency is not used.
2. Stinespring dilations are deferred pending environment-basis and convention decisions.
3. Partial trace and transpose cover two subsystems; multipartite support remains later work.
4. Haar functions take caller-supplied standard normal samples; the crate has no RNG.
5. The six one-parameter qubit channels are included; general Pauli channels and generalized
   amplitude damping remain later work.
6. Relative entropy uses Hermitian decompositions and eigenbasis overlaps.
7. Route X uses numpy/scipy float64; toqito and Qiskit were not installed or read, and no comparison
   against them is claimed.

The later list remains outside 0.1: Stinespring dilations; multipartite partial traces; general
Pauli channels; a complex linear-algebra dependency (currently prohibited by the libm-only rule);
the diamond norm and other SDP measures (QUANTUM-5); unitary decompositions (QUANTUM-3);
a Python package in its own repository; calculator pages; a C ABI and other languages; and the
platform matrix from the owner decision of 2026-11-28, in a separate row after 0.1.

Other validation limits from the plan: no toqito/Qiskit comparison; no actual Rust 1.85 build
(the MSRV lint is used); no CI workflow; speed is unmeasured; the microcontroller build depends
on the target being installed. Route X is absent in 38 successful fixture rows per precision
(36 qubit-channel rows and two singular relative-entropy rows), with route S checks instead.

## Commands run in this row

- `nice -n 10 cargo test --offline --locked -j 2 --lib version_is_set` initially failed as intended:
  the existing package version was `0.0.0`, while the release test requires `0.1.0`.
- `cargo package --list --allow-dirty --offline`: exit 0.
  Last stdout line: `tools/oracle/mirror.py`.
  Package review: both fixture TSV files, MANIFEST, all test helpers, specifications, the validation
  example and report are included; missing required files: 0. All current `docs/` files are included.
  `Cargo.toml.orig` and `.cargo_vcs_info.json` are Cargo-generated package entries.
- `nice -n 10 cargo test --offline --locked -j 2 --lib version_is_set`: exit 0;
  last nonempty stdout line: `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 17 filtered out; finished in 0.00s`.
- `nice -n 10 tools/gate.sh`: exit 0. Last stdout line: `GATE GREEN`.
  Default and no_std tests, doctests, clippy, fixture/spec/lint checks, report comparison and
  documentation passed. The `thumbv7em-none-eabihf` build passed. C lint was skipped (no C files).
- `git diff --check`: exit 0, no output.

Acceptance evidence: `src/lib.rs`, `tests::version_is_set` checks the Given/When/Then release
criteria: all 31 README rows and their four report measurements; version metadata and the publication
guard; and checklist commands plus the package-list result. The package membership check compared
Cargo's live listing with every file under `tests/fixtures/`, `tests/common/`, `docs/`, `spec/` and
`examples/validation_report.rs`; no required file was missing.

## crates.io package

`Cargo.toml` has an `include` list. The gate step `crates.io package: file list and size` checks
`cargo package --list --allow-dirty --offline` against the allowed paths and the archive size
(limit 5000000 bytes). Output line on this repository:
`crates.io package: 142 files, archive 782544 bytes` (gate run of this row; the size moves a little with each document edit).

Extra paths of the `include` list (each is read by a test; `EXTRA` in `tools/gate.sh`):

- `PLAN.md`: `tests/sverif.rs` (`include_str!`).
- `docs/validation-report.json`, `docs/release-checklist-0.1.md`: `src/lib.rs`, `tests::version_is_set`.
- `docs/metadata.toml`: `tests/doc_examples.rs` (`include_str!`).
- `docs/sverif/report.md`: `tests/sverif.rs`, `d5_binding_names_listed_in_report` and `d5_report_holds_replay_counts`.
- `docs/guide/`: `tests/doc_examples.rs`, guide page tests and `guide_index_covers_readme_tasks_and_question_map`.
- `spec/`: `tests/sverif.rs` (`include_str!` of `spec/entropy.yaml` and the walk over `spec/`).
- `tools/lint/check_fn_docs.py`: `tests/fn_docs.rs`.
- `tools/oracle/`: `tests/sverif.rs`, `d7_2_oracle_does_not_import_the_crate`.
- `docs/c-api.md`, `docs/excel.md`, `docs/excel-xll.md`, `docs/go.md`, `docs/matlab.md`,
  `docs/perl.md`, `docs/python.md`, `docs/wasm.md`: `tests/doc_examples.rs`,
  `readme_and_guide_links_resolve_inside_repository` (README link targets).

Owner steps for trusted publishing, after the first publish by hand:

1. crates.io, crate `ricemath-qinfo`, Settings, Trusted Publishing: add GitHub repository
   `ricemath/ricemath-qinfo-rust`, workflow `release.yml`, environment `crates-io`.
2. GitHub, repository settings, Environments: add the environment `crates-io` with required reviewers.
3. Later versions: push the tag `v<version>`; `.github/workflows/release.yml` runs the gate, checks
   the tag against `Cargo.toml`, and publishes only a version that is not on crates.io.

Proof (run once, not a gate step):

- `cargo package --allow-dirty --offline`: exit 0. Last line:
  `Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.85s`.
- `cargo test --offline --no-fail-fast` in a copy of `target/package/ricemath-qinfo-0.1.0/` in a
  temporary folder outside the repository (folder removed after the run): exit 101. Last line:
  `error: test failed, to rerun pass `--test doc_examples``.
  Two tests fail; a change to the `include` list cannot correct them:
  - `tests/doc_examples.rs`, `package_metadata_respects_discovery_limits`: Cargo writes a normalized
    `Cargo.toml` into the package, with `keywords` and `categories` on more than one line.
  - `tests/sverif.rs`, `d5_binding_names_listed_in_report`: it reads the test files of the binding
    folders (Go, Perl, Python and others). These folders are excluded from the package by
    owner decision.
  The owner decides the change to these tests (a row outside this file set).
