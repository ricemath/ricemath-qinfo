# Math::RiceMath::Qinfo, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-qinfo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-qinfo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-qinfo/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-qinfo/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#vb)

ricemath-qinfo is a library of ready-made calculations about quantum information. Quantum information is the science of storing and moving data in very small physical systems, such as a single atom or a particle of light. A person who builds or tests such a system needs numbers that say what state it is in, how much noise hurts it, and how strongly its parts are linked. This library gives those numbers. Students, researchers and engineers use it, and so do programmers who write tools for them. For example, you can give the library the description of two atoms and ask how strongly they are linked. The library gives you one number between 0 and 1. The library does not make random numbers and does not use a network. You give it plain lists of numbers, and it gives you plain numbers back.

`Math::RiceMath::Qinfo` is the Perl module of this library. Version 0.1.1 is a source distribution in the `perl/` folder of the repository. It is not on CPAN. It has 54 functions. Each one has a double precision name (`f64`) and a single precision twin that ends in `_f32`. The module calls the C library through `FFI::Platypus`, so the results are the same as the results of the Rust code.

## Install

Perl 5.20 or newer is needed, and the Perl module `FFI::Platypus` version 2.00 or newer. Linux and macOS are the platforms of this page. The shared C library is built from the repository and is not in the Perl tarball.

1. Get a checkout of the repository: `git clone https://github.com/ricemath/ricemath-qinfo` and `cd ricemath-qinfo`.
2. Build the shared C library with Cargo (the Rust build tool):

```sh
cargo build --release -p ricemath-qinfo-capi
export RICEMATH_QINFO_LIB="$PWD/target/release/libricemath_qinfo_capi.so"
```

3. On macOS the library is `libricemath_qinfo_capi.dylib`. Set `RICEMATH_QINFO_LIB` to that file.
4. Use the module straight from the checkout:

```sh
perl -Iperl/lib perl/examples/example.pl
```

5. Or install it with the usual steps, from inside `perl/`, with the same `RICEMATH_QINFO_LIB` set:

```sh
perl Makefile.PL
make
make test
make install
```

The loader first checks the file that `RICEMATH_QINFO_LIB` names. Then it checks `target/release/` in the checkout. If it finds no file, it throws `Math::RiceMath::Qinfo::Error::LibraryNotFound` with both places in the message. The library loads on the first call.

Import the functions that you need. The module exports no name by default:

```perl
use Math::RiceMath::Qinfo qw(purity);
```

You can also call a function with its full name, for example `Math::RiceMath::Qinfo::purity(...)`.

## Quick start

Program 1 makes a pure qubit, measures its purity, depolarizes it (adds noise until it is fully mixed), and prints its entropy and Bloch vector. It also catches one error. Run it with `perl -Iperl/lib perl/examples/example.pl`.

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

Output:

<!-- expected output of perl/examples/example.pl -->
```text
pure state purity: 1
mixed state entropy (bits): 1
mixed state Bloch vector: 0 0 0
caught error: invalid_input field=d
```

Program 2 shows an error. A call with dimension 0 throws an exception object. The program catches it with `eval` and prints its fields.

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(purity);

my $ok = eval { purity( 0, [] ); 1 };
if ( !$ok ) {
    my $error = $@;
    die $error if !ref $error || !$error->isa('Math::RiceMath::Qinfo::Error');
    printf "class: %s\n", ref $error;
    printf "kind: %s\n", $error->kind_name;
    printf "field: %s\n", $error->field;
    printf "position: %d\n", $error->position;
    printf "text: %s\n", $error;
}
```

Output:

```text
class: Math::RiceMath::Qinfo::Error::InvalidInput
kind: invalid_input
field: d
position: 0
text: invalid_input in d: must be in 1 ..= MAX_DIM
```

## Functions

How to read a function call:

- A complex array is a flat array reference of reals: `[re, im, re, im, ...]`. A matrix is row-major. A `d` by `d` matrix has `2*d*d` numbers. A ket has `2*d` numbers.
- A real array has one number for each entry. A size or a code array holds integers.
- You size each output and work array before the call, for example `[ (0) x (2*d*d) ]`. The call fills it in place. Do not give the same array as two arguments.
- The call copies the output back only after it succeeds.
- Each function has a twin that ends in `_f32`. It takes the same arguments in the same order. It packs the inputs as single precision and gives its results as Perl numbers.

The index below lists each function. A name links to its section.

| Function | Single precision twin | Arguments in order | What it gives |
|---|---|---|---|
| [`bloch_vector`](#bloch_vector) | `bloch_vector_f32` | `rho` | Tells you where the state of one qubit sits in the Bloch ball. |
| [`density_from_bloch`](#density_from_bloch) | `density_from_bloch_f32` | `r, out` | Builds the density matrix of one qubit from its three Bloch numbers. |
| [`pauli_expectation`](#pauli_expectation) | `pauli_expectation_f32` | `paulis, rho` | Tells you the average result of a Pauli measurement on a state. |
| [`gell_mann_vector`](#gell_mann_vector) | `gell_mann_vector_f32` | `d, rho, out` | Tells you the coordinates of a state that has more than two levels. |
| [`density_from_gell_mann`](#density_from_gell_mann) | `density_from_gell_mann_f32` | `d, r, out` | Builds a density matrix back from the coordinates of `gell_mann_vector`. |
| [`qubit_channel_kraus`](#qubit_channel_kraus) | `qubit_channel_kraus_f32` | `channel, p, out` | Gives you the Kraus operators of a common kind of noise on one qubit. |
| [`pauli_channel_kraus`](#pauli_channel_kraus) | `pauli_channel_kraus_f32` | `px, py, pz, out` | Gives you the Kraus operators of noise that flips a qubit by X, Y or Z with chances that you choose. |
| [`generalized_amplitude_damping_kraus`](#generalized_amplitude_damping_kraus) | `generalized_amplitude_damping_kraus_f32` | `gamma, p, out` | Gives you the Kraus operators of a qubit that loses energy to a warm surrounding. |
| [`apply_kraus`](#apply_kraus) | `apply_kraus_f32` | `d, kraus, rho, out, work` | Applies a channel to a state and gives you the new state. |
| [`depolarize`](#depolarize) | `depolarize_f32` | `d, p, rho, out` | Mixes a state with pure noise. |
| [`process_fidelity`](#process_fidelity) | `process_fidelity_f32` | `d, kraus, target` | Tells you how close a noisy channel is to the gate that you wanted. |
| [`average_gate_fidelity`](#average_gate_fidelity) | `average_gate_fidelity_f32` | `d, kraus, target` | Tells you how well a channel acts on an average input, compared with the gate that you wanted. |
| [`kron`](#kron) | `kron_f32` | `da, a, db, b, out` | Joins two systems into one bigger system. |
| [`partial_trace`](#partial_trace) | `partial_trace_f32` | `da, db, keep, rho, out` | Cuts one part away from a two-part system and keeps the other. |
| [`partial_trace_multi`](#partial_trace_multi) | `partial_trace_multi_f32` | `dims, keep, rho, out` | Cuts away any set of parts from a system that has many parts. |
| [`permute_subsystems`](#permute_subsystems) | `permute_subsystems_f32` | `dims, perm, rho, out` | Changes the order of the parts of a system. |
| [`concurrence`](#concurrence) | `concurrence_f32` | `rho, work` | Tells you how strongly two qubits are linked. |
| [`entanglement_of_formation`](#entanglement_of_formation) | `entanglement_of_formation_f32` | `rho, work` | Tells you how many bits of entanglement two qubits hold. |
| [`concurrence_pure`](#concurrence_pure) | `concurrence_pure_f32` | `psi` | Tells you how strongly two qubits are linked when you know their pure state exactly. |
| [`i_concurrence`](#i_concurrence) | `i_concurrence_f32` | `da, db, psi` | Tells you how strongly the two parts of a pure state are linked, when the parts can be larger than a qubit. |
| [`partial_transpose`](#partial_transpose) | `partial_transpose_f32` | `da, db, which, rho, out` | Flips one part of a two-part state and keeps the other. |
| [`negativity`](#negativity) | `negativity_f32` | `da, db, rho, work` | Tells you how entangled two parts are, for parts of any size. |
| [`log_negativity`](#log_negativity) | `log_negativity_f32` | `da, db, rho, work` | Tells you the entanglement of two parts as a number of bits. |
| [`realign`](#realign) | `realign_f32` | `da, db, rho, out` | Rearranges the entries of a two-part state into a new table. |
| [`ccnr_norm`](#ccnr_norm) | `ccnr_norm_f32` | `da, db, rho, work` | Gives you a number that can show that a state is entangled. |
| [`fidelity`](#fidelity) | `fidelity_f32` | `d, rho, sigma, work` | Tells you how much two states look alike. |
| [`trace_distance`](#trace_distance) | `trace_distance_f32` | `d, rho, sigma, work` | Tells you how well an observer can tell two states apart. |
| [`bures_distance`](#bures_distance) | `bures_distance_f32` | `d, rho, sigma, work` | Tells you how far apart two states are, as a true distance that comes from the fidelity. |
| [`hilbert_schmidt_distance`](#hilbert_schmidt_distance) | `hilbert_schmidt_distance_f32` | `d, rho, sigma` | Tells you how far apart two tables are, entry by entry. |
| [`jensen_shannon_divergence`](#jensen_shannon_divergence) | `jensen_shannon_divergence_f32` | `d, rho, sigma, work` | Tells you how different two states are, on a scale from 0 to 1 bit. |
| [`hermitian_eigenvalues`](#hermitian_eigenvalues) | `hermitian_eigenvalues_f32` | `d, a, values, work` | Gives you the eigenvalues of a Hermitian table, from small to large. |
| [`hermitian_eigen`](#hermitian_eigen) | `hermitian_eigen_f32` | `d, a, values, vectors, work` | Gives you the eigenvalues and the eigenvectors of a Hermitian table. |
| [`psd_sqrt`](#psd_sqrt) | `psd_sqrt_f32` | `d, a, out, work` | Gives you the square root of a table that has no negative eigenvalue. |
| [`shannon_entropy`](#shannon_entropy) | `shannon_entropy_f32` | `p` | Tells you how uncertain a set of chances is. |
| [`von_neumann_entropy`](#von_neumann_entropy) | `von_neumann_entropy_f32` | `d, rho, work` | Tells you how mixed a quantum state is. |
| [`renyi_entropy`](#renyi_entropy) | `renyi_entropy_f32` | `d, alpha, rho, work` | Tells you how mixed a state is, with a setting that you choose. |
| [`relative_entropy`](#relative_entropy) | `relative_entropy_f32` | `d, rho, sigma, work` | Tells you how bad it is to take one state for another. |
| [`conditional_entropy`](#conditional_entropy) | `conditional_entropy_f32` | `da, db, rho, work` | Tells you how much uncertainty is left in part A when you know part B. |
| [`mutual_information`](#mutual_information) | `mutual_information_f32` | `da, db, rho, work` | Tells you how much part A and part B know about each other. |
| [`haar_state`](#haar_state) | `haar_state_f32` | `d, normals, out` | Turns random numbers into a random pure state of a system. |
| [`haar_unitary`](#haar_unitary) | `haar_unitary_f32` | `d, normals, out` | Turns random numbers into a random rotation of a system. |
| [`choi_from_kraus`](#choi_from_kraus) | `choi_from_kraus_f32` | `d, kraus, out` | Turns the Kraus operators of a channel into one big table, the Choi matrix. |
| [`superoperator_from_kraus`](#superoperator_from_kraus) | `superoperator_from_kraus_f32` | `d, kraus, out` | Turns the Kraus operators of a channel into a table that you can multiply by a state. |
| [`ptm_from_kraus`](#ptm_from_kraus) | `ptm_from_kraus_f32` | `n_qubits, kraus, out, work` | Turns the Kraus operators of a channel on qubits into a table of real numbers, the Pauli transfer matrix. |
| [`kraus_from_choi`](#kraus_from_choi) | `kraus_from_choi_f32` | `d, choi, out, work` | Turns the Choi matrix of a channel back into Kraus operators. |
| [`superoperator_from_choi`](#superoperator_from_choi) | `superoperator_from_choi_f32` | `d, choi, out` | Changes the Choi matrix of a channel into its superoperator. |
| [`choi_from_superoperator`](#choi_from_superoperator) | `choi_from_superoperator_f32` | `d, superop, out` | Changes the superoperator of a channel into its Choi matrix. |
| [`trace_preserving_defect`](#trace_preserving_defect) | `trace_preserving_defect_f32` | `d, choi` | Tells you how far a channel is from keeping the total chance equal to 1. |
| [`unital_defect`](#unital_defect) | `unital_defect_f32` | `d, choi` | Tells you how far a channel is from keeping the fully mixed state unchanged. |
| [`stinespring_from_kraus`](#stinespring_from_kraus) | `stinespring_from_kraus_f32` | `d, kraus, out` | Packs the Kraus operators of a channel into one tall table. |
| [`kraus_from_stinespring`](#kraus_from_stinespring) | `kraus_from_stinespring_f32` | `d, n, v, out` | Takes the Kraus operators back out of the tall table of `stinespring_from_kraus`. |
| [`complementary_channel`](#complementary_channel) | `complementary_channel_f32` | `d, kraus, rho, out, work` | Tells you what the surroundings of a system learn when a channel acts on it. |
| [`density_from_ket`](#density_from_ket) | `density_from_ket_f32` | `d, ket, out` | Turns the list of numbers of a pure state into its density matrix. |
| [`purity`](#purity) | `purity_f32` | `d, rho` | Tells you how pure a state is. |

#### Qubit pictures and Pauli values

### `bloch_vector`

- **In plain words:** Tells you where the state of one qubit sits in the Bloch ball. You need it when you want to see a qubit state as three simple numbers.

- **Call:** `Math::RiceMath::Qinfo::bloch_vector( $rho )`. Single precision: `bloch_vector_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | array ref of numbers (complex, `re, im` pairs) | none | the density matrix of one qubit, 4 complex numbers, row-major, without units. | All numbers must be finite. The table must be Hermitian. |

