#!/usr/bin/env perl
use strict;
use warnings;
use Test2::V0;
use Carp                  qw(croak);
use File::Find            ();
use File::Spec            ();
use File::Temp            qw(tempfile);
use FindBin               ();
use Pod::Checker          ();
use Math::RiceMath::Qinfo ();

my $root = File::Spec->catdir( $FindBin::Bin, '..' );
my $lib  = File::Spec->catdir( $root,         'lib' );

sub read_text {
    my ($path) = @_;
    open my $fh, '<', $path or croak "open $path: $!";
    my $text = do { local $/ = undef; <$fh> };
    close $fh or croak "close $path: $!";
    return $text;
}

local $SIG{ALRM} = sub { croak 'POD checks exceeded 50 seconds' };
alarm 50;

# Given the module files, when checked, then POD has no errors or warnings.
my @modules;
File::Find::find(
    {   no_chdir => 1,
        wanted   => sub {
            push @modules, $File::Find::name if -f $_ && m{[.]pm\z}msx;
        },
    },
    $lib
);
ok( scalar @modules, 'module files found' );
for my $path ( sort @modules ) {
    my $checker = Pod::Checker->new( -warnings => 2 );
    $checker->parse_from_file($path);
    is( $checker->num_errors,   0, "$path has no POD errors" );
    is( $checker->num_warnings, 0, "$path has no POD warnings" );
}
my $source = read_text( File::Spec->catfile( $lib, 'Math', 'RiceMath', 'Qinfo.pm' ) );
my ($pod) = $source =~ m{^__END__\s*\n(.*)\z}msx;
$pod //= q{};

# Given the separate POD, when compared, then perldoc gets the same documentation.
my $standalone = File::Spec->catfile( $lib, 'Math', 'RiceMath', 'Qinfo.pod' );
is( read_text($standalone), $pod, 'standalone POD matches the module POD' );
my $standalone_checker = Pod::Checker->new( -warnings => 2 );
$standalone_checker->parse_from_file($standalone);
is( $standalone_checker->num_errors,   0, 'standalone POD has no errors' );
is( $standalone_checker->num_warnings, 0, 'standalone POD has no warnings' );

# Given the main POD, when sections and exports are read, then all are documented.
my @required = (
    qw(NAME VERSION SYNOPSIS DESCRIPTION INSTALLATION EXPORTS FUNCTIONS ERRORS),
    'NUMBER TYPES AND ACCURACY',
    'SEE ALSO', 'SUPPORT', 'AUTHOR', 'COPYRIGHT AND LICENSE'
);
my @headings = $pod =~ m{^=head1[ ]([^\n]+)}gmsx;
is( \@headings, \@required, 'standard sections appear in order' );
like( $pod, qr{https://justanyone[.]com}msx, 'copyright holder site is present' );
for my $name (@Math::RiceMath::Qinfo::EXPORT_OK) {
    my $heading = qr/^=head2[^\n]*\b\Q$name\E\b[^\n]*\n/msx;
    my $section = qr/(.*?)(?=^=head[12]|^=cut|\z)/msx;
    my ($body)  = $pod =~ m{$heading$section}msx;
    like( $body // q{}, qr/\S/msx, "$name has non-empty head2 documentation" );
}

# Given the SYNOPSIS, when run as Perl, then it prints calculated results.
my ($synopsis) = $pod =~ m{^=head1[ ]SYNOPSIS\n(.*?)(?=^=head1)}msx;
my @code       = ( $synopsis // q{} ) =~ m{^[ ]{4}([^\n]*)}gmsx;
my $program    = join "\n", @code;
like( $program, qr/use[ ]strict;/msx,                      'SYNOPSIS enables strict' );
like( $program, qr/use[ ]warnings;/msx,                    'SYNOPSIS enables warnings' );
like( $program, qr/use[ ]Math::RiceMath::Qinfo[ ]qw\(/msx, 'SYNOPSIS imports functions' );
unlike( $program, qr/\$VERSION/msx, 'SYNOPSIS does not just print VERSION' );
SKIP: {
    my $have  = eval { Math::RiceMath::Qinfo::FFI::library_path(); 1 };
    my $error = $@;
    croak $error if !$have && defined $ENV{RICEMATH_QINFO_LIB};
    croak $error
        if !$have
        && ( !ref $error || !$error->isa('Math::RiceMath::Qinfo::Error::LibraryNotFound') );
    skip 'no native library on this machine', 2 if !$have;
    my ( $fh, $script ) = tempfile( 'qinfo-pod-XXXXXXXX', TMPDIR => 1, UNLINK => 1 );
    print {$fh} $program or croak "write SYNOPSIS: $!";
    close $fh            or croak "close SYNOPSIS: $!";
    open my $run, '-|', $^X, '-I' . $lib, $script or croak "run SYNOPSIS: $!";
    my $output = do { local $/ = undef; <$run> };
    ok( close($run), 'SYNOPSIS exits successfully' );
    is( $output, "pure: 1\nmixed: 0.5\n", 'SYNOPSIS prints calculated results' );
}

# Given Changes, when its version is read, then it includes the current release.
my $changes = File::Spec->catfile( $root, 'Changes' );
ok( -f $changes, 'Changes exists' );
( my $version = $Math::RiceMath::Qinfo::VERSION ) =~ s/\Av//msx;
like( read_text($changes), qr/^v?\Q$version\E(?:\s|\z)/msx, 'Changes names current version' );
alarm 0;
done_testing;

1;
