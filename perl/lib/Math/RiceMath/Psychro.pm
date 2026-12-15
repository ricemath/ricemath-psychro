package Math::RiceMath::Psychro;

use strict;
use warnings;
use Exporter 'import';
use Math::RiceMath::Psychro::Error;
use Math::RiceMath::Psychro::FFI;

our $VERSION = '0.1.1';

# One line per function: name, input names, output names of the C export rm_psychro_<name>_ip.
our @TABLE = (
    [   'calc_from_rel_hum',
        [qw(t_dry_bulb rel_hum pressure)],
        [   qw(hum_ratio t_wet_bulb t_dew_point vap_pres moist_air_enthalpy moist_air_volume degree_of_saturation)
        ]
    ],
    [   'calc_from_t_dew_point',
        [qw(t_dry_bulb t_dew_point pressure)],
        [   qw(hum_ratio t_wet_bulb rel_hum vap_pres moist_air_enthalpy moist_air_volume degree_of_saturation)
        ]
    ],
    [   'calc_from_t_wet_bulb',
        [qw(t_dry_bulb t_wet_bulb pressure)],
        [   qw(hum_ratio t_dew_point rel_hum vap_pres moist_air_enthalpy moist_air_volume degree_of_saturation)
        ]
    ],
    [ 'degree_of_saturation', [qw(t_dry_bulb hum_ratio pressure)], [qw(degree_of_saturation)] ],
    [ 'dry_air_density',      [qw(t_dry_bulb pressure)],           [qw(dry_air_density)] ],
    [ 'dry_air_enthalpy',     [qw(t_dry_bulb)],                    [qw(dry_air_enthalpy)] ],
    [ 'dry_air_volume',       [qw(t_dry_bulb pressure)],           [qw(dry_air_volume)] ],
    [ 'hum_ratio_from_enthalpy_and_t_dry_bulb', [qw(enthalpy t_dry_bulb)], [qw(hum_ratio)] ],
    [ 'hum_ratio_from_rel_hum',      [qw(t_dry_bulb rel_hum pressure)],    [qw(hum_ratio)] ],
    [ 'hum_ratio_from_specific_hum', [qw(specific_hum)],                   [qw(hum_ratio)] ],
    [ 'hum_ratio_from_t_dew_point',  [qw(t_dew_point pressure)],           [qw(hum_ratio)] ],
    [ 'hum_ratio_from_t_wet_bulb',   [qw(t_dry_bulb t_wet_bulb pressure)], [qw(hum_ratio)] ],
    [ 'hum_ratio_from_vap_pres',     [qw(vap_pres pressure)],              [qw(hum_ratio)] ],
    [ 'moist_air_density',        [qw(t_dry_bulb hum_ratio pressure)],  [qw(moist_air_density)] ],
    [ 'moist_air_enthalpy',       [qw(t_dry_bulb hum_ratio)],           [qw(moist_air_enthalpy)] ],
    [ 'moist_air_volume',         [qw(t_dry_bulb hum_ratio pressure)],  [qw(moist_air_volume)] ],
    [ 'rel_hum_from_hum_ratio',   [qw(t_dry_bulb hum_ratio pressure)],  [qw(rel_hum)] ],
    [ 'rel_hum_from_t_dew_point', [qw(t_dry_bulb t_dew_point)],         [qw(rel_hum)] ],
    [ 'rel_hum_from_t_wet_bulb',  [qw(t_dry_bulb t_wet_bulb pressure)], [qw(rel_hum)] ],
    [ 'rel_hum_from_vap_pres',    [qw(t_dry_bulb vap_pres)],            [qw(rel_hum)] ],
    [ 'sat_air_enthalpy',         [qw(t_dry_bulb pressure)],            [qw(sat_air_enthalpy)] ],
    [ 'sat_hum_ratio',            [qw(t_dry_bulb pressure)],            [qw(sat_hum_ratio)] ],
    [ 'sat_vap_pres',             [qw(t_dry_bulb)],                     [qw(sat_vap_pres)] ],
    [ 'sea_level_pressure', [qw(station_pressure altitude t_dry_bulb)], [qw(sea_level_pressure)] ],
    [ 'specific_hum_from_hum_ratio', [qw(hum_ratio)], [qw(specific_hum)] ],
    [ 'standard_atm_pressure',       [qw(altitude)],  [qw(standard_atm_pressure)] ],
    [ 'standard_atm_temperature',    [qw(altitude)],  [qw(standard_atm_temperature)] ],
    [ 'station_pressure', [qw(sea_level_pressure altitude t_dry_bulb)],    [qw(station_pressure)] ],
    [ 't_dew_point_from_hum_ratio',  [qw(t_dry_bulb hum_ratio pressure)],  [qw(t_dew_point)] ],
    [ 't_dew_point_from_rel_hum',    [qw(t_dry_bulb rel_hum)],             [qw(t_dew_point)] ],
    [ 't_dew_point_from_t_wet_bulb', [qw(t_dry_bulb t_wet_bulb pressure)], [qw(t_dew_point)] ],
    [ 't_dew_point_from_vap_pres',   [qw(t_dry_bulb vap_pres)],            [qw(t_dew_point)] ],
    [ 't_dry_bulb_from_enthalpy_and_hum_ratio', [qw(enthalpy hum_ratio)],  [qw(t_dry_bulb)] ],
    [   't_dry_bulb_from_moist_air_volume_and_hum_ratio', [qw(volume hum_ratio pressure)],
        [qw(t_dry_bulb)]
    ],
    [ 't_fahrenheit_from_t_rankine', [qw(t_rankine)],                       [qw(t_fahrenheit)] ],
    [ 't_rankine_from_t_fahrenheit', [qw(t_fahrenheit)],                    [qw(t_rankine)] ],
    [ 't_wet_bulb_from_hum_ratio',   [qw(t_dry_bulb hum_ratio pressure)],   [qw(t_wet_bulb)] ],
    [ 't_wet_bulb_from_rel_hum',     [qw(t_dry_bulb rel_hum pressure)],     [qw(t_wet_bulb)] ],
    [ 't_wet_bulb_from_t_dew_point', [qw(t_dry_bulb t_dew_point pressure)], [qw(t_wet_bulb)] ],
    [ 'vap_pres_from_hum_ratio',     [qw(hum_ratio pressure)],              [qw(vap_pres)] ],
    [ 'vap_pres_from_rel_hum',       [qw(t_dry_bulb rel_hum)],              [qw(vap_pres)] ],
    [ 'vap_pres_from_t_dew_point',   [qw(t_dew_point)],                     [qw(vap_pres)] ],
    [ 'vapor_pressure_deficit', [qw(t_dry_bulb hum_ratio pressure)], [qw(vapor_pressure_deficit)] ],
);

