# Perl binding

## Status

`Math::RiceMath::Qinfo` version 0.1.0 is a source distribution under `perl/`.
It is not on CPAN and has not been published. It exposes 54 functions, each
with an f64 name and an `_f32` twin, over the local C library.

## Why this route

FFI::Platypus calls the C ABI without a second implementation of the mathematics.
It is the only runtime dependency (version 2.00 or newer); Perl 5.20 or newer
is required. Test2::V0 is a test dependency. The C library delegates to the
Rust core, including its input checks and libm operations. The fixture replay
checks both precisions against the Rust result bits, error codes and fields.
See [the C library](c-api.md) for native storage and status conventions.

## Setup

Build the shared C library from the repository root with Cargo, then use the
source binding directly (FFI::Platypus must already be installed):

```sh
cargo build --offline --locked --release -j 2 -p ricemath-qinfo-capi
export RICEMATH_QINFO_LIB="$PWD/target/release/libricemath_qinfo_capi.so"
perl -Iperl/lib perl/examples/example.pl
```

On macOS use `libricemath_qinfo_capi.dylib`. The loader first checks the file
named by `RICEMATH_QINFO_LIB`, then the repository's `target/release/` library.
If neither file exists it throws `Math::RiceMath::Qinfo::Error::LibraryNotFound`
with both locations in the message. Native loading happens on the first call.
For a local installation, run `perl Makefile.PL`, `make`, `make test` and
`make install` inside `perl/`, with the same library override set. The shared
library is built separately and is not bundled in the Perl tarball. The tests
that check repository documents and Rust replay need the source checkout and
result stream described below.

## API

Import names explicitly with `use Math::RiceMath::Qinfo qw(purity);`, or call
fully qualified functions. No names are exported by default.

Complex arrays are references to flat interleaved reals: `[re, im, re, im, ...]`.
Matrices use row-major order. A `d` by `d` complex matrix therefore needs
`2*d*d` Perl numbers, and a ket needs `2*d`. Real arrays have one number per
entry. Size and code arrays are integer array references. All output and work
arguments are array references that the caller sizes before calling, such as
`[(0) x (2*d*d)]`; the binding fills them in place. Work contents are scratch.
Do not alias mutable output/work buffers with each other or inputs. Outputs
are copied back only after a successful native call. Oversized output tails
are not a way to preserve earlier Perl values: output packing starts at zero.

The table lists every export. Both names have the same argument order.
Bare names in the argument column denote Perl scalars or array references,
without C pointer/length pairs. `out`, `work`, `values`, and `vectors` are
caller-sized arrays. Success returns `1` unless the result column says otherwise.
Single precision packs inputs as f32 and widens output values to Perl numbers.
Entropies and entanglement of formation are in bits.