- **Result:** Perl value: three-real array reference. Three real numbers (x, y, z), without units. For a normal state each one is between -1 and 1.
- **Errors:** The call throws `Math::RiceMath::Qinfo::Error::InvalidInput` (kind `invalid_input`; `field` names the input) when it fails. Cause: `rho` does not have 4 entries, an entry is not a finite number, or the table is not Hermitian. Correct that input and call again. A wrong number of arguments croaks with the usage text.
- **Example:**

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(bloch_vector);

my $rho = [ 0.75, 0, 0, 0, 0, 0, 0.25, 0 ];
printf "%.6g %.6g %.6g\n", @{ bloch_vector($rho) };
```

Output:

```text
0 0 0.5
```

- **Method:** It reads the Pauli X, Y and Z values straight from the entries of the table.

### `density_from_bloch`

- **In plain words:** Builds the density matrix of one qubit from its three Bloch numbers. You need it when you start from a point in the Bloch ball.

- **Call:** `Math::RiceMath::Qinfo::density_from_bloch( $r, $out )`. Single precision: `density_from_bloch_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r` | array ref of numbers | none | three finite real numbers (x, y, z), without units. | A normal state has a length of at most 1, but the function does not check this. |
  | `out` | array ref of numbers (output) | none | Output array. The call fills it in place. | Size: 8 numbers. |

- **Result:** Perl value: returns 1. The 4 entries of the 2 by 2 density matrix, written into `out`, row-major.
- **Errors:** The call throws `Math::RiceMath::Qinfo::Error::InvalidInput` (kind `invalid_input`; `field` names the input) when it fails. Cause: a number of `r` is not finite, or `out` has fewer than 4 entries. Correct that input and call again. A wrong number of arguments croaks with the usage text.
- **Example:**

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(density_from_bloch);

my $out = [ (0) x 8 ];
density_from_bloch( [ 0, 0, 1 ], $out );
print join( q{ }, map { sprintf '%.4g', $_ } @{$out} ), "\n";
```

Output:

```text
1 0 0 -0 0 0 0 0
```

- **Method:** It adds the identity and x, y and z times the Pauli matrices, and halves the sum.

### `pauli_expectation`

- **In plain words:** Tells you the average result of a Pauli measurement on a state. You need it when you measure X, Y or Z on each qubit and want the mean value.

- **Call:** `Math::RiceMath::Qinfo::pauli_expectation( $paulis, $rho )`. Single precision: `pauli_expectation_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `paulis` | array ref of integers | none | a list of 1 to 6 Pauli letters (I, X, Y or Z), one for each qubit. | The first letter acts on the first qubit. |
  | `rho` | array ref of numbers (complex, `re, im` pairs) | none | the density matrix, with 2 to the power of the list length on each side, row-major, finite and Hermitian, without units. | none stated |

- **Result:** Perl value: scalar. One real number, without units. For a normal state it is between -1 and 1.
- **Errors:** The call throws `Math::RiceMath::Qinfo::Error::InvalidInput` (kind `invalid_input`; `field` names the input) when it fails. Cause: the list of Pauli letters is empty or longer than 6, or `rho` has the wrong size, has an entry that is not finite, or is not Hermitian. Correct that input and call again. A wrong number of arguments croaks with the usage text.
- **Example:**

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(pauli_expectation density_from_ket);

my $s = sqrt 0.5;
my $rho = [ (0) x 32 ];
density_from_ket( 4, [ $s, 0, 0, 0, 0, 0, $s, 0 ], $rho );
printf "%.6g\n", pauli_expectation( [ 3, 3 ], $rho );
```

Output:

```text
1
```

- **Method:** It sums the matching entries of `rho` with their signs, and it never builds the big Pauli table.

### `gell_mann_vector`

- **In plain words:** Tells you the coordinates of a state that has more than two levels. It does for a bigger system what the Bloch vector does for a qubit. This function is in the module `bloch`.

- **Call:** `Math::RiceMath::Qinfo::gell_mann_vector( $d, $rho, $out )`. Single precision: `gell_mann_vector_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | integer | none | the dimension, from 2 to 64. | none stated |
  | `rho` | array ref of numbers (complex, `re, im` pairs) | none | the density matrix, `d` times `d` complex numbers, row-major, finite and Hermitian, without units. | none stated |
  | `out` | array ref of numbers (output) | none | Output array. The call fills it in place. | Size: d*d-1 numbers. |

- **Result:** Perl value: returns 1. `d*d-1` real numbers, written into `out`. For `d` = 2 they are the three Bloch numbers.
- **Errors:** The call throws `Math::RiceMath::Qinfo::Error::InvalidInput` (kind `invalid_input`; `field` names the input) when it fails. Cause: `d` is outside 2 to 64, `rho` has the wrong size, has an entry that is not finite, or is not Hermitian, or `out` is too short. Correct that input and call again. A wrong number of arguments croaks with the usage text.
- **Example:**

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(gell_mann_vector);

my $rho = [ 0.5, 0, 0, 0, 0, 0, 0, 0, 0.3, 0, 0, 0, 0, 0, 0, 0, 0.2, 0 ];
my $out = [ (0) x 8 ];
gell_mann_vector( 3, $rho, $out );
print join( q{ }, map { sprintf '%.4g', $_ } @{$out} ), "\n";
```

Output:

```text
0 0 0 0 0 0 0.2 0.2309
```

- **Method:** It takes the trace of `rho` times each of the Gell-Mann matrices.

### `density_from_gell_mann`

- **In plain words:** Builds a density matrix back from the coordinates of `gell_mann_vector`. You need it to return from the coordinates to the table. This function is in the module `bloch`.

- **Call:** `Math::RiceMath::Qinfo::density_from_gell_mann( $d, $r, $out )`. Single precision: `density_from_gell_mann_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | integer | none | the dimension, from 2 to 64. | none stated |
  | `r` | array ref of numbers | none | `d*d-1` finite real numbers, without units. | none stated |
  | `out` | array ref of numbers (output) | none | Output array. The call fills it in place. | Size: 2*d*d numbers. |

- **Result:** Perl value: returns 1. The density matrix with trace 1, written into `out`, row-major.
- **Errors:** The call throws `Math::RiceMath::Qinfo::Error::InvalidInput` (kind `invalid_input`; `field` names the input) when it fails. Cause: `d` is outside 2 to 64, `r` has the wrong length or an entry that is not finite, or `out` is too short. Correct that input and call again. A wrong number of arguments croaks with the usage text.
- **Example:**

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(density_from_gell_mann);

my $out = [ (0) x 8 ];
density_from_gell_mann( 2, [ 0, 0, 1 ], $out );
print join( q{ }, map { sprintf '%.4g', $_ } @{$out} ), "\n";
```

Output:

```text
1 0 0 -0 0 0 0 0
```

- **Method:** It adds the identity divided by `d` and each coordinate times its Gell-Mann matrix, halved.

#### Noise and channels

### `qubit_channel_kraus`

- **In plain words:** Gives you the Kraus operators of a common kind of noise on one qubit. You need them when you want to apply that noise to a state.

- **Call:** `Math::RiceMath::Qinfo::qubit_channel_kraus( $channel, $p, $out )`. Single precision: `qubit_channel_kraus_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `channel` | integer | none | the kind of noise (bit flip, phase flip, bit and phase flip, depolarizing, amplitude damping or phase damping). | none stated |
  | `p` | number | none | the strength of the noise, without units, from 0 to 1. | none stated |
  | `out` | array ref of numbers (output) | none | Output array. The call fills it in place. | Size: 32 numbers. |

- **Result:** Perl value: integer count/dimension. The number of operators (2 to 4). The operators are written into `out`, each as 4 numbers, row-major.
- **Errors:** The call throws `Math::RiceMath::Qinfo::Error::InvalidInput` (kind `invalid_input`; `field` names the input) when it fails. Cause: `p` is not finite or is outside 0 to 1, or `out` has fewer than 16 entries. Correct that input and call again. A wrong number of arguments croaks with the usage text.
- **Example:**

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(qubit_channel_kraus);

my $out = [ (0) x 32 ];
my $c = qubit_channel_kraus( 3, 0.2, $out );
print "operators: $c\n";
```

Output:

```text
operators: 4
```

- **Method:** It writes the standard operators of the chosen noise, scaled by the square roots of `p` and 1 - `p`.

### `pauli_channel_kraus`

- **In plain words:** Gives you the Kraus operators of noise that flips a qubit by X, Y or Z with chances that you choose. You need it when the three chances differ. This function is in the module `channel`.

- **Call:** `Math::RiceMath::Qinfo::pauli_channel_kraus( $px, $py, $pz, $out )`. Single precision: `pauli_channel_kraus_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `px` | number | none | the chances of X, Y and Z errors, without units, each from 0 to 1. | Their sum must not be more than 1. |
  | `py` | number | none | the chances of X, Y and Z errors, without units, each from 0 to 1. | Their sum must not be more than 1. |
  | `pz` | number | none | the chances of X, Y and Z errors, without units, each from 0 to 1. | Their sum must not be more than 1. |
  | `out` | array ref of numbers (output) | none | Output array. The call fills it in place. | Size: 32 numbers. |

- **Result:** Perl value: integer count/dimension. The number of operators (4). They are written into `out`, each as 4 numbers.
- **Errors:** The call throws `Math::RiceMath::Qinfo::Error::InvalidInput` (kind `invalid_input`; `field` names the input) when it fails. Cause: a chance is not finite or is outside 0 to 1, the sum is more than 1, or `out` has fewer than 16 entries. Correct that input and call again. A wrong number of arguments croaks with the usage text.
- **Example:**

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(pauli_channel_kraus);

my $out = [ (0) x 32 ];
my $c = pauli_channel_kraus( 0.1, 0.1, 0.1, $out );
print "operators: $c\n";
```

Output:

```text
operators: 4
```

- **Method:** It scales the identity and the three Pauli matrices by the square roots of the chances.

### `generalized_amplitude_damping_kraus`

- **In plain words:** Gives you the Kraus operators of a qubit that loses energy to a warm surrounding. You need it to model a qubit that relaxes toward a mixed state. This function is in the module `channel`.

- **Call:** `Math::RiceMath::Qinfo::generalized_amplitude_damping_kraus( $gamma, $p, $out )`. Single precision: `generalized_amplitude_damping_kraus_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | number | none | the damping, without units, from 0 to 1. | none stated |
  | `p` | number | none | the share of the first level in the final state, without units, from 0 to 1. | none stated |
  | `out` | array ref of numbers (output) | none | Output array. The call fills it in place. | Size: 32 numbers. |

- **Result:** Perl value: integer count/dimension. The number of operators (4). They are written into `out`, each as 4 numbers.
- **Errors:** The call throws `Math::RiceMath::Qinfo::Error::InvalidInput` (kind `invalid_input`; `field` names the input) when it fails. Cause: `gamma` or `p` is not finite or is outside 0 to 1, or `out` has fewer than 16 entries. Correct that input and call again. A wrong number of arguments croaks with the usage text.
- **Example:**

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(generalized_amplitude_damping_kraus);

my $out = [ (0) x 32 ];
my $c = generalized_amplitude_damping_kraus( 0.3, 0.5, $out );
print "operators: $c\n";
```

Output:

```text
operators: 4
```

- **Method:** It writes the four standard operators of this noise from `gamma` and `p`.

### `apply_kraus`

- **In plain words:** Applies a channel to a state and gives you the new state. You need it to see what a noise does to a state.

- **Call:** `Math::RiceMath::Qinfo::apply_kraus( $d, $kraus, $rho, $out, $work )`. Single precision: `apply_kraus_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | integer | none | the dimension, from 1 to 64. | none stated |
  | `kraus` | array ref of numbers (complex, `re, im` pairs) | none | the operators, one after the other, each `d` times `d` complex numbers, row-major, finite. | none stated |
  | `rho` | array ref of numbers (complex, `re, im` pairs) | none | the state, `d*d` finite complex numbers. | none stated |
  | `out` | array ref of numbers (output) | none | Output array. The call fills it in place. | Size: 2*d*d numbers. |
  | `work` | array ref of numbers (scratch) | none | Scratch array. The call uses it for its own steps. Its content after the call has no meaning. | Size: 2*d*d numbers. |

- **Result:** Perl value: returns 1. The new table, written into `out`, row-major.
- **Errors:** The call throws `Math::RiceMath::Qinfo::Error::InvalidInput` (kind `invalid_input`; `field` names the input) when it fails. Cause: `d` is outside 1 to 64, `kraus` is empty, is not a whole number of blocks, or has an entry that is not finite, `rho` has the wrong size or an entry that is not finite, or `out` or `work` is too short. Correct that input and call again. A wrong number of arguments croaks with the usage text.
- **Example:**

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(apply_kraus qubit_channel_kraus);

my $k = [ (0) x 32 ];
my $n = qubit_channel_kraus( 0, 0.25, $k );
my $kraus = [ @{$k}[ 0 .. 8 * $n - 1 ] ];
my $rho = [ 1, 0, 0, 0, 0, 0, 0, 0 ];
my ( $out, $work ) = ( [ (0) x 8 ], [ (0) x 8 ] );
apply_kraus( 2, $kraus, $rho, $out, $work );
print join( q{ }, map { sprintf '%.4g', $_ } @{$out} ), "\n";
```

