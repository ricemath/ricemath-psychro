package Math::RiceMath::Psychro::FFI;

use strict;
use warnings;
use Cwd            qw(abs_path);
use File::Basename qw(basename dirname);
use File::Spec;
use FFI::Platypus 2.00;
use Math::RiceMath::Psychro::Error;

our $VERSION = 'v0.1.1';

my $ffi;

my $URL = 'https://github.com/ricemath/ricemath-psychro/releases';

# File names of the C library on the platform $os, in the order of search.
sub library_names {
    my ($os) = @_;
    $os //= $^O;
    return qw(ricemath_psychro_capi.dll libricemath_psychro_capi.dll) if $os eq 'MSWin32';
    return 'libricemath_psychro_capi.dylib'                          if $os eq 'darwin';
    return 'libricemath_psychro_capi.so';
}

sub _first_file {
    my (@files) = @_;
    for my $file (@files) {
        return $file if defined $file && -f $file;
    }
    return;
}

sub _in_dirs {
    my ( $names, @dirs ) = @_;
    my @files;
    for my $dir (@dirs) {
        push @files, map { File::Spec->catfile( $dir, $_ ) } @{$names};
    }
    return _first_file(@files);
}

sub _from_alien {
    my ($names) = @_;
    my %want    = map  { $_ => 1 } @{$names};
    my @libs    = eval { require Alien::RiceMath; Alien::RiceMath->dynamic_libs };
    return _first_file( grep { $want{ basename($_) } } @libs );
}

sub _from_checklib {
    my @libs = eval {
        require FFI::CheckLib;
        FFI::CheckLib::find_lib( lib => 'ricemath_psychro_capi' );
    };
    return _first_file(@libs);
}

sub _system_dirs {
    my ($os) = @_;
    my $var =
          $os eq 'MSWin32' ? 'PATH'
        : $os eq 'darwin'  ? 'DYLD_LIBRARY_PATH'
        :                    'LD_LIBRARY_PATH';
    my $sep  = $os eq 'MSWin32' ? q{;} : q{:};
    my @dirs = grep { $_ ne q{} } split /\Q$sep\E/x, $ENV{$var} // q{};
    return ( @dirs, qw(/usr/local/lib /usr/lib /opt/homebrew/lib) );
}

sub _not_found {
    my ($tried) = @_;
    return Math::RiceMath::Psychro::Error::LibraryNotFound->throw(
        message => "C library not found: $tried; get a prebuilt archive from $URL" );
}

# Path of the C library. The first existing file of: RICEMATH_PSYCHRO_LIB, Alien::RiceMath,
# the share directory, FFI::CheckLib, the system directories, target/release of the repository.
sub library_path {
    my ( $given_root, $os ) = @_;    # optional repository root and platform, for tests
    $os //= $^O;
    my @names = library_names($os);
    my $all   = join ' or ', @names;
    my $env   = $ENV{RICEMATH_PSYCHRO_LIB};
    if ( defined $env && $env ne q{} ) {
        return $env if -f $env;
        return _not_found( "RICEMATH_PSYCHRO_LIB=$env is not a file. Set it to the file $all "
                . '(cargo builds it in target/release)' );
    }
    my @share = map { File::Spec->catdir( $_, qw(auto share dist Math-RiceMath-Psychro) ) }
        grep { !ref } @INC;
    my $up    = File::Spec->catdir( ( File::Spec->updir ) x 5 );
    my $root  = $given_root // abs_path( File::Spec->catdir( dirname( abs_path(__FILE__) ), $up ) );
    my $build = File::Spec->catdir( $root // File::Spec->curdir, 'target', 'release' );
    return
           _from_alien( \@names )
        // _in_dirs( \@names, @share )
        // _from_checklib()
        // _in_dirs( \@names, _system_dirs($os) )
        // _in_dirs( \@names, $build )
        // _not_found( "tried RICEMATH_PSYCHRO_LIB (not set), Alien::RiceMath, the share and "
            . "system directories and $build for $all" );
}

sub ffi {
    return $ffi //= FFI::Platypus->new( api => 2, lib => library_path() );
}

sub kind_name {
    my ($status) = @_;
    my $f = ffi()->function( 'rm_psychro_error_kind_name' => ['sint32'] => 'string' );
    return $f->call($status);
}

# Attach one export: takes the inputs, gives ($status, @outputs).
sub attach {
    my ( $c_name, $n_in, $n_out, $type ) = @_;
    $type //= 'double';    # 'float' for the _f32 exports
    my $f = ffi()->function( $c_name => [ ($type) x $n_in, ("$type*") x $n_out ] => 'sint32' );
    return sub {
        my @out    = (0) x $n_out;
        my $status = $f->call( @_[ 0 .. $n_in - 1 ], map { \$_ } @out );
        return ( $status, @out );
    };
}

1;

__END__

=head1 NAME

Math::RiceMath::Psychro::FFI - internal FFI::Platypus plumbing

=head1 DESCRIPTION

Internal: finds the C library and attaches its exports. The search order is:
C<RICEMATH_PSYCHRO_LIB>, Alien::RiceMath (if installed), the share directory
C<auto/share/dist/Math-RiceMath-Psychro> under C<@INC>, FFI::CheckLib (if
installed), the library path and system directories, and C<target/release> of the
repository.

=cut
