package main;

use strict;
use warnings;
use Carp qw(croak);
use File::Spec;
use File::Temp qw(tempdir);
use Test2::V0;
use version ();
use lib 'perl/lib', 'lib';
use Math::RiceMath::Psychro::FFI;

my $URL = 'https://github.com/ricemath/ricemath-psychro/releases';

sub touch {
    my ($file) = @_;
    open my $fh, '>', $file or croak "$file: $!";
    close $fh or croak "close: $!";
    return $file;
}

ok( version::is_strict($Math::RiceMath::Psychro::FFI::VERSION), 'VERSION is strict' );
is( $Math::RiceMath::Psychro::FFI::VERSION, 'v0.1.2', 'VERSION is v0.1.2' );

is( [ Math::RiceMath::Psychro::FFI::library_names('MSWin32') ],
    [qw(ricemath_psychro_capi.dll libricemath_psychro_capi.dll)],
    'Windows names'
);
is( [ Math::RiceMath::Psychro::FFI::library_names('darwin') ],
    ['libricemath_psychro_capi.dylib'],
    'macOS name'
);
is( [ Math::RiceMath::Psychro::FFI::library_names('linux') ],
    ['libricemath_psychro_capi.so'],
    'Linux name'
);

subtest 'a missing RICEMATH_PSYCHRO_LIB throws at once' => sub {
    local $ENV{RICEMATH_PSYCHRO_LIB} = File::Spec->catfile( tempdir( CLEANUP => 1 ), 'none' );
    my $e = dies { Math::RiceMath::Psychro::FFI::library_path() };
    isa_ok( $e, 'Math::RiceMath::Psychro::Error::LibraryNotFound' );
    like( "$e", qr/RICEMATH_PSYCHRO_LIB=/x,    'names the variable' );
    like( "$e", qr/ricemath_psychro_capi[.]/x, 'names the file' );
    like( "$e", qr/\Q$URL\E/x,                 'names the releases page' );
};

subtest 'RICEMATH_PSYCHRO_LIB wins' => sub {
    my $file = touch( File::Spec->catfile( tempdir( CLEANUP => 1 ), 'any.name' ) );
    local $ENV{RICEMATH_PSYCHRO_LIB} = $file;
    is( Math::RiceMath::Psychro::FFI::library_path(), $file, 'the named file' );
};

subtest 'the share directory is searched' => sub {
    my $dir  = tempdir( CLEANUP => 1 );
    my $path = $dir;
    for my $part (qw(auto share dist Math-RiceMath-Psychro)) {
        $path = File::Spec->catdir( $path, $part );
        mkdir $path or croak "mkdir: $!";
    }
    my $file = touch( File::Spec->catfile( $path, 'libricemath_psychro_capi.dll' ) );
    local $ENV{RICEMATH_PSYCHRO_LIB} = q{};
    local @INC = ( @INC, $dir );
    is( Math::RiceMath::Psychro::FFI::library_path( $dir, 'MSWin32' ),
        $file, 'the Windows file of the share directory' );
};

my $found = $ENV{RICEMATH_PSYCHRO_LIB}
    || eval { Math::RiceMath::Psychro::FFI::library_path(); 1 };

SKIP: {
    skip 'no native library is installed: live FFI calls are not run', 1 if !$found;
    subtest 'live calls' => sub {
        require Math::RiceMath::Psychro;
        my $pws = Math::RiceMath::Psychro::sat_vap_pres_ip(70);
        ok( $pws > 0.36 && $pws < 0.37, 'sat_vap_pres_ip' );
        my $ratio = Math::RiceMath::Psychro::hum_ratio_from_rel_hum_si( 25, 0.5, 101_325 );
        ok( $ratio > 0.0098 && $ratio < 0.0101, 'hum_ratio_from_rel_hum_si' );
        my $state = Math::RiceMath::Psychro::calc_from_rel_hum_ip( 75, 0.5, 14.696 );
        ok( $state->{t_dew_point} < 75, 'calc_from_rel_hum_ip' );
    };
}

done_testing;

1;