Output:

```text
0.75 0 0 0 0 0 0.25 0
```

- **Method:** It sums K times `rho` times the conjugate transpose of K, for each operator K.

### `depolarize`

- **In plain words:** Mixes a state with pure noise. You need it to model white noise on a system of any size.

- **Call:** `Math::RiceMath::Qinfo::depolarize( $d, $p, $rho, $out )`. Single precision: `depolarize_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | integer | none | the dimension, from 1 to 64. | none stated |
  | `p` | number | none | the share of noise, without units, from 0 to 1. | 0 keeps the state and 1 gives the fully mixed state. |
  | `rho` | array ref of numbers (complex, `re, im` pairs) | none | the state, `d*d` finite complex numbers. | none stated |
  | `out` | array ref of numbers (output) | none | Output array. The call fills it in place. | Size: 2*d*d numbers. |

- **Result:** Perl value: returns 1. The new table, written into `out`, row-major.
- **Errors:** The call throws `Math::RiceMath::Qinfo::Error::InvalidInput` (kind `invalid_input`; `field` names the input) when it fails. Cause: `d` is outside 1 to 64, `p` is not finite or is outside 0 to 1, `rho` has the wrong size or an entry that is not finite, or `out` is too short. Correct that input and call again. A wrong number of arguments croaks with the usage text.
- **Example:**

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(depolarize);

my $rho = [ 1, 0, 0, 0, 0, 0, 0, 0 ];
my $out = [ (0) x 8 ];
depolarize( 2, 0.5, $rho, $out );
print join( q{ }, map { sprintf '%.4g', $_ } @{$out} ), "\n";
```

Output:

```text
0.75 0 0 0 0 0 0.25 0
```

- **Method:** It computes (1 - `p`) times `rho` plus `p` times the trace of `rho` times the identity divided by `d`.

### `process_fidelity`

- **In plain words:** Tells you how close a noisy channel is to the gate that you wanted. You need it to score a gate on real hardware. This function is in the module `channel`.

- **Call:** `Math::RiceMath::Qinfo::process_fidelity( $d, $kraus, $target )`. Single precision: `process_fidelity_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | integer | none | the dimension, from 1 to 64. | none stated |
  | `kraus` | array ref of numbers (complex, `re, im` pairs) | none | the operators of the channel, `d` times `d` blocks, finite. | none stated |
  | `target` | array ref of numbers (complex, `re, im` pairs) | none | the table of the wanted gate, `d*d` finite complex numbers. | none stated |

- **Result:** Perl value: scalar. One real number, without units. 1 means the channel is the gate.
- **Errors:** The call throws `Math::RiceMath::Qinfo::Error::InvalidInput` (kind `invalid_input`; `field` names the input) when it fails. Cause: `d` is outside 1 to 64, `kraus` is empty, incomplete or not finite, or `target` has the wrong size or an entry that is not finite. Correct that input and call again. A wrong number of arguments croaks with the usage text.
- **Example:**

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(process_fidelity qubit_channel_kraus);

my $k = [ (0) x 32 ];
my $n = qubit_channel_kraus( 0, 0.25, $k );
my $kraus = [ @{$k}[ 0 .. 8 * $n - 1 ] ];
my $target = [ 1, 0, 0, 0, 0, 0, 1, 0 ];
printf "%.6g\n", process_fidelity( 2, $kraus, $target );
```

Output:

```text
0.75
```

- **Method:** It sums the squared sizes of the traces of the target times each operator, and divides by `d` squared.

### `average_gate_fidelity`

- **In plain words:** Tells you how well a channel acts on an average input, compared with the gate that you wanted. You need it when you want the usual score for a gate. This function is in the module `channel`.

- **Call:** `Math::RiceMath::Qinfo::average_gate_fidelity( $d, $kraus, $target )`. Single precision: `average_gate_fidelity_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | integer | none | The dimension. | none stated |
  | `kraus` | array ref of numbers (complex, `re, im` pairs) | none | The Kraus operators: consecutive row-major `d` by `d` complex blocks, as `re, im` pairs. The number of blocks is the array length divided by `2*d*d`. | none stated |
  | `target` | array ref of numbers (complex, `re, im` pairs) | none | The target matrix, row-major, as `re, im` pairs. | none stated |

- **Result:** Perl value: scalar. One real number, without units. 1 means a perfect gate.
- **Errors:** The call throws `Math::RiceMath::Qinfo::Error::InvalidInput` (kind `invalid_input`; `field` names the input) when it fails. Cause: the same inputs are wrong as for `process_fidelity`. Correct that input and call again. A wrong number of arguments croaks with the usage text.
- **Example:**

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(average_gate_fidelity qubit_channel_kraus);

my $k = [ (0) x 32 ];
my $n = qubit_channel_kraus( 0, 0.25, $k );
my $kraus = [ @{$k}[ 0 .. 8 * $n - 1 ] ];
my $target = [ 1, 0, 0, 0, 0, 0, 1, 0 ];
printf "%.6g\n", average_gate_fidelity( 2, $kraus, $target );
```

Output:

```text
0.833333
```

- **Method:** It computes (`d` times the process fidelity + 1) divided by (`d` + 1).

#### Joining and splitting systems

### `kron`

- **In plain words:** Joins two systems into one bigger system. You need it to describe two qubits when you know each qubit alone.

- **Call:** `Math::RiceMath::Qinfo::kron( $da, $a, $db, $b, $out )`. Single precision: `kron_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `da` | integer | none | the sizes of the two tables, at least 1, with `da*db` at most 64. | A qubit has size 2. |
  | `a` | array ref of numbers (complex, `re, im` pairs) | none | the two tables, row-major, finite. | none stated |
  | `db` | integer | none | the sizes of the two tables, at least 1, with `da*db` at most 64. | A qubit has size 2. |
  | `b` | array ref of numbers | none | the two tables, row-major, finite. | none stated |
  | `out` | array ref of numbers (output) | none | Output array. The call fills it in place. | Size: 2*(da*db)**2 numbers. |

- **Result:** Perl value: returns 1. The joint table, written into `out`, row-major. The first system is the most significant.
- **Errors:** The call throws `Math::RiceMath::Qinfo::Error::InvalidInput` (kind `invalid_input`; `field` names the input) when it fails. Cause: `da` or `db` is outside its range, `a` or `b` has the wrong size or an entry that is not finite, or `out` is too short. Correct that input and call again. A wrong number of arguments croaks with the usage text.
- **Example:**

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(kron);

my $a = [ 1, 0, 0, 0, 0, 0, -1, 0 ];
my $b = [ 0, 0, 1, 0, 1, 0, 0, 0 ];
my $out = [ (0) x 32 ];
kron( 2, $a, 2, $b, $out );
print join( q{ }, map { sprintf '%g', $_ } @{$out} ), "\n";
```

Output:

```text
0 0 1 0 0 0 0 0 1 0 0 0 0 0 0 0 0 0 0 0 -0 0 -1 0 0 0 0 0 -1 0 -0 0
```

- **Method:** It multiplies each entry of `a` by the whole table `b`.

### `partial_trace`

- **In plain words:** Cuts one part away from a two-part system and keeps the other. You need it to ask what the state of one part is when you ignore the other.

- **Call:** `Math::RiceMath::Qinfo::partial_trace( $da, $db, $keep, $rho, $out )`. Single precision: `partial_trace_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `da` | integer | none | the sizes of part A and part B, at least 1, with `da*db` at most 64. | none stated |
  | `db` | integer | none | the sizes of part A and part B, at least 1, with `da*db` at most 64. | none stated |
  | `keep` | integer | none | the part to keep (A or B). | none stated |
  | `rho` | array ref of numbers (complex, `re, im` pairs) | none | the joint table, `(da*db)` squared finite complex numbers. | none stated |
  | `out` | array ref of numbers (output) | none | Output array. The call fills it in place. | Size: 2*r*r, where r is the size of the part that you keep numbers. |

- **Result:** Perl value: returns 1. The table of the kept part, written into `out`, row-major.
- **Errors:** The call throws `Math::RiceMath::Qinfo::Error::InvalidInput` (kind `invalid_input`; `field` names the input) when it fails. Cause: `da` or `db` is outside its range, `rho` has the wrong size or an entry that is not finite, or `out` is too short. Correct that input and call again. A wrong number of arguments croaks with the usage text.
- **Example:**

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(partial_trace density_from_ket);

my $s = sqrt 0.5;
my $rho = [ (0) x 32 ];
density_from_ket( 4, [ $s, 0, 0, 0, 0, 0, $s, 0 ], $rho );
my $out = [ (0) x 8 ];
partial_trace( 2, 2, 0, $rho, $out );
print join( q{ }, map { sprintf '%.4g', $_ } @{$out} ), "\n";
```

Output:

```text
0.5 0 0 0 0 0 0.5 0
```

- **Method:** It sums the entries that have the same position in the part that you drop.

### `partial_trace_multi`

- **In plain words:** Cuts away any set of parts from a system that has many parts. You need it when you have three or more parts. This function is in the module `composite`.

- **Call:** `Math::RiceMath::Qinfo::partial_trace_multi( $dims, $keep, $rho, $out )`. Single precision: `partial_trace_multi_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `dims` | array ref of integers | none | the size of each part, each at least 1, with a product of at most 64. | none stated |
  | `keep` | array ref of integers | none | one yes or no for each part. | none stated |
  | `rho` | array ref of numbers (complex, `re, im` pairs) | none | the joint table, finite. | none stated |
  | `out` | array ref of numbers (output) | none | Output array. The call fills it in place. | Size: 2*r*r, where r is the product of the sizes that you keep numbers. |

- **Result:** Perl value: integer count/dimension. The size of the kept table, and the table itself in `out`, row-major.
- **Errors:** The call throws `Math::RiceMath::Qinfo::Error::InvalidInput` (kind `invalid_input`; `field` names the input) when it fails. Cause: `dims` is empty, has a zero, or has a product above 64, `keep` has a different length, `rho` has the wrong size or an entry that is not finite, or `out` is too short. Correct that input and call again. A wrong number of arguments croaks with the usage text.
- **Example:**

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(partial_trace_multi density_from_ket);

my $s = sqrt 0.5;
my $rho = [ (0) x 32 ];
density_from_ket( 4, [ $s, 0, 0, 0, 0, 0, $s, 0 ], $rho );
my $out = [ (0) x 8 ];
my $c = partial_trace_multi( [ 2, 2 ], [ 1, 0 ], $rho, $out );
print "result dimension: $c\n";
print join( q{ }, map { sprintf '%.4g', $_ } @{$out} ), "\n";
```

Output:

```text
result dimension: 2
0.5 0 0 0 0 0 0.5 0
```

- **Method:** It sums over the parts that you drop.

### `permute_subsystems`

- **In plain words:** Changes the order of the parts of a system. You need it when a function expects the parts in another order. This function is in the module `composite`.

- **Call:** `Math::RiceMath::Qinfo::permute_subsystems( $dims, $perm, $rho, $out )`. Single precision: `permute_subsystems_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `dims` | array ref of integers | none | the size of each part, each at least 1, with a product of at most 64. | none stated |
  | `perm` | array ref of integers | none | the new order. | Output part `s` is input part `perm[s]`. |
  | `rho` | array ref of numbers (complex, `re, im` pairs) | none | the table, finite. | none stated |
  | `out` | array ref of numbers (output) | none | Output array. The call fills it in place. | Size: 2*N*N, where N is the product of dims numbers. |

- **Result:** Perl value: returns 1. The reordered table, written into `out`, row-major.
- **Errors:** The call throws `Math::RiceMath::Qinfo::Error::InvalidInput` (kind `invalid_input`; `field` names the input) when it fails. Cause: `dims` is empty, has a zero, or has a product above 64, `perm` is not a re-ordering of the numbers 0 up to the number of parts, `rho` has the wrong size or an entry that is not finite, or `out` is too short. Correct that input and call again. A wrong number of arguments croaks with the usage text.
- **Example:**

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(permute_subsystems density_from_ket);

my $s = sqrt 0.5;
my $rho = [ (0) x 32 ];
density_from_ket( 4, [ $s, 0, 0, 0, 0, 0, $s, 0 ], $rho );
my $out = [ (0) x 32 ];
permute_subsystems( [ 2, 2 ], [ 1, 0 ], $rho, $out );
print join( q{ }, map { sprintf '%.4g', $_ } @{$out} ), "\n";
```

Output:

```text
0.5 0 0 0 0 0 0.5 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0.5 0 0 0 0 0 0.5 0
```

- **Method:** It moves each entry to the place that the new order gives.

#### Entanglement of two parts

### `concurrence`

- **In plain words:** Tells you how strongly two qubits are linked. You need it to check whether two qubits are entangled.

