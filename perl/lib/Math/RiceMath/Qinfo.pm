package Math::RiceMath::Qinfo;

use strict;
use warnings;
use Carp qw(croak);
use Exporter 'import';
use Math::RiceMath::Qinfo::Error;
use Math::RiceMath::Qinfo::FFI;

our $VERSION   = 'v0.1.1';
our @EXPORT_OK = ();

# One line for each function: name, one letter for each argument, the result letter, the arguments.
# Arguments: n size, r real, e code, c complex array in, o complex array out, x real array in,
# y real array out, z size array, f code array, v three reals in.
# Results: u none, s real, t three reals, k count. The C name is rm_qinfo_ and the name, and
# rm_qinfo_ and the name and _f32 for the single precision twin.
my @TABLE = (
    'bloch_vector c t rho',
    'density_from_bloch vo u r out',
    'pauli_expectation fc s paulis rho',
    'gell_mann_vector ncy u d rho out',
    'density_from_gell_mann nxo u d r out',
    'pauli_channel_kraus rrro k px py pz out',
    'generalized_amplitude_damping_kraus rro k gamma p out',
    'qubit_channel_kraus ero k channel p out',
    'apply_kraus nccoo u d kraus rho out work',
    'depolarize nrco u d p rho out',
    'process_fidelity ncc s d kraus target',
    'average_gate_fidelity ncc s d kraus target',
    'kron ncnco u da a db b out',
    'partial_trace nneco u da db keep rho out',
    'partial_trace_multi zfco k dims keep rho out',
    'permute_subsystems zzco u dims perm rho out',
    'hermitian_eigenvalues ncyo u d a values work',
    'hermitian_eigen ncyoo u d a values vectors work',
    'psd_sqrt ncoo u d a out work',
    'concurrence_pure c s psi',
    'i_concurrence nnc s da db psi',
    'concurrence co s rho work',
    'entanglement_of_formation co s rho work',
    'shannon_entropy x s p',
    'von_neumann_entropy nco s d rho work',
    'renyi_entropy nrco s d alpha rho work',
    'relative_entropy ncco s d rho sigma work',
    'conditional_entropy nnco s da db rho work',
    'mutual_information nnco s da db rho work',
    'fidelity ncco s d rho sigma work',
    'trace_distance ncco s d rho sigma work',
    'bures_distance ncco s d rho sigma work',
    'hilbert_schmidt_distance ncc s d rho sigma',
    'jensen_shannon_divergence ncco s d rho sigma work',
    'haar_state nxo u d normals out',
    'haar_unitary nxo u d normals out',
    'partial_transpose nneco u da db which rho out',
    'negativity nnco s da db rho work',
    'log_negativity nnco s da db rho work',
    'realign nnco u da db rho out',
    'ccnr_norm nnco s da db rho work',
    'superoperator_from_choi nco u d choi out',
    'choi_from_superoperator nco u d superop out',
    'trace_preserving_defect nc s d choi',
    'unital_defect nc s d choi',
    'choi_from_kraus nco u d kraus out',
    'superoperator_from_kraus nco u d kraus out',
    'ptm_from_kraus ncyo u n_qubits kraus out work',
    'kraus_from_choi ncoo k d choi out work',
    'stinespring_from_kraus nco k d kraus out',
    'kraus_from_stinespring nnco u d n v out',
    'complementary_channel nccoo k d kraus rho out work',
    'density_from_ket nco u d ket out',
    'purity nc s d rho',
);

# Platypus types of an argument letter; REAL is double or float.
my %TYPES = (
    n => ['size_t'],
    r => ['REAL'],
    e => ['sint32'],
    c => [ 'opaque', 'size_t' ],
    o => [ 'opaque', 'size_t' ],
    x => [ 'opaque', 'size_t' ],
    y => [ 'opaque', 'size_t' ],
    z => [ 'opaque', 'size_t' ],
    f => [ 'opaque', 'size_t' ],
    v => ['opaque'],
    s => ['opaque'],
    t => ['opaque'],
    k => ['opaque'],
    u => [],
);

# Array letters: pack letter (R is the real type), entries for each length, 1 for an output.
my %ARRAY = (
    c => [ 'R', 2, 0 ],
    o => [ 'R', 2, 1 ],
    x => [ 'R', 1, 0 ],
    y => [ 'R', 1, 1 ],
    z => [ 'J', 1, 0 ],
    f => [ 'l', 1, 0 ],
    v => [ 'R', 0, 0 ],
);

my %SIZE;
for my $letter (qw(d f J l)) {
    my $zero = pack $letter, 0;
    $SIZE{$letter} = length $zero;
}

sub _types {
    my ( $letters, $real ) = @_;
    my @types;
    for my $letter ( split m{}msx, $letters ) {
        push @types, map { $_ eq 'REAL' ? $real : $_ } @{ $TYPES{$letter} };
    }
    return \@types;
}