| f64 function | f32 function | Arguments in order | Result / effect |
|---|---|---|---|
| `bloch_vector` | `bloch_vector_f32` | `rho` | Three-real array reference. The three Bloch coordinates of a qubit matrix. |
| `density_from_bloch` | `density_from_bloch_f32` | `r, out` | Returns 1. The qubit matrix of the three Bloch coordinates in the array reference `$r`. |
| `pauli_expectation` | `pauli_expectation_f32` | `paulis, rho` | Scalar. The expectation of a Pauli string; the codes are 0 (I), 1 (X), 2 (Y) and 3 (Z). |
| `gell_mann_vector` | `gell_mann_vector_f32` | `d, rho, out` | Returns 1. The generalized Bloch coordinates of a `$d` by `$d` matrix, `$d * $d - 1` reals. |
| `density_from_gell_mann` | `density_from_gell_mann_f32` | `d, r, out` | Returns 1. The matrix of the generalized Bloch coordinates `$r`. |
| `pauli_channel_kraus` | `pauli_channel_kraus_f32` | `px, py, pz, out` | Integer count/dimension. The Kraus operators of a Pauli channel; returns the operator count. |
| `generalized_amplitude_damping_kraus` | `generalized_amplitude_damping_kraus_f32` | `gamma, p, out` | Integer count/dimension. The Kraus operators of generalized amplitude damping; returns the operator count. |
| `qubit_channel_kraus` | `qubit_channel_kraus_f32` | `channel, p, out` | Integer count/dimension. The Kraus operators of a named qubit channel (code 0 to 5); returns the operator count. |
| `apply_kraus` | `apply_kraus_f32` | `d, kraus, rho, out, work` | Returns 1. The output matrix of a Kraus channel. |
| `depolarize` | `depolarize_f32` | `d, p, rho, out` | Returns 1. The matrix after depolarizing noise. |
| `process_fidelity` | `process_fidelity_f32` | `d, kraus, target` | Scalar. The process fidelity of a channel and a target matrix. |
| `average_gate_fidelity` | `average_gate_fidelity_f32` | `d, kraus, target` | Scalar. The average gate fidelity of a channel and a target matrix. |
| `kron` | `kron_f32` | `da, a, db, b, out` | Returns 1. The Kronecker product of two matrices. |
| `partial_trace` | `partial_trace_f32` | `da, db, keep, rho, out` | Returns 1. The partial trace; `$keep` is 0 (keep A) or 1 (keep B). |
| `partial_trace_multi` | `partial_trace_multi_f32` | `dims, keep, rho, out` | Integer count/dimension. The partial trace of several subsystems; `$keep` has one 0 or 1 for each subsystem. It returns the dimension of the result. |
| `permute_subsystems` | `permute_subsystems_f32` | `dims, perm, rho, out` | Returns 1. The matrix with its subsystems in a new order. |
| `hermitian_eigenvalues` | `hermitian_eigenvalues_f32` | `d, a, values, work` | Returns 1. The eigenvalues of a Hermitian matrix, ascending. |
| `hermitian_eigen` | `hermitian_eigen_f32` | `d, a, values, vectors, work` | Returns 1. The eigenvalues and the eigenvectors (columns) of a Hermitian matrix. |
| `psd_sqrt` | `psd_sqrt_f32` | `d, a, out, work` | Returns 1. The square root of a positive semidefinite matrix. |
| `concurrence_pure` | `concurrence_pure_f32` | `psi` | Scalar. The concurrence of a pure two-qubit state. |
| `i_concurrence` | `i_concurrence_f32` | `da, db, psi` | Scalar. The I-concurrence of a pure bipartite state. |
| `concurrence` | `concurrence_f32` | `rho, work` | Scalar. The concurrence of a two-qubit matrix. |
| `entanglement_of_formation` | `entanglement_of_formation_f32` | `rho, work` | Scalar. The entanglement of formation of a two-qubit matrix. |
| `shannon_entropy` | `shannon_entropy_f32` | `p` | Scalar. The Shannon entropy of a probability list. |
| `von_neumann_entropy` | `von_neumann_entropy_f32` | `d, rho, work` | Scalar. The von Neumann entropy of a matrix. |
| `renyi_entropy` | `renyi_entropy_f32` | `d, alpha, rho, work` | Scalar. The Renyi entropy of a matrix. |
| `relative_entropy` | `relative_entropy_f32` | `d, rho, sigma, work` | Scalar. The relative entropy of two matrices. |
| `conditional_entropy` | `conditional_entropy_f32` | `da, db, rho, work` | Scalar. The conditional entropy of a bipartite matrix. |
| `mutual_information` | `mutual_information_f32` | `da, db, rho, work` | Scalar. The mutual information of a bipartite matrix. |
| `fidelity` | `fidelity_f32` | `d, rho, sigma, work` | Scalar. The squared Uhlmann fidelity of two matrices. |
| `trace_distance` | `trace_distance_f32` | `d, rho, sigma, work` | Scalar. The trace distance of two matrices. |
| `bures_distance` | `bures_distance_f32` | `d, rho, sigma, work` | Scalar. The Bures distance of two matrices. |
| `hilbert_schmidt_distance` | `hilbert_schmidt_distance_f32` | `d, rho, sigma` | Scalar. The Hilbert-Schmidt distance of two matrices. |
| `jensen_shannon_divergence` | `jensen_shannon_divergence_f32` | `d, rho, sigma, work` | Scalar. The quantum Jensen-Shannon divergence of two matrices, in bits. |
| `haar_state` | `haar_state_f32` | `d, normals, out` | Returns 1. A Haar random state from `2 * $d` normal samples. |
| `haar_unitary` | `haar_unitary_f32` | `d, normals, out` | Returns 1. A Haar random unitary from `2 * $d * $d` normal samples. |
| `partial_transpose` | `partial_transpose_f32` | `da, db, which, rho, out` | Returns 1. The partial transpose; `$which` is 0 (A) or 1 (B). |
| `negativity` | `negativity_f32` | `da, db, rho, work` | Scalar. The negativity of a bipartite matrix. |
| `log_negativity` | `log_negativity_f32` | `da, db, rho, work` | Scalar. The logarithmic negativity of a bipartite matrix, in bits. |
| `realign` | `realign_f32` | `da, db, rho, out` | Returns 1. The realigned matrix of a bipartite matrix. |
| `ccnr_norm` | `ccnr_norm_f32` | `da, db, rho, work` | Scalar. The CCNR norm of a bipartite matrix. |
| `superoperator_from_choi` | `superoperator_from_choi_f32` | `d, choi, out` | Returns 1. The superoperator of a Choi matrix. |
| `choi_from_superoperator` | `choi_from_superoperator_f32` | `d, superop, out` | Returns 1. The Choi matrix of a superoperator. |
| `trace_preserving_defect` | `trace_preserving_defect_f32` | `d, choi` | Scalar. The distance of a Choi matrix from trace preservation. |
| `unital_defect` | `unital_defect_f32` | `d, choi` | Scalar. The distance of a Choi matrix from unitality. |
| `choi_from_kraus` | `choi_from_kraus_f32` | `d, kraus, out` | Returns 1. The Choi matrix of Kraus operators. |
| `superoperator_from_kraus` | `superoperator_from_kraus_f32` | `d, kraus, out` | Returns 1. The superoperator of Kraus operators. |
| `ptm_from_kraus` | `ptm_from_kraus_f32` | `n_qubits, kraus, out, work` | Returns 1. The Pauli transfer matrix of Kraus operators, as reals. |
| `kraus_from_choi` | `kraus_from_choi_f32` | `d, choi, out, work` | Integer count/dimension. The Kraus operators of a Choi matrix; returns the operator count. |
| `stinespring_from_kraus` | `stinespring_from_kraus_f32` | `d, kraus, out` | Integer count/dimension. The Stinespring isometry of Kraus operators; returns the operator count. |
| `kraus_from_stinespring` | `kraus_from_stinespring_f32` | `d, n, v, out` | Returns 1. The Kraus operators of a Stinespring isometry of `$n` blocks. |
| `complementary_channel` | `complementary_channel_f32` | `d, kraus, rho, out, work` | Integer count/dimension. The output matrix of the complementary channel; returns its dimension. |
| `density_from_ket` | `density_from_ket_f32` | `d, ket, out` | Returns 1. The outer product of a ket with its conjugate transpose. |
| `purity` | `purity_f32` | `d, rho` | Scalar. The purity `tr(rho^2)` of a matrix. |

