# Perl binding

## Status

The Perl dist `perl/` (`Math::RiceMath::Psychro`) is in this repository only. It is not on CPAN, and nothing is uploaded.

## Why this route

The dist calls the C library (`ricemath-psychro-capi`) with FFI::Platypus, its only runtime dependency. It does not use XS and has no copy of the maths. A Perl result has the same bits as the Rust result. See [the C page](c-api.md).

## Install

You need a C library and the Perl module. The module calls the C library. It does not contain the maths.

1. Get the C library. Download a prebuilt file from [the releases page](https://github.com/ricemath/ricemath-psychro/releases). Put the file where the module can find it: set `RICEMATH_PSYCHRO_LIB` to the file, or install it in a system library directory. The file is `libricemath_psychro_capi.so`, `libricemath_psychro_capi.dylib` or `ricemath_psychro_capi.dll`.
2. Install the Perl module from CPAN:

   ```text
   cpanm Math::RiceMath::Psychro
   ```

   The module page is on MetaCPAN: [https://metacpan.org/pod/Math::RiceMath::Psychro](https://metacpan.org/pod/Math::RiceMath::Psychro).

3. To build from source instead, follow the steps in [Setup](#setup).

## Setup

1. Build the C library: `cargo build --release -p ricemath-psychro-capi`.
2. Install FFI::Platypus 2.00 or newer. The tests use Test2::V0.
3. Set `RICEMATH_PSYCHRO_LIB` to the library file, or leave it unset. If it is unset, the module searches `Alien::RiceMath`, the share directory, `FFI::CheckLib`, the system library directories and `target/release` of the repository. The file name is `libricemath_psychro_capi.so`, `.dylib` on macOS, or `ricemath_psychro_capi.dll` on Windows.
4. Run a script with `perl -Iperl/lib script.pl`.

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

## Errors

A call with a bad input throws an object of `Math::RiceMath::Psychro::Error`. It has these methods: `status`, `kind`, `kind_name`, `field` (the name of the input) and `position`. It stringifies to a message. Each C error kind has a subclass: `OutOfRange`, `InconsistentInputs`, `NoConvergence`, `NonFinite` and `NullPointer`. A missing C library throws `LibraryNotFound`. Catch an error with `eval` and test it with `->isa`.

## Lint and tests

`tools/gate.sh` runs these Perl steps:

- `perl -c` on every file, and `podchecker` on every module.
- `perlcritic` at severity 3 with `perl/.perlcriticrc`.
- `perltidy -st` with `perl/.perltidyrc`: the output must equal the file.
- `prove -I perl/lib -r perl/t`: the tests under `perl/t/`, including the replay of every fixture row, the check of this page (`20-docs.t`) and the dist check (`21-dist.t`).
- A tarball check: `make dist`, then `perl Makefile.PL && make test` on the unpacked tarball outside the repository.

A lint exception is written on the line it covers, with a policy name and a reason:

```perl
## no critic (Policy::Name) -- reason
```

## Example

The script `perl/examples/example.pl`:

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