# Packs an input array, or makes a zero buffer for an output array; fills the call arguments.
sub _array {
    my ( $ctx,  $letter,  $value )  = @_;
    my ( $pack, $divisor, $is_out ) = @{ $ARRAY{$letter} };
    $pack = $ctx->{pack} if $pack eq 'R';
    my $count = scalar @{$value};
    my $buf   = $is_out ? "\0" x ( $count * $SIZE{$pack} ) : pack $pack . q{*}, @{$value};
    my ($ptr) = FFI::Platypus::Buffer::scalar_to_buffer($buf);
    push @{ $ctx->{keep} }, \$buf;
    push @{ $ctx->{args} }, $ptr;
    push @{ $ctx->{args} }, $count / $divisor if $divisor;

    if ($is_out) {
        push @{ $ctx->{post} }, sub { @{$value} = unpack $pack . q{*}, $buf; return 1 };
    }
    return;
}

# The result buffer of a call; gives the code that reads it after the call.
sub _result {
    my ( $ctx, $letter ) = @_;
    return sub { return 1 }
        if $letter eq 'u';
    my $pack  = $letter eq 'k' ? 'J' : $ctx->{pack};
    my $count = $letter eq 't' ? 3   : 1;
    my $buf   = "\0" x ( $count * $SIZE{$pack} );
    my ($ptr) = FFI::Platypus::Buffer::scalar_to_buffer($buf);
    push @{ $ctx->{keep} }, \$buf;
    push @{ $ctx->{args} }, $ptr;
    return sub { return [ unpack $pack . q{*}, $buf ] }

        if $letter eq 't';
    return sub { return unpack $pack, $buf };
}

sub _call {
    my ( $spec, @values ) = @_;
    my @letters = @{ $spec->{letters} };
    croak "usage: $spec->{usage}" if @values != @letters;
    my $function = $spec->{function}
        //= Math::RiceMath::Qinfo::FFI->function( $spec->{cname}, $spec->{types} );
    my $ctx = { args => [], keep => [], post => [], pack => $spec->{pack} };
    for my $i ( 0 .. $#letters ) {
        if ( $ARRAY{ $letters[$i] } ) { _array( $ctx, $letters[$i], $values[$i] ); next; }
        push @{ $ctx->{args} }, $values[$i];
    }
    my $result = _result( $ctx, $spec->{result} );
    my $detail = Math::RiceMath::Qinfo::FFI->new_detail;
    my $status = $function->call( @{ $ctx->{args} }, $detail );
    Math::RiceMath::Qinfo::Error->from_detail( $status, $detail ) if $status != 0;
    $_->() for @{ $ctx->{post} };
    return $result->();
}

for my $row (@TABLE) {
    my ( $name, $letters, $result, $names ) = split /\s+/msx, $row, 4;
    for my $single ( 0, 1 ) {
        my $public = $single ? "${name}_f32" : $name;
        my @shown  = split /\s+/msx, $names // q{};
        my $usage  = join q{, }, @shown;
        my %spec   = (
            cname   => "rm_qinfo_$public",
            letters => [ split m{}msx, $letters ],
            result  => $result,
            pack    => $single ? 'f' : 'd',
            usage   => "$public($usage)",
            types   => _types( $letters . $result, $single ? 'float' : 'double' ),
        );
        ## no critic (TestingAndDebugging::ProhibitNoStrict) -- the subs are made from one table
        no strict 'refs';
        *{ __PACKAGE__ . "::$public" } = sub { return _call( \%spec, @_ ) };
        push @EXPORT_OK, $public;
    }
}

1;

__END__

=head1 NAME

Math::RiceMath::Qinfo - quantum information functions over the ricemath-qinfo C library

=head1 SYNOPSIS

    use Math::RiceMath::Qinfo qw(bloch_vector von_neumann_entropy);
    my $rho = [ 0.75, 0, 0.25, 0.125, 0.25, -0.125, 0.25, 0 ];
    my $r   = bloch_vector($rho);
    my $s   = von_neumann_entropy( 2, $rho, [ (0) x 8 ] );

=head1 DESCRIPTION

This module binds the C library built by C<capi/> with L<FFI::Platypus>.
Each function has a twin with the suffix C<_f32> for single precision.
A matrix or a vector of complex numbers is an array reference of reals: C<re, im, re, im, ...>.
An argument for output (C<out>, C<work>, C<values>, C<vectors>) is an array reference that the
caller sizes, as in the Rust API: the call fills it with the result, in place.
A function with a real result returns it. A function that gives a count returns the count.
A function that gives three reals returns an array reference. All others return 1.
Entropies are in bits.

=head1 FUNCTIONS

=head2 bloch_vector($rho), bloch_vector_f32($rho)

