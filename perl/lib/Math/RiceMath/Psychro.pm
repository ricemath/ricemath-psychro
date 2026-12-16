package Math::RiceMath::Psychro;

use strict;
use warnings;
use Exporter 'import';
use Math::RiceMath::Psychro::Error;
use Math::RiceMath::Psychro::FFI;

our $VERSION = 'v0.1.1';

# One line per function: name: inputs > outputs of the C export rm_psychro_<name>_ip.
our @TABLE = map { [ $_->[0], [ split ' ', $_->[1] ], [ split ' ', $_->[2] ] ] }
    map { [m/^(\w+):([^>]*)>(.*)$/x] } split /\n/x, <<'END_TABLE';
calc_from_rel_hum: t_dry_bulb rel_hum pressure > hum_ratio t_wet_bulb t_dew_point vap_pres moist_air_enthalpy moist_air_volume degree_of_saturation
calc_from_t_dew_point: t_dry_bulb t_dew_point pressure > hum_ratio t_wet_bulb rel_hum vap_pres moist_air_enthalpy moist_air_volume degree_of_saturation
calc_from_t_wet_bulb: t_dry_bulb t_wet_bulb pressure > hum_ratio t_dew_point rel_hum vap_pres moist_air_enthalpy moist_air_volume degree_of_saturation
degree_of_saturation: t_dry_bulb hum_ratio pressure > degree_of_saturation
dry_air_density: t_dry_bulb pressure > dry_air_density
dry_air_enthalpy: t_dry_bulb > dry_air_enthalpy
dry_air_volume: t_dry_bulb pressure > dry_air_volume
hum_ratio_from_enthalpy_and_t_dry_bulb: enthalpy t_dry_bulb > hum_ratio
hum_ratio_from_rel_hum: t_dry_bulb rel_hum pressure > hum_ratio
hum_ratio_from_specific_hum: specific_hum > hum_ratio
hum_ratio_from_t_dew_point: t_dew_point pressure > hum_ratio
hum_ratio_from_t_wet_bulb: t_dry_bulb t_wet_bulb pressure > hum_ratio
hum_ratio_from_vap_pres: vap_pres pressure > hum_ratio
moist_air_density: t_dry_bulb hum_ratio pressure > moist_air_density
moist_air_enthalpy: t_dry_bulb hum_ratio > moist_air_enthalpy
moist_air_volume: t_dry_bulb hum_ratio pressure > moist_air_volume
rel_hum_from_hum_ratio: t_dry_bulb hum_ratio pressure > rel_hum
rel_hum_from_t_dew_point: t_dry_bulb t_dew_point > rel_hum
rel_hum_from_t_wet_bulb: t_dry_bulb t_wet_bulb pressure > rel_hum
rel_hum_from_vap_pres: t_dry_bulb vap_pres > rel_hum
sat_air_enthalpy: t_dry_bulb pressure > sat_air_enthalpy
sat_hum_ratio: t_dry_bulb pressure > sat_hum_ratio
sat_vap_pres: t_dry_bulb > sat_vap_pres
sea_level_pressure: station_pressure altitude t_dry_bulb > sea_level_pressure
specific_hum_from_hum_ratio: hum_ratio > specific_hum
standard_atm_pressure: altitude > standard_atm_pressure
standard_atm_temperature: altitude > standard_atm_temperature
station_pressure: sea_level_pressure altitude t_dry_bulb > station_pressure
t_dew_point_from_hum_ratio: t_dry_bulb hum_ratio pressure > t_dew_point
t_dew_point_from_rel_hum: t_dry_bulb rel_hum > t_dew_point
t_dew_point_from_t_wet_bulb: t_dry_bulb t_wet_bulb pressure > t_dew_point
t_dew_point_from_vap_pres: t_dry_bulb vap_pres > t_dew_point
t_dry_bulb_from_enthalpy_and_hum_ratio: enthalpy hum_ratio > t_dry_bulb
t_dry_bulb_from_moist_air_volume_and_hum_ratio: volume hum_ratio pressure > t_dry_bulb
t_fahrenheit_from_t_rankine: t_rankine > t_fahrenheit
t_rankine_from_t_fahrenheit: t_fahrenheit > t_rankine
t_wet_bulb_from_hum_ratio: t_dry_bulb hum_ratio pressure > t_wet_bulb
t_wet_bulb_from_rel_hum: t_dry_bulb rel_hum pressure > t_wet_bulb
t_wet_bulb_from_t_dew_point: t_dry_bulb t_dew_point pressure > t_wet_bulb
vap_pres_from_hum_ratio: hum_ratio pressure > vap_pres
vap_pres_from_rel_hum: t_dry_bulb rel_hum > vap_pres
vap_pres_from_t_dew_point: t_dew_point > vap_pres
vapor_pressure_deficit: t_dry_bulb hum_ratio pressure > vapor_pressure_deficit
END_TABLE