For dimensions, `1 <= d <= 64`; bipartite basis index is `i*db + k`.
Partial trace `keep` is 0 for A or 1 for B; partial transpose `which` uses
the same codes. `partial_trace_multi` takes one 0/1 per subsystem in `keep`
(1 retains it); `perm` lists subsystem indices in their new order.
Pauli codes are 0=I, 1=X, 2=Y, 3=Z, with the first qubit most significant.
`pauli_expectation` takes an integer array, such as `[1, 3]`, for XZ.
Qubit channel codes are 0=bit flip, 1=phase flip, 2=bit-phase flip,
3=depolarizing, 4=amplitude damping, 5=phase damping.
Kraus inputs are consecutive row-major `d*d` complex blocks; use the returned
count to select the populated blocks from a capacity-sized output before reuse.
Haar samples are caller-supplied standard normals, with no internal RNG.
The library does not check unit trace, ket normalization, Bloch radius, or
Kraus completeness. See [the input rules](../README.md#errors-and-input-rules).

Buffer capacities below count **complex entries**, except where marked real;
multiply complex counts by two when sizing Perl arrays. Let `N=da*db`,
`n` be the number of Kraus operators.

| Calls | Output / work capacity |
|---|---|
| `density_from_ket`, `density_from_bloch`, `density_from_gell_mann`, `depolarize` | `out: d²` (Bloch d=2) |
| `bloch_vector`, `gell_mann_vector` | returned 3 reals; Gell-Mann `out: d²-1` reals |
| `hermitian_eigenvalues`, `hermitian_eigen` | `values: d` reals; `vectors: d²` when present; `work: d²` |
| `psd_sqrt` | `out: d²; work: 2d²` |
| `kron` | `out: N²` |
| `partial_trace`, `partial_trace_multi` | `out: retained dimension squared` |
| `permute_subsystems`, `partial_transpose` | `out: full dimension squared` |
| `negativity`, `log_negativity` | `work: 2N²` |
| `realign`, `ccnr_norm` | realign `out: N²`; CCNR `work: N² + 2da⁴` |
| `concurrence`, `entanglement_of_formation` | `rho: 16; work: 64` |
| `von_neumann_entropy`, `renyi_entropy` | `work: d²` |
| `relative_entropy` | `work: 3d²` |
| `conditional_entropy`, `mutual_information` | `work: 3N²` |
| `fidelity`, `bures_distance` | `work: 4d²` |
| `trace_distance`, `jensen_shannon_divergence` | `work: 2d²` |
| `qubit_channel_kraus`, `pauli_channel_kraus`, `generalized_amplitude_damping_kraus` | reserve `out: 16` (four qubit operators) |
| `apply_kraus` | `out, work: d²` each |
| `choi_from_kraus`, `superoperator_from_kraus`, `superoperator_from_choi`, `choi_from_superoperator` | `out: d⁴`; `d² <= 64` |
| `ptm_from_kraus` | `d=2^n_qubits`; `out: d⁴` reals; `work: 3d²`; 1 to 3 qubits |
| `kraus_from_choi` | `out: d⁴; work: 2d⁴`; `d² <= 64` |
| `stinespring_from_kraus`, `kraus_from_stinespring` | `out: nd²` |
| `complementary_channel` | `out: n²; work: nd²` |
| `haar_state`, `haar_unitary` | normals: `2d` or `2d²` reals; out: `d` or `d²` |

## Errors

Use `eval` and test the captured object's `->isa`, as the example does.
The base class is `Math::RiceMath::Qinfo::Error`; native subclasses are
`InvalidInput`, `NoValue`, `NullPointer`, `Panic`, and `UnknownError` under
that namespace. Missing library files throw `LibraryNotFound`. A wrong
argument count croaks with the expected usage.

Native error accessors are `status`, `kind`, `kind_name`, `field`, `reason`,
`position`, and `set`. `status` encodes `kind + 256*(position+1)` for a named
argument; `position` is the zero-based C argument position, counting pointers
and lengths, or undef when absent. `kind` is 1 through 5 in the subclass order
above, and `kind_name` is its lowercase C name (`invalid_input`, `no_value`,
`null_pointer`, `panic`, `unknown_error`). Stringification gives kind, field
and reason. Numeric detail accessors `expected`, `found`, `index`,
`expected_value`, and `found_value` exist only when marked by the `set` mask;
currently the core leaves it zero, so these values are undef. Library loading
errors carry `kind_name` and `reason` rather than a native detail record.

## Lint and tests

Run `tools/gate.sh` from the repository root. Its Perl steps syntax-check
all modules, scripts and tests with `perl -c`; check module POD with
`podchecker -warnings -warnings`; run perlcritic at severity 3 using
`perl/.perlcriticrc`; require perltidy output with `perl/.perltidyrc` to match
each file; and run `prove -I perl/lib -r perl/t` with the C library and Rust
fixture result stream. Optional tools or Perl dependencies that are absent
are reported as skipped. Tests use Test2::V0, not pytest.
A lint exception has the exact form
`## no critic (Policy::Name) -- reason` and applies to the smallest scope.

To run the tests after building the C library:

```sh
mkdir -p target/perl
cargo run --offline --locked -j 2 --quiet -p ricemath-qinfo-wasm --example fixture_results > target/perl/fixture_results.tsv
export RICEMATH_QINFO_RESULTS="$PWD/target/perl/fixture_results.tsv"
prove -I perl/lib -r perl/t
```

`perl/t/20-docs.t` runs the example and compares each output line with the
marked block below, checks the Perl source block byte for byte, and checks
all exported names. A mismatch identifies its output line number.
`perl/t/21-dist.t` copies the distribution into a temporary directory outside
the checkout, runs `perl Makefile.PL`, `make distcheck`, and `make dist`, and
checks the archive includes the example and new tests. It skips with a reason
when make is absent, limits command execution to 50 seconds, and cleans its
temporary directory. It leaves no build products in the checkout.

## Example

The script makes a pure qubit, measures purity, fully depolarizes it, measures
its entropy and Bloch vector, and catches an invalid dimension. Run it with
`perl -Iperl/lib perl/examples/example.pl` and the library override from Setup.

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Carp                  qw(croak);
use Math::RiceMath::Qinfo qw(density_from_ket purity depolarize von_neumann_entropy bloch_vector);

my $rho = [ (0) x 8 ];
density_from_ket( 2, [ 1, 0, 0, 0 ], $rho );
printf "pure state purity: %.6g\n", purity( 2, $rho );
my $mixed = [ (0) x 8 ];
depolarize( 2, 1, $rho, $mixed );
printf "mixed state entropy (bits): %.6g\n",         von_neumann_entropy( 2, $mixed, [ (0) x 8 ] );
printf "mixed state Bloch vector: %.6g %.6g %.6g\n", @{ bloch_vector($mixed) };

eval { purity( 0, [] ); 1 } or do {
    my $error = $@;
    croak $error if !ref $error || !$error->isa('Math::RiceMath::Qinfo::Error::InvalidInput');
    printf "caught error: %s field=%s\n", $error->kind_name, $error->field;
};
```

<!-- expected output of perl/examples/example.pl -->
```text
pure state purity: 1
mixed state entropy (bits): 1
mixed state Bloch vector: 0 0 0
caught error: invalid_input field=d
```
