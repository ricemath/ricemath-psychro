package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use lib 'perl/lib', 'lib';

BEGIN {
    require Math::RiceMath::Psychro::FFI;
    skip_all('no native library is installed')
        if !$ENV{RICEMATH_PSYCHRO_LIB}
        && !eval { Math::RiceMath::Psychro::FFI::library_path(); 1 };
}
use Math::RiceMath::Psychro qw();

sub parse_in {
    my ( $n, @v ) = split ' ', shift;
    return ( $n => \@v );
}

sub parse_bits {
    my ( $n, $x, $y ) = shift =~ m/^si32[ ](\w+):[ ](.*?)[ ][|][ ](.*)$/x;
    return ( $n => [ $x, $y ] );
}

# Inputs of the si32 module, in SI units.
my %IN = map { parse_in($_) } split /;/x, <<'END_IN';
t_dry_bulb 20 10; rel_hum 0.5 0.3; pressure 101325 90000; t_dew_point 10 5; t_wet_bulb 15 8;
hum_ratio 0.008 0.004; enthalpy 40000 20000; specific_hum 0.008 0.004; vap_pres 1200 800;
altitude 100 1000; station_pressure 100000 90000; sea_level_pressure 101325 101000;
volume 0.84 0.8; t_kelvin 293.15 283.15; t_celsius 20 10
END_IN

# Expected bits: one run of the Rust function ricemath_psychro::si32::<name> on the same inputs
# (the bits of each f32, big-endian hex, in the order of the C outputs).
my %BITS = map { parse_bits($_) } split /\n/x, <<'END_BITS';
si32 calc_from_rel_hum: 3bedf3de 415c8970 41145bb8 44922cdc 471697be 3f57147d 3efd02d0 | 3b27874c 40490703 c0c055d5 43b83305 4680e99e 3f682296 3e98207f
si32 calc_from_t_dew_point: 3bfa0588 41621636 3f0669db 44997fd9 471a3e9a 3f5734b8 3f04ec00 | 3bc780b5 40eb3107 3f35e31d 445a1f25 46c6705e 3f6972b1 3f352963
si32 calc_from_t_wet_bulb: 3c0c801d 413bba30 3f16d779 44ac42a3 47239e40 3f578773 3f15644a | 3bdafb41 40ca8999 3f477508 446f311d 46d223e2 3f69ab42 3f46d980
si32 degree_of_saturation: 3f0b5ddd | 3eee0b47
si32 dry_air_density: 3f9a21a6 | 3f8dbd47
si32 dry_air_enthalpy: 469d3000 | 461d3000
si32 dry_air_volume: 3f549907 | 3f672f56
si32 hum_ratio_from_enthalpy_and_t_dry_bulb: 3c005324 | 3b8145a7
si32 hum_ratio_from_rel_hum: 3bedf3de | 3b27874c
si32 hum_ratio_from_specific_hum: 3c042109 | 3b839931
si32 hum_ratio_from_t_dew_point: 3bfa0588 | 3bc780b5
si32 hum_ratio_from_t_wet_bulb: 3c0c801d | 3bdafb41
si32 hum_ratio_from_vap_pres: 3bf440df | 3bb6c781
si32 moist_air_density: 3f996435 | 3f8d659d
si32 moist_air_enthalpy: 471de99a | 469d54cd
si32 moist_air_volume: 3f575517 | 3f68abf8
si32 rel_hum_from_hum_ratio: 3f0cd90c | 3eefcb73
si32 rel_hum_from_t_dew_point: 3f0669db | 3f35e31d
si32 rel_hum_from_t_wet_bulb: 3f16d779 | 3f477508
si32 rel_hum_from_vap_pres: 3f035965 | 3f26c6a0
si32 sat_air_enthalpy: 47604afb | 46f7f282
si32 sat_hum_ratio: 3c70c384 | 3c0cf57c
si32 sat_vap_pres: 45122cdc | 44997fd9
si32 sea_level_pressure: 47c59977 | 47c60d44
si32 specific_hum_from_hum_ratio: 3c020821 | 3b828cc0
si32 standard_atm_pressure: 47c390b7 | 47af8942
si32 standard_atm_temperature: 4165999a | 41080000
si32 station_pressure: 47c39c25 | 47af155e
si32 t_dew_point_from_hum_ratio: 412b329c | bf3c59ca
si32 t_dew_point_from_rel_hum: 41145bb8 | c0c055d5
si32 t_dew_point_from_t_wet_bulb: 413bba30 | 40ca8999
si32 t_dew_point_from_vap_pres: 411a8010 | 4070ce06
si32 t_dry_bulb_from_enthalpy_and_hum_ratio: 419caa32 | 411dd0a1
si32 t_dry_bulb_from_moist_air_volume_and_hum_ratio: 419cd0c8 | c1bf592b
si32 t_wet_bulb_from_hum_ratio: 41679657 | 409df8c0
si32 t_wet_bulb_from_rel_hum: 415c8970 | 40490703
si32 t_wet_bulb_from_t_dew_point: 41621636 | 40eb3107
si32 vap_pres_from_hum_ratio: 44a0d8ee | 440fc859
si32 vap_pres_from_rel_hum: 44922cdc | 43b83305
si32 vap_pres_from_t_dew_point: 44997fd9 | 445a1f25
si32 vapor_pressure_deficit: 448380ca | 4423375a
si32 t_celsius_from_t_kelvin: 419ffffd | 411ffffa
si32 t_kelvin_from_t_celsius: 43929333 | 438d9333
END_BITS

for my $row (@Math::RiceMath::Psychro::TABLE_SI) {
    my ( $name, $in, $out ) = @{$row};
    subtest "${name}_si32" => sub {
        my $f = Math::RiceMath::Psychro->can("${name}_si32");
        ok( $f, 'function exists' ) or return;
        for my $s ( 0, 1 ) {
            my $got = $f->( map { $IN{$_}[$s] } @{$in} );
            my @got = @{$out} == 1 ? ($got) : @{$got}{ @{$out} };
            is( join( ' ', map { unpack 'H8', pack 'f>', $_ } @got ),
                $BITS{$name}[$s], "inputs $s" );
        }
    };
}

subtest 'error out_of_range si32' => sub {
    my $e = dies { Math::RiceMath::Psychro::sat_vap_pres_si32(500.0) };
    isa_ok( $e, 'Math::RiceMath::Psychro::Error::OutOfRange' );
    is( [ map { $e->$_ } qw(status kind kind_name field position) ],
        [ 257, 1, 'out_of_range', 't_dry_bulb', 0 ], 'fields' );
};

subtest 'error non_finite si32' => sub {
    my $e = dies { Math::RiceMath::Psychro::dry_air_volume_si32( 20.0, 9**9**9 / 9**9**9 ) };
    isa_ok( $e, 'Math::RiceMath::Psychro::Error::NonFinite' );
    is( [ $e->kind, $e->kind_name, $e->field, $e->position ],
        [ 4, 'non_finite', 'pressure', 1 ], 'fields' );
};

subtest 'POD of every export' => sub {
    my $path = $INC{'Math/RiceMath/Psychro.pm'};
    open my $fh, '<', $path or croak "pm: $!";
    my $text = do { local $/ = undef; <$fh> };
    close $fh or croak "close: $!";
    for my $n (@Math::RiceMath::Psychro::EXPORT_OK) {
        like( $text, qr/B<\Q$n\E>/x, "POD for $n" );
    }
    is( scalar( grep {m/_si32$/x} @Math::RiceMath::Psychro::EXPORT_OK ), 43, '43 si32 exports' );
};

done_testing;

1;