# The SI module has the Kelvin pair where the IP modules have the Rankine pair.
our @TABLE_SI = (
    ( grep { $_->[0] !~ m/rankine/x } @TABLE ),
    [ 't_celsius_from_t_kelvin', ['t_kelvin'],  ['t_celsius'] ],
    [ 't_kelvin_from_t_celsius', ['t_celsius'], ['t_kelvin'] ],
);

# Perl suffix, C suffix, C type, rows.
my @MODULES = (
    [ 'ip',   'ip',     'double', \@TABLE ],
    [ 'si',   'si',     'double', \@TABLE_SI ],
    [ 'ip32', 'ip_f32', 'float',  \@TABLE ],
    [ 'si32', 'si_f32', 'float',  \@TABLE_SI ],
);

sub _names {
    my ($module) = @_;
    my ( $suffix, undef, undef, $rows ) = @{$module};
    return map {"$_->[0]_$suffix"} @{$rows};
}

our @EXPORT_OK = map { _names($_) } @MODULES;

sub _make {
    my ( $name, $in, $out, $c_suffix, $type ) = @_;
    my $call = Math::RiceMath::Psychro::FFI::attach(
        "rm_psychro_${name}_$c_suffix",
        scalar @{$in},
        scalar @{$out}, $type
    );
    return sub {
        my ( $status, @val ) = $call->(@_);
        if ($status) {
            my $kn = Math::RiceMath::Psychro::FFI::kind_name($status);
            Math::RiceMath::Psychro::Error->from_status( $status, $kn, $in );
        }
        return $val[0] if @{$out} == 1;
        my %res;
        @res{ @{$out} } = @val;
        return \%res;
    };
}

my $stash = \%Math::RiceMath::Psychro::;
for my $module (@MODULES) {
    my ( $suffix, $c_suffix, $type, $rows ) = @{$module};
    for my $row ( @{$rows} ) {
        $stash->{"$row->[0]_$suffix"} = _make( @{$row}, $c_suffix, $type );
    }
}

1;

__END__

=head1 NAME

Math::RiceMath::Psychro - psychrometric functions over the ricemath C library

=head1 DESCRIPTION

FFI::Platypus binding of the ricemath-psychro C library. A function gives a number, or a hash
reference when the C function has more than one output.

=head1 FUNCTIONS

The arguments of each function are the arguments of the Rust function of the same name,
in the same order, in IP units. These functions exist:

B<calc_from_rel_hum_ip>, B<calc_from_t_dew_point_ip>, B<calc_from_t_wet_bulb_ip>, ,
B<degree_of_saturation_ip>, B<dry_air_density_ip>, B<dry_air_enthalpy_ip>, ,
B<dry_air_volume_ip>, B<hum_ratio_from_enthalpy_and_t_dry_bulb_ip>, ,
B<hum_ratio_from_rel_hum_ip>, B<hum_ratio_from_specific_hum_ip>, ,
B<hum_ratio_from_t_dew_point_ip>, B<hum_ratio_from_t_wet_bulb_ip>, ,
B<hum_ratio_from_vap_pres_ip>, B<moist_air_density_ip>, B<moist_air_enthalpy_ip>, ,
B<moist_air_volume_ip>, B<rel_hum_from_hum_ratio_ip>, B<rel_hum_from_t_dew_point_ip>, ,
B<rel_hum_from_t_wet_bulb_ip>, B<rel_hum_from_vap_pres_ip>, B<sat_air_enthalpy_ip>, ,
B<sat_hum_ratio_ip>, B<sat_vap_pres_ip>, B<sea_level_pressure_ip>, ,
B<specific_hum_from_hum_ratio_ip>, B<standard_atm_pressure_ip>, B<standard_atm_temperature_ip>, ,
B<station_pressure_ip>, B<t_dew_point_from_hum_ratio_ip>, B<t_dew_point_from_rel_hum_ip>, ,
B<t_dew_point_from_t_wet_bulb_ip>, B<t_dew_point_from_vap_pres_ip>, ,
B<t_dry_bulb_from_enthalpy_and_hum_ratio_ip>, ,
B<t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip>, B<t_fahrenheit_from_t_rankine_ip>, ,
B<t_rankine_from_t_fahrenheit_ip>, B<t_wet_bulb_from_hum_ratio_ip>, ,
B<t_wet_bulb_from_rel_hum_ip>, B<t_wet_bulb_from_t_dew_point_ip>, ,
B<vap_pres_from_hum_ratio_ip>, B<vap_pres_from_rel_hum_ip>, B<vap_pres_from_t_dew_point_ip>, ,
B<vapor_pressure_deficit_ip>.