- **Call:** `Math::RiceMath::Qinfo::concurrence( $rho, $work )`. Single precision: `concurrence_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | array ref of numbers (complex, `re, im` pairs) | none | the density matrix of two qubits, 16 complex numbers, row-major, finite and Hermitian, without units. | none stated |
  | `work` | array ref of numbers (scratch) | none | Scratch array. The call uses it for its own steps. Its content after the call has no meaning. | Size: 128 numbers. |

- **Result:** Perl value: scalar. One real number from 0 to 1. 0 means no entanglement and 1 means the strongest link.
- **Errors:** The call throws `Math::RiceMath::Qinfo::Error::InvalidInput` (kind `invalid_input`; `field` names the input) when it fails. Cause: `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has an eigenvalue that is clearly negative, `work` is too short, or the eigenvalue steps do not converge. Correct that input and call again. A wrong number of arguments croaks with the usage text.
- **Example:**

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(concurrence density_from_ket);

my $s = sqrt 0.5;
my $rho = [ (0) x 32 ];
density_from_ket( 4, [ $s, 0, 0, 0, 0, 0, $s, 0 ], $rho );
printf "%.6g\n", concurrence( $rho, [ (0) x 128 ] );
```

Output:

```text
1
```

- **Method:** It uses the formula of Wootters, which takes the four square roots of the eigenvalues of a product with the flipped state.

### `entanglement_of_formation`

- **In plain words:** Tells you how many bits of entanglement two qubits hold. You need it when you want the link measured in bits.

- **Call:** `Math::RiceMath::Qinfo::entanglement_of_formation( $rho, $work )`. Single precision: `entanglement_of_formation_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | array ref of numbers (complex, `re, im` pairs) | none | the density matrix of two qubits, 16 complex numbers, row-major, finite and Hermitian, without units. | none stated |
  | `work` | array ref of numbers (scratch) | none | Scratch array. The call uses it for its own steps. Its content after the call has no meaning. | Size: 128 numbers. |

- **Result:** Perl value: scalar. One real number from 0 to 1, in bits.
- **Errors:** The call throws `Math::RiceMath::Qinfo::Error::InvalidInput` (kind `invalid_input`; `field` names the input) when it fails. Cause: `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has an eigenvalue that is clearly negative, `work` is too short, or the eigenvalue steps do not converge. Correct that input and call again. A wrong number of arguments croaks with the usage text.
- **Example:**

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(entanglement_of_formation density_from_ket);

my $s = sqrt 0.5;
my $rho = [ (0) x 32 ];
density_from_ket( 4, [ $s, 0, 0, 0, 0, 0, $s, 0 ], $rho );
printf "%.6g\n", entanglement_of_formation( $rho, [ (0) x 128 ] );
```

Output:

```text
1
```

- **Method:** It computes the concurrence and puts it into the binary entropy formula of Wootters.

### `concurrence_pure`

- **In plain words:** Tells you how strongly two qubits are linked when you know their pure state exactly. You need it for a ket of two qubits. This function is in the module `concurrence`.

- **Call:** `Math::RiceMath::Qinfo::concurrence_pure( $psi )`. Single precision: `concurrence_pure_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `psi` | array ref of numbers (complex, `re, im` pairs) | none | the ket of two qubits, 4 finite complex numbers. | They need not be normal. |

- **Result:** Perl value: scalar. One real number from 0 to 1.
- **Errors:** The call throws `Math::RiceMath::Qinfo::Error::InvalidInput` (kind `invalid_input`; `field` names the input) when it fails. Cause: `psi` does not have 4 entries, has an entry that is not finite, or has length zero. Correct that input and call again. A wrong number of arguments croaks with the usage text.
- **Example:**

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(concurrence_pure);

my $s = sqrt 0.5;
printf "%.6g\n", concurrence_pure( [ $s, 0, 0, 0, 0, 0, $s, 0 ] );
```

Output:

```text
1
```

- **Method:** It computes twice the size of (first times last minus the two middle entries), divided by the squared length.

### `i_concurrence`

- **In plain words:** Tells you how strongly the two parts of a pure state are linked, when the parts can be larger than a qubit. This function is in the module `concurrence`.

- **Call:** `Math::RiceMath::Qinfo::i_concurrence( $da, $db, $psi )`. Single precision: `i_concurrence_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `da` | integer | none | the sizes of the two parts, at least 1. | none stated |
  | `db` | integer | none | the sizes of the two parts, at least 1. | none stated |
  | `psi` | array ref of numbers (complex, `re, im` pairs) | none | the ket, `da*db` finite complex numbers. | none stated |

- **Result:** Perl value: scalar. One real number, without units.
- **Errors:** The call throws `Math::RiceMath::Qinfo::Error::InvalidInput` (kind `invalid_input`; `field` names the input) when it fails. Cause: a size is not valid, or `psi` has the wrong length, has an entry that is not finite, or has length zero. Correct that input and call again. A wrong number of arguments croaks with the usage text.
- **Example:**

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(i_concurrence);

my $s = sqrt 0.5;
printf "%.6g\n", i_concurrence( 2, 2, [ $s, 0, 0, 0, 0, 0, $s, 0 ] );
```

Output:

```text
1
```

- **Method:** It sums the squares of all 2 by 2 minors of the ket written as a table.

### `partial_transpose`

- **In plain words:** Flips one part of a two-part state and keeps the other. You need it as the first step of a test for entanglement.

- **Call:** `Math::RiceMath::Qinfo::partial_transpose( $da, $db, $which, $rho, $out )`. Single precision: `partial_transpose_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `da` | integer | none | the sizes of part A and part B, at least 1, with `da*db` at most 64. | none stated |
  | `db` | integer | none | the sizes of part A and part B, at least 1, with `da*db` at most 64. | none stated |
  | `which` | integer | none | the part to flip (A or B). | none stated |
  | `rho` | array ref of numbers (complex, `re, im` pairs) | none | the joint table, `(da*db)` squared finite complex numbers. | none stated |
  | `out` | array ref of numbers (output) | none | Output array. The call fills it in place. | Size: 2*N*N, where N=da*db numbers. |

- **Result:** Perl value: returns 1. The flipped table, written into `out`, row-major.
- **Errors:** The call throws `Math::RiceMath::Qinfo::Error::InvalidInput` (kind `invalid_input`; `field` names the input) when it fails. Cause: `da` or `db` is outside its range, `rho` has the wrong size or an entry that is not finite, or `out` is too short. Correct that input and call again. A wrong number of arguments croaks with the usage text.
- **Example:**

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(partial_transpose density_from_ket);

my $s = sqrt 0.5;
my $rho = [ (0) x 32 ];
density_from_ket( 4, [ $s, 0, 0, 0, 0, 0, $s, 0 ], $rho );
my $out = [ (0) x 32 ];
partial_transpose( 2, 2, 1, $rho, $out );
print join( q{ }, map { sprintf '%.4g', $_ } @{$out} ), "\n";
```

Output:

```text
0.5 0 0 0 0 0 0 0 0 0 0 0 0.5 0 0 0 0 0 0.5 0 0 0 0 0 0 0 0 0 0 0 0.5 0
```

- **Method:** It swaps the row and column positions inside the chosen part.

### `negativity`

- **In plain words:** Tells you how entangled two parts are, for parts of any size. You need it when the concurrence does not apply, for example for two parts that are larger than a qubit.

- **Call:** `Math::RiceMath::Qinfo::negativity( $da, $db, $rho, $work )`. Single precision: `negativity_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `da` | integer | none | the sizes of the two parts, at least 1, with `da*db` at most 64. | none stated |
  | `db` | integer | none | the sizes of the two parts, at least 1, with `da*db` at most 64. | none stated |
  | `rho` | array ref of numbers (complex, `re, im` pairs) | none | the joint density matrix, finite and Hermitian, without units. | none stated |
  | `work` | array ref of numbers (scratch) | none | Scratch array. The call uses it for its own steps. Its content after the call has no meaning. | Size: 4*N*N, where N=da*db numbers. |

- **Result:** Perl value: scalar. One real number, 0 or more, without units. 0 means that the test finds no entanglement.
- **Errors:** The call throws `Math::RiceMath::Qinfo::Error::InvalidInput` (kind `invalid_input`; `field` names the input) when it fails. Cause: a size is outside its range, `rho` has the wrong size, has an entry that is not finite, or is not Hermitian, `work` is too short, or the eigenvalue steps do not converge. Correct that input and call again. A wrong number of arguments croaks with the usage text.
- **Example:**

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(negativity density_from_ket);

my $s = sqrt 0.5;
my $rho = [ (0) x 32 ];
density_from_ket( 4, [ $s, 0, 0, 0, 0, 0, $s, 0 ], $rho );
printf "%.6g\n", negativity( 2, 2, $rho, [ (0) x 64 ] );
```

Output:

```text
0.5
```

- **Method:** It sums the sizes of the negative eigenvalues of the partial transpose.

### `log_negativity`

- **In plain words:** Tells you the entanglement of two parts as a number of bits. You need it when you want a measure that adds up for independent pairs.

- **Call:** `Math::RiceMath::Qinfo::log_negativity( $da, $db, $rho, $work )`. Single precision: `log_negativity_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `da` | integer | none | The size of part A. | none stated |
  | `db` | integer | none | The size of part B. | none stated |
  | `rho` | array ref of numbers (complex, `re, im` pairs) | none | The density matrix, row-major, as `re, im` pairs. | none stated |
  | `work` | array ref of numbers (scratch) | none | Scratch array. The call uses it for its own steps. Its content after the call has no meaning. | Size: 4*N*N, where N=da*db numbers. |

- **Result:** Perl value: scalar. One real number, 0 or more, in bits.
- **Errors:** The call throws `Math::RiceMath::Qinfo::Error::InvalidInput` (kind `invalid_input`; `field` names the input) when it fails. Cause: the same inputs are wrong as for `negativity`, or when the total size of all eigenvalues is zero. Correct that input and call again. A wrong number of arguments croaks with the usage text.
- **Example:**

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(log_negativity density_from_ket);

my $s = sqrt 0.5;
my $rho = [ (0) x 32 ];
density_from_ket( 4, [ $s, 0, 0, 0, 0, 0, $s, 0 ], $rho );
printf "%.6g\n", log_negativity( 2, 2, $rho, [ (0) x 64 ] );
```

Output:

```text
1
```

- **Method:** It takes the base-2 logarithm of the sum of the sizes of the eigenvalues of the partial transpose.

### `realign`

- **In plain words:** Rearranges the entries of a two-part state into a new table. You need it as the first step of the realignment test for entanglement. This function is in the module `ppt`.

- **Call:** `Math::RiceMath::Qinfo::realign( $da, $db, $rho, $out )`. Single precision: `realign_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `da` | integer | none | the sizes of the two parts, at least 1, with `da*db` at most 64 and `da*da` at most 64. | none stated |
  | `db` | integer | none | the sizes of the two parts, at least 1, with `da*db` at most 64 and `da*da` at most 64. | none stated |
  | `rho` | array ref of numbers (complex, `re, im` pairs) | none | the joint table, finite and Hermitian. | none stated |
  | `out` | array ref of numbers (output) | none | Output array. The call fills it in place. | Size: 2*N*N, where N=da*db numbers. |

- **Result:** Perl value: returns 1. The new table, written into `out`, row-major.
- **Errors:** The call throws `Math::RiceMath::Qinfo::Error::InvalidInput` (kind `invalid_input`; `field` names the input) when it fails. Cause: a size is not valid, `rho` has the wrong size, has an entry that is not finite, or is not Hermitian, or `out` is too short. Correct that input and call again. A wrong number of arguments croaks with the usage text.
- **Example:**

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(realign density_from_ket);

my $s = sqrt 0.5;
my $rho = [ (0) x 32 ];
density_from_ket( 4, [ $s, 0, 0, 0, 0, 0, $s, 0 ], $rho );
my $out = [ (0) x 32 ];
realign( 2, 2, $rho, $out );
print join( q{ }, map { sprintf '%.4g', $_ } @{$out} ), "\n";
```

Output:

```text
0.5 0 0 -0 0 0 0 0 0 -0 0.5 -0 0 -0 0 -0 0 0 0 0 0.5 0 0 0 0 0 0 -0 0 0 0.5 0
```

- **Method:** It moves each entry to a new row and column by a fixed rule.

### `ccnr_norm`

- **In plain words:** Gives you a number that can show that a state is entangled. If the number is more than 1 for a state with trace 1, the state is entangled. This function is in the module `ppt`.

- **Call:** `Math::RiceMath::Qinfo::ccnr_norm( $da, $db, $rho, $work )`. Single precision: `ccnr_norm_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `da` | integer | none | as for `realign`. | none stated |
  | `db` | integer | none | as for `realign`. | none stated |
  | `rho` | array ref of numbers (complex, `re, im` pairs) | none | as for `realign`. | none stated |
  | `work` | array ref of numbers (scratch) | none | Scratch array. The call uses it for its own steps. Its content after the call has no meaning. | Size: 2*N*N+4*da**4, where N=da*db numbers. |

- **Result:** Perl value: scalar. One real number, 0 or more, without units.
- **Errors:** The call throws `Math::RiceMath::Qinfo::Error::InvalidInput` (kind `invalid_input`; `field` names the input) when it fails. Cause: a size or `rho` is not valid, `work` is too short, or the eigenvalue steps do not converge. Correct that input and call again. A wrong number of arguments croaks with the usage text.
- **Example:**

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(ccnr_norm density_from_ket);

my $s = sqrt 0.5;
my $rho = [ (0) x 32 ];
density_from_ket( 4, [ $s, 0, 0, 0, 0, 0, $s, 0 ], $rho );
printf "%.6g\n", ccnr_norm( 2, 2, $rho, [ (0) x 96 ] );
```

