#!/usr/bin/env perl
use strict;
use warnings;
use Test2::V0;
use Carp                  qw(croak);
use File::Spec            ();
use File::Temp            qw(tempfile);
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
my $doc        = read_text($doc_path);
my $perl_block = qr/^```perl\n(.*?)^```\n/msx;
my $text_block = qr/\s*```text\n(.*?)^```$/msx;
my @examples   = $doc =~ m{$perl_block$text_block}gmsx;
my $script     = File::Spec->catfile( $root, 'perl', 'examples', 'example.pl' );
is( $examples[0], read_text($script), 'quick start preserves the example script' );
my $blocks = () = $doc =~ m{^```perl$}gmsx;
is( scalar @examples, 2 * $blocks, 'every Perl example has expected output' );
ok( $blocks >= 56, 'quick starts and all function examples exist' );
{
    local $SIG{ALRM} = sub { croak 'document examples exceeded 50 seconds' };
    alarm 50;
    for ( my $i = 0; $i < @examples; $i += 2 ) {
        my ( $source, $expected ) = @examples[ $i, $i + 1 ];
        my ( $fh,     $script )   = tempfile( 'qinfo-doc-XXXXXXXX', TMPDIR => 1, UNLINK => 1 );
        print {$fh} $source or croak "write example: $!";
        close $fh           or croak "close example: $!";
        open my $run, '-|', $^X, '-I' . File::Spec->catdir( $root, 'perl', 'lib' ), $script
            or croak "run example: $!";
        my $actual = do { local $/ = undef; <$run> };
        ok( close($run), 'example ' . ( $i / 2 + 1 ) . ' exits successfully' );
        is( $actual, $expected, 'example ' . ( $i / 2 + 1 ) . ' output' );
    }
    alarm 0;
}
for my $name (@Math::RiceMath::Qinfo::EXPORT_OK) {
    like( $doc, qr/`\Q$name\E`/msx, "document names export $name" );
    next if $name =~ m{_f32\z}msx;
    my $start     = qr/^\#{3}[ ]\Q$name\E\n/msx;
    my $body      = qr/(.*?)(?=^\#|\z)/msx;
    my ($section) = $doc =~ m{$start$body}msx;
    ok( defined $section, "section for $name" );
    for my $label ( 'In plain words', qw(Call Inputs Result Errors Example Method) ) {
        like( $section // q{}, qr/\*\*\Q$label\E:\*\*/msx, "$name has $label" );
    }
    like(
        $section // q{},
        qr/Name[ ]*\|[ ]*Type[ ]*\|[ ]*Unit[ ]*\|[ ]*Meaning[ ]*\|[ ]*Limits/msx,
        "$name has input columns"
    );
    like( $section // q{}, qr/Math::RiceMath::Qinfo::\Q$name\E\(/msx, "$name has qualified call" );
}
for my $heading (
    'Install',      'Quick start', 'Functions',     'Errors',
    'Number types', 'Accuracy',    'Release notes', 'Help',
    'Technical notes'
    )
{
    like( $doc, qr/^\#{2}[ ]\Q$heading\E$/msx, "page has $heading" );
}
like( $doc, qr/<!--[ ]user-page[ ]-->\s*\z/msx, 'user footer ends the page' );

done_testing;

1;