our @EXPORT_OK = map {"$_->[0]_ip"} @TABLE;

sub _make {
    my ( $name, $in, $out ) = @_;
    my $call = Math::RiceMath::Psychro::FFI::attach(
        "rm_psychro_${name}_ip",
        scalar @{$in},
        scalar @{$out}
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
for my $row (@TABLE) {
    $stash->{"$row->[0]_ip"} = _make( @{$row} );
}

1;

__END__

=head1 NAME

Math::RiceMath::Psychro - psychrometric functions over the ricemath C library

=head1 SYNOPSIS

    use Math::RiceMath::Psychro qw(sat_vap_pres_ip);
    my $pressure = sat_vap_pres_ip(70.0);

=head1 DESCRIPTION

This module binds the C library of ricemath-psychro with FFI::Platypus.
Each function takes numbers in IP units and returns a number, or a hash
reference when the C function has more than one output.

=head1 FUNCTIONS

=over 4

=item B<calc_from_rel_hum_ip>(t_dry_bulb, rel_hum, pressure)

=item B<calc_from_t_dew_point_ip>(t_dry_bulb, t_dew_point, pressure)

=item B<calc_from_t_wet_bulb_ip>(t_dry_bulb, t_wet_bulb, pressure)

=item B<degree_of_saturation_ip>(t_dry_bulb, hum_ratio, pressure)

=item B<dry_air_density_ip>(t_dry_bulb, pressure)

=item B<dry_air_enthalpy_ip>(t_dry_bulb)

=item B<dry_air_volume_ip>(t_dry_bulb, pressure)

=item B<hum_ratio_from_enthalpy_and_t_dry_bulb_ip>(enthalpy, t_dry_bulb)

=item B<hum_ratio_from_rel_hum_ip>(t_dry_bulb, rel_hum, pressure)

=item B<hum_ratio_from_specific_hum_ip>(specific_hum)

=item B<hum_ratio_from_t_dew_point_ip>(t_dew_point, pressure)

=item B<hum_ratio_from_t_wet_bulb_ip>(t_dry_bulb, t_wet_bulb, pressure)

=item B<hum_ratio_from_vap_pres_ip>(vap_pres, pressure)

=item B<moist_air_density_ip>(t_dry_bulb, hum_ratio, pressure)

=item B<moist_air_enthalpy_ip>(t_dry_bulb, hum_ratio)

=item B<moist_air_volume_ip>(t_dry_bulb, hum_ratio, pressure)

=item B<rel_hum_from_hum_ratio_ip>(t_dry_bulb, hum_ratio, pressure)

=item B<rel_hum_from_t_dew_point_ip>(t_dry_bulb, t_dew_point)

=item B<rel_hum_from_t_wet_bulb_ip>(t_dry_bulb, t_wet_bulb, pressure)

=item B<rel_hum_from_vap_pres_ip>(t_dry_bulb, vap_pres)

=item B<sat_air_enthalpy_ip>(t_dry_bulb, pressure)

=item B<sat_hum_ratio_ip>(t_dry_bulb, pressure)

=item B<sat_vap_pres_ip>(t_dry_bulb)

=item B<sea_level_pressure_ip>(station_pressure, altitude, t_dry_bulb)

=item B<specific_hum_from_hum_ratio_ip>(hum_ratio)

=item B<standard_atm_pressure_ip>(altitude)

=item B<standard_atm_temperature_ip>(altitude)

=item B<station_pressure_ip>(sea_level_pressure, altitude, t_dry_bulb)

=item B<t_dew_point_from_hum_ratio_ip>(t_dry_bulb, hum_ratio, pressure)

=item B<t_dew_point_from_rel_hum_ip>(t_dry_bulb, rel_hum)

=item B<t_dew_point_from_t_wet_bulb_ip>(t_dry_bulb, t_wet_bulb, pressure)

=item B<t_dew_point_from_vap_pres_ip>(t_dry_bulb, vap_pres)

=item B<t_dry_bulb_from_enthalpy_and_hum_ratio_ip>(enthalpy, hum_ratio)

=item B<t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip>(volume, hum_ratio, pressure)

=item B<t_fahrenheit_from_t_rankine_ip>(t_rankine)

=item B<t_rankine_from_t_fahrenheit_ip>(t_fahrenheit)

=item B<t_wet_bulb_from_hum_ratio_ip>(t_dry_bulb, hum_ratio, pressure)

=item B<t_wet_bulb_from_rel_hum_ip>(t_dry_bulb, rel_hum, pressure)

=item B<t_wet_bulb_from_t_dew_point_ip>(t_dry_bulb, t_dew_point, pressure)

=item B<vap_pres_from_hum_ratio_ip>(hum_ratio, pressure)

=item B<vap_pres_from_rel_hum_ip>(t_dry_bulb, rel_hum)

=item B<vap_pres_from_t_dew_point_ip>(t_dew_point)

=item B<vapor_pressure_deficit_ip>(t_dry_bulb, hum_ratio, pressure)

=back

=head1 ERRORS

A non-zero C status throws an object of Math::RiceMath::Psychro::Error or of
one subclass (OutOfRange, InconsistentInputs, NoConvergence, NonFinite,
NullPointer). It has C<status>, C<kind>, C<kind_name>, C<field> and C<position>.
A missing C library throws Math::RiceMath::Psychro::Error::LibraryNotFound.

=head1 LICENSE

MIT OR Apache-2.0

=cut