The functions of C<_si> take SI units and those of C<_ip32> take IP units in single precision (the C<_f32> exports); a result of C<_ip32> is the 32-bit value widened to a Perl number. The C<_ip32> functions have the names of the C<_ip> functions. These C<_si> functions exist:

B<calc_from_rel_hum_si>, B<calc_from_t_dew_point_si>, B<calc_from_t_wet_bulb_si>,
B<degree_of_saturation_si>, B<dry_air_density_si>, B<dry_air_enthalpy_si>, B<dry_air_volume_si>,
B<hum_ratio_from_enthalpy_and_t_dry_bulb_si>, B<hum_ratio_from_rel_hum_si>,
B<hum_ratio_from_specific_hum_si>, B<hum_ratio_from_t_dew_point_si>,
B<hum_ratio_from_t_wet_bulb_si>, B<hum_ratio_from_vap_pres_si>, B<moist_air_density_si>,
B<moist_air_enthalpy_si>, B<moist_air_volume_si>, B<rel_hum_from_hum_ratio_si>,
B<rel_hum_from_t_dew_point_si>, B<rel_hum_from_t_wet_bulb_si>, B<rel_hum_from_vap_pres_si>,
B<sat_air_enthalpy_si>, B<sat_hum_ratio_si>, B<sat_vap_pres_si>, B<sea_level_pressure_si>,
B<specific_hum_from_hum_ratio_si>, B<standard_atm_pressure_si>, B<standard_atm_temperature_si>,
B<station_pressure_si>, B<t_celsius_from_t_kelvin_si>, B<t_dew_point_from_hum_ratio_si>,
B<t_dew_point_from_rel_hum_si>, B<t_dew_point_from_t_wet_bulb_si>,
B<t_dew_point_from_vap_pres_si>, B<t_dry_bulb_from_enthalpy_and_hum_ratio_si>,
B<t_dry_bulb_from_moist_air_volume_and_hum_ratio_si>, B<t_kelvin_from_t_celsius_si>,
B<t_wet_bulb_from_hum_ratio_si>, B<t_wet_bulb_from_rel_hum_si>,
B<t_wet_bulb_from_t_dew_point_si>, B<vap_pres_from_hum_ratio_si>, B<vap_pres_from_rel_hum_si>,
B<vap_pres_from_t_dew_point_si>, B<vapor_pressure_deficit_si>.

These C<_ip32> functions exist:

