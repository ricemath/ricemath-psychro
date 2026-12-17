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
    my ( $m, $n, $x, $y ) = shift =~ m/^(\w+)[ ](\w+):[ ](.*?)[ ][|][ ](.*)$/x;
    return ( "$m $n" => [ $x, $y ] );
}

# Inputs of the two modules: SI units (si), IP units (ip32).
my %IN_SI = map { parse_in($_) } split /;/x, <<'END_IN';
t_dry_bulb 20 10; rel_hum 0.5 0.3; pressure 101325 90000; t_dew_point 10 5; t_wet_bulb 15 8;
hum_ratio 0.008 0.004; enthalpy 40000 20000; specific_hum 0.008 0.004; vap_pres 1200 800;
altitude 100 1000; station_pressure 100000 90000; sea_level_pressure 101325 101000;
volume 0.84 0.8; t_kelvin 293.15 283.15; t_celsius 20 10
END_IN
my %IN_IP32 = map { parse_in($_) } split /;/x, <<'END_IN';
t_dry_bulb 70 50; rel_hum 0.5 0.3; pressure 14.696 12; t_dew_point 50 40; t_wet_bulb 60 45;
hum_ratio 0.01 0.005; enthalpy 30 20; specific_hum 0.01 0.005; vap_pres 0.3 0.2;
altitude 1000 3000; station_pressure 14 12; sea_level_pressure 14.696 14.5; volume 13.5 13;
t_rankine 530 500; t_fahrenheit 70 40
END_IN