Output:

```text
2
```

- **Method:** It sums the square roots of the eigenvalues of the realigned table times its conjugate transpose.

#### Closeness of states

### `fidelity`

- **In plain words:** Tells you how much two states look alike. You need it to compare the state that you made with the state that you wanted.

- **Call:** `Math::RiceMath::Qinfo::fidelity( $d, $rho, $sigma, $work )`. Single precision: `fidelity_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | integer | none | the dimension, from 1 to 64. | none stated |
  | `rho` | array ref of numbers (complex, `re, im` pairs) | none | two density matrices, `d*d` complex numbers each, finite, Hermitian and positive semidefinite, without units. | none stated |
  | `sigma` | array ref of numbers (complex, `re, im` pairs) | none | two density matrices, `d*d` complex numbers each, finite, Hermitian and positive semidefinite, without units. | none stated |
  | `work` | array ref of numbers (scratch) | none | Scratch array. The call uses it for its own steps. Its content after the call has no meaning. | Size: 8*d*d numbers. |

- **Result:** Perl value: scalar. One real number from 0 to 1. 1 means that the states are equal.
- **Errors:** The call throws `Math::RiceMath::Qinfo::Error::InvalidInput` (kind `invalid_input`; `field` names the input) when it fails. Cause: `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the eigenvalue steps do not converge. Correct that input and call again. A wrong number of arguments croaks with the usage text.
- **Example:**

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(fidelity);

my $rho = [ 0.75, 0, 0, 0, 0, 0, 0.25, 0 ];
my $sigma = [ 0.5, 0, 0, 0, 0, 0, 0.5, 0 ];
printf "%.6g\n", fidelity( 2, $rho, $sigma, [ (0) x 32 ] );
```

Output:

```text
0.933013
```

- **Method:** It uses the formula of Uhlmann: the square of the trace of the square root of the product that has the square root of `rho` on both sides of `sigma`.

### `trace_distance`

- **In plain words:** Tells you how well an observer can tell two states apart. You need it when you want the best chance to see a difference.

- **Call:** `Math::RiceMath::Qinfo::trace_distance( $d, $rho, $sigma, $work )`. Single precision: `trace_distance_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | integer | none | the dimension, from 1 to 64. | none stated |
  | `rho` | array ref of numbers (complex, `re, im` pairs) | none | two Hermitian tables, `d*d` finite complex numbers each, without units. | none stated |
  | `sigma` | array ref of numbers (complex, `re, im` pairs) | none | two Hermitian tables, `d*d` finite complex numbers each, without units. | none stated |
  | `work` | array ref of numbers (scratch) | none | Scratch array. The call uses it for its own steps. Its content after the call has no meaning. | Size: 4*d*d numbers. |

- **Result:** Perl value: scalar. One real number from 0 to 1 for states. 0 means that the states are equal.
- **Errors:** The call throws `Math::RiceMath::Qinfo::Error::InvalidInput` (kind `invalid_input`; `field` names the input) when it fails. Cause: `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, or is not Hermitian, `work` is too short, or the eigenvalue steps do not converge. Correct that input and call again. A wrong number of arguments croaks with the usage text.
- **Example:**

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(trace_distance);

my $rho = [ 0.75, 0, 0, 0, 0, 0, 0.25, 0 ];
my $sigma = [ 0.5, 0, 0, 0, 0, 0, 0.5, 0 ];
printf "%.6g\n", trace_distance( 2, $rho, $sigma, [ (0) x 16 ] );
```

Output:

```text
0.25
```

- **Method:** It takes half of the sum of the sizes of the eigenvalues of the difference.

### `bures_distance`

- **In plain words:** Tells you how far apart two states are, as a true distance that comes from the fidelity. You need it when you want a distance that follows how much states look alike.

- **Call:** `Math::RiceMath::Qinfo::bures_distance( $d, $rho, $sigma, $work )`. Single precision: `bures_distance_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | integer | none | the dimension, from 1 to 64. | none stated |
  | `rho` | array ref of numbers (complex, `re, im` pairs) | none | two density matrices, finite, Hermitian and positive semidefinite, without units. | none stated |
  | `sigma` | array ref of numbers (complex, `re, im` pairs) | none | two density matrices, finite, Hermitian and positive semidefinite, without units. | none stated |
  | `work` | array ref of numbers (scratch) | none | Scratch array. The call uses it for its own steps. Its content after the call has no meaning. | Size: 8*d*d numbers. |

- **Result:** Perl value: scalar. One real number from 0 to the square root of 2. 0 means that the states are equal.
- **Errors:** The call throws `Math::RiceMath::Qinfo::Error::InvalidInput` (kind `invalid_input`; `field` names the input) when it fails. Cause: `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the eigenvalue steps do not converge. Correct that input and call again. A wrong number of arguments croaks with the usage text.
- **Example:**

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(bures_distance);

my $rho = [ 0.75, 0, 0, 0, 0, 0, 0.25, 0 ];
my $sigma = [ 0.5, 0, 0, 0, 0, 0, 0.5, 0 ];
printf "%.6g\n", bures_distance( 2, $rho, $sigma, [ (0) x 32 ] );
```

Output:

```text
0.261052
```

- **Method:** It computes the square root of (trace of `rho` + trace of `sigma` - 2 times the square root of the fidelity).

### `hilbert_schmidt_distance`

- **In plain words:** Tells you how far apart two tables are, entry by entry. You need it for a quick distance without work space. This function is in the module `distance`.

- **Call:** `Math::RiceMath::Qinfo::hilbert_schmidt_distance( $d, $rho, $sigma )`. Single precision: `hilbert_schmidt_distance_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | integer | none | the dimension, from 1 to 64. | none stated |
  | `rho` | array ref of numbers (complex, `re, im` pairs) | none | two Hermitian tables, `d*d` finite complex numbers each, without units. | none stated |
  | `sigma` | array ref of numbers (complex, `re, im` pairs) | none | two Hermitian tables, `d*d` finite complex numbers each, without units. | none stated |

- **Result:** Perl value: scalar. One real number, 0 or more. 0 means that the tables are equal.
- **Errors:** The call throws `Math::RiceMath::Qinfo::Error::InvalidInput` (kind `invalid_input`; `field` names the input) when it fails. Cause: `d` is not valid, or a table has the wrong size, has an entry that is not finite, or is not Hermitian. Correct that input and call again. A wrong number of arguments croaks with the usage text.
- **Example:**

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(hilbert_schmidt_distance);

my $rho = [ 0.75, 0, 0, 0, 0, 0, 0.25, 0 ];
my $sigma = [ 0.5, 0, 0, 0, 0, 0, 0.5, 0 ];
printf "%.6g\n", hilbert_schmidt_distance( 2, $rho, $sigma );
```

Output:

```text
0.353553
```

- **Method:** It takes the square root of the sum of the squared sizes of the differences, scaled to avoid overflow.

### `jensen_shannon_divergence`

- **In plain words:** Tells you how different two states are, on a scale from 0 to 1 bit. You need it when you want a smooth number that is the same in both directions. This function is in the module `distance`.

- **Call:** `Math::RiceMath::Qinfo::jensen_shannon_divergence( $d, $rho, $sigma, $work )`. Single precision: `jensen_shannon_divergence_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | integer | none | the dimension, from 1 to 64. | none stated |
  | `rho` | array ref of numbers (complex, `re, im` pairs) | none | two density matrices, finite, Hermitian and positive semidefinite, without units. | none stated |
  | `sigma` | array ref of numbers (complex, `re, im` pairs) | none | two density matrices, finite, Hermitian and positive semidefinite, without units. | none stated |
  | `work` | array ref of numbers (scratch) | none | Scratch array. The call uses it for its own steps. Its content after the call has no meaning. | Size: 4*d*d numbers. |

- **Result:** Perl value: scalar. One real number from 0 to 1, in bits.
- **Errors:** The call throws `Math::RiceMath::Qinfo::Error::InvalidInput` (kind `invalid_input`; `field` names the input) when it fails. Cause: `d` is not valid, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the eigenvalue steps do not converge. Correct that input and call again. A wrong number of arguments croaks with the usage text.
- **Example:**

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(jensen_shannon_divergence);

my $rho = [ 0.75, 0, 0, 0, 0, 0, 0.25, 0 ];
my $sigma = [ 0.5, 0, 0, 0, 0, 0, 0.5, 0 ];
printf "%.6g\n", jensen_shannon_divergence( 2, $rho, $sigma, [ (0) x 16 ] );
```

Output:

```text
0.0487949
```

- **Method:** It takes the entropy of the mean of the two states, minus the mean of their two entropies.

#### Eigenvalues and matrix roots

### `hermitian_eigenvalues`

- **In plain words:** Gives you the eigenvalues of a Hermitian table, from small to large. You need it when you want only the numbers and not the directions.

- **Call:** `Math::RiceMath::Qinfo::hermitian_eigenvalues( $d, $a, $values, $work )`. Single precision: `hermitian_eigenvalues_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | integer | none | the size, from 1 to 64. | none stated |
  | `a` | array ref of numbers (complex, `re, im` pairs) | none | the Hermitian table, `d*d` finite complex numbers, row-major. | none stated |
  | `values` | array ref of numbers (output) | none | Output array for the eigenvalues. The call fills it in place. | Size: d numbers. |
  | `work` | array ref of numbers (scratch) | none | Scratch array. The call uses it for its own steps. Its content after the call has no meaning. | Size: 2*d*d numbers. |

- **Result:** Perl value: returns 1. The `d` eigenvalues, in `values`, from small to large. They have the same unit as the entries of `a`.
- **Errors:** The call throws `Math::RiceMath::Qinfo::Error::InvalidInput` (kind `invalid_input`; `field` names the input) when it fails. Cause: `d` is outside 1 to 64, `a` has the wrong size, has an entry that is not finite, or is not Hermitian, `values` or `work` is too short, or the steps do not converge. Correct that input and call again. A wrong number of arguments croaks with the usage text.
- **Example:**

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(hermitian_eigenvalues);

my $rho = [ 0.75, 0, 0, 0, 0, 0, 0.25, 0 ];
my ( $values, $work ) = ( [ (0) x 2 ], [ (0) x 8 ] );
hermitian_eigenvalues( 2, $rho, $values, $work );
print join( q{ }, map { sprintf '%.4g', $_ } @{$values} ), "\n";
```

Output:

```text
0.25 0.75
```

- **Method:** It uses the Jacobi rotation method on the Hermitian table.

### `hermitian_eigen`

- **In plain words:** Gives you the eigenvalues and the eigenvectors of a Hermitian table. You need it when you also want the special directions.

- **Call:** `Math::RiceMath::Qinfo::hermitian_eigen( $d, $a, $values, $vectors, $work )`. Single precision: `hermitian_eigen_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | integer | none | the size, from 1 to 64. | none stated |
  | `a` | array ref of numbers (complex, `re, im` pairs) | none | the Hermitian table, `d*d` finite complex numbers. | none stated |
  | `values` | array ref of numbers (output) | none | Output array for the eigenvalues. The call fills it in place. | Size: d numbers. |
  | `vectors` | array ref of numbers (output) | none | Output array for the eigenvectors, one in each column, as `re, im` pairs. The call fills it in place. | Size: 2*d*d numbers. |
  | `work` | array ref of numbers (scratch) | none | Scratch array. The call uses it for its own steps. Its content after the call has no meaning. | Size: 2*d*d numbers. |

- **Result:** Perl value: returns 1. The eigenvalues in `values`, from small to large. The eigenvectors are the columns of `vectors`.
- **Errors:** The call throws `Math::RiceMath::Qinfo::Error::InvalidInput` (kind `invalid_input`; `field` names the input) when it fails. Cause: `d` is outside 1 to 64, `a` has the wrong size, has an entry that is not finite, or is not Hermitian, one of the output lists is too short, or the steps do not converge. Correct that input and call again. A wrong number of arguments croaks with the usage text.
- **Example:**

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(hermitian_eigen);

my $rho = [ 0.75, 0, 0, 0, 0, 0, 0.25, 0 ];
my ( $values, $vectors, $work ) = ( [ (0) x 2 ], [ (0) x 8 ], [ (0) x 8 ] );
hermitian_eigen( 2, $rho, $values, $vectors, $work );
print join( q{ }, map { sprintf '%.4g', $_ } @{$values} ), "\n";
print join( q{ }, map { sprintf '%.4g', $_ } @{$vectors} ), "\n";
```

Output:

```text
0.25 0.75
0 0 1 0 1 0 0 0
```

- **Method:** It uses the Jacobi rotation method and keeps the rotations as the eigenvectors.

### `psd_sqrt`

- **In plain words:** Gives you the square root of a table that has no negative eigenvalue. You need it for formulas that use the square root of a state.

- **Call:** `Math::RiceMath::Qinfo::psd_sqrt( $d, $a, $out, $work )`. Single precision: `psd_sqrt_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | integer | none | the size, from 1 to 64. | none stated |
  | `a` | array ref of numbers (complex, `re, im` pairs) | none | the Hermitian table, `d*d` finite complex numbers, positive semidefinite. | none stated |
  | `out` | array ref of numbers (output) | none | Output array. The call fills it in place. | Size: 2*d*d numbers. |
  | `work` | array ref of numbers (scratch) | none | Scratch array. The call uses it for its own steps. Its content after the call has no meaning. | Size: 4*d*d numbers. |

