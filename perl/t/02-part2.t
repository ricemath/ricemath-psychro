package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use lib 'perl/lib', 'lib';
use Math::RiceMath::Psychro qw();

my %IN = (
    t_dry_bulb         => [ 70.0,   50.0 ],
    rel_hum            => [ 0.5,    0.3 ],
    pressure           => [ 14.696, 12.0 ],
    t_dew_point        => [ 50.0,   40.0 ],
    t_wet_bulb         => [ 60.0,   45.0 ],
    hum_ratio          => [ 0.01,   0.005 ],
    enthalpy           => [ 30.0,   20.0 ],
    specific_hum       => [ 0.01,   0.005 ],
    vap_pres           => [ 0.3,    0.2 ],
    altitude           => [ 1000.0, 3000.0 ],
    station_pressure   => [ 14.0,   12.0 ],
    sea_level_pressure => [ 14.696, 14.5 ],
    volume             => [ 13.5,   13.0 ],
    t_rankine          => [ 530.0,  500.0 ],
    t_fahrenheit       => [ 70.0,   40.0 ]
);

# Expected bits: one run of the Rust function ricemath_psychro::ip::<name> on the same inputs
# (the bits of each f64, big-endian hex, in the order of the C outputs).
my %BITS = map { my ( $n, $a, $b ) = split /[:|]/x; ( $n => [ [ split ' ', $a ], [ split ' ', $b ] ] ) }
    split /\n/, <<'END_BITS';
calc_from_rel_hum: 3f7fe159509280be 404d394c133d8e10 404943a013b5cd0c 3fc73fee7237c08b 40394cc9ab0ea928 402b0a485cfefba1 3fdf997b6663d4fe | 3f66c99c944d4ea6 40428d0e56befc52 40352e5fb768af99 3fab5b6587cf474f 402e06b78204d819 402f9c983f31b7a6 3fd2ffe7b92868b3
calc_from_t_dew_point: 3f7f40a8e4b87771 404d18d419200710 3fdf60a980c22280 3fc6cc29f12cbb6e 403921f1d49f29a6 402b08991eb2e440 3fdefa35374b4724 | 3f7a1b061dcf6bd8 404647190f6d74d4 3fe5deb2649ff76b 3fbf2946012f9147 4032e758b7aef405 402fcb1f19f9d5ed 3fe5c41f2ce01bfd
calc_from_t_wet_bulb: 3f81e623d0d11cf2 404ad09ba6734f30 3fe1f05fa50bbd30 3fca11374d78a0de 403a5830b7eb8206 402b14cbf0d6821a 3fe1bdca6af9042c | 3f7b0e3653423812 404474929045dc9c 3fe6a84961aa92ae 3fc02440f954fe23 403327a891049ca1 402fce20326051d2 3fe68ee2b13f233d
degree_of_saturation: 3fe44cb664a257f7 | 3fe1135e8def0030
dry_air_density: 3fb32bf7ef92d131 | 3fb044db9641aec4
dry_air_enthalpy: 4030cccccccccccd | 4028000000000000
dry_air_volume: 402ab4b9a7c5686a | 402f788fb38a94d3
hum_ratio_from_enthalpy_and_t_dry_bulb: 3f88c1153f545ee4 | 3f7e40489a47d8ac
hum_ratio_from_rel_hum: 3f7fe159509280be | 3f66c99c944d4ea6
hum_ratio_from_specific_hum: 3f84afd6a052bf5b | 3f749539e3b2d067
hum_ratio_from_t_dew_point: 3f7f40a8e4b87771 | 3f7a1b061dcf6bd8
hum_ratio_from_t_wet_bulb: 3f81e623d0d11cf2 | 3f7b0e3653423812
hum_ratio_from_vap_pres: 3f8a8b2f7b0fc02b | 3f8596c037b77a29
moist_air_density: 3fb30e9b6b89a283 | 3fb0384cedb96bbc
moist_air_enthalpy: 403bb886594af4f1 | 40316a7ef9db22d1
moist_air_volume: 402b22a669a5e728 | 402fb95492e2afcf
rel_hum_from_hum_ratio: 3fe47c1c4260ec72 | 3fe131d6ee6470ef
rel_hum_from_t_dew_point: 3fdf60a980c22280 | 3fe5deb2649ff76b
rel_hum_from_t_wet_bulb: 3fe1f05fa50bbd30 | 3fe6a84961aa92ae
rel_hum_from_vap_pres: 3fea6d159a7a1425 | 3ff1f784d39d9066
sat_air_enthalpy: 404101f6cbf15ce7 | 4036264f820e95d1
sat_hum_ratio: 3f9024638925c172 | 3f83309c6027ad38
sat_vap_pres: 3fd73fee7237c08b | 3fc6cc29f12cbb6e
sea_level_pressure: 402d014f7c6fb182 | 402ac4bcf1b15cbb
specific_hum_from_hum_ratio: 3f8446f86562d9fb | 3f7460cbc7f5cf9b
standard_atm_pressure: 402c5865bc659276 | 402a57a7392f04c7
standard_atm_temperature: 404bb786c226809d | 40482694467381d8
station_pressure: 402c5f9c02089ad3 | 402a002e00f8fe09
t_dew_point_from_hum_ratio: 404ca41117956d30 | 4040f3dd374d84bc
t_dew_point_from_rel_hum: 404943a013b5cd0c | 40352e5fb768af99
t_dew_point_from_t_wet_bulb: 404ad09ba6734f30 | 404474929045dc9c
t_dew_point_from_vap_pres: 40501d4417f10c70 | 4049000000000000
t_dry_bulb_from_enthalpy_and_hum_ratio: 4053d4bf318ecf08 | 404e55809fa1faa2
t_dry_bulb_from_moist_air_volume_and_hum_ratio: 4050d6e95f478f5c | c044fad6bcffecc0
t_fahrenheit_from_t_rankine: 4051951eb851eb84 | 40442a3d70a3d708
t_rankine_from_t_fahrenheit: 40808d5c28f5c290 | 407f3ab851eb851f
t_wet_bulb_from_hum_ratio: 404efbe468b18f50 | 4044eaf99d672f2c
t_wet_bulb_from_rel_hum: 404d394c133d8e10 | 40428d0e56befc52
t_wet_bulb_from_t_dew_point: 404d18d419200710 | 404647190f6d74d4
vap_pres_from_hum_ratio: 3fcdc4429710b766 | 3fb87ff00f0f26ac
vap_pres_from_rel_hum: 3fc73fee7237c08b | 3fab5b6587cf4751
vap_pres_from_t_dew_point: 3fc6cc29f12cbb6e | 3fbf2946012f9147
vapor_pressure_deficit: 3fc0bb9a4d5ec9b0 | 3fb51863d34a5030
END_BITS