The three Bloch coordinates of a qubit matrix.

=head2 density_from_bloch($r, $out), density_from_bloch_f32($r, $out)

The qubit matrix of the three Bloch coordinates in the array reference C<$r>.

=head2 pauli_expectation($paulis, $rho), pauli_expectation_f32($paulis, $rho)

The expectation of a Pauli string; the codes are 0 (I), 1 (X), 2 (Y) and 3 (Z).

=head2 gell_mann_vector($d, $rho, $out), gell_mann_vector_f32($d, $rho, $out)

The generalized Bloch coordinates of a C<$d> by C<$d> matrix, C<$d * $d - 1> reals.

=head2 density_from_gell_mann($d, $r, $out), density_from_gell_mann_f32($d, $r, $out)

The matrix of the generalized Bloch coordinates C<$r>.

=head2 pauli_channel_kraus($px, $py, $pz, $out), pauli_channel_kraus_f32($px, $py, $pz, $out)

The Kraus operators of a Pauli channel; returns the operator count.

=head2 generalized_amplitude_damping_kraus($gamma, $p, $out), generalized_amplitude_damping_kraus_f32($gamma, $p, $out)

The Kraus operators of generalized amplitude damping; returns the operator count.

=head2 qubit_channel_kraus($channel, $p, $out), qubit_channel_kraus_f32($channel, $p, $out)

The Kraus operators of a named qubit channel (code 0 to 5); returns the operator count.

=head2 apply_kraus($d, $kraus, $rho, $out, $work), apply_kraus_f32($d, $kraus, $rho, $out, $work)

The output matrix of a Kraus channel.

=head2 depolarize($d, $p, $rho, $out), depolarize_f32($d, $p, $rho, $out)

The matrix after depolarizing noise.

=head2 process_fidelity($d, $kraus, $target), process_fidelity_f32($d, $kraus, $target)

The process fidelity of a channel and a target matrix.

=head2 average_gate_fidelity($d, $kraus, $target), average_gate_fidelity_f32($d, $kraus, $target)

The average gate fidelity of a channel and a target matrix.

=head2 kron($da, $a, $db, $b, $out), kron_f32($da, $a, $db, $b, $out)

The Kronecker product of two matrices.

=head2 partial_trace($da, $db, $keep, $rho, $out), partial_trace_f32($da, $db, $keep, $rho, $out)

The partial trace; C<$keep> is 0 (keep A) or 1 (keep B).

=head2 partial_trace_multi($dims, $keep, $rho, $out), partial_trace_multi_f32($dims, $keep, $rho, $out)

The partial trace of several subsystems; C<$keep> has one 0 or 1 for each subsystem.
It returns the dimension of the result.

=head2 permute_subsystems($dims, $perm, $rho, $out), permute_subsystems_f32($dims, $perm, $rho, $out)

The matrix with its subsystems in a new order.

=head2 hermitian_eigenvalues($d, $a, $values, $work), hermitian_eigenvalues_f32($d, $a, $values, $work)

The eigenvalues of a Hermitian matrix, ascending.

=head2 hermitian_eigen($d, $a, $values, $vectors, $work), hermitian_eigen_f32($d, $a, $values, $vectors, $work)

The eigenvalues and the eigenvectors (columns) of a Hermitian matrix.

=head2 psd_sqrt($d, $a, $out, $work), psd_sqrt_f32($d, $a, $out, $work)

The square root of a positive semidefinite matrix.

=head2 concurrence_pure($psi), concurrence_pure_f32($psi)

The concurrence of a pure two-qubit state.

=head2 i_concurrence($da, $db, $psi), i_concurrence_f32($da, $db, $psi)

The I-concurrence of a pure bipartite state.

=head2 concurrence($rho, $work), concurrence_f32($rho, $work)

The concurrence of a two-qubit matrix.

=head2 entanglement_of_formation($rho, $work), entanglement_of_formation_f32($rho, $work)

The entanglement of formation of a two-qubit matrix.

=head2 shannon_entropy($p), shannon_entropy_f32($p)

The Shannon entropy of a probability list.

=head2 von_neumann_entropy($d, $rho, $work), von_neumann_entropy_f32($d, $rho, $work)

The von Neumann entropy of a matrix.

=head2 renyi_entropy($d, $alpha, $rho, $work), renyi_entropy_f32($d, $alpha, $rho, $work)

The Renyi entropy of a matrix.

=head2 relative_entropy($d, $rho, $sigma, $work), relative_entropy_f32($d, $rho, $sigma, $work)

The relative entropy of two matrices.

=head2 conditional_entropy($da, $db, $rho, $work), conditional_entropy_f32($da, $db, $rho, $work)

The conditional entropy of a bipartite matrix.

=head2 mutual_information($da, $db, $rho, $work), mutual_information_f32($da, $db, $rho, $work)

