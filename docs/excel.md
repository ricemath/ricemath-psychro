# Excel functions for ricemath-psychro

**Languages:** [Rust](https://github.com/ricemath/ricemath-psychro/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-psychro/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-psychro/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-psychro/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-psychro/blob/main/docs/c-api.md) | [Ada](https://github.com/ricemath/ricemath-psychro/blob/main/docs/ada.md) | [R (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#r) | [Perl (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#perl) | [Java (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#java) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#matlab) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-psychro/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#vb)

## What this is

Air always holds some water. `ricemath-psychro` does the sums about air and the water in it. You give it a few facts, such as the air temperature and the relative humidity. It gives you other facts, such as the dew point (the temperature at which water starts to form drops).

This page is about the Excel add-in. It adds 144 worksheet functions to Excel. You type them in a cell like any Excel function. The names start with `PSYCHRO.`.

There are four sets of functions. Each set has its own name prefix.

| Prefix | Units | Number type |
|---|---|---|
| none, for example `PSYCHRO.SAT_VAP_PRES` | IP: degF, psi, lb, ft, Btu | 64-bit |
| `SI_` | SI: degC, Pa, kg, m, J | 64-bit |
| `IP32_` | IP | 32-bit |
| `SI32_` | SI | 32-bit |

## Install

**Two kinds of Excel add-in.** An Office.js add-in is a small web program that runs inside Excel. It works in Excel for Windows, Mac and the web. An XLL add-in is a file that runs only in Excel for Windows. This package is an Office.js add-in. It has no XLL file.

**Supported Excel.** Microsoft 365 Excel on Windows, Mac and the web, with support for Office.js custom functions.

**Where the code is.** The custom function code is in the `excel/` folder of the repository. It is TypeScript. It calls the WebAssembly (wasm) build of the library. It has no other dependency.

**Install steps.**

1. Get the repository: `git clone https://github.com/ricemath/ricemath-psychro`.
2. Build the add-in files with the add-in build tool in `excel/`, when the release notes say that the tool is there.
3. In Excel, upload the add-in manifest file: Insert, Add-ins, My Add-ins, Upload My Add-in.

**Use.** After the add-in loads, type `=PSYCHRO.` in a cell. Excel shows the list of functions. You need no import line.

## Quick start

Type these formulas in an empty worksheet. The results come from a real run of the library.

```
=PSYCHRO.SAT_VAP_PRES(77)
=PSYCHRO.CALC_FROM_REL_HUM(77, 0.5, 14.696)
=PSYCHRO.SI_SAT_VAP_PRES(25)
```

The first formula gives `0.4596557939864845` (psi).
The second formula fills one row of 8 cells: 0.009881004482571603 | 64.19605503134997 | 56.95515142347449 | 0.5 | 0.22982789699324227 | 29.30155753725863 | 13.744394680424332 | 0.4920563679404356.
The third formula gives `3169.2164701436163` (Pa).

**How to catch an error.** If an input is outside its limits, the cell shows an error code. Use `IFERROR` to show your own text:

```
=IFERROR(PSYCHRO.SI_SAT_VAP_PRES(500), "check the temperature")
```

The temperature 500 degC is outside the limits of the function. The function gives the error `#NUM!`. `IFERROR` then shows the text.

## Functions

| Function | What it does |
|---|---|
| [`CALC_FROM_REL_HUM`](#calc_from_rel_hum) | All IP moist-air properties from relative humidity. |
| [`CALC_FROM_T_DEW_POINT`](#calc_from_t_dew_point) | All IP moist-air properties from dew-point temperature. |
| [`CALC_FROM_T_WET_BULB`](#calc_from_t_wet_bulb) | All IP moist-air properties from wet-bulb temperature. |
| [`DEGREE_OF_SATURATION`](#degree_of_saturation) | IP humidity ratio divided by saturated humidity ratio. |
| [`DRY_AIR_DENSITY`](#dry_air_density) | Density of dry air from dry-bulb temperature and pressure. |
| [`DRY_AIR_ENTHALPY`](#dry_air_enthalpy) | Enthalpy of dry air from dry-bulb temperature. |
| [`DRY_AIR_VOLUME`](#dry_air_volume) | Specific volume of dry air from dry-bulb temperature and pressure. |
| [`HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB`](#hum_ratio_from_enthalpy_and_t_dry_bulb) | Humidity ratio from moist-air enthalpy and dry-bulb temperature. |
| [`HUM_RATIO_FROM_REL_HUM`](#hum_ratio_from_rel_hum) | Humidity ratio from dry-bulb temperature, relative humidity and pressure. |
| [`HUM_RATIO_FROM_SPECIFIC_HUM`](#hum_ratio_from_specific_hum) | Humidity ratio from specific humidity. |
| [`HUM_RATIO_FROM_T_DEW_POINT`](#hum_ratio_from_t_dew_point) | Humidity ratio from dew-point temperature and pressure. |
| [`HUM_RATIO_FROM_T_WET_BULB`](#hum_ratio_from_t_wet_bulb) | Humidity ratio from dry-bulb and wet-bulb temperatures and pressure. |
| [`HUM_RATIO_FROM_VAP_PRES`](#hum_ratio_from_vap_pres) | Humidity ratio from vapour pressure and total pressure. |
| [`MOIST_AIR_DENSITY`](#moist_air_density) | Density of moist air: mass of dry air plus water per volume. |
| [`MOIST_AIR_ENTHALPY`](#moist_air_enthalpy) | Enthalpy of moist air per mass of dry air. |
| [`MOIST_AIR_VOLUME`](#moist_air_volume) | Specific volume of moist air per mass of dry air. |
| [`REL_HUM_FROM_HUM_RATIO`](#rel_hum_from_hum_ratio) | Relative humidity from dry-bulb temperature, humidity ratio and pressure. |
| [`REL_HUM_FROM_T_DEW_POINT`](#rel_hum_from_t_dew_point) | Relative humidity from dry-bulb and dew-point temperatures. |
| [`REL_HUM_FROM_T_WET_BULB`](#rel_hum_from_t_wet_bulb) | Relative humidity from dry-bulb and wet-bulb temperatures and pressure. |
| [`REL_HUM_FROM_VAP_PRES`](#rel_hum_from_vap_pres) | Relative humidity from dry-bulb temperature and vapour pressure. |
| [`SAT_AIR_ENTHALPY`](#sat_air_enthalpy) | Enthalpy of saturated air from dry-bulb temperature and pressure. |
| [`SAT_HUM_RATIO`](#sat_hum_ratio) | Humidity ratio of saturated air from dry-bulb temperature and pressure. |
| [`SAT_VAP_PRES`](#sat_vap_pres) | Saturation vapour pressure of water over ice or liquid water, from dry-bulb temperature. |
| [`SEA_LEVEL_PRESSURE`](#sea_level_pressure) | Sea-level pressure from station pressure, altitude and dry-bulb temperature. |
| [`SPECIFIC_HUM_FROM_HUM_RATIO`](#specific_hum_from_hum_ratio) | Specific humidity (water per mass of moist air) from humidity ratio. |
| [`STANDARD_ATM_PRESSURE`](#standard_atm_pressure) | Pressure of the standard atmosphere at an altitude. |
| [`STANDARD_ATM_TEMPERATURE`](#standard_atm_temperature) | Temperature of the standard atmosphere at an altitude. |
| [`STATION_PRESSURE`](#station_pressure) | Station pressure from sea-level pressure, altitude and dry-bulb temperature (inverse of `sea_level_pressure`). |
| [`T_DEW_POINT_FROM_HUM_RATIO`](#t_dew_point_from_hum_ratio) | Dew-point temperature from dry-bulb temperature, humidity ratio and pressure. |
| [`T_DEW_POINT_FROM_REL_HUM`](#t_dew_point_from_rel_hum) | Dew-point temperature from dry-bulb temperature and relative humidity. |
| [`T_DEW_POINT_FROM_T_WET_BULB`](#t_dew_point_from_t_wet_bulb) | Dew-point temperature from dry-bulb and wet-bulb temperatures and pressure. |
| [`T_DEW_POINT_FROM_VAP_PRES`](#t_dew_point_from_vap_pres) | Dew-point temperature from vapour pressure, by inverting `PsychroLib` `GetSatVapPres`. |
| [`T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO`](#t_dry_bulb_from_enthalpy_and_hum_ratio) | Dry-bulb temperature from moist-air enthalpy and humidity ratio. |
| [`T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO`](#t_dry_bulb_from_moist_air_volume_and_hum_ratio) | Dry-bulb temperature from moist-air specific volume, humidity ratio and pressure. |
| [`T_FAHRENHEIT_FROM_T_RANKINE`](#t_fahrenheit_from_t_rankine) | Convert a temperature from degrees Rankine to degrees Fahrenheit. |
| [`T_RANKINE_FROM_T_FAHRENHEIT`](#t_rankine_from_t_fahrenheit) | Convert a temperature from degrees Fahrenheit to degrees Rankine. |
| [`T_WET_BULB_FROM_HUM_RATIO`](#t_wet_bulb_from_hum_ratio) | Wet-bulb temperature from dry-bulb temperature, humidity ratio and pressure. |
| [`T_WET_BULB_FROM_REL_HUM`](#t_wet_bulb_from_rel_hum) | Wet-bulb temperature from dry-bulb temperature, relative humidity and pressure. |
| [`T_WET_BULB_FROM_T_DEW_POINT`](#t_wet_bulb_from_t_dew_point) | Wet-bulb temperature from dry-bulb and dew-point temperatures and pressure. |
| [`VAP_PRES_FROM_HUM_RATIO`](#vap_pres_from_hum_ratio) | Vapour pressure from humidity ratio and total pressure. |
| [`VAP_PRES_FROM_REL_HUM`](#vap_pres_from_rel_hum) | Partial pressure of water vapour from dry-bulb temperature and relative humidity. |
| [`VAP_PRES_FROM_T_DEW_POINT`](#vap_pres_from_t_dew_point) | Vapour pressure from dew-point temperature (the saturation pressure at the dew point). |
| [`VAPOR_PRESSURE_DEFICIT`](#vapor_pressure_deficit) | Vapour pressure deficit: saturation pressure minus actual vapour pressure. |
| [`SI_CALC_FROM_REL_HUM`](#si_calc_from_rel_hum) | All main properties from dry-bulb temperature, relative humidity and pressure. |
| [`SI_CALC_FROM_T_DEW_POINT`](#si_calc_from_t_dew_point) | All main properties from dry-bulb temperature, dew-point temperature and pressure. |
| [`SI_CALC_FROM_T_WET_BULB`](#si_calc_from_t_wet_bulb) | All main properties from dry-bulb temperature, wet-bulb temperature and pressure. |
| [`SI_DEGREE_OF_SATURATION`](#si_degree_of_saturation) | Humidity ratio divided by saturated humidity ratio. |
| [`SI_DRY_AIR_DENSITY`](#si_dry_air_density) | Density of dry air from dry-bulb temperature and pressure. |
| [`SI_DRY_AIR_ENTHALPY`](#si_dry_air_enthalpy) | Enthalpy of dry air from dry-bulb temperature. |
| [`SI_DRY_AIR_VOLUME`](#si_dry_air_volume) | Specific volume of dry air from dry-bulb temperature and pressure. |
| [`SI_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB`](#si_hum_ratio_from_enthalpy_and_t_dry_bulb) | Humidity ratio from moist-air enthalpy and dry-bulb temperature. |
| [`SI_HUM_RATIO_FROM_REL_HUM`](#si_hum_ratio_from_rel_hum) | Humidity ratio from dry-bulb temperature, relative humidity and pressure. |
| [`SI_HUM_RATIO_FROM_SPECIFIC_HUM`](#si_hum_ratio_from_specific_hum) | Humidity ratio from specific humidity. |
| [`SI_HUM_RATIO_FROM_T_DEW_POINT`](#si_hum_ratio_from_t_dew_point) | Humidity ratio from dew-point temperature and pressure. |
| [`SI_HUM_RATIO_FROM_T_WET_BULB`](#si_hum_ratio_from_t_wet_bulb) | Humidity ratio from dry-bulb and wet-bulb temperatures and pressure. |
| [`SI_HUM_RATIO_FROM_VAP_PRES`](#si_hum_ratio_from_vap_pres) | Humidity ratio from vapour pressure and total pressure. |
| [`SI_MOIST_AIR_DENSITY`](#si_moist_air_density) | Density of moist air: mass of dry air plus water per volume. |
| [`SI_MOIST_AIR_ENTHALPY`](#si_moist_air_enthalpy) | Enthalpy of moist air per mass of dry air. |
| [`SI_MOIST_AIR_VOLUME`](#si_moist_air_volume) | Specific volume of moist air per mass of dry air. |
| [`SI_REL_HUM_FROM_HUM_RATIO`](#si_rel_hum_from_hum_ratio) | Relative humidity from dry-bulb temperature, humidity ratio and pressure. |
| [`SI_REL_HUM_FROM_T_DEW_POINT`](#si_rel_hum_from_t_dew_point) | Relative humidity from dry-bulb and dew-point temperatures. |
| [`SI_REL_HUM_FROM_T_WET_BULB`](#si_rel_hum_from_t_wet_bulb) | Relative humidity from dry-bulb and wet-bulb temperatures and pressure. |
| [`SI_REL_HUM_FROM_VAP_PRES`](#si_rel_hum_from_vap_pres) | Relative humidity from dry-bulb temperature and vapour pressure. |
| [`SI_SAT_AIR_ENTHALPY`](#si_sat_air_enthalpy) | Enthalpy of saturated air from dry-bulb temperature and pressure. |
| [`SI_SAT_HUM_RATIO`](#si_sat_hum_ratio) | Humidity ratio of saturated air from dry-bulb temperature and pressure. |
| [`SI_SAT_VAP_PRES`](#si_sat_vap_pres) | Saturation vapour pressure from dry-bulb temperature. |
| [`SI_SEA_LEVEL_PRESSURE`](#si_sea_level_pressure) | Sea-level pressure from station pressure, altitude and dry-bulb temperature. |
| [`SI_SPECIFIC_HUM_FROM_HUM_RATIO`](#si_specific_hum_from_hum_ratio) | Specific humidity (water per mass of moist air) from humidity ratio. |
| [`SI_STANDARD_ATM_PRESSURE`](#si_standard_atm_pressure) | Pressure of the standard atmosphere at an altitude. |
| [`SI_STANDARD_ATM_TEMPERATURE`](#si_standard_atm_temperature) | Temperature of the standard atmosphere at an altitude. |
| [`SI_STATION_PRESSURE`](#si_station_pressure) | Station pressure from sea-level pressure, altitude and dry-bulb temperature. |
| [`SI_T_CELSIUS_FROM_T_KELVIN`](#si_t_celsius_from_t_kelvin) | Temperature in degC from temperature in K. |
| [`SI_T_DEW_POINT_FROM_HUM_RATIO`](#si_t_dew_point_from_hum_ratio) | Dew-point temperature from dry-bulb temperature, humidity ratio and pressure. |
| [`SI_T_DEW_POINT_FROM_REL_HUM`](#si_t_dew_point_from_rel_hum) | Dew-point temperature from dry-bulb temperature and relative humidity. |
| [`SI_T_DEW_POINT_FROM_T_WET_BULB`](#si_t_dew_point_from_t_wet_bulb) | Dew-point temperature from dry-bulb and wet-bulb temperatures and pressure. |
| [`SI_T_DEW_POINT_FROM_VAP_PRES`](#si_t_dew_point_from_vap_pres) | Dew-point temperature from dry-bulb temperature and vapour pressure. |
| [`SI_T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO`](#si_t_dry_bulb_from_enthalpy_and_hum_ratio) | Dry-bulb temperature from moist-air enthalpy and humidity ratio. |
| [`SI_T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO`](#si_t_dry_bulb_from_moist_air_volume_and_hum_ratio) | Dry-bulb temperature from moist-air volume, humidity ratio and pressure. |
| [`SI_T_KELVIN_FROM_T_CELSIUS`](#si_t_kelvin_from_t_celsius) | Temperature in K from temperature in degC. |
| [`SI_T_WET_BULB_FROM_HUM_RATIO`](#si_t_wet_bulb_from_hum_ratio) | Wet-bulb temperature from dry-bulb temperature, humidity ratio and pressure. |
| [`SI_T_WET_BULB_FROM_REL_HUM`](#si_t_wet_bulb_from_rel_hum) | Wet-bulb temperature from dry-bulb temperature, relative humidity and pressure. |
| [`SI_T_WET_BULB_FROM_T_DEW_POINT`](#si_t_wet_bulb_from_t_dew_point) | Wet-bulb temperature from dry-bulb and dew-point temperatures and pressure. |
| [`SI_VAP_PRES_FROM_HUM_RATIO`](#si_vap_pres_from_hum_ratio) | Vapour pressure from humidity ratio and total pressure. |
| [`SI_VAP_PRES_FROM_REL_HUM`](#si_vap_pres_from_rel_hum) | Vapour pressure from dry-bulb temperature and relative humidity. |
| [`SI_VAP_PRES_FROM_T_DEW_POINT`](#si_vap_pres_from_t_dew_point) | Vapour pressure from dew-point temperature. |
| [`SI_VAPOR_PRESSURE_DEFICIT`](#si_vapor_pressure_deficit) | Vapour pressure deficit from dry-bulb temperature, humidity ratio and pressure. |
| [`IP32_CALC_FROM_REL_HUM`](#ip32_calc_from_rel_hum) | All IP moist-air properties from relative humidity, with f32 inputs and results. |
| [`IP32_CALC_FROM_T_DEW_POINT`](#ip32_calc_from_t_dew_point) | All IP moist-air properties from dew-point temperature, with f32 inputs and results. |
| [`IP32_CALC_FROM_T_WET_BULB`](#ip32_calc_from_t_wet_bulb) | All IP moist-air properties from wet-bulb temperature, with f32 inputs and results. |
| [`IP32_DEGREE_OF_SATURATION`](#ip32_degree_of_saturation) | IP degree of saturation, with f32 inputs and result. |
| [`IP32_DRY_AIR_DENSITY`](#ip32_dry_air_density) | Density of dry air, with f32 inputs and result. |
| [`IP32_DRY_AIR_ENTHALPY`](#ip32_dry_air_enthalpy) | Enthalpy of dry air, with f32 input and result. |
| [`IP32_DRY_AIR_VOLUME`](#ip32_dry_air_volume) | Specific volume of dry air, with f32 inputs and result. |
| [`IP32_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB`](#ip32_hum_ratio_from_enthalpy_and_t_dry_bulb) | Humidity ratio from moist-air enthalpy and dry-bulb temperature, with f32 values. |
| [`IP32_HUM_RATIO_FROM_REL_HUM`](#ip32_hum_ratio_from_rel_hum) | Humidity ratio from dry-bulb temperature, relative humidity and pressure, with f32 values. |
| [`IP32_HUM_RATIO_FROM_SPECIFIC_HUM`](#ip32_hum_ratio_from_specific_hum) | Humidity ratio from specific humidity, with f32 input and result. |
| [`IP32_HUM_RATIO_FROM_T_DEW_POINT`](#ip32_hum_ratio_from_t_dew_point) | Humidity ratio from dew-point temperature and pressure, with f32 values. |
| [`IP32_HUM_RATIO_FROM_T_WET_BULB`](#ip32_hum_ratio_from_t_wet_bulb) | Humidity ratio from dry-bulb and wet-bulb temperatures and pressure, with f32 values. |
| [`IP32_HUM_RATIO_FROM_VAP_PRES`](#ip32_hum_ratio_from_vap_pres) | Humidity ratio from vapour pressure and total pressure, with f32 values. |
| [`IP32_MOIST_AIR_DENSITY`](#ip32_moist_air_density) | Density of moist air, with f32 inputs and result. |
| [`IP32_MOIST_AIR_ENTHALPY`](#ip32_moist_air_enthalpy) | Enthalpy of moist air per mass of dry air, with f32 inputs and result. |
| [`IP32_MOIST_AIR_VOLUME`](#ip32_moist_air_volume) | Specific volume of moist air per mass of dry air, with f32 inputs and result. |
| [`IP32_REL_HUM_FROM_HUM_RATIO`](#ip32_rel_hum_from_hum_ratio) | Relative humidity from dry-bulb temperature, humidity ratio and pressure, with f32 values. |
| [`IP32_REL_HUM_FROM_T_DEW_POINT`](#ip32_rel_hum_from_t_dew_point) | Relative humidity from dry-bulb and dew-point temperatures, with f32 values. |
| [`IP32_REL_HUM_FROM_T_WET_BULB`](#ip32_rel_hum_from_t_wet_bulb) | Relative humidity from dry-bulb and wet-bulb temperatures and pressure, with f32 values. |
| [`IP32_REL_HUM_FROM_VAP_PRES`](#ip32_rel_hum_from_vap_pres) | Relative humidity from dry-bulb temperature and vapour pressure, with f32 values. |
| [`IP32_SAT_AIR_ENTHALPY`](#ip32_sat_air_enthalpy) | Enthalpy of saturated air, with f32 inputs and result. |
| [`IP32_SAT_HUM_RATIO`](#ip32_sat_hum_ratio) | Humidity ratio of saturated air, with f32 inputs and result. |
| [`IP32_SAT_VAP_PRES`](#ip32_sat_vap_pres) | Saturation vapour pressure of water, with f32 input and result. |
| [`IP32_SEA_LEVEL_PRESSURE`](#ip32_sea_level_pressure) | Sea-level pressure from station pressure, altitude and temperature, with f32 values. |
| [`IP32_SPECIFIC_HUM_FROM_HUM_RATIO`](#ip32_specific_hum_from_hum_ratio) | Specific humidity from humidity ratio, with f32 input and result. |
| [`IP32_STANDARD_ATM_PRESSURE`](#ip32_standard_atm_pressure) | Pressure of the standard atmosphere at an altitude, with f32 input and result. |
| [`IP32_STANDARD_ATM_TEMPERATURE`](#ip32_standard_atm_temperature) | Temperature of the standard atmosphere at an altitude, with f32 input and result. |
| [`IP32_STATION_PRESSURE`](#ip32_station_pressure) | Station pressure from sea-level pressure, altitude and temperature, with f32 values. |
| [`IP32_T_DEW_POINT_FROM_HUM_RATIO`](#ip32_t_dew_point_from_hum_ratio) | Dew-point temperature from dry-bulb temperature, humidity ratio and pressure, with f32 values. |
| [`IP32_T_DEW_POINT_FROM_REL_HUM`](#ip32_t_dew_point_from_rel_hum) | Dew-point temperature from dry-bulb temperature and relative humidity, with f32 values. |
| [`IP32_T_DEW_POINT_FROM_T_WET_BULB`](#ip32_t_dew_point_from_t_wet_bulb) | Dew-point temperature from dry-bulb and wet-bulb temperatures and pressure, with f32 inputs and result. |
| [`IP32_T_DEW_POINT_FROM_VAP_PRES`](#ip32_t_dew_point_from_vap_pres) | Dew-point temperature from vapour pressure, by inverting `PsychroLib` `GetSatVapPres`, with f32 inputs and result. |
| [`IP32_T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO`](#ip32_t_dry_bulb_from_enthalpy_and_hum_ratio) | Dry-bulb temperature from moist-air enthalpy and humidity ratio, with f32 inputs and result. |
| [`IP32_T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO`](#ip32_t_dry_bulb_from_moist_air_volume_and_hum_ratio) | Dry-bulb temperature from moist-air specific volume, humidity ratio and pressure, with f32 inputs and result. |
| [`IP32_T_FAHRENHEIT_FROM_T_RANKINE`](#ip32_t_fahrenheit_from_t_rankine) | Convert a temperature from degrees Rankine to degrees Fahrenheit, with f32 inputs and result. |
| [`IP32_T_RANKINE_FROM_T_FAHRENHEIT`](#ip32_t_rankine_from_t_fahrenheit) | Convert a temperature from degrees Fahrenheit to degrees Rankine, with f32 inputs and result. |
| [`IP32_T_WET_BULB_FROM_HUM_RATIO`](#ip32_t_wet_bulb_from_hum_ratio) | Wet-bulb temperature from dry-bulb temperature, humidity ratio and pressure, with f32 inputs and result. |
| [`IP32_T_WET_BULB_FROM_REL_HUM`](#ip32_t_wet_bulb_from_rel_hum) | Wet-bulb temperature from dry-bulb temperature, relative humidity and pressure, with f32 inputs and result. |
| [`IP32_T_WET_BULB_FROM_T_DEW_POINT`](#ip32_t_wet_bulb_from_t_dew_point) | Wet-bulb temperature from dry-bulb and dew-point temperatures and pressure, with f32 inputs and result. |
| [`IP32_VAP_PRES_FROM_HUM_RATIO`](#ip32_vap_pres_from_hum_ratio) | Vapour pressure from humidity ratio and total pressure, with f32 inputs and result. |
| [`IP32_VAP_PRES_FROM_REL_HUM`](#ip32_vap_pres_from_rel_hum) | Partial pressure of water vapour from dry-bulb temperature and relative humidity, with f32 inputs and result. |
| [`IP32_VAP_PRES_FROM_T_DEW_POINT`](#ip32_vap_pres_from_t_dew_point) | Vapour pressure from dew-point temperature (the saturation pressure at the dew point), with f32 inputs and result. |
| [`IP32_VAPOR_PRESSURE_DEFICIT`](#ip32_vapor_pressure_deficit) | Vapour pressure deficit: saturation pressure minus actual vapour pressure, with f32 inputs and result. |
| [`SI32_CALC_FROM_REL_HUM`](#si32_calc_from_rel_hum) | All main properties from dry-bulb temperature, relative humidity and pressure, with f32 inputs and result. |
| [`SI32_CALC_FROM_T_DEW_POINT`](#si32_calc_from_t_dew_point) | All main properties from dry-bulb temperature, dew-point temperature and pressure, with f32 inputs and result. |
| [`SI32_CALC_FROM_T_WET_BULB`](#si32_calc_from_t_wet_bulb) | All main properties from dry-bulb temperature, wet-bulb temperature and pressure, with f32 inputs and result. |
| [`SI32_DEGREE_OF_SATURATION`](#si32_degree_of_saturation) | Humidity ratio divided by saturated humidity ratio, with f32 inputs and result. |
| [`SI32_DRY_AIR_DENSITY`](#si32_dry_air_density) | Density of dry air from dry-bulb temperature and pressure, with f32 inputs and result. |
| [`SI32_DRY_AIR_ENTHALPY`](#si32_dry_air_enthalpy) | Enthalpy of dry air from dry-bulb temperature, with f32 inputs and result. |
| [`SI32_DRY_AIR_VOLUME`](#si32_dry_air_volume) | Specific volume of dry air from dry-bulb temperature and pressure, with f32 inputs and result. |
| [`SI32_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB`](#si32_hum_ratio_from_enthalpy_and_t_dry_bulb) | Humidity ratio from moist-air enthalpy and dry-bulb temperature, with f32 inputs and result. |
| [`SI32_HUM_RATIO_FROM_REL_HUM`](#si32_hum_ratio_from_rel_hum) | Humidity ratio from dry-bulb temperature, relative humidity and pressure, with f32 inputs and result. |
| [`SI32_HUM_RATIO_FROM_SPECIFIC_HUM`](#si32_hum_ratio_from_specific_hum) | Humidity ratio from specific humidity, with f32 inputs and result. |
| [`SI32_HUM_RATIO_FROM_T_DEW_POINT`](#si32_hum_ratio_from_t_dew_point) | Humidity ratio from dew-point temperature and pressure, with f32 inputs and result. |
| [`SI32_HUM_RATIO_FROM_T_WET_BULB`](#si32_hum_ratio_from_t_wet_bulb) | Humidity ratio from dry-bulb and wet-bulb temperatures and pressure, with f32 inputs and result. |
| [`SI32_HUM_RATIO_FROM_VAP_PRES`](#si32_hum_ratio_from_vap_pres) | Humidity ratio from vapour pressure and total pressure, with f32 inputs and result. |
| [`SI32_MOIST_AIR_DENSITY`](#si32_moist_air_density) | Density of moist air: mass of dry air plus water per volume, with f32 inputs and result. |
| [`SI32_MOIST_AIR_ENTHALPY`](#si32_moist_air_enthalpy) | Enthalpy of moist air per mass of dry air, with f32 inputs and result. |

Not in this language: t_celsius_from_t_kelvin, t_kelvin_from_t_celsius.

### `CALC_FROM_REL_HUM`

**In plain words:** Gives you the whole moist-air state in one call, when you know the temperature, the relative humidity and the pressure. Use it when you need many properties at once.

**Call:** `=PSYCHRO.CALC_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`. Unit system: IP (degF, psi, lb, ft, Btu). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry-bulb temperature in degF | -148 to 392. |
| `rel_hum` | number (one cell) | see meaning | Relative humidity fraction | 0 to 1. |
| `pressure` | number (one cell) | psi | Total pressure in psi | above 0. |

**Result:** A row of numbers. The result spills into the cells to the right. Row: hum_ratio (lb/lb), t_wet_bulb (degF), t_dew_point (degF), rel_hum (1), vap_pres (psi), moist_air_enthalpy (Btu/lb), moist_air_volume (ft3/lb), degree_of_saturation (1).

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.CALC_FROM_REL_HUM(77, 0.5, 14.696)
```

Printed result: `a row of cells: 0.009881004482571603 | 64.19605503134997 | 56.95515142347449 | 0.5 | 0.22982789699324227 | 29.30155753725863 | 13.744394680424332 | 0.4920563679404356`

**Method:** It calls the single functions in order and collects the results in one state.

### `CALC_FROM_T_DEW_POINT`

**In plain words:** Gives you the whole moist-air state in one call, when you know the temperature, the dew point and the pressure. Use it when you need many properties at once.

**Call:** `=PSYCHRO.CALC_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)`. Unit system: IP (degF, psi, lb, ft, Btu). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry-bulb temperature in degF | -148 to 392. |
| `t_dew_point` | number (one cell) | degF | Dew-point temperature in degF | -148 to 392, at most the dry bulb. |
| `pressure` | number (one cell) | psi | Total pressure in psi | above 0. |

**Result:** A row of numbers. The result spills into the cells to the right. Row: hum_ratio (lb/lb), t_wet_bulb (degF), t_dew_point (degF), rel_hum (1), vap_pres (psi), moist_air_enthalpy (Btu/lb), moist_air_volume (ft3/lb), degree_of_saturation (1).

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.CALC_FROM_T_DEW_POINT(77, 55, 14.696)
```

Printed result: `a row of cells: 0.009194850134101007 | 63.181941385103755 | 55 | 0.46578495571819495 | 0.21410075364760642 | 28.550089528665815 | 13.729468468001562 | 0.4578871074011359`

**Method:** It calls the single functions in order and collects the results in one state.

### `CALC_FROM_T_WET_BULB`

**In plain words:** Gives you the whole moist-air state in one call, when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you need many properties at once.

**Call:** `=PSYCHRO.CALC_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`. Unit system: IP (degF, psi, lb, ft, Btu). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry-bulb temperature in degF | -148 to 392. |
| `t_wet_bulb` | number (one cell) | degF | Wet-bulb temperature in degF | -148 to 392, at most the dry bulb. |
| `pressure` | number (one cell) | psi | Total pressure in psi | above 0. |

**Result:** A row of numbers. The result spills into the cells to the right. Row: hum_ratio (lb/lb), t_wet_bulb (degF), t_dew_point (degF), rel_hum (1), vap_pres (psi), moist_air_enthalpy (Btu/lb), moist_air_volume (ft3/lb), degree_of_saturation (1).

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.CALC_FROM_T_WET_BULB(77, 65, 14.696)
```

Printed result: `a row of cells: 0.01043622568274221 | 65 | 58.450059561442345 | 0.5276317226668144 | 0.24252897841487112 | 29.909629133031075 | 13.75647264742089 | 0.5197053916445901`

**Method:** It calls the single functions in order and collects the results in one state.

### `DEGREE_OF_SATURATION`

**In plain words:** Tells you how full of water the air is, compared with full air at the same temperature and pressure. The answer is 0 for dry air and 1 for full air.

**Call:** `=PSYCHRO.DEGREE_OF_SATURATION(t_dry_bulb, hum_ratio, pressure)`. Unit system: IP (degF, psi, lb, ft, Btu). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry-bulb temperature in degF | -148 to 392. |
| `hum_ratio` | number (one cell) | lb/lb | Humidity ratio in lb/lb | 0 or more; floored at 1e-7. |
| `pressure` | number (one cell) | psi | Total pressure in psi | above 0. |

**Result:** One number. Degree of saturation, dimensionless (1).

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.DEGREE_OF_SATURATION(77, 0.01, 14.696)
```

Printed result: `0.4979821320882291`

**Method:** It divides the humidity ratio by the saturated humidity ratio.

### `DRY_AIR_DENSITY`

**In plain words:** Tells you the mass of 1 m3 of dry air, at a temperature and a pressure. Use it to turn an air flow in volume into a flow in mass.

**Call:** `=PSYCHRO.DRY_AIR_DENSITY(t_dry_bulb, pressure)`. Unit system: IP (degF, psi, lb, ft, Btu). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry-bulb temperature, in degF | The source states no range. Tested from -148 to 392. |
| `pressure` | number (one cell) | psi | Total pressure in psi | above 0. |

**Result:** One number. Density of dry air, in lb/ft3.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.DRY_AIR_DENSITY(77, 14.696)
```

Printed result: `0.07391284052343403`

**Method:** It applies the ideal gas law to dry air.

### `DRY_AIR_ENTHALPY`

**In plain words:** Tells you the heat content of 1 kg of dry air at a temperature. Use it to size heating or cooling.

**Call:** `=PSYCHRO.DRY_AIR_ENTHALPY(t_dry_bulb)`. Unit system: IP (degF, psi, lb, ft, Btu). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry-bulb temperature, in degF | The source states no range. Tested from -148 to 392. |

**Result:** One number. Enthalpy of dry air, in Btu/lb.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.DRY_AIR_ENTHALPY(77)
```

Printed result: `18.48`

**Method:** It multiplies the specific heat of dry air by the temperature.

### `DRY_AIR_VOLUME`

**In plain words:** Tells you how much space 1 kg of dry air takes, at a temperature and a pressure. Use it to size fans and ducts.

**Call:** `=PSYCHRO.DRY_AIR_VOLUME(t_dry_bulb, pressure)`. Unit system: IP (degF, psi, lb, ft, Btu). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry-bulb temperature, in degF | The source states no range. Tested from -148 to 392. |
| `pressure` | number (one cell) | psi | Total pressure in psi | above 0. |

**Result:** One number. Specific volume of dry air, in ft3/lb.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.DRY_AIR_VOLUME(77, 14.696)
```

Printed result: `13.52944891467066`

**Method:** It applies the ideal gas law to dry air.

### `HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB`

**In plain words:** Tells you the humidity ratio when you know the heat content and the air temperature. Use it to undo a moist-air enthalpy calculation.

**Call:** `=PSYCHRO.HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB(enthalpy, t_dry_bulb)`. Unit system: IP (degF, psi, lb, ft, Btu). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `enthalpy` | number (one cell) | Btu/lb | Enthalpy of moist air per mass of dry air, in Btu/lb | The source states no range. Tested from -15 to 1010. |
| `t_dry_bulb` | number (one cell) | degF | Dry-bulb temperature, in degF | The source states no range. Tested from -148 to 392. |

**Result:** One number. Humidity ratio, mass of water per mass of dry air, in lb/lb.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB(30, 77)
```

Printed result: `0.010518741987677`

**Method:** It solves the enthalpy equation for the humidity ratio.

### `HUM_RATIO_FROM_REL_HUM`

**In plain words:** Tells you how many kg of water the air holds for each kg of dry air, when you know the temperature, the relative humidity and the pressure. Use it when a sensor gives relative humidity.

**Call:** `=PSYCHRO.HUM_RATIO_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`. Unit system: IP (degF, psi, lb, ft, Btu). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry-bulb temperature, in degF | Valid from -148 to 392. |
| `rel_hum` | number (one cell) | 1 | Relative humidity, fraction, in 1 | Valid from 0 to 1. |
| `pressure` | number (one cell) | psi | Total pressure in psi | above 0. |

**Result:** One number. Humidity ratio, mass of water per mass of dry air, in lb/lb.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.HUM_RATIO_FROM_REL_HUM(77, 0.5, 14.696)
```

Printed result: `0.009881004482571603`

**Method:** It finds the vapour pressure from the relative humidity, then converts it to a humidity ratio.

### `HUM_RATIO_FROM_SPECIFIC_HUM`

**In plain words:** Changes a specific humidity into a humidity ratio. Use it when your data counts water per kg of moist air.

**Call:** `=PSYCHRO.HUM_RATIO_FROM_SPECIFIC_HUM(specific_hum)`. Unit system: IP (degF, psi, lb, ft, Btu). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `specific_hum` | number (one cell) | lb/lb | Specific humidity, mass of water per mass of moist air, in lb/lb | Valid from 0 to 1 (the upper limit is excluded). |

**Result:** One number. Humidity ratio, mass of water per mass of dry air, in lb/lb.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.HUM_RATIO_FROM_SPECIFIC_HUM(0.01)
```

Printed result: `0.010101010101010102`

**Method:** It divides the specific humidity by one minus the specific humidity.

### `HUM_RATIO_FROM_T_DEW_POINT`

**In plain words:** Tells you the humidity ratio of the air when you know its dew point and the pressure. Use it when a dew-point sensor is your source.

**Call:** `=PSYCHRO.HUM_RATIO_FROM_T_DEW_POINT(t_dew_point, pressure)`. Unit system: IP (degF, psi, lb, ft, Btu). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dew_point` | number (one cell) | degF | Dew-point temperature, in degF | Valid from -148 to 392. |
| `pressure` | number (one cell) | psi | Total pressure in psi | above 0. |

**Result:** One number. Humidity ratio, mass of water per mass of dry air, in lb/lb.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.HUM_RATIO_FROM_T_DEW_POINT(55, 14.696)
```

Printed result: `0.009194850134101007`

**Method:** It takes the saturation pressure at the dew point, then converts it to a humidity ratio.

### `HUM_RATIO_FROM_T_WET_BULB`

**In plain words:** Tells you the humidity ratio when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

**Call:** `=PSYCHRO.HUM_RATIO_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`. Unit system: IP (degF, psi, lb, ft, Btu). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry-bulb temperature, in degF | The source states no range. Tested from -148 to 392. |
| `t_wet_bulb` | number (one cell) | degF | Wet-bulb temperature, in degF | Valid from -148 to 392. |
| `pressure` | number (one cell) | psi | Total pressure in psi | above 0. |

**Result:** One number. Humidity ratio, mass of water per mass of dry air, in lb/lb.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.HUM_RATIO_FROM_T_WET_BULB(77, 65, 14.696)
```

Printed result: `0.01043622568274221`

**Method:** It applies the published wet-bulb equation to the saturated humidity ratio at the wet bulb.

### `HUM_RATIO_FROM_VAP_PRES`

**In plain words:** Tells you how many kg of water the air holds for each kg of dry air, when you know the vapour pressure. Use it to move from a pressure view to a mass view.

**Call:** `=PSYCHRO.HUM_RATIO_FROM_VAP_PRES(vap_pres, pressure)`. Unit system: IP (degF, psi, lb, ft, Btu). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vap_pres` | number (one cell) | psi | Partial pressure of water vapour in moist air, in psi | Valid from 0 upward. |
| `pressure` | number (one cell) | psi | Total pressure in psi | above 0. |

**Result:** One number. Humidity ratio, mass of water per mass of dry air, in lb/lb.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.HUM_RATIO_FROM_VAP_PRES(0.2, 14.696)
```

Printed result: `0.008580918874172186`

**Method:** It uses the ratio of the molar masses of water and dry air.

### `MOIST_AIR_DENSITY`

**In plain words:** Tells you the mass of 1 m3 of moist air, water included. Use it to turn an air flow in volume into a flow in mass.

**Call:** `=PSYCHRO.MOIST_AIR_DENSITY(t_dry_bulb, hum_ratio, pressure)`. Unit system: IP (degF, psi, lb, ft, Btu). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry-bulb temperature, in degF | The source states no range. Tested from -148 to 392. |
| `hum_ratio` | number (one cell) | lb/lb | Humidity ratio, mass of water per mass of dry air, in lb/lb | Valid from 0 upward. |
| `pressure` | number (one cell) | psi | Total pressure in psi | above 0. |

**Result:** One number. Density of moist air (mass of dry air plus water per volume), in lb/ft3.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.MOIST_AIR_DENSITY(77, 0.01, 14.696)
```

Printed result: `0.0734706649643853`

**Method:** It divides the mass of dry air plus water by the volume of the moist air.

### `MOIST_AIR_ENTHALPY`

**In plain words:** Tells you the heat content of moist air, for each kg of dry air in it. Use it to size heating, cooling and drying.

**Call:** `=PSYCHRO.MOIST_AIR_ENTHALPY(t_dry_bulb, hum_ratio)`. Unit system: IP (degF, psi, lb, ft, Btu). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry-bulb temperature, in degF | The source states no range. Tested from -148 to 392. |
| `hum_ratio` | number (one cell) | lb/lb | Humidity ratio, mass of water per mass of dry air, in lb/lb | Valid from 0 upward. |

**Result:** One number. Enthalpy of moist air per mass of dry air, in Btu/lb.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.MOIST_AIR_ENTHALPY(77, 0.01)
```

Printed result: `29.43188`

**Method:** It adds the heat of the dry air and the heat of the water vapour.

### `MOIST_AIR_VOLUME`

**In plain words:** Tells you how much space moist air takes, for each kg of dry air in it. Use it to size fans and ducts.

**Call:** `=PSYCHRO.MOIST_AIR_VOLUME(t_dry_bulb, hum_ratio, pressure)`. Unit system: IP (degF, psi, lb, ft, Btu). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry-bulb temperature, in degF | The source states no range. Tested from -148 to 392. |
| `hum_ratio` | number (one cell) | lb/lb | Humidity ratio, mass of water per mass of dry air, in lb/lb | Valid from 0 upward. |
| `pressure` | number (one cell) | psi | Total pressure in psi | above 0. |

**Result:** One number. Specific volume of moist air per mass of dry air, in ft3/lb.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.MOIST_AIR_VOLUME(77, 0.01, 14.696)
```

Printed result: `13.746983241401106`

**Method:** It applies the ideal gas law to the mix of dry air and water vapour.

### `REL_HUM_FROM_HUM_RATIO`

**In plain words:** Tells you the relative humidity when you know how much water the air holds by mass. Use it to show a humidity that people know.

**Call:** `=PSYCHRO.REL_HUM_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`. Unit system: IP (degF, psi, lb, ft, Btu). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry-bulb temperature, in degF | Valid from -148 to 392. |
| `hum_ratio` | number (one cell) | lb/lb | Humidity ratio, mass of water per mass of dry air, in lb/lb | Valid from 0 upward. |
| `pressure` | number (one cell) | psi | Total pressure in psi | above 0. |

**Result:** One number. Relative humidity, fraction, in 1.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.REL_HUM_FROM_HUM_RATIO(77, 0.01, 14.696)
```

Printed result: `0.505926144113196`

**Method:** It converts the humidity ratio to a vapour pressure, then divides by the saturation pressure.

### `REL_HUM_FROM_T_DEW_POINT`

**In plain words:** Tells you the relative humidity when you know the air temperature and the dew point. Use it to turn a dew-point reading into a humidity that people know.

**Call:** `=PSYCHRO.REL_HUM_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point)`. Unit system: IP (degF, psi, lb, ft, Btu). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry-bulb temperature, in degF | Valid from -148 to 392. |
| `t_dew_point` | number (one cell) | degF | Dew-point temperature, in degF | Valid from -148 to 392. |

**Result:** One number. Relative humidity, fraction, in 1.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.REL_HUM_FROM_T_DEW_POINT(77, 55)
```

Printed result: `0.46578495571819495`

**Method:** It divides the saturation pressure at the dew point by the saturation pressure at the dry bulb.

### `REL_HUM_FROM_T_WET_BULB`

**In plain words:** Tells you the relative humidity when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it with a wet-bulb thermometer.

**Call:** `=PSYCHRO.REL_HUM_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`. Unit system: IP (degF, psi, lb, ft, Btu). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry-bulb temperature, in degF | Valid from -148 to 392. |
| `t_wet_bulb` | number (one cell) | degF | Wet-bulb temperature, in degF | Valid from -148 to 392. |
| `pressure` | number (one cell) | psi | Total pressure in psi | above 0. |

**Result:** One number. Relative humidity, fraction, in 1.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.REL_HUM_FROM_T_WET_BULB(77, 65, 14.696)
```

Printed result: `0.5276317226668144`

**Method:** It finds the humidity ratio from the wet bulb, then the relative humidity from that ratio.

### `REL_HUM_FROM_VAP_PRES`

**In plain words:** Tells you how full of water the air is, as a fraction, when you know the vapour pressure. Use it to show a humidity that people know.

**Call:** `=PSYCHRO.REL_HUM_FROM_VAP_PRES(t_dry_bulb, vap_pres)`. Unit system: IP (degF, psi, lb, ft, Btu). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry-bulb temperature, in degF | Valid from -148 to 392. |
| `vap_pres` | number (one cell) | psi | Partial pressure of water vapour in moist air, in psi | Valid from 0 upward. |

**Result:** One number. Relative humidity, fraction, in 1.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.REL_HUM_FROM_VAP_PRES(77, 0.2)
```

Printed result: `0.4351081888154786`

**Method:** It divides the vapour pressure by the saturation pressure.

### `SAT_AIR_ENTHALPY`

**In plain words:** Tells you the heat content of air that is full of water, at a given temperature and pressure. Use it for cooling-coil and drying work.

**Call:** `=PSYCHRO.SAT_AIR_ENTHALPY(t_dry_bulb, pressure)`. Unit system: IP (degF, psi, lb, ft, Btu). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry-bulb temperature, in degF | Valid from -148 to 392. |
| `pressure` | number (one cell) | psi | Total pressure in psi | above 0. |

**Result:** One number. Enthalpy of saturated air per mass of dry air, in Btu/lb.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SAT_AIR_ENTHALPY(77, 14.696)
```

Printed result: `40.472515984608904`

**Method:** It finds the saturated humidity ratio, then the moist-air enthalpy at that ratio.

### `SAT_HUM_RATIO`

**In plain words:** Tells you the most water that air can carry, in kg per kg of dry air, at a given temperature and pressure. Use it to know when air is full.

**Call:** `=PSYCHRO.SAT_HUM_RATIO(t_dry_bulb, pressure)`. Unit system: IP (degF, psi, lb, ft, Btu). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry-bulb temperature, in degF | Valid from -148 to 392. |
| `pressure` | number (one cell) | psi | Total pressure in psi | above 0. |

**Result:** One number. Humidity ratio of saturated air, in lb/lb.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SAT_HUM_RATIO(77, 14.696)
```

Printed result: `0.02008104177968431`

**Method:** It converts the saturation vapour pressure to a humidity ratio.

### `SAT_VAP_PRES`

**In plain words:** Tells you the most water vapour that air can hold at a given temperature, written as a pressure. Use it as the base of most humidity work.

**Call:** `=PSYCHRO.SAT_VAP_PRES(t_dry_bulb)`. Unit system: IP (degF, psi, lb, ft, Btu). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry-bulb temperature, in degF | Valid from -148 to 392. |

**Result:** One number. Saturation vapour pressure, in psi.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SAT_VAP_PRES(77)
```

Printed result: `0.4596557939864845`

**Method:** It evaluates the published saturation-pressure formulas, one for ice and one for liquid water.

### `SEA_LEVEL_PRESSURE`

**In plain words:** Tells you what the pressure would be at sea level, when you know the pressure at your height. Use it to compare readings from places at different heights.

**Call:** `=PSYCHRO.SEA_LEVEL_PRESSURE(station_pressure, altitude, t_dry_bulb)`. Unit system: IP (degF, psi, lb, ft, Btu). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `station_pressure` | number (one cell) | psi | Observed pressure at the station altitude, in psi | The source states no range. Tested from 4.4 to 16. |
| `altitude` | number (one cell) | ft | Altitude above sea level, in ft | The source states no range. Tested from -1000 to 30000. |
| `t_dry_bulb` | number (one cell) | degF | Dry-bulb temperature, in degF | The source states no range. Tested from -148 to 392. |

**Result:** One number. Pressure reduced to sea level, in psi.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SEA_LEVEL_PRESSURE(14.0, 1000, 77)
```

Printed result: `14.49591202554091`

**Method:** It applies the hypsometric formula with the mean temperature of the air column.

### `SPECIFIC_HUM_FROM_HUM_RATIO`

**In plain words:** Changes a humidity ratio into a specific humidity. The first counts water per kg of dry air. The second counts water per kg of moist air.

**Call:** `=PSYCHRO.SPECIFIC_HUM_FROM_HUM_RATIO(hum_ratio)`. Unit system: IP (degF, psi, lb, ft, Btu). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hum_ratio` | number (one cell) | lb/lb | Humidity ratio, mass of water per mass of dry air, in lb/lb | Valid from 0 upward. |

**Result:** One number. Specific humidity, mass of water per mass of moist air, in lb/lb.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SPECIFIC_HUM_FROM_HUM_RATIO(0.01)
```

Printed result: `0.009900990099009901`

**Method:** It divides the humidity ratio by one plus the humidity ratio.

### `STANDARD_ATM_PRESSURE`

**In plain words:** Tells you the air pressure of a standard atmosphere at a height above sea level. Use it when you have no barometer reading.

**Call:** `=PSYCHRO.STANDARD_ATM_PRESSURE(altitude)`. Unit system: IP (degF, psi, lb, ft, Btu). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `altitude` | number (one cell) | ft | Altitude above sea level, in ft | The source states no range. Tested from -1000 to 30000. |

**Result:** One number. Pressure of the standard atmosphere at the altitude, in psi.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.STANDARD_ATM_PRESSURE(1000)
```

Printed result: `14.172651183508815`

**Method:** It applies the published standard-atmosphere formula for pressure.

### `STANDARD_ATM_TEMPERATURE`

**In plain words:** Tells you the air temperature of a standard atmosphere at a height above sea level. Use it as a default when you have no measured temperature.

**Call:** `=PSYCHRO.STANDARD_ATM_TEMPERATURE(altitude)`. Unit system: IP (degF, psi, lb, ft, Btu). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `altitude` | number (one cell) | ft | Altitude above sea level, in ft | The source states no range. Tested from -1000 to 30000. |

**Result:** One number. Temperature of the standard atmosphere at the altitude, in degF.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.STANDARD_ATM_TEMPERATURE(1000)
```

Printed result: `55.4338`

**Method:** It applies the published standard-atmosphere formula for temperature.

### `STATION_PRESSURE`

**In plain words:** Tells you the pressure that a barometer shows at your height, when you know the sea-level pressure of a weather report. It is the reverse of `sea_level_pressure`.

**Call:** `=PSYCHRO.STATION_PRESSURE(sea_level_pressure, altitude, t_dry_bulb)`. Unit system: IP (degF, psi, lb, ft, Btu). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sea_level_pressure` | number (one cell) | psi | Pressure reduced to sea level, in psi | The source states no range. Tested from 4.4 to 16. |
| `altitude` | number (one cell) | ft | Altitude above sea level, in ft | The source states no range. Tested from -1000 to 30000. |
| `t_dry_bulb` | number (one cell) | degF | Dry-bulb temperature, in degF | The source states no range. Tested from -148 to 392. |

**Result:** One number. Observed pressure at the station altitude, in psi.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.STATION_PRESSURE(14.696, 1000, 77)
```

Printed result: `14.19324286995476`

**Method:** It applies the hypsometric formula with the mean temperature of the air column.

### `T_DEW_POINT_FROM_HUM_RATIO`

**In plain words:** Tells you the dew point when you know how much water the air holds by mass. Use it when your data is a humidity ratio.

**Call:** `=PSYCHRO.T_DEW_POINT_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`. Unit system: IP (degF, psi, lb, ft, Btu). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry-bulb temperature, in degF | Valid from -148 to 392. |
| `hum_ratio` | number (one cell) | lb/lb | Humidity ratio, mass of water per mass of dry air, in lb/lb | Valid from 0 upward. |
| `pressure` | number (one cell) | psi | Total pressure in psi | above 0. |

**Result:** One number. Dew-point temperature, in degF.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.T_DEW_POINT_FROM_HUM_RATIO(77, 0.01, 14.696)
```

Printed result: `57.28177161022393`

**Method:** It converts the humidity ratio to a vapour pressure, then searches by bisection for the dew point.

### `T_DEW_POINT_FROM_REL_HUM`

**In plain words:** Tells you the temperature at which the air starts to drop water, when you know the temperature and the relative humidity. Use it to check if a wall or a pipe will get wet.

**Call:** `=PSYCHRO.T_DEW_POINT_FROM_REL_HUM(t_dry_bulb, rel_hum)`. Unit system: IP (degF, psi, lb, ft, Btu). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry-bulb temperature, in degF | Valid from -148 to 392. |
| `rel_hum` | number (one cell) | 1 | Relative humidity, fraction, in 1 | Valid from 0 to 1. |

**Result:** One number. Dew-point temperature, in degF.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.T_DEW_POINT_FROM_REL_HUM(77, 0.5)
```

Printed result: `56.95515142347449`

**Method:** It finds the vapour pressure, then searches by bisection for the temperature where that pressure is the saturation pressure.

### `T_DEW_POINT_FROM_T_WET_BULB`

**In plain words:** Tells you the dew point when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

**Call:** `=PSYCHRO.T_DEW_POINT_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`. Unit system: IP (degF, psi, lb, ft, Btu). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry-bulb temperature, in degF | Valid from -148 to 392. |
| `t_wet_bulb` | number (one cell) | degF | Wet-bulb temperature, in degF | Valid from -148 to 392. |
| `pressure` | number (one cell) | psi | Total pressure in psi | above 0. |

**Result:** One number. Dew-point temperature, in degF.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.T_DEW_POINT_FROM_T_WET_BULB(77, 65, 14.696)
```

Printed result: `58.450059561442345`

**Method:** It finds the humidity ratio from the wet bulb, then the dew point from that ratio.

### `T_DEW_POINT_FROM_VAP_PRES`

**In plain words:** Tells you the dew point when you know the vapour pressure. Use it when your data is a pressure of water vapour.

**Call:** `=PSYCHRO.T_DEW_POINT_FROM_VAP_PRES(t_dry_bulb, vap_pres)`. Unit system: IP (degF, psi, lb, ft, Btu). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry-bulb temperature, in degF | Valid from -148 to 392. |
| `vap_pres` | number (one cell) | psi | Partial pressure of water vapour in moist air, in psi | Valid from 2.03793e-07 to 225.544. |

**Result:** One number. Dew-point temperature, in degF.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.T_DEW_POINT_FROM_VAP_PRES(77, 0.2)
```

Printed result: `53.13650440599497`

**Method:** It searches by bisection for the temperature where the saturation pressure equals the vapour pressure.

### `T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO`

**In plain words:** Tells you the air temperature when you know the heat content and the humidity ratio. Use it to undo a moist-air enthalpy calculation.

**Call:** `=PSYCHRO.T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO(enthalpy, hum_ratio)`. Unit system: IP (degF, psi, lb, ft, Btu). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `enthalpy` | number (one cell) | Btu/lb | Enthalpy in Btu/lb | no stated range (tested -15 to 1010). |
| `hum_ratio` | number (one cell) | lb/lb | Humidity ratio in lb/lb | 0 or more; floored at 1e-7. |

**Result:** One number. Dry-bulb temperature, in degF.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO(30, 0.01)
```

Printed result: `79.3241695303551`

**Method:** It solves the enthalpy equation for the temperature.

### `T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO`

**In plain words:** Tells you the air temperature when you know the volume of the air and the humidity ratio. Use it to undo a moist-air volume calculation.

**Call:** `=PSYCHRO.T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO(volume, hum_ratio, pressure)`. Unit system: IP (degF, psi, lb, ft, Btu). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `volume` | number (one cell) | ft3/lb | Specific volume in ft3/lb | no stated range (tested 8 to 25). |
| `hum_ratio` | number (one cell) | lb/lb | Humidity ratio in lb/lb | 0 or more; floored at 1e-7. |
| `pressure` | number (one cell) | psi | Total pressure in psi | above 0. |

**Result:** One number. Dry-bulb temperature, in degF.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO(14, 0.01, 14.696)
```

Printed result: `86.87754923773576`

**Method:** It solves the ideal gas law for the temperature.

### `T_FAHRENHEIT_FROM_T_RANKINE`

**In plain words:** Changes a temperature from degrees Rankine to degrees Fahrenheit. Use it to show an absolute IP temperature in a common scale.

**Call:** `=PSYCHRO.T_FAHRENHEIT_FROM_T_RANKINE(t_rankine)`. Unit system: IP (degF, psi, lb, ft, Btu). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_rankine` | number (one cell) | degR | Rankine in degR | no stated range (tested 311.67 to 851.67). |

**Result:** One number. Temperature in degrees Fahrenheit, in degF.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.T_FAHRENHEIT_FROM_T_RANKINE(536.67)
```

Printed result: `76.99999999999994`

**Method:** It subtracts 459.67 from the input.

### `T_RANKINE_FROM_T_FAHRENHEIT`

**In plain words:** Changes a temperature from degrees Fahrenheit to degrees Rankine. Use it for work in inch-pound (IP) units.

**Call:** `=PSYCHRO.T_RANKINE_FROM_T_FAHRENHEIT(t_fahrenheit)`. Unit system: IP (degF, psi, lb, ft, Btu). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_fahrenheit` | number (one cell) | degF | Fahrenheit in degF | no stated range (tested -148 to 392). |

**Result:** One number. Temperature in degrees Rankine, in degR.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.T_RANKINE_FROM_T_FAHRENHEIT(77)
```

Printed result: `536.6700000000001`

**Method:** It adds 459.67 to the input.

### `T_WET_BULB_FROM_HUM_RATIO`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know how much water the air holds by mass. Use it when your data is a humidity ratio.

**Call:** `=PSYCHRO.T_WET_BULB_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`. Unit system: IP (degF, psi, lb, ft, Btu). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry bulb in degF | -148 to 392. |
| `hum_ratio` | number (one cell) | lb/lb | Humidity ratio in lb/lb | 0 or more; floored at 1e-7. |
| `pressure` | number (one cell) | psi | Total pressure in psi | above 0. |

**Result:** One number. Wet-bulb temperature, in degF.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.T_WET_BULB_FROM_HUM_RATIO(77, 0.01, 14.696)
```

Printed result: `64.3695924309587`

**Method:** It searches by bisection for the wet bulb whose humidity ratio equals the input.

### `T_WET_BULB_FROM_REL_HUM`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know the temperature, the relative humidity and the pressure. Use it for cooling and heat-stress work.

**Call:** `=PSYCHRO.T_WET_BULB_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`. Unit system: IP (degF, psi, lb, ft, Btu). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry bulb in degF | -148 to 392. |
| `rel_hum` | number (one cell) | see meaning | Relative humidity fraction (1) | 0 to 1. |
| `pressure` | number (one cell) | psi | Total pressure in psi | above 0. |

**Result:** One number. Wet-bulb temperature, in degF.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.T_WET_BULB_FROM_REL_HUM(77, 0.5, 14.696)
```

Printed result: `64.19605503134997`

**Method:** It finds the humidity ratio, then searches by bisection for the wet bulb that gives that ratio.

### `T_WET_BULB_FROM_T_DEW_POINT`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know the dew point. Use it when a dew-point sensor is your source.

**Call:** `=PSYCHRO.T_WET_BULB_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)`. Unit system: IP (degF, psi, lb, ft, Btu). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry bulb in degF | -148 to 392. |
| `t_dew_point` | number (one cell) | degF | Dew point in degF | -148 to 392. |
| `pressure` | number (one cell) | psi | Total pressure in psi | above 0. |

**Result:** One number. Wet-bulb temperature, in degF.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.T_WET_BULB_FROM_T_DEW_POINT(77, 55, 14.696)
```

Printed result: `63.181941385103755`

**Method:** It finds the humidity ratio from the dew point, then the wet bulb from that ratio.

### `VAP_PRES_FROM_HUM_RATIO`

**In plain words:** Tells you the vapour pressure of the air when you know the humidity ratio and the air pressure. Use it to move from a mass view to a pressure view of the water.

**Call:** `=PSYCHRO.VAP_PRES_FROM_HUM_RATIO(hum_ratio, pressure)`. Unit system: IP (degF, psi, lb, ft, Btu). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hum_ratio` | number (one cell) | lb/lb | Humidity ratio in lb/lb | 0 or more; floored at 1e-7. |
| `pressure` | number (one cell) | psi | Total pressure in psi | above 0. |

**Result:** One number. Partial pressure of water vapour in moist air, in psi.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.VAP_PRES_FROM_HUM_RATIO(0.01, 14.696)
```

Printed result: `0.2325518834708717`

**Method:** It splits the total pressure in proportion to the amounts of water and dry air.

### `VAP_PRES_FROM_REL_HUM`

**In plain words:** Tells you how much water vapour the air holds, as a pressure, when you know the temperature and the relative humidity. Use it when a sensor gives relative humidity.

**Call:** `=PSYCHRO.VAP_PRES_FROM_REL_HUM(t_dry_bulb, rel_hum)`. Unit system: IP (degF, psi, lb, ft, Btu). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry bulb in degF | -148 to 392. |
| `rel_hum` | number (one cell) | see meaning | Relative humidity fraction (1) | 0 to 1. |

**Result:** One number. Partial pressure of water vapour in moist air, in psi.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.VAP_PRES_FROM_REL_HUM(77, 0.5)
```

Printed result: `0.22982789699324224`

**Method:** It multiplies the saturation pressure by the relative humidity.

### `VAP_PRES_FROM_T_DEW_POINT`

**In plain words:** Tells you how much water vapour the air holds when you know its dew point. Use it when a dew-point sensor is your source.

**Call:** `=PSYCHRO.VAP_PRES_FROM_T_DEW_POINT(t_dew_point)`. Unit system: IP (degF, psi, lb, ft, Btu). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dew_point` | number (one cell) | degF | Dew point in degF | -148 to 392. |

**Result:** One number. Partial pressure of water vapour in moist air, in psi.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.VAP_PRES_FROM_T_DEW_POINT(55)
```

Printed result: `0.21410075364760642`

**Method:** It takes the saturation pressure at the dew point.

### `VAPOR_PRESSURE_DEFICIT`

**In plain words:** Tells you how much more water vapour the air could still take. Use it for plants, drying and other work where dryness of the air matters.

**Call:** `=PSYCHRO.VAPOR_PRESSURE_DEFICIT(t_dry_bulb, hum_ratio, pressure)`. Unit system: IP (degF, psi, lb, ft, Btu). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry bulb in degF | -148 to 392. |
| `hum_ratio` | number (one cell) | lb/lb | Humidity ratio in lb/lb | 0 or more; floored at 1e-7. |
| `pressure` | number (one cell) | psi | Total pressure in psi | above 0. |

**Result:** One number. Vapour pressure deficit, in psi.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.VAPOR_PRESSURE_DEFICIT(77, 0.01, 14.696)
```

Printed result: `0.2271039105156128`

**Method:** It subtracts the actual vapour pressure from the saturation pressure.

### `SI_CALC_FROM_REL_HUM`

**In plain words:** Gives you the whole moist-air state in one call, when you know the temperature, the relative humidity and the pressure. Use it when you need many properties at once.

**Call:** `=PSYCHRO.SI_CALC_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`. Unit system: SI (degC, Pa, kg, m, J). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degC | Dry bulb in degC | -100 to 200. |
| `rel_hum` | number (one cell) | see meaning | Relative humidity fraction (1) | 0 to 1. |
| `pressure` | number (one cell) | Pa | Total pressure in Pa | above 0. |

**Result:** A row of numbers. The result spills into the cells to the right. Row: hum_ratio (kg/kg), t_wet_bulb (degC), t_dew_point (degC), rel_hum (1), vap_pres (Pa), moist_air_enthalpy (J/kg), moist_air_volume (m3/kg), degree_of_saturation (1).

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI_CALC_FROM_REL_HUM(25, 0.5, 101325)
```

Printed result: `a row of cells: 0.009881043690749587 | 17.889342251605253 | 13.86397326950961 | 0.5 | 1584.6082350718082 | 50321.95880218457 | 0.8580432638526019 | 0.49205633641982044`

**Method:** It calls the single functions in order and collects the results in one state.

### `SI_CALC_FROM_T_DEW_POINT`

**In plain words:** Gives you the whole moist-air state in one call, when you know the temperature, the dew point and the pressure. Use it when you need many properties at once.

**Call:** `=PSYCHRO.SI_CALC_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)`. Unit system: SI (degC, Pa, kg, m, J). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degC | Dry bulb in degC | -100 to 200. |
| `t_dew_point` | number (one cell) | degC | Dew point in degC | -100 to 200. |
| `pressure` | number (one cell) | Pa | Total pressure in Pa | above 0. |

**Result:** A row of numbers. The result spills into the cells to the right. Row: hum_ratio (kg/kg), t_wet_bulb (degC), t_dew_point (degC), rel_hum (1), vap_pres (Pa), moist_air_enthalpy (J/kg), moist_air_volume (m3/kg), degree_of_saturation (1).

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI_CALC_FROM_T_DEW_POINT(25, 15, 101325)
```

Printed result: `a row of cells: 0.010647455293969424 | 18.503464548374325 | 15 | 0.538129159212733 | 1705.4477944415296 | 52274.3923613871 | 0.8590840785365541 | 0.5302221109546545`

**Method:** It calls the single functions in order and collects the results in one state.

### `SI_CALC_FROM_T_WET_BULB`

**In plain words:** Gives you the whole moist-air state in one call, when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you need many properties at once.

**Call:** `=PSYCHRO.SI_CALC_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`. Unit system: SI (degC, Pa, kg, m, J). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degC | Dry bulb in degC | -100 to 200. |
| `t_wet_bulb` | number (one cell) | degC | Wet bulb in degC | -100 to 200. |
| `pressure` | number (one cell) | Pa | Total pressure in Pa | above 0. |

**Result:** A row of numbers. The result spills into the cells to the right. Row: hum_ratio (kg/kg), t_wet_bulb (degC), t_dew_point (degC), rel_hum (1), vap_pres (Pa), moist_air_enthalpy (J/kg), moist_air_volume (m3/kg), degree_of_saturation (1).

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI_CALC_FROM_T_WET_BULB(25, 18, 101325)
```

Printed result: `a row of cells: 0.010017730012246363 | 18 | 14.072239248051606 | 0.5068069530460323 | 1606.180942776788 | 50670.167206197606 | 0.8582288888221503 | 0.4988630435551578`

**Method:** It calls the single functions in order and collects the results in one state.

### `SI_DEGREE_OF_SATURATION`

**In plain words:** Tells you how full of water the air is, compared with full air at the same temperature and pressure. The answer is 0 for dry air and 1 for full air.

**Call:** `=PSYCHRO.SI_DEGREE_OF_SATURATION(t_dry_bulb, hum_ratio, pressure)`. Unit system: SI (degC, Pa, kg, m, J). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degC | Dry bulb in degC | -100 to 200. |
| `hum_ratio` | number (one cell) | kg/kg | Humidity ratio in kg/kg | 0 or more; floored at 1e-7. |
| `pressure` | number (one cell) | Pa | Total pressure in Pa | above 0. |

**Result:** One number. Degree of saturation (1).

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI_DEGREE_OF_SATURATION(25, 0.01, 101325)
```

Printed result: `0.49798012418513304`

**Method:** It divides the humidity ratio by the saturated humidity ratio.

### `SI_DRY_AIR_DENSITY`

**In plain words:** Tells you the mass of 1 m3 of dry air, at a temperature and a pressure. Use it to turn an air flow in volume into a flow in mass.

**Call:** `=PSYCHRO.SI_DRY_AIR_DENSITY(t_dry_bulb, pressure)`. Unit system: SI (degC, Pa, kg, m, J). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degC | Dry bulb in degC | no stated range (tested -100 to 200). |
| `pressure` | number (one cell) | Pa | Total pressure in Pa | above 0. |

**Result:** One number. Density of dry air, in kg/m3.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI_DRY_AIR_DENSITY(25, 101325)
```

Printed result: `1.1839581498317484`

**Method:** It applies the ideal gas law to dry air.

### `SI_DRY_AIR_ENTHALPY`

**In plain words:** Tells you the heat content of 1 kg of dry air at a temperature. Use it to size heating or cooling.

**Call:** `=PSYCHRO.SI_DRY_AIR_ENTHALPY(t_dry_bulb)`. Unit system: SI (degC, Pa, kg, m, J). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degC | Dry bulb in degC | no stated range (tested -100 to 200). |

**Result:** One number. Enthalpy of dry air, in J/kg.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI_DRY_AIR_ENTHALPY(25)
```

Printed result: `25150`

**Method:** It multiplies the specific heat of dry air by the temperature.

### `SI_DRY_AIR_VOLUME`

**In plain words:** Tells you how much space 1 kg of dry air takes, at a temperature and a pressure. Use it to size fans and ducts.

**Call:** `=PSYCHRO.SI_DRY_AIR_VOLUME(t_dry_bulb, pressure)`. Unit system: SI (degC, Pa, kg, m, J). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degC | Dry bulb in degC | no stated range (tested -100 to 200). |
| `pressure` | number (one cell) | Pa | Total pressure in Pa | above 0. |

**Result:** One number. Specific volume of dry air, in m3/kg.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI_DRY_AIR_VOLUME(25, 101325)
```

Printed result: `0.8446244490500862`

**Method:** It applies the ideal gas law to dry air.

### `SI_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB`

**In plain words:** Tells you the humidity ratio when you know the heat content and the air temperature. Use it to undo a moist-air enthalpy calculation.

**Call:** `=PSYCHRO.SI_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB(enthalpy, t_dry_bulb)`. Unit system: SI (degC, Pa, kg, m, J). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `enthalpy` | number (one cell) | J/kg | Enthalpy in J/kg | no stated range (tested -60000 to 2400000). |
| `t_dry_bulb` | number (one cell) | degC | Dry bulb in degC | no stated range (tested -100 to 200). |

**Result:** One number. Humidity ratio, mass of water per mass of dry air, in kg/kg.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB(50000, 25)
```

Printed result: `0.009754661432777234`

**Method:** It solves the enthalpy equation for the humidity ratio.

### `SI_HUM_RATIO_FROM_REL_HUM`

**In plain words:** Tells you how many kg of water the air holds for each kg of dry air, when you know the temperature, the relative humidity and the pressure. Use it when a sensor gives relative humidity.

**Call:** `=PSYCHRO.SI_HUM_RATIO_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`. Unit system: SI (degC, Pa, kg, m, J). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degC | Dry bulb in degC | -100 to 200. |
| `rel_hum` | number (one cell) | see meaning | Relative humidity fraction (1) | 0 to 1. |
| `pressure` | number (one cell) | Pa | Total pressure in Pa | above 0. |

**Result:** One number. Humidity ratio, mass of water per mass of dry air, in kg/kg.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI_HUM_RATIO_FROM_REL_HUM(25, 0.5, 101325)
```

Printed result: `0.009881043690749587`

**Method:** It finds the vapour pressure from the relative humidity, then converts it to a humidity ratio.

### `SI_HUM_RATIO_FROM_SPECIFIC_HUM`

**In plain words:** Changes a specific humidity into a humidity ratio. Use it when your data counts water per kg of moist air.

**Call:** `=PSYCHRO.SI_HUM_RATIO_FROM_SPECIFIC_HUM(specific_hum)`. Unit system: SI (degC, Pa, kg, m, J). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `specific_hum` | number (one cell) | kg/kg | Specific humidity in kg/kg | 0 to less than 1. |

**Result:** One number. Humidity ratio, mass of water per mass of dry air, in kg/kg.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI_HUM_RATIO_FROM_SPECIFIC_HUM(0.01)
```

Printed result: `0.010101010101010102`

**Method:** It divides the specific humidity by one minus the specific humidity.

### `SI_HUM_RATIO_FROM_T_DEW_POINT`

**In plain words:** Tells you the humidity ratio of the air when you know its dew point and the pressure. Use it when a dew-point sensor is your source.

**Call:** `=PSYCHRO.SI_HUM_RATIO_FROM_T_DEW_POINT(t_dew_point, pressure)`. Unit system: SI (degC, Pa, kg, m, J). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dew_point` | number (one cell) | degC | Dew point in degC | -100 to 200. |
| `pressure` | number (one cell) | Pa | Total pressure in Pa | above 0. |

**Result:** One number. Humidity ratio, mass of water per mass of dry air, in kg/kg.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI_HUM_RATIO_FROM_T_DEW_POINT(15, 101325)
```

Printed result: `0.010647455293969424`

**Method:** It takes the saturation pressure at the dew point, then converts it to a humidity ratio.

### `SI_HUM_RATIO_FROM_T_WET_BULB`

**In plain words:** Tells you the humidity ratio when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

**Call:** `=PSYCHRO.SI_HUM_RATIO_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`. Unit system: SI (degC, Pa, kg, m, J). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degC | Dry bulb in degC | no stated range (tested -100 to 200). |
| `t_wet_bulb` | number (one cell) | degC | Wet bulb in degC | -100 to 200. |
| `pressure` | number (one cell) | Pa | Total pressure in Pa | above 0. |

**Result:** One number. Humidity ratio, mass of water per mass of dry air, in kg/kg.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI_HUM_RATIO_FROM_T_WET_BULB(25, 18, 101325)
```

Printed result: `0.010017730012246363`

**Method:** It applies the published wet-bulb equation to the saturated humidity ratio at the wet bulb.

### `SI_HUM_RATIO_FROM_VAP_PRES`

**In plain words:** Tells you how many kg of water the air holds for each kg of dry air, when you know the vapour pressure. Use it to move from a pressure view to a mass view.

**Call:** `=PSYCHRO.SI_HUM_RATIO_FROM_VAP_PRES(vap_pres, pressure)`. Unit system: SI (degC, Pa, kg, m, J). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vap_pres` | number (one cell) | Pa | Vapour pressure in Pa | 0 or more. |
| `pressure` | number (one cell) | Pa | Total pressure in Pa | above 0. |

**Result:** One number. Humidity ratio, mass of water per mass of dry air, in kg/kg.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI_HUM_RATIO_FROM_VAP_PRES(1500, 101325)
```

Printed result: `0.009345529676934635`

**Method:** It uses the ratio of the molar masses of water and dry air.

### `SI_MOIST_AIR_DENSITY`

**In plain words:** Tells you the mass of 1 m3 of moist air, water included. Use it to turn an air flow in volume into a flow in mass.

**Call:** `=PSYCHRO.SI_MOIST_AIR_DENSITY(t_dry_bulb, hum_ratio, pressure)`. Unit system: SI (degC, Pa, kg, m, J). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degC | Dry bulb in degC | no stated range (tested -100 to 200). |
| `hum_ratio` | number (one cell) | kg/kg | Humidity ratio in kg/kg | 0 or more; floored at 1e-7. |
| `pressure` | number (one cell) | Pa | Total pressure in Pa | above 0. |

**Result:** One number. Density of moist air (mass of dry air plus water per volume), in kg/m3.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI_MOIST_AIR_DENSITY(25, 0.01, 101325)
```

Printed result: `1.1768752484970857`

**Method:** It divides the mass of dry air plus water by the volume of the moist air.

### `SI_MOIST_AIR_ENTHALPY`

**In plain words:** Tells you the heat content of moist air, for each kg of dry air in it. Use it to size heating, cooling and drying.

**Call:** `=PSYCHRO.SI_MOIST_AIR_ENTHALPY(t_dry_bulb, hum_ratio)`. Unit system: SI (degC, Pa, kg, m, J). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degC | Dry bulb in degC | no stated range (tested -100 to 200). |
| `hum_ratio` | number (one cell) | kg/kg | Humidity ratio in kg/kg | 0 or more; floored at 1e-7. |

**Result:** One number. Enthalpy of moist air per mass of dry air, in J/kg.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI_MOIST_AIR_ENTHALPY(25, 0.01)
```

Printed result: `50625`

**Method:** It adds the heat of the dry air and the heat of the water vapour.

### `SI_MOIST_AIR_VOLUME`

**In plain words:** Tells you how much space moist air takes, for each kg of dry air in it. Use it to size fans and ducts.

**Call:** `=PSYCHRO.SI_MOIST_AIR_VOLUME(t_dry_bulb, hum_ratio, pressure)`. Unit system: SI (degC, Pa, kg, m, J). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degC | Dry bulb in degC | no stated range (tested -100 to 200). |
| `hum_ratio` | number (one cell) | kg/kg | Humidity ratio in kg/kg | 0 or more; floored at 1e-7. |
| `pressure` | number (one cell) | Pa | Total pressure in Pa | above 0. |

**Result:** One number. Specific volume of moist air per mass of dry air, in m3/kg.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI_MOIST_AIR_VOLUME(25, 0.01, 101325)
```

Printed result: `0.8582048108240939`

**Method:** It applies the ideal gas law to the mix of dry air and water vapour.

### `SI_REL_HUM_FROM_HUM_RATIO`

**In plain words:** Tells you the relative humidity when you know how much water the air holds by mass. Use it to show a humidity that people know.

**Call:** `=PSYCHRO.SI_REL_HUM_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`. Unit system: SI (degC, Pa, kg, m, J). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degC | Dry bulb in degC | -100 to 200. |
| `hum_ratio` | number (one cell) | kg/kg | Humidity ratio in kg/kg | 0 or more; floored at 1e-7. |
| `pressure` | number (one cell) | Pa | Total pressure in Pa | above 0. |

**Result:** One number. Relative humidity, fraction, in 1.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI_REL_HUM_FROM_HUM_RATIO(25, 0.01, 101325)
```

Printed result: `0.5059241679834836`

**Method:** It converts the humidity ratio to a vapour pressure, then divides by the saturation pressure.

### `SI_REL_HUM_FROM_T_DEW_POINT`

**In plain words:** Tells you the relative humidity when you know the air temperature and the dew point. Use it to turn a dew-point reading into a humidity that people know.

**Call:** `=PSYCHRO.SI_REL_HUM_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point)`. Unit system: SI (degC, Pa, kg, m, J). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degC | Dry bulb in degC | -100 to 200. |
| `t_dew_point` | number (one cell) | degC | Dew point in degC | -100 to 200. |

**Result:** One number. Relative humidity, fraction, in 1.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI_REL_HUM_FROM_T_DEW_POINT(25, 15)
```

Printed result: `0.5381291592127329`

**Method:** It divides the saturation pressure at the dew point by the saturation pressure at the dry bulb.

### `SI_REL_HUM_FROM_T_WET_BULB`

**In plain words:** Tells you the relative humidity when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it with a wet-bulb thermometer.

**Call:** `=PSYCHRO.SI_REL_HUM_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`. Unit system: SI (degC, Pa, kg, m, J). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degC | Dry bulb in degC | -100 to 200. |
| `t_wet_bulb` | number (one cell) | degC | Wet bulb in degC | -100 to 200. |
| `pressure` | number (one cell) | Pa | Total pressure in Pa | above 0. |

**Result:** One number. Relative humidity, fraction, in 1.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI_REL_HUM_FROM_T_WET_BULB(25, 18, 101325)
```

Printed result: `0.5068069530460323`

**Method:** It finds the humidity ratio from the wet bulb, then the relative humidity from that ratio.

### `SI_REL_HUM_FROM_VAP_PRES`

**In plain words:** Tells you how full of water the air is, as a fraction, when you know the vapour pressure. Use it to show a humidity that people know.

**Call:** `=PSYCHRO.SI_REL_HUM_FROM_VAP_PRES(t_dry_bulb, vap_pres)`. Unit system: SI (degC, Pa, kg, m, J). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degC | Dry bulb in degC | -100 to 200. |
| `vap_pres` | number (one cell) | Pa | Vapour pressure in Pa | 0 or more. |

**Result:** One number. Relative humidity, fraction, in 1.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI_REL_HUM_FROM_VAP_PRES(25, 1500)
```

Printed result: `0.4733031063454072`

**Method:** It divides the vapour pressure by the saturation pressure.

### `SI_SAT_AIR_ENTHALPY`

**In plain words:** Tells you the heat content of air that is full of water, at a given temperature and pressure. Use it for cooling-coil and drying work.

**Call:** `=PSYCHRO.SI_SAT_AIR_ENTHALPY(t_dry_bulb, pressure)`. Unit system: SI (degC, Pa, kg, m, J). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degC | Dry bulb in degC | -100 to 200. |
| `pressure` | number (one cell) | Pa | Total pressure in Pa | above 0. |

**Result:** One number. Enthalpy of saturated air per mass of dry air, in J/kg.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI_SAT_AIR_ENTHALPY(25, 101325)
```

Printed result: `76306.66020142043`

**Method:** It finds the saturated humidity ratio, then the moist-air enthalpy at that ratio.

### `SI_SAT_HUM_RATIO`

**In plain words:** Tells you the most water that air can carry, in kg per kg of dry air, at a given temperature and pressure. Use it to know when air is full.

**Call:** `=PSYCHRO.SI_SAT_HUM_RATIO(t_dry_bulb, pressure)`. Unit system: SI (degC, Pa, kg, m, J). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degC | Dry bulb in degC | -100 to 200. |
| `pressure` | number (one cell) | Pa | Total pressure in Pa | above 0. |

**Result:** One number. Humidity ratio of saturated air, in kg/kg.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI_SAT_HUM_RATIO(25, 101325)
```

Printed result: `0.02008112274834953`

**Method:** It converts the saturation vapour pressure to a humidity ratio.

### `SI_SAT_VAP_PRES`

**In plain words:** Tells you the most water vapour that air can hold at a given temperature, written as a pressure. Use it as the base of most humidity work.

**Call:** `=PSYCHRO.SI_SAT_VAP_PRES(t_dry_bulb)`. Unit system: SI (degC, Pa, kg, m, J). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degC | Dry bulb in degC | -100 to 200. |

**Result:** One number. Saturation vapour pressure, in Pa.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI_SAT_VAP_PRES(25)
```

Printed result: `3169.2164701436163`

**Method:** It evaluates the published saturation-pressure formulas, one for ice and one for liquid water.

### `SI_SEA_LEVEL_PRESSURE`

**In plain words:** Tells you what the pressure would be at sea level, when you know the pressure at your height. Use it to compare readings from places at different heights.

**Call:** `=PSYCHRO.SI_SEA_LEVEL_PRESSURE(station_pressure, altitude, t_dry_bulb)`. Unit system: SI (degC, Pa, kg, m, J). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `station_pressure` | number (one cell) | Pa | Pressure at the station altitude, in Pa | No range stated. |
| `altitude` | number (one cell) | m | Altitude above sea level, in m | No range stated in the source. |
| `t_dry_bulb` | number (one cell) | degC | Dry bulb in degC | No range stated in the source. |

**Result:** One number. Pressure reduced to sea level, in Pa.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI_SEA_LEVEL_PRESSURE(98000, 300, 25)
```

Printed result: `101416.07409652112`

**Method:** It applies the hypsometric formula with the mean temperature of the air column.

### `SI_SPECIFIC_HUM_FROM_HUM_RATIO`

**In plain words:** Changes a humidity ratio into a specific humidity. The first counts water per kg of dry air. The second counts water per kg of moist air.

**Call:** `=PSYCHRO.SI_SPECIFIC_HUM_FROM_HUM_RATIO(hum_ratio)`. Unit system: SI (degC, Pa, kg, m, J). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hum_ratio` | number (one cell) | kg/kg | Humidity ratio in kg/kg | 0 or more; floored at 1e-7. |

**Result:** One number. Specific humidity, in kg/kg.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI_SPECIFIC_HUM_FROM_HUM_RATIO(0.01)
```

Printed result: `0.009900990099009901`

**Method:** It divides the humidity ratio by one plus the humidity ratio.

### `SI_STANDARD_ATM_PRESSURE`

**In plain words:** Tells you the air pressure of a standard atmosphere at a height above sea level. Use it when you have no barometer reading.

**Call:** `=PSYCHRO.SI_STANDARD_ATM_PRESSURE(altitude)`. Unit system: SI (degC, Pa, kg, m, J). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `altitude` | number (one cell) | m | Altitude above sea level, in m | No range stated in the source. |

**Result:** One number. Pressure of the standard atmosphere, in Pa.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI_STANDARD_ATM_PRESSURE(300)
```

Printed result: `97772.56060611102`

**Method:** It applies the published standard-atmosphere formula for pressure.

### `SI_STANDARD_ATM_TEMPERATURE`

**In plain words:** Tells you the air temperature of a standard atmosphere at a height above sea level. Use it as a default when you have no measured temperature.

**Call:** `=PSYCHRO.SI_STANDARD_ATM_TEMPERATURE(altitude)`. Unit system: SI (degC, Pa, kg, m, J). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `altitude` | number (one cell) | m | Altitude above sea level, in m | No range stated in the source. |

**Result:** One number. Temperature of the standard atmosphere, in degC.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI_STANDARD_ATM_TEMPERATURE(300)
```

Printed result: `13.05`

**Method:** It applies the published standard-atmosphere formula for temperature.

### `SI_STATION_PRESSURE`

**In plain words:** Tells you the pressure that a barometer shows at your height, when you know the sea-level pressure of a weather report. It is the reverse of `sea_level_pressure`.

**Call:** `=PSYCHRO.SI_STATION_PRESSURE(sea_level_pressure, altitude, t_dry_bulb)`. Unit system: SI (degC, Pa, kg, m, J). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sea_level_pressure` | number (one cell) | Pa | Pressure reduced to sea level, in Pa | No range stated. |
| `altitude` | number (one cell) | m | Altitude above sea level, in m | No range stated in the source. |
| `t_dry_bulb` | number (one cell) | degC | Dry bulb in degC | No range stated in the source. |

**Result:** One number. Pressure at the station altitude, in Pa.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI_STATION_PRESSURE(101325, 300, 25)
```

Printed result: `97911.99362094636`

**Method:** It applies the hypsometric formula with the mean temperature of the air column.

### `SI_T_CELSIUS_FROM_T_KELVIN`

**In plain words:** Changes a temperature from kelvin to degrees Celsius. Use it to show an absolute temperature in a common scale.

**Call:** `=PSYCHRO.SI_T_CELSIUS_FROM_T_KELVIN(t_kelvin)`. Unit system: SI (degC, Pa, kg, m, J). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_kelvin` | number (one cell) | K | Temperature in K | No range stated. |

**Result:** One number. Temperature, in degC.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI_T_CELSIUS_FROM_T_KELVIN(298.15)
```

Printed result: `25`

**Method:** It subtracts 273.15 from the input.

### `SI_T_DEW_POINT_FROM_HUM_RATIO`

**In plain words:** Tells you the dew point when you know how much water the air holds by mass. Use it when your data is a humidity ratio.

**Call:** `=PSYCHRO.SI_T_DEW_POINT_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`. Unit system: SI (degC, Pa, kg, m, J). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degC | Dry bulb in degC | -100 to 200. |
| `hum_ratio` | number (one cell) | kg/kg | Humidity ratio in kg/kg | 0 or more; floored at 1e-7. |
| `pressure` | number (one cell) | Pa | Total pressure in Pa | above 0. |

**Result:** One number. Dew-point temperature, in degC.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI_T_DEW_POINT_FROM_HUM_RATIO(25, 0.01, 101325)
```

Printed result: `14.04536872887272`

**Method:** It converts the humidity ratio to a vapour pressure, then searches by bisection for the dew point.

### `SI_T_DEW_POINT_FROM_REL_HUM`

**In plain words:** Tells you the temperature at which the air starts to drop water, when you know the temperature and the relative humidity. Use it to check if a wall or a pipe will get wet.

**Call:** `=PSYCHRO.SI_T_DEW_POINT_FROM_REL_HUM(t_dry_bulb, rel_hum)`. Unit system: SI (degC, Pa, kg, m, J). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degC | Dry bulb in degC | -100 to 200. |
| `rel_hum` | number (one cell) | see meaning | Relative humidity fraction (1) | 0 to 1. |

**Result:** One number. Dew-point temperature, in degC.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI_T_DEW_POINT_FROM_REL_HUM(25, 0.5)
```

Printed result: `13.86397326950961`

**Method:** It finds the vapour pressure, then searches by bisection for the temperature where that pressure is the saturation pressure.

### `SI_T_DEW_POINT_FROM_T_WET_BULB`

**In plain words:** Tells you the dew point when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

**Call:** `=PSYCHRO.SI_T_DEW_POINT_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`. Unit system: SI (degC, Pa, kg, m, J). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degC | Dry bulb in degC | -100 to 200. |
| `t_wet_bulb` | number (one cell) | degC | Wet bulb in degC | -100 to 200. |
| `pressure` | number (one cell) | Pa | Total pressure in Pa | above 0. |

**Result:** One number. Dew-point temperature, in degC.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI_T_DEW_POINT_FROM_T_WET_BULB(25, 18, 101325)
```

Printed result: `14.072239248051606`

**Method:** It finds the humidity ratio from the wet bulb, then the dew point from that ratio.

### `SI_T_DEW_POINT_FROM_VAP_PRES`

**In plain words:** Tells you the dew point when you know the vapour pressure. Use it when your data is a pressure of water vapour.

**Call:** `=PSYCHRO.SI_T_DEW_POINT_FROM_VAP_PRES(t_dry_bulb, vap_pres)`. Unit system: SI (degC, Pa, kg, m, J). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degC | Dry bulb in degC | -100 to 200. |
| `vap_pres` | number (one cell) | Pa | Vapour pressure in Pa | 0.0014051 to 1555074. |

**Result:** One number. Dew-point temperature, in degC.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI_T_DEW_POINT_FROM_VAP_PRES(25, 1500)
```

Printed result: `13.022325591987656`

**Method:** It searches by bisection for the temperature where the saturation pressure equals the vapour pressure.

### `SI_T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO`

**In plain words:** Tells you the air temperature when you know the heat content and the humidity ratio. Use it to undo a moist-air enthalpy calculation.

**Call:** `=PSYCHRO.SI_T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO(enthalpy, hum_ratio)`. Unit system: SI (degC, Pa, kg, m, J). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `enthalpy` | number (one cell) | J/kg | Enthalpy of moist air per mass of dry air, in J/kg | No range stated. |
| `hum_ratio` | number (one cell) | kg/kg | Humidity ratio in kg/kg | 0 or more; floored at 1e-7. |

**Result:** One number. Dry-bulb temperature, in degC.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI_T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO(50000, 0.01)
```

Printed result: `24.390005855943784`

**Method:** It solves the enthalpy equation for the temperature.

### `SI_T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO`

**In plain words:** Tells you the air temperature when you know the volume of the air and the humidity ratio. Use it to undo a moist-air volume calculation.

**Call:** `=PSYCHRO.SI_T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO(volume, hum_ratio, pressure)`. Unit system: SI (degC, Pa, kg, m, J). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `volume` | number (one cell) | m3/kg | Specific volume of moist air, in m3/kg | No range stated. |
| `hum_ratio` | number (one cell) | kg/kg | Humidity ratio in kg/kg | 0 or more; floored at 1e-7. |
| `pressure` | number (one cell) | Pa | Total pressure in Pa | above 0. |

**Result:** One number. Dry-bulb temperature, in degC.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI_T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO(0.85, 0.01, 101325)
```

Printed result: `22.14955647375757`

**Method:** It solves the ideal gas law for the temperature.

### `SI_T_KELVIN_FROM_T_CELSIUS`

**In plain words:** Changes a temperature from degrees Celsius to kelvin. Use it when a formula needs absolute temperature.

**Call:** `=PSYCHRO.SI_T_KELVIN_FROM_T_CELSIUS(t_celsius)`. Unit system: SI (degC, Pa, kg, m, J). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_celsius` | number (one cell) | degC | Temperature in degC | No range stated. |

**Result:** One number. Temperature, in K.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI_T_KELVIN_FROM_T_CELSIUS(25)
```

Printed result: `298.15`

**Method:** It adds 273.15 to the input.

### `SI_T_WET_BULB_FROM_HUM_RATIO`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know how much water the air holds by mass. Use it when your data is a humidity ratio.

**Call:** `=PSYCHRO.SI_T_WET_BULB_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`. Unit system: SI (degC, Pa, kg, m, J). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degC | Dry bulb in degC | -100 to 200. |
| `hum_ratio` | number (one cell) | kg/kg | Humidity ratio in kg/kg | 0 or more; floored at 1e-7. |
| `pressure` | number (one cell) | Pa | Total pressure in Pa | above 0. |

**Result:** One number. Wet-bulb temperature, in degC.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI_T_WET_BULB_FROM_HUM_RATIO(25, 0.01, 101325)
```

Printed result: `17.98567430224702`

**Method:** It searches by bisection for the wet bulb whose humidity ratio equals the input.

### `SI_T_WET_BULB_FROM_REL_HUM`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know the temperature, the relative humidity and the pressure. Use it for cooling and heat-stress work.

**Call:** `=PSYCHRO.SI_T_WET_BULB_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`. Unit system: SI (degC, Pa, kg, m, J). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degC | Dry bulb in degC | -100 to 200. |
| `rel_hum` | number (one cell) | see meaning | Relative humidity fraction (1) | 0 to 1. |
| `pressure` | number (one cell) | Pa | Total pressure in Pa | above 0. |

**Result:** One number. Wet-bulb temperature, in degC.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI_T_WET_BULB_FROM_REL_HUM(25, 0.5, 101325)
```

Printed result: `17.889342251605253`

**Method:** It finds the humidity ratio, then searches by bisection for the wet bulb that gives that ratio.

### `SI_T_WET_BULB_FROM_T_DEW_POINT`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know the dew point. Use it when a dew-point sensor is your source.

**Call:** `=PSYCHRO.SI_T_WET_BULB_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)`. Unit system: SI (degC, Pa, kg, m, J). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degC | Dry bulb in degC | -100 to 200. |
| `t_dew_point` | number (one cell) | degC | Dew point in degC | -100 to 200. |
| `pressure` | number (one cell) | Pa | Total pressure in Pa | above 0. |

**Result:** One number. Wet-bulb temperature, in degC.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI_T_WET_BULB_FROM_T_DEW_POINT(25, 15, 101325)
```

Printed result: `18.503464548374325`

**Method:** It finds the humidity ratio from the dew point, then the wet bulb from that ratio.

### `SI_VAP_PRES_FROM_HUM_RATIO`

**In plain words:** Tells you the vapour pressure of the air when you know the humidity ratio and the air pressure. Use it to move from a mass view to a pressure view of the water.

**Call:** `=PSYCHRO.SI_VAP_PRES_FROM_HUM_RATIO(hum_ratio, pressure)`. Unit system: SI (degC, Pa, kg, m, J). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hum_ratio` | number (one cell) | kg/kg | Humidity ratio in kg/kg | 0 or more; floored at 1e-7. |
| `pressure` | number (one cell) | Pa | Total pressure in Pa | above 0. |

**Result:** One number. Vapour pressure, in Pa.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI_VAP_PRES_FROM_HUM_RATIO(0.01, 101325)
```

Printed result: `1603.383205816962`

**Method:** It splits the total pressure in proportion to the amounts of water and dry air.

### `SI_VAP_PRES_FROM_REL_HUM`

**In plain words:** Tells you how much water vapour the air holds, as a pressure, when you know the temperature and the relative humidity. Use it when a sensor gives relative humidity.

**Call:** `=PSYCHRO.SI_VAP_PRES_FROM_REL_HUM(t_dry_bulb, rel_hum)`. Unit system: SI (degC, Pa, kg, m, J). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degC | Dry bulb in degC | -100 to 200. |
| `rel_hum` | number (one cell) | see meaning | Relative humidity fraction (1) | 0 to 1. |

**Result:** One number. Vapour pressure, in Pa.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI_VAP_PRES_FROM_REL_HUM(25, 0.5)
```

Printed result: `1584.6082350718082`

**Method:** It multiplies the saturation pressure by the relative humidity.

### `SI_VAP_PRES_FROM_T_DEW_POINT`

**In plain words:** Tells you how much water vapour the air holds when you know its dew point. Use it when a dew-point sensor is your source.

**Call:** `=PSYCHRO.SI_VAP_PRES_FROM_T_DEW_POINT(t_dew_point)`. Unit system: SI (degC, Pa, kg, m, J). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dew_point` | number (one cell) | degC | Dew point in degC | -100 to 200. |

**Result:** One number. Vapour pressure, in Pa.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI_VAP_PRES_FROM_T_DEW_POINT(15)
```

Printed result: `1705.4477944415294`

**Method:** It takes the saturation pressure at the dew point.

### `SI_VAPOR_PRESSURE_DEFICIT`

**In plain words:** Tells you how much more water vapour the air could still take. Use it for plants, drying and other work where dryness of the air matters.

**Call:** `=PSYCHRO.SI_VAPOR_PRESSURE_DEFICIT(t_dry_bulb, hum_ratio, pressure)`. Unit system: SI (degC, Pa, kg, m, J). Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degC | Dry bulb in degC | -100 to 200. |
| `hum_ratio` | number (one cell) | kg/kg | Humidity ratio in kg/kg | 0 or more; floored at 1e-7. |
| `pressure` | number (one cell) | Pa | Total pressure in Pa | above 0. |

**Result:** One number. Vapour pressure deficit, in Pa.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI_VAPOR_PRESSURE_DEFICIT(25, 0.01, 101325)
```

Printed result: `1565.8332643266544`

**Method:** It subtracts the actual vapour pressure from the saturation pressure.

### `IP32_CALC_FROM_REL_HUM`

**In plain words:** Gives you the whole moist-air state in one call, when you know the temperature, the relative humidity and the pressure. Use it when you need many properties at once.

**Call:** `=PSYCHRO.IP32_CALC_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`. Unit system: IP (degF, psi, lb, ft, Btu). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry-bulb temperature in degF | -148 to 392; rounded to f32. |
| `rel_hum` | number (one cell) | see meaning | Relative humidity fraction | 0 to 1; rounded to f32. |
| `pressure` | number (one cell) | psi | Total pressure in psi | above 0 and dry-bulb saturation pressure; rounded to f32. |

**Result:** A row of numbers. The result spills into the cells to the right. Row: hum_ratio (lb/lb), t_wet_bulb (degF), t_dew_point (degF), rel_hum (1), vap_pres (psi), moist_air_enthalpy (Btu/lb), moist_air_volume (ft3/lb), degree_of_saturation (1).

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.IP32_CALC_FROM_REL_HUM(77, 0.5, 14.696)
```

Printed result: `a row of cells: 0.009881004691123962 | 64.19605255126953 | 56.95515060424805 | 0.5 | 0.2298278957605362 | 29.301557540893555 | 13.744394302368164 | 0.49205636978149414`

**Method:** It calls the single functions in order and collects the results in one state.

### `IP32_CALC_FROM_T_DEW_POINT`

**In plain words:** Gives you the whole moist-air state in one call, when you know the temperature, the dew point and the pressure. Use it when you need many properties at once.

**Call:** `=PSYCHRO.IP32_CALC_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)`. Unit system: IP (degF, psi, lb, ft, Btu). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry-bulb temperature in degF | -148 to 392; rounded to f32. |
| `t_dew_point` | number (one cell) | degF | Dew-point temperature in degF | -148 to 392, at most the dry bulb; rounded to f32. |
| `pressure` | number (one cell) | psi | Total pressure in psi | above 0 and dry-bulb saturation pressure; rounded to f32. |

**Result:** A row of numbers. The result spills into the cells to the right. Row: hum_ratio (lb/lb), t_wet_bulb (degF), t_dew_point (degF), rel_hum (1), vap_pres (psi), moist_air_enthalpy (Btu/lb), moist_air_volume (ft3/lb), degree_of_saturation (1).

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.IP32_CALC_FROM_T_DEW_POINT(77, 55, 14.696)
```

Printed result: `a row of cells: 0.009194849990308285 | 63.181941986083984 | 55 | 0.4657849669456482 | 0.21410074830055237 | 28.55008888244629 | 13.72946834564209 | 0.45788711309432983`

**Method:** It calls the single functions in order and collects the results in one state.

### `IP32_CALC_FROM_T_WET_BULB`

**In plain words:** Gives you the whole moist-air state in one call, when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you need many properties at once.

**Call:** `=PSYCHRO.IP32_CALC_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`. Unit system: IP (degF, psi, lb, ft, Btu). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry-bulb temperature in degF | -148 to 392; rounded to f32. |
| `t_wet_bulb` | number (one cell) | degF | Wet-bulb temperature in degF | -148 to 392, at most the dry bulb; rounded to f32. |
| `pressure` | number (one cell) | psi | Total pressure in psi | above 0; rounded to f32. |

**Result:** A row of numbers. The result spills into the cells to the right. Row: hum_ratio (lb/lb), t_wet_bulb (degF), t_dew_point (degF), rel_hum (1), vap_pres (psi), moist_air_enthalpy (Btu/lb), moist_air_volume (ft3/lb), degree_of_saturation (1).

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.IP32_CALC_FROM_T_WET_BULB(77, 65, 14.696)
```

Printed result: `a row of cells: 0.010436225682497025 | 65 | 58.45005798339844 | 0.5276317000389099 | 0.2425289750099182 | 29.909629821777344 | 13.75647258758545 | 0.5197054147720337`

**Method:** It calls the single functions in order and collects the results in one state.

### `IP32_DEGREE_OF_SATURATION`

**In plain words:** Tells you how full of water the air is, compared with full air at the same temperature and pressure. The answer is 0 for dry air and 1 for full air.

**Call:** `=PSYCHRO.IP32_DEGREE_OF_SATURATION(t_dry_bulb, hum_ratio, pressure)`. Unit system: IP (degF, psi, lb, ft, Btu). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry-bulb temperature in degF | -148 to 392; rounded to f32. |
| `hum_ratio` | number (one cell) | lb/lb | Humidity ratio in lb/lb | 0 or more; floored at 1e-7. |
| `pressure` | number (one cell) | psi | Total pressure in psi | above 0. |

**Result:** One number. Degree of saturation, dimensionless (1).

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.IP32_DEGREE_OF_SATURATION(77, 0.01, 14.696)
```

Printed result: `0.49798211455345154`

**Method:** It divides the humidity ratio by the saturated humidity ratio.

### `IP32_DRY_AIR_DENSITY`

**In plain words:** Tells you the mass of 1 m3 of dry air, at a temperature and a pressure. Use it to turn an air flow in volume into a flow in mass.

**Call:** `=PSYCHRO.IP32_DRY_AIR_DENSITY(t_dry_bulb, pressure)`. Unit system: IP (degF, psi, lb, ft, Btu). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry-bulb temperature in degF | Tested from -148 to 392. |
| `pressure` | number (one cell) | psi | Total pressure in psi | above 0. |

**Result:** One number. Density of dry air, in lb/ft3.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.IP32_DRY_AIR_DENSITY(77, 14.696)
```

Printed result: `0.0739128440618515`

**Method:** It applies the ideal gas law to dry air.

### `IP32_DRY_AIR_ENTHALPY`

**In plain words:** Tells you the heat content of 1 kg of dry air at a temperature. Use it to size heating or cooling.

**Call:** `=PSYCHRO.IP32_DRY_AIR_ENTHALPY(t_dry_bulb)`. Unit system: IP (degF, psi, lb, ft, Btu). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry-bulb temperature in degF | Tested from -148 to 392. |

**Result:** One number. Enthalpy of dry air, in Btu/lb.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.IP32_DRY_AIR_ENTHALPY(77)
```

Printed result: `18.479999542236328`

**Method:** It multiplies the specific heat of dry air by the temperature.

### `IP32_DRY_AIR_VOLUME`

**In plain words:** Tells you how much space 1 kg of dry air takes, at a temperature and a pressure. Use it to size fans and ducts.

**Call:** `=PSYCHRO.IP32_DRY_AIR_VOLUME(t_dry_bulb, pressure)`. Unit system: IP (degF, psi, lb, ft, Btu). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry-bulb temperature in degF | Tested from -148 to 392. |
| `pressure` | number (one cell) | psi | Total pressure in psi | above 0. |

**Result:** One number. Specific volume of dry air, in ft3/lb.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.IP32_DRY_AIR_VOLUME(77, 14.696)
```

Printed result: `13.529448509216309`

**Method:** It applies the ideal gas law to dry air.

### `IP32_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB`

**In plain words:** Tells you the humidity ratio when you know the heat content and the air temperature. Use it to undo a moist-air enthalpy calculation.

**Call:** `=PSYCHRO.IP32_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB(enthalpy, t_dry_bulb)`. Unit system: IP (degF, psi, lb, ft, Btu). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `enthalpy` | number (one cell) | Btu/lb | Enthalpy of moist air per mass of dry air, in Btu/lb | Tested from -15 to 1010. |
| `t_dry_bulb` | number (one cell) | degF | Dry-bulb temperature in degF | Tested from -148 to 392. |

**Result:** One number. Humidity ratio, in lb/lb.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.IP32_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB(30, 77)
```

Printed result: `0.01051874179393053`

**Method:** It solves the enthalpy equation for the humidity ratio.

### `IP32_HUM_RATIO_FROM_REL_HUM`

**In plain words:** Tells you how many kg of water the air holds for each kg of dry air, when you know the temperature, the relative humidity and the pressure. Use it when a sensor gives relative humidity.

**Call:** `=PSYCHRO.IP32_HUM_RATIO_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`. Unit system: IP (degF, psi, lb, ft, Btu). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry-bulb temperature in degF | -148 to 392. |
| `rel_hum` | number (one cell) | see meaning | Relative humidity fraction (1) | 0 to 1. |
| `pressure` | number (one cell) | psi | Total pressure in psi | above 0. |

**Result:** One number. Humidity ratio, in lb/lb.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.IP32_HUM_RATIO_FROM_REL_HUM(77, 0.5, 14.696)
```

Printed result: `0.009881004691123962`

**Method:** It finds the vapour pressure from the relative humidity, then converts it to a humidity ratio.

### `IP32_HUM_RATIO_FROM_SPECIFIC_HUM`

**In plain words:** Changes a specific humidity into a humidity ratio. Use it when your data counts water per kg of moist air.

**Call:** `=PSYCHRO.IP32_HUM_RATIO_FROM_SPECIFIC_HUM(specific_hum)`. Unit system: IP (degF, psi, lb, ft, Btu). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `specific_hum` | number (one cell) | lb/lb | Specific humidity in lb/lb | 0 to 1 (1 excluded). |

**Result:** One number. Humidity ratio, in lb/lb.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.IP32_HUM_RATIO_FROM_SPECIFIC_HUM(0.01)
```

Printed result: `0.010101010091602802`

**Method:** It divides the specific humidity by one minus the specific humidity.

### `IP32_HUM_RATIO_FROM_T_DEW_POINT`

**In plain words:** Tells you the humidity ratio of the air when you know its dew point and the pressure. Use it when a dew-point sensor is your source.

**Call:** `=PSYCHRO.IP32_HUM_RATIO_FROM_T_DEW_POINT(t_dew_point, pressure)`. Unit system: IP (degF, psi, lb, ft, Btu). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dew_point` | number (one cell) | degF | Dew-point temperature in degF | -148 to 392. |
| `pressure` | number (one cell) | psi | Total pressure in psi | above 0. |

**Result:** One number. Humidity ratio, in lb/lb.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.IP32_HUM_RATIO_FROM_T_DEW_POINT(55, 14.696)
```

Printed result: `0.009194849990308285`

**Method:** It takes the saturation pressure at the dew point, then converts it to a humidity ratio.

### `IP32_HUM_RATIO_FROM_T_WET_BULB`

**In plain words:** Tells you the humidity ratio when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

**Call:** `=PSYCHRO.IP32_HUM_RATIO_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`. Unit system: IP (degF, psi, lb, ft, Btu). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry-bulb temperature in degF | Tested from -148 to 392. |
| `t_wet_bulb` | number (one cell) | degF | Wet-bulb temperature in degF | -148 to 392. |
| `pressure` | number (one cell) | psi | Total pressure in psi | above 0. |

**Result:** One number. Humidity ratio, in lb/lb.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.IP32_HUM_RATIO_FROM_T_WET_BULB(77, 65, 14.696)
```

Printed result: `0.010436225682497025`

**Method:** It applies the published wet-bulb equation to the saturated humidity ratio at the wet bulb.

### `IP32_HUM_RATIO_FROM_VAP_PRES`

**In plain words:** Tells you how many kg of water the air holds for each kg of dry air, when you know the vapour pressure. Use it to move from a pressure view to a mass view.

**Call:** `=PSYCHRO.IP32_HUM_RATIO_FROM_VAP_PRES(vap_pres, pressure)`. Unit system: IP (degF, psi, lb, ft, Btu). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vap_pres` | number (one cell) | psi | Partial pressure of water vapour in psi | 0 or more. |
| `pressure` | number (one cell) | psi | Total pressure in psi | above 0. |

**Result:** One number. Humidity ratio, in lb/lb.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.IP32_HUM_RATIO_FROM_VAP_PRES(0.2, 14.696)
```

Printed result: `0.008580919355154037`

**Method:** It uses the ratio of the molar masses of water and dry air.

### `IP32_MOIST_AIR_DENSITY`

**In plain words:** Tells you the mass of 1 m3 of moist air, water included. Use it to turn an air flow in volume into a flow in mass.

**Call:** `=PSYCHRO.IP32_MOIST_AIR_DENSITY(t_dry_bulb, hum_ratio, pressure)`. Unit system: IP (degF, psi, lb, ft, Btu). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry-bulb temperature in degF | Tested from -148 to 392. |
| `hum_ratio` | number (one cell) | lb/lb | Humidity ratio in lb/lb | 0 or more. |
| `pressure` | number (one cell) | psi | Total pressure in psi | above 0. |

**Result:** One number. Density of moist air, in lb/ft3.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.IP32_MOIST_AIR_DENSITY(77, 0.01, 14.696)
```

Printed result: `0.07347066700458527`

**Method:** It divides the mass of dry air plus water by the volume of the moist air.

### `IP32_MOIST_AIR_ENTHALPY`

**In plain words:** Tells you the heat content of moist air, for each kg of dry air in it. Use it to size heating, cooling and drying.

**Call:** `=PSYCHRO.IP32_MOIST_AIR_ENTHALPY(t_dry_bulb, hum_ratio)`. Unit system: IP (degF, psi, lb, ft, Btu). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry-bulb temperature in degF | Tested from -148 to 392. |
| `hum_ratio` | number (one cell) | lb/lb | Humidity ratio in lb/lb | 0 or more. |

**Result:** One number. Enthalpy of moist air per mass of dry air, in Btu/lb.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.IP32_MOIST_AIR_ENTHALPY(77, 0.01)
```

Printed result: `29.4318790435791`

**Method:** It adds the heat of the dry air and the heat of the water vapour.

### `IP32_MOIST_AIR_VOLUME`

**In plain words:** Tells you how much space moist air takes, for each kg of dry air in it. Use it to size fans and ducts.

**Call:** `=PSYCHRO.IP32_MOIST_AIR_VOLUME(t_dry_bulb, hum_ratio, pressure)`. Unit system: IP (degF, psi, lb, ft, Btu). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry-bulb temperature in degF | Tested from -148 to 392. |
| `hum_ratio` | number (one cell) | lb/lb | Humidity ratio in lb/lb | 0 or more. |
| `pressure` | number (one cell) | psi | Total pressure in psi | above 0. |

**Result:** One number. Specific volume of moist air per mass of dry air, in ft3/lb.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.IP32_MOIST_AIR_VOLUME(77, 0.01, 14.696)
```

Printed result: `13.746983528137207`

**Method:** It applies the ideal gas law to the mix of dry air and water vapour.

### `IP32_REL_HUM_FROM_HUM_RATIO`

**In plain words:** Tells you the relative humidity when you know how much water the air holds by mass. Use it to show a humidity that people know.

**Call:** `=PSYCHRO.IP32_REL_HUM_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`. Unit system: IP (degF, psi, lb, ft, Btu). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry-bulb temperature in degF | -148 to 392. |
| `hum_ratio` | number (one cell) | lb/lb | Humidity ratio in lb/lb | 0 or more. |
| `pressure` | number (one cell) | psi | Total pressure in psi | above 0. |

**Result:** One number. Relative humidity fraction, in 1.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.IP32_REL_HUM_FROM_HUM_RATIO(77, 0.01, 14.696)
```

Printed result: `0.5059261322021484`

**Method:** It converts the humidity ratio to a vapour pressure, then divides by the saturation pressure.

### `IP32_REL_HUM_FROM_T_DEW_POINT`

**In plain words:** Tells you the relative humidity when you know the air temperature and the dew point. Use it to turn a dew-point reading into a humidity that people know.

**Call:** `=PSYCHRO.IP32_REL_HUM_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point)`. Unit system: IP (degF, psi, lb, ft, Btu). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry-bulb temperature in degF | -148 to 392. |
| `t_dew_point` | number (one cell) | degF | Dew-point temperature in degF | -148 to 392. |

**Result:** One number. Relative humidity fraction, in 1.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.IP32_REL_HUM_FROM_T_DEW_POINT(77, 55)
```

Printed result: `0.4657849669456482`

**Method:** It divides the saturation pressure at the dew point by the saturation pressure at the dry bulb.

### `IP32_REL_HUM_FROM_T_WET_BULB`

**In plain words:** Tells you the relative humidity when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it with a wet-bulb thermometer.

**Call:** `=PSYCHRO.IP32_REL_HUM_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`. Unit system: IP (degF, psi, lb, ft, Btu). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry-bulb temperature in degF | -148 to 392. |
| `t_wet_bulb` | number (one cell) | degF | Wet-bulb temperature in degF | -148 to 392. |
| `pressure` | number (one cell) | psi | Total pressure in psi | above 0. |

**Result:** One number. Relative humidity fraction, in 1.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.IP32_REL_HUM_FROM_T_WET_BULB(77, 65, 14.696)
```

Printed result: `0.5276317000389099`

**Method:** It finds the humidity ratio from the wet bulb, then the relative humidity from that ratio.

### `IP32_REL_HUM_FROM_VAP_PRES`

**In plain words:** Tells you how full of water the air is, as a fraction, when you know the vapour pressure. Use it to show a humidity that people know.

**Call:** `=PSYCHRO.IP32_REL_HUM_FROM_VAP_PRES(t_dry_bulb, vap_pres)`. Unit system: IP (degF, psi, lb, ft, Btu). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry-bulb temperature in degF | -148 to 392. |
| `vap_pres` | number (one cell) | psi | Partial pressure of water vapour in psi | 0 or more. |

**Result:** One number. Relative humidity fraction, in 1.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.IP32_REL_HUM_FROM_VAP_PRES(77, 0.2)
```

Printed result: `0.4351081848144531`

**Method:** It divides the vapour pressure by the saturation pressure.

### `IP32_SAT_AIR_ENTHALPY`

**In plain words:** Tells you the heat content of air that is full of water, at a given temperature and pressure. Use it for cooling-coil and drying work.

**Call:** `=PSYCHRO.IP32_SAT_AIR_ENTHALPY(t_dry_bulb, pressure)`. Unit system: IP (degF, psi, lb, ft, Btu). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry-bulb temperature in degF | -148 to 392. |
| `pressure` | number (one cell) | psi | Total pressure in psi | above 0. |

**Result:** One number. Enthalpy of saturated air per mass of dry air, in Btu/lb.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.IP32_SAT_AIR_ENTHALPY(77, 14.696)
```

Printed result: `40.47251510620117`

**Method:** It finds the saturated humidity ratio, then the moist-air enthalpy at that ratio.

### `IP32_SAT_HUM_RATIO`

**In plain words:** Tells you the most water that air can carry, in kg per kg of dry air, at a given temperature and pressure. Use it to know when air is full.

**Call:** `=PSYCHRO.IP32_SAT_HUM_RATIO(t_dry_bulb, pressure)`. Unit system: IP (degF, psi, lb, ft, Btu). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry-bulb temperature in degF | -148 to 392. |
| `pressure` | number (one cell) | psi | Total pressure in psi | above 0. |

**Result:** One number. Humidity ratio of saturated air, in lb/lb.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.IP32_SAT_HUM_RATIO(77, 14.696)
```

Printed result: `0.020081041380763054`

**Method:** It converts the saturation vapour pressure to a humidity ratio.

### `IP32_SAT_VAP_PRES`

**In plain words:** Tells you the most water vapour that air can hold at a given temperature, written as a pressure. Use it as the base of most humidity work.

**Call:** `=PSYCHRO.IP32_SAT_VAP_PRES(t_dry_bulb)`. Unit system: IP (degF, psi, lb, ft, Btu). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry-bulb temperature in degF | -148 to 392. |

**Result:** One number. Saturation vapour pressure, in psi.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.IP32_SAT_VAP_PRES(77)
```

Printed result: `0.4596557915210724`

**Method:** It evaluates the published saturation-pressure formulas, one for ice and one for liquid water.

### `IP32_SEA_LEVEL_PRESSURE`

**In plain words:** Tells you what the pressure would be at sea level, when you know the pressure at your height. Use it to compare readings from places at different heights.

**Call:** `=PSYCHRO.IP32_SEA_LEVEL_PRESSURE(station_pressure, altitude, t_dry_bulb)`. Unit system: IP (degF, psi, lb, ft, Btu). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `station_pressure` | number (one cell) | psi | Observed pressure at the station altitude, in psi | Tested from 4.4 to 16. |
| `altitude` | number (one cell) | ft | Altitude above sea level, in ft | Tested from -1000 to 30000. |
| `t_dry_bulb` | number (one cell) | degF | Dry-bulb temperature in degF | Tested from -148 to 392. |

**Result:** One number. Pressure reduced to sea level, in psi.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.IP32_SEA_LEVEL_PRESSURE(14.0, 1000, 77)
```

Printed result: `14.495911598205566`

**Method:** It applies the hypsometric formula with the mean temperature of the air column.

### `IP32_SPECIFIC_HUM_FROM_HUM_RATIO`

**In plain words:** Changes a humidity ratio into a specific humidity. The first counts water per kg of dry air. The second counts water per kg of moist air.

**Call:** `=PSYCHRO.IP32_SPECIFIC_HUM_FROM_HUM_RATIO(hum_ratio)`. Unit system: IP (degF, psi, lb, ft, Btu). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hum_ratio` | number (one cell) | lb/lb | Humidity ratio in lb/lb | 0 or more. |

**Result:** One number. Specific humidity, in lb/lb.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.IP32_SPECIFIC_HUM_FROM_HUM_RATIO(0.01)
```

Printed result: `0.009900989942252636`

**Method:** It divides the humidity ratio by one plus the humidity ratio.

### `IP32_STANDARD_ATM_PRESSURE`

**In plain words:** Tells you the air pressure of a standard atmosphere at a height above sea level. Use it when you have no barometer reading.

**Call:** `=PSYCHRO.IP32_STANDARD_ATM_PRESSURE(altitude)`. Unit system: IP (degF, psi, lb, ft, Btu). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `altitude` | number (one cell) | ft | Altitude above sea level, in ft | Tested from -1000 to 30000. |

**Result:** One number. Pressure of the standard atmosphere, in psi.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.IP32_STANDARD_ATM_PRESSURE(1000)
```

Printed result: `14.172651290893555`

**Method:** It applies the published standard-atmosphere formula for pressure.

### `IP32_STANDARD_ATM_TEMPERATURE`

**In plain words:** Tells you the air temperature of a standard atmosphere at a height above sea level. Use it as a default when you have no measured temperature.

**Call:** `=PSYCHRO.IP32_STANDARD_ATM_TEMPERATURE(altitude)`. Unit system: IP (degF, psi, lb, ft, Btu). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `altitude` | number (one cell) | ft | Altitude above sea level, in ft | Tested from -1000 to 30000. |

**Result:** One number. Temperature of the standard atmosphere, in degF.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.IP32_STANDARD_ATM_TEMPERATURE(1000)
```

Printed result: `55.433799743652344`

**Method:** It applies the published standard-atmosphere formula for temperature.

### `IP32_STATION_PRESSURE`

**In plain words:** Tells you the pressure that a barometer shows at your height, when you know the sea-level pressure of a weather report. It is the reverse of `sea_level_pressure`.

**Call:** `=PSYCHRO.IP32_STATION_PRESSURE(sea_level_pressure, altitude, t_dry_bulb)`. Unit system: IP (degF, psi, lb, ft, Btu). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sea_level_pressure` | number (one cell) | psi | Pressure reduced to sea level, in psi | Tested from 4.4 to 16. |
| `altitude` | number (one cell) | ft | Altitude above sea level, in ft | Tested from -1000 to 30000. |
| `t_dry_bulb` | number (one cell) | degF | Dry-bulb temperature in degF | Tested from -148 to 392. |

**Result:** One number. Observed pressure at the station altitude, in psi.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.IP32_STATION_PRESSURE(14.696, 1000, 77)
```

Printed result: `14.193243026733398`

**Method:** It applies the hypsometric formula with the mean temperature of the air column.

### `IP32_T_DEW_POINT_FROM_HUM_RATIO`

**In plain words:** Tells you the dew point when you know how much water the air holds by mass. Use it when your data is a humidity ratio.

**Call:** `=PSYCHRO.IP32_T_DEW_POINT_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`. Unit system: IP (degF, psi, lb, ft, Btu). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry-bulb temperature in degF | -148 to 392. |
| `hum_ratio` | number (one cell) | lb/lb | Humidity ratio in lb/lb | 0 or more. |
| `pressure` | number (one cell) | psi | Total pressure in psi | above 0. |

**Result:** One number. Dew-point temperature, in degF.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.IP32_T_DEW_POINT_FROM_HUM_RATIO(77, 0.01, 14.696)
```

Printed result: `57.28177261352539`

**Method:** It converts the humidity ratio to a vapour pressure, then searches by bisection for the dew point.

### `IP32_T_DEW_POINT_FROM_REL_HUM`

**In plain words:** Tells you the temperature at which the air starts to drop water, when you know the temperature and the relative humidity. Use it to check if a wall or a pipe will get wet.

**Call:** `=PSYCHRO.IP32_T_DEW_POINT_FROM_REL_HUM(t_dry_bulb, rel_hum)`. Unit system: IP (degF, psi, lb, ft, Btu). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry-bulb temperature in degF | -148 to 392. |
| `rel_hum` | number (one cell) | see meaning | Relative humidity fraction (1) | 0 to 1. |

**Result:** One number. Dew-point temperature, in degF.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.IP32_T_DEW_POINT_FROM_REL_HUM(77, 0.5)
```

Printed result: `56.95515060424805`

**Method:** It finds the vapour pressure, then searches by bisection for the temperature where that pressure is the saturation pressure.

### `IP32_T_DEW_POINT_FROM_T_WET_BULB`

**In plain words:** Tells you the dew point when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

**Call:** `=PSYCHRO.IP32_T_DEW_POINT_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`. Unit system: IP (degF, psi, lb, ft, Btu). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry-bulb temperature, in degF | Valid from -148 to 392. |
| `t_wet_bulb` | number (one cell) | degF | Wet-bulb temperature, in degF | Valid from -148 to 392. |
| `pressure` | number (one cell) | psi | Total pressure in psi | above 0. |

**Result:** One number. Dew-point temperature, in degF.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.IP32_T_DEW_POINT_FROM_T_WET_BULB(77, 65, 14.696)
```

Printed result: `58.45005798339844`

**Method:** It finds the humidity ratio from the wet bulb, then the dew point from that ratio.

### `IP32_T_DEW_POINT_FROM_VAP_PRES`

**In plain words:** Tells you the dew point when you know the vapour pressure. Use it when your data is a pressure of water vapour.

**Call:** `=PSYCHRO.IP32_T_DEW_POINT_FROM_VAP_PRES(t_dry_bulb, vap_pres)`. Unit system: IP (degF, psi, lb, ft, Btu). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry-bulb temperature, in degF | Valid from -148 to 392. |
| `vap_pres` | number (one cell) | psi | Partial pressure of water vapour in moist air, in psi | Valid from 2.03793e-07 to 225.544. |

**Result:** One number. Dew-point temperature, in degF.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.IP32_T_DEW_POINT_FROM_VAP_PRES(77, 0.2)
```

Printed result: `53.136505126953125`

**Method:** It searches by bisection for the temperature where the saturation pressure equals the vapour pressure.

### `IP32_T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO`

**In plain words:** Tells you the air temperature when you know the heat content and the humidity ratio. Use it to undo a moist-air enthalpy calculation.

**Call:** `=PSYCHRO.IP32_T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO(enthalpy, hum_ratio)`. Unit system: IP (degF, psi, lb, ft, Btu). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `enthalpy` | number (one cell) | Btu/lb | Enthalpy in Btu/lb | no stated range (tested -15 to 1010). |
| `hum_ratio` | number (one cell) | lb/lb | Humidity ratio in lb/lb | 0 or more; floored at 1e-7. |

**Result:** One number. Dry-bulb temperature, in degF.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.IP32_T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO(30, 0.01)
```

Printed result: `79.32417297363281`

**Method:** It solves the enthalpy equation for the temperature.

### `IP32_T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO`

**In plain words:** Tells you the air temperature when you know the volume of the air and the humidity ratio. Use it to undo a moist-air volume calculation.

**Call:** `=PSYCHRO.IP32_T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO(volume, hum_ratio, pressure)`. Unit system: IP (degF, psi, lb, ft, Btu). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `volume` | number (one cell) | ft3/lb | Specific volume in ft3/lb | no stated range (tested 8 to 25). |
| `hum_ratio` | number (one cell) | lb/lb | Humidity ratio in lb/lb | 0 or more; floored at 1e-7. |
| `pressure` | number (one cell) | psi | Total pressure in psi | above 0. |

**Result:** One number. Dry-bulb temperature, in degF.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.IP32_T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO(14, 0.01, 14.696)
```

Printed result: `86.87755584716797`

**Method:** It solves the ideal gas law for the temperature.

### `IP32_T_FAHRENHEIT_FROM_T_RANKINE`

**In plain words:** Changes a temperature from degrees Rankine to degrees Fahrenheit. Use it to show an absolute IP temperature in a common scale.

**Call:** `=PSYCHRO.IP32_T_FAHRENHEIT_FROM_T_RANKINE(t_rankine)`. Unit system: IP (degF, psi, lb, ft, Btu). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_rankine` | number (one cell) | degR | Rankine in degR | no stated range (tested 311.67 to 851.67). |

**Result:** One number. Temperature in degrees Fahrenheit, in degF.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.IP32_T_FAHRENHEIT_FROM_T_RANKINE(536.67)
```

Printed result: `76.99998474121094`

**Method:** It subtracts 459.67 from the input.

### `IP32_T_RANKINE_FROM_T_FAHRENHEIT`

**In plain words:** Changes a temperature from degrees Fahrenheit to degrees Rankine. Use it for work in inch-pound (IP) units.

**Call:** `=PSYCHRO.IP32_T_RANKINE_FROM_T_FAHRENHEIT(t_fahrenheit)`. Unit system: IP (degF, psi, lb, ft, Btu). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_fahrenheit` | number (one cell) | degF | Fahrenheit in degF | no stated range (tested -148 to 392). |

**Result:** One number. Temperature in degrees Rankine, in degR.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.IP32_T_RANKINE_FROM_T_FAHRENHEIT(77)
```

Printed result: `536.6699829101562`

**Method:** It adds 459.67 to the input.

### `IP32_T_WET_BULB_FROM_HUM_RATIO`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know how much water the air holds by mass. Use it when your data is a humidity ratio.

**Call:** `=PSYCHRO.IP32_T_WET_BULB_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`. Unit system: IP (degF, psi, lb, ft, Btu). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry bulb in degF | -148 to 392. |
| `hum_ratio` | number (one cell) | lb/lb | Humidity ratio in lb/lb | 0 or more; floored at 1e-7. |
| `pressure` | number (one cell) | psi | Total pressure in psi | above 0. |

**Result:** One number. Wet-bulb temperature, in degF.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.IP32_T_WET_BULB_FROM_HUM_RATIO(77, 0.01, 14.696)
```

Printed result: `64.36959075927734`

**Method:** It searches by bisection for the wet bulb whose humidity ratio equals the input.

### `IP32_T_WET_BULB_FROM_REL_HUM`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know the temperature, the relative humidity and the pressure. Use it for cooling and heat-stress work.

**Call:** `=PSYCHRO.IP32_T_WET_BULB_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`. Unit system: IP (degF, psi, lb, ft, Btu). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry bulb in degF | -148 to 392. |
| `rel_hum` | number (one cell) | see meaning | Relative humidity fraction (1) | 0 to 1. |
| `pressure` | number (one cell) | psi | Total pressure in psi | above 0. |

**Result:** One number. Wet-bulb temperature, in degF.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.IP32_T_WET_BULB_FROM_REL_HUM(77, 0.5, 14.696)
```

Printed result: `64.19605255126953`

**Method:** It finds the humidity ratio, then searches by bisection for the wet bulb that gives that ratio.

### `IP32_T_WET_BULB_FROM_T_DEW_POINT`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know the dew point. Use it when a dew-point sensor is your source.

**Call:** `=PSYCHRO.IP32_T_WET_BULB_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)`. Unit system: IP (degF, psi, lb, ft, Btu). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry bulb in degF | -148 to 392. |
| `t_dew_point` | number (one cell) | degF | Dew point in degF | -148 to 392. |
| `pressure` | number (one cell) | psi | Total pressure in psi | above 0. |

**Result:** One number. Wet-bulb temperature, in degF.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.IP32_T_WET_BULB_FROM_T_DEW_POINT(77, 55, 14.696)
```

Printed result: `63.181941986083984`

**Method:** It finds the humidity ratio from the dew point, then the wet bulb from that ratio.

### `IP32_VAP_PRES_FROM_HUM_RATIO`

**In plain words:** Tells you the vapour pressure of the air when you know the humidity ratio and the air pressure. Use it to move from a mass view to a pressure view of the water.

**Call:** `=PSYCHRO.IP32_VAP_PRES_FROM_HUM_RATIO(hum_ratio, pressure)`. Unit system: IP (degF, psi, lb, ft, Btu). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hum_ratio` | number (one cell) | lb/lb | Humidity ratio in lb/lb | 0 or more; floored at 1e-7. |
| `pressure` | number (one cell) | psi | Total pressure in psi | above 0. |

**Result:** One number. Partial pressure of water vapour in moist air, in psi.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.IP32_VAP_PRES_FROM_HUM_RATIO(0.01, 14.696)
```

Printed result: `0.23255187273025513`

**Method:** It splits the total pressure in proportion to the amounts of water and dry air.

### `IP32_VAP_PRES_FROM_REL_HUM`

**In plain words:** Tells you how much water vapour the air holds, as a pressure, when you know the temperature and the relative humidity. Use it when a sensor gives relative humidity.

**Call:** `=PSYCHRO.IP32_VAP_PRES_FROM_REL_HUM(t_dry_bulb, rel_hum)`. Unit system: IP (degF, psi, lb, ft, Btu). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry bulb in degF | -148 to 392. |
| `rel_hum` | number (one cell) | see meaning | Relative humidity fraction (1) | 0 to 1. |

**Result:** One number. Partial pressure of water vapour in moist air, in psi.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.IP32_VAP_PRES_FROM_REL_HUM(77, 0.5)
```

Printed result: `0.2298278957605362`

**Method:** It multiplies the saturation pressure by the relative humidity.

### `IP32_VAP_PRES_FROM_T_DEW_POINT`

**In plain words:** Tells you how much water vapour the air holds when you know its dew point. Use it when a dew-point sensor is your source.

**Call:** `=PSYCHRO.IP32_VAP_PRES_FROM_T_DEW_POINT(t_dew_point)`. Unit system: IP (degF, psi, lb, ft, Btu). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dew_point` | number (one cell) | degF | Dew point in degF | -148 to 392. |

**Result:** One number. Partial pressure of water vapour in moist air, in psi.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.IP32_VAP_PRES_FROM_T_DEW_POINT(55)
```

Printed result: `0.21410074830055237`

**Method:** It takes the saturation pressure at the dew point.

### `IP32_VAPOR_PRESSURE_DEFICIT`

**In plain words:** Tells you how much more water vapour the air could still take. Use it for plants, drying and other work where dryness of the air matters.

**Call:** `=PSYCHRO.IP32_VAPOR_PRESSURE_DEFICIT(t_dry_bulb, hum_ratio, pressure)`. Unit system: IP (degF, psi, lb, ft, Btu). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degF | Dry bulb in degF | -148 to 392. |
| `hum_ratio` | number (one cell) | lb/lb | Humidity ratio in lb/lb | 0 or more; floored at 1e-7. |
| `pressure` | number (one cell) | psi | Total pressure in psi | above 0. |

**Result:** One number. Vapour pressure deficit, in psi.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.IP32_VAPOR_PRESSURE_DEFICIT(77, 0.01, 14.696)
```

Printed result: `0.22710391879081726`

**Method:** It subtracts the actual vapour pressure from the saturation pressure.

### `SI32_CALC_FROM_REL_HUM`

**In plain words:** Gives you the whole moist-air state in one call, when you know the temperature, the relative humidity and the pressure. Use it when you need many properties at once.

**Call:** `=PSYCHRO.SI32_CALC_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`. Unit system: SI (degC, Pa, kg, m, J). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degC | Dry bulb in degC | -100 to 200. |
| `rel_hum` | number (one cell) | see meaning | Relative humidity fraction (1) | 0 to 1. |
| `pressure` | number (one cell) | Pa | Total pressure in Pa | above 0. |

**Result:** A row of numbers. The result spills into the cells to the right. Row: hum_ratio (kg/kg), t_wet_bulb (degC), t_dew_point (degC), rel_hum (1), vap_pres (Pa), moist_air_enthalpy (J/kg), moist_air_volume (m3/kg), degree_of_saturation (1).

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI32_CALC_FROM_REL_HUM(25, 0.5, 101325)
```

Printed result: `a row of cells: 0.009881043806672096 | 17.889341354370117 | 13.863973617553711 | 0.5 | 1584.6082763671875 | 50321.95703125 | 0.8580432534217834 | 0.49205633997917175`

**Method:** It calls the single functions in order and collects the results in one state.

### `SI32_CALC_FROM_T_DEW_POINT`

**In plain words:** Gives you the whole moist-air state in one call, when you know the temperature, the dew point and the pressure. Use it when you need many properties at once.

**Call:** `=PSYCHRO.SI32_CALC_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)`. Unit system: SI (degC, Pa, kg, m, J). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degC | Dry bulb in degC | -100 to 200. |
| `t_dew_point` | number (one cell) | degC | Dew point in degC | -100 to 200. |
| `pressure` | number (one cell) | Pa | Total pressure in Pa | above 0. |

**Result:** A row of numbers. The result spills into the cells to the right. Row: hum_ratio (kg/kg), t_wet_bulb (degC), t_dew_point (degC), rel_hum (1), vap_pres (Pa), moist_air_enthalpy (J/kg), moist_air_volume (m3/kg), degree_of_saturation (1).

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI32_CALC_FROM_T_DEW_POINT(25, 15, 101325)
```

Printed result: `a row of cells: 0.010647455230355263 | 18.503463745117188 | 15 | 0.5381291508674622 | 1705.44775390625 | 52274.390625 | 0.8590840697288513 | 0.5302221179008484`

**Method:** It calls the single functions in order and collects the results in one state.

### `SI32_CALC_FROM_T_WET_BULB`

**In plain words:** Gives you the whole moist-air state in one call, when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you need many properties at once.

**Call:** `=PSYCHRO.SI32_CALC_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`. Unit system: SI (degC, Pa, kg, m, J). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degC | Dry bulb in degC | -100 to 200. |
| `t_wet_bulb` | number (one cell) | degC | Wet bulb in degC | -100 to 200. |
| `pressure` | number (one cell) | Pa | Total pressure in Pa | above 0. |

**Result:** A row of numbers. The result spills into the cells to the right. Row: hum_ratio (kg/kg), t_wet_bulb (degC), t_dew_point (degC), rel_hum (1), vap_pres (Pa), moist_air_enthalpy (J/kg), moist_air_volume (m3/kg), degree_of_saturation (1).

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI32_CALC_FROM_T_WET_BULB(25, 18, 101325)
```

Printed result: `a row of cells: 0.010017730295658112 | 18 | 14.07223892211914 | 0.5068069696426392 | 1606.180908203125 | 50670.16796875 | 0.858228862285614 | 0.4988630414009094`

**Method:** It calls the single functions in order and collects the results in one state.

### `SI32_DEGREE_OF_SATURATION`

**In plain words:** Tells you how full of water the air is, compared with full air at the same temperature and pressure. The answer is 0 for dry air and 1 for full air.

**Call:** `=PSYCHRO.SI32_DEGREE_OF_SATURATION(t_dry_bulb, hum_ratio, pressure)`. Unit system: SI (degC, Pa, kg, m, J). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degC | Dry bulb in degC | -100 to 200. |
| `hum_ratio` | number (one cell) | kg/kg | Humidity ratio in kg/kg | 0 or more; floored at 1e-7. |
| `pressure` | number (one cell) | Pa | Total pressure in Pa | above 0. |

**Result:** One number. Degree of saturation (1).

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI32_DEGREE_OF_SATURATION(25, 0.01, 101325)
```

Printed result: `0.49798011779785156`

**Method:** It divides the humidity ratio by the saturated humidity ratio.

### `SI32_DRY_AIR_DENSITY`

**In plain words:** Tells you the mass of 1 m3 of dry air, at a temperature and a pressure. Use it to turn an air flow in volume into a flow in mass.

**Call:** `=PSYCHRO.SI32_DRY_AIR_DENSITY(t_dry_bulb, pressure)`. Unit system: SI (degC, Pa, kg, m, J). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degC | Dry bulb in degC | no stated range (tested -100 to 200). |
| `pressure` | number (one cell) | Pa | Total pressure in Pa | above 0. |

**Result:** One number. Density of dry air, in kg/m3.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI32_DRY_AIR_DENSITY(25, 101325)
```

Printed result: `1.1839581727981567`

**Method:** It applies the ideal gas law to dry air.

### `SI32_DRY_AIR_ENTHALPY`

**In plain words:** Tells you the heat content of 1 kg of dry air at a temperature. Use it to size heating or cooling.

**Call:** `=PSYCHRO.SI32_DRY_AIR_ENTHALPY(t_dry_bulb)`. Unit system: SI (degC, Pa, kg, m, J). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degC | Dry bulb in degC | no stated range (tested -100 to 200). |

**Result:** One number. Enthalpy of dry air, in J/kg.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI32_DRY_AIR_ENTHALPY(25)
```

Printed result: `25150`

**Method:** It multiplies the specific heat of dry air by the temperature.

### `SI32_DRY_AIR_VOLUME`

**In plain words:** Tells you how much space 1 kg of dry air takes, at a temperature and a pressure. Use it to size fans and ducts.

**Call:** `=PSYCHRO.SI32_DRY_AIR_VOLUME(t_dry_bulb, pressure)`. Unit system: SI (degC, Pa, kg, m, J). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degC | Dry bulb in degC | no stated range (tested -100 to 200). |
| `pressure` | number (one cell) | Pa | Total pressure in Pa | above 0. |

**Result:** One number. Specific volume of dry air, in m3/kg.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI32_DRY_AIR_VOLUME(25, 101325)
```

Printed result: `0.8446244597434998`

**Method:** It applies the ideal gas law to dry air.

### `SI32_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB`

**In plain words:** Tells you the humidity ratio when you know the heat content and the air temperature. Use it to undo a moist-air enthalpy calculation.

**Call:** `=PSYCHRO.SI32_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB(enthalpy, t_dry_bulb)`. Unit system: SI (degC, Pa, kg, m, J). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `enthalpy` | number (one cell) | J/kg | Enthalpy in J/kg | no stated range (tested -60000 to 2400000). |
| `t_dry_bulb` | number (one cell) | degC | Dry bulb in degC | no stated range (tested -100 to 200). |

**Result:** One number. Humidity ratio, mass of water per mass of dry air, in kg/kg.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI32_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB(50000, 25)
```

Printed result: `0.009754661470651627`

**Method:** It solves the enthalpy equation for the humidity ratio.

### `SI32_HUM_RATIO_FROM_REL_HUM`

**In plain words:** Tells you how many kg of water the air holds for each kg of dry air, when you know the temperature, the relative humidity and the pressure. Use it when a sensor gives relative humidity.

**Call:** `=PSYCHRO.SI32_HUM_RATIO_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`. Unit system: SI (degC, Pa, kg, m, J). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degC | Dry bulb in degC | -100 to 200. |
| `rel_hum` | number (one cell) | see meaning | Relative humidity fraction (1) | 0 to 1. |
| `pressure` | number (one cell) | Pa | Total pressure in Pa | above 0. |

**Result:** One number. Humidity ratio, mass of water per mass of dry air, in kg/kg.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI32_HUM_RATIO_FROM_REL_HUM(25, 0.5, 101325)
```

Printed result: `0.009881043806672096`

**Method:** It finds the vapour pressure from the relative humidity, then converts it to a humidity ratio.

### `SI32_HUM_RATIO_FROM_SPECIFIC_HUM`

**In plain words:** Changes a specific humidity into a humidity ratio. Use it when your data counts water per kg of moist air.

**Call:** `=PSYCHRO.SI32_HUM_RATIO_FROM_SPECIFIC_HUM(specific_hum)`. Unit system: SI (degC, Pa, kg, m, J). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `specific_hum` | number (one cell) | kg/kg | Specific humidity in kg/kg | 0 to less than 1. |

**Result:** One number. Humidity ratio, mass of water per mass of dry air, in kg/kg.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI32_HUM_RATIO_FROM_SPECIFIC_HUM(0.01)
```

Printed result: `0.010101010091602802`

**Method:** It divides the specific humidity by one minus the specific humidity.

### `SI32_HUM_RATIO_FROM_T_DEW_POINT`

**In plain words:** Tells you the humidity ratio of the air when you know its dew point and the pressure. Use it when a dew-point sensor is your source.

**Call:** `=PSYCHRO.SI32_HUM_RATIO_FROM_T_DEW_POINT(t_dew_point, pressure)`. Unit system: SI (degC, Pa, kg, m, J). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dew_point` | number (one cell) | degC | Dew point in degC | -100 to 200. |
| `pressure` | number (one cell) | Pa | Total pressure in Pa | above 0. |

**Result:** One number. Humidity ratio, mass of water per mass of dry air, in kg/kg.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI32_HUM_RATIO_FROM_T_DEW_POINT(15, 101325)
```

Printed result: `0.010647455230355263`

**Method:** It takes the saturation pressure at the dew point, then converts it to a humidity ratio.

### `SI32_HUM_RATIO_FROM_T_WET_BULB`

**In plain words:** Tells you the humidity ratio when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

**Call:** `=PSYCHRO.SI32_HUM_RATIO_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`. Unit system: SI (degC, Pa, kg, m, J). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degC | Dry bulb in degC | no stated range (tested -100 to 200). |
| `t_wet_bulb` | number (one cell) | degC | Wet bulb in degC | -100 to 200. |
| `pressure` | number (one cell) | Pa | Total pressure in Pa | above 0. |

**Result:** One number. Humidity ratio, mass of water per mass of dry air, in kg/kg.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI32_HUM_RATIO_FROM_T_WET_BULB(25, 18, 101325)
```

Printed result: `0.010017730295658112`

**Method:** It applies the published wet-bulb equation to the saturated humidity ratio at the wet bulb.

### `SI32_HUM_RATIO_FROM_VAP_PRES`

**In plain words:** Tells you how many kg of water the air holds for each kg of dry air, when you know the vapour pressure. Use it to move from a pressure view to a mass view.

**Call:** `=PSYCHRO.SI32_HUM_RATIO_FROM_VAP_PRES(vap_pres, pressure)`. Unit system: SI (degC, Pa, kg, m, J). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vap_pres` | number (one cell) | Pa | Vapour pressure in Pa | 0 or more. |
| `pressure` | number (one cell) | Pa | Total pressure in Pa | above 0. |

**Result:** One number. Humidity ratio, mass of water per mass of dry air, in kg/kg.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI32_HUM_RATIO_FROM_VAP_PRES(1500, 101325)
```

Printed result: `0.009345529600977898`

**Method:** It uses the ratio of the molar masses of water and dry air.

### `SI32_MOIST_AIR_DENSITY`

**In plain words:** Tells you the mass of 1 m3 of moist air, water included. Use it to turn an air flow in volume into a flow in mass.

**Call:** `=PSYCHRO.SI32_MOIST_AIR_DENSITY(t_dry_bulb, hum_ratio, pressure)`. Unit system: SI (degC, Pa, kg, m, J). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degC | Dry bulb in degC | no stated range (tested -100 to 200). |
| `hum_ratio` | number (one cell) | kg/kg | Humidity ratio in kg/kg | 0 or more; floored at 1e-7. |
| `pressure` | number (one cell) | Pa | Total pressure in Pa | above 0. |

**Result:** One number. Density of moist air (mass of dry air plus water per volume), in kg/m3.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI32_MOIST_AIR_DENSITY(25, 0.01, 101325)
```

Printed result: `1.1768752336502075`

**Method:** It divides the mass of dry air plus water by the volume of the moist air.

### `SI32_MOIST_AIR_ENTHALPY`

**In plain words:** Tells you the heat content of moist air, for each kg of dry air in it. Use it to size heating, cooling and drying.

**Call:** `=PSYCHRO.SI32_MOIST_AIR_ENTHALPY(t_dry_bulb, hum_ratio)`. Unit system: SI (degC, Pa, kg, m, J). This function works in 32-bit (single) precision. Type the formula in a cell. Each input is one number, or one cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number (one cell) | degC | Dry bulb in degC | no stated range (tested -100 to 200). |
| `hum_ratio` | number (one cell) | kg/kg | Humidity ratio in kg/kg | 0 or more; floored at 1e-7. |

**Result:** One number. Enthalpy of moist air per mass of dry air, in J/kg.

**Errors:**

- `#NUM!`: an input is not a finite number, or is outside the limits in the table. Change the input to a value inside its limits.
- `#NUM!`: the inputs do not agree with each other, or the calculation finds no answer. Check the order of the inputs and the units.
- `#VALUE!`: an input has the wrong type, for example text. Put a plain number in the cell.

**Example:** type this in a cell.

```
=PSYCHRO.SI32_MOIST_AIR_ENTHALPY(25, 0.01)
```

Printed result: `50625`

**Method:** It adds the heat of the dry air and the heat of the water vapour.

## Errors

A function shows an error code in the cell when it cannot give an answer.

| Cell shows | Cause | What to do |
|---|---|---|
| `#NUM!` | An input is outside its limits, is not a finite number, or does not agree with the other inputs. | Read the Limits column of the function. Use the right unit. A relative humidity is a fraction: write 0.5, not 50. |
| `#VALUE!` | An input has the wrong type. | Use plain numbers. |

## Number types

Excel keeps numbers as 64-bit values. The functions without `32` in the name use 64-bit values for all work. The functions with `32` in the name use 32-bit values (about 7 digits) and give a 32-bit answer. Use them when you must match 32-bit results of other programs.

## Accuracy

The 64-bit functions follow the published formulas of the library. The 32-bit functions have the lower accuracy of 32-bit numbers. For most work, use the 64-bit functions.

## Release notes

- Version 0.1.0: 144 functions in four sets (IP, SI, IP 32-bit, SI 32-bit). The manifest file and the build tool for the add-in package come in a later step.

## Help

Read the pages of the other languages for the same functions. To report a fault, open an issue at https://github.com/ricemath/ricemath-psychro/issues.

## Technical notes

- The functions are in `excel/src/functions.ts`. The namespace is `PSYCHRO`.
- The library error kinds map to cell error codes in `excel/src/engine.ts`.
- Each function calls the wasm wrapper in `wasm/js/psychro.js`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-psychro/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-psychro/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
