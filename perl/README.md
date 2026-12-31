# Math::RiceMath::Psychro

This module calculates psychrometric properties of moist air.
Examples are humidity ratio, dew point, wet-bulb temperature, enthalpy and vapour pressure.
It has IP and SI units, in double and single precision.
It calls the ricemath-psychro C library with FFI::Platypus.

## Install

```text
cpanm Math::RiceMath::Psychro@0.1.2
```

If the registry does not have this version, build it from the source:

1. Get a prebuilt C archive from <https://github.com/ricemath/ricemath-psychro/releases>.
2. Unpack the archive.
3. Set `RICEMATH_PSYCHRO_LIB` to the path of the shared library in the archive.
4. See [the Perl page](https://github.com/ricemath/ricemath-psychro/blob/main/docs/perl.md).

The library file is `.so` on Linux, `.dylib` on macOS and `.dll` on Windows.

## Example

```perl
use strict;
use warnings;
use Math::RiceMath::Psychro qw(t_dew_point_from_rel_hum_ip);

printf "%.4f\n", t_dew_point_from_rel_hum_ip( 75, 0.5 );
```

Read [docs/perl.md](https://github.com/ricemath/ricemath-psychro/blob/HEAD/docs/perl.md) for all functions.

## Licence

MIT OR Apache-2.0. See the file `LICENSE`.

<!-- comfort-functions:begin (python3 -I tools/gen_comfort_pages.py) -->

## Comfort and air process functions

This language has the 44 comfort and air process functions of the C library. Each function takes numbers and returns the value, or a hash for a process. A name with `_f32` takes 32-bit numbers. A name with `_si` or `_ip` is a process in SI or IP units.

| Function | What it does |
|---|---|
| `Math::RiceMath::Psychro::Comfort::heat_index_f` | t_f in degF, rel_hum a fraction; result degF. |
| `Math::RiceMath::Psychro::Comfort::heat_index_c` | t_c in degC, rel_hum a fraction; result degC. |
| `Math::RiceMath::Psychro::Comfort::heat_index_f_or_air` | as heat_index_f; the air temperature outside the fit. |
| `Math::RiceMath::Psychro::Comfort::heat_index_c_or_air` | as heat_index_c; the air temperature outside the fit. |
| `Math::RiceMath::Psychro::Comfort::wind_chill_f` | t_f in degF, v_mph in mph; result degF. |
| `Math::RiceMath::Psychro::Comfort::wind_chill_c` | t_c in degC, v_kmh in km/h; result degC. |
| `Math::RiceMath::Psychro::Comfort::wind_chill_f_or_air` | as wind_chill_f; the air temperature outside the range. |
| `Math::RiceMath::Psychro::Comfort::wind_chill_c_or_air` | as wind_chill_c; the air temperature outside the range. |
| `Math::RiceMath::Psychro::Comfort::humidex` | t_c and dew_point_c in degC; result humidex number. |
| `Math::RiceMath::Psychro::Comfort::humidex_from_rh` | t_c in degC, rel_hum a fraction; result humidex number. |
| `Math::RiceMath::Psychro::Comfort::heat_index_in_fitted_range` | 1 inside the fitted range (t_f degF), else 0; NaN gives 0. |
| `Math::RiceMath::Psychro::Comfort::humidex_band` | Humidex band code 0 to 4. |
| `Math::RiceMath::Psychro::Comfort::heat_index_f_f32` | t_f in degF, rel_hum a fraction; result degF. |
| `Math::RiceMath::Psychro::Comfort::heat_index_c_f32` | t_c in degC, rel_hum a fraction; result degC. |
| `Math::RiceMath::Psychro::Comfort::heat_index_f_or_air_f32` | as heat_index_f; the air temperature outside the fit. |
| `Math::RiceMath::Psychro::Comfort::heat_index_c_or_air_f32` | as heat_index_c; the air temperature outside the fit. |
| `Math::RiceMath::Psychro::Comfort::wind_chill_f_f32` | t_f in degF, v_mph in mph; result degF. |
| `Math::RiceMath::Psychro::Comfort::wind_chill_c_f32` | t_c in degC, v_kmh in km/h; result degC. |
| `Math::RiceMath::Psychro::Comfort::wind_chill_f_or_air_f32` | as wind_chill_f; the air temperature outside the range. |
| `Math::RiceMath::Psychro::Comfort::wind_chill_c_or_air_f32` | as wind_chill_c; the air temperature outside the range. |
| `Math::RiceMath::Psychro::Comfort::humidex_f32` | t_c and dew_point_c in degC; result humidex number. |
| `Math::RiceMath::Psychro::Comfort::humidex_from_rh_f32` | t_c in degC, rel_hum a fraction; result humidex number. |
| `Math::RiceMath::Psychro::Comfort::heat_index_in_fitted_range_f32` | 1 inside the fitted range (t_f degF), else 0; NaN gives 0. |
| `Math::RiceMath::Psychro::Comfort::humidex_band_f32` | Humidex band code 0 to 4. |
| `Math::RiceMath::Psychro::Comfort::mix_streams_si` | Mix two streams; flows per dry air. |
| `Math::RiceMath::Psychro::Comfort::mix_fraction_for_temperature_si` | Fraction of stream 1 for a target temperature. |
| `Math::RiceMath::Psychro::Comfort::mix_fraction_for_humidity_si` | Fraction of stream 1 for a target humidity ratio. |
| `Math::RiceMath::Psychro::Comfort::sensible_heat_si` | Sensible heat of a stream with no condensate. |
| `Math::RiceMath::Psychro::Comfort::coil_loads_si` | Loads of a cooling and dehumidifying coil. |
| `Math::RiceMath::Psychro::Comfort::humidify_steam_si` | Add steam to a stream. |
| `Math::RiceMath::Psychro::Comfort::humidify_adiabatic_si` | Spray or pad humidifier. |
| `Math::RiceMath::Psychro::Comfort::coil_bypass_si` | Coil with a bypass factor. |
| `Math::RiceMath::Psychro::Comfort::bypass_factor_of_si` | Bypass factor from enthalpies. |
| `Math::RiceMath::Psychro::Comfort::dry_air_mass_flow_si` | Dry-air mass flow from a volume flow. |
| `Math::RiceMath::Psychro::Comfort::mix_streams_ip` | Mix two streams; flows per dry air. |
| `Math::RiceMath::Psychro::Comfort::mix_fraction_for_temperature_ip` | Fraction of stream 1 for a target temperature. |
| `Math::RiceMath::Psychro::Comfort::mix_fraction_for_humidity_ip` | Fraction of stream 1 for a target humidity ratio. |
| `Math::RiceMath::Psychro::Comfort::sensible_heat_ip` | Sensible heat of a stream with no condensate. |
| `Math::RiceMath::Psychro::Comfort::coil_loads_ip` | Loads of a cooling and dehumidifying coil. |
| `Math::RiceMath::Psychro::Comfort::humidify_steam_ip` | Add steam to a stream. |
| `Math::RiceMath::Psychro::Comfort::humidify_adiabatic_ip` | Spray or pad humidifier. |
| `Math::RiceMath::Psychro::Comfort::coil_bypass_ip` | Coil with a bypass factor. |
| `Math::RiceMath::Psychro::Comfort::bypass_factor_of_ip` | Bypass factor from enthalpies. |
| `Math::RiceMath::Psychro::Comfort::dry_air_mass_flow_ip` | Dry-air mass flow from a volume flow. |

<!-- comfort-functions:end -->

## Comfort and air process functions with an uncertainty

Perl does not have `heat_index_f_u`, `heat_index_c_u`, `wind_chill_f_u`, `wind_chill_c_u`, `humidex_u`, `humidex_from_rh_u`, `mix_streams_u` and `coil_loads_u`. No Perl function takes a number with an uncertainty: the module has no record type for `rm_measured`. These C functions take `rm_measured` structs by value, and the test machine has no FFI::Platypus, so a call that passes a struct by value cannot be tested here. Use the C library for these functions.