- **Result:** Perl value: returns 1. The square root table, written into `out`, row-major. Multiplied by itself, it gives `a`.
- **Errors:** The call throws `Math::RiceMath::Qinfo::Error::InvalidInput` (kind `invalid_input`; `field` names the input) when it fails. Cause: `d` is outside 1 to 64, `a` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `out` or `work` is too short, or the steps do not converge. Correct that input and call again. A wrong number of arguments croaks with the usage text.
- **Example:**

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(psd_sqrt);

my $a = [ 4, 0, 0, 0, 0, 0, 9, 0 ];
my ( $out, $work ) = ( [ (0) x 8 ], [ (0) x 16 ] );
psd_sqrt( 2, $a, $out, $work );
print join( q{ }, map { sprintf '%.6g', $_ } @{$out} ), "\n";
```

Output:

```text
2 0 0 0 0 0 3 0
```

- **Method:** It finds the eigenvalues and eigenvectors, and rebuilds the table with the square roots of the eigenvalues.

#### Entropy

### `shannon_entropy`

- **In plain words:** Tells you how uncertain a set of chances is. You need it for ordinary chances, for example the results of a measurement.

- **Call:** `Math::RiceMath::Qinfo::shannon_entropy( $p )`. Single precision: `shannon_entropy_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | array ref of numbers | none | The probabilities, one number for each outcome. | Each is finite and 0 or more. The sum is 1. |

- **Result:** Perl value: scalar. One real number, 0 or more, in bits.
- **Errors:** The call throws `Math::RiceMath::Qinfo::Error::InvalidInput` (kind `invalid_input`; `field` names the input) when it fails. Cause: `p` is empty, has an entry that is not finite, or has a negative entry. Correct that input and call again. A wrong number of arguments croaks with the usage text.
- **Example:**

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(shannon_entropy);

printf "%.6g\n", shannon_entropy( [ 0.5, 0.25, 0.25 ] );
```

Output:

```text
1.5
```

- **Method:** It sums minus each chance times the base-2 logarithm of the chance, and skips the zeros.

### `von_neumann_entropy`

- **In plain words:** Tells you how mixed a quantum state is. 0 means that you know the state exactly. You need it to measure how much information a state lacks.

- **Call:** `Math::RiceMath::Qinfo::von_neumann_entropy( $d, $rho, $work )`. Single precision: `von_neumann_entropy_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | integer | none | the size, from 1 to 64. | none stated |
  | `rho` | array ref of numbers (complex, `re, im` pairs) | none | the density matrix, `d*d` finite complex numbers, Hermitian, without units. | none stated |
  | `work` | array ref of numbers (scratch) | none | Scratch array. The call uses it for its own steps. Its content after the call has no meaning. | Size: 2*d*d numbers. |

- **Result:** Perl value: scalar. One real number, 0 or more, in bits.
- **Errors:** The call throws `Math::RiceMath::Qinfo::Error::InvalidInput` (kind `invalid_input`; `field` names the input) when it fails. Cause: `d` is outside 1 to 64, `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the steps do not converge. Correct that input and call again. A wrong number of arguments croaks with the usage text.
- **Example:**

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(von_neumann_entropy);

my $rho = [ 0.75, 0, 0, 0, 0, 0, 0.25, 0 ];
printf "%.6g\n", von_neumann_entropy( 2, $rho, [ (0) x 8 ] );
```

Output:

```text
0.811278
```

- **Method:** It finds the eigenvalues and takes their Shannon entropy.

### `renyi_entropy`

- **In plain words:** Tells you how mixed a state is, with a setting that you choose. A high setting looks at the biggest eigenvalues. A low setting looks at all of them. You need it when one number is not enough.

- **Call:** `Math::RiceMath::Qinfo::renyi_entropy( $d, $alpha, $rho, $work )`. Single precision: `renyi_entropy_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | integer | none | the size, from 1 to 64. | none stated |
  | `alpha` | number | none | the setting, finite and more than 0, without units. | none stated |
  | `rho` | array ref of numbers (complex, `re, im` pairs) | none | the density matrix, `d*d` finite complex numbers, Hermitian. | none stated |
  | `work` | array ref of numbers (scratch) | none | Scratch array. The call uses it for its own steps. Its content after the call has no meaning. | Size: 2*d*d numbers. |

- **Result:** Perl value: scalar. One real number, 0 or more, in bits. For `alpha` = 1 it is the von Neumann entropy.
- **Errors:** The call throws `Math::RiceMath::Qinfo::Error::InvalidInput` (kind `invalid_input`; `field` names the input) when it fails. Cause: `d` is outside 1 to 64, `alpha` is not finite or is 0 or less, `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the steps do not converge. Correct that input and call again. A wrong number of arguments croaks with the usage text.
- **Example:**

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(renyi_entropy);

my $rho = [ 0.75, 0, 0, 0, 0, 0, 0.25, 0 ];
printf "%.6g\n", renyi_entropy( 2, 2, $rho, [ (0) x 8 ] );
```

Output:

```text
0.678072
```

- **Method:** It takes the base-2 logarithm of the sum of the eigenvalues to the power `alpha`, and divides by 1 - `alpha`.

### `relative_entropy`

- **In plain words:** Tells you how bad it is to take one state for another. You need it to compare a real state with a model of it. The order of the two states matters.

- **Call:** `Math::RiceMath::Qinfo::relative_entropy( $d, $rho, $sigma, $work )`. Single precision: `relative_entropy_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | integer | none | the size, from 1 to 64. | none stated |
  | `rho` | array ref of numbers (complex, `re, im` pairs) | none | two density matrices, `d*d` finite complex numbers each, Hermitian, without units. | none stated |
  | `sigma` | array ref of numbers (complex, `re, im` pairs) | none | two density matrices, `d*d` finite complex numbers each, Hermitian, without units. | none stated |
  | `work` | array ref of numbers (scratch) | none | Scratch array. The call uses it for its own steps. Its content after the call has no meaning. | Size: 6*d*d numbers. |

- **Result:** Perl value: scalar. One real number, 0 or more, in bits. It can be infinite when `rho` has weight where `sigma` has none.
- **Errors:** The call throws `Math::RiceMath::Qinfo::Error::InvalidInput` (kind `invalid_input`; `field` names the input) when it fails. Cause: `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the steps do not converge. Correct that input and call again. A wrong number of arguments croaks with the usage text.
- **Example:**

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(relative_entropy);

my $rho = [ 0.75, 0, 0, 0, 0, 0, 0.25, 0 ];
my $sigma = [ 0.5, 0, 0, 0, 0, 0, 0.5, 0 ];
printf "%.6g\n", relative_entropy( 2, $rho, $sigma, [ (0) x 24 ] );
```

Output:

```text
0.188722
```

- **Method:** It finds the eigenvalues and eigenvectors of both tables and sums `rho` times the difference of the logarithms.

### `conditional_entropy`

- **In plain words:** Tells you how much uncertainty is left in part A when you know part B. The result can be negative for entangled states. This function is in the module `entropy`.

- **Call:** `Math::RiceMath::Qinfo::conditional_entropy( $da, $db, $rho, $work )`. Single precision: `conditional_entropy_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `da` | integer | none | the sizes of the two parts, at least 1, with a product of at most 64. | none stated |
  | `db` | integer | none | the sizes of the two parts, at least 1, with a product of at most 64. | none stated |
  | `rho` | array ref of numbers (complex, `re, im` pairs) | none | the joint density matrix, finite, Hermitian and positive semidefinite. | none stated |
  | `work` | array ref of numbers (scratch) | none | Scratch array. The call uses it for its own steps. Its content after the call has no meaning. | Size: 6*N*N, where N=da*db numbers. |

- **Result:** Perl value: scalar. One real number, in bits.
- **Errors:** The call throws `Math::RiceMath::Qinfo::Error::InvalidInput` (kind `invalid_input`; `field` names the input) when it fails. Cause: a size is not valid, `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the steps do not converge. Correct that input and call again. A wrong number of arguments croaks with the usage text.
- **Example:**

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(conditional_entropy density_from_ket);

my $s = sqrt 0.5;
my $rho = [ (0) x 32 ];
density_from_ket( 4, [ $s, 0, 0, 0, 0, 0, $s, 0 ], $rho );
printf "%.6g\n", conditional_entropy( 2, 2, $rho, [ (0) x 96 ] );
```

Output:

```text
-1
```

- **Method:** It takes the entropy of the whole state minus the entropy of part B.

### `mutual_information`

- **In plain words:** Tells you how much part A and part B know about each other. You need it to measure all links between two parts. This function is in the module `entropy`.

- **Call:** `Math::RiceMath::Qinfo::mutual_information( $da, $db, $rho, $work )`. Single precision: `mutual_information_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `da` | integer | none | The size of part A. | none stated |
  | `db` | integer | none | The size of part B. | none stated |
  | `rho` | array ref of numbers (complex, `re, im` pairs) | none | The density matrix, row-major, as `re, im` pairs. | none stated |
  | `work` | array ref of numbers (scratch) | none | Scratch array. The call uses it for its own steps. Its content after the call has no meaning. | Size: 6*N*N, where N=da*db numbers. |

- **Result:** Perl value: scalar. One real number, 0 or more, in bits.
- **Errors:** The call throws `Math::RiceMath::Qinfo::Error::InvalidInput` (kind `invalid_input`; `field` names the input) when it fails. Cause: the same inputs are wrong as for `conditional_entropy`. Correct that input and call again. A wrong number of arguments croaks with the usage text.
- **Example:**

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(mutual_information density_from_ket);

my $s = sqrt 0.5;
my $rho = [ (0) x 32 ];
density_from_ket( 4, [ $s, 0, 0, 0, 0, 0, $s, 0 ], $rho );
printf "%.6g\n", mutual_information( 2, 2, $rho, [ (0) x 96 ] );
```

Output:

```text
2
```

- **Method:** It adds the entropies of the two parts and subtracts the entropy of the whole state.

#### Random states

### `haar_state`

- **In plain words:** Turns random numbers into a random pure state of a system. You need it to test a method on states that are chosen in the fairest way. The library makes no random numbers, so you give them.

- **Call:** `Math::RiceMath::Qinfo::haar_state( $d, $normals, $out )`. Single precision: `haar_state_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | integer | none | the dimension, from 1 to 64. | none stated |
  | `normals` | array ref of numbers | none | exactly `2*d` finite random numbers from the standard normal distribution (mean 0, spread 1), without units. | none stated |
  | `out` | array ref of numbers (output) | none | Output array. The call fills it in place. | Size: 2*d numbers. |

- **Result:** Perl value: returns 1. A ket of length 1, written into `out`.
- **Errors:** The call throws `Math::RiceMath::Qinfo::Error::InvalidInput` (kind `invalid_input`; `field` names the input) when it fails. Cause: `d` is outside 1 to 64, `normals` does not have exactly `2*d` finite numbers, `out` is too short, or all the numbers are zero. Correct that input and call again. A wrong number of arguments croaks with the usage text.
- **Example:**

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(haar_state);

my $out = [ (0) x 4 ];
haar_state( 2, [ 1, 0.5, -0.5, 2 ], $out );
print join( q{ }, map { sprintf '%.6g', $_ } @{$out} ), "\n";
```

Output:

```text
0.426401 0.213201 -0.213201 0.852803
```

- **Method:** It uses pairs of numbers as complex numbers and divides them by their total length.

### `haar_unitary`

- **In plain words:** Turns random numbers into a random rotation of a system. A rotation is a table that keeps all lengths. You need it to test a method on rotations that are chosen in the fairest way.

- **Call:** `Math::RiceMath::Qinfo::haar_unitary( $d, $normals, $out )`. Single precision: `haar_unitary_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | integer | none | the dimension, from 1 to 64. | none stated |
  | `normals` | array ref of numbers | none | exactly `2*d*d` finite random numbers from the standard normal distribution (mean 0, spread 1), without units. | none stated |
  | `out` | array ref of numbers (output) | none | Output array. The call fills it in place. | Size: 2*d*d numbers. |

- **Result:** Perl value: returns 1. A unitary table, written into `out`, row-major.
- **Errors:** The call throws `Math::RiceMath::Qinfo::Error::InvalidInput` (kind `invalid_input`; `field` names the input) when it fails. Cause: `d` is outside 1 to 64, `normals` does not have exactly `2*d*d` finite numbers, `out` is too short, or two columns depend on each other, so that one has length zero after the other is removed. Correct that input and call again. A wrong number of arguments croaks with the usage text.
- **Example:**

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(haar_unitary);

my $out = [ (0) x 8 ];
haar_unitary( 2, [ 1, 0.5, -0.5, 2, 0.3, 1, 0.8, -1 ], $out );
print join( q{ }, map { sprintf '%.6g', $_ } @{$out} ), "\n";
```

Output:

```text
0.65372 0.32686 -0.0622096 0.679663 0.196116 0.65372 0.575671 -0.450323
```

- **Method:** It makes the columns orthogonal one by one (the Gram-Schmidt method), with a positive real part on the diagonal of R.

#### Channel forms

### `choi_from_kraus`

- **In plain words:** Turns the Kraus operators of a channel into one big table, the Choi matrix. You need it to study a channel as one table.

- **Call:** `Math::RiceMath::Qinfo::choi_from_kraus( $d, $kraus, $out )`. Single precision: `choi_from_kraus_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | integer | none | the dimension, from 1 to 8 (`d*d` at most 64). | none stated |
  | `kraus` | array ref of numbers (complex, `re, im` pairs) | none | the operators, each `d*d` finite complex numbers, row-major. | none stated |
  | `out` | array ref of numbers (output) | none | Output array. The call fills it in place. | Size: 2*d**4 numbers. |