sub bits { my ($value) = @_; return unpack 'H16', pack 'd>', $value }

for my $row (@Math::RiceMath::Psychro::TABLE) {
    my ( $name, $in, $out ) = @{$row};
    subtest "$name" => sub {
        my $f = Math::RiceMath::Psychro->can("${name}_ip");
        for my $s ( 0, 1 ) {
            my $got = $f->( map { $IN{$_}[$s] } @{$in} );
            my @got = @{$out} == 1 ? ($got) : @{$got}{ @{$out} };
            is( [ map { bits($_) } @got ], $BITS{$name}[$s], "inputs $s" );
        }
    };
}

subtest 'error out_of_range' => sub {
    my $e = dies { Math::RiceMath::Psychro::sat_vap_pres_ip(500.0) };
    isa_ok( $e, 'Math::RiceMath::Psychro::Error::OutOfRange' );
    is( { map { $_ => $e->$_ } qw(status kind kind_name field position) },
        {   status    => 257,
            kind      => 1,
            kind_name => 'out_of_range',
            field     => 't_dry_bulb',
            position  => 0
        },
        'fields',
    );
    like( "$e", qr/out_of_range/, 'stringifies to the message' );
};

subtest 'error non_finite' => sub {
    my $e = dies { Math::RiceMath::Psychro::dry_air_volume_ip( 70.0, 9**9**9 / 9**9**9 ) };
    isa_ok( $e, 'Math::RiceMath::Psychro::Error::NonFinite' );
    is( [ $e->kind, $e->kind_name, $e->field, $e->position ],
        [ 4, 'non_finite', 'pressure', 1 ], 'fields' );
};

subtest 'library not found' => sub {
    local $ENV{RICEMATH_PSYCHRO_LIB} = '/nonexistent/lib.so';
    my $e = dies { Math::RiceMath::Psychro::FFI::library_path('/nonexistent/root') };
    isa_ok( $e, 'Math::RiceMath::Psychro::Error::LibraryNotFound' );
    like(
        "$e",
        qr{RICEMATH_PSYCHRO_LIB=/nonexistent/lib[.]so.*target/release}x,
        'names both places'
    );
};

subtest 'POD of every export' => sub {
    my $path
        = -f 'perl/lib/Math/RiceMath/Psychro.pm'
        ? 'perl/lib/Math/RiceMath/Psychro.pm'
        : 'lib/Math/RiceMath/Psychro.pm';
    open my $fh, '<', $path or croak "pm: $!";
    my $text = do { local $/ = undef; <$fh> };
    close $fh or croak "close: $!";
    for my $n (@Math::RiceMath::Psychro::EXPORT_OK) {
        like( $text, qr/B<\Q$n\E>/x, "POD for $n" );
    }
    is( scalar @Math::RiceMath::Psychro::EXPORT_OK, 43, '43 exports' );
};

done_testing;

1;
