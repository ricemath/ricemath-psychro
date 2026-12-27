# Psychrometrics for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-psychro/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-psychro/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-psychro/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-psychro/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-psychro/blob/main/docs/c-api.md) | [Ada](https://github.com/ricemath/ricemath-psychro/blob/main/docs/ada.md) | [Excel](https://github.com/ricemath/ricemath-psychro/blob/main/docs/excel.md) | [R](https://github.com/ricemath/ricemath-psychro/blob/main/r/README.md) | [COBOL](https://github.com/ricemath/ricemath-psychro/blob/main/cobol/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-psychro/blob/main/csharp/README.md) | [Perl](https://github.com/ricemath/ricemath-psychro/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-psychro/blob/main/java/README.md) | [Fortran](https://github.com/ricemath/ricemath-psychro/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-psychro/blob/main/docs/matlab.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#kotlin) | [PHP (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#vb)

Air always holds some water. `ricemath-psychro` is a library that does the sums about air and the water in it. These sums have the name psychrometrics. You give the library a few facts, such as the air temperature and the relative humidity. It gives you other facts, such as the temperature at which water starts to drop out of the air. People who design heating and cooling systems use it, and so do people who work on weather, greenhouses and drying rooms. For example, a room is at 25 degrees Celsius with 50 % relative humidity. Water starts to drop on any surface in that room that is colder than 13.9 degrees Celsius, so you know if a cold pipe will get wet.