- **Result:** Perl value: returns 1. The Choi matrix, written into `out`, row-major. It is not divided by `d`.
- **Errors:** The call throws `Math::RiceMath::Qinfo::Error::InvalidInput` (kind `invalid_input`; `field` names the input) when it fails. Cause: `d` is less than 1 or `d*d` is more than 64, `kraus` is empty, incomplete or not finite, or `out` is too short. Correct that input and call again. A wrong number of arguments croaks with the usage text.
- **Example:**

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(choi_from_kraus qubit_channel_kraus);

my $k = [ (0) x 32 ];
my $n = qubit_channel_kraus( 0, 0.25, $k );
my $kraus = [ @{$k}[ 0 .. 8 * $n - 1 ] ];
my $choi = [ (0) x 32 ];
choi_from_kraus( 2, $kraus, $choi );
print join( q{ }, map { sprintf '%.4g', $_ } @{$choi} ), "\n";
```

Output:

```text
0.75 0 0 0 0 0 0.75 0 0 0 0.25 0 0.25 0 0 0 0 0 0.25 0 0.25 0 0 0 0.75 0 0 0 0 0 0.75 0
```

- **Method:** It sums, for each operator, the outer product of the operator with its conjugate.

### `superoperator_from_kraus`

- **In plain words:** Turns the Kraus operators of a channel into a table that you can multiply by a state. You need it when you want to apply a channel as one multiplication.

- **Call:** `Math::RiceMath::Qinfo::superoperator_from_kraus( $d, $kraus, $out )`. Single precision: `superoperator_from_kraus_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | integer | none | the dimension, from 1 to 8 (`d*d` at most 64). | none stated |
  | `kraus` | array ref of numbers (complex, `re, im` pairs) | none | the operators, each `d*d` finite complex numbers, row-major. | none stated |
  | `out` | array ref of numbers (output) | none | Output array. The call fills it in place. | Size: 2*d**4 numbers. |

- **Result:** Perl value: returns 1. The table, written into `out`, row-major. It works on a state that is stored column by column.
- **Errors:** The call throws `Math::RiceMath::Qinfo::Error::InvalidInput` (kind `invalid_input`; `field` names the input) when it fails. Cause: `d` is less than 1 or `d*d` is more than 64, `kraus` is empty, incomplete or not finite, or `out` is too short. Correct that input and call again. A wrong number of arguments croaks with the usage text.
- **Example:**

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(superoperator_from_kraus qubit_channel_kraus);

my $k = [ (0) x 32 ];
my $n = qubit_channel_kraus( 0, 0.25, $k );
my $kraus = [ @{$k}[ 0 .. 8 * $n - 1 ] ];
my $sup = [ (0) x 32 ];
superoperator_from_kraus( 2, $kraus, $sup );
print join( q{ }, map { sprintf '%.4g', $_ } @{$sup} ), "\n";
```

Output:

```text
0.75 0 0 0 0 0 0.25 0 0 0 0.75 0 0.25 0 0 0 0 0 0.25 0 0.75 0 0 0 0.25 0 0 0 0 0 0.75 0
```

- **Method:** It sums, for each operator, the product of the conjugate of the operator and the operator.

### `ptm_from_kraus`

- **In plain words:** Turns the Kraus operators of a channel on qubits into a table of real numbers, the Pauli transfer matrix. You need it to see what a channel does to X, Y and Z.

- **Call:** `Math::RiceMath::Qinfo::ptm_from_kraus( $n_qubits, $kraus, $out, $work )`. Single precision: `ptm_from_kraus_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n_qubits` | integer | none | the number of qubits, from 1 to 3. | none stated |
  | `kraus` | array ref of numbers (complex, `re, im` pairs) | none | the operators, each `2^n` by `2^n` finite complex numbers. | none stated |
  | `out` | array ref of numbers (output) | none | Output array. The call fills it in place. | Size: D**4 numbers. |
  | `work` | array ref of numbers (scratch) | none | Scratch array. The call uses it for its own steps. Its content after the call has no meaning. | Size: 6*D*D, where D=2**n_qubits numbers. |

- **Result:** Perl value: returns 1. The real table, written into `out`, row-major.
- **Errors:** The call throws `Math::RiceMath::Qinfo::Error::InvalidInput` (kind `invalid_input`; `field` names the input) when it fails. Cause: `n_qubits` is outside 1 to 3, `kraus` is empty, incomplete or not finite, or `out` or `work` is too short. Correct that input and call again. A wrong number of arguments croaks with the usage text.
- **Example:**

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(ptm_from_kraus qubit_channel_kraus);

my $k = [ (0) x 32 ];
my $n = qubit_channel_kraus( 0, 0.25, $k );
my $kraus = [ @{$k}[ 0 .. 8 * $n - 1 ] ];
my ( $out, $work ) = ( [ (0) x 16 ], [ (0) x 24 ] );
ptm_from_kraus( 1, $kraus, $out, $work );
print join( q{ }, map { sprintf '%.4g', $_ } @{$out} ), "\n";
```

Output:

```text
1 0 0 0 0 1 0 0 0 0 0.5 0 0 0 0 0.5
```

- **Method:** It applies the channel to each Pauli string and reads off the part of each Pauli string in the result.

### `kraus_from_choi`

- **In plain words:** Turns the Choi matrix of a channel back into Kraus operators. You need it when you have the big table and want operators.

- **Call:** `Math::RiceMath::Qinfo::kraus_from_choi( $d, $choi, $out, $work )`. Single precision: `kraus_from_choi_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | integer | none | the dimension, from 1 to 8 (`d*d` at most 64). | none stated |
  | `choi` | array ref of numbers (complex, `re, im` pairs) | none | the Choi matrix, `d` to the fourth power finite complex numbers, Hermitian. | none stated |
  | `out` | array ref of numbers (output) | none | Output array. The call fills it in place. | Size: 2*d**4 numbers. |
  | `work` | array ref of numbers (scratch) | none | Scratch array. The call uses it for its own steps. Its content after the call has no meaning. | Size: 4*d**4 numbers. |

- **Result:** Perl value: integer count/dimension. The number of operators, and the operators in `out`. The operators are not unique.
- **Errors:** The call throws `Math::RiceMath::Qinfo::Error::InvalidInput` (kind `invalid_input`; `field` names the input) when it fails. Cause: `d` is less than 1 or `d*d` is more than 64, `choi` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `out` or `work` is too short, or the steps do not converge. Correct that input and call again. A wrong number of arguments croaks with the usage text.
- **Example:**

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(kraus_from_choi qubit_channel_kraus choi_from_kraus);

my $k = [ (0) x 32 ];
my $n = qubit_channel_kraus( 0, 0.25, $k );
my $kraus = [ @{$k}[ 0 .. 8 * $n - 1 ] ];
my $choi = [ (0) x 32 ];
choi_from_kraus( 2, $kraus, $choi );
my ( $out, $work ) = ( [ (0) x 32 ], [ (0) x 64 ] );
my $c = kraus_from_choi( 2, $choi, $out, $work );
print "operators: $c\n";
```

Output:

```text
operators: 2
```

- **Method:** It finds the eigenvalues and eigenvectors of the Choi matrix and scales each eigenvector by the root of its eigenvalue.

### `superoperator_from_choi`

- **In plain words:** Changes the Choi matrix of a channel into its superoperator. You need it to move between the two forms. This function is in the module `represent`.

- **Call:** `Math::RiceMath::Qinfo::superoperator_from_choi( $d, $choi, $out )`. Single precision: `superoperator_from_choi_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | integer | none | the dimension, from 1 to 8. | none stated |
  | `choi` | array ref of numbers (complex, `re, im` pairs) | none | `d` to the fourth power finite complex numbers. | none stated |
  | `out` | array ref of numbers (output) | none | Output array. The call fills it in place. | Size: 2*d**4 numbers. |

- **Result:** Perl value: returns 1. The superoperator, written into `out`.
- **Errors:** The call throws `Math::RiceMath::Qinfo::Error::InvalidInput` (kind `invalid_input`; `field` names the input) when it fails. Cause: `d` is not valid, `choi` has the wrong size or an entry that is not finite, or `out` is too short. Correct that input and call again. A wrong number of arguments croaks with the usage text.
- **Example:**

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(superoperator_from_choi qubit_channel_kraus choi_from_kraus);

my $k = [ (0) x 32 ];
my $n = qubit_channel_kraus( 0, 0.25, $k );
my $kraus = [ @{$k}[ 0 .. 8 * $n - 1 ] ];
my $choi = [ (0) x 32 ];
choi_from_kraus( 2, $kraus, $choi );
my $sup = [ (0) x 32 ];
superoperator_from_choi( 2, $choi, $sup );
print join( q{ }, map { sprintf '%.4g', $_ } @{$sup} ), "\n";
```

Output:

```text
0.75 0 0 0 0 0 0.25 0 0 0 0.75 0 0.25 0 0 0 0 0 0.25 0 0.75 0 0 0 0.25 0 0 0 0 0 0.75 0
```

- **Method:** It copies each entry to a new place by a fixed rule.

### `choi_from_superoperator`

- **In plain words:** Changes the superoperator of a channel into its Choi matrix. It is the inverse of `superoperator_from_choi`. This function is in the module `represent`.

- **Call:** `Math::RiceMath::Qinfo::choi_from_superoperator( $d, $superop, $out )`. Single precision: `choi_from_superoperator_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | integer | none | the dimension, from 1 to 8. | none stated |
  | `superop` | array ref of numbers (complex, `re, im` pairs) | none | `d` to the fourth power finite complex numbers. | none stated |
  | `out` | array ref of numbers (output) | none | Output array. The call fills it in place. | Size: 2*d**4 numbers. |

- **Result:** Perl value: returns 1. The Choi matrix, written into `out`.
- **Errors:** The call throws `Math::RiceMath::Qinfo::Error::InvalidInput` (kind `invalid_input`; `field` names the input) when it fails. Cause: `d` is not valid, `superop` has the wrong size or an entry that is not finite, or `out` is too short. Correct that input and call again. A wrong number of arguments croaks with the usage text.
- **Example:**

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(choi_from_superoperator qubit_channel_kraus superoperator_from_kraus);

my $k = [ (0) x 32 ];
my $n = qubit_channel_kraus( 0, 0.25, $k );
my $kraus = [ @{$k}[ 0 .. 8 * $n - 1 ] ];
my $sup = [ (0) x 32 ];
superoperator_from_kraus( 2, $kraus, $sup );
my $choi = [ (0) x 32 ];
choi_from_superoperator( 2, $sup, $choi );
print join( q{ }, map { sprintf '%.4g', $_ } @{$choi} ), "\n";
```

Output:

```text
0.75 0 0 0 0 0 0.75 0 0 0 0.25 0 0.25 0 0 0 0 0 0.25 0 0.25 0 0 0 0.75 0 0 0 0 0 0.75 0
```

- **Method:** It copies each entry to a new place by a fixed rule.

### `trace_preserving_defect`

- **In plain words:** Tells you how far a channel is from keeping the total chance equal to 1. 0 means that the channel is exact. This function is in the module `represent`.

- **Call:** `Math::RiceMath::Qinfo::trace_preserving_defect( $d, $choi )`. Single precision: `trace_preserving_defect_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | integer | none | the dimension, from 1 to 8. | none stated |
  | `choi` | array ref of numbers (complex, `re, im` pairs) | none | the Choi matrix, `d` to the fourth power finite complex numbers. | none stated |

- **Result:** Perl value: scalar. One real number, 0 or more, without units.
- **Errors:** The call throws `Math::RiceMath::Qinfo::Error::InvalidInput` (kind `invalid_input`; `field` names the input) when it fails. Cause: `d` is not valid, or `choi` has the wrong size or an entry that is not finite. Correct that input and call again. A wrong number of arguments croaks with the usage text.
- **Example:**

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(trace_preserving_defect qubit_channel_kraus choi_from_kraus);

my $k = [ (0) x 32 ];
my $n = qubit_channel_kraus( 0, 0.25, $k );
my $kraus = [ @{$k}[ 0 .. 8 * $n - 1 ] ];
my $choi = [ (0) x 32 ];
choi_from_kraus( 2, $kraus, $choi );
printf "%.6g\n", trace_preserving_defect( 2, $choi );
```

Output:

```text
1.11022e-16
```

- **Method:** It takes the output partial trace of the Choi matrix, subtracts the identity and reports the largest entry size.

### `unital_defect`

- **In plain words:** Tells you how far a channel is from keeping the fully mixed state unchanged. 0 means that it does. This function is in the module `represent`.

