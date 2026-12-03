#!/usr/bin/env perl
use strict;
use warnings;
use Test2::V0;
use Archive::Tar       ();
use Carp               qw(croak);
use Cwd                qw(getcwd);
use File::Copy         qw(copy);
use File::Find         ();
use File::Path         qw(make_path);
use File::Spec         ();
use File::Temp         qw(tempdir);
use ExtUtils::Manifest qw(fullcheck);
use FindBin            ();

my $make       = 'make';
my @candidates = map { File::Spec->catfile( $_, $make ) } File::Spec->path;
skip_all('make is not installed') if !grep { -f $_ && -x $_ } @candidates;
my $source = File::Spec->rel2abs( File::Spec->catdir( $FindBin::Bin, '..' ) );
my $temp   = tempdir( 'qinfo-perl-dist-XXXXXXXX', TMPDIR => 1, CLEANUP => 1 );
File::Find::find(
    {   no_chdir => 1,
        wanted   => sub {
            my $rel  = File::Spec->abs2rel( $File::Find::name, $source );
            my $dest = File::Spec->catfile( $temp, $rel );
            if ( -d $File::Find::name ) { make_path($dest); }
            else { copy( $File::Find::name, $dest ) or croak "copy $rel: $!"; }
            return;
        },
    },
    $source
);
my $cwd = getcwd();
chdir $temp or croak "chdir $temp: $!";
my ( $missing, $extra ) = fullcheck();
is( $missing, [], 'all manifest entries exist in the copy' );
is( $extra,   [], 'every copied file is in the manifest' );
{
    local $SIG{ALRM} = sub { croak 'distribution check exceeded 50 seconds' };
    alarm 50;
    for my $command ( [ $^X, 'Makefile.PL' ], [ $make, 'distcheck' ], [ $make, 'dist' ] ) {
        open my $run, '-|', @{$command} or croak "run @{$command}: $!";
        my $output = do { local $/ = undef; <$run> };
        ok( close($run), "@{$command} succeeds" );
        unlike(
            $output,
            qr/(?:Not[ ]in[ ]MANIFEST|No[ ]such[ ]file)/msx,
            "@{$command} has no missing distribution files"
        );
    }
    alarm 0;
}
my @archives = glob 'Math-RiceMath-Qinfo-*.tar.gz';
is( scalar @archives, 1, 'one distribution tarball was made' );
if (@archives) {
    my $tar   = Archive::Tar->new( $archives[0], 1 );
    my @files = $tar->list_files;
    for my $path (qw(examples/example.pl t/20-docs.t t/21-dist.t)) {
        ok( scalar( grep {m{/\Q$path\E\z}msx} @files ), "tarball contains $path" );
    }
}
chdir $cwd or croak "restore directory: $!";
done_testing;

1;