# Expected bits: one run of the Rust function ricemath_psychro::<si|ip32>::<name> on the same
# inputs (the bits of each f64, or f32 for ip32, big-endian hex, in the order of the C outputs).
my %BITS = map { parse_bits($_) } split /\n/x, <<'END_BITS';
ip32 calc_from_rel_hum: 3bff0aca 4269ca61 424a1d01 3e39ff74 41ca664d 41585243 3efccbdb | 3b364ce5 42146873 41a972fe 3d5adb2d 417035bc 417ce4c2 3e97ff3e
ip32 calc_from_t_dew_point: 3bfa0547 4268c6a1 3efb054c 3e366150 41c90f8f 415844c9 3ef7d1aa | 3bd0d831 423238c8 3f2ef593 3df94a30 41973ac6 417e58f9 3f2e20f9
ip32 calc_from_t_wet_bulb: 3c0f311e 425684dd 3f0f82fd 3e5089ba 41d2c186 4158a65f 3f0dee53 | 3bd871b3 4223a495 3f35424b 3e012208 41993d45 417e7102 3f347716
ip32 degree_of_saturation: 3f2265b3 | 3f089af4
ip32 dry_air_density: 3d995fc0 | 3d8226dd
ip32 dry_air_enthalpy: 41866666 | 41400000
ip32 dry_air_volume: 4155a5cd | 417bc47e
ip32 hum_ratio_from_enthalpy_and_t_dry_bulb: 3c4608aa | 3bf20245
ip32 hum_ratio_from_rel_hum: 3bff0aca | 3b364ce5
ip32 hum_ratio_from_specific_hum: 3c257eb5 | 3ba4a9cf
ip32 hum_ratio_from_t_dew_point: 3bfa0547 | 3bd0d831
ip32 hum_ratio_from_t_wet_bulb: 3c0f311e | 3bd871b3
ip32 hum_ratio_from_vap_pres: 3c54597c | 3c2cb602
ip32 moist_air_density: 3d9874db | 3d81c267
ip32 moist_air_enthalpy: 41ddc433 | 418b53f8
ip32 moist_air_volume: 41591533 | 417dcaa5
ip32 rel_hum_from_hum_ratio: 3f23e0e2 | 3f098eb7
ip32 rel_hum_from_t_dew_point: 3efb054c | 3f2ef593
ip32 rel_hum_from_t_wet_bulb: 3f0f82fd | 3f35424b
ip32 rel_hum_from_vap_pres: 3f5368ad | 3f8fbc27
ip32 sat_air_enthalpy: 42080fb6 | 41b1327c
ip32 sat_hum_ratio: 3c81231c | 3c1984e3
ip32 sat_vap_pres: 3eb9ff74 | 3e366150
ip32 sea_level_pressure: 41680a7c | 415625e8
ip32 specific_hum_from_hum_ratio: 3c2237c3 | 3ba3065e
ip32 standard_atm_pressure: 4162c32e | 4152bd3a
ip32 standard_atm_temperature: 425dbc36 | 424134a2
ip32 station_pressure: 4162fce0 | 41500170
ip32 t_dew_point_from_hum_ratio: 42652089 | 42079eea
ip32 t_dew_point_from_rel_hum: 424a1d01 | 41a972fe
ip32 t_dew_point_from_t_wet_bulb: 425684dd | 4223a495
ip32 t_dew_point_from_vap_pres: 4280ea21 | 42480000
ip32 t_dry_bulb_from_enthalpy_and_hum_ratio: 429ea5fa | 4272ac05
ip32 t_dry_bulb_from_moist_air_volume_and_hum_ratio: 4286b74b | c227d6b6
ip32 t_fahrenheit_from_t_rankine: 428ca8f6 | 422151ec
ip32 t_rankine_from_t_fahrenheit: 44046ae1 | 43f9d5c3
ip32 t_wet_bulb_from_hum_ratio: 4277df23 | 422757cd
ip32 t_wet_bulb_from_rel_hum: 4269ca61 | 42146873
ip32 t_wet_bulb_from_t_dew_point: 4268c6a1 | 423238c8
ip32 vap_pres_from_hum_ratio: 3e6e2214 | 3dc3ff80
ip32 vap_pres_from_rel_hum: 3e39ff74 | 3d5adb2d
ip32 vap_pres_from_t_dew_point: 3e366150 | 3df94a30
ip32 vapor_pressure_deficit: 3e05dcd3 | 3da8c31f
si calc_from_rel_hum: 3f7dbe7bbd1756cd 402b912e0d2effa0 40228b77009bd390 4092459b7e937b03 40e2d2f7b96282c6 3feae28f90bb4785 3fdfa059f72d0287 | 3f64f0e97dcf11b8 400920e053ec26c0 c0180abab0c502a2 40770660982ea341 40d01d33bba514dc 3fed0452c6bd57bd 3fd3040fc577c36a
si calc_from_t_dew_point: 3f7f40b0f1f4a9e1 402c42c6c5ff532e 3fe0cd3b63ca2c2b 40932ffb297c32b7 40e347d3461ed243 3feae696f147d96f 3fe09d7ff5f13e18 | 3f78f016a5f09aa8 401d6620da10f925 3fe6bc63af0a78f0 408b43e4aafda3da 40d8ce0bceef6cdc 3fed2e5623a4aca4 3fe6a52c58c82400
si calc_from_t_wet_bulb: 3f819003a7848379 40277746058bf6ee 3fe2daef19aac173 409588546214fa01 40e473c7fc21dc8e 3feaf0ee55124a53 3fe2ac89358fd723 | 3f7b5f68256c2503 401951331e752b64 3fe8eea1086ebd73 408de623932f7f9b 40da447c4f48faad 3fed356842151fad 3fe8db2ff8a6d872
si degree_of_saturation: 3fe16bbb87a78c91 | 3fddc168bc1a0659
si dry_air_density: 3ff34434c1db53dc | 3ff1b7a8d5244123
si dry_air_enthalpy: 40d3a60000000000 | 40c3a60000000000
si dry_air_volume: 3fea9320e86a5321 | 3fece5eab8bc7954
si hum_ratio_from_enthalpy_and_t_dry_bulb: 3f800a647aca2539 | 3f7028b4d67d28bf
si hum_ratio_from_rel_hum: 3f7dbe7bbd1756cd | 3f64f0e97dcf11b8
si hum_ratio_from_specific_hum: 3f80842108421084 | 3f7073260a47f7c7
si hum_ratio_from_t_dew_point: 3f7f40b0f1f4a9e1 | 3f78f016a5f09aa8
si hum_ratio_from_t_wet_bulb: 3f819003a7848379 | 3f7b5f68256c2503
si hum_ratio_from_vap_pres: 3f7e881bebd919af | 3f76d8f02898d888
si moist_air_density: 3ff32c86a9d506f8 | 3ff1acb3ab02b3e4
si moist_air_enthalpy: 40e3bd3333333334 | 40d3aa999999999a
si moist_air_volume: 3feaeaa2e22c929c | 3fed157eff254fd6
si rel_hum_from_hum_ratio: 3fe19b216baac707 | 3fddf96e3ba0ee4a
si rel_hum_from_t_dew_point: 3fe0cd3b63ca2c2b | 3fe6bc63af0a78ee
si rel_hum_from_t_wet_bulb: 3fe2daef19aac173 | 3fe8eea1086ebd73
si rel_hum_from_vap_pres: 3fe06b2ca9fefefd | 3fe4d8d40ec3d03c
si sat_air_enthalpy: 40ec095f5cf55d1e | 40defe503314bb21
si sat_hum_ratio: 3f8e187071fd99e3 | 3f819eaf89d98b40
si sat_vap_pres: 40a2459b7e937b04 | 40932ffb297c32b7
si sea_level_pressure: 40f8b32ed9ee6d90 | 40f8c1a873b3c392
si specific_hum_from_hum_ratio: 3f80410410410410 | 3f705197f7d73404
si standard_atm_pressure: 40f87216ed56f1e6 | 40f5f1284f86ea0e
si standard_atm_temperature: 402cb33333333333 | 4021000000000000
si station_pressure: 40f873849e1f1b56 | 40f5e2abc3d9f310
si t_celsius_from_t_kelvin: 4034000000000000 | 4024000000000000
si t_dew_point_from_hum_ratio: 4025665370ee9b50 | bfe78b3a7a060514
si t_dew_point_from_rel_hum: 40228b77009bd390 | c0180abab0c502a2
si t_dew_point_from_t_wet_bulb: 40277746058bf6ee | 401951331e752b64
si t_dew_point_from_vap_pres: 402350020564dab0 | 400e19c0c06c893b
si t_dry_bulb_from_enthalpy_and_hum_ratio: 403395465ab76618 | 4023ba143559a4fc
si t_dry_bulb_from_moist_air_volume_and_hum_ratio: 40339a19abf825f0 | c037eb2599f1a0c0
si t_kelvin_from_t_celsius: 4072526666666666 | 4071b26666666666
si t_wet_bulb_from_hum_ratio: 402cf2cae3882b70 | 4013bf17ffd9a2a2
si t_wet_bulb_from_rel_hum: 402b912e0d2effa0 | 400920e053ec26c0
si t_wet_bulb_from_t_dew_point: 402c42c6c5ff532e | 401d6620da10f925
si vap_pres_from_hum_ratio: 40941b1db35c2338 | 4081f90b10a3b0d9
si vap_pres_from_rel_hum: 4092459b7e937b04 | 40770660982ea342
si vap_pres_from_t_dew_point: 40932ffb297c32b7 | 408b43e4aafda3d8
si vapor_pressure_deficit: 4090701949cad2d0 | 408466eb4254b495
END_BITS

