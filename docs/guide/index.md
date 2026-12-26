# Choose a psychrometric calculation

Find Rust functions for dew point, wet bulb, humidity, moist-air properties and atmospheric pressure in SI or IP units. Choose a task below, or use the question map to match a measurement or a common synonym to a guide. The task order follows [What you can compute in the README](../../README.md#what-you-can-compute).

## Compute humidity and moist-air properties

- [Compute dew point from relative humidity](dew-point-from-relative-humidity.md): Find dew-point temperature from dry bulb and relative humidity, with routes for humidity ratio and vapour pressure.
- [Compute wet bulb from relative humidity](wet-bulb-from-relative-humidity.md): Find wet-bulb temperature from dry bulb, humidity and total pressure.
- [Convert humidity and vapour pressure](humidity-and-vapour-pressure.md): Convert humidity ratio, specific humidity and water-vapour pressure, or compute saturation and vapour pressure deficit.
- [Compute moist-air enthalpy, density and volume](moist-air-enthalpy-density-volume.md): Calculate mass-based air properties or recover dry-bulb temperature from enthalpy or specific volume.
- [Compute a complete moist-air state](moist-air-state.md): Calculate the state from dry bulb, pressure and relative humidity, dew point or wet bulb.

## Calculate a whole column

- [Calculate a column of air states, with statistics](bulk-data.md): Use the bulk calls for one column, failed rows, chunks, threads and statistics.

## Compute atmospheric pressure

- [Compute standard-atmosphere and station pressure](standard-atmosphere-and-station-pressure.md): Calculate reference pressure and temperature at altitude, or convert between station and sea-level pressure.

## Convert temperature scales

- [Convert Celsius, kelvin, Fahrenheit and Rankine](temperature-conversions.md): Convert between Celsius and kelvin or between Fahrenheit and Rankine, including the inverse conversions.

## Which function do I need?

Function names below belong to `si` or `ip` unless the row names a module. Use `si` for degC and Pa, or `ip` for degF and psi. Relative humidity is a fraction. Each page gives its input units, domain, errors and measured numerical differences. The [README inventory](../../README.md#find-a-function-and-its-units) lists parameter order and module availability.

| Question or search term | Function to start with | Guide |
|---|---|---|
| What is the dew point / dew-point temperature from RH? | `t_dew_point_from_rel_hum` | [Dew point](dew-point-from-relative-humidity.md) |
| What is the dew point from water-vapour partial pressure or humidity ratio? | `t_dew_point_from_vap_pres`, `t_dew_point_from_hum_ratio` | [Dew point](dew-point-from-relative-humidity.md) |
| What is the wet bulb / wet-bulb temperature from RH? | `t_wet_bulb_from_rel_hum` | [Wet bulb](wet-bulb-from-relative-humidity.md) |
| What is the wet bulb from humidity ratio or dew point? | `t_wet_bulb_from_hum_ratio`, `t_wet_bulb_from_t_dew_point` | [Wet bulb](wet-bulb-from-relative-humidity.md) |
| How do I convert RH to mixing ratio / humidity ratio? | `hum_ratio_from_rel_hum` | [Humidity conversions](humidity-and-vapour-pressure.md) |
| How do I convert water mass per moist-air mass / specific humidity? | `specific_hum_from_hum_ratio`, `hum_ratio_from_specific_hum` | [Humidity conversions](humidity-and-vapour-pressure.md) |
| How do I find water vapor pressure / vapour pressure or recover RH? | `vap_pres_from_rel_hum`, `rel_hum_from_vap_pres` | [Humidity conversions](humidity-and-vapour-pressure.md) |
| What is saturation pressure, saturated humidity ratio or degree of saturation? | `sat_vap_pres`, `sat_hum_ratio`, `degree_of_saturation` | [Humidity conversions](humidity-and-vapour-pressure.md) |
| What is vapour pressure deficit / vapor pressure deficit / VPD? | `vapor_pressure_deficit` | [Humidity conversions](humidity-and-vapour-pressure.md) |
| What are moist-air enthalpy, air density and specific volume? | `moist_air_enthalpy`, `moist_air_density`, `moist_air_volume` | [Air properties](moist-air-enthalpy-density-volume.md) |
| How do I recover dry-bulb temperature from enthalpy or volume? | `t_dry_bulb_from_enthalpy_and_hum_ratio`, `t_dry_bulb_from_moist_air_volume_and_hum_ratio` | [Air properties](moist-air-enthalpy-density-volume.md) |
| How do I compute the whole psychrometric state from one humidity measurement? | `calc_from_rel_hum`, `calc_from_t_dew_point`, `calc_from_t_wet_bulb` | [Complete state](moist-air-state.md) |
| What are standard-atmosphere pressure and temperature at elevation / altitude? | `standard_atm_pressure`, `standard_atm_temperature` | [Atmospheric pressure](standard-atmosphere-and-station-pressure.md) |
| How do I reduce barometric / station pressure to sea level or reverse it? | `sea_level_pressure`, `station_pressure` | [Atmospheric pressure](standard-atmosphere-and-station-pressure.md) |
| How do I convert Celsius to kelvin / kelvin to Celsius? | `si::t_kelvin_from_t_celsius`, `si::t_celsius_from_t_kelvin` | [Temperature conversions](temperature-conversions.md) |
| How do I convert Fahrenheit to Rankine / Rankine to Fahrenheit? | `ip::t_rankine_from_t_fahrenheit`, `ip::t_fahrenheit_from_t_rankine` | [Temperature conversions](temperature-conversions.md) |

## Check methods and validation

The moist-air guides name the corresponding PsychroLib functions as public formula sources. Numerical agreement with a formula and model agreement with reference data are separate checks; see the [validation report](../../validation-report.json) and [measured accuracy](../accuracy-measured.md).

All task groups in the README have a page. No task pages remain to write.

## Include measurement uncertainty

- [Numbers with an uncertainty](numbers-with-an-uncertainty.md): Add standard deviations after you have a plain calculation.
