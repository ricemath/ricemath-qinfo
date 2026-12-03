#!/usr/bin/env perl
use strict;
use warnings;
use Test2::V0;
use Carp                  qw(croak);
use File::Spec            ();
use FindBin               ();
use Math::RiceMath::Qinfo ();

sub read_text {
    my ($path) = @_;
    open my $fh, '<', $path or croak "$path: $!";
    my $text = do { local $/ = undef; <$fh> };
    close $fh or croak "close $path: $!";
    return $text;
}

my $root     = File::Spec->catdir( $FindBin::Bin, '..', '..' );
my $doc_path = File::Spec->catfile( $root, 'docs', 'perl.md' );
ok( -f $doc_path, 'Perl document exists' ) or bail_out('Perl document is missing');
my $doc      = read_text($doc_path);
my $script   = File::Spec->catfile( $root, 'perl', 'examples', 'example.pl' );
my ($source) = $doc =~ m{^```perl\n(.*?)^```$}gmsx;
is( $source, read_text($script), 'document Perl block equals the example script' );
my $marker = '<!-- expected output of perl/examples/example.pl -->';
my ($expected) = $doc =~ m{^\Q$marker\E\n```text\n(.*?)^```$}gmsx;
ok( defined $expected, 'marked expected output exists' );
open my $run, '-|', $^X, '-I' . File::Spec->catdir( $root, 'perl', 'lib' ), $script
    or croak "run example: $!";
my $actual = do { local $/ = undef; <$run> };
ok( close($run), 'example exits successfully' );
my @want = split /\n/msx, $expected // q{}, -1;
my @got  = split /\n/msx, $actual, -1;
is( scalar @got, scalar @want, 'example output line count' );

for my $i ( 0 .. $#want ) {
    is( $got[$i], $want[$i], 'example output line ' . ( $i + 1 ) );
}
for my $name (@Math::RiceMath::Qinfo::EXPORT_OK) {
    like( $doc, qr/`\Q$name\E`/msx, "document names export $name" );
}

done_testing;

1;
