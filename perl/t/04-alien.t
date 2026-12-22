#!/usr/bin/env perl
use strict;
use warnings;
use Test2::V0;
use File::Temp qw(tempdir);
use File::Spec ();
use Math::RiceMath::Qinfo::FFI;

my $dir   = tempdir( CLEANUP => 1 );
my $other = File::Spec->catfile( $dir, 'libricemath_other_capi.so' );
my $mine  = File::Spec->catfile( $dir, 'libricemath_qinfo_capi.so' );
for my $f ( $other, $mine ) {
    open my $fh, '>', $f or die "open $f: $!";
    close $fh or die "close $f: $!";
}
my @names = ('libricemath_qinfo_capi.so');

{
    package Alien::RiceMath;    ## no critic (Modules::ProhibitMultiplePackages) -- test stub
    our @LIBS;
    sub dynamic_libs { return @LIBS }
}
$INC{'Alien/RiceMath.pm'} = __FILE__;

# Given an Alien that lists another module's library first, when the loader runs, then it returns this one.
@Alien::RiceMath::LIBS = ( $other, $mine );
is( Math::RiceMath::Qinfo::FFI::_alien_path( \@names ), $mine, 'own library chosen' );

# Given an Alien that lists only another module's library, when the loader runs, then it returns nothing.
@Alien::RiceMath::LIBS = ($other);
is( Math::RiceMath::Qinfo::FFI::_alien_path( \@names ), undef, 'other library refused' );

# Given an Alien with library_for, when the loader runs, then it uses that method.
{
    no warnings 'once';
    local *Alien::RiceMath::library_for = sub { return $mine };
    @Alien::RiceMath::LIBS = ($other);
    is( Math::RiceMath::Qinfo::FFI::_alien_path( \@names ), $mine, 'library_for used' );
}

# Given an Alien that dies, when the loader runs, then it returns nothing.
{
    no warnings 'once';
    local *Alien::RiceMath::dynamic_libs = sub { die "broken\n" };
    is( Math::RiceMath::Qinfo::FFI::_alien_path( \@names ), undef, 'dying Alien ignored' );
}

done_testing;
