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

Math::RiceMath::Qinfo - quantum information functions; see the Qinfo.pod file

=cut
