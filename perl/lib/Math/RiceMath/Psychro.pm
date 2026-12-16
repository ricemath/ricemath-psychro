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

Math::RiceMath::Psychro - psychrometric functions (humidity, dew point, wet bulb, enthalpy and more) for Perl, over the verified ricemath Rust core

=head1 VERSION

This document describes version v0.1.1.

=head1 SYNOPSIS

  use strict;
  use warnings;
  use Math::RiceMath::Psychro qw(
      sat_vap_pres_ip
      hum_ratio_from_rel_hum_si
      calc_from_rel_hum_ip
  );

  # Saturation vapour pressure at 70 F, in psi.
  printf "sat_vap_pres_ip(70): %.6f\n", sat_vap_pres_ip(70);

  # Humidity ratio at 25 C, 50 % relative humidity and 101325 Pa.
  printf "hum_ratio_from_rel_hum_si(25, 0.5, 101325): %.6f\n",
      hum_ratio_from_rel_hum_si( 25, 0.5, 101_325 );

  # A function with more than one output gives a hash reference.
  my $state = calc_from_rel_hum_ip( 75, 0.5, 14.696 );
  printf "dew point: %.4f\n", $state->{t_dew_point};

This program prints these lines:

  sat_vap_pres_ip(70): 0.363277
  hum_ratio_from_rel_hum_si(25, 0.5, 101325): 0.009881
  dew point: 55.1199

=head1 DESCRIPTION

Air always holds some water. This module does the sums about air and the water in it.
These sums have the name psychrometrics.
You give a function a few facts, such as the air temperature and the relative humidity.
It gives you other facts, such as the dew point.
The dew point is the temperature at which water starts to drop out of the air.

The module has the 45 functions of the ricemath-psychro library.
It has no copy of the calculations and uses no XS code.
It calls the verified Rust core through the C<ricemath-psychro-capi> C shared library.
The call goes through L<FFI::Platypus>.
You need no knowledge of C or Rust to call the functions.
Prebuilt binaries of the C library are on
L<https://github.com/ricemath/ricemath-psychro/releases>.
You can also set C<RICEMATH_PSYCHRO_LIB> to the library file.

=head1 INSTALLATION

First, get the C library.
Download a prebuilt C<ricemath-psychro-capi> shared library from
L<https://github.com/ricemath/ricemath-psychro/releases>.
The file is F<libricemath_psychro_capi.so>, F<libricemath_psychro_capi.dylib>
or F<ricemath_psychro_capi.dll>.
Put the file where the module can find it.
Set C<RICEMATH_PSYCHRO_LIB> to the file, or install it in a system library directory.

Then install the module from CPAN:

  cpanm Math::RiceMath::Psychro

The module needs Perl 5.20 or newer and L<FFI::Platypus> 2.00 or newer.
FFI::Platypus is its only run-time dependency.

=head1 EXPORTS

The module exports nothing by default.
Every function is in C<@EXPORT_OK>.
Import the names that you need:

  use Math::RiceMath::Psychro qw(sat_vap_pres_si t_kelvin_from_t_celsius_si);

You can also call a function with its full name,
for example C<Math::RiceMath::Psychro::sat_vap_pres_si(25)>.

=head1 FUNCTIONS

Each function has a short name.
Add one of these endings to make the Perl name:

=over 4

=item C<_si>

SI units (degrees Celsius, pascals, kilograms, metres), 64-bit numbers.

=item C<_ip>

IP (inch-pound) units (degrees Fahrenheit, psi, pounds, feet), 64-bit numbers.

=item C<_si32> and C<_ip32>

The same units, with 32-bit numbers.
The result is the 32-bit value widened to a Perl number.

=back

Give the inputs in the order that the call form shows.
Give every input.
A missing input counts as 0, and Perl can show a warning.
A function with one output gives a number.
A function with more outputs gives a hash reference.
The temperature functions between Celsius and kelvin have SI forms only.
The functions between Fahrenheit and Rankine have IP forms only.
Where a limit differs between SI and IP, the Limits text shows both.

=head2 calc_from_rel_hum_ip

Gives you the whole moist-air state in one call, when you know the temperature, the relative humidity and the pressure. Use it when you need many properties at once.

