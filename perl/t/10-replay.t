#!/usr/bin/env perl
use strict;
use warnings;
use Test2::V0;
use File::Spec ();
use FindBin    ();
use lib "$FindBin::Bin/lib";
use Replay qw(read_results call_row names);

eval { require FFI::Platypus; 1 } or skip_all('FFI::Platypus is not installed');

# Outside a repository checkout with no results file, there is nothing to replay.
plan( skip_all => 'repository checkout required: RICEMATH_QINFO_RESULTS is not set' )
    if !-f File::Spec->catfile( $FindBin::Bin, File::Spec->updir, File::Spec->updir, 'Cargo.toml' )
    && !( defined $ENV{RICEMATH_QINFO_RESULTS} && $ENV{RICEMATH_QINFO_RESULTS} ne q{} );

# Given RICEMATH_QINFO_RESULTS is unset, this file dies with a message naming the variable.
my $path = $ENV{RICEMATH_QINFO_RESULTS};
die "RICEMATH_QINFO_RESULTS is not set: it names the file of fixture results\n"
    if !defined $path || $path eq q{};

# Given the unset variable, when this file runs in a child process, then it fails and names it.
{
    local $ENV{RICEMATH_QINFO_RESULTS} = undef;
    delete $ENV{RICEMATH_QINFO_RESULTS};
    ## no critic (InputOutput::ProhibitBacktickOperators) -- the child process output is the thing tested
    my $output = qx{"$^X" @{[ map {"-I$_"} @INC ]} "$0" 2>&1};
    isnt( $? >> 8, 0, 'child without RICEMATH_QINFO_RESULTS fails' );
    like( $output, qr/RICEMATH_QINFO_RESULTS/msx, 'the message names the variable' );
}

# Given the results of the Rust core, when each R line is replayed through the public subs,
# then the status, the result bits and the detail field are the same.
my ( $rows, $end ) = read_results($path);
my ( %seen, @differences, %count );
for my $row ( @{$rows} ) {
    my ( undef, $precision, $name, $id, undef, undef, $code, $bits, $field ) = @{$row};
    $count{$precision}++;
    $seen{"$precision:$name"} = 1;
    my ( $status, $got_bits, $got_field ) = call_row($row);
    my @why;
    push @why,         "status $status != $code"    if $status != $code;
    push @why,         "bits $got_bits != $bits"    if $got_bits ne $bits;
    push @why,         "field $got_field != $field" if $got_field ne $field;
    push @differences, "$precision $name $id: " . join q{; }, @why if @why;
}
note("replayed $_ lines: $count{$_}") for sort keys %count;
note( 'difference: ' . $_ )
    for grep {defined} @differences[ 0 .. ( @differences > 10 ? 9 : $#differences ) ];
note( 'differences: ' . scalar @differences );
is( \@differences, [], 'every R line has the same status, bits and detail field' );

# Given the file, when counted, then the R count equals END and every function has a line.
ok( defined $end, 'the file has an END line' );
is( scalar @{$rows}, $end, 'the R count equals END' );
my @missing = grep { !$seen{"f64:$_"} || !$seen{"f32:$_"} } names();
is( \@missing,              [], 'every function has a line in both precisions' );
is( scalar( () = names() ), 31, 'the table has 31 functions' );

done_testing;