`Math::RiceMath::Psychro` is the Perl module of this library. It has the 45 functions of the library. Perl calls the compiled C library through [FFI::Platypus](https://metacpan.org/pod/FFI::Platypus). FFI means "foreign function interface": a way to call code that is not written in Perl. You need no knowledge of C or Rust to call the functions.

## Missing bulk statistics

Bulk summary, limits, histogram, group statistics and statistics merge are not offered yet for
`moist_air_enthalpy`, `t_dry_bulb_from_enthalpy_and_hum_ratio`, `moist_air_volume`,
`moist_air_density`, `dry_air_density` and `hum_ratio_from_vap_pres`.
See [bulk data](../docs/guide/bulk-data.md) for the six function names and available bindings.

## Install

The module is not on CPAN yet. Until then, build it from the source. You need a copy of this repository, Rust (`cargo`), Perl 5.20 or newer and FFI::Platypus 2.00 or newer.

1. Build the C library: `cargo build --release -p ricemath-psychro-capi`
2. Set the environment variable `RICEMATH_PSYCHRO_LIB` to the full path of the library file that step 1 made in `target/release/`. The file is `libricemath_psychro_capi.so`, `libricemath_psychro_capi.dylib` or `ricemath_psychro_capi.dll`.
3. Set `PERL5LIB` to the folder `perl/lib` of the copy, or run your script with `perl -Iperl/lib script.pl`.

When the package is on CPAN, this command installs it:

```text
cpanm Math::RiceMath::Psychro
```

The module page will be on MetaCPAN: [https://metacpan.org/pod/Math::RiceMath::Psychro](https://metacpan.org/pod/Math::RiceMath::Psychro).

## Setup

1. Build the C library: `cargo build --release -p ricemath-psychro-capi`.
2. Install FFI::Platypus 2.00 or newer. The tests use Test2::V0. You need Perl 5.20 or newer, Linux or macOS, and the Rust tool `cargo` to build the C library.
3. Set `RICEMATH_PSYCHRO_LIB` to the library file, or leave it unset. If it is unset, the module searches `Alien::RiceMath`, the share directory, `FFI::CheckLib`, the system library directories and `target/release` of the repository. The file name is `libricemath_psychro_capi.so`, `.dylib` on macOS, or `ricemath_psychro_capi.dll` on Windows.
4. Run a script with `perl -Iperl/lib script.pl`.

To build from a repository checkout, run these commands in its root folder:

```sh
cpanm FFI::Platypus
cargo build --release -p ricemath-psychro-capi
```

## API

Each function takes plain numbers in the order of the Arguments column. The `_ip` functions take IP units (double). The `_si` functions take SI units. The `_ip32` and `_si32` functions use single precision, and the result is the 32-bit value widened to a Perl number. A function with one output gives a number. A function with more outputs gives a hash reference. Import a name with `use Math::RiceMath::Psychro qw(name)`.

| Function (IP, double) | SI | IP single | SI single | Arguments | Result |
|---|---|---|---|---|---|
| `calc_from_rel_hum_ip` | `calc_from_rel_hum_si` | `calc_from_rel_hum_ip32` | `calc_from_rel_hum_si32` | `t_dry_bulb`, `rel_hum`, `pressure` | hash reference: `hum_ratio`, `t_wet_bulb`, `t_dew_point`, `vap_pres`, `moist_air_enthalpy`, `moist_air_volume`, `degree_of_saturation` |
| `calc_from_t_dew_point_ip` | `calc_from_t_dew_point_si` | `calc_from_t_dew_point_ip32` | `calc_from_t_dew_point_si32` | `t_dry_bulb`, `t_dew_point`, `pressure` | hash reference: `hum_ratio`, `t_wet_bulb`, `rel_hum`, `vap_pres`, `moist_air_enthalpy`, `moist_air_volume`, `degree_of_saturation` |
| `calc_from_t_wet_bulb_ip` | `calc_from_t_wet_bulb_si` | `calc_from_t_wet_bulb_ip32` | `calc_from_t_wet_bulb_si32` | `t_dry_bulb`, `t_wet_bulb`, `pressure` | hash reference: `hum_ratio`, `t_dew_point`, `rel_hum`, `vap_pres`, `moist_air_enthalpy`, `moist_air_volume`, `degree_of_saturation` |
| `degree_of_saturation_ip` | `degree_of_saturation_si` | `degree_of_saturation_ip32` | `degree_of_saturation_si32` | `t_dry_bulb`, `hum_ratio`, `pressure` | number `degree_of_saturation` |
| `dry_air_density_ip` | `dry_air_density_si` | `dry_air_density_ip32` | `dry_air_density_si32` | `t_dry_bulb`, `pressure` | number `dry_air_density` |
| `dry_air_enthalpy_ip` | `dry_air_enthalpy_si` | `dry_air_enthalpy_ip32` | `dry_air_enthalpy_si32` | `t_dry_bulb` | number `dry_air_enthalpy` |
| `dry_air_volume_ip` | `dry_air_volume_si` | `dry_air_volume_ip32` | `dry_air_volume_si32` | `t_dry_bulb`, `pressure` | number `dry_air_volume` |
| `hum_ratio_from_enthalpy_and_t_dry_bulb_ip` | `hum_ratio_from_enthalpy_and_t_dry_bulb_si` | `hum_ratio_from_enthalpy_and_t_dry_bulb_ip32` | `hum_ratio_from_enthalpy_and_t_dry_bulb_si32` | `enthalpy`, `t_dry_bulb` | number `hum_ratio` |
| `hum_ratio_from_rel_hum_ip` | `hum_ratio_from_rel_hum_si` | `hum_ratio_from_rel_hum_ip32` | `hum_ratio_from_rel_hum_si32` | `t_dry_bulb`, `rel_hum`, `pressure` | number `hum_ratio` |
| `hum_ratio_from_specific_hum_ip` | `hum_ratio_from_specific_hum_si` | `hum_ratio_from_specific_hum_ip32` | `hum_ratio_from_specific_hum_si32` | `specific_hum` | number `hum_ratio` |
| `hum_ratio_from_t_dew_point_ip` | `hum_ratio_from_t_dew_point_si` | `hum_ratio_from_t_dew_point_ip32` | `hum_ratio_from_t_dew_point_si32` | `t_dew_point`, `pressure` | number `hum_ratio` |
| `hum_ratio_from_t_wet_bulb_ip` | `hum_ratio_from_t_wet_bulb_si` | `hum_ratio_from_t_wet_bulb_ip32` | `hum_ratio_from_t_wet_bulb_si32` | `t_dry_bulb`, `t_wet_bulb`, `pressure` | number `hum_ratio` |
| `hum_ratio_from_vap_pres_ip` | `hum_ratio_from_vap_pres_si` | `hum_ratio_from_vap_pres_ip32` | `hum_ratio_from_vap_pres_si32` | `vap_pres`, `pressure` | number `hum_ratio` |
| `moist_air_density_ip` | `moist_air_density_si` | `moist_air_density_ip32` | `moist_air_density_si32` | `t_dry_bulb`, `hum_ratio`, `pressure` | number `moist_air_density` |
| `moist_air_enthalpy_ip` | `moist_air_enthalpy_si` | `moist_air_enthalpy_ip32` | `moist_air_enthalpy_si32` | `t_dry_bulb`, `hum_ratio` | number `moist_air_enthalpy` |
| `moist_air_volume_ip` | `moist_air_volume_si` | `moist_air_volume_ip32` | `moist_air_volume_si32` | `t_dry_bulb`, `hum_ratio`, `pressure` | number `moist_air_volume` |
| `rel_hum_from_hum_ratio_ip` | `rel_hum_from_hum_ratio_si` | `rel_hum_from_hum_ratio_ip32` | `rel_hum_from_hum_ratio_si32` | `t_dry_bulb`, `hum_ratio`, `pressure` | number `rel_hum` |
| `rel_hum_from_t_dew_point_ip` | `rel_hum_from_t_dew_point_si` | `rel_hum_from_t_dew_point_ip32` | `rel_hum_from_t_dew_point_si32` | `t_dry_bulb`, `t_dew_point` | number `rel_hum` |
| `rel_hum_from_t_wet_bulb_ip` | `rel_hum_from_t_wet_bulb_si` | `rel_hum_from_t_wet_bulb_ip32` | `rel_hum_from_t_wet_bulb_si32` | `t_dry_bulb`, `t_wet_bulb`, `pressure` | number `rel_hum` |
| `rel_hum_from_vap_pres_ip` | `rel_hum_from_vap_pres_si` | `rel_hum_from_vap_pres_ip32` | `rel_hum_from_vap_pres_si32` | `t_dry_bulb`, `vap_pres` | number `rel_hum` |
| `sat_air_enthalpy_ip` | `sat_air_enthalpy_si` | `sat_air_enthalpy_ip32` | `sat_air_enthalpy_si32` | `t_dry_bulb`, `pressure` | number `sat_air_enthalpy` |
| `sat_hum_ratio_ip` | `sat_hum_ratio_si` | `sat_hum_ratio_ip32` | `sat_hum_ratio_si32` | `t_dry_bulb`, `pressure` | number `sat_hum_ratio` |
| `sat_vap_pres_ip` | `sat_vap_pres_si` | `sat_vap_pres_ip32` | `sat_vap_pres_si32` | `t_dry_bulb` | number `sat_vap_pres` |
| `sea_level_pressure_ip` | `sea_level_pressure_si` | `sea_level_pressure_ip32` | `sea_level_pressure_si32` | `station_pressure`, `altitude`, `t_dry_bulb` | number `sea_level_pressure` |
| `specific_hum_from_hum_ratio_ip` | `specific_hum_from_hum_ratio_si` | `specific_hum_from_hum_ratio_ip32` | `specific_hum_from_hum_ratio_si32` | `hum_ratio` | number `specific_hum` |
| `standard_atm_pressure_ip` | `standard_atm_pressure_si` | `standard_atm_pressure_ip32` | `standard_atm_pressure_si32` | `altitude` | number `standard_atm_pressure` |
| `standard_atm_temperature_ip` | `standard_atm_temperature_si` | `standard_atm_temperature_ip32` | `standard_atm_temperature_si32` | `altitude` | number `standard_atm_temperature` |
| `station_pressure_ip` | `station_pressure_si` | `station_pressure_ip32` | `station_pressure_si32` | `sea_level_pressure`, `altitude`, `t_dry_bulb` | number `station_pressure` |
| `t_dew_point_from_hum_ratio_ip` | `t_dew_point_from_hum_ratio_si` | `t_dew_point_from_hum_ratio_ip32` | `t_dew_point_from_hum_ratio_si32` | `t_dry_bulb`, `hum_ratio`, `pressure` | number `t_dew_point` |
| `t_dew_point_from_rel_hum_ip` | `t_dew_point_from_rel_hum_si` | `t_dew_point_from_rel_hum_ip32` | `t_dew_point_from_rel_hum_si32` | `t_dry_bulb`, `rel_hum` | number `t_dew_point` |
| `t_dew_point_from_t_wet_bulb_ip` | `t_dew_point_from_t_wet_bulb_si` | `t_dew_point_from_t_wet_bulb_ip32` | `t_dew_point_from_t_wet_bulb_si32` | `t_dry_bulb`, `t_wet_bulb`, `pressure` | number `t_dew_point` |
| `t_dew_point_from_vap_pres_ip` | `t_dew_point_from_vap_pres_si` | `t_dew_point_from_vap_pres_ip32` | `t_dew_point_from_vap_pres_si32` | `t_dry_bulb`, `vap_pres` | number `t_dew_point` |
| `t_dry_bulb_from_enthalpy_and_hum_ratio_ip` | `t_dry_bulb_from_enthalpy_and_hum_ratio_si` | `t_dry_bulb_from_enthalpy_and_hum_ratio_ip32` | `t_dry_bulb_from_enthalpy_and_hum_ratio_si32` | `enthalpy`, `hum_ratio` | number `t_dry_bulb` |
| `t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip` | `t_dry_bulb_from_moist_air_volume_and_hum_ratio_si` | `t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip32` | `t_dry_bulb_from_moist_air_volume_and_hum_ratio_si32` | `volume`, `hum_ratio`, `pressure` | number `t_dry_bulb` |
| `t_fahrenheit_from_t_rankine_ip` | - | `t_fahrenheit_from_t_rankine_ip32` | - | `t_rankine` | number `t_fahrenheit` |
| `t_rankine_from_t_fahrenheit_ip` | - | `t_rankine_from_t_fahrenheit_ip32` | - | `t_fahrenheit` | number `t_rankine` |
| `t_wet_bulb_from_hum_ratio_ip` | `t_wet_bulb_from_hum_ratio_si` | `t_wet_bulb_from_hum_ratio_ip32` | `t_wet_bulb_from_hum_ratio_si32` | `t_dry_bulb`, `hum_ratio`, `pressure` | number `t_wet_bulb` |
| `t_wet_bulb_from_rel_hum_ip` | `t_wet_bulb_from_rel_hum_si` | `t_wet_bulb_from_rel_hum_ip32` | `t_wet_bulb_from_rel_hum_si32` | `t_dry_bulb`, `rel_hum`, `pressure` | number `t_wet_bulb` |
| `t_wet_bulb_from_t_dew_point_ip` | `t_wet_bulb_from_t_dew_point_si` | `t_wet_bulb_from_t_dew_point_ip32` | `t_wet_bulb_from_t_dew_point_si32` | `t_dry_bulb`, `t_dew_point`, `pressure` | number `t_wet_bulb` |
| `vap_pres_from_hum_ratio_ip` | `vap_pres_from_hum_ratio_si` | `vap_pres_from_hum_ratio_ip32` | `vap_pres_from_hum_ratio_si32` | `hum_ratio`, `pressure` | number `vap_pres` |
| `vap_pres_from_rel_hum_ip` | `vap_pres_from_rel_hum_si` | `vap_pres_from_rel_hum_ip32` | `vap_pres_from_rel_hum_si32` | `t_dry_bulb`, `rel_hum` | number `vap_pres` |
| `vap_pres_from_t_dew_point_ip` | `vap_pres_from_t_dew_point_si` | `vap_pres_from_t_dew_point_ip32` | `vap_pres_from_t_dew_point_si32` | `t_dew_point` | number `vap_pres` |
| `vapor_pressure_deficit_ip` | `vapor_pressure_deficit_si` | `vapor_pressure_deficit_ip32` | `vapor_pressure_deficit_si32` | `t_dry_bulb`, `hum_ratio`, `pressure` | number `vapor_pressure_deficit` |
| - | `t_celsius_from_t_kelvin_si` | - | `t_celsius_from_t_kelvin_si32` | `t_kelvin` | number `t_celsius` |
| - | `t_kelvin_from_t_celsius_si` | - | `t_kelvin_from_t_celsius_si32` | `t_celsius` | number `t_kelvin` |

## Quick start

This program calculates some properties of air, then catches an error. It is the script `perl/examples/example.pl`:

```perl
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
```

The output of a run:

<!-- expected output of perl/examples/example.pl -->
```text
sat_vap_pres_ip(70): 0.363277
hum_ratio_from_rel_hum_si(25, 0.5, 101325): 0.009881
t_dew_point_from_rel_hum_ip(75, 0.5): 55.1199
standard_atm_pressure_si(1000): 89874.52
calc_from_rel_hum_ip(75, 0.5, 14.696): hum_ratio=0.0092
calc_from_rel_hum_ip(75, 0.5, 14.696): t_dew_point=55.1199
calc_from_rel_hum_ip(75, 0.5, 14.696): t_wet_bulb=62.5530
caught: Math::RiceMath::Psychro::Error::OutOfRange (field vap_pres)
```

This short program shows how to catch an error:

```perl
use strict;
use warnings;
use Math::RiceMath::Psychro qw(vap_pres_from_rel_hum_si);

# 50 is wrong: relative humidity is a fraction from 0 to 1.
if ( !eval { vap_pres_from_rel_hum_si( 25, 50 ); 1 } ) {
    my $error = $@;
    die $error if !( ref $error && $error->isa('Math::RiceMath::Psychro::Error::OutOfRange') );
    print "bad input: ", $error->field, "\n";
}
```

Output:

```text
bad input: rel_hum
```

## Functions

Each function has a short name in the table. Add one of these endings to make the Perl name:

- `_si`: SI units (degrees Celsius, pascals, kilograms, metres).
- `_ip`: IP (inch-pound) units (degrees Fahrenheit, psi, pounds, feet).
- `_si32` and `_ip32`: the same units, with 32-bit numbers.

| Group | Functions |
|---|---|
| Temperature scales | [`t_kelvin_from_t_celsius`](#t_kelvin_from_t_celsius), [`t_celsius_from_t_kelvin`](#t_celsius_from_t_kelvin), [`t_rankine_from_t_fahrenheit`](#t_rankine_from_t_fahrenheit), [`t_fahrenheit_from_t_rankine`](#t_fahrenheit_from_t_rankine) |
| Saturation and vapour pressure | [`sat_vap_pres`](#sat_vap_pres), [`vap_pres_from_rel_hum`](#vap_pres_from_rel_hum), [`rel_hum_from_vap_pres`](#rel_hum_from_vap_pres), [`vap_pres_from_t_dew_point`](#vap_pres_from_t_dew_point), [`vap_pres_from_hum_ratio`](#vap_pres_from_hum_ratio), [`vapor_pressure_deficit`](#vapor_pressure_deficit) |
| Humidity conversions | [`hum_ratio_from_vap_pres`](#hum_ratio_from_vap_pres), [`hum_ratio_from_rel_hum`](#hum_ratio_from_rel_hum), [`rel_hum_from_hum_ratio`](#rel_hum_from_hum_ratio), [`hum_ratio_from_t_dew_point`](#hum_ratio_from_t_dew_point), [`hum_ratio_from_t_wet_bulb`](#hum_ratio_from_t_wet_bulb), [`specific_hum_from_hum_ratio`](#specific_hum_from_hum_ratio), [`hum_ratio_from_specific_hum`](#hum_ratio_from_specific_hum), [`sat_hum_ratio`](#sat_hum_ratio), [`degree_of_saturation`](#degree_of_saturation) |
| Dew point | [`t_dew_point_from_rel_hum`](#t_dew_point_from_rel_hum), [`t_dew_point_from_vap_pres`](#t_dew_point_from_vap_pres), [`t_dew_point_from_hum_ratio`](#t_dew_point_from_hum_ratio), [`t_dew_point_from_t_wet_bulb`](#t_dew_point_from_t_wet_bulb) |
| Wet bulb | [`t_wet_bulb_from_rel_hum`](#t_wet_bulb_from_rel_hum), [`t_wet_bulb_from_hum_ratio`](#t_wet_bulb_from_hum_ratio), [`t_wet_bulb_from_t_dew_point`](#t_wet_bulb_from_t_dew_point) |
| Relative humidity | [`rel_hum_from_t_dew_point`](#rel_hum_from_t_dew_point), [`rel_hum_from_t_wet_bulb`](#rel_hum_from_t_wet_bulb) |
| Moist-air properties | [`dry_air_enthalpy`](#dry_air_enthalpy), [`dry_air_volume`](#dry_air_volume), [`dry_air_density`](#dry_air_density), [`moist_air_enthalpy`](#moist_air_enthalpy), [`t_dry_bulb_from_enthalpy_and_hum_ratio`](#t_dry_bulb_from_enthalpy_and_hum_ratio), [`hum_ratio_from_enthalpy_and_t_dry_bulb`](#hum_ratio_from_enthalpy_and_t_dry_bulb), [`moist_air_volume`](#moist_air_volume), [`t_dry_bulb_from_moist_air_volume_and_hum_ratio`](#t_dry_bulb_from_moist_air_volume_and_hum_ratio), [`moist_air_density`](#moist_air_density), [`sat_air_enthalpy`](#sat_air_enthalpy) |
| Atmosphere and station pressure | [`standard_atm_pressure`](#standard_atm_pressure), [`standard_atm_temperature`](#standard_atm_temperature), [`station_pressure`](#station_pressure), [`sea_level_pressure`](#sea_level_pressure) |
| Complete states | [`calc_from_rel_hum`](#calc_from_rel_hum), [`calc_from_t_dew_point`](#calc_from_t_dew_point), [`calc_from_t_wet_bulb`](#calc_from_t_wet_bulb) |

### `t_kelvin_from_t_celsius`

**In plain words:** Changes a temperature from degrees Celsius to kelvin. Use it when a formula needs absolute temperature.

**Call:**

```perl
my $result = Math::RiceMath::Psychro::t_kelvin_from_t_celsius_si($t_celsius);
my $result = Math::RiceMath::Psychro::t_kelvin_from_t_celsius_si32($t_celsius);
```

Give the inputs in the order of the Inputs table. Names that end in `32` use 32-bit numbers. This function has SI forms only.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_celsius` | number | degC | Temperature in degrees Celsius | no limit in the code; the tests cover -100 to 200 |

**Result:** A number. Temperature in kelvin. Unit: K.

**Errors:**

- `Math::RiceMath::Psychro::Error::NonFinite`: An input is NaN (not a number) or infinite. Fix: Give a finite number.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Psychro qw(t_kelvin_from_t_celsius_si);

printf "si: %.6g\n", t_kelvin_from_t_celsius_si(25);
```

Output:

```text
si: 298.15
```

**Method:** It adds 273.15 to the input.

### `t_celsius_from_t_kelvin`

**In plain words:** Changes a temperature from kelvin to degrees Celsius. Use it to show an absolute temperature in a common scale.

**Call:**

```perl
my $result = Math::RiceMath::Psychro::t_celsius_from_t_kelvin_si($t_kelvin);
my $result = Math::RiceMath::Psychro::t_celsius_from_t_kelvin_si32($t_kelvin);
```

Give the inputs in the order of the Inputs table. Names that end in `32` use 32-bit numbers. This function has SI forms only.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_kelvin` | number | K | Temperature in kelvin | no limit in the code; the tests cover 173.15 to 473.15 |

**Result:** A number. Temperature in degrees Celsius. Unit: degC.

**Errors:**

- `Math::RiceMath::Psychro::Error::NonFinite`: An input is NaN (not a number) or infinite. Fix: Give a finite number.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Psychro qw(t_celsius_from_t_kelvin_si);

printf "si: %.6g\n", t_celsius_from_t_kelvin_si(298.15);
```

Output:

```text
si: 25
```

**Method:** It subtracts 273.15 from the input.

### `t_rankine_from_t_fahrenheit`

**In plain words:** Changes a temperature from degrees Fahrenheit to degrees Rankine. Use it for work in inch-pound (IP) units.

**Call:**

```perl
my $result = Math::RiceMath::Psychro::t_rankine_from_t_fahrenheit_ip($t_fahrenheit);
my $result = Math::RiceMath::Psychro::t_rankine_from_t_fahrenheit_ip32($t_fahrenheit);
```

Give the inputs in the order of the Inputs table. Names that end in `32` use 32-bit numbers. This function has IP forms only.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_fahrenheit` | number | degF | Temperature in degrees Fahrenheit | no limit in the code; the tests cover -148 to 392 |

**Result:** A number. Temperature in degrees Rankine. Unit: degR.

**Errors:**

- `Math::RiceMath::Psychro::Error::NonFinite`: An input is NaN (not a number) or infinite. Fix: Give a finite number.
- `Math::RiceMath::Psychro::Error::OutOfRange`: The shift gives a result that is not finite. Fix: Give a value inside the limits in the Inputs table.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Psychro qw(t_rankine_from_t_fahrenheit_ip);

printf "ip: %.6g\n", t_rankine_from_t_fahrenheit_ip(77);
```

Output:

```text
ip: 536.67
```

**Method:** It adds 459.67 to the input.

### `t_fahrenheit_from_t_rankine`

**In plain words:** Changes a temperature from degrees Rankine to degrees Fahrenheit. Use it to show an absolute IP temperature in a common scale.

**Call:**

```perl
my $result = Math::RiceMath::Psychro::t_fahrenheit_from_t_rankine_ip($t_rankine);
my $result = Math::RiceMath::Psychro::t_fahrenheit_from_t_rankine_ip32($t_rankine);
```

Give the inputs in the order of the Inputs table. Names that end in `32` use 32-bit numbers. This function has IP forms only.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_rankine` | number | degR | Temperature in degrees Rankine | no limit in the code; the tests cover 311.67 to 851.67 |

**Result:** A number. Temperature in degrees Fahrenheit. Unit: degF.

**Errors:**

- `Math::RiceMath::Psychro::Error::NonFinite`: An input is NaN (not a number) or infinite. Fix: Give a finite number.
- `Math::RiceMath::Psychro::Error::OutOfRange`: The shift gives a result that is not finite. Fix: Give a value inside the limits in the Inputs table.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Psychro qw(t_fahrenheit_from_t_rankine_ip);

printf "ip: %.6g\n", t_fahrenheit_from_t_rankine_ip(536.67);
```

Output:

```text
ip: 77
```

**Method:** It subtracts 459.67 from the input.

### `sat_vap_pres`

**In plain words:** Tells you the most water vapour that air can hold at a given temperature, written as a pressure. Use it as the base of most humidity work.

**Call:**

```perl
my $result = Math::RiceMath::Psychro::sat_vap_pres_si($t_dry_bulb);
my $result = Math::RiceMath::Psychro::sat_vap_pres_ip($t_dry_bulb);
my $result = Math::RiceMath::Psychro::sat_vap_pres_si32($t_dry_bulb);
my $result = Math::RiceMath::Psychro::sat_vap_pres_ip32($t_dry_bulb);
```

Give the inputs in the order of the Inputs table. Names that end in `32` use 32-bit numbers.

**Inputs:**

The limits and messages below give SI numbers. In the IP forms, the temperature limits are -148 to 392 degF.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | degC (IP: degF) | Dry-bulb temperature (the air temperature that an ordinary thermometer shows) | SI: -100 to 200; IP: -148 to 392 |

**Result:** A number. Saturation vapour pressure. Unit: Pa (IP: psi).

**Errors:**

- `Math::RiceMath::Psychro::Error::NonFinite`: An input is NaN (not a number) or infinite. Fix: Give a finite number.
- `Math::RiceMath::Psychro::Error::OutOfRange`: `t_dry_bulb` is outside -100 to 200. Fix: Give a value inside the limits in the Inputs table.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Psychro qw(sat_vap_pres_si sat_vap_pres_ip);

printf "si: %.6g\n", sat_vap_pres_si(25);
printf "ip: %.6g\n", sat_vap_pres_ip(77);
```

Output:

```text
si: 3169.22
ip: 0.459656
```

**Method:** It evaluates the published saturation-pressure formulas, one for ice and one for liquid water.

### `vap_pres_from_rel_hum`

**In plain words:** Tells you how much water vapour the air holds, as a pressure, when you know the temperature and the relative humidity. Use it when a sensor gives relative humidity.

**Call:**

```perl
my $result = Math::RiceMath::Psychro::vap_pres_from_rel_hum_si($t_dry_bulb, $rel_hum);
my $result = Math::RiceMath::Psychro::vap_pres_from_rel_hum_ip($t_dry_bulb, $rel_hum);
my $result = Math::RiceMath::Psychro::vap_pres_from_rel_hum_si32($t_dry_bulb, $rel_hum);
my $result = Math::RiceMath::Psychro::vap_pres_from_rel_hum_ip32($t_dry_bulb, $rel_hum);
```

Give the inputs in the order of the Inputs table. Names that end in `32` use 32-bit numbers.

**Inputs:**

The limits and messages below give SI numbers. In the IP forms, the temperature limits are -148 to 392 degF.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | degC (IP: degF) | Dry-bulb temperature (the air temperature that an ordinary thermometer shows) | SI: -100 to 200; IP: -148 to 392 |
| `rel_hum` | number | none | Relative humidity, as a fraction (0.5 means 50 %) | 0 to 1 |

**Result:** A number. Vapour pressure. Unit: Pa (IP: psi).

**Errors:**

- `Math::RiceMath::Psychro::Error::NonFinite`: An input is NaN (not a number) or infinite. Fix: Give a finite number.
- `Math::RiceMath::Psychro::Error::OutOfRange`: `t_dry_bulb` or `rel_hum` is outside its range. A common cause is 50 for 50 %. Pass 0.5. Fix: Give a value inside the limits in the Inputs table.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Psychro qw(vap_pres_from_rel_hum_si vap_pres_from_rel_hum_ip);

printf "si: %.6g\n", vap_pres_from_rel_hum_si(25, 0.5);
printf "ip: %.6g\n", vap_pres_from_rel_hum_ip(77, 0.5);
```

Output:

```text
si: 1584.61
ip: 0.229828
```

**Method:** It multiplies the saturation pressure by the relative humidity.

### `rel_hum_from_vap_pres`

**In plain words:** Tells you how full of water the air is, as a fraction, when you know the vapour pressure. Use it to show a humidity that people know.

**Call:**

```perl
my $result = Math::RiceMath::Psychro::rel_hum_from_vap_pres_si($t_dry_bulb, $vap_pres);
my $result = Math::RiceMath::Psychro::rel_hum_from_vap_pres_ip($t_dry_bulb, $vap_pres);
my $result = Math::RiceMath::Psychro::rel_hum_from_vap_pres_si32($t_dry_bulb, $vap_pres);
my $result = Math::RiceMath::Psychro::rel_hum_from_vap_pres_ip32($t_dry_bulb, $vap_pres);
```

Give the inputs in the order of the Inputs table. Names that end in `32` use 32-bit numbers.

**Inputs:**

The limits and messages below give SI numbers. In the IP forms, the temperature limits are -148 to 392 degF.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | degC (IP: degF) | Dry-bulb temperature (the air temperature that an ordinary thermometer shows) | SI: -100 to 200; IP: -148 to 392 |
| `vap_pres` | number | Pa (IP: psi) | Partial pressure of the water vapour in the air | 0 or more |

**Result:** A number. Relative humidity, as a fraction. Unit: none.

**Errors:**

- `Math::RiceMath::Psychro::Error::NonFinite`: An input is NaN (not a number) or infinite. Fix: Give a finite number.
- `Math::RiceMath::Psychro::Error::OutOfRange`: `vap_pres` is negative, `t_dry_bulb` is outside -100 to 200, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Psychro qw(rel_hum_from_vap_pres_si rel_hum_from_vap_pres_ip);

printf "si: %.6g\n", rel_hum_from_vap_pres_si(25, 1600);
printf "ip: %.6g\n", rel_hum_from_vap_pres_ip(77, 0.23);
```

Output:

```text
si: 0.504857
ip: 0.500374
```

**Method:** It divides the vapour pressure by the saturation pressure.

### `vap_pres_from_t_dew_point`

**In plain words:** Tells you how much water vapour the air holds when you know its dew point. Use it when a dew-point sensor is your source.

**Call:**

```perl
my $result = Math::RiceMath::Psychro::vap_pres_from_t_dew_point_si($t_dew_point);
my $result = Math::RiceMath::Psychro::vap_pres_from_t_dew_point_ip($t_dew_point);
my $result = Math::RiceMath::Psychro::vap_pres_from_t_dew_point_si32($t_dew_point);
my $result = Math::RiceMath::Psychro::vap_pres_from_t_dew_point_ip32($t_dew_point);
```

Give the inputs in the order of the Inputs table. Names that end in `32` use 32-bit numbers.

**Inputs:**

The limits and messages below give SI numbers. In the IP forms, the temperature limits are -148 to 392 degF.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dew_point` | number | degC (IP: degF) | Dew-point temperature (the temperature at which the air starts to drop water) | SI: -100 to 200; IP: -148 to 392 |

**Result:** A number. Vapour pressure. Unit: Pa (IP: psi).

**Errors:**

- `Math::RiceMath::Psychro::Error::NonFinite`: An input is NaN (not a number) or infinite. Fix: Give a finite number.
- `Math::RiceMath::Psychro::Error::OutOfRange`: `t_dew_point` is outside -100 to 200. Fix: Give a value inside the limits in the Inputs table.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Psychro qw(vap_pres_from_t_dew_point_si vap_pres_from_t_dew_point_ip);

printf "si: %.6g\n", vap_pres_from_t_dew_point_si(14);
printf "ip: %.6g\n", vap_pres_from_t_dew_point_ip(57);
```

Output:

```text
si: 1598.67
ip: 0.2302
```

**Method:** It takes the saturation pressure at the dew point.

### `vap_pres_from_hum_ratio`

**In plain words:** Tells you the vapour pressure of the air when you know the humidity ratio and the air pressure. Use it to move from a mass view to a pressure view of the water.

**Call:**

```perl
my $result = Math::RiceMath::Psychro::vap_pres_from_hum_ratio_si($hum_ratio, $pressure);
my $result = Math::RiceMath::Psychro::vap_pres_from_hum_ratio_ip($hum_ratio, $pressure);
my $result = Math::RiceMath::Psychro::vap_pres_from_hum_ratio_si32($hum_ratio, $pressure);
my $result = Math::RiceMath::Psychro::vap_pres_from_hum_ratio_ip32($hum_ratio, $pressure);
```

Give the inputs in the order of the Inputs table. Names that end in `32` use 32-bit numbers.

**Inputs:**

The limits and messages below give SI numbers. In the IP forms, the temperature limits are -148 to 392 degF.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hum_ratio` | number | kg/kg (IP: lb/lb) | Humidity ratio (kg of water per kg of dry air) | 0 or more |
| `pressure` | number | Pa (IP: psi) | Total air pressure | above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi |

**Result:** A number. Vapour pressure. Unit: Pa (IP: psi).

**Errors:**

- `Math::RiceMath::Psychro::Error::NonFinite`: An input is NaN (not a number) or infinite. Fix: Give a finite number.
- `Math::RiceMath::Psychro::Error::OutOfRange`: `hum_ratio` is negative or `pressure` is 0 or below. Fix: Give a value inside the limits in the Inputs table.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Psychro qw(vap_pres_from_hum_ratio_si vap_pres_from_hum_ratio_ip);

printf "si: %.6g\n", vap_pres_from_hum_ratio_si(0.01, 101_325);
printf "ip: %.6g\n", vap_pres_from_hum_ratio_ip(0.01, 14.696);
```

Output:

```text
si: 1603.38
ip: 0.232552
```

**Method:** It splits the total pressure in proportion to the amounts of water and dry air.

### `vapor_pressure_deficit`

**In plain words:** Tells you how much more water vapour the air could still take. Use it for plants, drying and other work where dryness of the air matters.

**Call:**

```perl
my $result = Math::RiceMath::Psychro::vapor_pressure_deficit_si($t_dry_bulb, $hum_ratio, $pressure);
my $result = Math::RiceMath::Psychro::vapor_pressure_deficit_ip($t_dry_bulb, $hum_ratio, $pressure);
my $result = Math::RiceMath::Psychro::vapor_pressure_deficit_si32($t_dry_bulb, $hum_ratio, $pressure);
my $result = Math::RiceMath::Psychro::vapor_pressure_deficit_ip32($t_dry_bulb, $hum_ratio, $pressure);
```

Give the inputs in the order of the Inputs table. Names that end in `32` use 32-bit numbers.

**Inputs:**

The limits and messages below give SI numbers. In the IP forms, the temperature limits are -148 to 392 degF.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | degC (IP: degF) | Dry-bulb temperature (the air temperature that an ordinary thermometer shows) | SI: -100 to 200; IP: -148 to 392 |
| `hum_ratio` | number | kg/kg (IP: lb/lb) | Humidity ratio (kg of water per kg of dry air) | 0 or more |
| `pressure` | number | Pa (IP: psi) | Total air pressure | above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi |

**Result:** A number. Vapour pressure deficit. Unit: Pa (IP: psi).

**Errors:**

- `Math::RiceMath::Psychro::Error::NonFinite`: An input is NaN (not a number) or infinite. Fix: Give a finite number.
- `Math::RiceMath::Psychro::Error::OutOfRange`: `t_dry_bulb` is outside its range, `hum_ratio` is negative, or `pressure` is 0 or below. Fix: Give a value inside the limits in the Inputs table.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Psychro qw(vapor_pressure_deficit_si vapor_pressure_deficit_ip);

printf "si: %.6g\n", vapor_pressure_deficit_si(25, 0.01, 101_325);
printf "ip: %.6g\n", vapor_pressure_deficit_ip(77, 0.01, 14.696);
```

Output:

```text
si: 1565.83
ip: 0.227104
```

**Method:** It subtracts the actual vapour pressure from the saturation pressure.

### `hum_ratio_from_vap_pres`

**In plain words:** Tells you how many kg of water the air holds for each kg of dry air, when you know the vapour pressure. Use it to move from a pressure view to a mass view.

**Call:**

```perl
my $result = Math::RiceMath::Psychro::hum_ratio_from_vap_pres_si($vap_pres, $pressure);
my $result = Math::RiceMath::Psychro::hum_ratio_from_vap_pres_ip($vap_pres, $pressure);
my $result = Math::RiceMath::Psychro::hum_ratio_from_vap_pres_si32($vap_pres, $pressure);
my $result = Math::RiceMath::Psychro::hum_ratio_from_vap_pres_ip32($vap_pres, $pressure);
```

Give the inputs in the order of the Inputs table. Names that end in `32` use 32-bit numbers.

**Inputs:**

The limits and messages below give SI numbers. In the IP forms, the temperature limits are -148 to 392 degF.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vap_pres` | number | Pa (IP: psi) | Partial pressure of the water vapour in the air | 0 or more |
| `pressure` | number | Pa (IP: psi) | Total air pressure | above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi |

**Result:** A number. Humidity ratio. Unit: kg/kg (IP: lb/lb).

**Errors:**

- `Math::RiceMath::Psychro::Error::NonFinite`: An input is NaN (not a number) or infinite. Fix: Give a finite number.
- `Math::RiceMath::Psychro::Error::OutOfRange`: `vap_pres` is negative, `pressure` is 0 or below, or the result overflows. Fix: Give a value inside the limits in the Inputs table.
- `Math::RiceMath::Psychro::Error::InconsistentInputs`: `vap_pres` is not below `pressure`. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Psychro qw(hum_ratio_from_vap_pres_si hum_ratio_from_vap_pres_ip);

printf "si: %.6g\n", hum_ratio_from_vap_pres_si(1600, 101_325);
printf "ip: %.6g\n", hum_ratio_from_vap_pres_ip(0.23, 14.696);
```

Output:

```text
si: 0.00997856
ip: 0.00988852
```

**Method:** It uses the ratio of the molar masses of water and dry air.

### `hum_ratio_from_rel_hum`

**In plain words:** Tells you how many kg of water the air holds for each kg of dry air, when you know the temperature, the relative humidity and the pressure. Use it when a sensor gives relative humidity.

**Call:**

```perl
my $result = Math::RiceMath::Psychro::hum_ratio_from_rel_hum_si($t_dry_bulb, $rel_hum, $pressure);
my $result = Math::RiceMath::Psychro::hum_ratio_from_rel_hum_ip($t_dry_bulb, $rel_hum, $pressure);
my $result = Math::RiceMath::Psychro::hum_ratio_from_rel_hum_si32($t_dry_bulb, $rel_hum, $pressure);
my $result = Math::RiceMath::Psychro::hum_ratio_from_rel_hum_ip32($t_dry_bulb, $rel_hum, $pressure);
```

Give the inputs in the order of the Inputs table. Names that end in `32` use 32-bit numbers.

**Inputs:**

The limits and messages below give SI numbers. In the IP forms, the temperature limits are -148 to 392 degF.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | degC (IP: degF) | Dry-bulb temperature (the air temperature that an ordinary thermometer shows) | SI: -100 to 200; IP: -148 to 392 |
| `rel_hum` | number | none | Relative humidity, as a fraction (0.5 means 50 %) | 0 to 1 |
| `pressure` | number | Pa (IP: psi) | Total air pressure | above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi |

**Result:** A number. Humidity ratio. Unit: kg/kg (IP: lb/lb).

**Errors:**

- `Math::RiceMath::Psychro::Error::NonFinite`: An input is NaN (not a number) or infinite. Fix: Give a finite number.
- `Math::RiceMath::Psychro::Error::OutOfRange`: An input is outside its allowed range. Fix: Give a value inside the limits in the Inputs table.
- `Math::RiceMath::Psychro::Error::InconsistentInputs`: The vapour pressure is not below `pressure`. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Psychro qw(hum_ratio_from_rel_hum_si hum_ratio_from_rel_hum_ip);

printf "si: %.6g\n", hum_ratio_from_rel_hum_si(25, 0.5, 101_325);
printf "ip: %.6g\n", hum_ratio_from_rel_hum_ip(77, 0.5, 14.696);
```

Output:

```text
si: 0.00988104
ip: 0.009881
```

**Method:** It finds the vapour pressure from the relative humidity, then converts it to a humidity ratio.

### `rel_hum_from_hum_ratio`

**In plain words:** Tells you the relative humidity when you know how much water the air holds by mass. Use it to show a humidity that people know.

**Call:**

```perl
my $result = Math::RiceMath::Psychro::rel_hum_from_hum_ratio_si($t_dry_bulb, $hum_ratio, $pressure);
my $result = Math::RiceMath::Psychro::rel_hum_from_hum_ratio_ip($t_dry_bulb, $hum_ratio, $pressure);
my $result = Math::RiceMath::Psychro::rel_hum_from_hum_ratio_si32($t_dry_bulb, $hum_ratio, $pressure);
my $result = Math::RiceMath::Psychro::rel_hum_from_hum_ratio_ip32($t_dry_bulb, $hum_ratio, $pressure);
```

Give the inputs in the order of the Inputs table. Names that end in `32` use 32-bit numbers.

**Inputs:**

The limits and messages below give SI numbers. In the IP forms, the temperature limits are -148 to 392 degF.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | degC (IP: degF) | Dry-bulb temperature (the air temperature that an ordinary thermometer shows) | SI: -100 to 200; IP: -148 to 392 |
| `hum_ratio` | number | kg/kg (IP: lb/lb) | Humidity ratio (kg of water per kg of dry air) | 0 or more |
| `pressure` | number | Pa (IP: psi) | Total air pressure | above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi |

**Result:** A number. Relative humidity, as a fraction. Unit: none.

**Errors:**

- `Math::RiceMath::Psychro::Error::NonFinite`: An input is NaN (not a number) or infinite. Fix: Give a finite number.
- `Math::RiceMath::Psychro::Error::OutOfRange`: `hum_ratio` is negative, `pressure` is 0 or below, `t_dry_bulb` is outside -100 to 200, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Psychro qw(rel_hum_from_hum_ratio_si rel_hum_from_hum_ratio_ip);

printf "si: %.6g\n", rel_hum_from_hum_ratio_si(25, 0.01, 101_325);
printf "ip: %.6g\n", rel_hum_from_hum_ratio_ip(77, 0.01, 14.696);
```

Output:

```text
si: 0.505924
ip: 0.505926
```

**Method:** It converts the humidity ratio to a vapour pressure, then divides by the saturation pressure.

### `hum_ratio_from_t_dew_point`

**In plain words:** Tells you the humidity ratio of the air when you know its dew point and the pressure. Use it when a dew-point sensor is your source.

**Call:**

```perl
my $result = Math::RiceMath::Psychro::hum_ratio_from_t_dew_point_si($t_dew_point, $pressure);
my $result = Math::RiceMath::Psychro::hum_ratio_from_t_dew_point_ip($t_dew_point, $pressure);
my $result = Math::RiceMath::Psychro::hum_ratio_from_t_dew_point_si32($t_dew_point, $pressure);
my $result = Math::RiceMath::Psychro::hum_ratio_from_t_dew_point_ip32($t_dew_point, $pressure);
```

Give the inputs in the order of the Inputs table. Names that end in `32` use 32-bit numbers.

**Inputs:**

The limits and messages below give SI numbers. In the IP forms, the temperature limits are -148 to 392 degF.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dew_point` | number | degC (IP: degF) | Dew-point temperature (the temperature at which the air starts to drop water) | SI: -100 to 200; IP: -148 to 392 |
| `pressure` | number | Pa (IP: psi) | Total air pressure | above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi |

**Result:** A number. Humidity ratio. Unit: kg/kg (IP: lb/lb).

**Errors:**

- `Math::RiceMath::Psychro::Error::NonFinite`: An input is NaN (not a number) or infinite. Fix: Give a finite number.
- `Math::RiceMath::Psychro::Error::OutOfRange`: `t_dew_point` is outside -100 to 200 or `pressure` is 0 or below. Fix: Give a value inside the limits in the Inputs table.
- `Math::RiceMath::Psychro::Error::InconsistentInputs`: The saturation pressure at the dew point is not below `pressure`. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Psychro qw(hum_ratio_from_t_dew_point_si hum_ratio_from_t_dew_point_ip);

printf "si: %.6g\n", hum_ratio_from_t_dew_point_si(14, 101_325);
printf "ip: %.6g\n", hum_ratio_from_t_dew_point_ip(57, 14.696);
```

Output:

```text
si: 0.00997013
ip: 0.00989727
```

**Method:** It takes the saturation pressure at the dew point, then converts it to a humidity ratio.

### `hum_ratio_from_t_wet_bulb`

**In plain words:** Tells you the humidity ratio when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

**Call:**

```perl
my $result = Math::RiceMath::Psychro::hum_ratio_from_t_wet_bulb_si($t_dry_bulb, $t_wet_bulb, $pressure);
my $result = Math::RiceMath::Psychro::hum_ratio_from_t_wet_bulb_ip($t_dry_bulb, $t_wet_bulb, $pressure);
my $result = Math::RiceMath::Psychro::hum_ratio_from_t_wet_bulb_si32($t_dry_bulb, $t_wet_bulb, $pressure);
my $result = Math::RiceMath::Psychro::hum_ratio_from_t_wet_bulb_ip32($t_dry_bulb, $t_wet_bulb, $pressure);
```

Give the inputs in the order of the Inputs table. Names that end in `32` use 32-bit numbers.

**Inputs:**

The limits and messages below give SI numbers. In the IP forms, the temperature limits are -148 to 392 degF.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | degC (IP: degF) | Dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover SI: -100 to 200; IP: -148 to 392 |
| `t_wet_bulb` | number | degC (IP: degF) | Wet-bulb temperature (what a thermometer with a wet cloth on its tip shows) | SI: -100 to 200; IP: -148 to 392, and not above the dry-bulb temperature |
| `pressure` | number | Pa (IP: psi) | Total air pressure | above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi |

**Result:** A number. Humidity ratio. Unit: kg/kg (IP: lb/lb).

**Errors:**

- `Math::RiceMath::Psychro::Error::NonFinite`: An input is NaN (not a number) or infinite. Fix: Give a finite number.
- `Math::RiceMath::Psychro::Error::OutOfRange`: `t_wet_bulb` is outside -100 to 200, `pressure` is 0 or below, or an extreme `t_dry_bulb` makes the equation undefined. Fix: Give a value inside the limits in the Inputs table.
- `Math::RiceMath::Psychro::Error::InconsistentInputs`: `t_wet_bulb` is above `t_dry_bulb`, or the saturation pressure at the wet bulb is not below `pressure`. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Psychro qw(hum_ratio_from_t_wet_bulb_si hum_ratio_from_t_wet_bulb_ip);

printf "si: %.6g\n", hum_ratio_from_t_wet_bulb_si(25, 18, 101_325);
printf "ip: %.6g\n", hum_ratio_from_t_wet_bulb_ip(77, 65, 14.696);
```

Output:

```text
si: 0.0100177
ip: 0.0104362
```

**Method:** It applies the published wet-bulb equation to the saturated humidity ratio at the wet bulb.

### `specific_hum_from_hum_ratio`

**In plain words:** Changes a humidity ratio into a specific humidity. The first counts water per kg of dry air. The second counts water per kg of moist air.

**Call:**

```perl
my $result = Math::RiceMath::Psychro::specific_hum_from_hum_ratio_si($hum_ratio);
my $result = Math::RiceMath::Psychro::specific_hum_from_hum_ratio_ip($hum_ratio);
my $result = Math::RiceMath::Psychro::specific_hum_from_hum_ratio_si32($hum_ratio);
my $result = Math::RiceMath::Psychro::specific_hum_from_hum_ratio_ip32($hum_ratio);
```

Give the inputs in the order of the Inputs table. Names that end in `32` use 32-bit numbers.

**Inputs:**

The limits and messages below give SI numbers. In the IP forms, the temperature limits are -148 to 392 degF.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hum_ratio` | number | kg/kg (IP: lb/lb) | Humidity ratio (kg of water per kg of dry air) | 0 or more |

**Result:** A number. Specific humidity. Unit: kg/kg (IP: lb/lb).

**Errors:**

- `Math::RiceMath::Psychro::Error::NonFinite`: An input is NaN (not a number) or infinite. Fix: Give a finite number.
- `Math::RiceMath::Psychro::Error::OutOfRange`: `hum_ratio` is negative. Fix: Give a value inside the limits in the Inputs table.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Psychro qw(specific_hum_from_hum_ratio_si specific_hum_from_hum_ratio_ip);

printf "si: %.6g\n", specific_hum_from_hum_ratio_si(0.01);
printf "ip: %.6g\n", specific_hum_from_hum_ratio_ip(0.01);
```

Output:

```text
si: 0.00990099
ip: 0.00990099
```

**Method:** It divides the humidity ratio by one plus the humidity ratio.

### `hum_ratio_from_specific_hum`

**In plain words:** Changes a specific humidity into a humidity ratio. Use it when your data counts water per kg of moist air.

**Call:**

```perl
my $result = Math::RiceMath::Psychro::hum_ratio_from_specific_hum_si($specific_hum);
my $result = Math::RiceMath::Psychro::hum_ratio_from_specific_hum_ip($specific_hum);
my $result = Math::RiceMath::Psychro::hum_ratio_from_specific_hum_si32($specific_hum);
my $result = Math::RiceMath::Psychro::hum_ratio_from_specific_hum_ip32($specific_hum);
```

Give the inputs in the order of the Inputs table. Names that end in `32` use 32-bit numbers.

**Inputs:**

The limits and messages below give SI numbers. In the IP forms, the temperature limits are -148 to 392 degF.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `specific_hum` | number | kg/kg (IP: lb/lb) | Specific humidity (kg of water per kg of moist air) | 0 or more and below 1 |

**Result:** A number. Humidity ratio. Unit: kg/kg (IP: lb/lb).

**Errors:**

- `Math::RiceMath::Psychro::Error::NonFinite`: An input is NaN (not a number) or infinite. Fix: Give a finite number.
- `Math::RiceMath::Psychro::Error::OutOfRange`: `specific_hum` is below 0, or is 1 or above. Fix: Give a value inside the limits in the Inputs table.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Psychro qw(hum_ratio_from_specific_hum_si hum_ratio_from_specific_hum_ip);

printf "si: %.6g\n", hum_ratio_from_specific_hum_si(0.0099);
printf "ip: %.6g\n", hum_ratio_from_specific_hum_ip(0.0099);
```

Output:

```text
si: 0.00999899
ip: 0.00999899
```

**Method:** It divides the specific humidity by one minus the specific humidity.

### `sat_hum_ratio`

**In plain words:** Tells you the most water that air can carry, in kg per kg of dry air, at a given temperature and pressure. Use it to know when air is full.

**Call:**

```perl
my $result = Math::RiceMath::Psychro::sat_hum_ratio_si($t_dry_bulb, $pressure);
my $result = Math::RiceMath::Psychro::sat_hum_ratio_ip($t_dry_bulb, $pressure);
my $result = Math::RiceMath::Psychro::sat_hum_ratio_si32($t_dry_bulb, $pressure);
my $result = Math::RiceMath::Psychro::sat_hum_ratio_ip32($t_dry_bulb, $pressure);
```

Give the inputs in the order of the Inputs table. Names that end in `32` use 32-bit numbers.

**Inputs:**

The limits and messages below give SI numbers. In the IP forms, the temperature limits are -148 to 392 degF.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | degC (IP: degF) | Dry-bulb temperature (the air temperature that an ordinary thermometer shows) | SI: -100 to 200; IP: -148 to 392 |
| `pressure` | number | Pa (IP: psi) | Total air pressure | above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi |

**Result:** A number. Humidity ratio of saturated air. Unit: kg/kg (IP: lb/lb).

**Errors:**

- `Math::RiceMath::Psychro::Error::NonFinite`: An input is NaN (not a number) or infinite. Fix: Give a finite number.
- `Math::RiceMath::Psychro::Error::OutOfRange`: An input is outside its allowed range. Fix: Give a value inside the limits in the Inputs table.
- `Math::RiceMath::Psychro::Error::InconsistentInputs`: The saturation pressure is not below `pressure`. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Psychro qw(sat_hum_ratio_si sat_hum_ratio_ip);

printf "si: %.6g\n", sat_hum_ratio_si(25, 101_325);
printf "ip: %.6g\n", sat_hum_ratio_ip(77, 14.696);
```

Output:

```text
si: 0.0200811
ip: 0.020081
```

**Method:** It converts the saturation vapour pressure to a humidity ratio.

### `degree_of_saturation`

**In plain words:** Tells you how full of water the air is, compared with full air at the same temperature and pressure. The answer is 0 for dry air and 1 for full air.

**Call:**

```perl
my $result = Math::RiceMath::Psychro::degree_of_saturation_si($t_dry_bulb, $hum_ratio, $pressure);
my $result = Math::RiceMath::Psychro::degree_of_saturation_ip($t_dry_bulb, $hum_ratio, $pressure);
my $result = Math::RiceMath::Psychro::degree_of_saturation_si32($t_dry_bulb, $hum_ratio, $pressure);
my $result = Math::RiceMath::Psychro::degree_of_saturation_ip32($t_dry_bulb, $hum_ratio, $pressure);
```

Give the inputs in the order of the Inputs table. Names that end in `32` use 32-bit numbers.

**Inputs:**

The limits and messages below give SI numbers. In the IP forms, the temperature limits are -148 to 392 degF.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | degC (IP: degF) | Dry-bulb temperature (the air temperature that an ordinary thermometer shows) | SI: -100 to 200; IP: -148 to 392 |
| `hum_ratio` | number | kg/kg (IP: lb/lb) | Humidity ratio (kg of water per kg of dry air) | 0 or more |
| `pressure` | number | Pa (IP: psi) | Total air pressure | above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi |

**Result:** A number. Degree of saturation. Unit: none.

**Errors:**

- `Math::RiceMath::Psychro::Error::NonFinite`: An input is NaN (not a number) or infinite. Fix: Give a finite number.
- `Math::RiceMath::Psychro::Error::OutOfRange`: `t_dry_bulb` is outside -100 to 200, `hum_ratio` is negative, `pressure` is 0 or below, or the result overflows. Fix: Give a value inside the limits in the Inputs table.
- `Math::RiceMath::Psychro::Error::InconsistentInputs`: The saturation pressure at `t_dry_bulb` is not below `pressure`. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Psychro qw(degree_of_saturation_si degree_of_saturation_ip);

printf "si: %.6g\n", degree_of_saturation_si(25, 0.01, 101_325);
printf "ip: %.6g\n", degree_of_saturation_ip(77, 0.01, 14.696);
```

Output:

```text
si: 0.49798
ip: 0.497982
```

**Method:** It divides the humidity ratio by the saturated humidity ratio.

### `t_dew_point_from_rel_hum`

**In plain words:** Tells you the temperature at which the air starts to drop water, when you know the temperature and the relative humidity. Use it to check if a wall or a pipe will get wet.

**Call:**

```perl
my $result = Math::RiceMath::Psychro::t_dew_point_from_rel_hum_si($t_dry_bulb, $rel_hum);
my $result = Math::RiceMath::Psychro::t_dew_point_from_rel_hum_ip($t_dry_bulb, $rel_hum);
my $result = Math::RiceMath::Psychro::t_dew_point_from_rel_hum_si32($t_dry_bulb, $rel_hum);
my $result = Math::RiceMath::Psychro::t_dew_point_from_rel_hum_ip32($t_dry_bulb, $rel_hum);
```

Give the inputs in the order of the Inputs table. Names that end in `32` use 32-bit numbers.

**Inputs:**

The limits and messages below give SI numbers. In the IP forms, the temperature limits are -148 to 392 degF.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | degC (IP: degF) | Dry-bulb temperature (the air temperature that an ordinary thermometer shows) | SI: -100 to 200; IP: -148 to 392 |
| `rel_hum` | number | none | Relative humidity, as a fraction (0.5 means 50 %) | 0 to 1 |

**Result:** A number. Dew-point temperature. Unit: degC (IP: degF).

**Errors:**

- `Math::RiceMath::Psychro::Error::NonFinite`: An input is NaN (not a number) or infinite. Fix: Give a finite number.
- `Math::RiceMath::Psychro::Error::OutOfRange`: `t_dry_bulb` or `rel_hum` is outside its range, or `rel_hum` gives a vapour pressure below saturation at -100 degC. Fix: Give a value inside the limits in the Inputs table.
- `Math::RiceMath::Psychro::Error::NoConvergence`: The search for the answer does not reach its aim. The search always ends, so this error is very rare. Fix: Check the inputs. Report the values on the issues page.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Psychro qw(t_dew_point_from_rel_hum_si t_dew_point_from_rel_hum_ip);

printf "si: %.6g\n", t_dew_point_from_rel_hum_si(25, 0.5);
printf "ip: %.6g\n", t_dew_point_from_rel_hum_ip(77, 0.5);
```

Output:

```text
si: 13.864
ip: 56.9552
```

**Method:** It finds the vapour pressure, then searches by bisection for the temperature where that pressure is the saturation pressure.

### `t_dew_point_from_vap_pres`

**In plain words:** Tells you the dew point when you know the vapour pressure. Use it when your data is a pressure of water vapour.

**Call:**

```perl
my $result = Math::RiceMath::Psychro::t_dew_point_from_vap_pres_si($t_dry_bulb, $vap_pres);
my $result = Math::RiceMath::Psychro::t_dew_point_from_vap_pres_ip($t_dry_bulb, $vap_pres);
my $result = Math::RiceMath::Psychro::t_dew_point_from_vap_pres_si32($t_dry_bulb, $vap_pres);
my $result = Math::RiceMath::Psychro::t_dew_point_from_vap_pres_ip32($t_dry_bulb, $vap_pres);
```

Give the inputs in the order of the Inputs table. Names that end in `32` use 32-bit numbers.

**Inputs:**

The limits and messages below give SI numbers. In the IP forms, the temperature limits are -148 to 392 degF.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | degC (IP: degF) | Dry-bulb temperature (the air temperature that an ordinary thermometer shows) | SI: -100 to 200; IP: -148 to 392 |
| `vap_pres` | number | Pa (IP: psi) | Partial pressure of the water vapour in the air | SI: 0.0014051 to 1555074 |

**Result:** A number. Dew-point temperature. Unit: degC (IP: degF).

**Errors:**

- `Math::RiceMath::Psychro::Error::NonFinite`: An input is NaN (not a number) or infinite. Fix: Give a finite number.
- `Math::RiceMath::Psychro::Error::OutOfRange`: `vap_pres` or `t_dry_bulb` is outside its range. Fix: Give a value inside the limits in the Inputs table.
- `Math::RiceMath::Psychro::Error::NoConvergence`: The search for the answer does not reach its aim. The search always ends, so this error is very rare. Fix: Check the inputs. Report the values on the issues page.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Psychro qw(t_dew_point_from_vap_pres_si t_dew_point_from_vap_pres_ip);

printf "si: %.6g\n", t_dew_point_from_vap_pres_si(25, 1600);
printf "ip: %.6g\n", t_dew_point_from_vap_pres_ip(77, 0.23);
```

Output:

```text
si: 14.0128
ip: 56.9759
```

**Method:** It searches by bisection for the temperature where the saturation pressure equals the vapour pressure.

### `t_dew_point_from_hum_ratio`

**In plain words:** Tells you the dew point when you know how much water the air holds by mass. Use it when your data is a humidity ratio.

**Call:**

```perl
my $result = Math::RiceMath::Psychro::t_dew_point_from_hum_ratio_si($t_dry_bulb, $hum_ratio, $pressure);
my $result = Math::RiceMath::Psychro::t_dew_point_from_hum_ratio_ip($t_dry_bulb, $hum_ratio, $pressure);
my $result = Math::RiceMath::Psychro::t_dew_point_from_hum_ratio_si32($t_dry_bulb, $hum_ratio, $pressure);
my $result = Math::RiceMath::Psychro::t_dew_point_from_hum_ratio_ip32($t_dry_bulb, $hum_ratio, $pressure);
```

Give the inputs in the order of the Inputs table. Names that end in `32` use 32-bit numbers.

**Inputs:**

The limits and messages below give SI numbers. In the IP forms, the temperature limits are -148 to 392 degF.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | degC (IP: degF) | Dry-bulb temperature (the air temperature that an ordinary thermometer shows) | SI: -100 to 200; IP: -148 to 392 |
| `hum_ratio` | number | kg/kg (IP: lb/lb) | Humidity ratio (kg of water per kg of dry air) | 0 or more |
| `pressure` | number | Pa (IP: psi) | Total air pressure | above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi |

**Result:** A number. Dew-point temperature. Unit: degC (IP: degF).

**Errors:**

- `Math::RiceMath::Psychro::Error::NonFinite`: An input is NaN (not a number) or infinite. Fix: Give a finite number.
- `Math::RiceMath::Psychro::Error::OutOfRange`: `hum_ratio` is negative, `pressure` is 0 or below, `t_dry_bulb` is outside -100 to 200, or the vapour pressure has no dew point in -100 to 200. Fix: Give a value inside the limits in the Inputs table.
- `Math::RiceMath::Psychro::Error::NoConvergence`: The search for the answer does not reach its aim. The search always ends, so this error is very rare. Fix: Check the inputs. Report the values on the issues page.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Psychro qw(t_dew_point_from_hum_ratio_si t_dew_point_from_hum_ratio_ip);

printf "si: %.6g\n", t_dew_point_from_hum_ratio_si(25, 0.01, 101_325);
printf "ip: %.6g\n", t_dew_point_from_hum_ratio_ip(77, 0.01, 14.696);
```

Output:

```text
si: 14.0454
ip: 57.2818
```

**Method:** It converts the humidity ratio to a vapour pressure, then searches by bisection for the dew point.

### `t_dew_point_from_t_wet_bulb`

**In plain words:** Tells you the dew point when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

**Call:**

```perl
my $result = Math::RiceMath::Psychro::t_dew_point_from_t_wet_bulb_si($t_dry_bulb, $t_wet_bulb, $pressure);
my $result = Math::RiceMath::Psychro::t_dew_point_from_t_wet_bulb_ip($t_dry_bulb, $t_wet_bulb, $pressure);
my $result = Math::RiceMath::Psychro::t_dew_point_from_t_wet_bulb_si32($t_dry_bulb, $t_wet_bulb, $pressure);
my $result = Math::RiceMath::Psychro::t_dew_point_from_t_wet_bulb_ip32($t_dry_bulb, $t_wet_bulb, $pressure);
```

Give the inputs in the order of the Inputs table. Names that end in `32` use 32-bit numbers.

**Inputs:**

The limits and messages below give SI numbers. In the IP forms, the temperature limits are -148 to 392 degF.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | degC (IP: degF) | Dry-bulb temperature (the air temperature that an ordinary thermometer shows) | SI: -100 to 200; IP: -148 to 392 |
| `t_wet_bulb` | number | degC (IP: degF) | Wet-bulb temperature (what a thermometer with a wet cloth on its tip shows) | SI: -100 to 200; IP: -148 to 392, and not above the dry-bulb temperature |
| `pressure` | number | Pa (IP: psi) | Total air pressure | above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi |

**Result:** A number. Dew-point temperature. Unit: degC (IP: degF).

**Errors:**

- `Math::RiceMath::Psychro::Error::NonFinite`: An input is NaN (not a number) or infinite. Fix: Give a finite number.
- `Math::RiceMath::Psychro::Error::OutOfRange`: A temperature that the calculation needs is outside -100 to 200 degC, or `pressure` is 0 or below. Fix: Give a value inside the limits in the Inputs table.
- `Math::RiceMath::Psychro::Error::InconsistentInputs`: `t_wet_bulb` is above `t_dry_bulb`, or `pressure` is not above the saturation pressure that the calculation needs. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.
- `Math::RiceMath::Psychro::Error::NoConvergence`: The search for the answer does not reach its aim. The search always ends, so this error is very rare. Fix: Check the inputs. Report the values on the issues page.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Psychro qw(t_dew_point_from_t_wet_bulb_si t_dew_point_from_t_wet_bulb_ip);

printf "si: %.6g\n", t_dew_point_from_t_wet_bulb_si(25, 18, 101_325);
printf "ip: %.6g\n", t_dew_point_from_t_wet_bulb_ip(77, 65, 14.696);
```

Output:

```text
si: 14.0722
ip: 58.4501
```

**Method:** It finds the humidity ratio from the wet bulb, then the dew point from that ratio.

### `t_wet_bulb_from_rel_hum`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know the temperature, the relative humidity and the pressure. Use it for cooling and heat-stress work.

**Call:**

```perl
my $result = Math::RiceMath::Psychro::t_wet_bulb_from_rel_hum_si($t_dry_bulb, $rel_hum, $pressure);
my $result = Math::RiceMath::Psychro::t_wet_bulb_from_rel_hum_ip($t_dry_bulb, $rel_hum, $pressure);
my $result = Math::RiceMath::Psychro::t_wet_bulb_from_rel_hum_si32($t_dry_bulb, $rel_hum, $pressure);
my $result = Math::RiceMath::Psychro::t_wet_bulb_from_rel_hum_ip32($t_dry_bulb, $rel_hum, $pressure);
```

Give the inputs in the order of the Inputs table. Names that end in `32` use 32-bit numbers.

**Inputs:**

The limits and messages below give SI numbers. In the IP forms, the temperature limits are -148 to 392 degF.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | degC (IP: degF) | Dry-bulb temperature (the air temperature that an ordinary thermometer shows) | SI: -100 to 200; IP: -148 to 392 |
| `rel_hum` | number | none | Relative humidity, as a fraction (0.5 means 50 %) | 0 to 1 |
| `pressure` | number | Pa (IP: psi) | Total air pressure | above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi |

**Result:** A number. Wet-bulb temperature. Unit: degC (IP: degF).

**Errors:**

- `Math::RiceMath::Psychro::Error::NonFinite`: An input is NaN (not a number) or infinite. Fix: Give a finite number.
- `Math::RiceMath::Psychro::Error::OutOfRange`: `t_dry_bulb` or `rel_hum` is outside its range, `pressure` is 0 or below, or the solver needs a temperature outside -100 to 200 degC. Fix: Give a value inside the limits in the Inputs table.
- `Math::RiceMath::Psychro::Error::InconsistentInputs`: The vapour pressure is not below `pressure`. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.
- `Math::RiceMath::Psychro::Error::NoConvergence`: The search for the answer does not reach its aim. The search always ends, so this error is very rare. Fix: Check the inputs. Report the values on the issues page.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Psychro qw(t_wet_bulb_from_rel_hum_si t_wet_bulb_from_rel_hum_ip);

printf "si: %.6g\n", t_wet_bulb_from_rel_hum_si(25, 0.5, 101_325);
printf "ip: %.6g\n", t_wet_bulb_from_rel_hum_ip(77, 0.5, 14.696);
```

Output:

```text
si: 17.8893
ip: 64.1961
```

**Method:** It finds the humidity ratio, then searches by bisection for the wet bulb that gives that ratio.

### `t_wet_bulb_from_hum_ratio`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know how much water the air holds by mass. Use it when your data is a humidity ratio.

**Call:**

```perl
my $result = Math::RiceMath::Psychro::t_wet_bulb_from_hum_ratio_si($t_dry_bulb, $hum_ratio, $pressure);
my $result = Math::RiceMath::Psychro::t_wet_bulb_from_hum_ratio_ip($t_dry_bulb, $hum_ratio, $pressure);
my $result = Math::RiceMath::Psychro::t_wet_bulb_from_hum_ratio_si32($t_dry_bulb, $hum_ratio, $pressure);
my $result = Math::RiceMath::Psychro::t_wet_bulb_from_hum_ratio_ip32($t_dry_bulb, $hum_ratio, $pressure);
```

Give the inputs in the order of the Inputs table. Names that end in `32` use 32-bit numbers.

**Inputs:**

The limits and messages below give SI numbers. In the IP forms, the temperature limits are -148 to 392 degF.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | degC (IP: degF) | Dry-bulb temperature (the air temperature that an ordinary thermometer shows) | SI: -100 to 200; IP: -148 to 392 |
| `hum_ratio` | number | kg/kg (IP: lb/lb) | Humidity ratio (kg of water per kg of dry air) | 0 or more |
| `pressure` | number | Pa (IP: psi) | Total air pressure | above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi |

**Result:** A number. Wet-bulb temperature. Unit: degC (IP: degF).

**Errors:**

- `Math::RiceMath::Psychro::Error::NonFinite`: An input is NaN (not a number) or infinite. Fix: Give a finite number.
- `Math::RiceMath::Psychro::Error::OutOfRange`: `hum_ratio` is negative, `pressure` is 0 or below, a temperature that the solver needs is outside -100 to 200 degC, or the vapour pressure has no dew point in that range. Fix: Give a value inside the limits in the Inputs table.
- `Math::RiceMath::Psychro::Error::NoConvergence`: The search for the answer does not reach its aim. The search always ends, so this error is very rare. Fix: Check the inputs. Report the values on the issues page.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Psychro qw(t_wet_bulb_from_hum_ratio_si t_wet_bulb_from_hum_ratio_ip);

printf "si: %.6g\n", t_wet_bulb_from_hum_ratio_si(25, 0.01, 101_325);
printf "ip: %.6g\n", t_wet_bulb_from_hum_ratio_ip(77, 0.01, 14.696);
```

Output:

```text
si: 17.9857
ip: 64.3696
```

**Method:** It searches by bisection for the wet bulb whose humidity ratio equals the input.

### `t_wet_bulb_from_t_dew_point`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know the dew point. Use it when a dew-point sensor is your source.

**Call:**

```perl
my $result = Math::RiceMath::Psychro::t_wet_bulb_from_t_dew_point_si($t_dry_bulb, $t_dew_point, $pressure);
my $result = Math::RiceMath::Psychro::t_wet_bulb_from_t_dew_point_ip($t_dry_bulb, $t_dew_point, $pressure);
my $result = Math::RiceMath::Psychro::t_wet_bulb_from_t_dew_point_si32($t_dry_bulb, $t_dew_point, $pressure);
my $result = Math::RiceMath::Psychro::t_wet_bulb_from_t_dew_point_ip32($t_dry_bulb, $t_dew_point, $pressure);
```

Give the inputs in the order of the Inputs table. Names that end in `32` use 32-bit numbers.

**Inputs:**

The limits and messages below give SI numbers. In the IP forms, the temperature limits are -148 to 392 degF.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | degC (IP: degF) | Dry-bulb temperature (the air temperature that an ordinary thermometer shows) | SI: -100 to 200; IP: -148 to 392 |
| `t_dew_point` | number | degC (IP: degF) | Dew-point temperature (the temperature at which the air starts to drop water) | SI: -100 to 200; IP: -148 to 392, and not above the dry-bulb temperature |
| `pressure` | number | Pa (IP: psi) | Total air pressure | above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi |

**Result:** A number. Wet-bulb temperature. Unit: degC (IP: degF).

**Errors:**

- `Math::RiceMath::Psychro::Error::NonFinite`: An input is NaN (not a number) or infinite. Fix: Give a finite number.
- `Math::RiceMath::Psychro::Error::OutOfRange`: A temperature that the calculation needs is outside -100 to 200 degC, or `pressure` is 0 or below. Fix: Give a value inside the limits in the Inputs table.
- `Math::RiceMath::Psychro::Error::InconsistentInputs`: `t_dew_point` is above `t_dry_bulb`, or `pressure` is not above the saturation pressure that the calculation needs. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.
- `Math::RiceMath::Psychro::Error::NoConvergence`: The search for the answer does not reach its aim. The search always ends, so this error is very rare. Fix: Check the inputs. Report the values on the issues page.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Psychro qw(t_wet_bulb_from_t_dew_point_si t_wet_bulb_from_t_dew_point_ip);

printf "si: %.6g\n", t_wet_bulb_from_t_dew_point_si(25, 14, 101_325);
printf "ip: %.6g\n", t_wet_bulb_from_t_dew_point_ip(77, 57, 14.696);
```

Output:

```text
si: 17.9615
ip: 64.2198
```

**Method:** It finds the humidity ratio from the dew point, then the wet bulb from that ratio.

### `rel_hum_from_t_dew_point`

**In plain words:** Tells you the relative humidity when you know the air temperature and the dew point. Use it to turn a dew-point reading into a humidity that people know.

**Call:**

```perl
my $result = Math::RiceMath::Psychro::rel_hum_from_t_dew_point_si($t_dry_bulb, $t_dew_point);
my $result = Math::RiceMath::Psychro::rel_hum_from_t_dew_point_ip($t_dry_bulb, $t_dew_point);
my $result = Math::RiceMath::Psychro::rel_hum_from_t_dew_point_si32($t_dry_bulb, $t_dew_point);
my $result = Math::RiceMath::Psychro::rel_hum_from_t_dew_point_ip32($t_dry_bulb, $t_dew_point);
```

Give the inputs in the order of the Inputs table. Names that end in `32` use 32-bit numbers.

**Inputs:**

The limits and messages below give SI numbers. In the IP forms, the temperature limits are -148 to 392 degF.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | degC (IP: degF) | Dry-bulb temperature (the air temperature that an ordinary thermometer shows) | SI: -100 to 200; IP: -148 to 392 |
| `t_dew_point` | number | degC (IP: degF) | Dew-point temperature (the temperature at which the air starts to drop water) | SI: -100 to 200; IP: -148 to 392, and not above the dry-bulb temperature |

**Result:** A number. Relative humidity, as a fraction. Unit: none.

**Errors:**

- `Math::RiceMath::Psychro::Error::NonFinite`: An input is NaN (not a number) or infinite. Fix: Give a finite number.
- `Math::RiceMath::Psychro::Error::OutOfRange`: A temperature is outside -100 to 200. Fix: Give a value inside the limits in the Inputs table.
- `Math::RiceMath::Psychro::Error::InconsistentInputs`: `t_dew_point` is above `t_dry_bulb`. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Psychro qw(rel_hum_from_t_dew_point_si rel_hum_from_t_dew_point_ip);

printf "si: %.6g\n", rel_hum_from_t_dew_point_si(25, 14);
printf "ip: %.6g\n", rel_hum_from_t_dew_point_ip(77, 57);
```

Output:

```text
si: 0.504437
ip: 0.50081
```

**Method:** It divides the saturation pressure at the dew point by the saturation pressure at the dry bulb.

### `rel_hum_from_t_wet_bulb`

**In plain words:** Tells you the relative humidity when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it with a wet-bulb thermometer.

**Call:**

```perl
my $result = Math::RiceMath::Psychro::rel_hum_from_t_wet_bulb_si($t_dry_bulb, $t_wet_bulb, $pressure);
my $result = Math::RiceMath::Psychro::rel_hum_from_t_wet_bulb_ip($t_dry_bulb, $t_wet_bulb, $pressure);
my $result = Math::RiceMath::Psychro::rel_hum_from_t_wet_bulb_si32($t_dry_bulb, $t_wet_bulb, $pressure);
my $result = Math::RiceMath::Psychro::rel_hum_from_t_wet_bulb_ip32($t_dry_bulb, $t_wet_bulb, $pressure);
```

Give the inputs in the order of the Inputs table. Names that end in `32` use 32-bit numbers.

**Inputs:**

The limits and messages below give SI numbers. In the IP forms, the temperature limits are -148 to 392 degF.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | degC (IP: degF) | Dry-bulb temperature (the air temperature that an ordinary thermometer shows) | SI: -100 to 200; IP: -148 to 392 |
| `t_wet_bulb` | number | degC (IP: degF) | Wet-bulb temperature (what a thermometer with a wet cloth on its tip shows) | SI: -100 to 200; IP: -148 to 392, and not above the dry-bulb temperature |
| `pressure` | number | Pa (IP: psi) | Total air pressure | above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi |

**Result:** A number. Relative humidity, as a fraction. Unit: none.

**Errors:**

- `Math::RiceMath::Psychro::Error::NonFinite`: An input is NaN (not a number) or infinite. Fix: Give a finite number.
- `Math::RiceMath::Psychro::Error::OutOfRange`: A temperature is outside -100 to 200 or `pressure` is 0 or below. Fix: Give a value inside the limits in the Inputs table.
- `Math::RiceMath::Psychro::Error::InconsistentInputs`: `t_wet_bulb` is above `t_dry_bulb`, or the saturation pressure at the wet bulb is not below `pressure`. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Psychro qw(rel_hum_from_t_wet_bulb_si rel_hum_from_t_wet_bulb_ip);

printf "si: %.6g\n", rel_hum_from_t_wet_bulb_si(25, 18, 101_325);
printf "ip: %.6g\n", rel_hum_from_t_wet_bulb_ip(77, 65, 14.696);
```

Output:

```text
si: 0.506807
ip: 0.527632
```

**Method:** It finds the humidity ratio from the wet bulb, then the relative humidity from that ratio.

### `dry_air_enthalpy`

**In plain words:** Tells you the heat content of 1 kg of dry air at a temperature. Use it to size heating or cooling.

**Call:**

```perl
my $result = Math::RiceMath::Psychro::dry_air_enthalpy_si($t_dry_bulb);
my $result = Math::RiceMath::Psychro::dry_air_enthalpy_ip($t_dry_bulb);
my $result = Math::RiceMath::Psychro::dry_air_enthalpy_si32($t_dry_bulb);
my $result = Math::RiceMath::Psychro::dry_air_enthalpy_ip32($t_dry_bulb);
```

Give the inputs in the order of the Inputs table. Names that end in `32` use 32-bit numbers.

**Inputs:**

The limits and messages below give SI numbers. In the IP forms, the temperature limits are -148 to 392 degF.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | degC (IP: degF) | Dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover SI: -100 to 200; IP: -148 to 392 |

**Result:** A number. Enthalpy of dry air. Unit: J/kg (IP: Btu/lb).

**Errors:**

- `Math::RiceMath::Psychro::Error::NonFinite`: An input is NaN (not a number) or infinite. Fix: Give a finite number.
- `Math::RiceMath::Psychro::Error::OutOfRange`: The result overflows. Fix: Give a value inside the limits in the Inputs table.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Psychro qw(dry_air_enthalpy_si dry_air_enthalpy_ip);

printf "si: %.6g\n", dry_air_enthalpy_si(25);
printf "ip: %.6g\n", dry_air_enthalpy_ip(77);
```

Output:

```text
si: 25150
ip: 18.48
```

**Method:** It multiplies the specific heat of dry air by the temperature.

### `dry_air_volume`

**In plain words:** Tells you how much space 1 kg of dry air takes, at a temperature and a pressure. Use it to size fans and ducts.

**Call:**

```perl
my $result = Math::RiceMath::Psychro::dry_air_volume_si($t_dry_bulb, $pressure);
my $result = Math::RiceMath::Psychro::dry_air_volume_ip($t_dry_bulb, $pressure);
my $result = Math::RiceMath::Psychro::dry_air_volume_si32($t_dry_bulb, $pressure);
my $result = Math::RiceMath::Psychro::dry_air_volume_ip32($t_dry_bulb, $pressure);
```

Give the inputs in the order of the Inputs table. Names that end in `32` use 32-bit numbers.

**Inputs:**

The limits and messages below give SI numbers. In the IP forms, the temperature limits are -148 to 392 degF.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | degC (IP: degF) | Dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover SI: -100 to 200; IP: -148 to 392 |
| `pressure` | number | Pa (IP: psi) | Total air pressure | above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi |

**Result:** A number. Volume of dry air. Unit: m3/kg (IP: ft3/lb).

**Errors:**

- `Math::RiceMath::Psychro::Error::NonFinite`: An input is NaN (not a number) or infinite. Fix: Give a finite number.
- `Math::RiceMath::Psychro::Error::OutOfRange`: `pressure` is 0 or below, `t_dry_bulb` is at or below -273.15, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Psychro qw(dry_air_volume_si dry_air_volume_ip);

printf "si: %.6g\n", dry_air_volume_si(25, 101_325);
printf "ip: %.6g\n", dry_air_volume_ip(77, 14.696);
```

Output:

```text
si: 0.844624
ip: 13.5294
```

**Method:** It applies the ideal gas law to dry air.

### `dry_air_density`

**In plain words:** Tells you the mass of 1 m3 of dry air, at a temperature and a pressure. Use it to turn an air flow in volume into a flow in mass.

**Call:**

```perl
my $result = Math::RiceMath::Psychro::dry_air_density_si($t_dry_bulb, $pressure);
my $result = Math::RiceMath::Psychro::dry_air_density_ip($t_dry_bulb, $pressure);
my $result = Math::RiceMath::Psychro::dry_air_density_si32($t_dry_bulb, $pressure);
my $result = Math::RiceMath::Psychro::dry_air_density_ip32($t_dry_bulb, $pressure);
```

Give the inputs in the order of the Inputs table. Names that end in `32` use 32-bit numbers.

**Inputs:**

The limits and messages below give SI numbers. In the IP forms, the temperature limits are -148 to 392 degF.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | degC (IP: degF) | Dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover SI: -100 to 200; IP: -148 to 392 |
| `pressure` | number | Pa (IP: psi) | Total air pressure | above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi |

**Result:** A number. Density of dry air. Unit: kg/m3 (IP: lb/ft3).

**Errors:**

- `Math::RiceMath::Psychro::Error::NonFinite`: An input is NaN (not a number) or infinite. Fix: Give a finite number.
- `Math::RiceMath::Psychro::Error::OutOfRange`: `pressure` is 0 or below, `t_dry_bulb` is at or below -273.15, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Psychro qw(dry_air_density_si dry_air_density_ip);

printf "si: %.6g\n", dry_air_density_si(25, 101_325);
printf "ip: %.6g\n", dry_air_density_ip(77, 14.696);
```

Output:

```text
si: 1.18396
ip: 0.0739128
```

**Method:** It applies the ideal gas law to dry air.

### `moist_air_enthalpy`

**In plain words:** Tells you the heat content of moist air, for each kg of dry air in it. Use it to size heating, cooling and drying.

**Call:**

```perl
my $result = Math::RiceMath::Psychro::moist_air_enthalpy_si($t_dry_bulb, $hum_ratio);
my $result = Math::RiceMath::Psychro::moist_air_enthalpy_ip($t_dry_bulb, $hum_ratio);
my $result = Math::RiceMath::Psychro::moist_air_enthalpy_si32($t_dry_bulb, $hum_ratio);
my $result = Math::RiceMath::Psychro::moist_air_enthalpy_ip32($t_dry_bulb, $hum_ratio);
```

Give the inputs in the order of the Inputs table. Names that end in `32` use 32-bit numbers.

**Inputs:**

The limits and messages below give SI numbers. In the IP forms, the temperature limits are -148 to 392 degF.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | degC (IP: degF) | Dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover SI: -100 to 200; IP: -148 to 392 |
| `hum_ratio` | number | kg/kg (IP: lb/lb) | Humidity ratio (kg of water per kg of dry air) | 0 or more |

**Result:** A number. Enthalpy of moist air per kg of dry air. Unit: J/kg (IP: Btu/lb).

**Errors:**

- `Math::RiceMath::Psychro::Error::NonFinite`: An input is NaN (not a number) or infinite. Fix: Give a finite number.
- `Math::RiceMath::Psychro::Error::OutOfRange`: `hum_ratio` is negative or the result overflows. Fix: Give a value inside the limits in the Inputs table.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Psychro qw(moist_air_enthalpy_si moist_air_enthalpy_ip);

printf "si: %.6g\n", moist_air_enthalpy_si(25, 0.01);
printf "ip: %.6g\n", moist_air_enthalpy_ip(77, 0.01);
```

Output:

```text
si: 50625
ip: 29.4319
```

**Method:** It adds the heat of the dry air and the heat of the water vapour.

### `t_dry_bulb_from_enthalpy_and_hum_ratio`

**In plain words:** Tells you the air temperature when you know the heat content and the humidity ratio. Use it to undo a moist-air enthalpy calculation.

**Call:**

```perl
my $result = Math::RiceMath::Psychro::t_dry_bulb_from_enthalpy_and_hum_ratio_si($enthalpy, $hum_ratio);
my $result = Math::RiceMath::Psychro::t_dry_bulb_from_enthalpy_and_hum_ratio_ip($enthalpy, $hum_ratio);
my $result = Math::RiceMath::Psychro::t_dry_bulb_from_enthalpy_and_hum_ratio_si32($enthalpy, $hum_ratio);
my $result = Math::RiceMath::Psychro::t_dry_bulb_from_enthalpy_and_hum_ratio_ip32($enthalpy, $hum_ratio);
```

Give the inputs in the order of the Inputs table. Names that end in `32` use 32-bit numbers.

**Inputs:**

The limits and messages below give SI numbers. In the IP forms, the temperature limits are -148 to 392 degF.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `enthalpy` | number | J/kg (IP: Btu/lb) | Enthalpy of the moist air (heat content) per kg of dry air | no limit in the code; tested: -60000 to 2400000 J/kg, -15 to 1010 Btu/lb |
| `hum_ratio` | number | kg/kg (IP: lb/lb) | Humidity ratio (kg of water per kg of dry air) | 0 or more |

**Result:** A number. Dry-bulb temperature. Unit: degC (IP: degF).

**Errors:**

- `Math::RiceMath::Psychro::Error::NonFinite`: An input is NaN (not a number) or infinite. Fix: Give a finite number.
- `Math::RiceMath::Psychro::Error::OutOfRange`: `hum_ratio` is negative or the result is not finite. Fix: Give a value inside the limits in the Inputs table.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Psychro qw(t_dry_bulb_from_enthalpy_and_hum_ratio_si t_dry_bulb_from_enthalpy_and_hum_ratio_ip);

printf "si: %.6g\n", t_dry_bulb_from_enthalpy_and_hum_ratio_si(50_000, 0.01);
printf "ip: %.6g\n", t_dry_bulb_from_enthalpy_and_hum_ratio_ip(30, 0.01);
```

Output:

```text
si: 24.39
ip: 79.3242
```

**Method:** It solves the enthalpy equation for the temperature.

### `hum_ratio_from_enthalpy_and_t_dry_bulb`

**In plain words:** Tells you the humidity ratio when you know the heat content and the air temperature. Use it to undo a moist-air enthalpy calculation.

**Call:**

```perl
my $result = Math::RiceMath::Psychro::hum_ratio_from_enthalpy_and_t_dry_bulb_si($enthalpy, $t_dry_bulb);
my $result = Math::RiceMath::Psychro::hum_ratio_from_enthalpy_and_t_dry_bulb_ip($enthalpy, $t_dry_bulb);
my $result = Math::RiceMath::Psychro::hum_ratio_from_enthalpy_and_t_dry_bulb_si32($enthalpy, $t_dry_bulb);
my $result = Math::RiceMath::Psychro::hum_ratio_from_enthalpy_and_t_dry_bulb_ip32($enthalpy, $t_dry_bulb);
```

Give the inputs in the order of the Inputs table. Names that end in `32` use 32-bit numbers.

**Inputs:**

The limits and messages below give SI numbers. In the IP forms, the temperature limits are -148 to 392 degF.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `enthalpy` | number | J/kg (IP: Btu/lb) | Enthalpy of the moist air (heat content) per kg of dry air | no limit in the code; tested: -60000 to 2400000 J/kg, -15 to 1010 Btu/lb |
| `t_dry_bulb` | number | degC (IP: degF) | Dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover SI: -100 to 200; IP: -148 to 392 |

**Result:** A number. Humidity ratio. Unit: kg/kg (IP: lb/lb).

**Errors:**

- `Math::RiceMath::Psychro::Error::NonFinite`: An input is NaN (not a number) or infinite. Fix: Give a finite number.
- `Math::RiceMath::Psychro::Error::OutOfRange`: `t_dry_bulb` is so low (below about -1344) that the latent term is not positive, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Psychro qw(hum_ratio_from_enthalpy_and_t_dry_bulb_si hum_ratio_from_enthalpy_and_t_dry_bulb_ip);

printf "si: %.6g\n", hum_ratio_from_enthalpy_and_t_dry_bulb_si(50_000, 25);
printf "ip: %.6g\n", hum_ratio_from_enthalpy_and_t_dry_bulb_ip(30, 77);
```

Output:

```text
si: 0.00975466
ip: 0.0105187
```

**Method:** It solves the enthalpy equation for the humidity ratio.

### `moist_air_volume`

**In plain words:** Tells you how much space moist air takes, for each kg of dry air in it. Use it to size fans and ducts.

**Call:**

```perl
my $result = Math::RiceMath::Psychro::moist_air_volume_si($t_dry_bulb, $hum_ratio, $pressure);
my $result = Math::RiceMath::Psychro::moist_air_volume_ip($t_dry_bulb, $hum_ratio, $pressure);
my $result = Math::RiceMath::Psychro::moist_air_volume_si32($t_dry_bulb, $hum_ratio, $pressure);
my $result = Math::RiceMath::Psychro::moist_air_volume_ip32($t_dry_bulb, $hum_ratio, $pressure);
```

Give the inputs in the order of the Inputs table. Names that end in `32` use 32-bit numbers.

**Inputs:**

The limits and messages below give SI numbers. In the IP forms, the temperature limits are -148 to 392 degF.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | degC (IP: degF) | Dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover SI: -100 to 200; IP: -148 to 392 |
| `hum_ratio` | number | kg/kg (IP: lb/lb) | Humidity ratio (kg of water per kg of dry air) | 0 or more |
| `pressure` | number | Pa (IP: psi) | Total air pressure | above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi |

**Result:** A number. Volume of moist air per kg of dry air. Unit: m3/kg (IP: ft3/lb).

**Errors:**

- `Math::RiceMath::Psychro::Error::NonFinite`: An input is NaN (not a number) or infinite. Fix: Give a finite number.
- `Math::RiceMath::Psychro::Error::OutOfRange`: `hum_ratio` is negative, `pressure` is 0 or below, `t_dry_bulb` is at or below absolute zero, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Psychro qw(moist_air_volume_si moist_air_volume_ip);

printf "si: %.6g\n", moist_air_volume_si(25, 0.01, 101_325);
printf "ip: %.6g\n", moist_air_volume_ip(77, 0.01, 14.696);
```

Output:

```text
si: 0.858205
ip: 13.747
```

**Method:** It applies the ideal gas law to the mix of dry air and water vapour.

### `t_dry_bulb_from_moist_air_volume_and_hum_ratio`

**In plain words:** Tells you the air temperature when you know the volume of the air and the humidity ratio. Use it to undo a moist-air volume calculation.

**Call:**

```perl
my $result = Math::RiceMath::Psychro::t_dry_bulb_from_moist_air_volume_and_hum_ratio_si($volume, $hum_ratio, $pressure);
my $result = Math::RiceMath::Psychro::t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip($volume, $hum_ratio, $pressure);
my $result = Math::RiceMath::Psychro::t_dry_bulb_from_moist_air_volume_and_hum_ratio_si32($volume, $hum_ratio, $pressure);
my $result = Math::RiceMath::Psychro::t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip32($volume, $hum_ratio, $pressure);
```

Give the inputs in the order of the Inputs table. Names that end in `32` use 32-bit numbers.

**Inputs:**

The limits and messages below give SI numbers. In the IP forms, the temperature limits are -148 to 392 degF.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `volume` | number | m3/kg (IP: ft3/lb) | Volume of the moist air per kg of dry air | SI: no limit in the code; the tests cover 0.5 to 1.5 |
| `hum_ratio` | number | kg/kg (IP: lb/lb) | Humidity ratio (kg of water per kg of dry air) | 0 or more |
| `pressure` | number | Pa (IP: psi) | Total air pressure | above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi |

**Result:** A number. Dry-bulb temperature. Unit: degC (IP: degF).

**Errors:**

- `Math::RiceMath::Psychro::Error::NonFinite`: An input is NaN (not a number) or infinite. Fix: Give a finite number.
- `Math::RiceMath::Psychro::Error::OutOfRange`: `hum_ratio` is negative, `pressure` is 0 or below, or the result is not finite. Fix: Give a value inside the limits in the Inputs table.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Psychro qw(t_dry_bulb_from_moist_air_volume_and_hum_ratio_si t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip);

printf "si: %.6g\n", t_dry_bulb_from_moist_air_volume_and_hum_ratio_si(0.86, 0.01, 101_325);
printf "ip: %.6g\n", t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip(13.8, 0.01, 14.696);
```

Output:

```text
si: 25.6237
ip: 79.0697
```

**Method:** It solves the ideal gas law for the temperature.

### `moist_air_density`

**In plain words:** Tells you the mass of 1 m3 of moist air, water included. Use it to turn an air flow in volume into a flow in mass.

**Call:**

```perl
my $result = Math::RiceMath::Psychro::moist_air_density_si($t_dry_bulb, $hum_ratio, $pressure);
my $result = Math::RiceMath::Psychro::moist_air_density_ip($t_dry_bulb, $hum_ratio, $pressure);
my $result = Math::RiceMath::Psychro::moist_air_density_si32($t_dry_bulb, $hum_ratio, $pressure);
my $result = Math::RiceMath::Psychro::moist_air_density_ip32($t_dry_bulb, $hum_ratio, $pressure);
```

Give the inputs in the order of the Inputs table. Names that end in `32` use 32-bit numbers.

**Inputs:**

The limits and messages below give SI numbers. In the IP forms, the temperature limits are -148 to 392 degF.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | degC (IP: degF) | Dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover SI: -100 to 200; IP: -148 to 392 |
| `hum_ratio` | number | kg/kg (IP: lb/lb) | Humidity ratio (kg of water per kg of dry air) | 0 or more |
| `pressure` | number | Pa (IP: psi) | Total air pressure | above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi |

**Result:** A number. Density of moist air. Unit: kg/m3 (IP: lb/ft3).

**Errors:**

- `Math::RiceMath::Psychro::Error::NonFinite`: An input is NaN (not a number) or infinite. Fix: Give a finite number.
- `Math::RiceMath::Psychro::Error::OutOfRange`: `hum_ratio` is negative, `pressure` is 0 or below, `t_dry_bulb` is at or below -273.15, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Psychro qw(moist_air_density_si moist_air_density_ip);

printf "si: %.6g\n", moist_air_density_si(25, 0.01, 101_325);
printf "ip: %.6g\n", moist_air_density_ip(77, 0.01, 14.696);
```

Output:

```text
si: 1.17688
ip: 0.0734707
```

**Method:** It divides the mass of dry air plus water by the volume of the moist air.

### `sat_air_enthalpy`

**In plain words:** Tells you the heat content of air that is full of water, at a given temperature and pressure. Use it for cooling-coil and drying work.

**Call:**

```perl
my $result = Math::RiceMath::Psychro::sat_air_enthalpy_si($t_dry_bulb, $pressure);
my $result = Math::RiceMath::Psychro::sat_air_enthalpy_ip($t_dry_bulb, $pressure);
my $result = Math::RiceMath::Psychro::sat_air_enthalpy_si32($t_dry_bulb, $pressure);
my $result = Math::RiceMath::Psychro::sat_air_enthalpy_ip32($t_dry_bulb, $pressure);
```

Give the inputs in the order of the Inputs table. Names that end in `32` use 32-bit numbers.

**Inputs:**

The limits and messages below give SI numbers. In the IP forms, the temperature limits are -148 to 392 degF.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | degC (IP: degF) | Dry-bulb temperature (the air temperature that an ordinary thermometer shows) | SI: -100 to 200; IP: -148 to 392 |
| `pressure` | number | Pa (IP: psi) | Total air pressure | above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi |

**Result:** A number. Enthalpy of saturated air per kg of dry air. Unit: J/kg (IP: Btu/lb).

**Errors:**

- `Math::RiceMath::Psychro::Error::NonFinite`: An input is NaN (not a number) or infinite. Fix: Give a finite number.
- `Math::RiceMath::Psychro::Error::OutOfRange`: An input is outside its allowed range. Fix: Give a value inside the limits in the Inputs table.
- `Math::RiceMath::Psychro::Error::InconsistentInputs`: The saturation pressure is not below `pressure`. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Psychro qw(sat_air_enthalpy_si sat_air_enthalpy_ip);

printf "si: %.6g\n", sat_air_enthalpy_si(25, 101_325);
printf "ip: %.6g\n", sat_air_enthalpy_ip(77, 14.696);
```

Output:

```text
si: 76306.7
ip: 40.4725
```

**Method:** It finds the saturated humidity ratio, then the moist-air enthalpy at that ratio.

### `standard_atm_pressure`

**In plain words:** Tells you the air pressure of a standard atmosphere at a height above sea level. Use it when you have no barometer reading.

**Call:**

```perl
my $result = Math::RiceMath::Psychro::standard_atm_pressure_si($altitude);
my $result = Math::RiceMath::Psychro::standard_atm_pressure_ip($altitude);
my $result = Math::RiceMath::Psychro::standard_atm_pressure_si32($altitude);
my $result = Math::RiceMath::Psychro::standard_atm_pressure_ip32($altitude);
```

Give the inputs in the order of the Inputs table. Names that end in `32` use 32-bit numbers.

**Inputs:**

The limits and messages below give SI numbers. In the IP forms, the temperature limits are -148 to 392 degF.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `altitude` | number | m (IP: ft) | Height above sea level | no limit in the code; tested: -500 to 10000 m, -1000 to 30000 ft |

**Result:** A number. Pressure of the standard atmosphere. Unit: Pa (IP: psi).

**Errors:**

- `Math::RiceMath::Psychro::Error::NonFinite`: An input is NaN (not a number) or infinite. Fix: Give a finite number.
- `Math::RiceMath::Psychro::Error::OutOfRange`: `altitude` is so high that the base of the formula is negative, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Psychro qw(standard_atm_pressure_si standard_atm_pressure_ip);

printf "si: %.6g\n", standard_atm_pressure_si(1000);
printf "ip: %.6g\n", standard_atm_pressure_ip(3000);
```

Output:

```text
si: 89874.5
ip: 13.1712
```

**Method:** It applies the published standard-atmosphere formula for pressure.

### `standard_atm_temperature`

**In plain words:** Tells you the air temperature of a standard atmosphere at a height above sea level. Use it as a default when you have no measured temperature.

**Call:**

```perl
my $result = Math::RiceMath::Psychro::standard_atm_temperature_si($altitude);
my $result = Math::RiceMath::Psychro::standard_atm_temperature_ip($altitude);
my $result = Math::RiceMath::Psychro::standard_atm_temperature_si32($altitude);
my $result = Math::RiceMath::Psychro::standard_atm_temperature_ip32($altitude);
```

Give the inputs in the order of the Inputs table. Names that end in `32` use 32-bit numbers.

**Inputs:**

The limits and messages below give SI numbers. In the IP forms, the temperature limits are -148 to 392 degF.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `altitude` | number | m (IP: ft) | Height above sea level | no limit in the code; tested: -500 to 10000 m, -1000 to 30000 ft |

**Result:** A number. Temperature of the standard atmosphere. Unit: degC (IP: degF).

**Errors:**

- `Math::RiceMath::Psychro::Error::NonFinite`: An input is NaN (not a number) or infinite. Fix: Give a finite number.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Psychro qw(standard_atm_temperature_si standard_atm_temperature_ip);

printf "si: %.6g\n", standard_atm_temperature_si(1000);
printf "ip: %.6g\n", standard_atm_temperature_ip(3000);
```

Output:

```text
si: 8.5
ip: 48.3014
```

**Method:** It applies the published standard-atmosphere formula for temperature.

### `station_pressure`

**In plain words:** Tells you the pressure that a barometer shows at your height, when you know the sea-level pressure of a weather report. It is the reverse of `sea_level_pressure`.

**Call:**

```perl
my $result = Math::RiceMath::Psychro::station_pressure_si($sea_level_pressure, $altitude, $t_dry_bulb);
my $result = Math::RiceMath::Psychro::station_pressure_ip($sea_level_pressure, $altitude, $t_dry_bulb);
my $result = Math::RiceMath::Psychro::station_pressure_si32($sea_level_pressure, $altitude, $t_dry_bulb);
my $result = Math::RiceMath::Psychro::station_pressure_ip32($sea_level_pressure, $altitude, $t_dry_bulb);
```

Give the inputs in the order of the Inputs table. Names that end in `32` use 32-bit numbers.

**Inputs:**

The limits and messages below give SI numbers. In the IP forms, the temperature limits are -148 to 392 degF.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sea_level_pressure` | number | Pa (IP: psi) | Pressure reduced to sea level | SI: no limit in the code; the tests cover 30000 to 110000 |
| `altitude` | number | m (IP: ft) | Height above sea level | no limit in the code; tested: -500 to 10000 m, -1000 to 30000 ft |
| `t_dry_bulb` | number | degC (IP: degF) | Dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover SI: -100 to 200; IP: -148 to 392 |

**Result:** A number. Pressure at the station. Unit: Pa (IP: psi).

**Errors:**

- `Math::RiceMath::Psychro::Error::NonFinite`: An input is NaN (not a number) or infinite. Fix: Give a finite number.
- `Math::RiceMath::Psychro::Error::OutOfRange`: The mean temperature of the air column, found from `t_dry_bulb` and `altitude`, is at or below absolute zero, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Psychro qw(station_pressure_si station_pressure_ip);

printf "si: %.6g\n", station_pressure_si(101_325, 1000, 25);
printf "ip: %.6g\n", station_pressure_ip(14.696, 3000, 77);
```

Output:

```text
si: 90466.7
ip: 13.2479
```

**Method:** It applies the hypsometric formula with the mean temperature of the air column.

### `sea_level_pressure`

**In plain words:** Tells you what the pressure would be at sea level, when you know the pressure at your height. Use it to compare readings from places at different heights.

**Call:**

```perl
my $result = Math::RiceMath::Psychro::sea_level_pressure_si($station_pressure, $altitude, $t_dry_bulb);
my $result = Math::RiceMath::Psychro::sea_level_pressure_ip($station_pressure, $altitude, $t_dry_bulb);
my $result = Math::RiceMath::Psychro::sea_level_pressure_si32($station_pressure, $altitude, $t_dry_bulb);
my $result = Math::RiceMath::Psychro::sea_level_pressure_ip32($station_pressure, $altitude, $t_dry_bulb);
```

Give the inputs in the order of the Inputs table. Names that end in `32` use 32-bit numbers.

**Inputs:**

The limits and messages below give SI numbers. In the IP forms, the temperature limits are -148 to 392 degF.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `station_pressure` | number | Pa (IP: psi) | Pressure that a barometer shows at the station | SI: no limit in the code; the tests cover 30000 to 110000 |
| `altitude` | number | m (IP: ft) | Height above sea level | no limit in the code; tested: -500 to 10000 m, -1000 to 30000 ft |
| `t_dry_bulb` | number | degC (IP: degF) | Dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover SI: -100 to 200; IP: -148 to 392 |

**Result:** A number. Pressure reduced to sea level. Unit: Pa (IP: psi).

**Errors:**

- `Math::RiceMath::Psychro::Error::NonFinite`: An input is NaN (not a number) or infinite. Fix: Give a finite number.
- `Math::RiceMath::Psychro::Error::OutOfRange`: The mean temperature of the air column, found from `t_dry_bulb` and `altitude`, is at or below absolute zero, or the result overflows. Fix: Give a value inside the limits in the Inputs table.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Psychro qw(sea_level_pressure_si sea_level_pressure_ip);

printf "si: %.6g\n", sea_level_pressure_si(95_000, 1000, 25);
printf "ip: %.6g\n", sea_level_pressure_ip(13.2, 3000, 77);
```

Output:

```text
si: 106402
ip: 14.6428
```

**Method:** It applies the hypsometric formula with the mean temperature of the air column.

### `calc_from_rel_hum`

**In plain words:** Gives you the whole moist-air state in one call, when you know the temperature, the relative humidity and the pressure. Use it when you need many properties at once.

**Call:**

```perl
my $result = Math::RiceMath::Psychro::calc_from_rel_hum_si($t_dry_bulb, $rel_hum, $pressure);
my $result = Math::RiceMath::Psychro::calc_from_rel_hum_ip($t_dry_bulb, $rel_hum, $pressure);
my $result = Math::RiceMath::Psychro::calc_from_rel_hum_si32($t_dry_bulb, $rel_hum, $pressure);
my $result = Math::RiceMath::Psychro::calc_from_rel_hum_ip32($t_dry_bulb, $rel_hum, $pressure);
```

Give the inputs in the order of the Inputs table. Names that end in `32` use 32-bit numbers.

**Inputs:**

The limits and messages below give SI numbers. In the IP forms, the temperature limits are -148 to 392 degF.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | degC (IP: degF) | Dry-bulb temperature (the air temperature that an ordinary thermometer shows) | SI: -100 to 200; IP: -148 to 392 |
| `rel_hum` | number | none | Relative humidity, as a fraction (0.5 means 50 %) | 0 to 1 |
| `pressure` | number | Pa (IP: psi) | Total air pressure | above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi |

**Result:** A hash reference with these fields. All fields are numbers. It does not contain `rel_hum`, because you gave that value.

| Field | Unit |
|---|---|
| `hum_ratio` | kg/kg (IP: lb/lb) |
| `t_wet_bulb` | degC (IP: degF) |
| `t_dew_point` | degC (IP: degF) |
| `vap_pres` | Pa (IP: psi) |
| `moist_air_enthalpy` | J/kg (IP: Btu/lb) |
| `moist_air_volume` | m3/kg (IP: ft3/lb) |
| `degree_of_saturation` | none |

**Errors:**

- `Math::RiceMath::Psychro::Error::NonFinite`: An input is NaN (not a number) or infinite. Fix: Give a finite number.
- `Math::RiceMath::Psychro::Error::OutOfRange`: An input is outside its range, or the dew point of the state is below -100. Fix: Give a value inside the limits in the Inputs table.
- `Math::RiceMath::Psychro::Error::InconsistentInputs`: The vapour pressure is not below `pressure`. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.
- `Math::RiceMath::Psychro::Error::NoConvergence`: The search for the answer does not reach its aim. The search always ends, so this error is very rare. Fix: Check the inputs. Report the values on the issues page.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Psychro qw(calc_from_rel_hum_si calc_from_rel_hum_ip);

my $air_si = calc_from_rel_hum_si(25, 0.5, 101_325);
printf "si %s: %.6g\n", $_, $air_si->{$_}
    for qw(hum_ratio t_wet_bulb t_dew_point vap_pres moist_air_enthalpy moist_air_volume degree_of_saturation);
my $air_ip = calc_from_rel_hum_ip(77, 0.5, 14.696);
printf "ip %s: %.6g\n", $_, $air_ip->{$_}
    for qw(hum_ratio t_wet_bulb t_dew_point vap_pres moist_air_enthalpy moist_air_volume degree_of_saturation);
```

Output:

```text
si hum_ratio: 0.00988104
si t_wet_bulb: 17.8893
si t_dew_point: 13.864
si vap_pres: 1584.61
si moist_air_enthalpy: 50322
si moist_air_volume: 0.858043
si degree_of_saturation: 0.492056
ip hum_ratio: 0.009881
ip t_wet_bulb: 64.1961
ip t_dew_point: 56.9552
ip vap_pres: 0.229828
ip moist_air_enthalpy: 29.3016
ip moist_air_volume: 13.7444
ip degree_of_saturation: 0.492056
```

**Method:** It calls the single functions in order and collects the results in one state.

### `calc_from_t_dew_point`

**In plain words:** Gives you the whole moist-air state in one call, when you know the temperature, the dew point and the pressure. Use it when you need many properties at once.

**Call:**

```perl
my $result = Math::RiceMath::Psychro::calc_from_t_dew_point_si($t_dry_bulb, $t_dew_point, $pressure);
my $result = Math::RiceMath::Psychro::calc_from_t_dew_point_ip($t_dry_bulb, $t_dew_point, $pressure);
my $result = Math::RiceMath::Psychro::calc_from_t_dew_point_si32($t_dry_bulb, $t_dew_point, $pressure);
my $result = Math::RiceMath::Psychro::calc_from_t_dew_point_ip32($t_dry_bulb, $t_dew_point, $pressure);
```

Give the inputs in the order of the Inputs table. Names that end in `32` use 32-bit numbers.

**Inputs:**

The limits and messages below give SI numbers. In the IP forms, the temperature limits are -148 to 392 degF.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | degC (IP: degF) | Dry-bulb temperature (the air temperature that an ordinary thermometer shows) | SI: -100 to 200; IP: -148 to 392 |
| `t_dew_point` | number | degC (IP: degF) | Dew-point temperature (the temperature at which the air starts to drop water) | SI: -100 to 200; IP: -148 to 392, and not above the dry-bulb temperature |
| `pressure` | number | Pa (IP: psi) | Total air pressure | above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi |

**Result:** A hash reference with these fields. All fields are numbers. It does not contain `t_dew_point`, because you gave that value.

| Field | Unit |
|---|---|
| `hum_ratio` | kg/kg (IP: lb/lb) |
| `t_wet_bulb` | degC (IP: degF) |
| `rel_hum` | none |
| `vap_pres` | Pa (IP: psi) |
| `moist_air_enthalpy` | J/kg (IP: Btu/lb) |
| `moist_air_volume` | m3/kg (IP: ft3/lb) |
| `degree_of_saturation` | none |

**Errors:**

- `Math::RiceMath::Psychro::Error::NonFinite`: An input is NaN (not a number) or infinite. Fix: Give a finite number.
- `Math::RiceMath::Psychro::Error::OutOfRange`: A temperature is outside -100 to 200, or `pressure` is 0 or below. Fix: Give a value inside the limits in the Inputs table.
- `Math::RiceMath::Psychro::Error::InconsistentInputs`: `t_dew_point` is above `t_dry_bulb`, or the saturation pressure at the dew point is not below `pressure`. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.
- `Math::RiceMath::Psychro::Error::NoConvergence`: The search for the answer does not reach its aim. The search always ends, so this error is very rare. Fix: Check the inputs. Report the values on the issues page.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Psychro qw(calc_from_t_dew_point_si calc_from_t_dew_point_ip);

my $air_si = calc_from_t_dew_point_si(25, 14, 101_325);
printf "si %s: %.6g\n", $_, $air_si->{$_}
    for qw(hum_ratio t_wet_bulb rel_hum vap_pres moist_air_enthalpy moist_air_volume degree_of_saturation);
my $air_ip = calc_from_t_dew_point_ip(77, 57, 14.696);
printf "ip %s: %.6g\n", $_, $air_ip->{$_}
    for qw(hum_ratio t_wet_bulb rel_hum vap_pres moist_air_enthalpy moist_air_volume degree_of_saturation);
```

Output:

```text
si hum_ratio: 0.00997013
si t_wet_bulb: 17.9615
si rel_hum: 0.504437
si vap_pres: 1598.67
si moist_air_enthalpy: 50548.9
si moist_air_volume: 0.858164
si degree_of_saturation: 0.496493
ip hum_ratio: 0.00989727
ip t_wet_bulb: 64.2198
ip rel_hum: 0.50081
ip vap_pres: 0.2302
ip moist_air_enthalpy: 29.3194
ip moist_air_volume: 13.7447
ip degree_of_saturation: 0.492866
```

**Method:** It calls the single functions in order and collects the results in one state.

### `calc_from_t_wet_bulb`

**In plain words:** Gives you the whole moist-air state in one call, when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you need many properties at once.

**Call:**

```perl
my $result = Math::RiceMath::Psychro::calc_from_t_wet_bulb_si($t_dry_bulb, $t_wet_bulb, $pressure);
my $result = Math::RiceMath::Psychro::calc_from_t_wet_bulb_ip($t_dry_bulb, $t_wet_bulb, $pressure);
my $result = Math::RiceMath::Psychro::calc_from_t_wet_bulb_si32($t_dry_bulb, $t_wet_bulb, $pressure);
my $result = Math::RiceMath::Psychro::calc_from_t_wet_bulb_ip32($t_dry_bulb, $t_wet_bulb, $pressure);
```

Give the inputs in the order of the Inputs table. Names that end in `32` use 32-bit numbers.

**Inputs:**

The limits and messages below give SI numbers. In the IP forms, the temperature limits are -148 to 392 degF.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | degC (IP: degF) | Dry-bulb temperature (the air temperature that an ordinary thermometer shows) | SI: -100 to 200; IP: -148 to 392 |
| `t_wet_bulb` | number | degC (IP: degF) | Wet-bulb temperature (what a thermometer with a wet cloth on its tip shows) | SI: -100 to 200; IP: -148 to 392, and not above the dry-bulb temperature |
| `pressure` | number | Pa (IP: psi) | Total air pressure | above 0; tested: 1000 to 1000000 Pa, 0.145 to 145 psi |

**Result:** A hash reference with these fields. All fields are numbers. It does not contain `t_wet_bulb`, because you gave that value.

| Field | Unit |
|---|---|
| `hum_ratio` | kg/kg (IP: lb/lb) |
| `t_dew_point` | degC (IP: degF) |
| `rel_hum` | none |
| `vap_pres` | Pa (IP: psi) |
| `moist_air_enthalpy` | J/kg (IP: Btu/lb) |
| `moist_air_volume` | m3/kg (IP: ft3/lb) |
| `degree_of_saturation` | none |

**Errors:**

- `Math::RiceMath::Psychro::Error::NonFinite`: An input is NaN (not a number) or infinite. Fix: Give a finite number.
- `Math::RiceMath::Psychro::Error::OutOfRange`: A temperature is outside -100 to 200, `pressure` is 0 or below, or the dew point of the state is below -100. Fix: Give a value inside the limits in the Inputs table.
- `Math::RiceMath::Psychro::Error::InconsistentInputs`: `t_wet_bulb` is above `t_dry_bulb`, or a saturation or vapour pressure is not below `pressure`. Fix: Give values that can exist in the same sample of air. Check the pressure and the units.
- `Math::RiceMath::Psychro::Error::NoConvergence`: The search for the answer does not reach its aim. The search always ends, so this error is very rare. Fix: Check the inputs. Report the values on the issues page.

**Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Psychro qw(calc_from_t_wet_bulb_si calc_from_t_wet_bulb_ip);

my $air_si = calc_from_t_wet_bulb_si(25, 18, 101_325);
printf "si %s: %.6g\n", $_, $air_si->{$_}
    for qw(hum_ratio t_dew_point rel_hum vap_pres moist_air_enthalpy moist_air_volume degree_of_saturation);
my $air_ip = calc_from_t_wet_bulb_ip(77, 65, 14.696);
printf "ip %s: %.6g\n", $_, $air_ip->{$_}
    for qw(hum_ratio t_dew_point rel_hum vap_pres moist_air_enthalpy moist_air_volume degree_of_saturation);
```

Output:

```text
si hum_ratio: 0.0100177
si t_dew_point: 14.0722
si rel_hum: 0.506807
si vap_pres: 1606.18
si moist_air_enthalpy: 50670.2
si moist_air_volume: 0.858229
si degree_of_saturation: 0.498863
ip hum_ratio: 0.0104362
ip t_dew_point: 58.4501
ip rel_hum: 0.527632
ip vap_pres: 0.242529
ip moist_air_enthalpy: 29.9096
ip moist_air_volume: 13.7565
ip degree_of_saturation: 0.519705
```

**Method:** It calls the single functions in order and collects the results in one state.

## Errors

A function that cannot give a result throws an object. Its class is a subclass of `Math::RiceMath::Psychro::Error`. Catch it with `eval`, then test it with `->isa`, as in the Quick start.

| Class | Cause |
|---|---|
| `Math::RiceMath::Psychro::Error::OutOfRange` | An input is outside its limits. |
| `Math::RiceMath::Psychro::Error::InconsistentInputs` | The inputs do not make one possible state of air. |
| `Math::RiceMath::Psychro::Error::NonFinite` | An input is NaN (not a number) or infinite. |
| `Math::RiceMath::Psychro::Error::NoConvergence` | A search for the answer did not reach its aim. |
| `Math::RiceMath::Psychro::Error::NullPointer` | The C library got no place for a result. The Perl module always gives one. |
| `Math::RiceMath::Psychro::Error::LibraryNotFound` | Perl cannot find the C library. This error occurs at the `use` line. Build the library, or set `RICEMATH_PSYCHRO_LIB`. |

Each object has these methods:

- `status`: the status number from the C library.
- `kind`: the number of the error kind.
- `kind_name`: the name of the error kind, for example `out_of_range`.
- `field`: the name of the bad input. It can be undefined.
- `position`: the position of the bad input, from 0. It can be undefined.

An error object prints as a short message. Give every input of a function. A missing input counts as 0, and Perl can show a warning.

## Number types

- The `_si` and `_ip` functions use 64-bit numbers. A result has about 15 correct digits.
- The `_si32` and `_ip32` functions use 32-bit numbers. A result has about 7 correct digits. Perl gets the 32-bit value as a normal Perl number.
- A function with one result gives a number. A function with more results gives a hash reference.

## Accuracy

The results of the Perl module are the results of the Rust core, bit for bit. The package tests compare the bits of the stored test results, in 64-bit and 32-bit numbers.

The Rust core was compared with a calculation with 50 digits, with PsychroLib values, with table values and, for five functions, with CoolProp values. In the largest comparison, every result was inside its limit:

- The largest relative error of a result that is not near 0 was 5.2e-10 (the function `t_dew_point_from_hum_ratio`, SI).
- The largest absolute error was 8.8e-7 J/kg, on an enthalpy of about 50000 J/kg. The relative error there was 2e-14.
- The temperature conversions are exact up to 2.8e-14 degrees.

The equations are those that PsychroLib implements.

See also: ASHRAE Handbook, Fundamentals (2017), ch. 1, as cited by PsychroLib. Further reading only. Nobody on the project has read it.
See also: ASHRAE does not certify, approve or endorse this library.

The library does not replace a check of the result by a qualified person.

See the [measured accuracy](https://github.com/ricemath/ricemath-psychro/blob/main/docs/accuracy-measured.md) for every function.

### Numbers with an uncertainty

The module `Math::RiceMath::Psychro::Uncertain` has a form with an uncertainty for each function of the C header `ricemath_psychro_uncertain.h` (172 forms: SI, IP, double and single precision). The name is the plain name with the suffix `_u`, for example `sat_vap_pres_si_u`, `calc_from_rel_hum_ip_u` and `t_celsius_from_t_kelvin_si_u`. Single-precision forms are `NAME_si_f32_u` and `NAME_ip_f32_u`. The module is written by `tools/gen_perl_uncertain.py` from the C header.

Give each input as a number (exact) or as an array reference `[value, std_dev]`. The last argument can be a hash reference `{ corr => [...] }` with the `n * n` correlations, row by row. Without it, the inputs are independent. The result is a hash reference with one entry for each output. Each entry has `value`, `std_dev`, `gradient` (one number for each input), `note`, `near_limit`, `source` and `unavailable`. An output at a jump of a formula is `unavailable`: its `value` and `std_dev` are `undef`. The results are first-order estimates.

```perl
use Math::RiceMath::Psychro::Uncertain qw(sat_vap_pres_si_u);
my $r = sat_vap_pres_si_u( [ 25, 0.1 ] );
printf "%.4f +- %.4f Pa\n", $r->{sat_vap_pres}{value}, $r->{sat_vap_pres}{std_dev};
```

A bad input, or a standard deviation that is negative or not finite, throws `Math::RiceMath::Psychro::Error`, as the plain functions do. The test `perl/t/31-uncertain.t` reads the C header and fails with the name of a function that is not in the module. It also compares the gradients with the reference data of `tests/data/uncertain_reference.tsv`.
See [numbers with an uncertainty](https://github.com/ricemath/ricemath-psychro/blob/main/docs/guide/numbers-with-an-uncertainty.md) for the available language interfaces.

## Comfort and air process functions in detail

Each section below has the plain words, the call, the inputs, the result and the errors of one function. The order is the order of the functions page.

### `heat_index_f`

**In plain words:** Tells you how hot the air feels when it is warm and humid. Use it for a weather station or a work-safety log.

**Call:**
```perl
Math::RiceMath::Psychro::Comfort::heat_index_f($t_f, $rel_hum)
```
**Inputs:**
- `t_f`: air temperature, in degF. Allowed: 80 or more.
- `rel_hum`: relative humidity as a fraction. Allowed: 0.4 to 1.

**Result:** Heat index, in degF.

**Errors:**
- `t_f` is below 80 or `rel_hum` is below 0.4 (the fitted range). The error kind is `out_of_range`.
- `rel_hum` is above 1 or below 0. The error kind is `out_of_range`.

The function dies with a `Math::RiceMath::Psychro::Error` object.

### `heat_index_c`

**In plain words:** The same 'feels like' heat value, with the temperature in degC.

**Call:**
```perl
Math::RiceMath::Psychro::Comfort::heat_index_c($t_c, $rel_hum)
```
**Inputs:**
- `t_c`: air temperature, in degC. Allowed: 26.67 (80 degF) or more.
- `rel_hum`: relative humidity as a fraction. Allowed: 0.4 to 1.

**Result:** Heat index, in degC.

**Errors:**
- `t_c` is below 26.67 or `rel_hum` is below 0.4. The error kind is `out_of_range`.
- An input is NaN or infinite. The error kind is `non_finite`.

The function dies with a `Math::RiceMath::Psychro::Error` object.

### `heat_index_f_or_air`

**In plain words:** Gives the heat index in degF, or the air temperature when the heat index does not apply.

**Call:**
```perl
Math::RiceMath::Psychro::Comfort::heat_index_f_or_air($t_f, $rel_hum)
```
**Inputs:**
- `t_f`: air temperature, in degF.
- `rel_hum`: relative humidity as a fraction, 0 to 1.

**Result:** Heat index, or `t_f` outside the fitted range.

**Errors:**
- An input is NaN or infinite, or `rel_hum` is outside 0 to 1.

The function dies with a `Math::RiceMath::Psychro::Error` object.

### `heat_index_c_or_air`

**In plain words:** Gives the heat index in degC, or the air temperature when the heat index does not apply.

**Call:**
```perl
Math::RiceMath::Psychro::Comfort::heat_index_c_or_air($t_c, $rel_hum)
```
**Inputs:**
- `t_c`: air temperature, in degC.
- `rel_hum`: relative humidity as a fraction, 0 to 1.

**Result:** Heat index, or `t_c` outside the fitted range.

**Errors:**
- An input is NaN or infinite, or `rel_hum` is outside 0 to 1.

The function dies with a `Math::RiceMath::Psychro::Error` object.

### `heat_index_in_fitted_range`

**In plain words:** Tells you whether the heat index formula applies to a temperature and humidity.

**Call:**
```perl
Math::RiceMath::Psychro::Comfort::heat_index_in_fitted_range($t_f, $rel_hum)
```
**Inputs:**
- `t_f`: air temperature, in degF.
- `rel_hum`: relative humidity as a fraction.

**Result:** `true` when `t_f` is 80 or more and `rel_hum` is 0.4 or more.

**Errors:**
- It does not fail. A NaN gives `false`.

### `wind_chill_f`

**In plain words:** Tells you how cold the air feels with the wind. Use it for cold-weather displays.

**Call:**
```perl
Math::RiceMath::Psychro::Comfort::wind_chill_f($t_f, $v_mph)
```
**Inputs:**
- `t_f`: air temperature, in degF. Allowed: 50 or less.
- `v_mph`: wind speed, in miles per hour. Allowed: more than 3.

**Result:** Wind chill, in degF.

**Errors:**
- `t_f` is above 50 or `v_mph` is 3 or less. The error kind is `out_of_range`.
- An input is NaN or infinite. The error kind is `non_finite`.

The function dies with a `Math::RiceMath::Psychro::Error` object.

### `wind_chill_f_or_air`

**In plain words:** Gives the wind chill in degF, or the air temperature when the wind chill does not apply.

**Call:**
```perl
Math::RiceMath::Psychro::Comfort::wind_chill_f_or_air($t_f, $v_mph)
```
**Inputs:**
- `t_f`: air temperature, in degF.
- `v_mph`: wind speed, in miles per hour.

**Result:** Wind chill, or `t_f` outside the valid range.

**Errors:**
- An input is NaN or infinite.

The function dies with a `Math::RiceMath::Psychro::Error` object.

### `wind_chill_c`

**In plain words:** The same wind chill, with the temperature in degC and the wind in km/h.

**Call:**
```perl
Math::RiceMath::Psychro::Comfort::wind_chill_c($t_c, $v_kmh)
```
**Inputs:**
- `t_c`: air temperature, in degC. Allowed: 10 or less.
- `v_kmh`: wind speed, in km/h. Allowed: more than 4.828032.

**Result:** Wind chill, in degC.

**Errors:**
- `t_c` is above 10 or `v_kmh` is too low. The error kind is `out_of_range`.
- An input is NaN or infinite. The error kind is `non_finite`.

The function dies with a `Math::RiceMath::Psychro::Error` object.

### `wind_chill_c_or_air`

**In plain words:** Gives the wind chill in degC, or the air temperature when the wind chill does not apply.

**Call:**
```perl
Math::RiceMath::Psychro::Comfort::wind_chill_c_or_air($t_c, $v_kmh)
```
**Inputs:**
- `t_c`: air temperature, in degC.
- `v_kmh`: wind speed, in km/h.

**Result:** Wind chill, or `t_c` outside the valid range.

**Errors:**
- An input is NaN or infinite.

The function dies with a `Math::RiceMath::Psychro::Error` object.

### `humidex`

**In plain words:** Tells you how hot and humid the air feels in the Canadian humidex scale.

**Call:**
```perl
Math::RiceMath::Psychro::Comfort::humidex($t_c, $dew_point_c)
```
**Inputs:**
- `t_c`: air temperature, in degC.
- `dew_point_c`: dew point, in degC. Allowed: above -273.15 and not above `t_c`.

**Result:** Humidex (a number on a degC-like scale).

**Errors:**
- `dew_point_c` is above `t_c`. The error kind is `inconsistent_inputs`.
- `dew_point_c` is at or below -273.15. The error kind is `out_of_range`.
- An input is NaN or infinite. The error kind is `non_finite`.

The function dies with a `Math::RiceMath::Psychro::Error` object.

### `humidex_from_rh`

**In plain words:** The humidex from a temperature and a relative humidity.

**Call:**
```perl
Math::RiceMath::Psychro::Comfort::humidex_from_rh($t_c, $rel_hum)
```
**Inputs:**
- `t_c`: air temperature, in degC.
- `rel_hum`: relative humidity as a fraction, 0 to 1.

**Result:** Humidex.

**Errors:**
- The errors of the dew-point function and of humidex. A relative humidity outside 0 to 1 is `out_of_range`.

The function dies with a `Math::RiceMath::Psychro::Error` object.

### `humidex_band`

**In plain words:** Puts a humidex value into one of five ranges.

**Call:**
```perl
Math::RiceMath::Psychro::Comfort::humidex_band($h)
```
**Inputs:**
- `h`: a humidex value.

**Result:** One of `Under20`, `From20To29`, `From30To39`, `From40To45`, `Over45`.

**Errors:**
- It does not fail. A NaN gives `Under20`.

### `mix_streams`

**In plain words:** Mixes two air streams and gives the state of the mixture. Use it for return air and outside air.

**Call:**
```perl
Math::RiceMath::Psychro::Comfort::mix_streams_si($m1, $t1, $w1, $m2, $t2, $w2, $pressure)
Math::RiceMath::Psychro::Comfort::mix_streams_ip($m1, $t1, $w1, $m2, $t2, $w2, $pressure)
```

The name ends with `Si` or `_si` for SI units, and with `Ip` or `_ip` for IP units.

**Inputs:** `m1`, `m2` (dry-air flows, kg/s, above 0); `t1`, `t2` (degC); `w1`, `w2` (humidity ratios, kg/kg, 0 or more); `pressure` (Pa, above 0).

**Result:** A `MixResult` with the dry-air flow, the dry-bulb temperature, the humidity ratio, the enthalpy, the relative humidity and `fog`. When `fog` is true, liquid water forms; the state shown is the formal one and the true final state is not computed.

**Errors:** a flow is 0 or below, a humidity ratio is below 0, the pressure is 0 or below, or a number is not finite.

The function dies with a `Math::RiceMath::Psychro::Error` object.

### `mix_fraction_for_temperature`

**In plain words:** Finds the share of stream 1 in the mixture that gives a wanted temperature.

**Call:**
```perl
Math::RiceMath::Psychro::Comfort::mix_fraction_for_temperature_si($t1, $w1, $t2, $w2, $t_target, $pressure)
Math::RiceMath::Psychro::Comfort::mix_fraction_for_temperature_ip($t1, $w1, $t2, $w2, $t_target, $pressure)
```

The name ends with `Si` or `_si` for SI units, and with `Ip` or `_ip` for IP units.

**Inputs:** `t1`, `w1`, `t2`, `w2`, `t_target` (degC) and `pressure` (Pa).

**Result:** The dry-air mass fraction of stream 1, from 0 to 1.

**Errors:** `t_target` is outside the two stream temperatures, or `t1` equals `t2`.

The function dies with a `Math::RiceMath::Psychro::Error` object.

### `mix_fraction_for_humidity`

**In plain words:** Finds the share of stream 1 that gives a wanted humidity ratio: `(w_target - w2) / (w1 - w2)`.

**Call:**
```perl
Math::RiceMath::Psychro::Comfort::mix_fraction_for_humidity_si($w1, $w2, $w_target)
Math::RiceMath::Psychro::Comfort::mix_fraction_for_humidity_ip($w1, $w2, $w_target)
```

The name ends with `Si` or `_si` for SI units, and with `Ip` or `_ip` for IP units.

**Inputs:** `w1`, `w2`, `w_target` (kg/kg).

**Result:** The dry-air mass fraction of stream 1, from 0 to 1.

**Errors:** `w_target` is outside the two streams, or `w1` equals `w2`.

The function dies with a `Math::RiceMath::Psychro::Error` object.

### `sensible_heat`

**In plain words:** The heat to warm or cool air when its humidity ratio does not change, in W for a flow in kg/s.

**Call:**
```perl
Math::RiceMath::Psychro::Comfort::sensible_heat_si($m, $t_in, $t_out, $w, $pressure)
Math::RiceMath::Psychro::Comfort::sensible_heat_ip($m, $t_in, $t_out, $w, $pressure)
```

The name ends with `Si` or `_si` for SI units, and with `Ip` or `_ip` for IP units.

**Inputs:** `m` (kg/s), `t_in`, `t_out` (degC), `w` (kg/kg), `pressure` (Pa).

**Result:** `m (h(t_out, w) - h(t_in, w))`; positive for heating.

**Errors:** `w` is below 0 or the pressure is 0 or below.

The function dies with a `Math::RiceMath::Psychro::Error` object.

### `coil_loads`

**In plain words:** The condensate and the heat taken out by a cooling coil that also dries the air, split into a sensible and a latent part.

**Call:**
```perl
Math::RiceMath::Psychro::Comfort::coil_loads_si($m, $t_in, $w_in, $t_out, $w_out, $t_condensate)
Math::RiceMath::Psychro::Comfort::coil_loads_ip($m, $t_in, $w_in, $t_out, $w_out, $t_condensate)
```

The name ends with `Si` or `_si` for SI units, and with `Ip` or `_ip` for IP units.

**Inputs:** `m` (kg/s), `t_in`, `w_in`, `t_out`, `w_out`, `t_condensate` (degC).

**Result:** `CoilLoads`: condensate flow, total, sensible, latent and sensible heat ratio. The split is a convention: the sensible part is the cooling at the outlet humidity ratio. The condensate enthalpy uses 4186 J/(kg K), a round value that is not from a read source.

**Errors:** a flow is 0 or below, a humidity ratio is below 0, or `w_out` is above `w_in`.

The function dies with a `Math::RiceMath::Psychro::Error` object.

### `humidify_steam`

**In plain words:** The state of the air after steam is added. You give the specific enthalpy of the steam in the reference state of the crate (liquid water at 0 degC is 0); the crate has no steam table.

**Call:**
```perl
Math::RiceMath::Psychro::Comfort::humidify_steam_si($m, $t_in, $w_in, $steam_flow, $steam_enthalpy, $pressure)
Math::RiceMath::Psychro::Comfort::humidify_steam_ip($m, $t_in, $w_in, $steam_flow, $steam_enthalpy, $pressure)
```

The name ends with `Si` or `_si` for SI units, and with `Ip` or `_ip` for IP units.

**Inputs:** `m`, `steam_flow` (kg/s), `t_in` (degC), `w_in` (kg/kg), `steam_enthalpy` (J/kg), `pressure` (Pa).

**Result:** A `ProcessState` with temperature, humidity ratio, enthalpy and relative humidity.

**Errors:** `m` is 0 or below, the steam flow or humidity ratio is below 0, or a number is not finite.

The function dies with a `Math::RiceMath::Psychro::Error` object.

### `humidify_adiabatic`

**In plain words:** The state after a spray or pad humidifier or a direct evaporative cooler. The wet-bulb temperature stays constant.

**Call:**
```perl
Math::RiceMath::Psychro::Comfort::humidify_adiabatic_si($t_in, $w_in, $effectiveness, $pressure)
Math::RiceMath::Psychro::Comfort::humidify_adiabatic_ip($t_in, $w_in, $effectiveness, $pressure)
```

The name ends with `Si` or `_si` for SI units, and with `Ip` or `_ip` for IP units.

**Inputs:** `t_in` (degC), `w_in` (kg/kg), `effectiveness` (0 to 1), `pressure` (Pa).

**Result:** A `ProcessState`; `t_out = t_in - effectiveness (t_in - t_wb)`.

**Errors:** the effectiveness is outside 0 to 1, or the humidity ratio is below 0.

The function dies with a `Math::RiceMath::Psychro::Error` object.

### `coil_bypass`

**In plain words:** The air state after a coil with a bypass factor: a share of the air passes the coil unchanged, the rest leaves saturated at the apparatus dew point. Textbooks often define the factor with temperatures, and then the values differ a little.

**Call:**
```perl
Math::RiceMath::Psychro::Comfort::coil_bypass_si($t_in, $w_in, $t_apparatus_dew_point, $bypass_factor, $pressure)
Math::RiceMath::Psychro::Comfort::coil_bypass_ip($t_in, $w_in, $t_apparatus_dew_point, $bypass_factor, $pressure)
```

The name ends with `Si` or `_si` for SI units, and with `Ip` or `_ip` for IP units.

**Inputs:** `t_in` (degC), `w_in` (kg/kg), `t_apparatus_dew_point` (degC), `bypass_factor` (0 to 1), `pressure` (Pa).

**Result:** A `ProcessState`. Factor 1 gives the inlet air; factor 0 gives the saturated air.

**Errors:** the bypass factor is outside 0 to 1, or the humidity ratio is below 0.

The function dies with a `Math::RiceMath::Psychro::Error` object.

### `bypass_factor_of`

**In plain words:** The bypass factor from enthalpies: `(h_out - h_adp) / (h_in - h_adp)`.

**Call:**
```perl
Math::RiceMath::Psychro::Comfort::bypass_factor_of_si($h_in, $h_out, $h_adp)
Math::RiceMath::Psychro::Comfort::bypass_factor_of_ip($h_in, $h_out, $h_adp)
```

The name ends with `Si` or `_si` for SI units, and with `Ip` or `_ip` for IP units.

**Inputs:** `h_in`, `h_out`, `h_adp` (J/kg of dry air).

**Result:** The factor, without a unit.

**Errors:** `h_in` equals `h_adp`.

The function dies with a `Math::RiceMath::Psychro::Error` object.

### `dry_air_mass_flow`

**In plain words:** Turns a volume flow of moist air into a flow of dry air: `volume_flow / v`.

**Call:**
```perl
Math::RiceMath::Psychro::Comfort::dry_air_mass_flow_si($volume_flow, $t, $w, $pressure)
Math::RiceMath::Psychro::Comfort::dry_air_mass_flow_ip($volume_flow, $t, $w, $pressure)
```

The name ends with `Si` or `_si` for SI units, and with `Ip` or `_ip` for IP units.

**Inputs:** `volume_flow` (m3/s, above 0), `t` (degC), `w` (kg/kg), `pressure` (Pa).

**Result:** The dry-air flow, in kg/s.

**Errors:** the volume flow is 0 or below, the humidity ratio is below 0, or the pressure is 0 or below.

The function dies with a `Math::RiceMath::Psychro::Error` object.


## Release notes

### 0.1.1

The Perl module is available from this repository. It is not on CPAN.

- All 45 functions, in SI and IP units, with 64-bit and 32-bit numbers.
- One error class for each kind of error.

The [full CHANGELOG.md](https://github.com/ricemath/ricemath-psychro/blob/main/CHANGELOG.md) has the notes for all languages.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-psychro/issues).

## Technical notes

The module has no copy of the calculations and uses no XS code. It calls the [C library](https://github.com/ricemath/ricemath-psychro/blob/main/docs/c-api.md). FFI::Platypus is its only dependency at run time.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-psychro/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-psychro/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