This form takes IP units (double precision).

  my $result = Math::RiceMath::Psychro::calc_from_rel_hum_ip($t_dry_bulb, $rel_hum, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<rel_hum>

Relative humidity, as a fraction (0.5 means 50 %). Unit: none. Limits: 0 to 1.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A hash reference with these fields. All fields are numbers. It does not contain C<<< rel_hum >>>, because you gave that value.

Fields of the hash reference:

=over 4

=item C<hum_ratio>

Unit: kg/kg (IP: lb/lb).

=item C<t_wet_bulb>

Unit: degC (IP: degF).

=item C<t_dew_point>

Unit: degC (IP: degF).

=item C<vap_pres>

Unit: Pa (IP: psi).

=item C<moist_air_enthalpy>

Unit: J/kg (IP: Btu/lb).

=item C<moist_air_volume>

Unit: m3/kg (IP: ft3/lb).

=item C<degree_of_saturation>

Unit: none.

=back

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

An input is outside its range, or the dew point of the state is below -100. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

The vapour pressure is not below C<<< pressure >>>. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=item C<Math::RiceMath::Psychro::Error::NoConvergence>

The search for the answer does not reach its aim. The search always ends, so this error is very rare. Fix: Check the inputs. Report the values on the issues page.

=back

Example:

  use Math::RiceMath::Psychro qw(calc_from_rel_hum_ip);
  my $air_ip = calc_from_rel_hum_ip(77, 0.5, 14.696);

=head2 calc_from_t_dew_point_ip

Gives you the whole moist-air state in one call, when you know the temperature, the dew point and the pressure. Use it when you need many properties at once.

This form takes IP units (double precision).

  my $result = Math::RiceMath::Psychro::calc_from_t_dew_point_ip($t_dry_bulb, $t_dew_point, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<t_dew_point>

Dew-point temperature (the temperature at which the air starts to drop water). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392, and not above the dry-bulb temperature.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A hash reference with these fields. All fields are numbers. It does not contain C<<< t_dew_point >>>, because you gave that value.

Fields of the hash reference:

=over 4

=item C<hum_ratio>

Unit: kg/kg (IP: lb/lb).

=item C<t_wet_bulb>

Unit: degC (IP: degF).

=item C<rel_hum>

Unit: none.

=item C<vap_pres>

Unit: Pa (IP: psi).

=item C<moist_air_enthalpy>

Unit: J/kg (IP: Btu/lb).

=item C<moist_air_volume>

Unit: m3/kg (IP: ft3/lb).

=item C<degree_of_saturation>

Unit: none.

=back

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

A temperature is outside -100 to 200, or C<<< pressure >>> is 0 or below. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

C<<< t_dew_point >>> is above C<<< t_dry_bulb >>>, or the saturation pressure at the dew point is not below C<<< pressure >>>. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=item C<Math::RiceMath::Psychro::Error::NoConvergence>

The search for the answer does not reach its aim. The search always ends, so this error is very rare. Fix: Check the inputs. Report the values on the issues page.

=back

Example:

  use Math::RiceMath::Psychro qw(calc_from_t_dew_point_ip);
  my $air_ip = calc_from_t_dew_point_ip(77, 57, 14.696);

=head2 calc_from_t_wet_bulb_ip

Gives you the whole moist-air state in one call, when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you need many properties at once.

This form takes IP units (double precision).

  my $result = Math::RiceMath::Psychro::calc_from_t_wet_bulb_ip($t_dry_bulb, $t_wet_bulb, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<t_wet_bulb>

Wet-bulb temperature (what a thermometer with a wet cloth on its tip shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392, and not above the dry-bulb temperature.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A hash reference with these fields. All fields are numbers. It does not contain C<<< t_wet_bulb >>>, because you gave that value.

Fields of the hash reference:

=over 4

=item C<hum_ratio>

Unit: kg/kg (IP: lb/lb).

=item C<t_dew_point>

Unit: degC (IP: degF).

=item C<rel_hum>

Unit: none.

=item C<vap_pres>

Unit: Pa (IP: psi).

=item C<moist_air_enthalpy>

Unit: J/kg (IP: Btu/lb).

=item C<moist_air_volume>

Unit: m3/kg (IP: ft3/lb).

=item C<degree_of_saturation>

Unit: none.

=back

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

A temperature is outside -100 to 200, C<<< pressure >>> is 0 or below, or the dew point of the state is below -100. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

C<<< t_wet_bulb >>> is above C<<< t_dry_bulb >>>, or a saturation or vapour pressure is not below C<<< pressure >>>. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=item C<Math::RiceMath::Psychro::Error::NoConvergence>

The search for the answer does not reach its aim. The search always ends, so this error is very rare. Fix: Check the inputs. Report the values on the issues page.

=back

Example:

  use Math::RiceMath::Psychro qw(calc_from_t_wet_bulb_ip);
  my $air_ip = calc_from_t_wet_bulb_ip(77, 65, 14.696);

=head2 degree_of_saturation_ip

Tells you how full of water the air is, compared with full air at the same temperature and pressure. The answer is 0 for dry air and 1 for full air.

This form takes IP units (double precision).

  my $result = Math::RiceMath::Psychro::degree_of_saturation_ip($t_dry_bulb, $hum_ratio, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<hum_ratio>

Humidity ratio (kg of water per kg of dry air). Unit: kg/kg (IP: lb/lb). Limits: 0 or more.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Degree of saturation. Unit: none.

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< t_dry_bulb >>> is outside -100 to 200, C<<< hum_ratio >>> is negative, C<<< pressure >>> is 0 or below, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

The saturation pressure at C<<< t_dry_bulb >>> is not below C<<< pressure >>>. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=back

Example:

  use Math::RiceMath::Psychro qw(degree_of_saturation_ip);
  printf "ip: %.6g\n", degree_of_saturation_ip(77, 0.01, 14.696);

=head2 dry_air_density_ip

Tells you the mass of 1 m3 of dry air, at a temperature and a pressure. Use it to turn an air flow in volume into a flow in mass.

This form takes IP units (double precision).

  my $result = Math::RiceMath::Psychro::dry_air_density_ip($t_dry_bulb, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: no limit in the code; the tests cover SI: -100 to 200; IP: -148 to 392.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Density of dry air. Unit: kg/m3 (IP: lb/ft3).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< pressure >>> is 0 or below, C<<< t_dry_bulb >>> is at or below -273.15, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(dry_air_density_ip);
  printf "ip: %.6g\n", dry_air_density_ip(77, 14.696);

=head2 dry_air_enthalpy_ip

Tells you the heat content of 1 kg of dry air at a temperature. Use it to size heating or cooling.

This form takes IP units (double precision).

  my $result = Math::RiceMath::Psychro::dry_air_enthalpy_ip($t_dry_bulb);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: no limit in the code; the tests cover SI: -100 to 200; IP: -148 to 392.

=back

A number. Enthalpy of dry air. Unit: J/kg (IP: Btu/lb).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

The result overflows. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(dry_air_enthalpy_ip);
  printf "ip: %.6g\n", dry_air_enthalpy_ip(77);

=head2 dry_air_volume_ip

Tells you how much space 1 kg of dry air takes, at a temperature and a pressure. Use it to size fans and ducts.

This form takes IP units (double precision).

  my $result = Math::RiceMath::Psychro::dry_air_volume_ip($t_dry_bulb, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: no limit in the code; the tests cover SI: -100 to 200; IP: -148 to 392.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Volume of dry air. Unit: m3/kg (IP: ft3/lb).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< pressure >>> is 0 or below, C<<< t_dry_bulb >>> is at or below -273.15, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(dry_air_volume_ip);
  printf "ip: %.6g\n", dry_air_volume_ip(77, 14.696);

=head2 hum_ratio_from_enthalpy_and_t_dry_bulb_ip

Tells you the humidity ratio when you know the heat content and the air temperature. Use it to undo a moist-air enthalpy calculation.

This form takes IP units (double precision).

  my $result = Math::RiceMath::Psychro::hum_ratio_from_enthalpy_and_t_dry_bulb_ip($enthalpy, $t_dry_bulb);

Inputs, in call order:

=over 4

=item C<enthalpy>

Enthalpy of the moist air (heat content) per kg of dry air. Unit: J/kg (IP: Btu/lb). Limits: no limit in the code; tested: -60000 to 2400000 J/kg, -15 to 1010 Btu/lb.

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: no limit in the code; the tests cover SI: -100 to 200; IP: -148 to 392.

=back

A number. Humidity ratio. Unit: kg/kg (IP: lb/lb).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< t_dry_bulb >>> is so low (below about -1344) that the latent term is not positive, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(hum_ratio_from_enthalpy_and_t_dry_bulb_ip);
  printf "ip: %.6g\n", hum_ratio_from_enthalpy_and_t_dry_bulb_ip(30, 77);

=head2 hum_ratio_from_rel_hum_ip

Tells you how many kg of water the air holds for each kg of dry air, when you know the temperature, the relative humidity and the pressure. Use it when a sensor gives relative humidity.

This form takes IP units (double precision).

  my $result = Math::RiceMath::Psychro::hum_ratio_from_rel_hum_ip($t_dry_bulb, $rel_hum, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<rel_hum>

Relative humidity, as a fraction (0.5 means 50 %). Unit: none. Limits: 0 to 1.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Humidity ratio. Unit: kg/kg (IP: lb/lb).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

An input is outside its allowed range. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

The vapour pressure is not below C<<< pressure >>>. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=back

Example:

  use Math::RiceMath::Psychro qw(hum_ratio_from_rel_hum_ip);
  printf "ip: %.6g\n", hum_ratio_from_rel_hum_ip(77, 0.5, 14.696);

=head2 hum_ratio_from_specific_hum_ip

Changes a specific humidity into a humidity ratio. Use it when your data counts water per kg of moist air.

This form takes IP units (double precision).

  my $result = Math::RiceMath::Psychro::hum_ratio_from_specific_hum_ip($specific_hum);

Inputs, in call order:

=over 4

=item C<specific_hum>

Specific humidity (kg of water per kg of moist air). Unit: kg/kg (IP: lb/lb). Limits: 0 or more and below 1.

=back

A number. Humidity ratio. Unit: kg/kg (IP: lb/lb).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< specific_hum >>> is below 0, or is 1 or above. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(hum_ratio_from_specific_hum_ip);
  printf "ip: %.6g\n", hum_ratio_from_specific_hum_ip(0.0099);

=head2 hum_ratio_from_t_dew_point_ip

Tells you the humidity ratio of the air when you know its dew point and the pressure. Use it when a dew-point sensor is your source.

This form takes IP units (double precision).

  my $result = Math::RiceMath::Psychro::hum_ratio_from_t_dew_point_ip($t_dew_point, $pressure);

Inputs, in call order:

=over 4

=item C<t_dew_point>

Dew-point temperature (the temperature at which the air starts to drop water). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Humidity ratio. Unit: kg/kg (IP: lb/lb).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< t_dew_point >>> is outside -100 to 200 or C<<< pressure >>> is 0 or below. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

The saturation pressure at the dew point is not below C<<< pressure >>>. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=back

Example:

  use Math::RiceMath::Psychro qw(hum_ratio_from_t_dew_point_ip);
  printf "ip: %.6g\n", hum_ratio_from_t_dew_point_ip(57, 14.696);

=head2 hum_ratio_from_t_wet_bulb_ip

Tells you the humidity ratio when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

This form takes IP units (double precision).

  my $result = Math::RiceMath::Psychro::hum_ratio_from_t_wet_bulb_ip($t_dry_bulb, $t_wet_bulb, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: no limit in the code; the tests cover SI: -100 to 200; IP: -148 to 392.

=item C<t_wet_bulb>

Wet-bulb temperature (what a thermometer with a wet cloth on its tip shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392, and not above the dry-bulb temperature.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Humidity ratio. Unit: kg/kg (IP: lb/lb).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< t_wet_bulb >>> is outside -100 to 200, C<<< pressure >>> is 0 or below, or an extreme C<<< t_dry_bulb >>> makes the equation undefined. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

C<<< t_wet_bulb >>> is above C<<< t_dry_bulb >>>, or the saturation pressure at the wet bulb is not below C<<< pressure >>>. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=back

Example:

  use Math::RiceMath::Psychro qw(hum_ratio_from_t_wet_bulb_ip);
  printf "ip: %.6g\n", hum_ratio_from_t_wet_bulb_ip(77, 65, 14.696);

=head2 hum_ratio_from_vap_pres_ip

Tells you how many kg of water the air holds for each kg of dry air, when you know the vapour pressure. Use it to move from a pressure view to a mass view.

This form takes IP units (double precision).

  my $result = Math::RiceMath::Psychro::hum_ratio_from_vap_pres_ip($vap_pres, $pressure);

Inputs, in call order:

=over 4

=item C<vap_pres>

Partial pressure of the water vapour in the air. Unit: Pa (IP: psi). Limits: 0 or more.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Humidity ratio. Unit: kg/kg (IP: lb/lb).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< vap_pres >>> is negative, C<<< pressure >>> is 0 or below, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

C<<< vap_pres >>> is not below C<<< pressure >>>. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=back

Example:

  use Math::RiceMath::Psychro qw(hum_ratio_from_vap_pres_ip);
  printf "ip: %.6g\n", hum_ratio_from_vap_pres_ip(0.23, 14.696);

=head2 moist_air_density_ip

Tells you the mass of 1 m3 of moist air, water included. Use it to turn an air flow in volume into a flow in mass.

This form takes IP units (double precision).

  my $result = Math::RiceMath::Psychro::moist_air_density_ip($t_dry_bulb, $hum_ratio, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: no limit in the code; the tests cover SI: -100 to 200; IP: -148 to 392.

=item C<hum_ratio>

Humidity ratio (kg of water per kg of dry air). Unit: kg/kg (IP: lb/lb). Limits: 0 or more.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Density of moist air. Unit: kg/m3 (IP: lb/ft3).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< hum_ratio >>> is negative, C<<< pressure >>> is 0 or below, C<<< t_dry_bulb >>> is at or below -273.15, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(moist_air_density_ip);
  printf "ip: %.6g\n", moist_air_density_ip(77, 0.01, 14.696);

=head2 moist_air_enthalpy_ip

Tells you the heat content of moist air, for each kg of dry air in it. Use it to size heating, cooling and drying.

This form takes IP units (double precision).

  my $result = Math::RiceMath::Psychro::moist_air_enthalpy_ip($t_dry_bulb, $hum_ratio);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: no limit in the code; the tests cover SI: -100 to 200; IP: -148 to 392.

=item C<hum_ratio>

Humidity ratio (kg of water per kg of dry air). Unit: kg/kg (IP: lb/lb). Limits: 0 or more.

=back

A number. Enthalpy of moist air per kg of dry air. Unit: J/kg (IP: Btu/lb).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< hum_ratio >>> is negative or the result overflows. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(moist_air_enthalpy_ip);
  printf "ip: %.6g\n", moist_air_enthalpy_ip(77, 0.01);

=head2 moist_air_volume_ip

Tells you how much space moist air takes, for each kg of dry air in it. Use it to size fans and ducts.

This form takes IP units (double precision).

  my $result = Math::RiceMath::Psychro::moist_air_volume_ip($t_dry_bulb, $hum_ratio, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: no limit in the code; the tests cover SI: -100 to 200; IP: -148 to 392.

=item C<hum_ratio>

Humidity ratio (kg of water per kg of dry air). Unit: kg/kg (IP: lb/lb). Limits: 0 or more.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Volume of moist air per kg of dry air. Unit: m3/kg (IP: ft3/lb).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< hum_ratio >>> is negative, C<<< pressure >>> is 0 or below, C<<< t_dry_bulb >>> is at or below absolute zero, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(moist_air_volume_ip);
  printf "ip: %.6g\n", moist_air_volume_ip(77, 0.01, 14.696);

=head2 rel_hum_from_hum_ratio_ip

Tells you the relative humidity when you know how much water the air holds by mass. Use it to show a humidity that people know.

This form takes IP units (double precision).

  my $result = Math::RiceMath::Psychro::rel_hum_from_hum_ratio_ip($t_dry_bulb, $hum_ratio, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<hum_ratio>

Humidity ratio (kg of water per kg of dry air). Unit: kg/kg (IP: lb/lb). Limits: 0 or more.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Relative humidity, as a fraction. Unit: none.

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< hum_ratio >>> is negative, C<<< pressure >>> is 0 or below, C<<< t_dry_bulb >>> is outside -100 to 200, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(rel_hum_from_hum_ratio_ip);
  printf "ip: %.6g\n", rel_hum_from_hum_ratio_ip(77, 0.01, 14.696);

=head2 rel_hum_from_t_dew_point_ip

Tells you the relative humidity when you know the air temperature and the dew point. Use it to turn a dew-point reading into a humidity that people know.

This form takes IP units (double precision).

  my $result = Math::RiceMath::Psychro::rel_hum_from_t_dew_point_ip($t_dry_bulb, $t_dew_point);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<t_dew_point>

Dew-point temperature (the temperature at which the air starts to drop water). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392, and not above the dry-bulb temperature.

=back

A number. Relative humidity, as a fraction. Unit: none.

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

A temperature is outside -100 to 200. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

C<<< t_dew_point >>> is above C<<< t_dry_bulb >>>. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=back

Example:

  use Math::RiceMath::Psychro qw(rel_hum_from_t_dew_point_ip);
  printf "ip: %.6g\n", rel_hum_from_t_dew_point_ip(77, 57);

=head2 rel_hum_from_t_wet_bulb_ip

Tells you the relative humidity when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it with a wet-bulb thermometer.

This form takes IP units (double precision).

  my $result = Math::RiceMath::Psychro::rel_hum_from_t_wet_bulb_ip($t_dry_bulb, $t_wet_bulb, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<t_wet_bulb>

Wet-bulb temperature (what a thermometer with a wet cloth on its tip shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392, and not above the dry-bulb temperature.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Relative humidity, as a fraction. Unit: none.

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

A temperature is outside -100 to 200 or C<<< pressure >>> is 0 or below. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

C<<< t_wet_bulb >>> is above C<<< t_dry_bulb >>>, or the saturation pressure at the wet bulb is not below C<<< pressure >>>. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=back

Example:

  use Math::RiceMath::Psychro qw(rel_hum_from_t_wet_bulb_ip);
  printf "ip: %.6g\n", rel_hum_from_t_wet_bulb_ip(77, 65, 14.696);

=head2 rel_hum_from_vap_pres_ip

Tells you how full of water the air is, as a fraction, when you know the vapour pressure. Use it to show a humidity that people know.

This form takes IP units (double precision).

  my $result = Math::RiceMath::Psychro::rel_hum_from_vap_pres_ip($t_dry_bulb, $vap_pres);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<vap_pres>

Partial pressure of the water vapour in the air. Unit: Pa (IP: psi). Limits: 0 or more.

=back

A number. Relative humidity, as a fraction. Unit: none.

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< vap_pres >>> is negative, C<<< t_dry_bulb >>> is outside -100 to 200, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(rel_hum_from_vap_pres_ip);
  printf "ip: %.6g\n", rel_hum_from_vap_pres_ip(77, 0.23);

=head2 sat_air_enthalpy_ip

Tells you the heat content of air that is full of water, at a given temperature and pressure. Use it for cooling-coil and drying work.

This form takes IP units (double precision).

  my $result = Math::RiceMath::Psychro::sat_air_enthalpy_ip($t_dry_bulb, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Enthalpy of saturated air per kg of dry air. Unit: J/kg (IP: Btu/lb).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

An input is outside its allowed range. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

The saturation pressure is not below C<<< pressure >>>. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=back

Example:

  use Math::RiceMath::Psychro qw(sat_air_enthalpy_ip);
  printf "ip: %.6g\n", sat_air_enthalpy_ip(77, 14.696);

=head2 sat_hum_ratio_ip

Tells you the most water that air can carry, in kg per kg of dry air, at a given temperature and pressure. Use it to know when air is full.

This form takes IP units (double precision).

  my $result = Math::RiceMath::Psychro::sat_hum_ratio_ip($t_dry_bulb, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Humidity ratio of saturated air. Unit: kg/kg (IP: lb/lb).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

An input is outside its allowed range. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

The saturation pressure is not below C<<< pressure >>>. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=back

Example:

  use Math::RiceMath::Psychro qw(sat_hum_ratio_ip);
  printf "ip: %.6g\n", sat_hum_ratio_ip(77, 14.696);

=head2 sat_vap_pres_ip

Tells you the most water vapour that air can hold at a given temperature, written as a pressure. Use it as the base of most humidity work.

This form takes IP units (double precision).

  my $result = Math::RiceMath::Psychro::sat_vap_pres_ip($t_dry_bulb);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=back

A number. Saturation vapour pressure. Unit: Pa (IP: psi).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< t_dry_bulb >>> is outside -100 to 200. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(sat_vap_pres_ip);
  printf "ip: %.6g\n", sat_vap_pres_ip(77);

=head2 sea_level_pressure_ip

Tells you what the pressure would be at sea level, when you know the pressure at your height. Use it to compare readings from places at different heights.

This form takes IP units (double precision).

  my $result = Math::RiceMath::Psychro::sea_level_pressure_ip($station_pressure, $altitude, $t_dry_bulb);

Inputs, in call order:

=over 4

=item C<station_pressure>

Pressure that a barometer shows at the station. Unit: Pa (IP: psi). Limits: SI: no limit in the code; the tests cover 30000 to 110000.

=item C<altitude>

Height above sea level. Unit: m (IP: ft). Limits: no limit in the code; tested: -500 to 10000 m, -1000 to 30000 ft.

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: no limit in the code; the tests cover SI: -100 to 200; IP: -148 to 392.

=back

A number. Pressure reduced to sea level. Unit: Pa (IP: psi).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

The mean temperature of the air column, found from C<<< t_dry_bulb >>> and C<<< altitude >>>, is at or below absolute zero, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(sea_level_pressure_ip);
  printf "ip: %.6g\n", sea_level_pressure_ip(13.2, 3000, 77);

=head2 specific_hum_from_hum_ratio_ip

Changes a humidity ratio into a specific humidity. The first counts water per kg of dry air. The second counts water per kg of moist air.

This form takes IP units (double precision).

  my $result = Math::RiceMath::Psychro::specific_hum_from_hum_ratio_ip($hum_ratio);

Inputs, in call order:

=over 4

=item C<hum_ratio>

Humidity ratio (kg of water per kg of dry air). Unit: kg/kg (IP: lb/lb). Limits: 0 or more.

=back

A number. Specific humidity. Unit: kg/kg (IP: lb/lb).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< hum_ratio >>> is negative. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(specific_hum_from_hum_ratio_ip);
  printf "ip: %.6g\n", specific_hum_from_hum_ratio_ip(0.01);

=head2 standard_atm_pressure_ip

Tells you the air pressure of a standard atmosphere at a height above sea level. Use it when you have no barometer reading.

This form takes IP units (double precision).

  my $result = Math::RiceMath::Psychro::standard_atm_pressure_ip($altitude);

Inputs, in call order:

=over 4

=item C<altitude>

Height above sea level. Unit: m (IP: ft). Limits: no limit in the code; tested: -500 to 10000 m, -1000 to 30000 ft.

=back

A number. Pressure of the standard atmosphere. Unit: Pa (IP: psi).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< altitude >>> is so high that the base of the formula is negative, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(standard_atm_pressure_ip);
  printf "ip: %.6g\n", standard_atm_pressure_ip(3000);

=head2 standard_atm_temperature_ip

Tells you the air temperature of a standard atmosphere at a height above sea level. Use it as a default when you have no measured temperature.

This form takes IP units (double precision).

  my $result = Math::RiceMath::Psychro::standard_atm_temperature_ip($altitude);

Inputs, in call order:

=over 4

=item C<altitude>

Height above sea level. Unit: m (IP: ft). Limits: no limit in the code; tested: -500 to 10000 m, -1000 to 30000 ft.

=back

A number. Temperature of the standard atmosphere. Unit: degC (IP: degF).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=back

Example:

  use Math::RiceMath::Psychro qw(standard_atm_temperature_ip);
  printf "ip: %.6g\n", standard_atm_temperature_ip(3000);

=head2 station_pressure_ip

Tells you the pressure that a barometer shows at your height, when you know the sea-level pressure of a weather report. It is the reverse of C<<< sea_level_pressure >>>.

This form takes IP units (double precision).

  my $result = Math::RiceMath::Psychro::station_pressure_ip($sea_level_pressure, $altitude, $t_dry_bulb);

Inputs, in call order:

=over 4

=item C<sea_level_pressure>

Pressure reduced to sea level. Unit: Pa (IP: psi). Limits: SI: no limit in the code; the tests cover 30000 to 110000.

=item C<altitude>

Height above sea level. Unit: m (IP: ft). Limits: no limit in the code; tested: -500 to 10000 m, -1000 to 30000 ft.

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: no limit in the code; the tests cover SI: -100 to 200; IP: -148 to 392.

=back

A number. Pressure at the station. Unit: Pa (IP: psi).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

The mean temperature of the air column, found from C<<< t_dry_bulb >>> and C<<< altitude >>>, is at or below absolute zero, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(station_pressure_ip);
  printf "ip: %.6g\n", station_pressure_ip(14.696, 3000, 77);

=head2 t_dew_point_from_hum_ratio_ip

Tells you the dew point when you know how much water the air holds by mass. Use it when your data is a humidity ratio.

This form takes IP units (double precision).

  my $result = Math::RiceMath::Psychro::t_dew_point_from_hum_ratio_ip($t_dry_bulb, $hum_ratio, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<hum_ratio>

Humidity ratio (kg of water per kg of dry air). Unit: kg/kg (IP: lb/lb). Limits: 0 or more.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Dew-point temperature. Unit: degC (IP: degF).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< hum_ratio >>> is negative, C<<< pressure >>> is 0 or below, C<<< t_dry_bulb >>> is outside -100 to 200, or the vapour pressure has no dew point in -100 to 200. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::NoConvergence>

The search for the answer does not reach its aim. The search always ends, so this error is very rare. Fix: Check the inputs. Report the values on the issues page.

=back

Example:

  use Math::RiceMath::Psychro qw(t_dew_point_from_hum_ratio_ip);
  printf "ip: %.6g\n", t_dew_point_from_hum_ratio_ip(77, 0.01, 14.696);

=head2 t_dew_point_from_rel_hum_ip

Tells you the temperature at which the air starts to drop water, when you know the temperature and the relative humidity. Use it to check if a wall or a pipe will get wet.

This form takes IP units (double precision).

  my $result = Math::RiceMath::Psychro::t_dew_point_from_rel_hum_ip($t_dry_bulb, $rel_hum);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<rel_hum>

Relative humidity, as a fraction (0.5 means 50 %). Unit: none. Limits: 0 to 1.

=back

A number. Dew-point temperature. Unit: degC (IP: degF).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< t_dry_bulb >>> or C<<< rel_hum >>> is outside its range, or C<<< rel_hum >>> gives a vapour pressure below saturation at -100 degC. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::NoConvergence>

The search for the answer does not reach its aim. The search always ends, so this error is very rare. Fix: Check the inputs. Report the values on the issues page.

=back

Example:

  use Math::RiceMath::Psychro qw(t_dew_point_from_rel_hum_ip);
  printf "ip: %.6g\n", t_dew_point_from_rel_hum_ip(77, 0.5);

=head2 t_dew_point_from_t_wet_bulb_ip

Tells you the dew point when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

This form takes IP units (double precision).

  my $result = Math::RiceMath::Psychro::t_dew_point_from_t_wet_bulb_ip($t_dry_bulb, $t_wet_bulb, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<t_wet_bulb>

Wet-bulb temperature (what a thermometer with a wet cloth on its tip shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392, and not above the dry-bulb temperature.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Dew-point temperature. Unit: degC (IP: degF).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

A temperature that the calculation needs is outside -100 to 200 degC, or C<<< pressure >>> is 0 or below. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

C<<< t_wet_bulb >>> is above C<<< t_dry_bulb >>>, or C<<< pressure >>> is not above the saturation pressure that the calculation needs. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=item C<Math::RiceMath::Psychro::Error::NoConvergence>

The search for the answer does not reach its aim. The search always ends, so this error is very rare. Fix: Check the inputs. Report the values on the issues page.

=back

Example:

  use Math::RiceMath::Psychro qw(t_dew_point_from_t_wet_bulb_ip);
  printf "ip: %.6g\n", t_dew_point_from_t_wet_bulb_ip(77, 65, 14.696);

=head2 t_dew_point_from_vap_pres_ip

Tells you the dew point when you know the vapour pressure. Use it when your data is a pressure of water vapour.

This form takes IP units (double precision).

  my $result = Math::RiceMath::Psychro::t_dew_point_from_vap_pres_ip($t_dry_bulb, $vap_pres);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<vap_pres>

Partial pressure of the water vapour in the air. Unit: Pa (IP: psi). Limits: SI: 0.0014051 to 1555074.

=back

A number. Dew-point temperature. Unit: degC (IP: degF).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< vap_pres >>> or C<<< t_dry_bulb >>> is outside its range. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::NoConvergence>

The search for the answer does not reach its aim. The search always ends, so this error is very rare. Fix: Check the inputs. Report the values on the issues page.

=back

Example:

  use Math::RiceMath::Psychro qw(t_dew_point_from_vap_pres_ip);
  printf "ip: %.6g\n", t_dew_point_from_vap_pres_ip(77, 0.23);

=head2 t_dry_bulb_from_enthalpy_and_hum_ratio_ip

Tells you the air temperature when you know the heat content and the humidity ratio. Use it to undo a moist-air enthalpy calculation.

This form takes IP units (double precision).

  my $result = Math::RiceMath::Psychro::t_dry_bulb_from_enthalpy_and_hum_ratio_ip($enthalpy, $hum_ratio);

Inputs, in call order:

=over 4

=item C<enthalpy>

Enthalpy of the moist air (heat content) per kg of dry air. Unit: J/kg (IP: Btu/lb). Limits: no limit in the code; tested: -60000 to 2400000 J/kg, -15 to 1010 Btu/lb.

=item C<hum_ratio>

Humidity ratio (kg of water per kg of dry air). Unit: kg/kg (IP: lb/lb). Limits: 0 or more.

=back

A number. Dry-bulb temperature. Unit: degC (IP: degF).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< hum_ratio >>> is negative or the result is not finite. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(t_dry_bulb_from_enthalpy_and_hum_ratio_ip);
  printf "ip: %.6g\n", t_dry_bulb_from_enthalpy_and_hum_ratio_ip(30, 0.01);

=head2 t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip

Tells you the air temperature when you know the volume of the air and the humidity ratio. Use it to undo a moist-air volume calculation.

This form takes IP units (double precision).

  my $result = Math::RiceMath::Psychro::t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip($volume, $hum_ratio, $pressure);

Inputs, in call order:

=over 4

=item C<volume>

Volume of the moist air per kg of dry air. Unit: m3/kg (IP: ft3/lb). Limits: SI: no limit in the code; the tests cover 0.5 to 1.5.

=item C<hum_ratio>

Humidity ratio (kg of water per kg of dry air). Unit: kg/kg (IP: lb/lb). Limits: 0 or more.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Dry-bulb temperature. Unit: degC (IP: degF).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< hum_ratio >>> is negative, C<<< pressure >>> is 0 or below, or the result is not finite. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip);
  printf "ip: %.6g\n", t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip(13.8, 0.01, 14.696);

=head2 t_fahrenheit_from_t_rankine_ip

Changes a temperature from degrees Rankine to degrees Fahrenheit. Use it to show an absolute IP temperature in a common scale.

This form takes IP units (double precision).

  my $result = Math::RiceMath::Psychro::t_fahrenheit_from_t_rankine_ip($t_rankine);

Inputs, in call order:

=over 4

=item C<t_rankine>

Temperature in degrees Rankine. Unit: degR. Limits: no limit in the code; the tests cover 311.67 to 851.67.

=back

A number. Temperature in degrees Fahrenheit. Unit: degF.

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

The shift gives a result that is not finite. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(t_fahrenheit_from_t_rankine_ip);
  printf "ip: %.6g\n", t_fahrenheit_from_t_rankine_ip(536.67);

=head2 t_rankine_from_t_fahrenheit_ip

Changes a temperature from degrees Fahrenheit to degrees Rankine. Use it for work in inch-pound (IP) units.

This form takes IP units (double precision).

  my $result = Math::RiceMath::Psychro::t_rankine_from_t_fahrenheit_ip($t_fahrenheit);

Inputs, in call order:

=over 4

=item C<t_fahrenheit>

Temperature in degrees Fahrenheit. Unit: degF. Limits: no limit in the code; the tests cover -148 to 392.

=back

A number. Temperature in degrees Rankine. Unit: degR.

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

The shift gives a result that is not finite. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(t_rankine_from_t_fahrenheit_ip);
  printf "ip: %.6g\n", t_rankine_from_t_fahrenheit_ip(77);

=head2 t_wet_bulb_from_hum_ratio_ip

Tells you what a wet-bulb thermometer would show, when you know how much water the air holds by mass. Use it when your data is a humidity ratio.

This form takes IP units (double precision).

  my $result = Math::RiceMath::Psychro::t_wet_bulb_from_hum_ratio_ip($t_dry_bulb, $hum_ratio, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<hum_ratio>

Humidity ratio (kg of water per kg of dry air). Unit: kg/kg (IP: lb/lb). Limits: 0 or more.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Wet-bulb temperature. Unit: degC (IP: degF).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< hum_ratio >>> is negative, C<<< pressure >>> is 0 or below, a temperature that the solver needs is outside -100 to 200 degC, or the vapour pressure has no dew point in that range. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::NoConvergence>

The search for the answer does not reach its aim. The search always ends, so this error is very rare. Fix: Check the inputs. Report the values on the issues page.

=back

Example:

  use Math::RiceMath::Psychro qw(t_wet_bulb_from_hum_ratio_ip);
  printf "ip: %.6g\n", t_wet_bulb_from_hum_ratio_ip(77, 0.01, 14.696);

=head2 t_wet_bulb_from_rel_hum_ip

Tells you what a wet-bulb thermometer would show, when you know the temperature, the relative humidity and the pressure. Use it for cooling and heat-stress work.

This form takes IP units (double precision).

  my $result = Math::RiceMath::Psychro::t_wet_bulb_from_rel_hum_ip($t_dry_bulb, $rel_hum, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<rel_hum>

Relative humidity, as a fraction (0.5 means 50 %). Unit: none. Limits: 0 to 1.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Wet-bulb temperature. Unit: degC (IP: degF).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< t_dry_bulb >>> or C<<< rel_hum >>> is outside its range, C<<< pressure >>> is 0 or below, or the solver needs a temperature outside -100 to 200 degC. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

The vapour pressure is not below C<<< pressure >>>. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=item C<Math::RiceMath::Psychro::Error::NoConvergence>

The search for the answer does not reach its aim. The search always ends, so this error is very rare. Fix: Check the inputs. Report the values on the issues page.

=back

Example:

  use Math::RiceMath::Psychro qw(t_wet_bulb_from_rel_hum_ip);
  printf "ip: %.6g\n", t_wet_bulb_from_rel_hum_ip(77, 0.5, 14.696);

=head2 t_wet_bulb_from_t_dew_point_ip

Tells you what a wet-bulb thermometer would show, when you know the dew point. Use it when a dew-point sensor is your source.

This form takes IP units (double precision).

  my $result = Math::RiceMath::Psychro::t_wet_bulb_from_t_dew_point_ip($t_dry_bulb, $t_dew_point, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<t_dew_point>

Dew-point temperature (the temperature at which the air starts to drop water). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392, and not above the dry-bulb temperature.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Wet-bulb temperature. Unit: degC (IP: degF).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

A temperature that the calculation needs is outside -100 to 200 degC, or C<<< pressure >>> is 0 or below. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

C<<< t_dew_point >>> is above C<<< t_dry_bulb >>>, or C<<< pressure >>> is not above the saturation pressure that the calculation needs. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=item C<Math::RiceMath::Psychro::Error::NoConvergence>

The search for the answer does not reach its aim. The search always ends, so this error is very rare. Fix: Check the inputs. Report the values on the issues page.

=back

Example:

  use Math::RiceMath::Psychro qw(t_wet_bulb_from_t_dew_point_ip);
  printf "ip: %.6g\n", t_wet_bulb_from_t_dew_point_ip(77, 57, 14.696);

=head2 vap_pres_from_hum_ratio_ip

Tells you the vapour pressure of the air when you know the humidity ratio and the air pressure. Use it to move from a mass view to a pressure view of the water.

This form takes IP units (double precision).

  my $result = Math::RiceMath::Psychro::vap_pres_from_hum_ratio_ip($hum_ratio, $pressure);

Inputs, in call order:

=over 4

=item C<hum_ratio>

Humidity ratio (kg of water per kg of dry air). Unit: kg/kg (IP: lb/lb). Limits: 0 or more.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Vapour pressure. Unit: Pa (IP: psi).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< hum_ratio >>> is negative or C<<< pressure >>> is 0 or below. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(vap_pres_from_hum_ratio_ip);
  printf "ip: %.6g\n", vap_pres_from_hum_ratio_ip(0.01, 14.696);

=head2 vap_pres_from_rel_hum_ip

Tells you how much water vapour the air holds, as a pressure, when you know the temperature and the relative humidity. Use it when a sensor gives relative humidity.

This form takes IP units (double precision).

  my $result = Math::RiceMath::Psychro::vap_pres_from_rel_hum_ip($t_dry_bulb, $rel_hum);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<rel_hum>

Relative humidity, as a fraction (0.5 means 50 %). Unit: none. Limits: 0 to 1.

=back

A number. Vapour pressure. Unit: Pa (IP: psi).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< t_dry_bulb >>> or C<<< rel_hum >>> is outside its range. A common cause is 50 for 50 %. Pass 0.5. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(vap_pres_from_rel_hum_ip);
  printf "ip: %.6g\n", vap_pres_from_rel_hum_ip(77, 0.5);

=head2 vap_pres_from_t_dew_point_ip

Tells you how much water vapour the air holds when you know its dew point. Use it when a dew-point sensor is your source.

This form takes IP units (double precision).

  my $result = Math::RiceMath::Psychro::vap_pres_from_t_dew_point_ip($t_dew_point);

Inputs, in call order:

=over 4

=item C<t_dew_point>

Dew-point temperature (the temperature at which the air starts to drop water). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=back

A number. Vapour pressure. Unit: Pa (IP: psi).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< t_dew_point >>> is outside -100 to 200. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(vap_pres_from_t_dew_point_ip);
  printf "ip: %.6g\n", vap_pres_from_t_dew_point_ip(57);

=head2 vapor_pressure_deficit_ip

Tells you how much more water vapour the air could still take. Use it for plants, drying and other work where dryness of the air matters.

This form takes IP units (double precision).

  my $result = Math::RiceMath::Psychro::vapor_pressure_deficit_ip($t_dry_bulb, $hum_ratio, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<hum_ratio>

Humidity ratio (kg of water per kg of dry air). Unit: kg/kg (IP: lb/lb). Limits: 0 or more.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Vapour pressure deficit. Unit: Pa (IP: psi).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< t_dry_bulb >>> is outside its range, C<<< hum_ratio >>> is negative, or C<<< pressure >>> is 0 or below. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(vapor_pressure_deficit_ip);
  printf "ip: %.6g\n", vapor_pressure_deficit_ip(77, 0.01, 14.696);

=head2 calc_from_rel_hum_si

Gives you the whole moist-air state in one call, when you know the temperature, the relative humidity and the pressure. Use it when you need many properties at once.

This form takes SI units (double precision).

  my $result = Math::RiceMath::Psychro::calc_from_rel_hum_si($t_dry_bulb, $rel_hum, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<rel_hum>

Relative humidity, as a fraction (0.5 means 50 %). Unit: none. Limits: 0 to 1.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A hash reference with these fields. All fields are numbers. It does not contain C<<< rel_hum >>>, because you gave that value.

Fields of the hash reference:

=over 4

=item C<hum_ratio>

Unit: kg/kg (IP: lb/lb).

=item C<t_wet_bulb>

Unit: degC (IP: degF).

=item C<t_dew_point>

Unit: degC (IP: degF).

=item C<vap_pres>

Unit: Pa (IP: psi).

=item C<moist_air_enthalpy>

Unit: J/kg (IP: Btu/lb).

=item C<moist_air_volume>

Unit: m3/kg (IP: ft3/lb).

=item C<degree_of_saturation>

Unit: none.

=back

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

An input is outside its range, or the dew point of the state is below -100. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

The vapour pressure is not below C<<< pressure >>>. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=item C<Math::RiceMath::Psychro::Error::NoConvergence>

The search for the answer does not reach its aim. The search always ends, so this error is very rare. Fix: Check the inputs. Report the values on the issues page.

=back

Example:

  use Math::RiceMath::Psychro qw(calc_from_rel_hum_si);
  my $air_si = calc_from_rel_hum_si(25, 0.5, 101_325);

=head2 calc_from_t_dew_point_si

Gives you the whole moist-air state in one call, when you know the temperature, the dew point and the pressure. Use it when you need many properties at once.

This form takes SI units (double precision).

  my $result = Math::RiceMath::Psychro::calc_from_t_dew_point_si($t_dry_bulb, $t_dew_point, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<t_dew_point>

Dew-point temperature (the temperature at which the air starts to drop water). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392, and not above the dry-bulb temperature.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A hash reference with these fields. All fields are numbers. It does not contain C<<< t_dew_point >>>, because you gave that value.

Fields of the hash reference:

=over 4

=item C<hum_ratio>

Unit: kg/kg (IP: lb/lb).

=item C<t_wet_bulb>

Unit: degC (IP: degF).

=item C<rel_hum>

Unit: none.

=item C<vap_pres>

Unit: Pa (IP: psi).

=item C<moist_air_enthalpy>

Unit: J/kg (IP: Btu/lb).

=item C<moist_air_volume>

Unit: m3/kg (IP: ft3/lb).

=item C<degree_of_saturation>

Unit: none.

=back

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

A temperature is outside -100 to 200, or C<<< pressure >>> is 0 or below. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

C<<< t_dew_point >>> is above C<<< t_dry_bulb >>>, or the saturation pressure at the dew point is not below C<<< pressure >>>. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=item C<Math::RiceMath::Psychro::Error::NoConvergence>

The search for the answer does not reach its aim. The search always ends, so this error is very rare. Fix: Check the inputs. Report the values on the issues page.

=back

Example:

  use Math::RiceMath::Psychro qw(calc_from_t_dew_point_si);
  my $air_si = calc_from_t_dew_point_si(25, 14, 101_325);

=head2 calc_from_t_wet_bulb_si

Gives you the whole moist-air state in one call, when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you need many properties at once.

This form takes SI units (double precision).

  my $result = Math::RiceMath::Psychro::calc_from_t_wet_bulb_si($t_dry_bulb, $t_wet_bulb, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<t_wet_bulb>

Wet-bulb temperature (what a thermometer with a wet cloth on its tip shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392, and not above the dry-bulb temperature.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A hash reference with these fields. All fields are numbers. It does not contain C<<< t_wet_bulb >>>, because you gave that value.

Fields of the hash reference:

=over 4

=item C<hum_ratio>

Unit: kg/kg (IP: lb/lb).

=item C<t_dew_point>

Unit: degC (IP: degF).

=item C<rel_hum>

Unit: none.

=item C<vap_pres>

Unit: Pa (IP: psi).

=item C<moist_air_enthalpy>

Unit: J/kg (IP: Btu/lb).

=item C<moist_air_volume>

Unit: m3/kg (IP: ft3/lb).

=item C<degree_of_saturation>

Unit: none.

=back

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

A temperature is outside -100 to 200, C<<< pressure >>> is 0 or below, or the dew point of the state is below -100. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

C<<< t_wet_bulb >>> is above C<<< t_dry_bulb >>>, or a saturation or vapour pressure is not below C<<< pressure >>>. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=item C<Math::RiceMath::Psychro::Error::NoConvergence>

The search for the answer does not reach its aim. The search always ends, so this error is very rare. Fix: Check the inputs. Report the values on the issues page.

=back

Example:

  use Math::RiceMath::Psychro qw(calc_from_t_wet_bulb_si);
  my $air_si = calc_from_t_wet_bulb_si(25, 18, 101_325);

=head2 degree_of_saturation_si

Tells you how full of water the air is, compared with full air at the same temperature and pressure. The answer is 0 for dry air and 1 for full air.

This form takes SI units (double precision).

  my $result = Math::RiceMath::Psychro::degree_of_saturation_si($t_dry_bulb, $hum_ratio, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<hum_ratio>

Humidity ratio (kg of water per kg of dry air). Unit: kg/kg (IP: lb/lb). Limits: 0 or more.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Degree of saturation. Unit: none.

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< t_dry_bulb >>> is outside -100 to 200, C<<< hum_ratio >>> is negative, C<<< pressure >>> is 0 or below, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

The saturation pressure at C<<< t_dry_bulb >>> is not below C<<< pressure >>>. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=back

Example:

  use Math::RiceMath::Psychro qw(degree_of_saturation_si);
  printf "si: %.6g\n", degree_of_saturation_si(25, 0.01, 101_325);

=head2 dry_air_density_si

Tells you the mass of 1 m3 of dry air, at a temperature and a pressure. Use it to turn an air flow in volume into a flow in mass.

This form takes SI units (double precision).

  my $result = Math::RiceMath::Psychro::dry_air_density_si($t_dry_bulb, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: no limit in the code; the tests cover SI: -100 to 200; IP: -148 to 392.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Density of dry air. Unit: kg/m3 (IP: lb/ft3).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< pressure >>> is 0 or below, C<<< t_dry_bulb >>> is at or below -273.15, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(dry_air_density_si);
  printf "si: %.6g\n", dry_air_density_si(25, 101_325);

=head2 dry_air_enthalpy_si

Tells you the heat content of 1 kg of dry air at a temperature. Use it to size heating or cooling.

This form takes SI units (double precision).

  my $result = Math::RiceMath::Psychro::dry_air_enthalpy_si($t_dry_bulb);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: no limit in the code; the tests cover SI: -100 to 200; IP: -148 to 392.

=back

A number. Enthalpy of dry air. Unit: J/kg (IP: Btu/lb).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

The result overflows. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(dry_air_enthalpy_si);
  printf "si: %.6g\n", dry_air_enthalpy_si(25);

=head2 dry_air_volume_si

Tells you how much space 1 kg of dry air takes, at a temperature and a pressure. Use it to size fans and ducts.

This form takes SI units (double precision).

  my $result = Math::RiceMath::Psychro::dry_air_volume_si($t_dry_bulb, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: no limit in the code; the tests cover SI: -100 to 200; IP: -148 to 392.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Volume of dry air. Unit: m3/kg (IP: ft3/lb).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< pressure >>> is 0 or below, C<<< t_dry_bulb >>> is at or below -273.15, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(dry_air_volume_si);
  printf "si: %.6g\n", dry_air_volume_si(25, 101_325);

=head2 hum_ratio_from_enthalpy_and_t_dry_bulb_si

Tells you the humidity ratio when you know the heat content and the air temperature. Use it to undo a moist-air enthalpy calculation.

This form takes SI units (double precision).

  my $result = Math::RiceMath::Psychro::hum_ratio_from_enthalpy_and_t_dry_bulb_si($enthalpy, $t_dry_bulb);

Inputs, in call order:

=over 4

=item C<enthalpy>

Enthalpy of the moist air (heat content) per kg of dry air. Unit: J/kg (IP: Btu/lb). Limits: no limit in the code; tested: -60000 to 2400000 J/kg, -15 to 1010 Btu/lb.

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: no limit in the code; the tests cover SI: -100 to 200; IP: -148 to 392.

=back

A number. Humidity ratio. Unit: kg/kg (IP: lb/lb).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< t_dry_bulb >>> is so low (below about -1344) that the latent term is not positive, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(hum_ratio_from_enthalpy_and_t_dry_bulb_si);
  printf "si: %.6g\n", hum_ratio_from_enthalpy_and_t_dry_bulb_si(50_000, 25);

=head2 hum_ratio_from_rel_hum_si

Tells you how many kg of water the air holds for each kg of dry air, when you know the temperature, the relative humidity and the pressure. Use it when a sensor gives relative humidity.

This form takes SI units (double precision).

  my $result = Math::RiceMath::Psychro::hum_ratio_from_rel_hum_si($t_dry_bulb, $rel_hum, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<rel_hum>

Relative humidity, as a fraction (0.5 means 50 %). Unit: none. Limits: 0 to 1.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Humidity ratio. Unit: kg/kg (IP: lb/lb).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

An input is outside its allowed range. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

The vapour pressure is not below C<<< pressure >>>. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=back

Example:

  use Math::RiceMath::Psychro qw(hum_ratio_from_rel_hum_si);
  printf "si: %.6g\n", hum_ratio_from_rel_hum_si(25, 0.5, 101_325);

=head2 hum_ratio_from_specific_hum_si

Changes a specific humidity into a humidity ratio. Use it when your data counts water per kg of moist air.

This form takes SI units (double precision).

  my $result = Math::RiceMath::Psychro::hum_ratio_from_specific_hum_si($specific_hum);

Inputs, in call order:

=over 4

=item C<specific_hum>

Specific humidity (kg of water per kg of moist air). Unit: kg/kg (IP: lb/lb). Limits: 0 or more and below 1.

=back

A number. Humidity ratio. Unit: kg/kg (IP: lb/lb).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< specific_hum >>> is below 0, or is 1 or above. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(hum_ratio_from_specific_hum_si);
  printf "si: %.6g\n", hum_ratio_from_specific_hum_si(0.0099);

=head2 hum_ratio_from_t_dew_point_si

Tells you the humidity ratio of the air when you know its dew point and the pressure. Use it when a dew-point sensor is your source.

This form takes SI units (double precision).

  my $result = Math::RiceMath::Psychro::hum_ratio_from_t_dew_point_si($t_dew_point, $pressure);

Inputs, in call order:

=over 4

=item C<t_dew_point>

Dew-point temperature (the temperature at which the air starts to drop water). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Humidity ratio. Unit: kg/kg (IP: lb/lb).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< t_dew_point >>> is outside -100 to 200 or C<<< pressure >>> is 0 or below. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

The saturation pressure at the dew point is not below C<<< pressure >>>. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=back

Example:

  use Math::RiceMath::Psychro qw(hum_ratio_from_t_dew_point_si);
  printf "si: %.6g\n", hum_ratio_from_t_dew_point_si(14, 101_325);

=head2 hum_ratio_from_t_wet_bulb_si

Tells you the humidity ratio when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

This form takes SI units (double precision).

  my $result = Math::RiceMath::Psychro::hum_ratio_from_t_wet_bulb_si($t_dry_bulb, $t_wet_bulb, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: no limit in the code; the tests cover SI: -100 to 200; IP: -148 to 392.

=item C<t_wet_bulb>

Wet-bulb temperature (what a thermometer with a wet cloth on its tip shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392, and not above the dry-bulb temperature.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Humidity ratio. Unit: kg/kg (IP: lb/lb).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< t_wet_bulb >>> is outside -100 to 200, C<<< pressure >>> is 0 or below, or an extreme C<<< t_dry_bulb >>> makes the equation undefined. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

C<<< t_wet_bulb >>> is above C<<< t_dry_bulb >>>, or the saturation pressure at the wet bulb is not below C<<< pressure >>>. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=back

Example:

  use Math::RiceMath::Psychro qw(hum_ratio_from_t_wet_bulb_si);
  printf "si: %.6g\n", hum_ratio_from_t_wet_bulb_si(25, 18, 101_325);

=head2 hum_ratio_from_vap_pres_si

Tells you how many kg of water the air holds for each kg of dry air, when you know the vapour pressure. Use it to move from a pressure view to a mass view.

This form takes SI units (double precision).

  my $result = Math::RiceMath::Psychro::hum_ratio_from_vap_pres_si($vap_pres, $pressure);

Inputs, in call order:

=over 4

=item C<vap_pres>

Partial pressure of the water vapour in the air. Unit: Pa (IP: psi). Limits: 0 or more.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Humidity ratio. Unit: kg/kg (IP: lb/lb).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< vap_pres >>> is negative, C<<< pressure >>> is 0 or below, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

C<<< vap_pres >>> is not below C<<< pressure >>>. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=back

Example:

  use Math::RiceMath::Psychro qw(hum_ratio_from_vap_pres_si);
  printf "si: %.6g\n", hum_ratio_from_vap_pres_si(1600, 101_325);

=head2 moist_air_density_si

Tells you the mass of 1 m3 of moist air, water included. Use it to turn an air flow in volume into a flow in mass.

This form takes SI units (double precision).

  my $result = Math::RiceMath::Psychro::moist_air_density_si($t_dry_bulb, $hum_ratio, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: no limit in the code; the tests cover SI: -100 to 200; IP: -148 to 392.

=item C<hum_ratio>

Humidity ratio (kg of water per kg of dry air). Unit: kg/kg (IP: lb/lb). Limits: 0 or more.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Density of moist air. Unit: kg/m3 (IP: lb/ft3).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< hum_ratio >>> is negative, C<<< pressure >>> is 0 or below, C<<< t_dry_bulb >>> is at or below -273.15, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(moist_air_density_si);
  printf "si: %.6g\n", moist_air_density_si(25, 0.01, 101_325);

=head2 moist_air_enthalpy_si

Tells you the heat content of moist air, for each kg of dry air in it. Use it to size heating, cooling and drying.

This form takes SI units (double precision).

  my $result = Math::RiceMath::Psychro::moist_air_enthalpy_si($t_dry_bulb, $hum_ratio);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: no limit in the code; the tests cover SI: -100 to 200; IP: -148 to 392.

=item C<hum_ratio>

Humidity ratio (kg of water per kg of dry air). Unit: kg/kg (IP: lb/lb). Limits: 0 or more.

=back

A number. Enthalpy of moist air per kg of dry air. Unit: J/kg (IP: Btu/lb).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< hum_ratio >>> is negative or the result overflows. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(moist_air_enthalpy_si);
  printf "si: %.6g\n", moist_air_enthalpy_si(25, 0.01);

=head2 moist_air_volume_si

Tells you how much space moist air takes, for each kg of dry air in it. Use it to size fans and ducts.

This form takes SI units (double precision).

  my $result = Math::RiceMath::Psychro::moist_air_volume_si($t_dry_bulb, $hum_ratio, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: no limit in the code; the tests cover SI: -100 to 200; IP: -148 to 392.

=item C<hum_ratio>

Humidity ratio (kg of water per kg of dry air). Unit: kg/kg (IP: lb/lb). Limits: 0 or more.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Volume of moist air per kg of dry air. Unit: m3/kg (IP: ft3/lb).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< hum_ratio >>> is negative, C<<< pressure >>> is 0 or below, C<<< t_dry_bulb >>> is at or below absolute zero, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(moist_air_volume_si);
  printf "si: %.6g\n", moist_air_volume_si(25, 0.01, 101_325);

=head2 rel_hum_from_hum_ratio_si

Tells you the relative humidity when you know how much water the air holds by mass. Use it to show a humidity that people know.

This form takes SI units (double precision).

  my $result = Math::RiceMath::Psychro::rel_hum_from_hum_ratio_si($t_dry_bulb, $hum_ratio, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<hum_ratio>

Humidity ratio (kg of water per kg of dry air). Unit: kg/kg (IP: lb/lb). Limits: 0 or more.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Relative humidity, as a fraction. Unit: none.

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< hum_ratio >>> is negative, C<<< pressure >>> is 0 or below, C<<< t_dry_bulb >>> is outside -100 to 200, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(rel_hum_from_hum_ratio_si);
  printf "si: %.6g\n", rel_hum_from_hum_ratio_si(25, 0.01, 101_325);

=head2 rel_hum_from_t_dew_point_si

Tells you the relative humidity when you know the air temperature and the dew point. Use it to turn a dew-point reading into a humidity that people know.

This form takes SI units (double precision).

  my $result = Math::RiceMath::Psychro::rel_hum_from_t_dew_point_si($t_dry_bulb, $t_dew_point);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<t_dew_point>

Dew-point temperature (the temperature at which the air starts to drop water). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392, and not above the dry-bulb temperature.

=back

A number. Relative humidity, as a fraction. Unit: none.

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

A temperature is outside -100 to 200. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

C<<< t_dew_point >>> is above C<<< t_dry_bulb >>>. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=back

Example:

  use Math::RiceMath::Psychro qw(rel_hum_from_t_dew_point_si);
  printf "si: %.6g\n", rel_hum_from_t_dew_point_si(25, 14);

=head2 rel_hum_from_t_wet_bulb_si

Tells you the relative humidity when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it with a wet-bulb thermometer.

This form takes SI units (double precision).

  my $result = Math::RiceMath::Psychro::rel_hum_from_t_wet_bulb_si($t_dry_bulb, $t_wet_bulb, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<t_wet_bulb>

Wet-bulb temperature (what a thermometer with a wet cloth on its tip shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392, and not above the dry-bulb temperature.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Relative humidity, as a fraction. Unit: none.

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

A temperature is outside -100 to 200 or C<<< pressure >>> is 0 or below. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

C<<< t_wet_bulb >>> is above C<<< t_dry_bulb >>>, or the saturation pressure at the wet bulb is not below C<<< pressure >>>. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=back

Example:

  use Math::RiceMath::Psychro qw(rel_hum_from_t_wet_bulb_si);
  printf "si: %.6g\n", rel_hum_from_t_wet_bulb_si(25, 18, 101_325);

=head2 rel_hum_from_vap_pres_si

Tells you how full of water the air is, as a fraction, when you know the vapour pressure. Use it to show a humidity that people know.

This form takes SI units (double precision).

  my $result = Math::RiceMath::Psychro::rel_hum_from_vap_pres_si($t_dry_bulb, $vap_pres);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<vap_pres>

Partial pressure of the water vapour in the air. Unit: Pa (IP: psi). Limits: 0 or more.

=back

A number. Relative humidity, as a fraction. Unit: none.

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< vap_pres >>> is negative, C<<< t_dry_bulb >>> is outside -100 to 200, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(rel_hum_from_vap_pres_si);
  printf "si: %.6g\n", rel_hum_from_vap_pres_si(25, 1600);

=head2 sat_air_enthalpy_si

Tells you the heat content of air that is full of water, at a given temperature and pressure. Use it for cooling-coil and drying work.

This form takes SI units (double precision).

  my $result = Math::RiceMath::Psychro::sat_air_enthalpy_si($t_dry_bulb, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Enthalpy of saturated air per kg of dry air. Unit: J/kg (IP: Btu/lb).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

An input is outside its allowed range. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

The saturation pressure is not below C<<< pressure >>>. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=back

Example:

  use Math::RiceMath::Psychro qw(sat_air_enthalpy_si);
  printf "si: %.6g\n", sat_air_enthalpy_si(25, 101_325);

=head2 sat_hum_ratio_si

Tells you the most water that air can carry, in kg per kg of dry air, at a given temperature and pressure. Use it to know when air is full.

This form takes SI units (double precision).

  my $result = Math::RiceMath::Psychro::sat_hum_ratio_si($t_dry_bulb, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Humidity ratio of saturated air. Unit: kg/kg (IP: lb/lb).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

An input is outside its allowed range. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

The saturation pressure is not below C<<< pressure >>>. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=back

Example:

  use Math::RiceMath::Psychro qw(sat_hum_ratio_si);
  printf "si: %.6g\n", sat_hum_ratio_si(25, 101_325);

=head2 sat_vap_pres_si

Tells you the most water vapour that air can hold at a given temperature, written as a pressure. Use it as the base of most humidity work.

This form takes SI units (double precision).

  my $result = Math::RiceMath::Psychro::sat_vap_pres_si($t_dry_bulb);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=back

A number. Saturation vapour pressure. Unit: Pa (IP: psi).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< t_dry_bulb >>> is outside -100 to 200. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(sat_vap_pres_si);
  printf "si: %.6g\n", sat_vap_pres_si(25);

=head2 sea_level_pressure_si

Tells you what the pressure would be at sea level, when you know the pressure at your height. Use it to compare readings from places at different heights.

This form takes SI units (double precision).

  my $result = Math::RiceMath::Psychro::sea_level_pressure_si($station_pressure, $altitude, $t_dry_bulb);

Inputs, in call order:

=over 4

=item C<station_pressure>

Pressure that a barometer shows at the station. Unit: Pa (IP: psi). Limits: SI: no limit in the code; the tests cover 30000 to 110000.

=item C<altitude>

Height above sea level. Unit: m (IP: ft). Limits: no limit in the code; tested: -500 to 10000 m, -1000 to 30000 ft.

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: no limit in the code; the tests cover SI: -100 to 200; IP: -148 to 392.

=back

A number. Pressure reduced to sea level. Unit: Pa (IP: psi).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

The mean temperature of the air column, found from C<<< t_dry_bulb >>> and C<<< altitude >>>, is at or below absolute zero, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(sea_level_pressure_si);
  printf "si: %.6g\n", sea_level_pressure_si(95_000, 1000, 25);

=head2 specific_hum_from_hum_ratio_si

Changes a humidity ratio into a specific humidity. The first counts water per kg of dry air. The second counts water per kg of moist air.

This form takes SI units (double precision).

  my $result = Math::RiceMath::Psychro::specific_hum_from_hum_ratio_si($hum_ratio);

Inputs, in call order:

=over 4

=item C<hum_ratio>

Humidity ratio (kg of water per kg of dry air). Unit: kg/kg (IP: lb/lb). Limits: 0 or more.

=back

A number. Specific humidity. Unit: kg/kg (IP: lb/lb).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< hum_ratio >>> is negative. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(specific_hum_from_hum_ratio_si);
  printf "si: %.6g\n", specific_hum_from_hum_ratio_si(0.01);

=head2 standard_atm_pressure_si

Tells you the air pressure of a standard atmosphere at a height above sea level. Use it when you have no barometer reading.

This form takes SI units (double precision).

  my $result = Math::RiceMath::Psychro::standard_atm_pressure_si($altitude);

Inputs, in call order:

=over 4

=item C<altitude>

Height above sea level. Unit: m (IP: ft). Limits: no limit in the code; tested: -500 to 10000 m, -1000 to 30000 ft.

=back

A number. Pressure of the standard atmosphere. Unit: Pa (IP: psi).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< altitude >>> is so high that the base of the formula is negative, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(standard_atm_pressure_si);
  printf "si: %.6g\n", standard_atm_pressure_si(1000);

=head2 standard_atm_temperature_si

Tells you the air temperature of a standard atmosphere at a height above sea level. Use it as a default when you have no measured temperature.

This form takes SI units (double precision).

  my $result = Math::RiceMath::Psychro::standard_atm_temperature_si($altitude);

Inputs, in call order:

=over 4

=item C<altitude>

Height above sea level. Unit: m (IP: ft). Limits: no limit in the code; tested: -500 to 10000 m, -1000 to 30000 ft.

=back

A number. Temperature of the standard atmosphere. Unit: degC (IP: degF).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=back

Example:

  use Math::RiceMath::Psychro qw(standard_atm_temperature_si);
  printf "si: %.6g\n", standard_atm_temperature_si(1000);

=head2 station_pressure_si

Tells you the pressure that a barometer shows at your height, when you know the sea-level pressure of a weather report. It is the reverse of C<<< sea_level_pressure >>>.

This form takes SI units (double precision).

  my $result = Math::RiceMath::Psychro::station_pressure_si($sea_level_pressure, $altitude, $t_dry_bulb);

Inputs, in call order:

=over 4

=item C<sea_level_pressure>

Pressure reduced to sea level. Unit: Pa (IP: psi). Limits: SI: no limit in the code; the tests cover 30000 to 110000.

=item C<altitude>

Height above sea level. Unit: m (IP: ft). Limits: no limit in the code; tested: -500 to 10000 m, -1000 to 30000 ft.

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: no limit in the code; the tests cover SI: -100 to 200; IP: -148 to 392.

=back

A number. Pressure at the station. Unit: Pa (IP: psi).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

The mean temperature of the air column, found from C<<< t_dry_bulb >>> and C<<< altitude >>>, is at or below absolute zero, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(station_pressure_si);
  printf "si: %.6g\n", station_pressure_si(101_325, 1000, 25);

=head2 t_dew_point_from_hum_ratio_si

Tells you the dew point when you know how much water the air holds by mass. Use it when your data is a humidity ratio.

This form takes SI units (double precision).

  my $result = Math::RiceMath::Psychro::t_dew_point_from_hum_ratio_si($t_dry_bulb, $hum_ratio, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<hum_ratio>

Humidity ratio (kg of water per kg of dry air). Unit: kg/kg (IP: lb/lb). Limits: 0 or more.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Dew-point temperature. Unit: degC (IP: degF).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< hum_ratio >>> is negative, C<<< pressure >>> is 0 or below, C<<< t_dry_bulb >>> is outside -100 to 200, or the vapour pressure has no dew point in -100 to 200. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::NoConvergence>

The search for the answer does not reach its aim. The search always ends, so this error is very rare. Fix: Check the inputs. Report the values on the issues page.

=back

Example:

  use Math::RiceMath::Psychro qw(t_dew_point_from_hum_ratio_si);
  printf "si: %.6g\n", t_dew_point_from_hum_ratio_si(25, 0.01, 101_325);

=head2 t_dew_point_from_rel_hum_si

Tells you the temperature at which the air starts to drop water, when you know the temperature and the relative humidity. Use it to check if a wall or a pipe will get wet.

This form takes SI units (double precision).

  my $result = Math::RiceMath::Psychro::t_dew_point_from_rel_hum_si($t_dry_bulb, $rel_hum);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<rel_hum>

Relative humidity, as a fraction (0.5 means 50 %). Unit: none. Limits: 0 to 1.

=back

A number. Dew-point temperature. Unit: degC (IP: degF).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< t_dry_bulb >>> or C<<< rel_hum >>> is outside its range, or C<<< rel_hum >>> gives a vapour pressure below saturation at -100 degC. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::NoConvergence>

The search for the answer does not reach its aim. The search always ends, so this error is very rare. Fix: Check the inputs. Report the values on the issues page.

=back

Example:

  use Math::RiceMath::Psychro qw(t_dew_point_from_rel_hum_si);
  printf "si: %.6g\n", t_dew_point_from_rel_hum_si(25, 0.5);

=head2 t_dew_point_from_t_wet_bulb_si

Tells you the dew point when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

This form takes SI units (double precision).

  my $result = Math::RiceMath::Psychro::t_dew_point_from_t_wet_bulb_si($t_dry_bulb, $t_wet_bulb, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<t_wet_bulb>

Wet-bulb temperature (what a thermometer with a wet cloth on its tip shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392, and not above the dry-bulb temperature.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Dew-point temperature. Unit: degC (IP: degF).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

A temperature that the calculation needs is outside -100 to 200 degC, or C<<< pressure >>> is 0 or below. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

C<<< t_wet_bulb >>> is above C<<< t_dry_bulb >>>, or C<<< pressure >>> is not above the saturation pressure that the calculation needs. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=item C<Math::RiceMath::Psychro::Error::NoConvergence>

The search for the answer does not reach its aim. The search always ends, so this error is very rare. Fix: Check the inputs. Report the values on the issues page.

=back

Example:

  use Math::RiceMath::Psychro qw(t_dew_point_from_t_wet_bulb_si);
  printf "si: %.6g\n", t_dew_point_from_t_wet_bulb_si(25, 18, 101_325);

=head2 t_dew_point_from_vap_pres_si

Tells you the dew point when you know the vapour pressure. Use it when your data is a pressure of water vapour.

This form takes SI units (double precision).

  my $result = Math::RiceMath::Psychro::t_dew_point_from_vap_pres_si($t_dry_bulb, $vap_pres);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<vap_pres>

Partial pressure of the water vapour in the air. Unit: Pa (IP: psi). Limits: SI: 0.0014051 to 1555074.

=back

A number. Dew-point temperature. Unit: degC (IP: degF).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< vap_pres >>> or C<<< t_dry_bulb >>> is outside its range. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::NoConvergence>

The search for the answer does not reach its aim. The search always ends, so this error is very rare. Fix: Check the inputs. Report the values on the issues page.

=back

Example:

  use Math::RiceMath::Psychro qw(t_dew_point_from_vap_pres_si);
  printf "si: %.6g\n", t_dew_point_from_vap_pres_si(25, 1600);

=head2 t_dry_bulb_from_enthalpy_and_hum_ratio_si

Tells you the air temperature when you know the heat content and the humidity ratio. Use it to undo a moist-air enthalpy calculation.

This form takes SI units (double precision).

  my $result = Math::RiceMath::Psychro::t_dry_bulb_from_enthalpy_and_hum_ratio_si($enthalpy, $hum_ratio);

Inputs, in call order:

=over 4

=item C<enthalpy>

Enthalpy of the moist air (heat content) per kg of dry air. Unit: J/kg (IP: Btu/lb). Limits: no limit in the code; tested: -60000 to 2400000 J/kg, -15 to 1010 Btu/lb.

=item C<hum_ratio>

Humidity ratio (kg of water per kg of dry air). Unit: kg/kg (IP: lb/lb). Limits: 0 or more.

=back

A number. Dry-bulb temperature. Unit: degC (IP: degF).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< hum_ratio >>> is negative or the result is not finite. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(t_dry_bulb_from_enthalpy_and_hum_ratio_si);
  printf "si: %.6g\n", t_dry_bulb_from_enthalpy_and_hum_ratio_si(50_000, 0.01);

=head2 t_dry_bulb_from_moist_air_volume_and_hum_ratio_si

Tells you the air temperature when you know the volume of the air and the humidity ratio. Use it to undo a moist-air volume calculation.

This form takes SI units (double precision).

  my $result = Math::RiceMath::Psychro::t_dry_bulb_from_moist_air_volume_and_hum_ratio_si($volume, $hum_ratio, $pressure);

Inputs, in call order:

=over 4

=item C<volume>

Volume of the moist air per kg of dry air. Unit: m3/kg (IP: ft3/lb). Limits: SI: no limit in the code; the tests cover 0.5 to 1.5.

=item C<hum_ratio>

Humidity ratio (kg of water per kg of dry air). Unit: kg/kg (IP: lb/lb). Limits: 0 or more.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Dry-bulb temperature. Unit: degC (IP: degF).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< hum_ratio >>> is negative, C<<< pressure >>> is 0 or below, or the result is not finite. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(t_dry_bulb_from_moist_air_volume_and_hum_ratio_si);
  printf "si: %.6g\n", t_dry_bulb_from_moist_air_volume_and_hum_ratio_si(0.86, 0.01, 101_325);

=head2 t_wet_bulb_from_hum_ratio_si

Tells you what a wet-bulb thermometer would show, when you know how much water the air holds by mass. Use it when your data is a humidity ratio.

This form takes SI units (double precision).

  my $result = Math::RiceMath::Psychro::t_wet_bulb_from_hum_ratio_si($t_dry_bulb, $hum_ratio, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<hum_ratio>

Humidity ratio (kg of water per kg of dry air). Unit: kg/kg (IP: lb/lb). Limits: 0 or more.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Wet-bulb temperature. Unit: degC (IP: degF).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< hum_ratio >>> is negative, C<<< pressure >>> is 0 or below, a temperature that the solver needs is outside -100 to 200 degC, or the vapour pressure has no dew point in that range. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::NoConvergence>

The search for the answer does not reach its aim. The search always ends, so this error is very rare. Fix: Check the inputs. Report the values on the issues page.

=back

Example:

  use Math::RiceMath::Psychro qw(t_wet_bulb_from_hum_ratio_si);
  printf "si: %.6g\n", t_wet_bulb_from_hum_ratio_si(25, 0.01, 101_325);

=head2 t_wet_bulb_from_rel_hum_si

Tells you what a wet-bulb thermometer would show, when you know the temperature, the relative humidity and the pressure. Use it for cooling and heat-stress work.

This form takes SI units (double precision).

  my $result = Math::RiceMath::Psychro::t_wet_bulb_from_rel_hum_si($t_dry_bulb, $rel_hum, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<rel_hum>

Relative humidity, as a fraction (0.5 means 50 %). Unit: none. Limits: 0 to 1.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Wet-bulb temperature. Unit: degC (IP: degF).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< t_dry_bulb >>> or C<<< rel_hum >>> is outside its range, C<<< pressure >>> is 0 or below, or the solver needs a temperature outside -100 to 200 degC. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

The vapour pressure is not below C<<< pressure >>>. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=item C<Math::RiceMath::Psychro::Error::NoConvergence>

The search for the answer does not reach its aim. The search always ends, so this error is very rare. Fix: Check the inputs. Report the values on the issues page.

=back

Example:

  use Math::RiceMath::Psychro qw(t_wet_bulb_from_rel_hum_si);
  printf "si: %.6g\n", t_wet_bulb_from_rel_hum_si(25, 0.5, 101_325);

=head2 t_wet_bulb_from_t_dew_point_si

Tells you what a wet-bulb thermometer would show, when you know the dew point. Use it when a dew-point sensor is your source.

This form takes SI units (double precision).

  my $result = Math::RiceMath::Psychro::t_wet_bulb_from_t_dew_point_si($t_dry_bulb, $t_dew_point, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<t_dew_point>

Dew-point temperature (the temperature at which the air starts to drop water). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392, and not above the dry-bulb temperature.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Wet-bulb temperature. Unit: degC (IP: degF).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

A temperature that the calculation needs is outside -100 to 200 degC, or C<<< pressure >>> is 0 or below. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

C<<< t_dew_point >>> is above C<<< t_dry_bulb >>>, or C<<< pressure >>> is not above the saturation pressure that the calculation needs. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=item C<Math::RiceMath::Psychro::Error::NoConvergence>

The search for the answer does not reach its aim. The search always ends, so this error is very rare. Fix: Check the inputs. Report the values on the issues page.

=back

Example:

  use Math::RiceMath::Psychro qw(t_wet_bulb_from_t_dew_point_si);
  printf "si: %.6g\n", t_wet_bulb_from_t_dew_point_si(25, 14, 101_325);

=head2 vap_pres_from_hum_ratio_si

Tells you the vapour pressure of the air when you know the humidity ratio and the air pressure. Use it to move from a mass view to a pressure view of the water.

This form takes SI units (double precision).

  my $result = Math::RiceMath::Psychro::vap_pres_from_hum_ratio_si($hum_ratio, $pressure);

Inputs, in call order:

=over 4

=item C<hum_ratio>

Humidity ratio (kg of water per kg of dry air). Unit: kg/kg (IP: lb/lb). Limits: 0 or more.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Vapour pressure. Unit: Pa (IP: psi).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< hum_ratio >>> is negative or C<<< pressure >>> is 0 or below. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(vap_pres_from_hum_ratio_si);
  printf "si: %.6g\n", vap_pres_from_hum_ratio_si(0.01, 101_325);

=head2 vap_pres_from_rel_hum_si

Tells you how much water vapour the air holds, as a pressure, when you know the temperature and the relative humidity. Use it when a sensor gives relative humidity.

This form takes SI units (double precision).

  my $result = Math::RiceMath::Psychro::vap_pres_from_rel_hum_si($t_dry_bulb, $rel_hum);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<rel_hum>

Relative humidity, as a fraction (0.5 means 50 %). Unit: none. Limits: 0 to 1.

=back

A number. Vapour pressure. Unit: Pa (IP: psi).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< t_dry_bulb >>> or C<<< rel_hum >>> is outside its range. A common cause is 50 for 50 %. Pass 0.5. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(vap_pres_from_rel_hum_si);
  printf "si: %.6g\n", vap_pres_from_rel_hum_si(25, 0.5);

=head2 vap_pres_from_t_dew_point_si

Tells you how much water vapour the air holds when you know its dew point. Use it when a dew-point sensor is your source.

This form takes SI units (double precision).

  my $result = Math::RiceMath::Psychro::vap_pres_from_t_dew_point_si($t_dew_point);

Inputs, in call order:

=over 4

=item C<t_dew_point>

Dew-point temperature (the temperature at which the air starts to drop water). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=back

A number. Vapour pressure. Unit: Pa (IP: psi).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< t_dew_point >>> is outside -100 to 200. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(vap_pres_from_t_dew_point_si);
  printf "si: %.6g\n", vap_pres_from_t_dew_point_si(14);

=head2 vapor_pressure_deficit_si

Tells you how much more water vapour the air could still take. Use it for plants, drying and other work where dryness of the air matters.

This form takes SI units (double precision).

  my $result = Math::RiceMath::Psychro::vapor_pressure_deficit_si($t_dry_bulb, $hum_ratio, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<hum_ratio>

Humidity ratio (kg of water per kg of dry air). Unit: kg/kg (IP: lb/lb). Limits: 0 or more.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Vapour pressure deficit. Unit: Pa (IP: psi).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< t_dry_bulb >>> is outside its range, C<<< hum_ratio >>> is negative, or C<<< pressure >>> is 0 or below. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(vapor_pressure_deficit_si);
  printf "si: %.6g\n", vapor_pressure_deficit_si(25, 0.01, 101_325);

=head2 t_celsius_from_t_kelvin_si

Changes a temperature from kelvin to degrees Celsius. Use it to show an absolute temperature in a common scale.

This form takes SI units (double precision).

  my $result = Math::RiceMath::Psychro::t_celsius_from_t_kelvin_si($t_kelvin);

Inputs, in call order:

=over 4

=item C<t_kelvin>

Temperature in kelvin. Unit: K. Limits: no limit in the code; the tests cover 173.15 to 473.15.

=back

A number. Temperature in degrees Celsius. Unit: degC.

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=back

Example:

  use Math::RiceMath::Psychro qw(t_celsius_from_t_kelvin_si);
  printf "si: %.6g\n", t_celsius_from_t_kelvin_si(298.15);

=head2 t_kelvin_from_t_celsius_si

Changes a temperature from degrees Celsius to kelvin. Use it when a formula needs absolute temperature.

This form takes SI units (double precision).

  my $result = Math::RiceMath::Psychro::t_kelvin_from_t_celsius_si($t_celsius);

Inputs, in call order:

=over 4

=item C<t_celsius>

Temperature in degrees Celsius. Unit: degC. Limits: no limit in the code; the tests cover -100 to 200.

=back

A number. Temperature in kelvin. Unit: K.

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=back

Example:

  use Math::RiceMath::Psychro qw(t_kelvin_from_t_celsius_si);
  printf "si: %.6g\n", t_kelvin_from_t_celsius_si(25);

=head2 calc_from_rel_hum_ip32

Gives you the whole moist-air state in one call, when you know the temperature, the relative humidity and the pressure. Use it when you need many properties at once.

This form takes IP units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::calc_from_rel_hum_ip32($t_dry_bulb, $rel_hum, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<rel_hum>

Relative humidity, as a fraction (0.5 means 50 %). Unit: none. Limits: 0 to 1.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A hash reference with these fields. All fields are numbers. It does not contain C<<< rel_hum >>>, because you gave that value.

Fields of the hash reference:

=over 4

=item C<hum_ratio>

Unit: kg/kg (IP: lb/lb).

=item C<t_wet_bulb>

Unit: degC (IP: degF).

=item C<t_dew_point>

Unit: degC (IP: degF).

=item C<vap_pres>

Unit: Pa (IP: psi).

=item C<moist_air_enthalpy>

Unit: J/kg (IP: Btu/lb).

=item C<moist_air_volume>

Unit: m3/kg (IP: ft3/lb).

=item C<degree_of_saturation>

Unit: none.

=back

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

An input is outside its range, or the dew point of the state is below -100. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

The vapour pressure is not below C<<< pressure >>>. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=item C<Math::RiceMath::Psychro::Error::NoConvergence>

The search for the answer does not reach its aim. The search always ends, so this error is very rare. Fix: Check the inputs. Report the values on the issues page.

=back

Example:

  use Math::RiceMath::Psychro qw(calc_from_rel_hum_ip32);
  my $result = calc_from_rel_hum_ip32($t_dry_bulb, $rel_hum, $pressure);

=head2 calc_from_t_dew_point_ip32

Gives you the whole moist-air state in one call, when you know the temperature, the dew point and the pressure. Use it when you need many properties at once.

This form takes IP units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::calc_from_t_dew_point_ip32($t_dry_bulb, $t_dew_point, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<t_dew_point>

Dew-point temperature (the temperature at which the air starts to drop water). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392, and not above the dry-bulb temperature.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A hash reference with these fields. All fields are numbers. It does not contain C<<< t_dew_point >>>, because you gave that value.

Fields of the hash reference:

=over 4

=item C<hum_ratio>

Unit: kg/kg (IP: lb/lb).

=item C<t_wet_bulb>

Unit: degC (IP: degF).

=item C<rel_hum>

Unit: none.

=item C<vap_pres>

Unit: Pa (IP: psi).

=item C<moist_air_enthalpy>

Unit: J/kg (IP: Btu/lb).

=item C<moist_air_volume>

Unit: m3/kg (IP: ft3/lb).

=item C<degree_of_saturation>

Unit: none.

=back

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

A temperature is outside -100 to 200, or C<<< pressure >>> is 0 or below. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

C<<< t_dew_point >>> is above C<<< t_dry_bulb >>>, or the saturation pressure at the dew point is not below C<<< pressure >>>. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=item C<Math::RiceMath::Psychro::Error::NoConvergence>

The search for the answer does not reach its aim. The search always ends, so this error is very rare. Fix: Check the inputs. Report the values on the issues page.

=back

Example:

  use Math::RiceMath::Psychro qw(calc_from_t_dew_point_ip32);
  my $result = calc_from_t_dew_point_ip32($t_dry_bulb, $t_dew_point, $pressure);

=head2 calc_from_t_wet_bulb_ip32

Gives you the whole moist-air state in one call, when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you need many properties at once.

This form takes IP units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::calc_from_t_wet_bulb_ip32($t_dry_bulb, $t_wet_bulb, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<t_wet_bulb>

Wet-bulb temperature (what a thermometer with a wet cloth on its tip shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392, and not above the dry-bulb temperature.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A hash reference with these fields. All fields are numbers. It does not contain C<<< t_wet_bulb >>>, because you gave that value.

Fields of the hash reference:

=over 4

=item C<hum_ratio>

Unit: kg/kg (IP: lb/lb).

=item C<t_dew_point>

Unit: degC (IP: degF).

=item C<rel_hum>

Unit: none.

=item C<vap_pres>

Unit: Pa (IP: psi).

=item C<moist_air_enthalpy>

Unit: J/kg (IP: Btu/lb).

=item C<moist_air_volume>

Unit: m3/kg (IP: ft3/lb).

=item C<degree_of_saturation>

Unit: none.

=back

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

A temperature is outside -100 to 200, C<<< pressure >>> is 0 or below, or the dew point of the state is below -100. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

C<<< t_wet_bulb >>> is above C<<< t_dry_bulb >>>, or a saturation or vapour pressure is not below C<<< pressure >>>. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=item C<Math::RiceMath::Psychro::Error::NoConvergence>

The search for the answer does not reach its aim. The search always ends, so this error is very rare. Fix: Check the inputs. Report the values on the issues page.

=back

Example:

  use Math::RiceMath::Psychro qw(calc_from_t_wet_bulb_ip32);
  my $result = calc_from_t_wet_bulb_ip32($t_dry_bulb, $t_wet_bulb, $pressure);

=head2 degree_of_saturation_ip32

Tells you how full of water the air is, compared with full air at the same temperature and pressure. The answer is 0 for dry air and 1 for full air.

This form takes IP units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::degree_of_saturation_ip32($t_dry_bulb, $hum_ratio, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<hum_ratio>

Humidity ratio (kg of water per kg of dry air). Unit: kg/kg (IP: lb/lb). Limits: 0 or more.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Degree of saturation. Unit: none.

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< t_dry_bulb >>> is outside -100 to 200, C<<< hum_ratio >>> is negative, C<<< pressure >>> is 0 or below, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

The saturation pressure at C<<< t_dry_bulb >>> is not below C<<< pressure >>>. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=back

Example:

  use Math::RiceMath::Psychro qw(degree_of_saturation_ip32);
  my $result = degree_of_saturation_ip32($t_dry_bulb, $hum_ratio, $pressure);

=head2 dry_air_density_ip32

Tells you the mass of 1 m3 of dry air, at a temperature and a pressure. Use it to turn an air flow in volume into a flow in mass.

This form takes IP units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::dry_air_density_ip32($t_dry_bulb, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: no limit in the code; the tests cover SI: -100 to 200; IP: -148 to 392.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Density of dry air. Unit: kg/m3 (IP: lb/ft3).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< pressure >>> is 0 or below, C<<< t_dry_bulb >>> is at or below -273.15, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(dry_air_density_ip32);
  my $result = dry_air_density_ip32($t_dry_bulb, $pressure);

=head2 dry_air_enthalpy_ip32

Tells you the heat content of 1 kg of dry air at a temperature. Use it to size heating or cooling.

This form takes IP units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::dry_air_enthalpy_ip32($t_dry_bulb);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: no limit in the code; the tests cover SI: -100 to 200; IP: -148 to 392.

=back

A number. Enthalpy of dry air. Unit: J/kg (IP: Btu/lb).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

The result overflows. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(dry_air_enthalpy_ip32);
  my $result = dry_air_enthalpy_ip32($t_dry_bulb);

=head2 dry_air_volume_ip32

Tells you how much space 1 kg of dry air takes, at a temperature and a pressure. Use it to size fans and ducts.

This form takes IP units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::dry_air_volume_ip32($t_dry_bulb, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: no limit in the code; the tests cover SI: -100 to 200; IP: -148 to 392.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Volume of dry air. Unit: m3/kg (IP: ft3/lb).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< pressure >>> is 0 or below, C<<< t_dry_bulb >>> is at or below -273.15, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(dry_air_volume_ip32);
  my $result = dry_air_volume_ip32($t_dry_bulb, $pressure);

=head2 hum_ratio_from_enthalpy_and_t_dry_bulb_ip32

Tells you the humidity ratio when you know the heat content and the air temperature. Use it to undo a moist-air enthalpy calculation.

This form takes IP units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::hum_ratio_from_enthalpy_and_t_dry_bulb_ip32($enthalpy, $t_dry_bulb);

Inputs, in call order:

=over 4

=item C<enthalpy>

Enthalpy of the moist air (heat content) per kg of dry air. Unit: J/kg (IP: Btu/lb). Limits: no limit in the code; tested: -60000 to 2400000 J/kg, -15 to 1010 Btu/lb.

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: no limit in the code; the tests cover SI: -100 to 200; IP: -148 to 392.

=back

A number. Humidity ratio. Unit: kg/kg (IP: lb/lb).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< t_dry_bulb >>> is so low (below about -1344) that the latent term is not positive, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(hum_ratio_from_enthalpy_and_t_dry_bulb_ip32);
  my $result = hum_ratio_from_enthalpy_and_t_dry_bulb_ip32($enthalpy, $t_dry_bulb);

=head2 hum_ratio_from_rel_hum_ip32

Tells you how many kg of water the air holds for each kg of dry air, when you know the temperature, the relative humidity and the pressure. Use it when a sensor gives relative humidity.

This form takes IP units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::hum_ratio_from_rel_hum_ip32($t_dry_bulb, $rel_hum, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<rel_hum>

Relative humidity, as a fraction (0.5 means 50 %). Unit: none. Limits: 0 to 1.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Humidity ratio. Unit: kg/kg (IP: lb/lb).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

An input is outside its allowed range. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

The vapour pressure is not below C<<< pressure >>>. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=back

Example:

  use Math::RiceMath::Psychro qw(hum_ratio_from_rel_hum_ip32);
  my $result = hum_ratio_from_rel_hum_ip32($t_dry_bulb, $rel_hum, $pressure);

=head2 hum_ratio_from_specific_hum_ip32

Changes a specific humidity into a humidity ratio. Use it when your data counts water per kg of moist air.

This form takes IP units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::hum_ratio_from_specific_hum_ip32($specific_hum);

Inputs, in call order:

=over 4

=item C<specific_hum>

Specific humidity (kg of water per kg of moist air). Unit: kg/kg (IP: lb/lb). Limits: 0 or more and below 1.

=back

A number. Humidity ratio. Unit: kg/kg (IP: lb/lb).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< specific_hum >>> is below 0, or is 1 or above. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(hum_ratio_from_specific_hum_ip32);
  my $result = hum_ratio_from_specific_hum_ip32($specific_hum);

=head2 hum_ratio_from_t_dew_point_ip32

Tells you the humidity ratio of the air when you know its dew point and the pressure. Use it when a dew-point sensor is your source.

This form takes IP units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::hum_ratio_from_t_dew_point_ip32($t_dew_point, $pressure);

Inputs, in call order:

=over 4

=item C<t_dew_point>

Dew-point temperature (the temperature at which the air starts to drop water). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Humidity ratio. Unit: kg/kg (IP: lb/lb).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< t_dew_point >>> is outside -100 to 200 or C<<< pressure >>> is 0 or below. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

The saturation pressure at the dew point is not below C<<< pressure >>>. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=back

Example:

  use Math::RiceMath::Psychro qw(hum_ratio_from_t_dew_point_ip32);
  my $result = hum_ratio_from_t_dew_point_ip32($t_dew_point, $pressure);

=head2 hum_ratio_from_t_wet_bulb_ip32

Tells you the humidity ratio when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

This form takes IP units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::hum_ratio_from_t_wet_bulb_ip32($t_dry_bulb, $t_wet_bulb, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: no limit in the code; the tests cover SI: -100 to 200; IP: -148 to 392.

=item C<t_wet_bulb>

Wet-bulb temperature (what a thermometer with a wet cloth on its tip shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392, and not above the dry-bulb temperature.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Humidity ratio. Unit: kg/kg (IP: lb/lb).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< t_wet_bulb >>> is outside -100 to 200, C<<< pressure >>> is 0 or below, or an extreme C<<< t_dry_bulb >>> makes the equation undefined. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

C<<< t_wet_bulb >>> is above C<<< t_dry_bulb >>>, or the saturation pressure at the wet bulb is not below C<<< pressure >>>. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=back

Example:

  use Math::RiceMath::Psychro qw(hum_ratio_from_t_wet_bulb_ip32);
  my $result = hum_ratio_from_t_wet_bulb_ip32($t_dry_bulb, $t_wet_bulb, $pressure);

=head2 hum_ratio_from_vap_pres_ip32

Tells you how many kg of water the air holds for each kg of dry air, when you know the vapour pressure. Use it to move from a pressure view to a mass view.

This form takes IP units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::hum_ratio_from_vap_pres_ip32($vap_pres, $pressure);

Inputs, in call order:

=over 4

=item C<vap_pres>

Partial pressure of the water vapour in the air. Unit: Pa (IP: psi). Limits: 0 or more.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Humidity ratio. Unit: kg/kg (IP: lb/lb).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< vap_pres >>> is negative, C<<< pressure >>> is 0 or below, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

C<<< vap_pres >>> is not below C<<< pressure >>>. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=back

Example:

  use Math::RiceMath::Psychro qw(hum_ratio_from_vap_pres_ip32);
  my $result = hum_ratio_from_vap_pres_ip32($vap_pres, $pressure);

=head2 moist_air_density_ip32

Tells you the mass of 1 m3 of moist air, water included. Use it to turn an air flow in volume into a flow in mass.

This form takes IP units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::moist_air_density_ip32($t_dry_bulb, $hum_ratio, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: no limit in the code; the tests cover SI: -100 to 200; IP: -148 to 392.

=item C<hum_ratio>

Humidity ratio (kg of water per kg of dry air). Unit: kg/kg (IP: lb/lb). Limits: 0 or more.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Density of moist air. Unit: kg/m3 (IP: lb/ft3).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< hum_ratio >>> is negative, C<<< pressure >>> is 0 or below, C<<< t_dry_bulb >>> is at or below -273.15, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(moist_air_density_ip32);
  my $result = moist_air_density_ip32($t_dry_bulb, $hum_ratio, $pressure);

=head2 moist_air_enthalpy_ip32

Tells you the heat content of moist air, for each kg of dry air in it. Use it to size heating, cooling and drying.

This form takes IP units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::moist_air_enthalpy_ip32($t_dry_bulb, $hum_ratio);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: no limit in the code; the tests cover SI: -100 to 200; IP: -148 to 392.

=item C<hum_ratio>

Humidity ratio (kg of water per kg of dry air). Unit: kg/kg (IP: lb/lb). Limits: 0 or more.

=back

A number. Enthalpy of moist air per kg of dry air. Unit: J/kg (IP: Btu/lb).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< hum_ratio >>> is negative or the result overflows. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(moist_air_enthalpy_ip32);
  my $result = moist_air_enthalpy_ip32($t_dry_bulb, $hum_ratio);

=head2 moist_air_volume_ip32

Tells you how much space moist air takes, for each kg of dry air in it. Use it to size fans and ducts.

This form takes IP units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::moist_air_volume_ip32($t_dry_bulb, $hum_ratio, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: no limit in the code; the tests cover SI: -100 to 200; IP: -148 to 392.

=item C<hum_ratio>

Humidity ratio (kg of water per kg of dry air). Unit: kg/kg (IP: lb/lb). Limits: 0 or more.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Volume of moist air per kg of dry air. Unit: m3/kg (IP: ft3/lb).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< hum_ratio >>> is negative, C<<< pressure >>> is 0 or below, C<<< t_dry_bulb >>> is at or below absolute zero, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(moist_air_volume_ip32);
  my $result = moist_air_volume_ip32($t_dry_bulb, $hum_ratio, $pressure);

=head2 rel_hum_from_hum_ratio_ip32

Tells you the relative humidity when you know how much water the air holds by mass. Use it to show a humidity that people know.

This form takes IP units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::rel_hum_from_hum_ratio_ip32($t_dry_bulb, $hum_ratio, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<hum_ratio>

Humidity ratio (kg of water per kg of dry air). Unit: kg/kg (IP: lb/lb). Limits: 0 or more.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Relative humidity, as a fraction. Unit: none.

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< hum_ratio >>> is negative, C<<< pressure >>> is 0 or below, C<<< t_dry_bulb >>> is outside -100 to 200, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(rel_hum_from_hum_ratio_ip32);
  my $result = rel_hum_from_hum_ratio_ip32($t_dry_bulb, $hum_ratio, $pressure);

=head2 rel_hum_from_t_dew_point_ip32

Tells you the relative humidity when you know the air temperature and the dew point. Use it to turn a dew-point reading into a humidity that people know.

This form takes IP units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::rel_hum_from_t_dew_point_ip32($t_dry_bulb, $t_dew_point);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<t_dew_point>

Dew-point temperature (the temperature at which the air starts to drop water). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392, and not above the dry-bulb temperature.

=back

A number. Relative humidity, as a fraction. Unit: none.

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

A temperature is outside -100 to 200. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

C<<< t_dew_point >>> is above C<<< t_dry_bulb >>>. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=back

Example:

  use Math::RiceMath::Psychro qw(rel_hum_from_t_dew_point_ip32);
  my $result = rel_hum_from_t_dew_point_ip32($t_dry_bulb, $t_dew_point);

=head2 rel_hum_from_t_wet_bulb_ip32

Tells you the relative humidity when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it with a wet-bulb thermometer.

This form takes IP units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::rel_hum_from_t_wet_bulb_ip32($t_dry_bulb, $t_wet_bulb, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<t_wet_bulb>

Wet-bulb temperature (what a thermometer with a wet cloth on its tip shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392, and not above the dry-bulb temperature.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Relative humidity, as a fraction. Unit: none.

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

A temperature is outside -100 to 200 or C<<< pressure >>> is 0 or below. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

C<<< t_wet_bulb >>> is above C<<< t_dry_bulb >>>, or the saturation pressure at the wet bulb is not below C<<< pressure >>>. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=back

Example:

  use Math::RiceMath::Psychro qw(rel_hum_from_t_wet_bulb_ip32);
  my $result = rel_hum_from_t_wet_bulb_ip32($t_dry_bulb, $t_wet_bulb, $pressure);

=head2 rel_hum_from_vap_pres_ip32

Tells you how full of water the air is, as a fraction, when you know the vapour pressure. Use it to show a humidity that people know.

This form takes IP units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::rel_hum_from_vap_pres_ip32($t_dry_bulb, $vap_pres);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<vap_pres>

Partial pressure of the water vapour in the air. Unit: Pa (IP: psi). Limits: 0 or more.

=back

A number. Relative humidity, as a fraction. Unit: none.

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< vap_pres >>> is negative, C<<< t_dry_bulb >>> is outside -100 to 200, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(rel_hum_from_vap_pres_ip32);
  my $result = rel_hum_from_vap_pres_ip32($t_dry_bulb, $vap_pres);

=head2 sat_air_enthalpy_ip32

Tells you the heat content of air that is full of water, at a given temperature and pressure. Use it for cooling-coil and drying work.

This form takes IP units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::sat_air_enthalpy_ip32($t_dry_bulb, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Enthalpy of saturated air per kg of dry air. Unit: J/kg (IP: Btu/lb).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

An input is outside its allowed range. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

The saturation pressure is not below C<<< pressure >>>. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=back

Example:

  use Math::RiceMath::Psychro qw(sat_air_enthalpy_ip32);
  my $result = sat_air_enthalpy_ip32($t_dry_bulb, $pressure);

=head2 sat_hum_ratio_ip32

Tells you the most water that air can carry, in kg per kg of dry air, at a given temperature and pressure. Use it to know when air is full.

This form takes IP units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::sat_hum_ratio_ip32($t_dry_bulb, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Humidity ratio of saturated air. Unit: kg/kg (IP: lb/lb).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

An input is outside its allowed range. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

The saturation pressure is not below C<<< pressure >>>. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=back

Example:

  use Math::RiceMath::Psychro qw(sat_hum_ratio_ip32);
  my $result = sat_hum_ratio_ip32($t_dry_bulb, $pressure);

=head2 sat_vap_pres_ip32

Tells you the most water vapour that air can hold at a given temperature, written as a pressure. Use it as the base of most humidity work.

This form takes IP units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::sat_vap_pres_ip32($t_dry_bulb);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=back

A number. Saturation vapour pressure. Unit: Pa (IP: psi).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< t_dry_bulb >>> is outside -100 to 200. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(sat_vap_pres_ip32);
  my $result = sat_vap_pres_ip32($t_dry_bulb);

=head2 sea_level_pressure_ip32

Tells you what the pressure would be at sea level, when you know the pressure at your height. Use it to compare readings from places at different heights.

This form takes IP units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::sea_level_pressure_ip32($station_pressure, $altitude, $t_dry_bulb);

Inputs, in call order:

=over 4

=item C<station_pressure>

Pressure that a barometer shows at the station. Unit: Pa (IP: psi). Limits: SI: no limit in the code; the tests cover 30000 to 110000.

=item C<altitude>

Height above sea level. Unit: m (IP: ft). Limits: no limit in the code; tested: -500 to 10000 m, -1000 to 30000 ft.

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: no limit in the code; the tests cover SI: -100 to 200; IP: -148 to 392.

=back

A number. Pressure reduced to sea level. Unit: Pa (IP: psi).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

The mean temperature of the air column, found from C<<< t_dry_bulb >>> and C<<< altitude >>>, is at or below absolute zero, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(sea_level_pressure_ip32);
  my $result = sea_level_pressure_ip32($station_pressure, $altitude, $t_dry_bulb);

=head2 specific_hum_from_hum_ratio_ip32

Changes a humidity ratio into a specific humidity. The first counts water per kg of dry air. The second counts water per kg of moist air.

This form takes IP units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::specific_hum_from_hum_ratio_ip32($hum_ratio);

Inputs, in call order:

=over 4

=item C<hum_ratio>

Humidity ratio (kg of water per kg of dry air). Unit: kg/kg (IP: lb/lb). Limits: 0 or more.

=back

A number. Specific humidity. Unit: kg/kg (IP: lb/lb).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< hum_ratio >>> is negative. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(specific_hum_from_hum_ratio_ip32);
  my $result = specific_hum_from_hum_ratio_ip32($hum_ratio);

=head2 standard_atm_pressure_ip32

Tells you the air pressure of a standard atmosphere at a height above sea level. Use it when you have no barometer reading.

This form takes IP units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::standard_atm_pressure_ip32($altitude);

Inputs, in call order:

=over 4

=item C<altitude>

Height above sea level. Unit: m (IP: ft). Limits: no limit in the code; tested: -500 to 10000 m, -1000 to 30000 ft.

=back

A number. Pressure of the standard atmosphere. Unit: Pa (IP: psi).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< altitude >>> is so high that the base of the formula is negative, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(standard_atm_pressure_ip32);
  my $result = standard_atm_pressure_ip32($altitude);

=head2 standard_atm_temperature_ip32

Tells you the air temperature of a standard atmosphere at a height above sea level. Use it as a default when you have no measured temperature.

This form takes IP units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::standard_atm_temperature_ip32($altitude);

Inputs, in call order:

=over 4

=item C<altitude>

Height above sea level. Unit: m (IP: ft). Limits: no limit in the code; tested: -500 to 10000 m, -1000 to 30000 ft.

=back

A number. Temperature of the standard atmosphere. Unit: degC (IP: degF).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=back

Example:

  use Math::RiceMath::Psychro qw(standard_atm_temperature_ip32);
  my $result = standard_atm_temperature_ip32($altitude);

=head2 station_pressure_ip32

Tells you the pressure that a barometer shows at your height, when you know the sea-level pressure of a weather report. It is the reverse of C<<< sea_level_pressure >>>.

This form takes IP units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::station_pressure_ip32($sea_level_pressure, $altitude, $t_dry_bulb);

Inputs, in call order:

=over 4

=item C<sea_level_pressure>

Pressure reduced to sea level. Unit: Pa (IP: psi). Limits: SI: no limit in the code; the tests cover 30000 to 110000.

=item C<altitude>

Height above sea level. Unit: m (IP: ft). Limits: no limit in the code; tested: -500 to 10000 m, -1000 to 30000 ft.

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: no limit in the code; the tests cover SI: -100 to 200; IP: -148 to 392.

=back

A number. Pressure at the station. Unit: Pa (IP: psi).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

The mean temperature of the air column, found from C<<< t_dry_bulb >>> and C<<< altitude >>>, is at or below absolute zero, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(station_pressure_ip32);
  my $result = station_pressure_ip32($sea_level_pressure, $altitude, $t_dry_bulb);

=head2 t_dew_point_from_hum_ratio_ip32

Tells you the dew point when you know how much water the air holds by mass. Use it when your data is a humidity ratio.

This form takes IP units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::t_dew_point_from_hum_ratio_ip32($t_dry_bulb, $hum_ratio, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<hum_ratio>

Humidity ratio (kg of water per kg of dry air). Unit: kg/kg (IP: lb/lb). Limits: 0 or more.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Dew-point temperature. Unit: degC (IP: degF).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< hum_ratio >>> is negative, C<<< pressure >>> is 0 or below, C<<< t_dry_bulb >>> is outside -100 to 200, or the vapour pressure has no dew point in -100 to 200. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::NoConvergence>

The search for the answer does not reach its aim. The search always ends, so this error is very rare. Fix: Check the inputs. Report the values on the issues page.

=back

Example:

  use Math::RiceMath::Psychro qw(t_dew_point_from_hum_ratio_ip32);
  my $result = t_dew_point_from_hum_ratio_ip32($t_dry_bulb, $hum_ratio, $pressure);

=head2 t_dew_point_from_rel_hum_ip32

Tells you the temperature at which the air starts to drop water, when you know the temperature and the relative humidity. Use it to check if a wall or a pipe will get wet.

This form takes IP units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::t_dew_point_from_rel_hum_ip32($t_dry_bulb, $rel_hum);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<rel_hum>

Relative humidity, as a fraction (0.5 means 50 %). Unit: none. Limits: 0 to 1.

=back

A number. Dew-point temperature. Unit: degC (IP: degF).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< t_dry_bulb >>> or C<<< rel_hum >>> is outside its range, or C<<< rel_hum >>> gives a vapour pressure below saturation at -100 degC. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::NoConvergence>

The search for the answer does not reach its aim. The search always ends, so this error is very rare. Fix: Check the inputs. Report the values on the issues page.

=back

Example:

  use Math::RiceMath::Psychro qw(t_dew_point_from_rel_hum_ip32);
  my $result = t_dew_point_from_rel_hum_ip32($t_dry_bulb, $rel_hum);

=head2 t_dew_point_from_t_wet_bulb_ip32

Tells you the dew point when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

This form takes IP units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::t_dew_point_from_t_wet_bulb_ip32($t_dry_bulb, $t_wet_bulb, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<t_wet_bulb>

Wet-bulb temperature (what a thermometer with a wet cloth on its tip shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392, and not above the dry-bulb temperature.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Dew-point temperature. Unit: degC (IP: degF).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

A temperature that the calculation needs is outside -100 to 200 degC, or C<<< pressure >>> is 0 or below. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

C<<< t_wet_bulb >>> is above C<<< t_dry_bulb >>>, or C<<< pressure >>> is not above the saturation pressure that the calculation needs. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=item C<Math::RiceMath::Psychro::Error::NoConvergence>

The search for the answer does not reach its aim. The search always ends, so this error is very rare. Fix: Check the inputs. Report the values on the issues page.

=back

Example:

  use Math::RiceMath::Psychro qw(t_dew_point_from_t_wet_bulb_ip32);
  my $result = t_dew_point_from_t_wet_bulb_ip32($t_dry_bulb, $t_wet_bulb, $pressure);

=head2 t_dew_point_from_vap_pres_ip32

Tells you the dew point when you know the vapour pressure. Use it when your data is a pressure of water vapour.

This form takes IP units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::t_dew_point_from_vap_pres_ip32($t_dry_bulb, $vap_pres);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<vap_pres>

Partial pressure of the water vapour in the air. Unit: Pa (IP: psi). Limits: SI: 0.0014051 to 1555074.

=back

A number. Dew-point temperature. Unit: degC (IP: degF).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< vap_pres >>> or C<<< t_dry_bulb >>> is outside its range. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::NoConvergence>

The search for the answer does not reach its aim. The search always ends, so this error is very rare. Fix: Check the inputs. Report the values on the issues page.

=back

Example:

  use Math::RiceMath::Psychro qw(t_dew_point_from_vap_pres_ip32);
  my $result = t_dew_point_from_vap_pres_ip32($t_dry_bulb, $vap_pres);

=head2 t_dry_bulb_from_enthalpy_and_hum_ratio_ip32

Tells you the air temperature when you know the heat content and the humidity ratio. Use it to undo a moist-air enthalpy calculation.

This form takes IP units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::t_dry_bulb_from_enthalpy_and_hum_ratio_ip32($enthalpy, $hum_ratio);

Inputs, in call order:

=over 4

=item C<enthalpy>

Enthalpy of the moist air (heat content) per kg of dry air. Unit: J/kg (IP: Btu/lb). Limits: no limit in the code; tested: -60000 to 2400000 J/kg, -15 to 1010 Btu/lb.

=item C<hum_ratio>

Humidity ratio (kg of water per kg of dry air). Unit: kg/kg (IP: lb/lb). Limits: 0 or more.

=back

A number. Dry-bulb temperature. Unit: degC (IP: degF).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< hum_ratio >>> is negative or the result is not finite. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(t_dry_bulb_from_enthalpy_and_hum_ratio_ip32);
  my $result = t_dry_bulb_from_enthalpy_and_hum_ratio_ip32($enthalpy, $hum_ratio);

=head2 t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip32

Tells you the air temperature when you know the volume of the air and the humidity ratio. Use it to undo a moist-air volume calculation.

This form takes IP units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip32($volume, $hum_ratio, $pressure);

Inputs, in call order:

=over 4

=item C<volume>

Volume of the moist air per kg of dry air. Unit: m3/kg (IP: ft3/lb). Limits: SI: no limit in the code; the tests cover 0.5 to 1.5.

=item C<hum_ratio>

Humidity ratio (kg of water per kg of dry air). Unit: kg/kg (IP: lb/lb). Limits: 0 or more.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Dry-bulb temperature. Unit: degC (IP: degF).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< hum_ratio >>> is negative, C<<< pressure >>> is 0 or below, or the result is not finite. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip32);
  my $result = t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip32($volume, $hum_ratio, $pressure);

=head2 t_fahrenheit_from_t_rankine_ip32

Changes a temperature from degrees Rankine to degrees Fahrenheit. Use it to show an absolute IP temperature in a common scale.

This form takes IP units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::t_fahrenheit_from_t_rankine_ip32($t_rankine);

Inputs, in call order:

=over 4

=item C<t_rankine>

Temperature in degrees Rankine. Unit: degR. Limits: no limit in the code; the tests cover 311.67 to 851.67.

=back

A number. Temperature in degrees Fahrenheit. Unit: degF.

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

The shift gives a result that is not finite. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(t_fahrenheit_from_t_rankine_ip32);
  my $result = t_fahrenheit_from_t_rankine_ip32($t_rankine);

=head2 t_rankine_from_t_fahrenheit_ip32

Changes a temperature from degrees Fahrenheit to degrees Rankine. Use it for work in inch-pound (IP) units.

This form takes IP units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::t_rankine_from_t_fahrenheit_ip32($t_fahrenheit);

Inputs, in call order:

=over 4

=item C<t_fahrenheit>

Temperature in degrees Fahrenheit. Unit: degF. Limits: no limit in the code; the tests cover -148 to 392.

=back

A number. Temperature in degrees Rankine. Unit: degR.

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

The shift gives a result that is not finite. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(t_rankine_from_t_fahrenheit_ip32);
  my $result = t_rankine_from_t_fahrenheit_ip32($t_fahrenheit);

=head2 t_wet_bulb_from_hum_ratio_ip32

Tells you what a wet-bulb thermometer would show, when you know how much water the air holds by mass. Use it when your data is a humidity ratio.

This form takes IP units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::t_wet_bulb_from_hum_ratio_ip32($t_dry_bulb, $hum_ratio, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<hum_ratio>

Humidity ratio (kg of water per kg of dry air). Unit: kg/kg (IP: lb/lb). Limits: 0 or more.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Wet-bulb temperature. Unit: degC (IP: degF).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< hum_ratio >>> is negative, C<<< pressure >>> is 0 or below, a temperature that the solver needs is outside -100 to 200 degC, or the vapour pressure has no dew point in that range. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::NoConvergence>

The search for the answer does not reach its aim. The search always ends, so this error is very rare. Fix: Check the inputs. Report the values on the issues page.

=back

Example:

  use Math::RiceMath::Psychro qw(t_wet_bulb_from_hum_ratio_ip32);
  my $result = t_wet_bulb_from_hum_ratio_ip32($t_dry_bulb, $hum_ratio, $pressure);

=head2 t_wet_bulb_from_rel_hum_ip32

Tells you what a wet-bulb thermometer would show, when you know the temperature, the relative humidity and the pressure. Use it for cooling and heat-stress work.

This form takes IP units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::t_wet_bulb_from_rel_hum_ip32($t_dry_bulb, $rel_hum, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<rel_hum>

Relative humidity, as a fraction (0.5 means 50 %). Unit: none. Limits: 0 to 1.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Wet-bulb temperature. Unit: degC (IP: degF).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< t_dry_bulb >>> or C<<< rel_hum >>> is outside its range, C<<< pressure >>> is 0 or below, or the solver needs a temperature outside -100 to 200 degC. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

The vapour pressure is not below C<<< pressure >>>. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=item C<Math::RiceMath::Psychro::Error::NoConvergence>

The search for the answer does not reach its aim. The search always ends, so this error is very rare. Fix: Check the inputs. Report the values on the issues page.

=back

Example:

  use Math::RiceMath::Psychro qw(t_wet_bulb_from_rel_hum_ip32);
  my $result = t_wet_bulb_from_rel_hum_ip32($t_dry_bulb, $rel_hum, $pressure);

=head2 t_wet_bulb_from_t_dew_point_ip32

Tells you what a wet-bulb thermometer would show, when you know the dew point. Use it when a dew-point sensor is your source.

This form takes IP units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::t_wet_bulb_from_t_dew_point_ip32($t_dry_bulb, $t_dew_point, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<t_dew_point>

Dew-point temperature (the temperature at which the air starts to drop water). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392, and not above the dry-bulb temperature.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Wet-bulb temperature. Unit: degC (IP: degF).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

A temperature that the calculation needs is outside -100 to 200 degC, or C<<< pressure >>> is 0 or below. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

C<<< t_dew_point >>> is above C<<< t_dry_bulb >>>, or C<<< pressure >>> is not above the saturation pressure that the calculation needs. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=item C<Math::RiceMath::Psychro::Error::NoConvergence>

The search for the answer does not reach its aim. The search always ends, so this error is very rare. Fix: Check the inputs. Report the values on the issues page.

=back

Example:

  use Math::RiceMath::Psychro qw(t_wet_bulb_from_t_dew_point_ip32);
  my $result = t_wet_bulb_from_t_dew_point_ip32($t_dry_bulb, $t_dew_point, $pressure);

=head2 vap_pres_from_hum_ratio_ip32

Tells you the vapour pressure of the air when you know the humidity ratio and the air pressure. Use it to move from a mass view to a pressure view of the water.

This form takes IP units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::vap_pres_from_hum_ratio_ip32($hum_ratio, $pressure);

Inputs, in call order:

=over 4

=item C<hum_ratio>

Humidity ratio (kg of water per kg of dry air). Unit: kg/kg (IP: lb/lb). Limits: 0 or more.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Vapour pressure. Unit: Pa (IP: psi).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< hum_ratio >>> is negative or C<<< pressure >>> is 0 or below. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(vap_pres_from_hum_ratio_ip32);
  my $result = vap_pres_from_hum_ratio_ip32($hum_ratio, $pressure);

=head2 vap_pres_from_rel_hum_ip32

Tells you how much water vapour the air holds, as a pressure, when you know the temperature and the relative humidity. Use it when a sensor gives relative humidity.

This form takes IP units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::vap_pres_from_rel_hum_ip32($t_dry_bulb, $rel_hum);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<rel_hum>

Relative humidity, as a fraction (0.5 means 50 %). Unit: none. Limits: 0 to 1.

=back

A number. Vapour pressure. Unit: Pa (IP: psi).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< t_dry_bulb >>> or C<<< rel_hum >>> is outside its range. A common cause is 50 for 50 %. Pass 0.5. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(vap_pres_from_rel_hum_ip32);
  my $result = vap_pres_from_rel_hum_ip32($t_dry_bulb, $rel_hum);

=head2 vap_pres_from_t_dew_point_ip32

Tells you how much water vapour the air holds when you know its dew point. Use it when a dew-point sensor is your source.

This form takes IP units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::vap_pres_from_t_dew_point_ip32($t_dew_point);

Inputs, in call order:

=over 4

=item C<t_dew_point>

Dew-point temperature (the temperature at which the air starts to drop water). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=back

A number. Vapour pressure. Unit: Pa (IP: psi).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< t_dew_point >>> is outside -100 to 200. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(vap_pres_from_t_dew_point_ip32);
  my $result = vap_pres_from_t_dew_point_ip32($t_dew_point);

=head2 vapor_pressure_deficit_ip32

Tells you how much more water vapour the air could still take. Use it for plants, drying and other work where dryness of the air matters.

This form takes IP units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::vapor_pressure_deficit_ip32($t_dry_bulb, $hum_ratio, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<hum_ratio>

Humidity ratio (kg of water per kg of dry air). Unit: kg/kg (IP: lb/lb). Limits: 0 or more.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Vapour pressure deficit. Unit: Pa (IP: psi).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< t_dry_bulb >>> is outside its range, C<<< hum_ratio >>> is negative, or C<<< pressure >>> is 0 or below. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(vapor_pressure_deficit_ip32);
  my $result = vapor_pressure_deficit_ip32($t_dry_bulb, $hum_ratio, $pressure);

=head2 calc_from_rel_hum_si32

Gives you the whole moist-air state in one call, when you know the temperature, the relative humidity and the pressure. Use it when you need many properties at once.

This form takes SI units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::calc_from_rel_hum_si32($t_dry_bulb, $rel_hum, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<rel_hum>

Relative humidity, as a fraction (0.5 means 50 %). Unit: none. Limits: 0 to 1.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A hash reference with these fields. All fields are numbers. It does not contain C<<< rel_hum >>>, because you gave that value.

Fields of the hash reference:

=over 4

=item C<hum_ratio>

Unit: kg/kg (IP: lb/lb).

=item C<t_wet_bulb>

Unit: degC (IP: degF).

=item C<t_dew_point>

Unit: degC (IP: degF).

=item C<vap_pres>

Unit: Pa (IP: psi).

=item C<moist_air_enthalpy>

Unit: J/kg (IP: Btu/lb).

=item C<moist_air_volume>

Unit: m3/kg (IP: ft3/lb).

=item C<degree_of_saturation>

Unit: none.

=back

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

An input is outside its range, or the dew point of the state is below -100. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

The vapour pressure is not below C<<< pressure >>>. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=item C<Math::RiceMath::Psychro::Error::NoConvergence>

The search for the answer does not reach its aim. The search always ends, so this error is very rare. Fix: Check the inputs. Report the values on the issues page.

=back

Example:

  use Math::RiceMath::Psychro qw(calc_from_rel_hum_si32);
  my $result = calc_from_rel_hum_si32($t_dry_bulb, $rel_hum, $pressure);

=head2 calc_from_t_dew_point_si32

Gives you the whole moist-air state in one call, when you know the temperature, the dew point and the pressure. Use it when you need many properties at once.

This form takes SI units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::calc_from_t_dew_point_si32($t_dry_bulb, $t_dew_point, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<t_dew_point>

Dew-point temperature (the temperature at which the air starts to drop water). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392, and not above the dry-bulb temperature.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A hash reference with these fields. All fields are numbers. It does not contain C<<< t_dew_point >>>, because you gave that value.

Fields of the hash reference:

=over 4

=item C<hum_ratio>

Unit: kg/kg (IP: lb/lb).

=item C<t_wet_bulb>

Unit: degC (IP: degF).

=item C<rel_hum>

Unit: none.

=item C<vap_pres>

Unit: Pa (IP: psi).

=item C<moist_air_enthalpy>

Unit: J/kg (IP: Btu/lb).

=item C<moist_air_volume>

Unit: m3/kg (IP: ft3/lb).

=item C<degree_of_saturation>

Unit: none.

=back

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

A temperature is outside -100 to 200, or C<<< pressure >>> is 0 or below. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

C<<< t_dew_point >>> is above C<<< t_dry_bulb >>>, or the saturation pressure at the dew point is not below C<<< pressure >>>. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=item C<Math::RiceMath::Psychro::Error::NoConvergence>

The search for the answer does not reach its aim. The search always ends, so this error is very rare. Fix: Check the inputs. Report the values on the issues page.

=back

Example:

  use Math::RiceMath::Psychro qw(calc_from_t_dew_point_si32);
  my $result = calc_from_t_dew_point_si32($t_dry_bulb, $t_dew_point, $pressure);

=head2 calc_from_t_wet_bulb_si32

Gives you the whole moist-air state in one call, when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you need many properties at once.

This form takes SI units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::calc_from_t_wet_bulb_si32($t_dry_bulb, $t_wet_bulb, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<t_wet_bulb>

Wet-bulb temperature (what a thermometer with a wet cloth on its tip shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392, and not above the dry-bulb temperature.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A hash reference with these fields. All fields are numbers. It does not contain C<<< t_wet_bulb >>>, because you gave that value.

Fields of the hash reference:

=over 4

=item C<hum_ratio>

Unit: kg/kg (IP: lb/lb).

=item C<t_dew_point>

Unit: degC (IP: degF).

=item C<rel_hum>

Unit: none.

=item C<vap_pres>

Unit: Pa (IP: psi).

=item C<moist_air_enthalpy>

Unit: J/kg (IP: Btu/lb).

=item C<moist_air_volume>

Unit: m3/kg (IP: ft3/lb).

=item C<degree_of_saturation>

Unit: none.

=back

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

A temperature is outside -100 to 200, C<<< pressure >>> is 0 or below, or the dew point of the state is below -100. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

C<<< t_wet_bulb >>> is above C<<< t_dry_bulb >>>, or a saturation or vapour pressure is not below C<<< pressure >>>. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=item C<Math::RiceMath::Psychro::Error::NoConvergence>

The search for the answer does not reach its aim. The search always ends, so this error is very rare. Fix: Check the inputs. Report the values on the issues page.

=back

Example:

  use Math::RiceMath::Psychro qw(calc_from_t_wet_bulb_si32);
  my $result = calc_from_t_wet_bulb_si32($t_dry_bulb, $t_wet_bulb, $pressure);

=head2 degree_of_saturation_si32

Tells you how full of water the air is, compared with full air at the same temperature and pressure. The answer is 0 for dry air and 1 for full air.

This form takes SI units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::degree_of_saturation_si32($t_dry_bulb, $hum_ratio, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<hum_ratio>

Humidity ratio (kg of water per kg of dry air). Unit: kg/kg (IP: lb/lb). Limits: 0 or more.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Degree of saturation. Unit: none.

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< t_dry_bulb >>> is outside -100 to 200, C<<< hum_ratio >>> is negative, C<<< pressure >>> is 0 or below, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

The saturation pressure at C<<< t_dry_bulb >>> is not below C<<< pressure >>>. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=back

Example:

  use Math::RiceMath::Psychro qw(degree_of_saturation_si32);
  my $result = degree_of_saturation_si32($t_dry_bulb, $hum_ratio, $pressure);

=head2 dry_air_density_si32

Tells you the mass of 1 m3 of dry air, at a temperature and a pressure. Use it to turn an air flow in volume into a flow in mass.

This form takes SI units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::dry_air_density_si32($t_dry_bulb, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: no limit in the code; the tests cover SI: -100 to 200; IP: -148 to 392.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Density of dry air. Unit: kg/m3 (IP: lb/ft3).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< pressure >>> is 0 or below, C<<< t_dry_bulb >>> is at or below -273.15, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(dry_air_density_si32);
  my $result = dry_air_density_si32($t_dry_bulb, $pressure);

=head2 dry_air_enthalpy_si32

Tells you the heat content of 1 kg of dry air at a temperature. Use it to size heating or cooling.

This form takes SI units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::dry_air_enthalpy_si32($t_dry_bulb);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: no limit in the code; the tests cover SI: -100 to 200; IP: -148 to 392.

=back

A number. Enthalpy of dry air. Unit: J/kg (IP: Btu/lb).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

The result overflows. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(dry_air_enthalpy_si32);
  my $result = dry_air_enthalpy_si32($t_dry_bulb);

=head2 dry_air_volume_si32

Tells you how much space 1 kg of dry air takes, at a temperature and a pressure. Use it to size fans and ducts.

This form takes SI units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::dry_air_volume_si32($t_dry_bulb, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: no limit in the code; the tests cover SI: -100 to 200; IP: -148 to 392.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Volume of dry air. Unit: m3/kg (IP: ft3/lb).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< pressure >>> is 0 or below, C<<< t_dry_bulb >>> is at or below -273.15, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(dry_air_volume_si32);
  my $result = dry_air_volume_si32($t_dry_bulb, $pressure);

=head2 hum_ratio_from_enthalpy_and_t_dry_bulb_si32

Tells you the humidity ratio when you know the heat content and the air temperature. Use it to undo a moist-air enthalpy calculation.

This form takes SI units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::hum_ratio_from_enthalpy_and_t_dry_bulb_si32($enthalpy, $t_dry_bulb);

Inputs, in call order:

=over 4

=item C<enthalpy>

Enthalpy of the moist air (heat content) per kg of dry air. Unit: J/kg (IP: Btu/lb). Limits: no limit in the code; tested: -60000 to 2400000 J/kg, -15 to 1010 Btu/lb.

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: no limit in the code; the tests cover SI: -100 to 200; IP: -148 to 392.

=back

A number. Humidity ratio. Unit: kg/kg (IP: lb/lb).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< t_dry_bulb >>> is so low (below about -1344) that the latent term is not positive, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(hum_ratio_from_enthalpy_and_t_dry_bulb_si32);
  my $result = hum_ratio_from_enthalpy_and_t_dry_bulb_si32($enthalpy, $t_dry_bulb);

=head2 hum_ratio_from_rel_hum_si32

Tells you how many kg of water the air holds for each kg of dry air, when you know the temperature, the relative humidity and the pressure. Use it when a sensor gives relative humidity.

This form takes SI units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::hum_ratio_from_rel_hum_si32($t_dry_bulb, $rel_hum, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<rel_hum>

Relative humidity, as a fraction (0.5 means 50 %). Unit: none. Limits: 0 to 1.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Humidity ratio. Unit: kg/kg (IP: lb/lb).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

An input is outside its allowed range. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

The vapour pressure is not below C<<< pressure >>>. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=back

Example:

  use Math::RiceMath::Psychro qw(hum_ratio_from_rel_hum_si32);
  my $result = hum_ratio_from_rel_hum_si32($t_dry_bulb, $rel_hum, $pressure);

=head2 hum_ratio_from_specific_hum_si32

Changes a specific humidity into a humidity ratio. Use it when your data counts water per kg of moist air.

This form takes SI units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::hum_ratio_from_specific_hum_si32($specific_hum);

Inputs, in call order:

=over 4

=item C<specific_hum>

Specific humidity (kg of water per kg of moist air). Unit: kg/kg (IP: lb/lb). Limits: 0 or more and below 1.

=back

A number. Humidity ratio. Unit: kg/kg (IP: lb/lb).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< specific_hum >>> is below 0, or is 1 or above. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(hum_ratio_from_specific_hum_si32);
  my $result = hum_ratio_from_specific_hum_si32($specific_hum);

=head2 hum_ratio_from_t_dew_point_si32

Tells you the humidity ratio of the air when you know its dew point and the pressure. Use it when a dew-point sensor is your source.

This form takes SI units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::hum_ratio_from_t_dew_point_si32($t_dew_point, $pressure);

Inputs, in call order:

=over 4

=item C<t_dew_point>

Dew-point temperature (the temperature at which the air starts to drop water). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Humidity ratio. Unit: kg/kg (IP: lb/lb).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< t_dew_point >>> is outside -100 to 200 or C<<< pressure >>> is 0 or below. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

The saturation pressure at the dew point is not below C<<< pressure >>>. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=back

Example:

  use Math::RiceMath::Psychro qw(hum_ratio_from_t_dew_point_si32);
  my $result = hum_ratio_from_t_dew_point_si32($t_dew_point, $pressure);

=head2 hum_ratio_from_t_wet_bulb_si32

Tells you the humidity ratio when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

This form takes SI units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::hum_ratio_from_t_wet_bulb_si32($t_dry_bulb, $t_wet_bulb, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: no limit in the code; the tests cover SI: -100 to 200; IP: -148 to 392.

=item C<t_wet_bulb>

Wet-bulb temperature (what a thermometer with a wet cloth on its tip shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392, and not above the dry-bulb temperature.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Humidity ratio. Unit: kg/kg (IP: lb/lb).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< t_wet_bulb >>> is outside -100 to 200, C<<< pressure >>> is 0 or below, or an extreme C<<< t_dry_bulb >>> makes the equation undefined. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

C<<< t_wet_bulb >>> is above C<<< t_dry_bulb >>>, or the saturation pressure at the wet bulb is not below C<<< pressure >>>. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=back

Example:

  use Math::RiceMath::Psychro qw(hum_ratio_from_t_wet_bulb_si32);
  my $result = hum_ratio_from_t_wet_bulb_si32($t_dry_bulb, $t_wet_bulb, $pressure);

=head2 hum_ratio_from_vap_pres_si32

Tells you how many kg of water the air holds for each kg of dry air, when you know the vapour pressure. Use it to move from a pressure view to a mass view.

This form takes SI units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::hum_ratio_from_vap_pres_si32($vap_pres, $pressure);

Inputs, in call order:

=over 4

=item C<vap_pres>

Partial pressure of the water vapour in the air. Unit: Pa (IP: psi). Limits: 0 or more.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Humidity ratio. Unit: kg/kg (IP: lb/lb).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< vap_pres >>> is negative, C<<< pressure >>> is 0 or below, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

C<<< vap_pres >>> is not below C<<< pressure >>>. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=back

Example:

  use Math::RiceMath::Psychro qw(hum_ratio_from_vap_pres_si32);
  my $result = hum_ratio_from_vap_pres_si32($vap_pres, $pressure);

=head2 moist_air_density_si32

Tells you the mass of 1 m3 of moist air, water included. Use it to turn an air flow in volume into a flow in mass.

This form takes SI units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::moist_air_density_si32($t_dry_bulb, $hum_ratio, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: no limit in the code; the tests cover SI: -100 to 200; IP: -148 to 392.

=item C<hum_ratio>

Humidity ratio (kg of water per kg of dry air). Unit: kg/kg (IP: lb/lb). Limits: 0 or more.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Density of moist air. Unit: kg/m3 (IP: lb/ft3).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< hum_ratio >>> is negative, C<<< pressure >>> is 0 or below, C<<< t_dry_bulb >>> is at or below -273.15, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(moist_air_density_si32);
  my $result = moist_air_density_si32($t_dry_bulb, $hum_ratio, $pressure);

=head2 moist_air_enthalpy_si32

Tells you the heat content of moist air, for each kg of dry air in it. Use it to size heating, cooling and drying.

This form takes SI units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::moist_air_enthalpy_si32($t_dry_bulb, $hum_ratio);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: no limit in the code; the tests cover SI: -100 to 200; IP: -148 to 392.

=item C<hum_ratio>

Humidity ratio (kg of water per kg of dry air). Unit: kg/kg (IP: lb/lb). Limits: 0 or more.

=back

A number. Enthalpy of moist air per kg of dry air. Unit: J/kg (IP: Btu/lb).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< hum_ratio >>> is negative or the result overflows. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(moist_air_enthalpy_si32);
  my $result = moist_air_enthalpy_si32($t_dry_bulb, $hum_ratio);

=head2 moist_air_volume_si32

Tells you how much space moist air takes, for each kg of dry air in it. Use it to size fans and ducts.

This form takes SI units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::moist_air_volume_si32($t_dry_bulb, $hum_ratio, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: no limit in the code; the tests cover SI: -100 to 200; IP: -148 to 392.

=item C<hum_ratio>

Humidity ratio (kg of water per kg of dry air). Unit: kg/kg (IP: lb/lb). Limits: 0 or more.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Volume of moist air per kg of dry air. Unit: m3/kg (IP: ft3/lb).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< hum_ratio >>> is negative, C<<< pressure >>> is 0 or below, C<<< t_dry_bulb >>> is at or below absolute zero, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(moist_air_volume_si32);
  my $result = moist_air_volume_si32($t_dry_bulb, $hum_ratio, $pressure);

=head2 rel_hum_from_hum_ratio_si32

Tells you the relative humidity when you know how much water the air holds by mass. Use it to show a humidity that people know.

This form takes SI units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::rel_hum_from_hum_ratio_si32($t_dry_bulb, $hum_ratio, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<hum_ratio>

Humidity ratio (kg of water per kg of dry air). Unit: kg/kg (IP: lb/lb). Limits: 0 or more.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Relative humidity, as a fraction. Unit: none.

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< hum_ratio >>> is negative, C<<< pressure >>> is 0 or below, C<<< t_dry_bulb >>> is outside -100 to 200, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(rel_hum_from_hum_ratio_si32);
  my $result = rel_hum_from_hum_ratio_si32($t_dry_bulb, $hum_ratio, $pressure);

=head2 rel_hum_from_t_dew_point_si32

Tells you the relative humidity when you know the air temperature and the dew point. Use it to turn a dew-point reading into a humidity that people know.

This form takes SI units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::rel_hum_from_t_dew_point_si32($t_dry_bulb, $t_dew_point);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<t_dew_point>

Dew-point temperature (the temperature at which the air starts to drop water). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392, and not above the dry-bulb temperature.

=back

A number. Relative humidity, as a fraction. Unit: none.

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

A temperature is outside -100 to 200. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

C<<< t_dew_point >>> is above C<<< t_dry_bulb >>>. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=back

Example:

  use Math::RiceMath::Psychro qw(rel_hum_from_t_dew_point_si32);
  my $result = rel_hum_from_t_dew_point_si32($t_dry_bulb, $t_dew_point);

=head2 rel_hum_from_t_wet_bulb_si32

Tells you the relative humidity when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it with a wet-bulb thermometer.

This form takes SI units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::rel_hum_from_t_wet_bulb_si32($t_dry_bulb, $t_wet_bulb, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<t_wet_bulb>

Wet-bulb temperature (what a thermometer with a wet cloth on its tip shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392, and not above the dry-bulb temperature.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Relative humidity, as a fraction. Unit: none.

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

A temperature is outside -100 to 200 or C<<< pressure >>> is 0 or below. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

C<<< t_wet_bulb >>> is above C<<< t_dry_bulb >>>, or the saturation pressure at the wet bulb is not below C<<< pressure >>>. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=back

Example:

  use Math::RiceMath::Psychro qw(rel_hum_from_t_wet_bulb_si32);
  my $result = rel_hum_from_t_wet_bulb_si32($t_dry_bulb, $t_wet_bulb, $pressure);

=head2 rel_hum_from_vap_pres_si32

Tells you how full of water the air is, as a fraction, when you know the vapour pressure. Use it to show a humidity that people know.

This form takes SI units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::rel_hum_from_vap_pres_si32($t_dry_bulb, $vap_pres);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<vap_pres>

Partial pressure of the water vapour in the air. Unit: Pa (IP: psi). Limits: 0 or more.

=back

A number. Relative humidity, as a fraction. Unit: none.

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< vap_pres >>> is negative, C<<< t_dry_bulb >>> is outside -100 to 200, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(rel_hum_from_vap_pres_si32);
  my $result = rel_hum_from_vap_pres_si32($t_dry_bulb, $vap_pres);

=head2 sat_air_enthalpy_si32

Tells you the heat content of air that is full of water, at a given temperature and pressure. Use it for cooling-coil and drying work.

This form takes SI units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::sat_air_enthalpy_si32($t_dry_bulb, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Enthalpy of saturated air per kg of dry air. Unit: J/kg (IP: Btu/lb).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

An input is outside its allowed range. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

The saturation pressure is not below C<<< pressure >>>. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=back

Example:

  use Math::RiceMath::Psychro qw(sat_air_enthalpy_si32);
  my $result = sat_air_enthalpy_si32($t_dry_bulb, $pressure);

=head2 sat_hum_ratio_si32

Tells you the most water that air can carry, in kg per kg of dry air, at a given temperature and pressure. Use it to know when air is full.

This form takes SI units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::sat_hum_ratio_si32($t_dry_bulb, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Humidity ratio of saturated air. Unit: kg/kg (IP: lb/lb).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

An input is outside its allowed range. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

The saturation pressure is not below C<<< pressure >>>. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=back

Example:

  use Math::RiceMath::Psychro qw(sat_hum_ratio_si32);
  my $result = sat_hum_ratio_si32($t_dry_bulb, $pressure);

=head2 sat_vap_pres_si32

Tells you the most water vapour that air can hold at a given temperature, written as a pressure. Use it as the base of most humidity work.

This form takes SI units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::sat_vap_pres_si32($t_dry_bulb);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=back

A number. Saturation vapour pressure. Unit: Pa (IP: psi).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< t_dry_bulb >>> is outside -100 to 200. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(sat_vap_pres_si32);
  my $result = sat_vap_pres_si32($t_dry_bulb);

=head2 sea_level_pressure_si32

Tells you what the pressure would be at sea level, when you know the pressure at your height. Use it to compare readings from places at different heights.

This form takes SI units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::sea_level_pressure_si32($station_pressure, $altitude, $t_dry_bulb);

Inputs, in call order:

=over 4

=item C<station_pressure>

Pressure that a barometer shows at the station. Unit: Pa (IP: psi). Limits: SI: no limit in the code; the tests cover 30000 to 110000.

=item C<altitude>

Height above sea level. Unit: m (IP: ft). Limits: no limit in the code; tested: -500 to 10000 m, -1000 to 30000 ft.

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: no limit in the code; the tests cover SI: -100 to 200; IP: -148 to 392.

=back

A number. Pressure reduced to sea level. Unit: Pa (IP: psi).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

The mean temperature of the air column, found from C<<< t_dry_bulb >>> and C<<< altitude >>>, is at or below absolute zero, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(sea_level_pressure_si32);
  my $result = sea_level_pressure_si32($station_pressure, $altitude, $t_dry_bulb);

=head2 specific_hum_from_hum_ratio_si32

Changes a humidity ratio into a specific humidity. The first counts water per kg of dry air. The second counts water per kg of moist air.

This form takes SI units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::specific_hum_from_hum_ratio_si32($hum_ratio);

Inputs, in call order:

=over 4

=item C<hum_ratio>

Humidity ratio (kg of water per kg of dry air). Unit: kg/kg (IP: lb/lb). Limits: 0 or more.

=back

A number. Specific humidity. Unit: kg/kg (IP: lb/lb).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< hum_ratio >>> is negative. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(specific_hum_from_hum_ratio_si32);
  my $result = specific_hum_from_hum_ratio_si32($hum_ratio);

=head2 standard_atm_pressure_si32

Tells you the air pressure of a standard atmosphere at a height above sea level. Use it when you have no barometer reading.

This form takes SI units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::standard_atm_pressure_si32($altitude);

Inputs, in call order:

=over 4

=item C<altitude>

Height above sea level. Unit: m (IP: ft). Limits: no limit in the code; tested: -500 to 10000 m, -1000 to 30000 ft.

=back

A number. Pressure of the standard atmosphere. Unit: Pa (IP: psi).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< altitude >>> is so high that the base of the formula is negative, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(standard_atm_pressure_si32);
  my $result = standard_atm_pressure_si32($altitude);

=head2 standard_atm_temperature_si32

Tells you the air temperature of a standard atmosphere at a height above sea level. Use it as a default when you have no measured temperature.

This form takes SI units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::standard_atm_temperature_si32($altitude);

Inputs, in call order:

=over 4

=item C<altitude>

Height above sea level. Unit: m (IP: ft). Limits: no limit in the code; tested: -500 to 10000 m, -1000 to 30000 ft.

=back

A number. Temperature of the standard atmosphere. Unit: degC (IP: degF).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=back

Example:

  use Math::RiceMath::Psychro qw(standard_atm_temperature_si32);
  my $result = standard_atm_temperature_si32($altitude);

=head2 station_pressure_si32

Tells you the pressure that a barometer shows at your height, when you know the sea-level pressure of a weather report. It is the reverse of C<<< sea_level_pressure >>>.

This form takes SI units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::station_pressure_si32($sea_level_pressure, $altitude, $t_dry_bulb);

Inputs, in call order:

=over 4

=item C<sea_level_pressure>

Pressure reduced to sea level. Unit: Pa (IP: psi). Limits: SI: no limit in the code; the tests cover 30000 to 110000.

=item C<altitude>

Height above sea level. Unit: m (IP: ft). Limits: no limit in the code; tested: -500 to 10000 m, -1000 to 30000 ft.

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: no limit in the code; the tests cover SI: -100 to 200; IP: -148 to 392.

=back

A number. Pressure at the station. Unit: Pa (IP: psi).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

The mean temperature of the air column, found from C<<< t_dry_bulb >>> and C<<< altitude >>>, is at or below absolute zero, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(station_pressure_si32);
  my $result = station_pressure_si32($sea_level_pressure, $altitude, $t_dry_bulb);

=head2 t_dew_point_from_hum_ratio_si32

Tells you the dew point when you know how much water the air holds by mass. Use it when your data is a humidity ratio.

This form takes SI units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::t_dew_point_from_hum_ratio_si32($t_dry_bulb, $hum_ratio, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<hum_ratio>

Humidity ratio (kg of water per kg of dry air). Unit: kg/kg (IP: lb/lb). Limits: 0 or more.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Dew-point temperature. Unit: degC (IP: degF).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< hum_ratio >>> is negative, C<<< pressure >>> is 0 or below, C<<< t_dry_bulb >>> is outside -100 to 200, or the vapour pressure has no dew point in -100 to 200. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::NoConvergence>

The search for the answer does not reach its aim. The search always ends, so this error is very rare. Fix: Check the inputs. Report the values on the issues page.

=back

Example:

  use Math::RiceMath::Psychro qw(t_dew_point_from_hum_ratio_si32);
  my $result = t_dew_point_from_hum_ratio_si32($t_dry_bulb, $hum_ratio, $pressure);

=head2 t_dew_point_from_rel_hum_si32

Tells you the temperature at which the air starts to drop water, when you know the temperature and the relative humidity. Use it to check if a wall or a pipe will get wet.

This form takes SI units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::t_dew_point_from_rel_hum_si32($t_dry_bulb, $rel_hum);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<rel_hum>

Relative humidity, as a fraction (0.5 means 50 %). Unit: none. Limits: 0 to 1.

=back

A number. Dew-point temperature. Unit: degC (IP: degF).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< t_dry_bulb >>> or C<<< rel_hum >>> is outside its range, or C<<< rel_hum >>> gives a vapour pressure below saturation at -100 degC. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::NoConvergence>

The search for the answer does not reach its aim. The search always ends, so this error is very rare. Fix: Check the inputs. Report the values on the issues page.

=back

Example:

  use Math::RiceMath::Psychro qw(t_dew_point_from_rel_hum_si32);
  my $result = t_dew_point_from_rel_hum_si32($t_dry_bulb, $rel_hum);

=head2 t_dew_point_from_t_wet_bulb_si32

Tells you the dew point when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

This form takes SI units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::t_dew_point_from_t_wet_bulb_si32($t_dry_bulb, $t_wet_bulb, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<t_wet_bulb>

Wet-bulb temperature (what a thermometer with a wet cloth on its tip shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392, and not above the dry-bulb temperature.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Dew-point temperature. Unit: degC (IP: degF).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

A temperature that the calculation needs is outside -100 to 200 degC, or C<<< pressure >>> is 0 or below. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

C<<< t_wet_bulb >>> is above C<<< t_dry_bulb >>>, or C<<< pressure >>> is not above the saturation pressure that the calculation needs. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=item C<Math::RiceMath::Psychro::Error::NoConvergence>

The search for the answer does not reach its aim. The search always ends, so this error is very rare. Fix: Check the inputs. Report the values on the issues page.

=back

Example:

  use Math::RiceMath::Psychro qw(t_dew_point_from_t_wet_bulb_si32);
  my $result = t_dew_point_from_t_wet_bulb_si32($t_dry_bulb, $t_wet_bulb, $pressure);

=head2 t_dew_point_from_vap_pres_si32

Tells you the dew point when you know the vapour pressure. Use it when your data is a pressure of water vapour.

This form takes SI units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::t_dew_point_from_vap_pres_si32($t_dry_bulb, $vap_pres);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<vap_pres>

Partial pressure of the water vapour in the air. Unit: Pa (IP: psi). Limits: SI: 0.0014051 to 1555074.

=back

A number. Dew-point temperature. Unit: degC (IP: degF).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< vap_pres >>> or C<<< t_dry_bulb >>> is outside its range. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::NoConvergence>

The search for the answer does not reach its aim. The search always ends, so this error is very rare. Fix: Check the inputs. Report the values on the issues page.

=back

Example:

  use Math::RiceMath::Psychro qw(t_dew_point_from_vap_pres_si32);
  my $result = t_dew_point_from_vap_pres_si32($t_dry_bulb, $vap_pres);

=head2 t_dry_bulb_from_enthalpy_and_hum_ratio_si32

Tells you the air temperature when you know the heat content and the humidity ratio. Use it to undo a moist-air enthalpy calculation.

This form takes SI units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::t_dry_bulb_from_enthalpy_and_hum_ratio_si32($enthalpy, $hum_ratio);

Inputs, in call order:

=over 4

=item C<enthalpy>

Enthalpy of the moist air (heat content) per kg of dry air. Unit: J/kg (IP: Btu/lb). Limits: no limit in the code; tested: -60000 to 2400000 J/kg, -15 to 1010 Btu/lb.

=item C<hum_ratio>

Humidity ratio (kg of water per kg of dry air). Unit: kg/kg (IP: lb/lb). Limits: 0 or more.

=back

A number. Dry-bulb temperature. Unit: degC (IP: degF).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< hum_ratio >>> is negative or the result is not finite. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(t_dry_bulb_from_enthalpy_and_hum_ratio_si32);
  my $result = t_dry_bulb_from_enthalpy_and_hum_ratio_si32($enthalpy, $hum_ratio);

=head2 t_dry_bulb_from_moist_air_volume_and_hum_ratio_si32

Tells you the air temperature when you know the volume of the air and the humidity ratio. Use it to undo a moist-air volume calculation.

This form takes SI units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::t_dry_bulb_from_moist_air_volume_and_hum_ratio_si32($volume, $hum_ratio, $pressure);

Inputs, in call order:

=over 4

=item C<volume>

Volume of the moist air per kg of dry air. Unit: m3/kg (IP: ft3/lb). Limits: SI: no limit in the code; the tests cover 0.5 to 1.5.

=item C<hum_ratio>

Humidity ratio (kg of water per kg of dry air). Unit: kg/kg (IP: lb/lb). Limits: 0 or more.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Dry-bulb temperature. Unit: degC (IP: degF).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< hum_ratio >>> is negative, C<<< pressure >>> is 0 or below, or the result is not finite. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(t_dry_bulb_from_moist_air_volume_and_hum_ratio_si32);
  my $result = t_dry_bulb_from_moist_air_volume_and_hum_ratio_si32($volume, $hum_ratio, $pressure);

=head2 t_wet_bulb_from_hum_ratio_si32

Tells you what a wet-bulb thermometer would show, when you know how much water the air holds by mass. Use it when your data is a humidity ratio.

This form takes SI units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::t_wet_bulb_from_hum_ratio_si32($t_dry_bulb, $hum_ratio, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<hum_ratio>

Humidity ratio (kg of water per kg of dry air). Unit: kg/kg (IP: lb/lb). Limits: 0 or more.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Wet-bulb temperature. Unit: degC (IP: degF).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< hum_ratio >>> is negative, C<<< pressure >>> is 0 or below, a temperature that the solver needs is outside -100 to 200 degC, or the vapour pressure has no dew point in that range. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::NoConvergence>

The search for the answer does not reach its aim. The search always ends, so this error is very rare. Fix: Check the inputs. Report the values on the issues page.

=back

Example:

  use Math::RiceMath::Psychro qw(t_wet_bulb_from_hum_ratio_si32);
  my $result = t_wet_bulb_from_hum_ratio_si32($t_dry_bulb, $hum_ratio, $pressure);

=head2 t_wet_bulb_from_rel_hum_si32

Tells you what a wet-bulb thermometer would show, when you know the temperature, the relative humidity and the pressure. Use it for cooling and heat-stress work.

This form takes SI units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::t_wet_bulb_from_rel_hum_si32($t_dry_bulb, $rel_hum, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<rel_hum>

Relative humidity, as a fraction (0.5 means 50 %). Unit: none. Limits: 0 to 1.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Wet-bulb temperature. Unit: degC (IP: degF).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< t_dry_bulb >>> or C<<< rel_hum >>> is outside its range, C<<< pressure >>> is 0 or below, or the solver needs a temperature outside -100 to 200 degC. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

The vapour pressure is not below C<<< pressure >>>. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=item C<Math::RiceMath::Psychro::Error::NoConvergence>

The search for the answer does not reach its aim. The search always ends, so this error is very rare. Fix: Check the inputs. Report the values on the issues page.

=back

Example:

  use Math::RiceMath::Psychro qw(t_wet_bulb_from_rel_hum_si32);
  my $result = t_wet_bulb_from_rel_hum_si32($t_dry_bulb, $rel_hum, $pressure);

=head2 t_wet_bulb_from_t_dew_point_si32

Tells you what a wet-bulb thermometer would show, when you know the dew point. Use it when a dew-point sensor is your source.

This form takes SI units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::t_wet_bulb_from_t_dew_point_si32($t_dry_bulb, $t_dew_point, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<t_dew_point>

Dew-point temperature (the temperature at which the air starts to drop water). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392, and not above the dry-bulb temperature.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Wet-bulb temperature. Unit: degC (IP: degF).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

A temperature that the calculation needs is outside -100 to 200 degC, or C<<< pressure >>> is 0 or below. Fix: Give a value inside the limits in the Inputs table.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

C<<< t_dew_point >>> is above C<<< t_dry_bulb >>>, or C<<< pressure >>> is not above the saturation pressure that the calculation needs. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

=item C<Math::RiceMath::Psychro::Error::NoConvergence>

The search for the answer does not reach its aim. The search always ends, so this error is very rare. Fix: Check the inputs. Report the values on the issues page.

=back

Example:

  use Math::RiceMath::Psychro qw(t_wet_bulb_from_t_dew_point_si32);
  my $result = t_wet_bulb_from_t_dew_point_si32($t_dry_bulb, $t_dew_point, $pressure);

=head2 vap_pres_from_hum_ratio_si32

Tells you the vapour pressure of the air when you know the humidity ratio and the air pressure. Use it to move from a mass view to a pressure view of the water.

This form takes SI units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::vap_pres_from_hum_ratio_si32($hum_ratio, $pressure);

Inputs, in call order:

=over 4

=item C<hum_ratio>

Humidity ratio (kg of water per kg of dry air). Unit: kg/kg (IP: lb/lb). Limits: 0 or more.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Vapour pressure. Unit: Pa (IP: psi).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< hum_ratio >>> is negative or C<<< pressure >>> is 0 or below. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(vap_pres_from_hum_ratio_si32);
  my $result = vap_pres_from_hum_ratio_si32($hum_ratio, $pressure);

=head2 vap_pres_from_rel_hum_si32

Tells you how much water vapour the air holds, as a pressure, when you know the temperature and the relative humidity. Use it when a sensor gives relative humidity.

This form takes SI units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::vap_pres_from_rel_hum_si32($t_dry_bulb, $rel_hum);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<rel_hum>

Relative humidity, as a fraction (0.5 means 50 %). Unit: none. Limits: 0 to 1.

=back

A number. Vapour pressure. Unit: Pa (IP: psi).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< t_dry_bulb >>> or C<<< rel_hum >>> is outside its range. A common cause is 50 for 50 %. Pass 0.5. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(vap_pres_from_rel_hum_si32);
  my $result = vap_pres_from_rel_hum_si32($t_dry_bulb, $rel_hum);

=head2 vap_pres_from_t_dew_point_si32

Tells you how much water vapour the air holds when you know its dew point. Use it when a dew-point sensor is your source.

This form takes SI units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::vap_pres_from_t_dew_point_si32($t_dew_point);

Inputs, in call order:

=over 4

=item C<t_dew_point>

Dew-point temperature (the temperature at which the air starts to drop water). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=back

A number. Vapour pressure. Unit: Pa (IP: psi).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< t_dew_point >>> is outside -100 to 200. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(vap_pres_from_t_dew_point_si32);
  my $result = vap_pres_from_t_dew_point_si32($t_dew_point);

=head2 vapor_pressure_deficit_si32

Tells you how much more water vapour the air could still take. Use it for plants, drying and other work where dryness of the air matters.

This form takes SI units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::vapor_pressure_deficit_si32($t_dry_bulb, $hum_ratio, $pressure);

Inputs, in call order:

=over 4

=item C<t_dry_bulb>

Dry-bulb temperature (the air temperature that an ordinary thermometer shows). Unit: degC (IP: degF). Limits: SI: -100 to 200; IP: -148 to 392.

=item C<hum_ratio>

Humidity ratio (kg of water per kg of dry air). Unit: kg/kg (IP: lb/lb). Limits: 0 or more.

=item C<pressure>

Total air pressure. Unit: Pa (IP: psi). Limits: above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi.

=back

A number. Vapour pressure deficit. Unit: Pa (IP: psi).

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

C<<< t_dry_bulb >>> is outside its range, C<<< hum_ratio >>> is negative, or C<<< pressure >>> is 0 or below. Fix: Give a value inside the limits in the Inputs table.

=back

Example:

  use Math::RiceMath::Psychro qw(vapor_pressure_deficit_si32);
  my $result = vapor_pressure_deficit_si32($t_dry_bulb, $hum_ratio, $pressure);

=head2 t_celsius_from_t_kelvin_si32

Changes a temperature from kelvin to degrees Celsius. Use it to show an absolute temperature in a common scale.

This form takes SI units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::t_celsius_from_t_kelvin_si32($t_kelvin);

Inputs, in call order:

=over 4

=item C<t_kelvin>

Temperature in kelvin. Unit: K. Limits: no limit in the code; the tests cover 173.15 to 473.15.

=back

A number. Temperature in degrees Celsius. Unit: degC.

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=back

Example:

  use Math::RiceMath::Psychro qw(t_celsius_from_t_kelvin_si32);
  my $result = t_celsius_from_t_kelvin_si32($t_kelvin);

=head2 t_kelvin_from_t_celsius_si32

Changes a temperature from degrees Celsius to kelvin. Use it when a formula needs absolute temperature.

This form takes SI units (32-bit numbers).

  my $result = Math::RiceMath::Psychro::t_kelvin_from_t_celsius_si32($t_celsius);

Inputs, in call order:

=over 4

=item C<t_celsius>

Temperature in degrees Celsius. Unit: degC. Limits: no limit in the code; the tests cover -100 to 200.

=back

A number. Temperature in kelvin. Unit: K.

Errors thrown:

=over 4

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite. Fix: Give a finite number.

=back

Example:

  use Math::RiceMath::Psychro qw(t_kelvin_from_t_celsius_si32);
  my $result = t_kelvin_from_t_celsius_si32($t_celsius);

=head1 ERRORS

A function that cannot give a result throws an object.
Its class is a subclass of C<Math::RiceMath::Psychro::Error>.
Catch it with C<eval>, then test it with C<isa>:

  use strict;
  use warnings;
  use Math::RiceMath::Psychro qw(vap_pres_from_rel_hum_si);

  # 50 is wrong: relative humidity is a fraction from 0 to 1.
  if ( !eval { vap_pres_from_rel_hum_si( 25, 50 ); 1 } ) {
      my $error = $@;
      die $error
          if !( ref $error && $error->isa('Math::RiceMath::Psychro::Error::OutOfRange') );
      print "bad input: ", $error->field, "\n";
  }

This program prints C<bad input: rel_hum>.

These classes exist:

=over 4

=item C<Math::RiceMath::Psychro::Error::OutOfRange>

An input is outside its limits.

=item C<Math::RiceMath::Psychro::Error::InconsistentInputs>

The inputs do not make one possible state of air.

=item C<Math::RiceMath::Psychro::Error::NonFinite>

An input is NaN (not a number) or infinite.

=item C<Math::RiceMath::Psychro::Error::NoConvergence>

A search for the answer did not reach its aim.

=item C<Math::RiceMath::Psychro::Error::NullPointer>

The C library got no place for a result.
The Perl module always gives one.

=item C<Math::RiceMath::Psychro::Error::LibraryNotFound>

Perl cannot find the C library.
This error occurs at the C<use> line.
Build the library, or set C<RICEMATH_PSYCHRO_LIB>.

=back

Each error object has these methods:

=over 4

=item C<status>

The status number from the C library.

=item C<kind>

The number of the error kind.

=item C<kind_name>

The name of the error kind, for example C<out_of_range>.

=item C<field>

The name of the bad input.
It can be undefined.

=item C<position>

The position of the bad input, from 0.
It can be undefined.

=back

An error object prints as a short message.

=head1 NUMBER TYPES AND ACCURACY

The C<_si> and C<_ip> functions use 64-bit numbers.
A result has about 15 correct digits.

The C<_si32> and C<_ip32> functions use 32-bit numbers.
A result has about 7 correct digits.
Perl gets the 32-bit value as a normal Perl number.

A function with one result gives a number.
A function with more results gives a hash reference.

The results of the Perl module are the results of the Rust core, bit for bit.
The Rust core was compared with a calculation with 50 digits,
with PsychroLib values, with table values and, for five functions, with CoolProp values.
In the largest comparison, every result was inside its limit:

=over 4

=item *

The largest relative error of a result that is not near 0 was 5.2e-10
(the function C<t_dew_point_from_hum_ratio>, SI).

=item *

The largest absolute error was 8.8e-7 J/kg, on an enthalpy of about 50000 J/kg.
The relative error there was 2e-14.

=item *

The temperature conversions are exact up to 2.8e-14 degrees.

=back

The equations are those that PsychroLib implements.
ASHRAE does not certify, approve or endorse this library.
The library does not replace a check of the result by a qualified person.

=head1 SEE ALSO

L<Math::RiceMath::Psychro::Error>, L<Math::RiceMath::Psychro::FFI>, L<Math::RiceMath>,
L<FFI::Platypus>.

Full documentation:
L<https://github.com/ricemath/ricemath-psychro/blob/HEAD/docs/perl.md>.

Home page: L<https://ricemath.com/>.

=head1 SUPPORT

Ask a question or report a fault on the issues page:
L<https://github.com/ricemath/ricemath-psychro/issues>.

The documentation is also on MetaCPAN:
L<https://metacpan.org/pod/Math::RiceMath::Psychro>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>

=head1 COPYRIGHT AND LICENSE

Copyright (c) 2026 Kevin J. Rice.

This library is free software.
You can use it under the terms of the MIT licence or the Apache Licence 2.0, at your option
(C<MIT OR Apache-2.0>).

Home page of the author: L<https://justanyone.com>.

=cut
