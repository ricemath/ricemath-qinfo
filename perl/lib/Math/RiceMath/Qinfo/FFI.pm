package Math::RiceMath::Qinfo::FFI;

use strict;
use warnings;
use File::Basename qw(dirname);
use File::Spec     ();
use Math::RiceMath::Qinfo::Error;

our $VERSION = '0.1.0';

my $HERE     = dirname( File::Spec->rel2abs(__FILE__) );
my $DETAIL   = 'record(Math::RiceMath::Qinfo::FFI::Detail)*';
my $platypus = undef;

# The library: RICEMATH_QINFO_LIB, else target/release under the repository root.
sub library_path {
    my $suffix  = $^O eq 'darwin' ? 'dylib' : 'so';
    my @up      = ( File::Spec->updir ) x 5;
    my $release = File::Spec->catdir( $HERE, @up, 'target', 'release' );
    my $default = File::Spec->catfile( $release, "libricemath_qinfo_capi.$suffix" );
    my $env     = $ENV{RICEMATH_QINFO_LIB};
    for my $path ( grep { defined $_ && $_ ne q{} } ( $env, $default ) ) {
        return $path if -f $path;
    }
    my $named = $env // 'unset';
    return Math::RiceMath::Qinfo::Error::LibraryNotFound->throw(
        kind_name => 'library_not_found',
        reason    => "RICEMATH_QINFO_LIB is $named and $default does not exist",
    );
}

sub platypus {
    return $platypus if defined $platypus;
    require FFI::Platypus;
    require FFI::Platypus::Buffer;
    my $path = library_path();
    Math::RiceMath::Qinfo::FFI::Detail->layout;
    my $ffi = FFI::Platypus->new( api => 2 );
    $ffi->lib($path);
    $platypus = $ffi;
    return $ffi;
}

# A function of the C library: the argument types, then the detail record, give a status.
sub function {
    my ( $class, $cname, $types ) = @_;
    my @all = ( @{$types}, $DETAIL );
    return platypus()->function( $cname => \@all => 'sint32' );
}

sub new_detail {
    return Math::RiceMath::Qinfo::FFI::Detail->new;
}

## no critic (Modules::ProhibitMultiplePackages) -- the record of the C error detail
package Math::RiceMath::Qinfo::FFI::Detail;

# Field order and types of rm_qinfo_error_detail in the C header.
sub layout {
    require FFI::Platypus::Record;
    FFI::Platypus::Record::record_layout_1(
        sint32        => 'code',
        uint32        => 'set',
        uint64        => 'expected',
        uint64        => 'found',
        uint64        => 'index',
        double        => 'expected_value',
        double        => 'found_value',
        'string(32)'  => 'field',
        'string(128)' => 'reason',
    );
    return 1;
}

1;

__END__

=head1 NAME

Math::RiceMath::Qinfo::FFI - internal: loads the C library with FFI::Platypus

=head1 DESCRIPTION

This module is internal. It finds the C library, makes the L<FFI::Platypus> object and the
record of the C error detail. FFI::Platypus loads at the first call, not at C<use>.

=head1 FUNCTIONS

=over 4

=item C<library_path>

Gives the path of the library: the file named by C<RICEMATH_QINFO_LIB>, else
C<target/release/libricemath_qinfo_capi.so> (C<.dylib> on macOS) under the repository root.
It throws C<Math::RiceMath::Qinfo::Error::LibraryNotFound>, naming both places, when neither exists.

=item C<platypus>

Gives the shared L<FFI::Platypus> object, API level 2.

=item C<function>

Gives the function of a C name and a list of Platypus types. The detail record is the last argument.

=item C<new_detail>

Gives a new record of the C error detail.

=back

=head1 LICENSE

MIT OR Apache-2.0

=cut
