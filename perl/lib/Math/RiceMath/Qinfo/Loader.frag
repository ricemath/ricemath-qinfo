# File names of the C library on this platform, in the order to try.
sub library_filenames {
    my ($os) = @_;
    $os //= $^O;
    return qw(ricemath_qinfo_capi.dll libricemath_qinfo_capi.dll) if $os eq 'MSWin32';
    return ('libricemath_qinfo_capi.dylib')                       if $os eq 'darwin';
    return ('libricemath_qinfo_capi.so');
}

sub _first_in {
    my ( $dirs, $names ) = @_;
    for my $dir ( grep { defined $_ && $_ ne q{} } @{$dirs} ) {
        for my $name ( @{$names} ) {
            my $path = File::Spec->catfile( $dir, $name );
            return $path if -f $path;
        }
    }
    return;
}

sub _alien_path {
    my $found = eval {
        require Alien::RiceMath;
        my @libs = Alien::RiceMath->dynamic_libs;
        $libs[0];
    };
    return $found if defined $found && -f $found;
    return;
}

sub _share_path {
    my ($names) = @_;
    my @dirs = map { File::Spec->catdir( $_, 'auto', 'share', 'dist', 'Math-RiceMath-Qinfo' ) } @INC;
    return _first_in( \@dirs, $names );
}

sub _system_path {
    my ($names) = @_;
    my $sep      = $^O eq 'MSWin32' ? q{;} : q{:};
    my $checklib = eval {
        require FFI::CheckLib;
        FFI::CheckLib::find_lib( lib => 'ricemath_qinfo_capi' );
    };
    return $checklib if defined $checklib && -f $checklib;
    my @dirs;
    for my $var (qw(LD_LIBRARY_PATH DYLD_LIBRARY_PATH)) {
        push @dirs, split m{\Q$sep\E}msx, $ENV{$var} // q{};
    }
    push @dirs, split m{\Q$sep\E}msx, $ENV{PATH} // q{} if $^O eq 'MSWin32';
    push @dirs, qw(/usr/local/lib /usr/lib /opt/homebrew/lib);
    return _first_in( \@dirs, $names );
}

# The library: RICEMATH_QINFO_LIB, Alien::RiceMath, the share directory, the system, target/release.
sub library_path {
    my @names = library_filenames();
    my $env   = $ENV{RICEMATH_QINFO_LIB};
    if ( defined $env && $env ne q{} ) {
        return $env if -f $env;
        return Math::RiceMath::Qinfo::Error::LibraryNotFound->throw(
            kind_name => 'library_not_found',
            reason    => "RICEMATH_QINFO_LIB is set to $env and that file does not exist",
        );
    }
    my $found = _alien_path() // _share_path( \@names ) // _system_path( \@names );
    return $found if defined $found;
    my @up      = ( File::Spec->updir ) x 5;
    my $release = File::Spec->catdir( $HERE, @up, 'target', 'release' );
    $found = _first_in( [$release], \@names );
    return $found if defined $found;
    my $url = 'https://github.com/ricemath/ricemath-qinfo/releases';
    return Math::RiceMath::Qinfo::Error::LibraryNotFound->throw(
        kind_name => 'library_not_found',
        reason    => "library $names[0] not found: set RICEMATH_QINFO_LIB to its path "
            . "or install a prebuilt archive from $url",
    );
}

