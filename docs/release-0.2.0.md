# Release 0.2.0

Every package file says 0.2.0. The test `tests/version_consistency.rs` fails when two files differ.
The release is made by the owner. This page is the order of work; it does not publish anything.

## Order

Run the whole gate first: `tools/gate.sh` must end with `GATE GREEN`. Then push each tag in this order and wait for its workflow to end green before the next tag.

1. `v0.2.0` — starts `release.yml`, `release-ci.yml`, `c-release.yml` (C archives and the GitHub release), `maven.yml` (Maven Central), `nuget.yml` (NuGet) and `cpan.yml` (CPAN). Command: `git tag v0.2.0 && git push origin v0.2.0`.
2. `py-v0.2.0` — starts `wheels.yml` (PyPI). Command: `git tag py-v0.2.0 && git push origin py-v0.2.0`.
3. `npm-v0.2.0` — starts `npm.yml` (npm `@ricemath/qinfo`). Command: `git tag npm-v0.2.0 && git push origin npm-v0.2.0`.
4. `go/v0.2.0` — the Go module proxy. Command: `git tag go/v0.2.0 && git push origin go/v0.2.0`.
5. crates.io: `cargo publish -p ricemath-qinfo` from a clean checkout of `v0.2.0`.

## Check after the release

- crates.io: `cargo search ricemath-qinfo` shows 0.2.0; a new project builds with `cargo add ricemath-qinfo@0.2.0`.
- PyPI: `pip install pyrmathqinfo==0.2.0` in a new venv, then import it and call one function.
- npm: `npm view @ricemath/qinfo version` prints 0.2.0.
- Go: `go get ricemath.com/qinfo@v0.2.0` in a new module.
- NuGet: `dotnet add package RiceMath.Qinfo --version 0.2.0`.
- Maven Central: the page of `com.ricemath:ricemath-qinfo:0.2.0` exists.
- CPAN: `cpanm Math::RiceMath::Qinfo@0.2.0` (MetaCPAN lists it).
- C archives: the GitHub release for `v0.2.0` has every archive and its checksum file.

After the checks, change the sentences that tell what a user can install (they keep 0.1.2 until now) to 0.2.0.

## When one registry fails after another has the version

A published version cannot be replaced on crates.io, PyPI, npm, NuGet or Maven Central. Do not delete or move a tag that a registry already took.

1. Read the failed workflow and fix the cause (credentials, a name clash, a network error). Re-run the same workflow for the same tag if the cause is outside the code.
2. If the code must change, do not reuse 0.2.0 on a registry that has it. Release 0.2.1 in every package file, with the same order, and say in `CHANGELOG.md` that 0.2.0 is incomplete.
3. Registries that have no 0.2.0 yet may still take it when the files did not change. The workflows skip a version that is already there (see `maven.yml`).
4. A registry that took a bad version: yank it (`cargo yank`, PyPI yank, `npm deprecate`) and release 0.2.1.
