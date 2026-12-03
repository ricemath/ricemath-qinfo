package Math::RiceMath::Qinfo;

use strict;
use warnings;
use Exporter 'import';

our $VERSION   = '0.1.0';
our @EXPORT_OK = ();

1;

__END__

=head1 NAME

Math::RiceMath::Qinfo - quantum information functions over the ricemath-qinfo C library

=head1 SYNOPSIS

    use Math::RiceMath::Qinfo;
    print "version $Math::RiceMath::Qinfo::VERSION\n";

=head1 DESCRIPTION

This module binds the C library built by C<capi/> with L<FFI::Platypus>.
Later releases add the functions.

=head1 LICENSE

MIT OR Apache-2.0

=cut