B<calc_from_rel_hum_ip32>, B<calc_from_t_dew_point_ip32>, B<calc_from_t_wet_bulb_ip32>,
B<degree_of_saturation_ip32>, B<dry_air_density_ip32>, B<dry_air_enthalpy_ip32>,
B<dry_air_volume_ip32>, B<hum_ratio_from_enthalpy_and_t_dry_bulb_ip32>,
B<hum_ratio_from_rel_hum_ip32>, B<hum_ratio_from_specific_hum_ip32>,
B<hum_ratio_from_t_dew_point_ip32>, B<hum_ratio_from_t_wet_bulb_ip32>,
B<hum_ratio_from_vap_pres_ip32>, B<moist_air_density_ip32>, B<moist_air_enthalpy_ip32>,
B<moist_air_volume_ip32>, B<rel_hum_from_hum_ratio_ip32>, B<rel_hum_from_t_dew_point_ip32>,
B<rel_hum_from_t_wet_bulb_ip32>, B<rel_hum_from_vap_pres_ip32>, B<sat_air_enthalpy_ip32>,
B<sat_hum_ratio_ip32>, B<sat_vap_pres_ip32>, B<sea_level_pressure_ip32>,
B<specific_hum_from_hum_ratio_ip32>, B<standard_atm_pressure_ip32>,
B<standard_atm_temperature_ip32>, B<station_pressure_ip32>, B<t_dew_point_from_hum_ratio_ip32>,
B<t_dew_point_from_rel_hum_ip32>, B<t_dew_point_from_t_wet_bulb_ip32>,
B<t_dew_point_from_vap_pres_ip32>, B<t_dry_bulb_from_enthalpy_and_hum_ratio_ip32>,
B<t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip32>, B<t_fahrenheit_from_t_rankine_ip32>,
B<t_rankine_from_t_fahrenheit_ip32>, B<t_wet_bulb_from_hum_ratio_ip32>,
B<t_wet_bulb_from_rel_hum_ip32>, B<t_wet_bulb_from_t_dew_point_ip32>,
B<vap_pres_from_hum_ratio_ip32>, B<vap_pres_from_rel_hum_ip32>,
B<vap_pres_from_t_dew_point_ip32>, B<vapor_pressure_deficit_ip32>.

The functions of C<_si32> take SI units in single precision (the C<_f32> exports) and have the
names of the C<_si> functions; a result is the 32-bit value widened to a Perl number. These
C<_si32> functions exist:

B<calc_from_rel_hum_si32>, B<calc_from_t_dew_point_si32>, B<calc_from_t_wet_bulb_si32>,
B<degree_of_saturation_si32>, B<dry_air_density_si32>, B<dry_air_enthalpy_si32>,
B<dry_air_volume_si32>, B<hum_ratio_from_enthalpy_and_t_dry_bulb_si32>,
B<hum_ratio_from_rel_hum_si32>, B<hum_ratio_from_specific_hum_si32>,
B<hum_ratio_from_t_dew_point_si32>, B<hum_ratio_from_t_wet_bulb_si32>,
B<hum_ratio_from_vap_pres_si32>, B<moist_air_density_si32>, B<moist_air_enthalpy_si32>,
B<moist_air_volume_si32>, B<rel_hum_from_hum_ratio_si32>, B<rel_hum_from_t_dew_point_si32>,
B<rel_hum_from_t_wet_bulb_si32>, B<rel_hum_from_vap_pres_si32>, B<sat_air_enthalpy_si32>,
B<sat_hum_ratio_si32>, B<sat_vap_pres_si32>, B<sea_level_pressure_si32>,
B<specific_hum_from_hum_ratio_si32>, B<standard_atm_pressure_si32>,
B<standard_atm_temperature_si32>, B<station_pressure_si32>, B<t_celsius_from_t_kelvin_si32>,
B<t_dew_point_from_hum_ratio_si32>, B<t_dew_point_from_rel_hum_si32>,
B<t_dew_point_from_t_wet_bulb_si32>, B<t_dew_point_from_vap_pres_si32>,
B<t_dry_bulb_from_enthalpy_and_hum_ratio_si32>,
B<t_dry_bulb_from_moist_air_volume_and_hum_ratio_si32>, B<t_kelvin_from_t_celsius_si32>,
B<t_wet_bulb_from_hum_ratio_si32>, B<t_wet_bulb_from_rel_hum_si32>,
B<t_wet_bulb_from_t_dew_point_si32>, B<vap_pres_from_hum_ratio_si32>, B<vap_pres_from_rel_hum_si32>,
B<vap_pres_from_t_dew_point_si32>, B<vapor_pressure_deficit_si32>.

=head1 ERRORS

A non-zero C status throws an object of Math::RiceMath::Psychro::Error or of
one subclass (OutOfRange, InconsistentInputs, NoConvergence, NonFinite,
NullPointer). It has C<status>, C<kind>, C<kind_name>, C<field> and C<position>.
A missing C library throws Math::RiceMath::Psychro::Error::LibraryNotFound.

=cut