- **Call:** `Math::RiceMath::Qinfo::unital_defect( $d, $choi )`. Single precision: `unital_defect_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | integer | none | the dimension, from 1 to 8. | none stated |
  | `choi` | array ref of numbers (complex, `re, im` pairs) | none | the Choi matrix, `d` to the fourth power finite complex numbers. | none stated |

- **Result:** Perl value: scalar. One real number, 0 or more, without units.
- **Errors:** The call throws `Math::RiceMath::Qinfo::Error::InvalidInput` (kind `invalid_input`; `field` names the input) when it fails. Cause: `d` is not valid, or `choi` has the wrong size or an entry that is not finite. Correct that input and call again. A wrong number of arguments croaks with the usage text.
- **Example:**

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(unital_defect qubit_channel_kraus choi_from_kraus);

my $k = [ (0) x 32 ];
my $n = qubit_channel_kraus( 0, 0.25, $k );
my $kraus = [ @{$k}[ 0 .. 8 * $n - 1 ] ];
my $choi = [ (0) x 32 ];
choi_from_kraus( 2, $kraus, $choi );
printf "%.6g\n", unital_defect( 2, $choi );
```

Output:

```text
1.11022e-16
```

- **Method:** It takes the input partial trace of the Choi matrix, subtracts the identity and reports the largest entry size.

### `stinespring_from_kraus`

- **In plain words:** Packs the Kraus operators of a channel into one tall table. The tall table shows the channel as a rotation of a larger system. This function is in the module `represent`.

- **Call:** `Math::RiceMath::Qinfo::stinespring_from_kraus( $d, $kraus, $out )`. Single precision: `stinespring_from_kraus_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | integer | none | the dimension. | none stated |
  | `kraus` | array ref of numbers (complex, `re, im` pairs) | none | the operators, each `d*d` finite complex numbers. | none stated |
  | `out` | array ref of numbers (output) | none | Output array. The call fills it in place. | Size: 2*n*d*d numbers. |

- **Result:** Perl value: integer count/dimension. The number of operators, and the tall table in `out`.
- **Errors:** The call throws `Math::RiceMath::Qinfo::Error::InvalidInput` (kind `invalid_input`; `field` names the input) when it fails. Cause: `d` is not valid, `kraus` is empty, incomplete or not finite, or `out` is too short. Correct that input and call again. A wrong number of arguments croaks with the usage text.
- **Example:**

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(stinespring_from_kraus qubit_channel_kraus);

my $k = [ (0) x 32 ];
my $n = qubit_channel_kraus( 0, 0.25, $k );
my $kraus = [ @{$k}[ 0 .. 8 * $n - 1 ] ];
my $v = [ (0) x ( 8 * $n ) ];
my $c = stinespring_from_kraus( 2, $kraus, $v );
print "blocks: $c\n";
print join( q{ }, map { sprintf '%.4g', $_ } @{$v} ), "\n";
```

Output:

```text
blocks: 2
0.866 0 0 0 0 0 0.5 0 0 0 0.866 0 0.5 0 0 0
```

- **Method:** It places the operators one above the other in a fixed order.

### `kraus_from_stinespring`

- **In plain words:** Takes the Kraus operators back out of the tall table of `stinespring_from_kraus`. This function is in the module `represent`.

- **Call:** `Math::RiceMath::Qinfo::kraus_from_stinespring( $d, $n, $v, $out )`. Single precision: `kraus_from_stinespring_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | integer | none | the dimension. | none stated |
  | `n` | integer | none | the number of operators. | none stated |
  | `v` | array ref of numbers (complex, `re, im` pairs) | none | the tall table, `n*d` by `d`, finite. | none stated |
  | `out` | array ref of numbers (output) | none | Output array. The call fills it in place. | Size: 2*n*d*d numbers. |

- **Result:** Perl value: returns 1. The `n` operators, written into `out`.
- **Errors:** The call throws `Math::RiceMath::Qinfo::Error::InvalidInput` (kind `invalid_input`; `field` names the input) when it fails. Cause: `d` or `n` is not valid, `v` has the wrong size or an entry that is not finite, or `out` is too short. Correct that input and call again. A wrong number of arguments croaks with the usage text.
- **Example:**

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(kraus_from_stinespring qubit_channel_kraus stinespring_from_kraus);

my $k = [ (0) x 32 ];
my $n = qubit_channel_kraus( 0, 0.25, $k );
my $kraus = [ @{$k}[ 0 .. 8 * $n - 1 ] ];
my $v = [ (0) x ( 8 * $n ) ];
stinespring_from_kraus( 2, $kraus, $v );
my $out = [ (0) x ( 8 * $n ) ];
kraus_from_stinespring( 2, $n, $v, $out );
print join( q{ }, map { sprintf '%.4g', $_ } @{$out} ), "\n";
```

Output:

```text
0.866 0 0 0 0 0 0.866 0 0 0 0.5 0 0.5 0 0 0
```

- **Method:** It cuts the tall table into blocks of `d` rows.

### `complementary_channel`

- **In plain words:** Tells you what the surroundings of a system learn when a channel acts on it. This function is in the module `represent`.

- **Call:** `Math::RiceMath::Qinfo::complementary_channel( $d, $kraus, $rho, $out, $work )`. Single precision: `complementary_channel_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | integer | none | the dimension. | none stated |
  | `kraus` | array ref of numbers (complex, `re, im` pairs) | none | the operators, finite. | none stated |
  | `rho` | array ref of numbers (complex, `re, im` pairs) | none | the state, `d*d` finite complex numbers. | none stated |
  | `out` | array ref of numbers (output) | none | Output array. The call fills it in place. | Size: 2*n*n numbers. |
  | `work` | array ref of numbers (scratch) | none | Scratch array. The call uses it for its own steps. Its content after the call has no meaning. | Size: 2*n*d*d numbers. |

- **Result:** Perl value: integer count/dimension. The number of operators `n`, and the `n` by `n` table in `out`.
- **Errors:** The call throws `Math::RiceMath::Qinfo::Error::InvalidInput` (kind `invalid_input`; `field` names the input) when it fails. Cause: an input is not valid, or `out` or `work` is too short. Correct that input and call again. A wrong number of arguments croaks with the usage text.
- **Example:**

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(complementary_channel qubit_channel_kraus);

my $k = [ (0) x 32 ];
my $n = qubit_channel_kraus( 0, 0.25, $k );
my $kraus = [ @{$k}[ 0 .. 8 * $n - 1 ] ];
my $rho = [ 1, 0, 0, 0, 0, 0, 0, 0 ];
my ( $out, $work ) = ( [ (0) x ( 2 * $n * $n ) ], [ (0) x ( 8 * $n ) ] );
my $c = complementary_channel( 2, $kraus, $rho, $out, $work );
print "dimension: $c\n";
print join( q{ }, map { sprintf '%.4g', $_ } @{$out} ), "\n";
```

Output:

```text
dimension: 2
0.75 0 0 0 0 0 0.25 0
```

- **Method:** It computes the trace of K_m times `rho` times the conjugate transpose of K_l for each pair of operators.

#### States

### `density_from_ket`

- **In plain words:** Turns the list of numbers of a pure state into its density matrix. You need it when other functions ask for a density matrix and you have a ket.

- **Call:** `Math::RiceMath::Qinfo::density_from_ket( $d, $ket, $out )`. Single precision: `density_from_ket_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | integer | none | the dimension, from 1 to 64. | none stated |
  | `ket` | array ref of numbers (complex, `re, im` pairs) | none | exactly `d` finite complex numbers, without units. | Make the length 1 first if you want trace 1. |
  | `out` | array ref of numbers (output) | none | Output array. The call fills it in place. | Size: 2*d*d numbers. |

- **Result:** Perl value: returns 1. The density matrix, written into `out`, row-major.
- **Errors:** The call throws `Math::RiceMath::Qinfo::Error::InvalidInput` (kind `invalid_input`; `field` names the input) when it fails. Cause: `d` is outside 1 to 64, `ket` does not have `d` entries or has an entry that is not finite, or `out` is too short. Correct that input and call again. A wrong number of arguments croaks with the usage text.
- **Example:**

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(density_from_ket);

my $out = [ (0) x 8 ];
density_from_ket( 2, [ 0, 0, 1, 0 ], $out );
print join( q{ }, map { sprintf '%.4g', $_ } @{$out} ), "\n";
```

Output:

```text
0 0 0 0 0 0 1 0
```

- **Method:** It multiplies the ket by its own conjugate, entry by entry.

### `purity`

- **In plain words:** Tells you how pure a state is. 1 means that you know the state exactly. You need it as a quick check of how much noise a state has.

- **Call:** `Math::RiceMath::Qinfo::purity( $d, $rho )`. Single precision: `purity_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | integer | none | the dimension, from 1 to 64. | none stated |
  | `rho` | array ref of numbers (complex, `re, im` pairs) | none | the density matrix, `d*d` finite complex numbers, Hermitian, without units. | none stated |

- **Result:** Perl value: scalar. One real number. For a normal state it is from 1 divided by `d` up to 1.
- **Errors:** The call throws `Math::RiceMath::Qinfo::Error::InvalidInput` (kind `invalid_input`; `field` names the input) when it fails. Cause: `d` is outside 1 to 64, or `rho` has the wrong size, has an entry that is not finite, or is not Hermitian. Correct that input and call again. A wrong number of arguments croaks with the usage text.
- **Example:**

```perl
#!/usr/bin/env perl
use strict;
use warnings;
use Math::RiceMath::Qinfo qw(purity);

my $rho = [ 0.75, 0, 0, 0, 0, 0, 0.25, 0 ];
printf "%.6g\n", purity( 2, $rho );
```

Output:

```text
0.625
```

- **Method:** It takes the trace of `rho` times `rho`.

The library does not check unit trace, ket normalization, Bloch radius or Kraus completeness.

## Errors

Every failure throws an object. Catch it with `eval` and test it with `->isa`, as program 2 does.

- The base class is `Math::RiceMath::Qinfo::Error`.
- The classes below it are `InvalidInput`, `NoValue`, `NullPointer`, `Panic` and `UnknownError`.
- A missing library file throws `LibraryNotFound`.
- A wrong number of arguments croaks with the expected usage.

Fields of a native error:

| Method | Meaning |
|---|---|
| `status` | The number `kind + 256*(position+1)` for a named argument. |
| `kind` | 1 to 5, in the order of the classes above. |
| `kind_name` | The lowercase name: `invalid_input`, `no_value`, `null_pointer`, `panic` or `unknown_error`. |
| `field` | The name of the input that caused the error. |
| `reason` | The cause in words. |
| `position` | The zero-based position of the C argument (it counts pointers and lengths), or undef. |
| `set` | A mask of the detail methods that have a value. |

The methods `expected`, `found`, `index`, `expected_value` and `found_value` have a value only when the `set` mask says so. Today the mask is zero, so these methods give undef. A library loading error has `kind_name` and `reason` and no native detail. Printing the object gives the kind, the field and the reason.

## Number types

- Perl numbers are double precision. The `f64` functions use them as they are.
- The `_f32` functions round each input to single precision. They give results as Perl numbers.
- Dimensions are from 1 through 64. Bipartite dimensions obey `da * db <= 64`. Choi and superoperator dimensions obey `d * d <= 64`.
- Bipartite basis index is `i*db + k`. The first qubit is the most significant.
- Entropies and entanglement of formation are in bits.
- Pauli codes: 0 is I, 1 is X, 2 is Y and 3 is Z. Qubit channel codes: 0 bit flip, 1 phase flip, 2 bit-phase flip, 3 depolarizing, 4 amplitude damping, 5 phase damping.
- A partial trace or transpose code is 0 for A and 1 for B.
- Kraus operators are consecutive row-major `d*d` complex blocks. Use the returned count to find the filled blocks of an output array.
- Haar random functions take standard normal samples that you supply. The library has no random generator.

## Accuracy

The checks compare each function with values that were worked out in 60 digit arithmetic and with numpy and scipy. Each function has its own set of rows, for `f64` and for `f32`. The Perl tests replay these rows through the module. They compare the results with the Rust results bit for bit, with the same error codes and fields.

The report has one line of numbers for each function. The largest error for `f64` is 498203.962, for `bures_distance`. For `f32` the largest is 7.771, also for `bures_distance`. All other `f64` functions have a largest error of 9 or less. These numbers describe the rows that were tested. They are not a promise for every input. Read the [validation report](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/validation-report.json) for all numbers.

## Release notes

Newest first. Only what a user of Perl can see is here. The [full change log](https://github.com/ricemath/ricemath-qinfo/blob/main/CHANGELOG.md) has all releases.

### Unreleased

- The Perl module `Math::RiceMath::Qinfo` 0.1.1 is in this repository and in no package registry. Build it from a checkout, as the Install section shows.
- The C library that the module calls has a shared library and a header file. Each function is there for `f64` and for `f32`. Errors come back in a struct.

### Rust 0.1.1 and 0.1.0 (2026-12-08)

- The Rust crate `ricemath-qinfo` is on crates.io. The Perl module calls the same calculations. Both precisions work.

## Help

If you find a fault or have a question, open an issue on the [issues page](https://github.com/ricemath/ricemath-qinfo/issues).

## Technical notes

Notes for people who build and test the binding.

### Why this route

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

### Lint and tests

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

`perl/t/20-docs.t` runs the example script and compares each output line with the marked block in Quick start. It checks the first Perl block byte for byte against the script. It runs every other Perl block that a `text` block follows, and compares its output with that block. It checks that all exported names appear. A mismatch names its block or line.
`perl/t/21-dist.t` copies the distribution into a temporary directory outside
the checkout, runs `perl Makefile.PL`, `make distcheck`, and `make dist`, and
checks the archive includes the example and new tests. It skips with a reason
when make is absent, limits command execution to 50 seconds, and cleans its
temporary directory. It leaves no build products in the checkout.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-qinfo/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-qinfo/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
