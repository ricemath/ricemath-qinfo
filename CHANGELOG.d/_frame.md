# Release notes

These notes list what is new for a user of each release. The newest release is first.

## Unreleased

<!-- parts -->

## 0.2.0

### Added

- One script, `tools/lint.sh`, lints the languages other than Rust and Python. With no argument it lints only the languages that the branch changed; the gate runs it with `--all`, and a missing tool is an error.
- A check (`tools/check_language_functions.py`) shows that each language folder has each function of the C header, and that the header names match the C library; `docs/language-coverage.md` lists the exceptions.
- The version of `libm` is exact (`=0.2.16`), and new tests pin the bits of the plain calls on x86-64 and ARM64, try edge inputs on each plain function, check laws with a fixed seed, and check that each function has a test.
- A review with `SKYBUILD_REVIEW_BASE` runs only the gate steps of the languages that the change touches (`tools/gate_scope.py`); the merge gate runs every step.
- Pages for Kotlin, PHP, Swift and Visual Basic say that each package is in preparation, and the Languages line links them.
- The `_ratio` forms take integers (`i32`, `u32`, `i64`, `u64`), exact ratios (`Fraction`) and pairs `(numerator, denominator)`; an integer that `f64` cannot hold is refused, not rounded.

### Changed

- Perl pages: `cpanm Math::RiceMath::Qinfo` installs the module from CPAN and also installs the C library through Alien::RiceMath; the build from the source is the second way.

### Fixed

- `concurrence_pure` and `i_concurrence` gave NaN, with no error, for a ket with an entry near the largest number. They now give an error that names `psi`.
- `density_from_ket` wrote infinity and NaN into the matrix for a ket with an entry near the largest number. It now gives an error that names `ket`.
- `apply_kraus`, `complementary_channel` and `ptm_from_kraus` gave infinity or NaN for Kraus operators or states that overflow. They now give an error that names `kraus`.
- CI: the CPAN workflow's tag check drops the letter v from the tarball version too, so tags `v0.2.0` and `perl-v0.2.0` pass for the tarball `Math-RiceMath-Qinfo-v0.2.0.tar.gz`; `tests/cpan_tag_version.rs` runs that step.
- CI: the CPAN workflow (`.github/workflows/cpan.yml`) puts `~/perl5` on `PERL5LIB` and `PATH` after it installs cpanminus, so the Perl modules are found when cpanm is not root. `tests/cpan_workflow.rs` fails when a job calls `cpanm` and does not write `PERL5LIB` to `GITHUB_ENV`.
- CI: the C archive workflow (`.github/workflows/c-release.yml`) defines `LIB_WASM_PACKAGE` and `LIB_REPLAY_EXAMPLE` in its `env:` block, so the fixture replay no longer stops with "package name cannot be empty", and it installs Python on every runner, so the packing step finds `python`. A test in `capi/tests/c_release_workflow.rs` fails when a `$LIB_...` name is used and not defined.

- The COBOL page: its program changes the NUL bytes of the error texts to spaces before it displays them, and a test runs the page program and compares its output with the page.
- R package: `r/src/Makevars` links the static C library (`libricemath_qinfo_capi.a`) instead of the shared one, so `library(ricemathqinfo)` still loads after the build folder of the C library is moved or deleted. A test in `r/tests/testthat/test-readme-examples.R` runs the examples of `r/README.md` in order.

- Licence: the Perl distribution `perl/LICENSE` holds the full text of the Apache License 2.0 as well as the MIT licence, so the CPAN archive carries both (a test in `perl/t/21-dist.t` checks it).

- The C shared library names itself (`lib<name>.so` on Linux, `@rpath/lib<name>.dylib` on macOS), so a program finds it where it is installed, not in the build folder of the machine that made it.

- Licence: `NOTICE` holds the licence texts of the crates that the compiled packages contain (`tools/third_party_notices.py`, checked by the gate). The wheel, the npm package and the C archive carry `NOTICE`. `libm` is listed as MIT only.

- The replay tests read seeds as `u64`, so they run on 32-bit targets (armv7, i686). Sizes and dimensions convert to `usize` only where the function takes them.

- CI: the `gate` workflow runs on pushes to `main`, `dev-*`, `release/**` and tags, and on pull requests, not on each `task/...` branch push.
- Tests: the replay helpers read every integer of a fixture as `u64` and convert a size or a dimension to `usize` with a saturating conversion, so the replay tests run on 32-bit targets (the armv7 and i686 jobs no longer stop with "bad integer"). The data and the tolerances are unchanged.
- Tests: the gate and the platform run test the unpacked crate package, as a user gets it; tests of the repository itself (documents, version files, bibliography tool) are not in the package.

### Breaking changes

