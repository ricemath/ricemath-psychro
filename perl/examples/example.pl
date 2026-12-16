#!/usr/bin/perl
use strict;
use warnings;
use Carp                    qw(croak);
use Math::RiceMath::Psychro qw(
    sat_vap_pres_ip
    hum_ratio_from_rel_hum_si
    t_dew_point_from_rel_hum_ip
    standard_atm_pressure_si
    calc_from_rel_hum_ip
    rel_hum_from_vap_pres_ip
);

# Saturation vapour pressure at 70 F (psi).
printf "sat_vap_pres_ip(70): %.6f\n", sat_vap_pres_ip(70);

# Humidity ratio at 25 C, 50 % and 101325 Pa.
printf "hum_ratio_from_rel_hum_si(25, 0.5, 101325): %.6f\n",
    hum_ratio_from_rel_hum_si( 25, 0.5, 101_325 );

# Dew point at 75 F and 50 %.
printf "t_dew_point_from_rel_hum_ip(75, 0.5): %.4f\n", t_dew_point_from_rel_hum_ip( 75, 0.5 );

# Standard pressure at 1000 m.
printf "standard_atm_pressure_si(1000): %.2f\n", standard_atm_pressure_si(1000);

# A function with more than one output gives a hash reference.
my $state = calc_from_rel_hum_ip( 75, 0.5, 14.696 );
printf "calc_from_rel_hum_ip(75, 0.5, 14.696): %s=%.4f\n", $_, $state->{$_}
    for qw(hum_ratio t_dew_point t_wet_bulb);

# An input out of range throws an error object.
if ( !eval { rel_hum_from_vap_pres_ip( 70, -1 ); 1 } ) {
    my $err = $@;
    if ( ref $err && $err->isa('Math::RiceMath::Psychro::Error') ) {
        printf "caught: %s (field %s)\n", ref $err, $err->field // 'none';
    }
    else {
        croak $err;
    }
}