The mutual information of a bipartite matrix.

=head2 fidelity($d, $rho, $sigma, $work), fidelity_f32($d, $rho, $sigma, $work)

The squared Uhlmann fidelity of two matrices.

=head2 trace_distance($d, $rho, $sigma, $work), trace_distance_f32($d, $rho, $sigma, $work)

The trace distance of two matrices.

=head2 bures_distance($d, $rho, $sigma, $work), bures_distance_f32($d, $rho, $sigma, $work)

The Bures distance of two matrices.

=head2 hilbert_schmidt_distance($d, $rho, $sigma), hilbert_schmidt_distance_f32($d, $rho, $sigma)

The Hilbert-Schmidt distance of two matrices.

=head2 jensen_shannon_divergence($d, $rho, $sigma, $work), jensen_shannon_divergence_f32($d, $rho, $sigma, $work)

The quantum Jensen-Shannon divergence of two matrices, in bits.

=head2 haar_state($d, $normals, $out), haar_state_f32($d, $normals, $out)

A Haar random state from C<2 * $d> normal samples.

=head2 haar_unitary($d, $normals, $out), haar_unitary_f32($d, $normals, $out)

A Haar random unitary from C<2 * $d * $d> normal samples.

=head2 partial_transpose($da, $db, $which, $rho, $out), partial_transpose_f32($da, $db, $which, $rho, $out)

The partial transpose; C<$which> is 0 (A) or 1 (B).

=head2 negativity($da, $db, $rho, $work), negativity_f32($da, $db, $rho, $work)

The negativity of a bipartite matrix.

=head2 log_negativity($da, $db, $rho, $work), log_negativity_f32($da, $db, $rho, $work)

The logarithmic negativity of a bipartite matrix, in bits.

=head2 realign($da, $db, $rho, $out), realign_f32($da, $db, $rho, $out)

The realigned matrix of a bipartite matrix.

=head2 ccnr_norm($da, $db, $rho, $work), ccnr_norm_f32($da, $db, $rho, $work)

The CCNR norm of a bipartite matrix.

=head2 superoperator_from_choi($d, $choi, $out), superoperator_from_choi_f32($d, $choi, $out)

The superoperator of a Choi matrix.

=head2 choi_from_superoperator($d, $superop, $out), choi_from_superoperator_f32($d, $superop, $out)

The Choi matrix of a superoperator.

=head2 trace_preserving_defect($d, $choi), trace_preserving_defect_f32($d, $choi)

The distance of a Choi matrix from trace preservation.

=head2 unital_defect($d, $choi), unital_defect_f32($d, $choi)

The distance of a Choi matrix from unitality.

=head2 choi_from_kraus($d, $kraus, $out), choi_from_kraus_f32($d, $kraus, $out)

The Choi matrix of Kraus operators.

=head2 superoperator_from_kraus($d, $kraus, $out), superoperator_from_kraus_f32($d, $kraus, $out)

The superoperator of Kraus operators.

=head2 ptm_from_kraus($n_qubits, $kraus, $out, $work), ptm_from_kraus_f32($n_qubits, $kraus, $out, $work)

The Pauli transfer matrix of Kraus operators, as reals.

=head2 kraus_from_choi($d, $choi, $out, $work), kraus_from_choi_f32($d, $choi, $out, $work)

The Kraus operators of a Choi matrix; returns the operator count.

=head2 stinespring_from_kraus($d, $kraus, $out), stinespring_from_kraus_f32($d, $kraus, $out)

The Stinespring isometry of Kraus operators; returns the operator count.

=head2 kraus_from_stinespring($d, $n, $v, $out), kraus_from_stinespring_f32($d, $n, $v, $out)

The Kraus operators of a Stinespring isometry of C<$n> blocks.

=head2 complementary_channel($d, $kraus, $rho, $out, $work), complementary_channel_f32($d, $kraus, $rho, $out, $work)

The output matrix of the complementary channel; returns its dimension.

=head2 density_from_ket($d, $ket, $out), density_from_ket_f32($d, $ket, $out)

The matrix C<|ket><ket|> of a ket.

=head2 purity($d, $rho), purity_f32($d, $rho)

The purity C<tr(rho^2)> of a matrix.

=head1 ERRORS

A call that fails throws an object of a class of L<Math::RiceMath::Qinfo::Error>:
C<InvalidInput>, C<NoValue>, C<NullPointer>, C<Panic> or C<UnknownError>, one for each kind of
the C status. The object holds the status, the kind, the field, the reason, the argument
position and the number fields of the C error detail. A missing library throws
C<Math::RiceMath::Qinfo::Error::LibraryNotFound>. A call with the wrong number of arguments croaks.

=head1 LICENSE

MIT OR Apache-2.0

=cut