- Rust: `ricemath_qinfo::batch::batch_kernel` was `pub const fn batch_kernel() -> &'static str` and is now `pub fn batch_kernel() -> &'static str`. A call in a `const` context no longer compiles; a normal call is the same. The tag v0.1.2 is not in this clone, so this list compares with `py-v0.1.2` and with the section 0.1.2 below.

- Python: `wheels.yml` builds a source package (no built C library inside) and wheels for free-threaded Python 3.14t as `extra-` artifacts; the pyo3 module has the features `abi3` (default) and `free-threaded`.
- C: the release has archives for Windows on ARM64 and for the levels x86-64-v3 and x86-64-v4 (Linux and Windows); the normal archive stays baseline, and each archive is replayed against the baseline results.
- Python and R: 23 more functions of the C library (channel fidelities, realignment, Choi and superoperator forms, Stinespring and complementary channel, pure and I-concurrence, conditional entropy and mutual information, Gell-Mann form, Pauli and generalized amplitude damping channels, Hilbert-Schmidt and Jensen-Shannon distances, multi-part partial trace and permutation). Python also has the `_f32` forms. Each has a section and an example on its page.
- C#: the NuGet package `RiceMath.Qinfo` holds the C library for linux-x64, linux-arm64, osx-x64, osx-arm64 and win-x64. `.github/workflows/nuget.yml` builds it on real runners, replays the tests from the package on each platform and uploads the artifact `nuget-package`. It publishes nothing; `ricemath/ricemath-publish` does the upload. `csharp/pack.sh` packs, checks the package and replays against it; the gate runs it.
- Fortran and COBOL: both have a user page now (fortran/README.md, cobol/README.md). The COBOL tests now replay 23 more C functions (gate fidelity, Choi and superoperator, Stinespring, Gell-Mann, channels, entropies, realignment, multipartite) and the gate runs the Fortran and COBOL tests.
- Java: the binding has a page (java/README.md), and the gate now compiles it with warnings as errors and runs its tests, including 4 threads. A work buffer that the library calls too short now grows and the call is repeated.

New in this release (before 0.2.0, these parts were in no package registry):

- C library: a static and a shared library with a header file. Each function is there for `f64` and for `f32`. Errors come back in a struct that you own.
- Optional `simd` feature: runtime AVX2 batch kernels with scalar result bits. ARM64 uses NEON kernels, also without `std`. Other targets use scalar kernels without `std`.
- Rust batch functions (module batch): bloch_vector_batch and concurrence_pure_batch, with scalar lane kernels. They are in the Rust library only.
- Go package, Perl module, MATLAB and Octave files, and Excel add-in: the same 31 functions as the Rust crate.
- WebAssembly module with a JavaScript wrapper, built from the C library.

## Python 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

## Rust 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- New module `batch`: `bloch_vector_batch` and `concurrence_pure_batch` take slices and write a slice of results. Each lane has the same bits, or the same error, as the plain function. `batch_kernel` gives the name of the kernel. Errors of the slice lengths are of the type `BatchError`. The batch functions are in the Rust library only.
- No change to the other functions or their results.

## JavaScript 0.1.1 (2026-12-10)

First release of `@ricemath/qinfo` on npm.

- All 31 functions of the Rust crate, for JavaScript and TypeScript, with type definitions.
- The results are bit-for-bit the same as the Rust results.

## Python 0.1.1 (2026-12-12)

First release of `pyrmathqinfo` on PyPI.

- All 31 functions of the Rust crate, for Python.
- Wheels that you can install with `pip`.

## Rust 0.1.1 (2026-12-08)

- A new README that explains the library for users: install, example, function index, input rules and accuracy.

## Rust 0.1.0 (2026-12-08)

First release of `ricemath-qinfo` on crates.io.

- Works with `f32` and `f64`. Uses no unsafe code and no allocation. An optional `std` feature is available.
- States: `density_from_ket`, `purity`.
- Qubit pictures: `bloch_vector`, `density_from_bloch`, `pauli_expectation`.
- Noise: `qubit_channel_kraus`, `apply_kraus`, `depolarize`.
- Joining and cutting systems: `kron`, `partial_trace`.
- Entanglement: `concurrence`, `entanglement_of_formation`, `partial_transpose`, `negativity`, `log_negativity`.
- Closeness of states: `fidelity`, `trace_distance`, `bures_distance`.
- Eigenvalues: `hermitian_eigenvalues`, `hermitian_eigen`, `psd_sqrt`.
- Entropy: `shannon_entropy`, `von_neumann_entropy`, `renyi_entropy`, `relative_entropy`.
- Random states: `haar_state`, `haar_unitary`.
- Channel forms: `choi_from_kraus`, `superoperator_from_kraus`, `ptm_from_kraus`, `kraus_from_choi`.
- Licence: MIT or Apache 2.0, at your option.
- Accuracy: each function was compared with a high-precision calculation of a different kind.
