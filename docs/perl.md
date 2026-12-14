# Math::RiceMath::Qinfo, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-qinfo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-qinfo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-qinfo/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-qinfo/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#vb)

ricemath-qinfo is a library of ready-made calculations about quantum information. Quantum information is the science of storing and moving data in very small physical systems, such as a single atom or a particle of light. A person who builds or tests such a system needs numbers that say what state it is in, how much noise hurts it, and how strongly its parts are linked. This library gives those numbers. Students, researchers and engineers use it, and so do programmers who write tools for them. For example, you can give the library the description of two atoms and ask how strongly they are linked. The library gives you one number between 0 and 1. The library does not make random numbers and does not use a network. You give it plain lists of numbers, and it gives you plain numbers back.


`Math::RiceMath::Qinfo` 0.1.1 provides 54 functions and their single precision twins.
The source is in this repository. It is not on CPAN.

## Install

Use Perl 5.20 or newer and FFI::Platypus 2.00 or newer.
Use Cargo to build the C library on Linux or macOS.
On Windows, use the Windows Subsystem for Linux with these Linux steps.
Test2::V0 is needed only to run tests.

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
library is built separately and is not bundled in the Perl tarball. Tests of repository documents and Rust results need the source checkout.
The commands are in [Technical notes](#technical-notes).


Import selected names with `use Math::RiceMath::Qinfo qw(purity);`.
Or use `use Math::RiceMath::Qinfo ();` and the full names below.
No names are exported by default.

## Quick start

This program makes a pure qubit, adds noise, and catches an invalid dimension.
Run Perl programs with `perl -Iperl/lib program.pl` from the repository root.
Keep `RICEMATH_QINFO_LIB` set as in Install.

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

```text
pure state purity: 1
mixed state entropy (bits): 1
mixed state Bloch vector: 0 0 0
caught error: invalid_input field=d
```

This second program catches an exception object with `eval`.
It saves `$@` before another call can replace it.

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

eval { Math::RiceMath::Qinfo::purity(0, []); 1 } or do {
    my $error = $@;
    die $error unless ref($error) && $error->isa('Math::RiceMath::Qinfo::Error');
    print ref($error), "\n";
    print $error->kind_name, " field=", $error->field, "\n";
};
```

```text
Math::RiceMath::Qinfo::Error::InvalidInput
invalid_input field=d
```

## Functions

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
| [`bloch_vector`](#bloch_vector) | `bloch_vector_f32` | `rho` | Three-real array reference. The three Bloch coordinates of a qubit matrix. |
| [`density_from_bloch`](#density_from_bloch) | `density_from_bloch_f32` | `r, out` | Returns 1. The qubit matrix of the three Bloch coordinates in the array reference `$r`. |
| [`pauli_expectation`](#pauli_expectation) | `pauli_expectation_f32` | `paulis, rho` | Scalar. The expectation of a Pauli string; the codes are 0 (I), 1 (X), 2 (Y) and 3 (Z). |
| [`gell_mann_vector`](#gell_mann_vector) | `gell_mann_vector_f32` | `d, rho, out` | Returns 1. The generalized Bloch coordinates of a `$d` by `$d` matrix, `$d * $d - 1` reals. |
| [`density_from_gell_mann`](#density_from_gell_mann) | `density_from_gell_mann_f32` | `d, r, out` | Returns 1. The matrix of the generalized Bloch coordinates `$r`. |
| [`pauli_channel_kraus`](#pauli_channel_kraus) | `pauli_channel_kraus_f32` | `px, py, pz, out` | Integer count/dimension. The Kraus operators of a Pauli channel; returns the operator count. |
| [`generalized_amplitude_damping_kraus`](#generalized_amplitude_damping_kraus) | `generalized_amplitude_damping_kraus_f32` | `gamma, p, out` | Integer count/dimension. The Kraus operators of generalized amplitude damping; returns the operator count. |
| [`qubit_channel_kraus`](#qubit_channel_kraus) | `qubit_channel_kraus_f32` | `channel, p, out` | Integer count/dimension. The Kraus operators of a named qubit channel (code 0 to 5); returns the operator count. |
| [`apply_kraus`](#apply_kraus) | `apply_kraus_f32` | `d, kraus, rho, out, work` | Returns 1. The output matrix of a Kraus channel. |
| [`depolarize`](#depolarize) | `depolarize_f32` | `d, p, rho, out` | Returns 1. The matrix after depolarizing noise. |
| [`process_fidelity`](#process_fidelity) | `process_fidelity_f32` | `d, kraus, target` | Scalar. The process fidelity of a channel and a target matrix. |
| [`average_gate_fidelity`](#average_gate_fidelity) | `average_gate_fidelity_f32` | `d, kraus, target` | Scalar. The average gate fidelity of a channel and a target matrix. |
| [`kron`](#kron) | `kron_f32` | `da, a, db, b, out` | Returns 1. The Kronecker product of two matrices. |
| [`partial_trace`](#partial_trace) | `partial_trace_f32` | `da, db, keep, rho, out` | Returns 1. The partial trace; `$keep` is 0 (keep A) or 1 (keep B). |
| [`partial_trace_multi`](#partial_trace_multi) | `partial_trace_multi_f32` | `dims, keep, rho, out` | Integer count/dimension. The partial trace of several subsystems; `$keep` has one 0 or 1 for each subsystem. It returns the dimension of the result. |
| [`permute_subsystems`](#permute_subsystems) | `permute_subsystems_f32` | `dims, perm, rho, out` | Returns 1. The matrix with its subsystems in a new order. |
| [`hermitian_eigenvalues`](#hermitian_eigenvalues) | `hermitian_eigenvalues_f32` | `d, a, values, work` | Returns 1. The eigenvalues of a Hermitian matrix, ascending. |
| [`hermitian_eigen`](#hermitian_eigen) | `hermitian_eigen_f32` | `d, a, values, vectors, work` | Returns 1. The eigenvalues and the eigenvectors (columns) of a Hermitian matrix. |
| [`psd_sqrt`](#psd_sqrt) | `psd_sqrt_f32` | `d, a, out, work` | Returns 1. The square root of a positive semidefinite matrix. |
| [`concurrence_pure`](#concurrence_pure) | `concurrence_pure_f32` | `psi` | Scalar. The concurrence of a pure two-qubit state. |
| [`i_concurrence`](#i_concurrence) | `i_concurrence_f32` | `da, db, psi` | Scalar. The I-concurrence of a pure bipartite state. |
| [`concurrence`](#concurrence) | `concurrence_f32` | `rho, work` | Scalar. The concurrence of a two-qubit matrix. |
| [`entanglement_of_formation`](#entanglement_of_formation) | `entanglement_of_formation_f32` | `rho, work` | Scalar. The entanglement of formation of a two-qubit matrix. |
| [`shannon_entropy`](#shannon_entropy) | `shannon_entropy_f32` | `p` | Scalar. The Shannon entropy of a probability list. |
| [`von_neumann_entropy`](#von_neumann_entropy) | `von_neumann_entropy_f32` | `d, rho, work` | Scalar. The von Neumann entropy of a matrix. |
| [`renyi_entropy`](#renyi_entropy) | `renyi_entropy_f32` | `d, alpha, rho, work` | Scalar. The Renyi entropy of a matrix. |
| [`relative_entropy`](#relative_entropy) | `relative_entropy_f32` | `d, rho, sigma, work` | Scalar. The relative entropy of two matrices. |
| [`conditional_entropy`](#conditional_entropy) | `conditional_entropy_f32` | `da, db, rho, work` | Scalar. The conditional entropy of a bipartite matrix. |
| [`mutual_information`](#mutual_information) | `mutual_information_f32` | `da, db, rho, work` | Scalar. The mutual information of a bipartite matrix. |
| [`fidelity`](#fidelity) | `fidelity_f32` | `d, rho, sigma, work` | Scalar. The squared Uhlmann fidelity of two matrices. |
| [`trace_distance`](#trace_distance) | `trace_distance_f32` | `d, rho, sigma, work` | Scalar. The trace distance of two matrices. |
| [`bures_distance`](#bures_distance) | `bures_distance_f32` | `d, rho, sigma, work` | Scalar. The Bures distance of two matrices. |
| [`hilbert_schmidt_distance`](#hilbert_schmidt_distance) | `hilbert_schmidt_distance_f32` | `d, rho, sigma` | Scalar. The Hilbert-Schmidt distance of two matrices. |
| [`jensen_shannon_divergence`](#jensen_shannon_divergence) | `jensen_shannon_divergence_f32` | `d, rho, sigma, work` | Scalar. The quantum Jensen-Shannon divergence of two matrices, in bits. |
| [`haar_state`](#haar_state) | `haar_state_f32` | `d, normals, out` | Returns 1. A Haar random state from `2 * $d` normal samples. |
| [`haar_unitary`](#haar_unitary) | `haar_unitary_f32` | `d, normals, out` | Returns 1. A Haar random unitary from `2 * $d * $d` normal samples. |
| [`partial_transpose`](#partial_transpose) | `partial_transpose_f32` | `da, db, which, rho, out` | Returns 1. The partial transpose; `$which` is 0 (A) or 1 (B). |
| [`negativity`](#negativity) | `negativity_f32` | `da, db, rho, work` | Scalar. The negativity of a bipartite matrix. |
| [`log_negativity`](#log_negativity) | `log_negativity_f32` | `da, db, rho, work` | Scalar. The logarithmic negativity of a bipartite matrix, in bits. |
| [`realign`](#realign) | `realign_f32` | `da, db, rho, out` | Returns 1. The realigned matrix of a bipartite matrix. |
| [`ccnr_norm`](#ccnr_norm) | `ccnr_norm_f32` | `da, db, rho, work` | Scalar. The CCNR norm of a bipartite matrix. |
| [`superoperator_from_choi`](#superoperator_from_choi) | `superoperator_from_choi_f32` | `d, choi, out` | Returns 1. The superoperator of a Choi matrix. |
| [`choi_from_superoperator`](#choi_from_superoperator) | `choi_from_superoperator_f32` | `d, superop, out` | Returns 1. The Choi matrix of a superoperator. |
| [`trace_preserving_defect`](#trace_preserving_defect) | `trace_preserving_defect_f32` | `d, choi` | Scalar. The distance of a Choi matrix from trace preservation. |
| [`unital_defect`](#unital_defect) | `unital_defect_f32` | `d, choi` | Scalar. The distance of a Choi matrix from unitality. |
| [`choi_from_kraus`](#choi_from_kraus) | `choi_from_kraus_f32` | `d, kraus, out` | Returns 1. The Choi matrix of Kraus operators. |
| [`superoperator_from_kraus`](#superoperator_from_kraus) | `superoperator_from_kraus_f32` | `d, kraus, out` | Returns 1. The superoperator of Kraus operators. |
| [`ptm_from_kraus`](#ptm_from_kraus) | `ptm_from_kraus_f32` | `n_qubits, kraus, out, work` | Returns 1. The Pauli transfer matrix of Kraus operators, as reals. |
| [`kraus_from_choi`](#kraus_from_choi) | `kraus_from_choi_f32` | `d, choi, out, work` | Integer count/dimension. The Kraus operators of a Choi matrix; returns the operator count. |
| [`stinespring_from_kraus`](#stinespring_from_kraus) | `stinespring_from_kraus_f32` | `d, kraus, out` | Integer count/dimension. The Stinespring isometry of Kraus operators; returns the operator count. |
| [`kraus_from_stinespring`](#kraus_from_stinespring) | `kraus_from_stinespring_f32` | `d, n, v, out` | Returns 1. The Kraus operators of a Stinespring isometry of `$n` blocks. |
| [`complementary_channel`](#complementary_channel) | `complementary_channel_f32` | `d, kraus, rho, out, work` | Integer count/dimension. The output matrix of the complementary channel; returns its dimension. |
| [`density_from_ket`](#density_from_ket) | `density_from_ket_f32` | `d, ket, out` | Returns 1. The outer product of a ket with its conjugate transpose. |
| [`purity`](#purity) | `purity_f32` | `d, rho` | Scalar. The purity `tr(rho^2)` of a matrix. |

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
Kraus completeness. Make physical states with trace 1 and nonnegative eigenvalues.
Normalize kets before you use them as states.
For a physical channel, the sum of conjugate-transpose(K) times K must be the identity.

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


All input values have no physical unit unless the table says otherwise.
Buffer lengths count Perl numbers in each function table.
A complex entry uses two Perl numbers.
`n` is the number of Kraus operators.
The `_f32` call in each section has the same arguments and limits.
It rounds inputs to single precision and returns Perl numbers.
Each example uses the full function name. Its printed result also holds for its `_f32` call.

- **Quantum system:** a very small object, such as an atom, that follows the rules of quantum physics.
- **Qubit:** the smallest quantum system. It is the quantum form of a bit and has two basic states.
- **State:** the full description of a system at one moment.
- **Ket:** a list of complex numbers that describes a pure state.
- **Pure state:** a state that you know exactly. A state that you know only in part is a mixed state.
- **Density matrix:** a square table of complex numbers that describes any state, pure or mixed.
- **Complex number:** a number with two parts, a real part and an imaginary part.
- **Row-major:** a way to store a table in one list. The list holds the first row, then the second row, and so on.
- **Dimension:** the size of one side of a state table. One qubit has dimension 2. Two qubits have dimension 4.
- **MAX_DIM:** the largest dimension that the library accepts. It is 64.
- **Hermitian:** a table that is equal to its own conjugate transpose. All density matrices are Hermitian.
- **Positive semidefinite:** a Hermitian table with no negative eigenvalue. All density matrices have this property.
- **Trace:** the sum of the numbers on the main diagonal of a table. A density matrix has trace 1.
- **Eigenvalue:** a number that a table gives when it acts on one of its special directions. The special direction is the eigenvector.
- **Cutoff:** a very small limit. An eigenvalue that is smaller than the cutoff counts as zero. This hides rounding errors.
- **Pauli matrices:** the four basic 2 by 2 tables I, X, Y and Z. A Pauli string is a list of them, one for each qubit.
- **Bloch vector:** three real numbers that show the state of one qubit as a point in a ball.
- **Subsystem:** one part of a system that has two or more parts. The parts are called A and B.
- **Channel:** a process that changes a state. Noise is one kind of channel.
- **Kraus operators:** a list of small tables that together describe a channel.
- **Choi matrix:** one big table that holds a whole channel.
- **Superoperator:** a table that turns the density matrix of the input into the density matrix of the output.
- **Pauli transfer matrix:** a table of real numbers that shows what a channel does to the Pauli matrices.
- **Entanglement:** a link between two parts of a system. It is stronger than any link that ordinary physics can make.
- **Entropy:** a number that measures how mixed or how uncertain a state is. Here it is counted in bits.
- **Fidelity:** a number that says how much two states look alike. 1 means they are equal.
- **Haar random:** random in the fairest way. No state or basis is more likely than another.
- **Work space:** an empty list that you give to a function. The function uses it for its own steps.
- **f32 and f64:** two sizes of decimal number. f64 is more exact than f32.


### bloch_vector

**In plain words:** Tells you where the state of one qubit sits in the Bloch ball. You need it when you want to see a qubit state as three simple numbers.

**Call:** `Math::RiceMath::Qinfo::bloch_vector($rho)`.
Single precision: `bloch_vector_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$rho` | array reference (complex) | none | the density matrix of one qubit, 4 complex numbers, row-major, without units. All numbers must be finite. The table must be Hermitian. | the density matrix of one qubit, 4 complex numbers, row-major, without units. All numbers must be finite. The table must be Hermitian. |

**Result:** Returns an array reference `[x, y, z]` of Perl numbers. Three real numbers (x, y, z), without units. For a normal state each one is between -1 and 1. Unit: none.

**Errors:** `Math::RiceMath::Qinfo::Error::InvalidInput`: `rho` does not have 4 entries, an entry is not a finite number, or the table is not Hermitian. Correct the named input or increase the buffer capacity.
Library loading and call errors are described in [Errors](#errors).

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

my $rho = [1, 0, 0, 0, 0, 0, 0, 0];
my $result = Math::RiceMath::Qinfo::bloch_vector($rho);
print join(" ", map { sprintf "%.6g", $_ } @{$result}), "\n";
```

```text
0 0 1
```

**Method:** It reads the Pauli X, Y and Z values straight from the entries of the table.

### density_from_bloch

**In plain words:** Builds the density matrix of one qubit from its three Bloch numbers. You need it when you start from a point in the Bloch ball.

**Call:** `Math::RiceMath::Qinfo::density_from_bloch($r, $out)`.
Single precision: `density_from_bloch_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$r` | array reference (3 real numbers) | none | three finite real numbers (x, y, z), without units. A normal state has a length of at most 1, but the function does not check this. | three finite real numbers (x, y, z), without units. A normal state has a length of at most 1, but the function does not check this. |
| `$out` | array reference (complex, mutable) | none | Output buffer. | At least `8` Perl numbers. |

**Result:** Returns integer `1` on success. The 4 entries of the 2 by 2 density matrix, written into `out`, row-major. Unit: none.

**Errors:** `Math::RiceMath::Qinfo::Error::InvalidInput`: A number of `r` is not finite, or `out` has fewer than 4 entries. Correct the named input or increase the buffer capacity.
Library loading and call errors are described in [Errors](#errors).

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

my $r = [0, 0, 1];
my $out = [(0) x 8];
Math::RiceMath::Qinfo::density_from_bloch($r, $out);
print join(" ", map { sprintf "%.6g", $_ } @{$out}), "\n";
```

```text
1 0 0 -0 0 0 0 0
```

**Method:** It adds the identity and x, y and z times the Pauli matrices, and halves the sum.

### pauli_expectation

**In plain words:** Tells you the average result of a Pauli measurement on a state. You need it when you measure X, Y or Z on each qubit and want the mean value.

**Call:** `Math::RiceMath::Qinfo::pauli_expectation($paulis, $rho)`.
Single precision: `pauli_expectation_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$paulis` | array reference (integer code) | none | a list of 1 to 6 Pauli letters (I, X, Y or Z), one for each qubit. The first letter acts on the first qubit. | 1 to 6 codes: 0 I, 1 X, 2 Y, 3 Z. First qubit is most significant. |
| `$rho` | array reference (complex) | none | the density matrix, with 2 to the power of the list length on each side, row-major, finite and Hermitian, without units. | the density matrix, with 2 to the power of the list length on each side, row-major, finite and Hermitian, without units. |

**Result:** Returns a Perl number. One real number, without units. For a normal state it is between -1 and 1. Unit: none.

**Errors:** `Math::RiceMath::Qinfo::Error::InvalidInput`: The list of Pauli letters is empty or longer than 6, or `rho` has the wrong size, has an entry that is not finite, or is not Hermitian. Correct the named input or increase the buffer capacity.
Library loading and call errors are described in [Errors](#errors).

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

my $paulis = [3];
my $rho = [1, 0, 0, 0, 0, 0, 0, 0];
my $result = Math::RiceMath::Qinfo::pauli_expectation($paulis, $rho);
printf "%.6g\n", $result;
```

```text
1
```

**Method:** It sums the matching entries of `rho` with their signs, and it never builds the big Pauli table.

### gell_mann_vector

**In plain words:** Tells you the coordinates of a state that has more than two levels. It does for a bigger system what the Bloch vector does for a qubit. This function is in the module `bloch`.

**Call:** `Math::RiceMath::Qinfo::gell_mann_vector($d, $rho, $out)`.
Single precision: `gell_mann_vector_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$d` | integer | none | the dimension, from 2 to 64. | the dimension, from 2 to 64. |
| `$rho` | array reference (complex) | none | the density matrix, `d` times `d` complex numbers, row-major, finite and Hermitian, without units. | the density matrix, `d` times `d` complex numbers, row-major, finite and Hermitian, without units. |
| `$out` | array reference (real, mutable) | none | Output buffer. | At least `d*d-1` Perl numbers. |

**Result:** Returns integer `1` on success. `d*d-1` real numbers, written into `out`. For `d` = 2 they are the three Bloch numbers. Unit: none.

**Errors:** `Math::RiceMath::Qinfo::Error::InvalidInput`: `d` is outside 2 to 64, `rho` has the wrong size, has an entry that is not finite, or is not Hermitian, or `out` is too short. Correct the named input or increase the buffer capacity.
Library loading and call errors are described in [Errors](#errors).

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

my $d = 2;
my $rho = [1, 0, 0, 0, 0, 0, 0, 0];
my $out = [(0) x 3];
Math::RiceMath::Qinfo::gell_mann_vector($d, $rho, $out);
print join(" ", map { sprintf "%.6g", $_ } @{$out}), "\n";
```

```text
0 0 1
```

**Method:** It takes the trace of `rho` times each of the Gell-Mann matrices.

### density_from_gell_mann

**In plain words:** Builds a density matrix back from the coordinates of `gell_mann_vector`. You need it to return from the coordinates to the table. This function is in the module `bloch`.

**Call:** `Math::RiceMath::Qinfo::density_from_gell_mann($d, $r, $out)`.
Single precision: `density_from_gell_mann_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$d` | integer | none | the dimension, from 2 to 64. | the dimension, from 2 to 64. |
| `$r` | array reference (real) | none | `d*d-1` finite real numbers, without units. | `d*d-1` finite real numbers, without units. |
| `$out` | array reference (complex, mutable) | none | Output buffer. | At least `2*d*d` Perl numbers. |

**Result:** Returns integer `1` on success. The density matrix with trace 1, written into `out`, row-major. Unit: none.

**Errors:** `Math::RiceMath::Qinfo::Error::InvalidInput`: `d` is outside 2 to 64, `r` has the wrong length or an entry that is not finite, or `out` is too short. Correct the named input or increase the buffer capacity.
Library loading and call errors are described in [Errors](#errors).

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

my $d = 2;
my $r = [0, 0, 1];
my $out = [(0) x 8];
Math::RiceMath::Qinfo::density_from_gell_mann($d, $r, $out);
print join(" ", map { sprintf "%.6g", $_ } @{$out}), "\n";
```

```text
1 0 0 -0 0 0 0 0
```

**Method:** It adds the identity divided by `d` and each coordinate times its Gell-Mann matrix, halved.

### pauli_channel_kraus

**In plain words:** Gives you the Kraus operators of noise that flips a qubit by X, Y or Z with chances that you choose. You need it when the three chances differ. This function is in the module `channel`.

**Call:** `Math::RiceMath::Qinfo::pauli_channel_kraus($px, $py, $pz, $out)`.
Single precision: `pauli_channel_kraus_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$px` | number | none | the chances of X, Y and Z errors, without units, each from 0 to 1. Their sum must not be more than 1. | the chances of X, Y and Z errors, without units, each from 0 to 1. Their sum must not be more than 1. |
| `$py` | number | none | the chances of X, Y and Z errors, without units, each from 0 to 1. Their sum must not be more than 1. | the chances of X, Y and Z errors, without units, each from 0 to 1. Their sum must not be more than 1. |
| `$pz` | number | none | the chances of X, Y and Z errors, without units, each from 0 to 1. Their sum must not be more than 1. | the chances of X, Y and Z errors, without units, each from 0 to 1. Their sum must not be more than 1. |
| `$out` | array reference (complex, mutable) | none | Output buffer. | At least `32` Perl numbers. |

**Result:** Returns an integer count or dimension. The number of operators (4). They are written into `out`, each as 4 numbers. Unit: none.

**Errors:** `Math::RiceMath::Qinfo::Error::InvalidInput`: A chance is not finite or is outside 0 to 1, the sum is more than 1, or `out` has fewer than 16 entries. Correct the named input or increase the buffer capacity.
Library loading and call errors are described in [Errors](#errors).

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

my $px = 0.1;
my $py = 0.2;
my $pz = 0.3;
my $out = [(0) x 32];
my $result = Math::RiceMath::Qinfo::pauli_channel_kraus($px, $py, $pz, $out);
printf "%.6g\n", $result;
print join(" ", map { sprintf "%.6g", $_ } @{$out}), "\n";
```

```text
4
0.632456 0 0 0 0 0 0.632456 0 0 0 0.316228 0 0.316228 0 0 0 0 0 0 -0.447214 0 0.447214 0 0 0.547723 0 0 0 0 0 -0.547723 0
```

**Method:** It scales the identity and the three Pauli matrices by the square roots of the chances.

### generalized_amplitude_damping_kraus

**In plain words:** Gives you the Kraus operators of a qubit that loses energy to a warm surrounding. You need it to model a qubit that relaxes toward a mixed state. This function is in the module `channel`.

**Call:** `Math::RiceMath::Qinfo::generalized_amplitude_damping_kraus($gamma, $p, $out)`.
Single precision: `generalized_amplitude_damping_kraus_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$gamma` | number | none | the damping, without units, from 0 to 1. | the damping, without units, from 0 to 1. |
| `$p` | number | none | the share of the first level in the final state, without units, from 0 to 1. | the share of the first level in the final state, without units, from 0 to 1. |
| `$out` | array reference (complex, mutable) | none | Output buffer. | At least `32` Perl numbers. |

**Result:** Returns an integer count or dimension. The number of operators (4). They are written into `out`, each as 4 numbers. Unit: none.

**Errors:** `Math::RiceMath::Qinfo::Error::InvalidInput`: `gamma` or `p` is not finite or is outside 0 to 1, or `out` has fewer than 16 entries. Correct the named input or increase the buffer capacity.
Library loading and call errors are described in [Errors](#errors).

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

my $gamma = 0.4;
my $p = 0.25;
my $out = [(0) x 32];
my $result = Math::RiceMath::Qinfo::generalized_amplitude_damping_kraus($gamma, $p, $out);
printf "%.6g\n", $result;
print join(" ", map { sprintf "%.6g", $_ } @{$out}), "\n";
```

```text
4
0.5 0 0 0 0 0 0.387298 0 0 0 0.316228 0 0 0 0 0 0.67082 0 0 0 0 0 0.866025 0 0 0 0 0 0.547723 0 0 0
```

**Method:** It writes the four standard operators of this noise from `gamma` and `p`.

### qubit_channel_kraus

**In plain words:** Gives you the Kraus operators of a common kind of noise on one qubit. You need them when you want to apply that noise to a state.

**Call:** `Math::RiceMath::Qinfo::qubit_channel_kraus($channel, $p, $out)`.
Single precision: `qubit_channel_kraus_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$channel` | integer code | none | the kind of noise (bit flip, phase flip, bit and phase flip, depolarizing, amplitude damping or phase damping). | 0 bit flip; 1 phase flip; 2 bit-phase flip; 3 depolarizing; 4 amplitude damping; 5 phase damping. |
| `$p` | number | none | the strength of the noise, without units, from 0 to 1. | the strength of the noise, without units, from 0 to 1. |
| `$out` | array reference (complex, mutable) | none | Output buffer. | At least `32` Perl numbers. |

**Result:** Returns an integer count or dimension. The number of operators (2 to 4). The operators are written into `out`, each as 4 numbers, row-major. Unit: none.

**Errors:** `Math::RiceMath::Qinfo::Error::InvalidInput`: `p` is not finite or is outside 0 to 1, or `out` has fewer than 16 entries. Correct the named input or increase the buffer capacity.
Library loading and call errors are described in [Errors](#errors).

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

my $channel = 4;
my $p = 0.25;
my $out = [(0) x 32];
my $result = Math::RiceMath::Qinfo::qubit_channel_kraus($channel, $p, $out);
printf "%.6g\n", $result;
print join(" ", map { sprintf "%.6g", $_ } @{$out}), "\n";
```

```text
2
1 0 0 0 0 0 0.866025 0 0 0 0.5 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0
```

**Method:** It writes the standard operators of the chosen noise, scaled by the square roots of `p` and 1 - `p`.

### apply_kraus

**In plain words:** Applies a channel to a state and gives you the new state. You need it to see what a noise does to a state.

**Call:** `Math::RiceMath::Qinfo::apply_kraus($d, $kraus, $rho, $out, $work)`.
Single precision: `apply_kraus_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$d` | integer | none | the dimension, from 1 to 64. | the dimension, from 1 to 64. |
| `$kraus` | array reference (complex) | none | the operators, one after the other, each `d` times `d` complex numbers, row-major, finite. | the operators, one after the other, each `d` times `d` complex numbers, row-major, finite. |
| `$rho` | array reference (complex) | none | the state, `d*d` finite complex numbers. | the state, `d*d` finite complex numbers. |
| `$out` | array reference (complex, mutable) | none | Output buffer. | At least `2*d*d` Perl numbers. |
| `$work` | array reference (complex, mutable) | none | Work space. Its contents have no result meaning. | At least `2*d*d` Perl numbers. |

**Result:** Returns integer `1` on success. The new table, written into `out`, row-major. Unit: none.

**Errors:** `Math::RiceMath::Qinfo::Error::InvalidInput`: `d` is outside 1 to 64, `kraus` is empty, is not a whole number of blocks, or has an entry that is not finite, `rho` has the wrong size or an entry that is not finite, or `out` or `work` is too short. Correct the named input or increase the buffer capacity.
Library loading and call errors are described in [Errors](#errors).

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

my $d = 2;
my $kraus = [1, 0, 0, 0, 0, 0, 1, 0];
my $rho = [1, 0, 0, 0, 0, 0, 0, 0];
my $out = [(0) x 8];
my $work = [(0) x 8];
Math::RiceMath::Qinfo::apply_kraus($d, $kraus, $rho, $out, $work);
print join(" ", map { sprintf "%.6g", $_ } @{$out}), "\n";
```

```text
1 0 0 0 0 0 0 0
```

**Method:** It sums K times `rho` times the conjugate transpose of K, for each operator K.

### depolarize

**In plain words:** Mixes a state with pure noise. You need it to model white noise on a system of any size.

**Call:** `Math::RiceMath::Qinfo::depolarize($d, $p, $rho, $out)`.
Single precision: `depolarize_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$d` | integer | none | the dimension, from 1 to 64. | the dimension, from 1 to 64. |
| `$p` | number | none | the share of noise, without units, from 0 to 1. 0 keeps the state and 1 gives the fully mixed state. | the share of noise, without units, from 0 to 1. 0 keeps the state and 1 gives the fully mixed state. |
| `$rho` | array reference (complex) | none | the state, `d*d` finite complex numbers. | the state, `d*d` finite complex numbers. |
| `$out` | array reference (complex, mutable) | none | Output buffer. | At least `2*d*d` Perl numbers. |

**Result:** Returns integer `1` on success. The new table, written into `out`, row-major. Unit: none.

**Errors:** `Math::RiceMath::Qinfo::Error::InvalidInput`: `d` is outside 1 to 64, `p` is not finite or is outside 0 to 1, `rho` has the wrong size or an entry that is not finite, or `out` is too short. Correct the named input or increase the buffer capacity.
Library loading and call errors are described in [Errors](#errors).

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

my $d = 2;
my $p = 0.25;
my $rho = [1, 0, 0, 0, 0, 0, 0, 0];
my $out = [(0) x 8];
Math::RiceMath::Qinfo::depolarize($d, $p, $rho, $out);
print join(" ", map { sprintf "%.6g", $_ } @{$out}), "\n";
```

```text
0.875 0 0 0 0 0 0.125 0
```

**Method:** It computes (1 - `p`) times `rho` plus `p` times the trace of `rho` times the identity divided by `d`.

### process_fidelity

**In plain words:** Tells you how close a noisy channel is to the gate that you wanted. You need it to score a gate on real hardware. This function is in the module `channel`.

**Call:** `Math::RiceMath::Qinfo::process_fidelity($d, $kraus, $target)`.
Single precision: `process_fidelity_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$d` | integer | none | the dimension, from 1 to 64. | the dimension, from 1 to 64. |
| `$kraus` | array reference (complex) | none | the operators of the channel, `d` times `d` blocks, finite. | the operators of the channel, `d` times `d` blocks, finite. |
| `$target` | array reference (complex) | none | the table of the wanted gate, `d*d` finite complex numbers. | the table of the wanted gate, `d*d` finite complex numbers. |

**Result:** Returns a Perl number. One real number, without units. 1 means the channel is the gate. Unit: none.

**Errors:** `Math::RiceMath::Qinfo::Error::InvalidInput`: `d` is outside 1 to 64, `kraus` is empty, incomplete or not finite, or `target` has the wrong size or an entry that is not finite. Correct the named input or increase the buffer capacity.
Library loading and call errors are described in [Errors](#errors).

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

my $d = 2;
my $kraus = [1, 0, 0, 0, 0, 0, 1, 0];
my $target = [1, 0, 0, 0, 0, 0, 1, 0];
my $result = Math::RiceMath::Qinfo::process_fidelity($d, $kraus, $target);
printf "%.6g\n", $result;
```

```text
1
```

**Method:** It sums the squared sizes of the traces of the target times each operator, and divides by `d` squared.

### average_gate_fidelity

**In plain words:** Tells you how well a channel acts on an average input, compared with the gate that you wanted. You need it when you want the usual score for a gate. This function is in the module `channel`.

**Call:** `Math::RiceMath::Qinfo::average_gate_fidelity($d, $kraus, $target)`.
Single precision: `average_gate_fidelity_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$d` | integer | none | the dimension, from 1 to 64. | the dimension, from 1 to 64. |
| `$kraus` | array reference (complex) | none | the operators of the channel, `d` times `d` blocks, finite. | the operators of the channel, `d` times `d` blocks, finite. |
| `$target` | array reference (complex) | none | the table of the wanted gate, `d*d` finite complex numbers. | the table of the wanted gate, `d*d` finite complex numbers. |

**Result:** Returns a Perl number. One real number, without units. 1 means a perfect gate. Unit: none.

**Errors:** `Math::RiceMath::Qinfo::Error::InvalidInput`: `d` is outside 1 to 64, `kraus` is empty, incomplete or not finite, or `target` has the wrong size or an entry that is not finite. Correct the named input or increase the buffer capacity.
Library loading and call errors are described in [Errors](#errors).

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

my $d = 2;
my $kraus = [1, 0, 0, 0, 0, 0, 1, 0];
my $target = [1, 0, 0, 0, 0, 0, 1, 0];
my $result = Math::RiceMath::Qinfo::average_gate_fidelity($d, $kraus, $target);
printf "%.6g\n", $result;
```

```text
1
```

**Method:** It computes (`d` times the process fidelity + 1) divided by (`d` + 1).

### kron

**In plain words:** Joins two systems into one bigger system. You need it to describe two qubits when you know each qubit alone.

**Call:** `Math::RiceMath::Qinfo::kron($da, $a, $db, $b, $out)`.
Single precision: `kron_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$da` | integer | none | the sizes of the two tables, at least 1, with `da*db` at most 64. A qubit has size 2. | the sizes of the two tables, at least 1, with `da*db` at most 64. A qubit has size 2. |
| `$a` | array reference (complex) | none | the two tables, row-major, finite. | the two tables, row-major, finite. |
| `$db` | integer | none | the sizes of the two tables, at least 1, with `da*db` at most 64. A qubit has size 2. | the sizes of the two tables, at least 1, with `da*db` at most 64. A qubit has size 2. |
| `$b` | array reference (complex) | none | the two tables, row-major, finite. | the two tables, row-major, finite. |
| `$out` | array reference (complex, mutable) | none | Output buffer. | At least `2*(da*db)**2` Perl numbers. |

**Result:** Returns integer `1` on success. The joint table, written into `out`, row-major. The first system is the most significant. Unit: none.

**Errors:** `Math::RiceMath::Qinfo::Error::InvalidInput`: `da` or `db` is outside its range, `a` or `b` has the wrong size or an entry that is not finite, or `out` is too short. Correct the named input or increase the buffer capacity.
Library loading and call errors are described in [Errors](#errors).

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

my $da = 2;
my $a = [0.75, 0, 0, 0, 0, 0, 0.25, 0];
my $db = 2;
my $b = [1, 0, 0, 0, 0, 0, 0, 0];
my $out = [(0) x 32];
Math::RiceMath::Qinfo::kron($da, $a, $db, $b, $out);
print join(" ", map { sprintf "%.6g", $_ } @{$out}), "\n";
```

```text
0.75 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0.25 0 0 0 0 0 0 0 0 0 0 0
```

**Method:** It multiplies each entry of `a` by the whole table `b`.

### partial_trace

**In plain words:** Cuts one part away from a two-part system and keeps the other. You need it to ask what the state of one part is when you ignore the other.

**Call:** `Math::RiceMath::Qinfo::partial_trace($da, $db, $keep, $rho, $out)`.
Single precision: `partial_trace_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$da` | integer | none | the sizes of part A and part B, at least 1, with `da*db` at most 64. | the sizes of part A and part B, at least 1, with `da*db` at most 64. |
| `$db` | integer | none | the sizes of part A and part B, at least 1, with `da*db` at most 64. | the sizes of part A and part B, at least 1, with `da*db` at most 64. |
| `$keep` | integer code | none | the part to keep (A or B). | 0 selects A; 1 selects B. |
| `$rho` | array reference (complex) | none | the joint table, `(da*db)` squared finite complex numbers. | the joint table, `(da*db)` squared finite complex numbers. |
| `$out` | array reference (complex, mutable) | none | Output buffer. | At least `2*kept_dimension**2` Perl numbers. |

**Result:** Returns integer `1` on success. The table of the kept part, written into `out`, row-major. Unit: none.

**Errors:** `Math::RiceMath::Qinfo::Error::InvalidInput`: `da` or `db` is outside its range, `rho` has the wrong size or an entry that is not finite, or `out` is too short. Correct the named input or increase the buffer capacity.
Library loading and call errors are described in [Errors](#errors).

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

my $da = 2;
my $db = 2;
my $keep = 0;
my $rho = [1, 0, (0) x 30];
my $out = [(0) x 8];
Math::RiceMath::Qinfo::partial_trace($da, $db, $keep, $rho, $out);
print join(" ", map { sprintf "%.6g", $_ } @{$out}), "\n";
```

```text
1 0 0 0 0 0 0 0
```

**Method:** It sums the entries that have the same position in the part that you drop.

### partial_trace_multi

**In plain words:** Cuts away any set of parts from a system that has many parts. You need it when you have three or more parts. This function is in the module `composite`.

**Call:** `Math::RiceMath::Qinfo::partial_trace_multi($dims, $keep, $rho, $out)`.
Single precision: `partial_trace_multi_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$dims` | array reference (integer) | none | the size of each part, each at least 1, with a product of at most 64. | the size of each part, each at least 1, with a product of at most 64. |
| `$keep` | array reference (integer code) | none | one yes or no for each part. | One 0 or 1 per subsystem; 1 keeps it. |
| `$rho` | array reference (complex) | none | the joint table, finite. | the joint table, finite. |
| `$out` | array reference (complex, mutable) | none | Output buffer. | At least `2*kept_dimension**2` Perl numbers. |

**Result:** Returns an integer count or dimension. The size of the kept table, and the table itself in `out`, row-major. Unit: none.

**Errors:** `Math::RiceMath::Qinfo::Error::InvalidInput`: `dims` is empty, has a zero, or has a product above 64, `keep` has a different length, `rho` has the wrong size or an entry that is not finite, or `out` is too short. Correct the named input or increase the buffer capacity.
Library loading and call errors are described in [Errors](#errors).

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

my $dims = [2, 2];
my $keep = [1, 0];
my $rho = [1, 0, (0) x 30];
my $out = [(0) x 8];
my $result = Math::RiceMath::Qinfo::partial_trace_multi($dims, $keep, $rho, $out);
printf "%.6g\n", $result;
print join(" ", map { sprintf "%.6g", $_ } @{$out}), "\n";
```

```text
2
1 0 0 0 0 0 0 0
```

**Method:** It sums over the parts that you drop.

### permute_subsystems

**In plain words:** Changes the order of the parts of a system. You need it when a function expects the parts in another order. This function is in the module `composite`.

**Call:** `Math::RiceMath::Qinfo::permute_subsystems($dims, $perm, $rho, $out)`.
Single precision: `permute_subsystems_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$dims` | array reference (integer) | none | the size of each part, each at least 1, with a product of at most 64. | the size of each part, each at least 1, with a product of at most 64. |
| `$perm` | array reference (integer) | none | the new order. Output part `s` is input part `perm[s]`. | the new order. Output part `s` is input part `perm[s]`. |
| `$rho` | array reference (complex) | none | the table, finite. | the table, finite. |
| `$out` | array reference (complex, mutable) | none | Output buffer. | At least `2*product(dims)**2` Perl numbers. |

**Result:** Returns integer `1` on success. The reordered table, written into `out`, row-major. Unit: none.

**Errors:** `Math::RiceMath::Qinfo::Error::InvalidInput`: `dims` is empty, has a zero, or has a product above 64, `perm` is not a re-ordering of the numbers 0 up to the number of parts, `rho` has the wrong size or an entry that is not finite, or `out` is too short. Correct the named input or increase the buffer capacity.
Library loading and call errors are described in [Errors](#errors).

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

my $dims = [2, 2];
my $perm = [1, 0];
my $rho = [1, 0, (0) x 30];
my $out = [(0) x 32];
Math::RiceMath::Qinfo::permute_subsystems($dims, $perm, $rho, $out);
print join(" ", map { sprintf "%.6g", $_ } @{$out}), "\n";
```

```text
1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0
```

**Method:** It moves each entry to the place that the new order gives.

### hermitian_eigenvalues

**In plain words:** Gives you the eigenvalues of a Hermitian table, from small to large. You need it when you want only the numbers and not the directions.

**Call:** `Math::RiceMath::Qinfo::hermitian_eigenvalues($d, $a, $values, $work)`.
Single precision: `hermitian_eigenvalues_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$d` | integer | none | the size, from 1 to 64. | the size, from 1 to 64. |
| `$a` | array reference (complex) | none | the Hermitian table, `d*d` finite complex numbers, row-major. | the Hermitian table, `d*d` finite complex numbers, row-major. |
| `$values` | array reference (real, mutable) | none | Eigenvalues in ascending order. | At least `d` Perl numbers. |
| `$work` | array reference (complex, mutable) | none | Work space. Its contents have no result meaning. | At least `2*d*d` Perl numbers. |

**Result:** Returns integer `1` on success. The `d` eigenvalues, in `values`, from small to large. They have the same unit as the entries of `a`. Unit: none.

**Errors:** `Math::RiceMath::Qinfo::Error::InvalidInput`: `d` is outside 1 to 64, `a` has the wrong size, has an entry that is not finite, or is not Hermitian, `values` or `work` is too short, or the steps do not converge. Correct the named input or increase the buffer capacity.
`Math::RiceMath::Qinfo::Error::NoValue`: The eigenvalue steps do not converge. Try better scaled input or a different state.
Library loading and call errors are described in [Errors](#errors).

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

my $d = 2;
my $a = [0.75, 0, 0, 0, 0, 0, 0.25, 0];
my $values = [(0) x 2];
my $work = [(0) x 8];
Math::RiceMath::Qinfo::hermitian_eigenvalues($d, $a, $values, $work);
print join(" ", map { sprintf "%.6g", $_ } @{$values}), "\n";
```

```text
0.25 0.75
```

**Method:** It uses the Jacobi rotation method on the Hermitian table.

### hermitian_eigen

**In plain words:** Gives you the eigenvalues and the eigenvectors of a Hermitian table. You need it when you also want the special directions.

**Call:** `Math::RiceMath::Qinfo::hermitian_eigen($d, $a, $values, $vectors, $work)`.
Single precision: `hermitian_eigen_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$d` | integer | none | the size, from 1 to 64. | the size, from 1 to 64. |
| `$a` | array reference (complex) | none | the Hermitian table, `d*d` finite complex numbers. | the Hermitian table, `d*d` finite complex numbers. |
| `$values` | array reference (real, mutable) | none | Eigenvalues in ascending order. | At least `d` Perl numbers. |
| `$vectors` | array reference (complex, mutable) | none | Eigenvectors as matrix columns. | At least `2*d*d` Perl numbers. |
| `$work` | array reference (complex, mutable) | none | Work space. Its contents have no result meaning. | At least `2*d*d` Perl numbers. |

**Result:** Returns integer `1` on success. The eigenvalues in `values`, from small to large. The eigenvectors are the columns of `vectors`. Unit: none.

**Errors:** `Math::RiceMath::Qinfo::Error::InvalidInput`: `d` is outside 1 to 64, `a` has the wrong size, has an entry that is not finite, or is not Hermitian, one of the output lists is too short, or the steps do not converge. Correct the named input or increase the buffer capacity.
`Math::RiceMath::Qinfo::Error::NoValue`: The eigenvalue steps do not converge. Try better scaled input or a different state.
Library loading and call errors are described in [Errors](#errors).

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

my $d = 2;
my $a = [0.75, 0, 0, 0, 0, 0, 0.25, 0];
my $values = [(0) x 2];
my $vectors = [(0) x 8];
my $work = [(0) x 8];
Math::RiceMath::Qinfo::hermitian_eigen($d, $a, $values, $vectors, $work);
print "values: ", join(" ", @{$values}), "\n";
print join(" ", map { sprintf "%.6g", $_ } @{$vectors}), "\n";
```

```text
values: 0.25 0.75
0 0 1 0 1 0 0 0
```

**Method:** It uses the Jacobi rotation method and keeps the rotations as the eigenvectors.

### psd_sqrt

**In plain words:** Gives you the square root of a table that has no negative eigenvalue. You need it for formulas that use the square root of a state.

**Call:** `Math::RiceMath::Qinfo::psd_sqrt($d, $a, $out, $work)`.
Single precision: `psd_sqrt_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$d` | integer | none | the size, from 1 to 64. | the size, from 1 to 64. |
| `$a` | array reference (complex) | none | the Hermitian table, `d*d` finite complex numbers, positive semidefinite. | the Hermitian table, `d*d` finite complex numbers, positive semidefinite. |
| `$out` | array reference (complex, mutable) | none | Output buffer. | At least `2*d*d` Perl numbers. |
| `$work` | array reference (complex, mutable) | none | Work space. Its contents have no result meaning. | At least `4*d*d` Perl numbers. |

**Result:** Returns integer `1` on success. The square root table, written into `out`, row-major. Multiplied by itself, it gives `a`. Unit: none.

**Errors:** `Math::RiceMath::Qinfo::Error::InvalidInput`: `d` is outside 1 to 64, `a` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `out` or `work` is too short, or the steps do not converge. Correct the named input or increase the buffer capacity.
`Math::RiceMath::Qinfo::Error::NoValue`: The eigenvalue steps do not converge. Try better scaled input or a different state.
Library loading and call errors are described in [Errors](#errors).

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

my $d = 2;
my $a = [0.75, 0, 0, 0, 0, 0, 0.25, 0];
my $out = [(0) x 8];
my $work = [(0) x 16];
Math::RiceMath::Qinfo::psd_sqrt($d, $a, $out, $work);
print join(" ", map { sprintf "%.6g", $_ } @{$out}), "\n";
```

```text
0.866025 0 0 0 0 0 0.5 0
```

**Method:** It finds the eigenvalues and eigenvectors, and rebuilds the table with the square roots of the eigenvalues.

### concurrence_pure

**In plain words:** Tells you how strongly two qubits are linked when you know their pure state exactly. You need it for a ket of two qubits. This function is in the module `concurrence`.

**Call:** `Math::RiceMath::Qinfo::concurrence_pure($psi)`.
Single precision: `concurrence_pure_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$psi` | array reference (complex) | none | the ket of two qubits, 4 finite complex numbers. They need not be normal. | the ket of two qubits, 4 finite complex numbers. They need not be normal. |

**Result:** Returns a Perl number. One real number from 0 to 1. Unit: none.

**Errors:** `Math::RiceMath::Qinfo::Error::InvalidInput`: `psi` does not have 4 entries, has an entry that is not finite, or has length zero. Correct the named input or increase the buffer capacity.
`Math::RiceMath::Qinfo::Error::NoValue`: The ket has zero length. Supply a nonzero ket.
Library loading and call errors are described in [Errors](#errors).

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

my $psi = [1, 0, 0, 0, 0, 0, 1, 0];
my $result = Math::RiceMath::Qinfo::concurrence_pure($psi);
printf "%.6g\n", $result;
```

```text
1
```

**Method:** It computes twice the size of (first times last minus the two middle entries), divided by the squared length.

### i_concurrence

**In plain words:** Tells you how strongly the two parts of a pure state are linked, when the parts can be larger than a qubit. This function is in the module `concurrence`.

**Call:** `Math::RiceMath::Qinfo::i_concurrence($da, $db, $psi)`.
Single precision: `i_concurrence_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$da` | integer | none | the sizes of the two parts, at least 1. | the sizes of the two parts, at least 1. |
| `$db` | integer | none | the sizes of the two parts, at least 1. | the sizes of the two parts, at least 1. |
| `$psi` | array reference (complex) | none | the ket, `da*db` finite complex numbers. | the ket, `da*db` finite complex numbers. |

**Result:** Returns a Perl number. One real number, without units. Unit: none.

**Errors:** `Math::RiceMath::Qinfo::Error::InvalidInput`: A size is not valid, or `psi` has the wrong length, has an entry that is not finite, or has length zero. Correct the named input or increase the buffer capacity.
`Math::RiceMath::Qinfo::Error::NoValue`: The ket has zero length. Supply a nonzero ket.
Library loading and call errors are described in [Errors](#errors).

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

my $da = 2;
my $db = 2;
my $psi = [1, 0, 0, 0, 0, 0, 1, 0];
my $result = Math::RiceMath::Qinfo::i_concurrence($da, $db, $psi);
printf "%.6g\n", $result;
```

```text
1
```

**Method:** It sums the squares of all 2 by 2 minors of the ket written as a table.

### concurrence

**In plain words:** Tells you how strongly two qubits are linked. You need it to check whether two qubits are entangled.

**Call:** `Math::RiceMath::Qinfo::concurrence($rho, $work)`.
Single precision: `concurrence_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$rho` | array reference (complex) | none | the density matrix of two qubits, 16 complex numbers, row-major, finite and Hermitian, without units. | the density matrix of two qubits, 16 complex numbers, row-major, finite and Hermitian, without units. |
| `$work` | array reference (complex, mutable) | none | Work space. Its contents have no result meaning. | At least `128` Perl numbers. |

**Result:** Returns a Perl number. One real number from 0 to 1. 0 means no entanglement and 1 means the strongest link. Unit: none.

**Errors:** `Math::RiceMath::Qinfo::Error::InvalidInput`: `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has an eigenvalue that is clearly negative, `work` is too short, or the eigenvalue steps do not converge. Correct the named input or increase the buffer capacity.
`Math::RiceMath::Qinfo::Error::NoValue`: The eigenvalue steps do not converge. Try better scaled input or a different state.
Library loading and call errors are described in [Errors](#errors).

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

my $rho = [1, 0, (0) x 30];
my $work = [(0) x 128];
my $result = Math::RiceMath::Qinfo::concurrence($rho, $work);
printf "%.6g\n", $result;
```

```text
0
```

**Method:** It uses the formula of Wootters, which takes the four square roots of the eigenvalues of a product with the flipped state.

### entanglement_of_formation

**In plain words:** Tells you how many bits of entanglement two qubits hold. You need it when you want the link measured in bits.

**Call:** `Math::RiceMath::Qinfo::entanglement_of_formation($rho, $work)`.
Single precision: `entanglement_of_formation_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$rho` | array reference (complex) | none | the density matrix of two qubits, 16 complex numbers, row-major, finite and Hermitian, without units. | the density matrix of two qubits, 16 complex numbers, row-major, finite and Hermitian, without units. |
| `$work` | array reference (complex, mutable) | none | Work space. Its contents have no result meaning. | At least `128` Perl numbers. |

**Result:** Returns a Perl number. One real number from 0 to 1, in bits. Unit: bits.

**Errors:** `Math::RiceMath::Qinfo::Error::InvalidInput`: `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has an eigenvalue that is clearly negative, `work` is too short, or the eigenvalue steps do not converge. Correct the named input or increase the buffer capacity.
`Math::RiceMath::Qinfo::Error::NoValue`: The eigenvalue steps do not converge. Try better scaled input or a different state.
Library loading and call errors are described in [Errors](#errors).

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

my $rho = [1, 0, (0) x 30];
my $work = [(0) x 128];
my $result = Math::RiceMath::Qinfo::entanglement_of_formation($rho, $work);
printf "%.6g\n", $result;
```

```text
0
```

**Method:** It computes the concurrence and puts it into the binary entropy formula of Wootters.

### shannon_entropy

**In plain words:** Tells you how uncertain a set of chances is. You need it for ordinary chances, for example the results of a measurement.

**Call:** `Math::RiceMath::Qinfo::shannon_entropy($p)`.
Single precision: `shannon_entropy_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$p` | array reference (real) | none | a list of chances, finite, not negative, without units. The list must not be empty. They should add up to 1, but the function does not check this. | a list of chances, finite, not negative, without units. The list must not be empty. They should add up to 1, but the function does not check this. |

**Result:** Returns a Perl number. One real number, 0 or more, in bits. Unit: bits.

**Errors:** `Math::RiceMath::Qinfo::Error::InvalidInput`: `p` is empty, has an entry that is not finite, or has a negative entry. Correct the named input or increase the buffer capacity.
Library loading and call errors are described in [Errors](#errors).

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

my $p = [0.25, 0.75];
my $result = Math::RiceMath::Qinfo::shannon_entropy($p);
printf "%.6g\n", $result;
```

```text
0.811278
```

**Method:** It sums minus each chance times the base-2 logarithm of the chance, and skips the zeros.

### von_neumann_entropy

**In plain words:** Tells you how mixed a quantum state is. 0 means that you know the state exactly. You need it to measure how much information a state lacks.

**Call:** `Math::RiceMath::Qinfo::von_neumann_entropy($d, $rho, $work)`.
Single precision: `von_neumann_entropy_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$d` | integer | none | the size, from 1 to 64. | the size, from 1 to 64. |
| `$rho` | array reference (complex) | none | the density matrix, `d*d` finite complex numbers, Hermitian, without units. | the density matrix, `d*d` finite complex numbers, Hermitian, without units. |
| `$work` | array reference (complex, mutable) | none | Work space. Its contents have no result meaning. | At least `2*d*d` Perl numbers. |

**Result:** Returns a Perl number. One real number, 0 or more, in bits. Unit: bits.

**Errors:** `Math::RiceMath::Qinfo::Error::InvalidInput`: `d` is outside 1 to 64, `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the steps do not converge. Correct the named input or increase the buffer capacity.
`Math::RiceMath::Qinfo::Error::NoValue`: The eigenvalue steps do not converge. Try better scaled input or a different state.
Library loading and call errors are described in [Errors](#errors).

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

my $d = 2;
my $rho = [1, 0, 0, 0, 0, 0, 0, 0];
my $work = [(0) x 8];
my $result = Math::RiceMath::Qinfo::von_neumann_entropy($d, $rho, $work);
printf "%.6g\n", $result;
```

```text
0
```

**Method:** It finds the eigenvalues and takes their Shannon entropy.

### renyi_entropy

**In plain words:** Tells you how mixed a state is, with a setting that you choose. A high setting looks at the biggest eigenvalues. A low setting looks at all of them. You need it when one number is not enough.

**Call:** `Math::RiceMath::Qinfo::renyi_entropy($d, $alpha, $rho, $work)`.
Single precision: `renyi_entropy_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$d` | integer | none | the size, from 1 to 64. | the size, from 1 to 64. |
| `$alpha` | number | none | the setting, finite and more than 0, without units. | the setting, finite and more than 0, without units. |
| `$rho` | array reference (complex) | none | the density matrix, `d*d` finite complex numbers, Hermitian. | the density matrix, `d*d` finite complex numbers, Hermitian. |
| `$work` | array reference (complex, mutable) | none | Work space. Its contents have no result meaning. | At least `2*d*d` Perl numbers. |

**Result:** Returns a Perl number. One real number, 0 or more, in bits. For `alpha` = 1 it is the von Neumann entropy. Unit: bits.

**Errors:** `Math::RiceMath::Qinfo::Error::InvalidInput`: `d` is outside 1 to 64, `alpha` is not finite or is 0 or less, `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the steps do not converge. Correct the named input or increase the buffer capacity.
`Math::RiceMath::Qinfo::Error::NoValue`: The eigenvalue steps do not converge. Try better scaled input or a different state.
Library loading and call errors are described in [Errors](#errors).

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

my $d = 2;
my $alpha = 2;
my $rho = [1, 0, 0, 0, 0, 0, 0, 0];
my $work = [(0) x 8];
my $result = Math::RiceMath::Qinfo::renyi_entropy($d, $alpha, $rho, $work);
printf "%.6g\n", $result;
```

```text
-0
```

**Method:** It takes the base-2 logarithm of the sum of the eigenvalues to the power `alpha`, and divides by 1 - `alpha`.

### relative_entropy

**In plain words:** Tells you how bad it is to take one state for another. You need it to compare a real state with a model of it. The order of the two states matters.

**Call:** `Math::RiceMath::Qinfo::relative_entropy($d, $rho, $sigma, $work)`.
Single precision: `relative_entropy_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$d` | integer | none | the size, from 1 to 64. | the size, from 1 to 64. |
| `$rho` | array reference (complex) | none | two density matrices, `d*d` finite complex numbers each, Hermitian, without units. | two density matrices, `d*d` finite complex numbers each, Hermitian, without units. |
| `$sigma` | array reference (complex) | none | two density matrices, `d*d` finite complex numbers each, Hermitian, without units. | two density matrices, `d*d` finite complex numbers each, Hermitian, without units. |
| `$work` | array reference (complex, mutable) | none | Work space. Its contents have no result meaning. | At least `6*d*d` Perl numbers. |

**Result:** Returns a Perl number in bits. It measures the difference from `rho` to `sigma`. A support mismatch throws `NoValue` instead of returning infinity. Unit: bits.

**Errors:** `Math::RiceMath::Qinfo::Error::InvalidInput`: `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the steps do not converge. Correct the named input or increase the buffer capacity.
`Math::RiceMath::Qinfo::Error::NoValue`: The eigenvalue steps do not converge. Try better scaled input or a different state.
`Math::RiceMath::Qinfo::Error::NoValue` also means that `rho` has weight outside the support of `sigma`. Use a model state that covers that weight.
Library loading and call errors are described in [Errors](#errors).

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

my $d = 2;
my $rho = [1, 0, 0, 0, 0, 0, 0, 0];
my $sigma = [0.5, 0, 0, 0, 0, 0, 0.5, 0];
my $work = [(0) x 24];
my $result = Math::RiceMath::Qinfo::relative_entropy($d, $rho, $sigma, $work);
printf "%.6g\n", $result;
```

```text
1
```

**Method:** It finds the eigenvalues and eigenvectors of both tables and sums `rho` times the difference of the logarithms.

### conditional_entropy

**In plain words:** Tells you how much uncertainty is left in part A when you know part B. The result can be negative for entangled states. This function is in the module `entropy`.

**Call:** `Math::RiceMath::Qinfo::conditional_entropy($da, $db, $rho, $work)`.
Single precision: `conditional_entropy_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$da` | integer | none | the sizes of the two parts, at least 1, with a product of at most 64. | the sizes of the two parts, at least 1, with a product of at most 64. |
| `$db` | integer | none | the sizes of the two parts, at least 1, with a product of at most 64. | the sizes of the two parts, at least 1, with a product of at most 64. |
| `$rho` | array reference (complex) | none | the joint density matrix, finite, Hermitian and positive semidefinite. | the joint density matrix, finite, Hermitian and positive semidefinite. |
| `$work` | array reference (complex, mutable) | none | Work space. Its contents have no result meaning. | At least `6*(da*db)**2` Perl numbers. |

**Result:** Returns a Perl number. One real number, in bits. Unit: bits.

**Errors:** `Math::RiceMath::Qinfo::Error::InvalidInput`: A size is not valid, `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the steps do not converge. Correct the named input or increase the buffer capacity.
`Math::RiceMath::Qinfo::Error::NoValue`: The eigenvalue steps do not converge. Try better scaled input or a different state.
Library loading and call errors are described in [Errors](#errors).

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

my $da = 2;
my $db = 2;
my $rho = [1, 0, (0) x 30];
my $work = [(0) x 96];
my $result = Math::RiceMath::Qinfo::conditional_entropy($da, $db, $rho, $work);
printf "%.6g\n", $result;
```

```text
0
```

**Method:** It takes the entropy of the whole state minus the entropy of part B.

### mutual_information

**In plain words:** Tells you how much part A and part B know about each other. You need it to measure all links between two parts. This function is in the module `entropy`.

**Call:** `Math::RiceMath::Qinfo::mutual_information($da, $db, $rho, $work)`.
Single precision: `mutual_information_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$da` | integer | none | the sizes of the two parts, at least 1, with a product of at most 64. | the sizes of the two parts, at least 1, with a product of at most 64. |
| `$db` | integer | none | the sizes of the two parts, at least 1, with a product of at most 64. | the sizes of the two parts, at least 1, with a product of at most 64. |
| `$rho` | array reference (complex) | none | the joint density matrix, finite, Hermitian and positive semidefinite. | the joint density matrix, finite, Hermitian and positive semidefinite. |
| `$work` | array reference (complex, mutable) | none | Work space. Its contents have no result meaning. | At least `6*(da*db)**2` Perl numbers. |

**Result:** Returns a Perl number. One real number, 0 or more, in bits. Unit: bits.

**Errors:** `Math::RiceMath::Qinfo::Error::InvalidInput`: A size is not valid, `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the steps do not converge. Correct the named input or increase the buffer capacity.
`Math::RiceMath::Qinfo::Error::NoValue`: The eigenvalue steps do not converge. Try better scaled input or a different state.
Library loading and call errors are described in [Errors](#errors).

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

my $da = 2;
my $db = 2;
my $rho = [1, 0, (0) x 30];
my $work = [(0) x 96];
my $result = Math::RiceMath::Qinfo::mutual_information($da, $db, $rho, $work);
printf "%.6g\n", $result;
```

```text
0
```

**Method:** It adds the entropies of the two parts and subtracts the entropy of the whole state.

### fidelity

**In plain words:** Tells you how much two states look alike. You need it to compare the state that you made with the state that you wanted.

**Call:** `Math::RiceMath::Qinfo::fidelity($d, $rho, $sigma, $work)`.
Single precision: `fidelity_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$d` | integer | none | the dimension, from 1 to 64. | the dimension, from 1 to 64. |
| `$rho` | array reference (complex) | none | two density matrices, `d*d` complex numbers each, finite, Hermitian and positive semidefinite, without units. | two density matrices, `d*d` complex numbers each, finite, Hermitian and positive semidefinite, without units. |
| `$sigma` | array reference (complex) | none | two density matrices, `d*d` complex numbers each, finite, Hermitian and positive semidefinite, without units. | two density matrices, `d*d` complex numbers each, finite, Hermitian and positive semidefinite, without units. |
| `$work` | array reference (complex, mutable) | none | Work space. Its contents have no result meaning. | At least `8*d*d` Perl numbers. |

**Result:** Returns a Perl number. One real number from 0 to 1. 1 means that the states are equal. Unit: none.

**Errors:** `Math::RiceMath::Qinfo::Error::InvalidInput`: `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the eigenvalue steps do not converge. Correct the named input or increase the buffer capacity.
`Math::RiceMath::Qinfo::Error::NoValue`: The eigenvalue steps do not converge. Try better scaled input or a different state.
Library loading and call errors are described in [Errors](#errors).

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

my $d = 2;
my $rho = [1, 0, 0, 0, 0, 0, 0, 0];
my $sigma = [0.5, 0, 0, 0, 0, 0, 0.5, 0];
my $work = [(0) x 32];
my $result = Math::RiceMath::Qinfo::fidelity($d, $rho, $sigma, $work);
printf "%.6g\n", $result;
```

```text
0.5
```

**Method:** It uses the formula of Uhlmann: the square of the trace of the square root of the product that has the square root of `rho` on both sides of `sigma`.

### trace_distance

**In plain words:** Tells you how well an observer can tell two states apart. You need it when you want the best chance to see a difference.

**Call:** `Math::RiceMath::Qinfo::trace_distance($d, $rho, $sigma, $work)`.
Single precision: `trace_distance_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$d` | integer | none | the dimension, from 1 to 64. | the dimension, from 1 to 64. |
| `$rho` | array reference (complex) | none | two Hermitian tables, `d*d` finite complex numbers each, without units. | two Hermitian tables, `d*d` finite complex numbers each, without units. |
| `$sigma` | array reference (complex) | none | two Hermitian tables, `d*d` finite complex numbers each, without units. | two Hermitian tables, `d*d` finite complex numbers each, without units. |
| `$work` | array reference (complex, mutable) | none | Work space. Its contents have no result meaning. | At least `4*d*d` Perl numbers. |

**Result:** Returns a Perl number. One real number from 0 to 1 for states. 0 means that the states are equal. Unit: none.

**Errors:** `Math::RiceMath::Qinfo::Error::InvalidInput`: `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, or is not Hermitian, `work` is too short, or the eigenvalue steps do not converge. Correct the named input or increase the buffer capacity.
`Math::RiceMath::Qinfo::Error::NoValue`: The eigenvalue steps do not converge. Try better scaled input or a different state.
Library loading and call errors are described in [Errors](#errors).

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

my $d = 2;
my $rho = [1, 0, 0, 0, 0, 0, 0, 0];
my $sigma = [0.5, 0, 0, 0, 0, 0, 0.5, 0];
my $work = [(0) x 16];
my $result = Math::RiceMath::Qinfo::trace_distance($d, $rho, $sigma, $work);
printf "%.6g\n", $result;
```

```text
0.5
```

**Method:** It takes half of the sum of the sizes of the eigenvalues of the difference.

### bures_distance

**In plain words:** Tells you how far apart two states are, as a true distance that comes from the fidelity. You need it when you want a distance that follows how much states look alike.

**Call:** `Math::RiceMath::Qinfo::bures_distance($d, $rho, $sigma, $work)`.
Single precision: `bures_distance_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$d` | integer | none | the dimension, from 1 to 64. | the dimension, from 1 to 64. |
| `$rho` | array reference (complex) | none | two density matrices, finite, Hermitian and positive semidefinite, without units. | two density matrices, finite, Hermitian and positive semidefinite, without units. |
| `$sigma` | array reference (complex) | none | two density matrices, finite, Hermitian and positive semidefinite, without units. | two density matrices, finite, Hermitian and positive semidefinite, without units. |
| `$work` | array reference (complex, mutable) | none | Work space. Its contents have no result meaning. | At least `8*d*d` Perl numbers. |

**Result:** Returns a Perl number. One real number from 0 to the square root of 2. 0 means that the states are equal. Unit: none.

**Errors:** `Math::RiceMath::Qinfo::Error::InvalidInput`: `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the eigenvalue steps do not converge. Correct the named input or increase the buffer capacity.
`Math::RiceMath::Qinfo::Error::NoValue`: The eigenvalue steps do not converge. Try better scaled input or a different state.
Library loading and call errors are described in [Errors](#errors).

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

my $d = 2;
my $rho = [1, 0, 0, 0, 0, 0, 0, 0];
my $sigma = [0.5, 0, 0, 0, 0, 0, 0.5, 0];
my $work = [(0) x 32];
my $result = Math::RiceMath::Qinfo::bures_distance($d, $rho, $sigma, $work);
printf "%.6g\n", $result;
```

```text
0.765367
```

**Method:** It computes the square root of (trace of `rho` + trace of `sigma` - 2 times the square root of the fidelity).

### hilbert_schmidt_distance

**In plain words:** Tells you how far apart two tables are, entry by entry. You need it for a quick distance without work space. This function is in the module `distance`.

**Call:** `Math::RiceMath::Qinfo::hilbert_schmidt_distance($d, $rho, $sigma)`.
Single precision: `hilbert_schmidt_distance_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$d` | integer | none | the dimension, from 1 to 64. | the dimension, from 1 to 64. |
| `$rho` | array reference (complex) | none | two Hermitian tables, `d*d` finite complex numbers each, without units. | two Hermitian tables, `d*d` finite complex numbers each, without units. |
| `$sigma` | array reference (complex) | none | two Hermitian tables, `d*d` finite complex numbers each, without units. | two Hermitian tables, `d*d` finite complex numbers each, without units. |

**Result:** Returns a Perl number. One real number, 0 or more. 0 means that the tables are equal. Unit: none.

**Errors:** `Math::RiceMath::Qinfo::Error::InvalidInput`: `d` is not valid, or a table has the wrong size, has an entry that is not finite, or is not Hermitian. Correct the named input or increase the buffer capacity.
Library loading and call errors are described in [Errors](#errors).

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

my $d = 2;
my $rho = [1, 0, 0, 0, 0, 0, 0, 0];
my $sigma = [0.5, 0, 0, 0, 0, 0, 0.5, 0];
my $result = Math::RiceMath::Qinfo::hilbert_schmidt_distance($d, $rho, $sigma);
printf "%.6g\n", $result;
```

```text
0.707107
```

**Method:** It takes the square root of the sum of the squared sizes of the differences, scaled to avoid overflow.

### jensen_shannon_divergence

**In plain words:** Tells you how different two states are, on a scale from 0 to 1 bit. You need it when you want a smooth number that is the same in both directions. This function is in the module `distance`.

**Call:** `Math::RiceMath::Qinfo::jensen_shannon_divergence($d, $rho, $sigma, $work)`.
Single precision: `jensen_shannon_divergence_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$d` | integer | none | the dimension, from 1 to 64. | the dimension, from 1 to 64. |
| `$rho` | array reference (complex) | none | two density matrices, finite, Hermitian and positive semidefinite, without units. | two density matrices, finite, Hermitian and positive semidefinite, without units. |
| `$sigma` | array reference (complex) | none | two density matrices, finite, Hermitian and positive semidefinite, without units. | two density matrices, finite, Hermitian and positive semidefinite, without units. |
| `$work` | array reference (complex, mutable) | none | Work space. Its contents have no result meaning. | At least `4*d*d` Perl numbers. |

**Result:** Returns a Perl number. One real number from 0 to 1, in bits. Unit: bits.

**Errors:** `Math::RiceMath::Qinfo::Error::InvalidInput`: `d` is not valid, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the eigenvalue steps do not converge. Correct the named input or increase the buffer capacity.
`Math::RiceMath::Qinfo::Error::NoValue`: The eigenvalue steps do not converge. Try better scaled input or a different state.
Library loading and call errors are described in [Errors](#errors).

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

my $d = 2;
my $rho = [1, 0, 0, 0, 0, 0, 0, 0];
my $sigma = [0.5, 0, 0, 0, 0, 0, 0.5, 0];
my $work = [(0) x 16];
my $result = Math::RiceMath::Qinfo::jensen_shannon_divergence($d, $rho, $sigma, $work);
printf "%.6g\n", $result;
```

```text
0.311278
```

**Method:** It takes the entropy of the mean of the two states, minus the mean of their two entropies.

### haar_state

**In plain words:** Turns random numbers into a random pure state of a system. You need it to test a method on states that are chosen in the fairest way. The library makes no random numbers, so you give them.

**Call:** `Math::RiceMath::Qinfo::haar_state($d, $normals, $out)`.
Single precision: `haar_state_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$d` | integer | none | the dimension, from 1 to 64. | the dimension, from 1 to 64. |
| `$normals` | array reference (real) | none | exactly `2*d` finite random numbers from the standard normal distribution (mean 0, spread 1), without units. | exactly `2*d` finite random numbers from the standard normal distribution (mean 0, spread 1), without units. |
| `$out` | array reference (complex, mutable) | none | Output buffer. | At least `2*d` Perl numbers. |

**Result:** Returns integer `1` on success. A ket of length 1, written into `out`. Unit: none.

**Errors:** `Math::RiceMath::Qinfo::Error::InvalidInput`: `d` is outside 1 to 64, `normals` does not have exactly `2*d` finite numbers, `out` is too short, or all the numbers are zero. Correct the named input or increase the buffer capacity.
`Math::RiceMath::Qinfo::Error::NoValue`: All normal samples are zero. Supply a new set of samples.
Library loading and call errors are described in [Errors](#errors).

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

my $d = 2;
my $normals = [1, 0, 0, 1];
my $out = [(0) x 4];
Math::RiceMath::Qinfo::haar_state($d, $normals, $out);
print join(" ", map { sprintf "%.6g", $_ } @{$out}), "\n";
```

```text
0.707107 0 0 0.707107
```

**Method:** It uses pairs of numbers as complex numbers and divides them by their total length.

### haar_unitary

**In plain words:** Turns random numbers into a random rotation of a system. A rotation is a table that keeps all lengths. You need it to test a method on rotations that are chosen in the fairest way.

**Call:** `Math::RiceMath::Qinfo::haar_unitary($d, $normals, $out)`.
Single precision: `haar_unitary_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$d` | integer | none | the dimension, from 1 to 64. | the dimension, from 1 to 64. |
| `$normals` | array reference (real) | none | exactly `2*d*d` finite random numbers from the standard normal distribution (mean 0, spread 1), without units. | exactly `2*d*d` finite random numbers from the standard normal distribution (mean 0, spread 1), without units. |
| `$out` | array reference (complex, mutable) | none | Output buffer. | At least `2*d*d` Perl numbers. |

**Result:** Returns integer `1` on success. A unitary table, written into `out`, row-major. Unit: none.

**Errors:** `Math::RiceMath::Qinfo::Error::InvalidInput`: `d` is outside 1 to 64, `normals` does not have exactly `2*d*d` finite numbers, `out` is too short, or two columns depend on each other, so that one has length zero after the other is removed. Correct the named input or increase the buffer capacity.
`Math::RiceMath::Qinfo::Error::NoValue`: A column has zero length after projection. Supply independent normal samples.
Library loading and call errors are described in [Errors](#errors).

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

my $d = 2;
my $normals = [1, 0, 0, 0, 0, 0, 1, 0];
my $out = [(0) x 8];
Math::RiceMath::Qinfo::haar_unitary($d, $normals, $out);
print join(" ", map { sprintf "%.6g", $_ } @{$out}), "\n";
```

```text
1 0 0 0 0 0 1 0
```

**Method:** It makes the columns orthogonal one by one (the Gram-Schmidt method), with a positive real part on the diagonal of R.

### partial_transpose

**In plain words:** Flips one part of a two-part state and keeps the other. You need it as the first step of a test for entanglement.

**Call:** `Math::RiceMath::Qinfo::partial_transpose($da, $db, $which, $rho, $out)`.
Single precision: `partial_transpose_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$da` | integer | none | the sizes of part A and part B, at least 1, with `da*db` at most 64. | the sizes of part A and part B, at least 1, with `da*db` at most 64. |
| `$db` | integer | none | the sizes of part A and part B, at least 1, with `da*db` at most 64. | the sizes of part A and part B, at least 1, with `da*db` at most 64. |
| `$which` | integer code | none | the part to flip (A or B). | 0 selects A; 1 selects B. |
| `$rho` | array reference (complex) | none | the joint table, `(da*db)` squared finite complex numbers. | the joint table, `(da*db)` squared finite complex numbers. |
| `$out` | array reference (complex, mutable) | none | Output buffer. | At least `2*(da*db)**2` Perl numbers. |

**Result:** Returns integer `1` on success. The flipped table, written into `out`, row-major. Unit: none.

**Errors:** `Math::RiceMath::Qinfo::Error::InvalidInput`: `da` or `db` is outside its range, `rho` has the wrong size or an entry that is not finite, or `out` is too short. Correct the named input or increase the buffer capacity.
Library loading and call errors are described in [Errors](#errors).

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

my $da = 2;
my $db = 2;
my $which = 1;
my $rho = [1, 0, (0) x 30];
my $out = [(0) x 32];
Math::RiceMath::Qinfo::partial_transpose($da, $db, $which, $rho, $out);
print join(" ", map { sprintf "%.6g", $_ } @{$out}), "\n";
```

```text
1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0
```

**Method:** It swaps the row and column positions inside the chosen part.

### negativity

**In plain words:** Tells you how entangled two parts are, for parts of any size. You need it when the concurrence does not apply, for example for two parts that are larger than a qubit.

**Call:** `Math::RiceMath::Qinfo::negativity($da, $db, $rho, $work)`.
Single precision: `negativity_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$da` | integer | none | the sizes of the two parts, at least 1, with `da*db` at most 64. | the sizes of the two parts, at least 1, with `da*db` at most 64. |
| `$db` | integer | none | the sizes of the two parts, at least 1, with `da*db` at most 64. | the sizes of the two parts, at least 1, with `da*db` at most 64. |
| `$rho` | array reference (complex) | none | the joint density matrix, finite and Hermitian, without units. | the joint density matrix, finite and Hermitian, without units. |
| `$work` | array reference (complex, mutable) | none | Work space. Its contents have no result meaning. | At least `4*(da*db)**2` Perl numbers. |

**Result:** Returns a Perl number. One real number, 0 or more, without units. 0 means that the test finds no entanglement. Unit: none.

**Errors:** `Math::RiceMath::Qinfo::Error::InvalidInput`: A size is outside its range, `rho` has the wrong size, has an entry that is not finite, or is not Hermitian, `work` is too short, or the eigenvalue steps do not converge. Correct the named input or increase the buffer capacity.
`Math::RiceMath::Qinfo::Error::NoValue`: The eigenvalue steps do not converge. Try better scaled input or a different state.
Library loading and call errors are described in [Errors](#errors).

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

my $da = 2;
my $db = 2;
my $rho = [1, 0, (0) x 30];
my $work = [(0) x 64];
my $result = Math::RiceMath::Qinfo::negativity($da, $db, $rho, $work);
printf "%.6g\n", $result;
```

```text
0
```

**Method:** It sums the sizes of the negative eigenvalues of the partial transpose.

### log_negativity

**In plain words:** Tells you the entanglement of two parts as a number of bits. You need it when you want a measure that adds up for independent pairs.

**Call:** `Math::RiceMath::Qinfo::log_negativity($da, $db, $rho, $work)`.
Single precision: `log_negativity_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$da` | integer | none | See the input requirements below. | See the input requirements below. |
| `$db` | integer | none | See the input requirements below. | See the input requirements below. |
| `$rho` | array reference (complex) | none | See the input requirements below. | See the input requirements below. |
| `$work` | array reference (complex, mutable) | none | Work space. Its contents have no result meaning. | At least `4*(da*db)**2` Perl numbers. |

**Result:** Returns a Perl number. One real number, 0 or more, in bits. Unit: bits.

**Errors:** `Math::RiceMath::Qinfo::Error::InvalidInput`: The same inputs are wrong as for `negativity`, or when the total size of all eigenvalues is zero. Correct the named input or increase the buffer capacity.
Library loading and call errors are described in [Errors](#errors).

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

my $da = 2;
my $db = 2;
my $rho = [1, 0, (0) x 30];
my $work = [(0) x 64];
my $result = Math::RiceMath::Qinfo::log_negativity($da, $db, $rho, $work);
printf "%.6g\n", $result;
```

```text
0
```

**Method:** It takes the base-2 logarithm of the sum of the sizes of the eigenvalues of the partial transpose.

### realign

**In plain words:** Rearranges the entries of a two-part state into a new table. You need it as the first step of the realignment test for entanglement. This function is in the module `ppt`.

**Call:** `Math::RiceMath::Qinfo::realign($da, $db, $rho, $out)`.
Single precision: `realign_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$da` | integer | none | the sizes of the two parts, at least 1, with `da*db` at most 64 and `da*da` at most 64. | the sizes of the two parts, at least 1, with `da*db` at most 64 and `da*da` at most 64. |
| `$db` | integer | none | the sizes of the two parts, at least 1, with `da*db` at most 64 and `da*da` at most 64. | the sizes of the two parts, at least 1, with `da*db` at most 64 and `da*da` at most 64. |
| `$rho` | array reference (complex) | none | the joint table, finite and Hermitian. | the joint table, finite and Hermitian. |
| `$out` | array reference (complex, mutable) | none | Output buffer. | At least `2*(da*db)**2` Perl numbers. |

**Result:** Returns integer `1` on success. The new table, written into `out`, row-major. Unit: none.

**Errors:** `Math::RiceMath::Qinfo::Error::InvalidInput`: A size is not valid, `rho` has the wrong size, has an entry that is not finite, or is not Hermitian, or `out` is too short. Correct the named input or increase the buffer capacity.
Library loading and call errors are described in [Errors](#errors).

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

my $da = 2;
my $db = 2;
my $rho = [1, 0, (0) x 30];
my $out = [(0) x 32];
Math::RiceMath::Qinfo::realign($da, $db, $rho, $out);
print join(" ", map { sprintf "%.6g", $_ } @{$out}), "\n";
```

```text
1 0 0 -0 0 0 0 0 0 -0 0 -0 0 -0 0 -0 0 0 0 0 0 0 0 0 0 0 0 -0 0 0 0 0
```

**Method:** It moves each entry to a new row and column by a fixed rule.

### ccnr_norm

**In plain words:** Gives you a number that can show that a state is entangled. If the number is more than 1 for a state with trace 1, the state is entangled. This function is in the module `ppt`.

**Call:** `Math::RiceMath::Qinfo::ccnr_norm($da, $db, $rho, $work)`.
Single precision: `ccnr_norm_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$da` | integer | none | the sizes of the two parts, at least 1, with `da*db` at most 64 and `da*da` at most 64. | the sizes of the two parts, at least 1, with `da*db` at most 64 and `da*da` at most 64. |
| `$db` | integer | none | the sizes of the two parts, at least 1, with `da*db` at most 64 and `da*da` at most 64. | the sizes of the two parts, at least 1, with `da*db` at most 64 and `da*da` at most 64. |
| `$rho` | array reference (complex) | none | the joint table, finite and Hermitian. | the joint table, finite and Hermitian. |
| `$work` | array reference (complex, mutable) | none | Work space. Its contents have no result meaning. | At least `2*(da*db)**2+4*da**4` Perl numbers. |

**Result:** Returns a Perl number. One real number, 0 or more, without units. Unit: none.

**Errors:** `Math::RiceMath::Qinfo::Error::InvalidInput`: A size or `rho` is not valid, `work` is too short, or the eigenvalue steps do not converge. Correct the named input or increase the buffer capacity.
`Math::RiceMath::Qinfo::Error::NoValue`: The eigenvalue steps do not converge. Try better scaled input or a different state.
Library loading and call errors are described in [Errors](#errors).

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

my $da = 2;
my $db = 2;
my $rho = [1, 0, (0) x 30];
my $work = [(0) x 96];
my $result = Math::RiceMath::Qinfo::ccnr_norm($da, $db, $rho, $work);
printf "%.6g\n", $result;
```

```text
1
```

**Method:** It sums the square roots of the eigenvalues of the realigned table times its conjugate transpose.

### superoperator_from_choi

**In plain words:** Changes the Choi matrix of a channel into its superoperator. You need it to move between the two forms. This function is in the module `represent`.

**Call:** `Math::RiceMath::Qinfo::superoperator_from_choi($d, $choi, $out)`.
Single precision: `superoperator_from_choi_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$d` | integer | none | the dimension, from 1 to 8. | the dimension, from 1 to 8. |
| `$choi` | array reference (complex) | none | `d` to the fourth power finite complex numbers. | `d` to the fourth power finite complex numbers. |
| `$out` | array reference (complex, mutable) | none | Output buffer. | At least `2*d**4` Perl numbers. |

**Result:** Returns integer `1` on success. The superoperator, written into `out`. Unit: none.

**Errors:** `Math::RiceMath::Qinfo::Error::InvalidInput`: `d` is not valid, `choi` has the wrong size or an entry that is not finite, or `out` is too short. Correct the named input or increase the buffer capacity.
Library loading and call errors are described in [Errors](#errors).

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

my $d = 2;
my $choi = [1, 0, 0, 0, 0, 0, 1, 0, (0) x 16, 1, 0, 0, 0, 0, 0, 1, 0];
my $out = [(0) x 32];
Math::RiceMath::Qinfo::superoperator_from_choi($d, $choi, $out);
print join(" ", map { sprintf "%.6g", $_ } @{$out}), "\n";
```

```text
1 0 0 0 0 0 0 0 0 0 1 0 0 0 0 0 0 0 0 0 1 0 0 0 0 0 0 0 0 0 1 0
```

**Method:** It copies each entry to a new place by a fixed rule.

### choi_from_superoperator

**In plain words:** Changes the superoperator of a channel into its Choi matrix. It is the inverse of `superoperator_from_choi`. This function is in the module `represent`.

**Call:** `Math::RiceMath::Qinfo::choi_from_superoperator($d, $superop, $out)`.
Single precision: `choi_from_superoperator_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$d` | integer | none | the dimension, from 1 to 8. | the dimension, from 1 to 8. |
| `$superop` | array reference (complex) | none | `d` to the fourth power finite complex numbers. | `d` to the fourth power finite complex numbers. |
| `$out` | array reference (complex, mutable) | none | Output buffer. | At least `2*d**4` Perl numbers. |

**Result:** Returns integer `1` on success. The Choi matrix, written into `out`. Unit: none.

**Errors:** `Math::RiceMath::Qinfo::Error::InvalidInput`: `d` is not valid, `superop` has the wrong size or an entry that is not finite, or `out` is too short. Correct the named input or increase the buffer capacity.
Library loading and call errors are described in [Errors](#errors).

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

my $d = 2;
my $superop = [1, 0, (0) x 8, 1, 0, (0) x 8, 1, 0, (0) x 8, 1, 0];
my $out = [(0) x 32];
Math::RiceMath::Qinfo::choi_from_superoperator($d, $superop, $out);
print join(" ", map { sprintf "%.6g", $_ } @{$out}), "\n";
```

```text
1 0 0 0 0 0 1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 1 0 0 0 0 0 1 0
```

**Method:** It copies each entry to a new place by a fixed rule.

### trace_preserving_defect

**In plain words:** Tells you how far a channel is from keeping the total chance equal to 1. 0 means that the channel is exact. This function is in the module `represent`.

**Call:** `Math::RiceMath::Qinfo::trace_preserving_defect($d, $choi)`.
Single precision: `trace_preserving_defect_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$d` | integer | none | the dimension, from 1 to 8. | the dimension, from 1 to 8. |
| `$choi` | array reference (complex) | none | the Choi matrix, `d` to the fourth power finite complex numbers. | the Choi matrix, `d` to the fourth power finite complex numbers. |

**Result:** Returns a Perl number. One real number, 0 or more, without units. Unit: none.

**Errors:** `Math::RiceMath::Qinfo::Error::InvalidInput`: `d` is not valid, or `choi` has the wrong size or an entry that is not finite. Correct the named input or increase the buffer capacity.
Library loading and call errors are described in [Errors](#errors).

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

my $d = 2;
my $choi = [1, 0, 0, 0, 0, 0, 1, 0, (0) x 16, 1, 0, 0, 0, 0, 0, 1, 0];
my $result = Math::RiceMath::Qinfo::trace_preserving_defect($d, $choi);
printf "%.6g\n", $result;
```

```text
0
```

**Method:** It takes the output partial trace of the Choi matrix, subtracts the identity and reports the largest entry size.

### unital_defect

**In plain words:** Tells you how far a channel is from keeping the fully mixed state unchanged. 0 means that it does. This function is in the module `represent`.

**Call:** `Math::RiceMath::Qinfo::unital_defect($d, $choi)`.
Single precision: `unital_defect_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$d` | integer | none | the dimension, from 1 to 8. | the dimension, from 1 to 8. |
| `$choi` | array reference (complex) | none | the Choi matrix, `d` to the fourth power finite complex numbers. | the Choi matrix, `d` to the fourth power finite complex numbers. |

**Result:** Returns a Perl number. One real number, 0 or more, without units. Unit: none.

**Errors:** `Math::RiceMath::Qinfo::Error::InvalidInput`: `d` is not valid, or `choi` has the wrong size or an entry that is not finite. Correct the named input or increase the buffer capacity.
Library loading and call errors are described in [Errors](#errors).

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

my $d = 2;
my $choi = [1, 0, 0, 0, 0, 0, 1, 0, (0) x 16, 1, 0, 0, 0, 0, 0, 1, 0];
my $result = Math::RiceMath::Qinfo::unital_defect($d, $choi);
printf "%.6g\n", $result;
```

```text
0
```

**Method:** It takes the input partial trace of the Choi matrix, subtracts the identity and reports the largest entry size.

### choi_from_kraus

**In plain words:** Turns the Kraus operators of a channel into one big table, the Choi matrix. You need it to study a channel as one table.

**Call:** `Math::RiceMath::Qinfo::choi_from_kraus($d, $kraus, $out)`.
Single precision: `choi_from_kraus_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$d` | integer | none | the dimension, from 1 to 8 (`d*d` at most 64). | the dimension, from 1 to 8 (`d*d` at most 64). |
| `$kraus` | array reference (complex) | none | the operators, each `d*d` finite complex numbers, row-major. | the operators, each `d*d` finite complex numbers, row-major. |
| `$out` | array reference (complex, mutable) | none | Output buffer. | At least `2*d**4` Perl numbers. |

**Result:** Returns integer `1` on success. The Choi matrix, written into `out`, row-major. It is not divided by `d`. Unit: none.

**Errors:** `Math::RiceMath::Qinfo::Error::InvalidInput`: `d` is less than 1 or `d*d` is more than 64, `kraus` is empty, incomplete or not finite, or `out` is too short. Correct the named input or increase the buffer capacity.
Library loading and call errors are described in [Errors](#errors).

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

my $d = 2;
my $kraus = [1, 0, 0, 0, 0, 0, 1, 0];
my $out = [(0) x 32];
Math::RiceMath::Qinfo::choi_from_kraus($d, $kraus, $out);
print join(" ", map { sprintf "%.6g", $_ } @{$out}), "\n";
```

```text
1 0 0 0 0 0 1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 1 0 0 0 0 0 1 0
```

**Method:** It sums, for each operator, the outer product of the operator with its conjugate.

### superoperator_from_kraus

**In plain words:** Turns the Kraus operators of a channel into a table that you can multiply by a state. You need it when you want to apply a channel as one multiplication.

**Call:** `Math::RiceMath::Qinfo::superoperator_from_kraus($d, $kraus, $out)`.
Single precision: `superoperator_from_kraus_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$d` | integer | none | the dimension, from 1 to 8 (`d*d` at most 64). | the dimension, from 1 to 8 (`d*d` at most 64). |
| `$kraus` | array reference (complex) | none | the operators, each `d*d` finite complex numbers, row-major. | the operators, each `d*d` finite complex numbers, row-major. |
| `$out` | array reference (complex, mutable) | none | Output buffer. | At least `2*d**4` Perl numbers. |

**Result:** Returns integer `1` on success. The table, written into `out`, row-major. It works on a state that is stored column by column. Unit: none.

**Errors:** `Math::RiceMath::Qinfo::Error::InvalidInput`: `d` is less than 1 or `d*d` is more than 64, `kraus` is empty, incomplete or not finite, or `out` is too short. Correct the named input or increase the buffer capacity.
Library loading and call errors are described in [Errors](#errors).

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

my $d = 2;
my $kraus = [1, 0, 0, 0, 0, 0, 1, 0];
my $out = [(0) x 32];
Math::RiceMath::Qinfo::superoperator_from_kraus($d, $kraus, $out);
print join(" ", map { sprintf "%.6g", $_ } @{$out}), "\n";
```

```text
1 0 0 0 0 0 0 0 0 0 1 0 0 0 0 0 0 0 0 0 1 0 0 0 0 0 0 0 0 0 1 0
```

**Method:** It sums, for each operator, the product of the conjugate of the operator and the operator.

### ptm_from_kraus

**In plain words:** Turns the Kraus operators of a channel on qubits into a table of real numbers, the Pauli transfer matrix. You need it to see what a channel does to X, Y and Z.

**Call:** `Math::RiceMath::Qinfo::ptm_from_kraus($n_qubits, $kraus, $out, $work)`.
Single precision: `ptm_from_kraus_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$n_qubits` | integer | none | the number of qubits, from 1 to 3. | the number of qubits, from 1 to 3. |
| `$kraus` | array reference (complex) | none | the operators, each `2^n` by `2^n` finite complex numbers. | the operators, each `2^n` by `2^n` finite complex numbers. |
| `$out` | array reference (real, mutable) | none | Output buffer. | At least `d**4` Perl numbers. |
| `$work` | array reference (complex, mutable) | none | Work space. Its contents have no result meaning. | At least `6*d*d` Perl numbers. |

**Result:** Returns integer `1` on success. The real table, written into `out`, row-major. Unit: none.

**Errors:** `Math::RiceMath::Qinfo::Error::InvalidInput`: `n_qubits` is outside 1 to 3, `kraus` is empty, incomplete or not finite, or `out` or `work` is too short. Correct the named input or increase the buffer capacity.
Library loading and call errors are described in [Errors](#errors).

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

my $n_qubits = 1;
my $kraus = [1, 0, 0, 0, 0, 0, 1, 0];
my $out = [(0) x 16];
my $work = [(0) x 24];
Math::RiceMath::Qinfo::ptm_from_kraus($n_qubits, $kraus, $out, $work);
print join(" ", map { sprintf "%.6g", $_ } @{$out}), "\n";
```

```text
1 0 0 0 0 1 0 0 0 0 1 0 0 0 0 1
```

**Method:** It applies the channel to each Pauli string and reads off the part of each Pauli string in the result.

### kraus_from_choi

**In plain words:** Turns the Choi matrix of a channel back into Kraus operators. You need it when you have the big table and want operators.

**Call:** `Math::RiceMath::Qinfo::kraus_from_choi($d, $choi, $out, $work)`.
Single precision: `kraus_from_choi_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$d` | integer | none | the dimension, from 1 to 8 (`d*d` at most 64). | the dimension, from 1 to 8 (`d*d` at most 64). |
| `$choi` | array reference (complex) | none | the Choi matrix, `d` to the fourth power finite complex numbers, Hermitian. | the Choi matrix, `d` to the fourth power finite complex numbers, Hermitian. |
| `$out` | array reference (complex, mutable) | none | Output buffer. | At least `2*d**4` Perl numbers. |
| `$work` | array reference (complex, mutable) | none | Work space. Its contents have no result meaning. | At least `4*d**4` Perl numbers. |

**Result:** Returns an integer count or dimension. The number of operators, and the operators in `out`. The operators are not unique. Unit: none.

**Errors:** `Math::RiceMath::Qinfo::Error::InvalidInput`: `d` is less than 1 or `d*d` is more than 64, `choi` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `out` or `work` is too short, or the steps do not converge. Correct the named input or increase the buffer capacity.
`Math::RiceMath::Qinfo::Error::NoValue`: The eigenvalue steps do not converge. Try better scaled input or a different state.
Library loading and call errors are described in [Errors](#errors).

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

my $d = 2;
my $choi = [1, 0, 0, 0, 0, 0, 1, 0, (0) x 16, 1, 0, 0, 0, 0, 0, 1, 0];
my $out = [(0) x 32];
my $work = [(0) x 64];
my $result = Math::RiceMath::Qinfo::kraus_from_choi($d, $choi, $out, $work);
printf "%.6g\n", $result;
print join(" ", map { sprintf "%.6g", $_ } @{$out}), "\n";
```

```text
1
1 0 0 0 0 0 1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0
```

**Method:** It finds the eigenvalues and eigenvectors of the Choi matrix and scales each eigenvector by the root of its eigenvalue.

### stinespring_from_kraus

**In plain words:** Packs the Kraus operators of a channel into one tall table. The tall table shows the channel as a rotation of a larger system. This function is in the module `represent`.

**Call:** `Math::RiceMath::Qinfo::stinespring_from_kraus($d, $kraus, $out)`.
Single precision: `stinespring_from_kraus_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$d` | integer | none | the dimension. | 1 to 64; `d*n <= 64`. |
| `$kraus` | array reference (complex) | none | the operators, each `d*d` finite complex numbers. | the operators, each `d*d` finite complex numbers. |
| `$out` | array reference (complex, mutable) | none | Output buffer. | At least `2*n*d*d` Perl numbers. |

**Result:** Returns an integer count or dimension. The number of operators, and the tall table in `out`. Unit: none.

**Errors:** `Math::RiceMath::Qinfo::Error::InvalidInput`: `d` is not valid, `kraus` is empty, incomplete or not finite, or `out` is too short. Correct the named input or increase the buffer capacity.
Library loading and call errors are described in [Errors](#errors).

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

my $d = 2;
my $kraus = [1, 0, 0, 0, 0, 0, 1, 0];
my $out = [(0) x 8];
my $result = Math::RiceMath::Qinfo::stinespring_from_kraus($d, $kraus, $out);
printf "%.6g\n", $result;
print join(" ", map { sprintf "%.6g", $_ } @{$out}), "\n";
```

```text
1
1 0 0 0 0 0 1 0
```

**Method:** It places the operators one above the other in a fixed order.

### kraus_from_stinespring

**In plain words:** Takes the Kraus operators back out of the tall table of `stinespring_from_kraus`. This function is in the module `represent`.

**Call:** `Math::RiceMath::Qinfo::kraus_from_stinespring($d, $n, $v, $out)`.
Single precision: `kraus_from_stinespring_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$d` | integer | none | the dimension. | 1 to 64; `d*n <= 64`. |
| `$n` | integer | none | the number of operators. | At least 1; `d*n <= 64`. |
| `$v` | array reference (complex) | none | the tall table, `n*d` by `d`, finite. | the tall table, `n*d` by `d`, finite. |
| `$out` | array reference (complex, mutable) | none | Output buffer. | At least `2*n*d*d` Perl numbers. |

**Result:** Returns integer `1` on success. The `n` operators, written into `out`. Unit: none.

**Errors:** `Math::RiceMath::Qinfo::Error::InvalidInput`: `d` or `n` is not valid, `v` has the wrong size or an entry that is not finite, or `out` is too short. Correct the named input or increase the buffer capacity.
Library loading and call errors are described in [Errors](#errors).

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

my $d = 2;
my $n = 1;
my $v = [1, 0, 0, 0, 0, 0, 1, 0];
my $out = [(0) x 8];
Math::RiceMath::Qinfo::kraus_from_stinespring($d, $n, $v, $out);
print join(" ", map { sprintf "%.6g", $_ } @{$out}), "\n";
```

```text
1 0 0 0 0 0 1 0
```

**Method:** It cuts the tall table into blocks of `d` rows.

### complementary_channel

**In plain words:** Tells you what the surroundings of a system learn when a channel acts on it. This function is in the module `represent`.

**Call:** `Math::RiceMath::Qinfo::complementary_channel($d, $kraus, $rho, $out, $work)`.
Single precision: `complementary_channel_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$d` | integer | none | the dimension. | 1 to 64; `d*n <= 64`. |
| `$kraus` | array reference (complex) | none | the operators, finite. | the operators, finite. |
| `$rho` | array reference (complex) | none | the state, `d*d` finite complex numbers. | the state, `d*d` finite complex numbers. |
| `$out` | array reference (complex, mutable) | none | Output buffer. | At least `2*n*n` Perl numbers. |
| `$work` | array reference (complex, mutable) | none | Work space. Its contents have no result meaning. | At least `2*n*d*d` Perl numbers. |

**Result:** Returns an integer count or dimension. The number of operators `n`, and the `n` by `n` table in `out`. Unit: none.

**Errors:** `Math::RiceMath::Qinfo::Error::InvalidInput`: An input is not valid, or `out` or `work` is too short. Correct the named input or increase the buffer capacity.
Library loading and call errors are described in [Errors](#errors).

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

my $d = 2;
my $kraus = [1, 0, 0, 0, 0, 0, 1, 0];
my $rho = [1, 0, 0, 0, 0, 0, 0, 0];
my $out = [(0) x 2];
my $work = [(0) x 8];
my $result = Math::RiceMath::Qinfo::complementary_channel($d, $kraus, $rho, $out, $work);
printf "%.6g\n", $result;
print join(" ", map { sprintf "%.6g", $_ } @{$out}), "\n";
```

```text
1
1 0
```

**Method:** It computes the trace of K_m times `rho` times the conjugate transpose of K_l for each pair of operators.

### density_from_ket

**In plain words:** Turns the list of numbers of a pure state into its density matrix. You need it when other functions ask for a density matrix and you have a ket.

**Call:** `Math::RiceMath::Qinfo::density_from_ket($d, $ket, $out)`.
Single precision: `density_from_ket_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$d` | integer | none | the dimension, from 1 to 64. | the dimension, from 1 to 64. |
| `$ket` | array reference (complex) | none | exactly `d` finite complex numbers, without units. Make the length 1 first if you want trace 1. | exactly `d` finite complex numbers, without units. Make the length 1 first if you want trace 1. |
| `$out` | array reference (complex, mutable) | none | Output buffer. | At least `2*d*d` Perl numbers. |

**Result:** Returns integer `1` on success. The density matrix, written into `out`, row-major. Unit: none.

**Errors:** `Math::RiceMath::Qinfo::Error::InvalidInput`: `d` is outside 1 to 64, `ket` does not have `d` entries or has an entry that is not finite, or `out` is too short. Correct the named input or increase the buffer capacity.
Library loading and call errors are described in [Errors](#errors).

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

my $d = 2;
my $ket = [1, 0, 0, 0];
my $out = [(0) x 8];
Math::RiceMath::Qinfo::density_from_ket($d, $ket, $out);
print join(" ", map { sprintf "%.6g", $_ } @{$out}), "\n";
```

```text
1 0 0 0 0 0 0 0
```

**Method:** It multiplies the ket by its own conjugate, entry by entry.

### purity

**In plain words:** Tells you how pure a state is. 1 means that you know the state exactly. You need it as a quick check of how much noise a state has.

**Call:** `Math::RiceMath::Qinfo::purity($d, $rho)`.
Single precision: `purity_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `$d` | integer | none | the dimension, from 1 to 64. | the dimension, from 1 to 64. |
| `$rho` | array reference (complex) | none | the density matrix, `d*d` finite complex numbers, Hermitian, without units. | the density matrix, `d*d` finite complex numbers, Hermitian, without units. |

**Result:** Returns a Perl number. One real number. For a normal state it is from 1 divided by `d` up to 1. Unit: none.

**Errors:** `Math::RiceMath::Qinfo::Error::InvalidInput`: `d` is outside 1 to 64, or `rho` has the wrong size, has an entry that is not finite, or is not Hermitian. Correct the named input or increase the buffer capacity.
Library loading and call errors are described in [Errors](#errors).

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Qinfo ();

my $d = 2;
my $rho = [1, 0, 0, 0, 0, 0, 0, 0];
my $result = Math::RiceMath::Qinfo::purity($d, $rho);
printf "%.6g\n", $result;
```

```text
1
```

**Method:** It takes the trace of `rho` times `rho`.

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


## Number types

Perl numbers use double precision in the default calls. The `_f32` calls use single precision internally.
They widen each result back to a Perl number. More digits in the print format do not add precision.
All math functions use the same libm operations as the Rust core.
Inputs must be finite: do not pass infinity or a not-a-number value.
Integer arguments must be nonnegative whole numbers in the stated range.
Use the full storage sizes in the tables. Do not share mutable buffers.

For a Hermitian input, opposite entries must be complex conjugates.
The tolerance is `64*epsilon*m`, where `m` is the largest real or imaginary entry part.
The functions then use the lower triangle and the real diagonal.
For positive semidefinite inputs, eigenvalues within `8*d*epsilon*max_abs_eigenvalue` count as zero.
A more negative eigenvalue is an input error.
`epsilon` is `2^-52` for double precision and `2^-23` for single precision.

## Accuracy

The core results were compared with separate calculations at 60 decimal digits.
They were also checked with NumPy and SciPy in double precision and with mathematical properties.
The Perl tests compare both precisions with the Rust result bits, error codes and fields.
These checks cover the recorded inputs. They are not an error bound for every possible input.

The largest recorded scaled error is in the Bures distance: 498203.962 units of
`epsilon*scale` for double precision and 7.771 for single precision.
Here `scale` is the largest of 1, the reference result size, and the input length measured by its Euclidean norm.
The limits for those checks are 4194304 and 64 units, respectively.
The Bures distance can lose about half the digits when two states are almost equal.
The [accuracy report](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/validation-report.json) gives the recorded errors for each core function.

## Release notes

### Unreleased

The Perl module is available as source in this repository.
It calls the C library and provides both number precisions.
No Perl package is in a registry.

Read the full [release notes](https://github.com/ricemath/ricemath-qinfo/blob/main/CHANGELOG.md).

## Help

Report problems or ask for help on the [issues page](https://github.com/ricemath/ricemath-qinfo/issues).

## Technical notes

FFI::Platypus calls the C ABI without a second implementation of the mathematics.
It is the only runtime dependency (version 2.00 or newer); Perl 5.20 or newer
is required. Test2::V0 is a test dependency. The C library delegates to the
Rust core, including its input checks and libm operations. The fixture replay
checks both precisions against the Rust result bits, error codes and fields.
See [the C library](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/c-api.md) for native storage and status conventions.


Run `tools/gate.sh` from the repository root. Its Perl steps syntax-check
all modules, scripts and tests with `perl -c`; check module POD with
`podchecker -warnings -warnings`; run perlcritic at severity 3 using
`perl/.perlcriticrc`; require perltidy output with `perl/.perltidyrc` to match
each file; and run `prove -I perl/lib -r perl/t` with the C library and Rust
fixture result stream. The gate requires the listed tools and Perl dependencies. Tests use Test2::V0, not pytest.
A lint exception has the exact form
`## no critic (Policy::Name) -- reason` and applies to the smallest scope.

To run the tests after building the C library:

```sh
mkdir -p target/perl
cargo run --offline --locked -j 2 --quiet -p ricemath-qinfo-wasm --example fixture_results > target/perl/fixture_results.tsv
export RICEMATH_QINFO_RESULTS="$PWD/target/perl/fixture_results.tsv"
prove -I perl/lib -r perl/t
```

`perl/t/20-docs.t` extracts every Perl example and compares its output with the next text block.
It also checks all function sections and all exports.
`perl/t/21-dist.t` copies the distribution into a temporary directory outside
the checkout, runs `perl Makefile.PL`, `make distcheck`, and `make dist`, and
checks the archive includes the example and new tests. It skips with a reason
when make is absent, limits command execution to 50 seconds, and cleans its
temporary directory. It leaves no build products in the checkout.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-qinfo/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-qinfo/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