sub bits {
    my ( $module, $value ) = @_;
    return $module eq 'si' ? unpack( 'H16', pack 'd>', $value ) : unpack( 'H8', pack 'f>', $value );
}

my %SPEC = (
    si   => [ \@Math::RiceMath::Psychro::TABLE_SI, \%IN_SI ],
    ip32 => [ \@Math::RiceMath::Psychro::TABLE,    \%IN_IP32 ],
);

for my $module (qw(si ip32)) {
    my ( $table, $in_of ) = @{ $SPEC{$module} };
    for my $row ( @{$table} ) {
        my ( $name, $in, $out ) = @{$row};
        subtest "${name}_$module" => sub {
            my $f = Math::RiceMath::Psychro->can("${name}_$module");
            ok( $f, 'function exists' ) or return;
            for my $s ( 0, 1 ) {
                my $got = $f->( map { $in_of->{$_}[$s] } @{$in} );
                my @got = @{$out} == 1 ? ($got) : @{$got}{ @{$out} };
                is( join( ' ', map { bits( $module, $_ ) } @got ),
                    $BITS{"$module $name"}[$s],
                    "inputs $s"
                );
            }
        };
    }
}

subtest 'error out_of_range si' => sub {
    my $e = dies { Math::RiceMath::Psychro::sat_vap_pres_si(500.0) };
    isa_ok( $e, 'Math::RiceMath::Psychro::Error::OutOfRange' );
    is( [ map { $e->$_ } qw(status kind kind_name field position) ],
        [ 257, 1, 'out_of_range', 't_dry_bulb', 0 ], 'fields' );
};

subtest 'error non_finite ip32' => sub {
    my $e = dies { Math::RiceMath::Psychro::dry_air_volume_ip32( 70.0, 9**9**9 / 9**9**9 ) };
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
    is( scalar @Math::RiceMath::Psychro::EXPORT_OK, 43 + 43 + 43 + 43, '172 exports' );
};

done_testing;

1;
