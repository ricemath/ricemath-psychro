# Excel XLL add-in

**Languages:** [Rust](https://github.com/ricemath/ricemath-psychro/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-psychro/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-psychro/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-psychro/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-psychro/blob/main/docs/c-api.md) | [Ada](https://github.com/ricemath/ricemath-psychro/blob/main/docs/ada.md) | [Excel](https://github.com/ricemath/ricemath-psychro/blob/main/docs/excel.md) | [R (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#r) | [Perl (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#perl) | [Java (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#java) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#matlab) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#csharp) | [PHP (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#vb)

The XLL is a native Excel add-in for Windows. It gives Excel the same moist-air functions as the library, as user defined functions (UDFs) named `PSYCHRO.<ID>`. Each UDF calls one function of the C library.

The XLL works in 64-bit Excel for Windows only. It is not signed and it is not published. You build it from this repository.

The [Office.js add-in](excel.md) gives the same names `PSYCHRO.<ID>` and works in the web, on Mac and on Windows. The XLL works on Windows desktop only, needs no web server and is faster on large sheets. Load only one of the two, because the names are the same.

## Install

These are owner steps. Do them once for each computer.

1. Build the XLL (see Build). The file is `target/xll/ricemath_psychro.xll`.
2. Copy the file to a trusted folder.
3. The add-in is never signed (owner decision D55). If you got the file from a download, right-click the file, choose Properties, tick Unblock, and choose OK.
4. In Excel, choose File > Options > Add-ins. In Manage, choose Excel Add-ins, then Go, then Browse. Choose the XLL file.
5. Windows SmartScreen or Excel can show a warning that the add-in is not signed. This is expected. Continue only if you built the file yourself or got it from the owner.

The build has no signing step and no certificate placeholder.

## Quick start

Type this in a cell. The result is a number:

```text
=PSYCHRO.DRY_AIR_ENTHALPY(77)
```

An input that is not valid gives `#NUM!`:

```text
=PSYCHRO.DRY_AIR_DENSITY(77, -1)
```

The section Example shows the printed results of these calls.

## Functions

There are 172 UDFs. The C function of a UDF is `rm_psychro_<name>`. The suffix of `<name>` gives the units: `_ip` is IP, `_si` is SI, `_ip_f32` is IP in single precision, `_si_f32` is SI in single precision. The Excel name has no suffix. It has the prefix `SI_`, `IP32_` or `SI32_` for the SI, IP single and SI single UDFs. The IP UDFs have no prefix.

A UDF that gives seven values (shape B3R7) gives a row of seven cells. Enter it as a dynamic array formula.

| Excel name | Arguments | C function | Units |
|---|---|---|---|
| `PSYCHRO.CALC_FROM_REL_HUM` | t_dry_bulb, rel_hum, pressure | `rm_psychro_calc_from_rel_hum_ip` | IP (inch-pound) |
| `PSYCHRO.CALC_FROM_T_DEW_POINT` | t_dry_bulb, t_dew_point, pressure | `rm_psychro_calc_from_t_dew_point_ip` | IP (inch-pound) |
| `PSYCHRO.CALC_FROM_T_WET_BULB` | t_dry_bulb, t_wet_bulb, pressure | `rm_psychro_calc_from_t_wet_bulb_ip` | IP (inch-pound) |
| `PSYCHRO.DEGREE_OF_SATURATION` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_degree_of_saturation_ip` | IP (inch-pound) |
| `PSYCHRO.DRY_AIR_DENSITY` | t_dry_bulb, pressure | `rm_psychro_dry_air_density_ip` | IP (inch-pound) |
| `PSYCHRO.DRY_AIR_ENTHALPY` | t_dry_bulb | `rm_psychro_dry_air_enthalpy_ip` | IP (inch-pound) |
| `PSYCHRO.DRY_AIR_VOLUME` | t_dry_bulb, pressure | `rm_psychro_dry_air_volume_ip` | IP (inch-pound) |
| `PSYCHRO.HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB` | enthalpy, t_dry_bulb | `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_ip` | IP (inch-pound) |
| `PSYCHRO.HUM_RATIO_FROM_REL_HUM` | t_dry_bulb, rel_hum, pressure | `rm_psychro_hum_ratio_from_rel_hum_ip` | IP (inch-pound) |
| `PSYCHRO.HUM_RATIO_FROM_SPECIFIC_HUM` | specific_hum | `rm_psychro_hum_ratio_from_specific_hum_ip` | IP (inch-pound) |
| `PSYCHRO.HUM_RATIO_FROM_T_DEW_POINT` | t_dew_point, pressure | `rm_psychro_hum_ratio_from_t_dew_point_ip` | IP (inch-pound) |
| `PSYCHRO.HUM_RATIO_FROM_T_WET_BULB` | t_dry_bulb, t_wet_bulb, pressure | `rm_psychro_hum_ratio_from_t_wet_bulb_ip` | IP (inch-pound) |
| `PSYCHRO.HUM_RATIO_FROM_VAP_PRES` | vap_pres, pressure | `rm_psychro_hum_ratio_from_vap_pres_ip` | IP (inch-pound) |
| `PSYCHRO.MOIST_AIR_DENSITY` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_moist_air_density_ip` | IP (inch-pound) |
| `PSYCHRO.MOIST_AIR_ENTHALPY` | t_dry_bulb, hum_ratio | `rm_psychro_moist_air_enthalpy_ip` | IP (inch-pound) |
| `PSYCHRO.MOIST_AIR_VOLUME` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_moist_air_volume_ip` | IP (inch-pound) |
| `PSYCHRO.REL_HUM_FROM_HUM_RATIO` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_rel_hum_from_hum_ratio_ip` | IP (inch-pound) |
| `PSYCHRO.REL_HUM_FROM_T_DEW_POINT` | t_dry_bulb, t_dew_point | `rm_psychro_rel_hum_from_t_dew_point_ip` | IP (inch-pound) |
| `PSYCHRO.REL_HUM_FROM_T_WET_BULB` | t_dry_bulb, t_wet_bulb, pressure | `rm_psychro_rel_hum_from_t_wet_bulb_ip` | IP (inch-pound) |
| `PSYCHRO.REL_HUM_FROM_VAP_PRES` | t_dry_bulb, vap_pres | `rm_psychro_rel_hum_from_vap_pres_ip` | IP (inch-pound) |
| `PSYCHRO.SAT_AIR_ENTHALPY` | t_dry_bulb, pressure | `rm_psychro_sat_air_enthalpy_ip` | IP (inch-pound) |
| `PSYCHRO.SAT_HUM_RATIO` | t_dry_bulb, pressure | `rm_psychro_sat_hum_ratio_ip` | IP (inch-pound) |
| `PSYCHRO.SAT_VAP_PRES` | t_dry_bulb | `rm_psychro_sat_vap_pres_ip` | IP (inch-pound) |
| `PSYCHRO.SEA_LEVEL_PRESSURE` | station_pressure, altitude, t_dry_bulb | `rm_psychro_sea_level_pressure_ip` | IP (inch-pound) |
| `PSYCHRO.SPECIFIC_HUM_FROM_HUM_RATIO` | hum_ratio | `rm_psychro_specific_hum_from_hum_ratio_ip` | IP (inch-pound) |
| `PSYCHRO.STANDARD_ATM_PRESSURE` | altitude | `rm_psychro_standard_atm_pressure_ip` | IP (inch-pound) |
| `PSYCHRO.STANDARD_ATM_TEMPERATURE` | altitude | `rm_psychro_standard_atm_temperature_ip` | IP (inch-pound) |
| `PSYCHRO.STATION_PRESSURE` | sea_level_pressure, altitude, t_dry_bulb | `rm_psychro_station_pressure_ip` | IP (inch-pound) |
| `PSYCHRO.T_DEW_POINT_FROM_HUM_RATIO` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_t_dew_point_from_hum_ratio_ip` | IP (inch-pound) |
| `PSYCHRO.T_DEW_POINT_FROM_REL_HUM` | t_dry_bulb, rel_hum | `rm_psychro_t_dew_point_from_rel_hum_ip` | IP (inch-pound) |
| `PSYCHRO.T_DEW_POINT_FROM_T_WET_BULB` | t_dry_bulb, t_wet_bulb, pressure | `rm_psychro_t_dew_point_from_t_wet_bulb_ip` | IP (inch-pound) |
| `PSYCHRO.T_DEW_POINT_FROM_VAP_PRES` | t_dry_bulb, vap_pres | `rm_psychro_t_dew_point_from_vap_pres_ip` | IP (inch-pound) |
| `PSYCHRO.T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO` | enthalpy, hum_ratio | `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip` | IP (inch-pound) |
| `PSYCHRO.T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO` | volume, hum_ratio, pressure | `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip` | IP (inch-pound) |
| `PSYCHRO.T_FAHRENHEIT_FROM_T_RANKINE` | t_rankine | `rm_psychro_t_fahrenheit_from_t_rankine_ip` | IP (inch-pound) |
| `PSYCHRO.T_RANKINE_FROM_T_FAHRENHEIT` | t_fahrenheit | `rm_psychro_t_rankine_from_t_fahrenheit_ip` | IP (inch-pound) |
| `PSYCHRO.T_WET_BULB_FROM_HUM_RATIO` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_t_wet_bulb_from_hum_ratio_ip` | IP (inch-pound) |
| `PSYCHRO.T_WET_BULB_FROM_REL_HUM` | t_dry_bulb, rel_hum, pressure | `rm_psychro_t_wet_bulb_from_rel_hum_ip` | IP (inch-pound) |
| `PSYCHRO.T_WET_BULB_FROM_T_DEW_POINT` | t_dry_bulb, t_dew_point, pressure | `rm_psychro_t_wet_bulb_from_t_dew_point_ip` | IP (inch-pound) |
| `PSYCHRO.VAP_PRES_FROM_HUM_RATIO` | hum_ratio, pressure | `rm_psychro_vap_pres_from_hum_ratio_ip` | IP (inch-pound) |
| `PSYCHRO.VAP_PRES_FROM_REL_HUM` | t_dry_bulb, rel_hum | `rm_psychro_vap_pres_from_rel_hum_ip` | IP (inch-pound) |
| `PSYCHRO.VAP_PRES_FROM_T_DEW_POINT` | t_dew_point | `rm_psychro_vap_pres_from_t_dew_point_ip` | IP (inch-pound) |
| `PSYCHRO.VAPOR_PRESSURE_DEFICIT` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_vapor_pressure_deficit_ip` | IP (inch-pound) |
| `PSYCHRO.SI_CALC_FROM_REL_HUM` | t_dry_bulb, rel_hum, pressure | `rm_psychro_calc_from_rel_hum_si` | SI |
| `PSYCHRO.SI_CALC_FROM_T_DEW_POINT` | t_dry_bulb, t_dew_point, pressure | `rm_psychro_calc_from_t_dew_point_si` | SI |
| `PSYCHRO.SI_CALC_FROM_T_WET_BULB` | t_dry_bulb, t_wet_bulb, pressure | `rm_psychro_calc_from_t_wet_bulb_si` | SI |
| `PSYCHRO.SI_DEGREE_OF_SATURATION` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_degree_of_saturation_si` | SI |
| `PSYCHRO.SI_DRY_AIR_DENSITY` | t_dry_bulb, pressure | `rm_psychro_dry_air_density_si` | SI |
| `PSYCHRO.SI_DRY_AIR_ENTHALPY` | t_dry_bulb | `rm_psychro_dry_air_enthalpy_si` | SI |
| `PSYCHRO.SI_DRY_AIR_VOLUME` | t_dry_bulb, pressure | `rm_psychro_dry_air_volume_si` | SI |
| `PSYCHRO.SI_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB` | enthalpy, t_dry_bulb | `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_si` | SI |
| `PSYCHRO.SI_HUM_RATIO_FROM_REL_HUM` | t_dry_bulb, rel_hum, pressure | `rm_psychro_hum_ratio_from_rel_hum_si` | SI |
| `PSYCHRO.SI_HUM_RATIO_FROM_SPECIFIC_HUM` | specific_hum | `rm_psychro_hum_ratio_from_specific_hum_si` | SI |
| `PSYCHRO.SI_HUM_RATIO_FROM_T_DEW_POINT` | t_dew_point, pressure | `rm_psychro_hum_ratio_from_t_dew_point_si` | SI |
| `PSYCHRO.SI_HUM_RATIO_FROM_T_WET_BULB` | t_dry_bulb, t_wet_bulb, pressure | `rm_psychro_hum_ratio_from_t_wet_bulb_si` | SI |
| `PSYCHRO.SI_HUM_RATIO_FROM_VAP_PRES` | vap_pres, pressure | `rm_psychro_hum_ratio_from_vap_pres_si` | SI |
| `PSYCHRO.SI_MOIST_AIR_DENSITY` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_moist_air_density_si` | SI |
| `PSYCHRO.SI_MOIST_AIR_ENTHALPY` | t_dry_bulb, hum_ratio | `rm_psychro_moist_air_enthalpy_si` | SI |
| `PSYCHRO.SI_MOIST_AIR_VOLUME` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_moist_air_volume_si` | SI |
| `PSYCHRO.SI_REL_HUM_FROM_HUM_RATIO` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_rel_hum_from_hum_ratio_si` | SI |
| `PSYCHRO.SI_REL_HUM_FROM_T_DEW_POINT` | t_dry_bulb, t_dew_point | `rm_psychro_rel_hum_from_t_dew_point_si` | SI |
| `PSYCHRO.SI_REL_HUM_FROM_T_WET_BULB` | t_dry_bulb, t_wet_bulb, pressure | `rm_psychro_rel_hum_from_t_wet_bulb_si` | SI |
| `PSYCHRO.SI_REL_HUM_FROM_VAP_PRES` | t_dry_bulb, vap_pres | `rm_psychro_rel_hum_from_vap_pres_si` | SI |
| `PSYCHRO.SI_SAT_AIR_ENTHALPY` | t_dry_bulb, pressure | `rm_psychro_sat_air_enthalpy_si` | SI |
| `PSYCHRO.SI_SAT_HUM_RATIO` | t_dry_bulb, pressure | `rm_psychro_sat_hum_ratio_si` | SI |
| `PSYCHRO.SI_SAT_VAP_PRES` | t_dry_bulb | `rm_psychro_sat_vap_pres_si` | SI |
| `PSYCHRO.SI_SEA_LEVEL_PRESSURE` | station_pressure, altitude, t_dry_bulb | `rm_psychro_sea_level_pressure_si` | SI |
| `PSYCHRO.SI_SPECIFIC_HUM_FROM_HUM_RATIO` | hum_ratio | `rm_psychro_specific_hum_from_hum_ratio_si` | SI |
| `PSYCHRO.SI_STANDARD_ATM_PRESSURE` | altitude | `rm_psychro_standard_atm_pressure_si` | SI |
| `PSYCHRO.SI_STANDARD_ATM_TEMPERATURE` | altitude | `rm_psychro_standard_atm_temperature_si` | SI |
| `PSYCHRO.SI_STATION_PRESSURE` | sea_level_pressure, altitude, t_dry_bulb | `rm_psychro_station_pressure_si` | SI |
| `PSYCHRO.SI_T_CELSIUS_FROM_T_KELVIN` | t_kelvin | `rm_psychro_t_celsius_from_t_kelvin_si` | SI |
| `PSYCHRO.SI_T_DEW_POINT_FROM_HUM_RATIO` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_t_dew_point_from_hum_ratio_si` | SI |
| `PSYCHRO.SI_T_DEW_POINT_FROM_REL_HUM` | t_dry_bulb, rel_hum | `rm_psychro_t_dew_point_from_rel_hum_si` | SI |
| `PSYCHRO.SI_T_DEW_POINT_FROM_T_WET_BULB` | t_dry_bulb, t_wet_bulb, pressure | `rm_psychro_t_dew_point_from_t_wet_bulb_si` | SI |
| `PSYCHRO.SI_T_DEW_POINT_FROM_VAP_PRES` | t_dry_bulb, vap_pres | `rm_psychro_t_dew_point_from_vap_pres_si` | SI |
| `PSYCHRO.SI_T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO` | enthalpy, hum_ratio | `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si` | SI |
| `PSYCHRO.SI_T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO` | volume, hum_ratio, pressure | `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_si` | SI |
| `PSYCHRO.SI_T_KELVIN_FROM_T_CELSIUS` | t_celsius | `rm_psychro_t_kelvin_from_t_celsius_si` | SI |
| `PSYCHRO.SI_T_WET_BULB_FROM_HUM_RATIO` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_t_wet_bulb_from_hum_ratio_si` | SI |
| `PSYCHRO.SI_T_WET_BULB_FROM_REL_HUM` | t_dry_bulb, rel_hum, pressure | `rm_psychro_t_wet_bulb_from_rel_hum_si` | SI |
| `PSYCHRO.SI_T_WET_BULB_FROM_T_DEW_POINT` | t_dry_bulb, t_dew_point, pressure | `rm_psychro_t_wet_bulb_from_t_dew_point_si` | SI |
| `PSYCHRO.SI_VAP_PRES_FROM_HUM_RATIO` | hum_ratio, pressure | `rm_psychro_vap_pres_from_hum_ratio_si` | SI |
| `PSYCHRO.SI_VAP_PRES_FROM_REL_HUM` | t_dry_bulb, rel_hum | `rm_psychro_vap_pres_from_rel_hum_si` | SI |
| `PSYCHRO.SI_VAP_PRES_FROM_T_DEW_POINT` | t_dew_point | `rm_psychro_vap_pres_from_t_dew_point_si` | SI |
| `PSYCHRO.SI_VAPOR_PRESSURE_DEFICIT` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_vapor_pressure_deficit_si` | SI |
| `PSYCHRO.IP32_CALC_FROM_REL_HUM` | t_dry_bulb, rel_hum, pressure | `rm_psychro_calc_from_rel_hum_ip_f32` | IP, single precision |
| `PSYCHRO.IP32_CALC_FROM_T_DEW_POINT` | t_dry_bulb, t_dew_point, pressure | `rm_psychro_calc_from_t_dew_point_ip_f32` | IP, single precision |
| `PSYCHRO.IP32_CALC_FROM_T_WET_BULB` | t_dry_bulb, t_wet_bulb, pressure | `rm_psychro_calc_from_t_wet_bulb_ip_f32` | IP, single precision |
| `PSYCHRO.IP32_DEGREE_OF_SATURATION` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_degree_of_saturation_ip_f32` | IP, single precision |
| `PSYCHRO.IP32_DRY_AIR_DENSITY` | t_dry_bulb, pressure | `rm_psychro_dry_air_density_ip_f32` | IP, single precision |
| `PSYCHRO.IP32_DRY_AIR_ENTHALPY` | t_dry_bulb | `rm_psychro_dry_air_enthalpy_ip_f32` | IP, single precision |
| `PSYCHRO.IP32_DRY_AIR_VOLUME` | t_dry_bulb, pressure | `rm_psychro_dry_air_volume_ip_f32` | IP, single precision |
| `PSYCHRO.IP32_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB` | enthalpy, t_dry_bulb | `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_ip_f32` | IP, single precision |
| `PSYCHRO.IP32_HUM_RATIO_FROM_REL_HUM` | t_dry_bulb, rel_hum, pressure | `rm_psychro_hum_ratio_from_rel_hum_ip_f32` | IP, single precision |
| `PSYCHRO.IP32_HUM_RATIO_FROM_SPECIFIC_HUM` | specific_hum | `rm_psychro_hum_ratio_from_specific_hum_ip_f32` | IP, single precision |
| `PSYCHRO.IP32_HUM_RATIO_FROM_T_DEW_POINT` | t_dew_point, pressure | `rm_psychro_hum_ratio_from_t_dew_point_ip_f32` | IP, single precision |
| `PSYCHRO.IP32_HUM_RATIO_FROM_T_WET_BULB` | t_dry_bulb, t_wet_bulb, pressure | `rm_psychro_hum_ratio_from_t_wet_bulb_ip_f32` | IP, single precision |
| `PSYCHRO.IP32_HUM_RATIO_FROM_VAP_PRES` | vap_pres, pressure | `rm_psychro_hum_ratio_from_vap_pres_ip_f32` | IP, single precision |
| `PSYCHRO.IP32_MOIST_AIR_DENSITY` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_moist_air_density_ip_f32` | IP, single precision |
| `PSYCHRO.IP32_MOIST_AIR_ENTHALPY` | t_dry_bulb, hum_ratio | `rm_psychro_moist_air_enthalpy_ip_f32` | IP, single precision |
| `PSYCHRO.IP32_MOIST_AIR_VOLUME` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_moist_air_volume_ip_f32` | IP, single precision |
| `PSYCHRO.IP32_REL_HUM_FROM_HUM_RATIO` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_rel_hum_from_hum_ratio_ip_f32` | IP, single precision |
| `PSYCHRO.IP32_REL_HUM_FROM_T_DEW_POINT` | t_dry_bulb, t_dew_point | `rm_psychro_rel_hum_from_t_dew_point_ip_f32` | IP, single precision |
| `PSYCHRO.IP32_REL_HUM_FROM_T_WET_BULB` | t_dry_bulb, t_wet_bulb, pressure | `rm_psychro_rel_hum_from_t_wet_bulb_ip_f32` | IP, single precision |
| `PSYCHRO.IP32_REL_HUM_FROM_VAP_PRES` | t_dry_bulb, vap_pres | `rm_psychro_rel_hum_from_vap_pres_ip_f32` | IP, single precision |
| `PSYCHRO.IP32_SAT_AIR_ENTHALPY` | t_dry_bulb, pressure | `rm_psychro_sat_air_enthalpy_ip_f32` | IP, single precision |
| `PSYCHRO.IP32_SAT_HUM_RATIO` | t_dry_bulb, pressure | `rm_psychro_sat_hum_ratio_ip_f32` | IP, single precision |
| `PSYCHRO.IP32_SAT_VAP_PRES` | t_dry_bulb | `rm_psychro_sat_vap_pres_ip_f32` | IP, single precision |
| `PSYCHRO.IP32_SEA_LEVEL_PRESSURE` | station_pressure, altitude, t_dry_bulb | `rm_psychro_sea_level_pressure_ip_f32` | IP, single precision |
| `PSYCHRO.IP32_SPECIFIC_HUM_FROM_HUM_RATIO` | hum_ratio | `rm_psychro_specific_hum_from_hum_ratio_ip_f32` | IP, single precision |
| `PSYCHRO.IP32_STANDARD_ATM_PRESSURE` | altitude | `rm_psychro_standard_atm_pressure_ip_f32` | IP, single precision |
| `PSYCHRO.IP32_STANDARD_ATM_TEMPERATURE` | altitude | `rm_psychro_standard_atm_temperature_ip_f32` | IP, single precision |
| `PSYCHRO.IP32_STATION_PRESSURE` | sea_level_pressure, altitude, t_dry_bulb | `rm_psychro_station_pressure_ip_f32` | IP, single precision |
| `PSYCHRO.IP32_T_DEW_POINT_FROM_HUM_RATIO` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_t_dew_point_from_hum_ratio_ip_f32` | IP, single precision |
| `PSYCHRO.IP32_T_DEW_POINT_FROM_REL_HUM` | t_dry_bulb, rel_hum | `rm_psychro_t_dew_point_from_rel_hum_ip_f32` | IP, single precision |
| `PSYCHRO.IP32_T_DEW_POINT_FROM_T_WET_BULB` | t_dry_bulb, t_wet_bulb, pressure | `rm_psychro_t_dew_point_from_t_wet_bulb_ip_f32` | IP, single precision |
| `PSYCHRO.IP32_T_DEW_POINT_FROM_VAP_PRES` | t_dry_bulb, vap_pres | `rm_psychro_t_dew_point_from_vap_pres_ip_f32` | IP, single precision |
| `PSYCHRO.IP32_T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO` | enthalpy, hum_ratio | `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_f32` | IP, single precision |
| `PSYCHRO.IP32_T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO` | volume, hum_ratio, pressure | `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip_f32` | IP, single precision |
| `PSYCHRO.IP32_T_FAHRENHEIT_FROM_T_RANKINE` | t_rankine | `rm_psychro_t_fahrenheit_from_t_rankine_ip_f32` | IP, single precision |
| `PSYCHRO.IP32_T_RANKINE_FROM_T_FAHRENHEIT` | t_fahrenheit | `rm_psychro_t_rankine_from_t_fahrenheit_ip_f32` | IP, single precision |
| `PSYCHRO.IP32_T_WET_BULB_FROM_HUM_RATIO` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_t_wet_bulb_from_hum_ratio_ip_f32` | IP, single precision |
| `PSYCHRO.IP32_T_WET_BULB_FROM_REL_HUM` | t_dry_bulb, rel_hum, pressure | `rm_psychro_t_wet_bulb_from_rel_hum_ip_f32` | IP, single precision |
| `PSYCHRO.IP32_T_WET_BULB_FROM_T_DEW_POINT` | t_dry_bulb, t_dew_point, pressure | `rm_psychro_t_wet_bulb_from_t_dew_point_ip_f32` | IP, single precision |
| `PSYCHRO.IP32_VAP_PRES_FROM_HUM_RATIO` | hum_ratio, pressure | `rm_psychro_vap_pres_from_hum_ratio_ip_f32` | IP, single precision |
| `PSYCHRO.IP32_VAP_PRES_FROM_REL_HUM` | t_dry_bulb, rel_hum | `rm_psychro_vap_pres_from_rel_hum_ip_f32` | IP, single precision |
| `PSYCHRO.IP32_VAP_PRES_FROM_T_DEW_POINT` | t_dew_point | `rm_psychro_vap_pres_from_t_dew_point_ip_f32` | IP, single precision |
| `PSYCHRO.IP32_VAPOR_PRESSURE_DEFICIT` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_vapor_pressure_deficit_ip_f32` | IP, single precision |
| `PSYCHRO.SI32_CALC_FROM_REL_HUM` | t_dry_bulb, rel_hum, pressure | `rm_psychro_calc_from_rel_hum_si_f32` | SI, single precision |
| `PSYCHRO.SI32_CALC_FROM_T_DEW_POINT` | t_dry_bulb, t_dew_point, pressure | `rm_psychro_calc_from_t_dew_point_si_f32` | SI, single precision |
| `PSYCHRO.SI32_CALC_FROM_T_WET_BULB` | t_dry_bulb, t_wet_bulb, pressure | `rm_psychro_calc_from_t_wet_bulb_si_f32` | SI, single precision |
| `PSYCHRO.SI32_DEGREE_OF_SATURATION` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_degree_of_saturation_si_f32` | SI, single precision |
| `PSYCHRO.SI32_DRY_AIR_DENSITY` | t_dry_bulb, pressure | `rm_psychro_dry_air_density_si_f32` | SI, single precision |
| `PSYCHRO.SI32_DRY_AIR_ENTHALPY` | t_dry_bulb | `rm_psychro_dry_air_enthalpy_si_f32` | SI, single precision |
| `PSYCHRO.SI32_DRY_AIR_VOLUME` | t_dry_bulb, pressure | `rm_psychro_dry_air_volume_si_f32` | SI, single precision |
| `PSYCHRO.SI32_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB` | enthalpy, t_dry_bulb | `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_si_f32` | SI, single precision |
| `PSYCHRO.SI32_HUM_RATIO_FROM_REL_HUM` | t_dry_bulb, rel_hum, pressure | `rm_psychro_hum_ratio_from_rel_hum_si_f32` | SI, single precision |
| `PSYCHRO.SI32_HUM_RATIO_FROM_SPECIFIC_HUM` | specific_hum | `rm_psychro_hum_ratio_from_specific_hum_si_f32` | SI, single precision |
| `PSYCHRO.SI32_HUM_RATIO_FROM_T_DEW_POINT` | t_dew_point, pressure | `rm_psychro_hum_ratio_from_t_dew_point_si_f32` | SI, single precision |
| `PSYCHRO.SI32_HUM_RATIO_FROM_T_WET_BULB` | t_dry_bulb, t_wet_bulb, pressure | `rm_psychro_hum_ratio_from_t_wet_bulb_si_f32` | SI, single precision |
| `PSYCHRO.SI32_HUM_RATIO_FROM_VAP_PRES` | vap_pres, pressure | `rm_psychro_hum_ratio_from_vap_pres_si_f32` | SI, single precision |
| `PSYCHRO.SI32_MOIST_AIR_DENSITY` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_moist_air_density_si_f32` | SI, single precision |
| `PSYCHRO.SI32_MOIST_AIR_ENTHALPY` | t_dry_bulb, hum_ratio | `rm_psychro_moist_air_enthalpy_si_f32` | SI, single precision |
| `PSYCHRO.SI32_MOIST_AIR_VOLUME` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_moist_air_volume_si_f32` | SI, single precision |
| `PSYCHRO.SI32_REL_HUM_FROM_HUM_RATIO` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_rel_hum_from_hum_ratio_si_f32` | SI, single precision |
| `PSYCHRO.SI32_REL_HUM_FROM_T_DEW_POINT` | t_dry_bulb, t_dew_point | `rm_psychro_rel_hum_from_t_dew_point_si_f32` | SI, single precision |
| `PSYCHRO.SI32_REL_HUM_FROM_T_WET_BULB` | t_dry_bulb, t_wet_bulb, pressure | `rm_psychro_rel_hum_from_t_wet_bulb_si_f32` | SI, single precision |
| `PSYCHRO.SI32_REL_HUM_FROM_VAP_PRES` | t_dry_bulb, vap_pres | `rm_psychro_rel_hum_from_vap_pres_si_f32` | SI, single precision |
| `PSYCHRO.SI32_SAT_AIR_ENTHALPY` | t_dry_bulb, pressure | `rm_psychro_sat_air_enthalpy_si_f32` | SI, single precision |
| `PSYCHRO.SI32_SAT_HUM_RATIO` | t_dry_bulb, pressure | `rm_psychro_sat_hum_ratio_si_f32` | SI, single precision |
| `PSYCHRO.SI32_SAT_VAP_PRES` | t_dry_bulb | `rm_psychro_sat_vap_pres_si_f32` | SI, single precision |
| `PSYCHRO.SI32_SEA_LEVEL_PRESSURE` | station_pressure, altitude, t_dry_bulb | `rm_psychro_sea_level_pressure_si_f32` | SI, single precision |
| `PSYCHRO.SI32_SPECIFIC_HUM_FROM_HUM_RATIO` | hum_ratio | `rm_psychro_specific_hum_from_hum_ratio_si_f32` | SI, single precision |
| `PSYCHRO.SI32_STANDARD_ATM_PRESSURE` | altitude | `rm_psychro_standard_atm_pressure_si_f32` | SI, single precision |
| `PSYCHRO.SI32_STANDARD_ATM_TEMPERATURE` | altitude | `rm_psychro_standard_atm_temperature_si_f32` | SI, single precision |
| `PSYCHRO.SI32_STATION_PRESSURE` | sea_level_pressure, altitude, t_dry_bulb | `rm_psychro_station_pressure_si_f32` | SI, single precision |
| `PSYCHRO.SI32_T_CELSIUS_FROM_T_KELVIN` | t_kelvin | `rm_psychro_t_celsius_from_t_kelvin_si_f32` | SI, single precision |
| `PSYCHRO.SI32_T_DEW_POINT_FROM_HUM_RATIO` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_t_dew_point_from_hum_ratio_si_f32` | SI, single precision |
| `PSYCHRO.SI32_T_DEW_POINT_FROM_REL_HUM` | t_dry_bulb, rel_hum | `rm_psychro_t_dew_point_from_rel_hum_si_f32` | SI, single precision |
| `PSYCHRO.SI32_T_DEW_POINT_FROM_T_WET_BULB` | t_dry_bulb, t_wet_bulb, pressure | `rm_psychro_t_dew_point_from_t_wet_bulb_si_f32` | SI, single precision |
| `PSYCHRO.SI32_T_DEW_POINT_FROM_VAP_PRES` | t_dry_bulb, vap_pres | `rm_psychro_t_dew_point_from_vap_pres_si_f32` | SI, single precision |
| `PSYCHRO.SI32_T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO` | enthalpy, hum_ratio | `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_f32` | SI, single precision |
| `PSYCHRO.SI32_T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO` | volume, hum_ratio, pressure | `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_si_f32` | SI, single precision |
| `PSYCHRO.SI32_T_KELVIN_FROM_T_CELSIUS` | t_celsius | `rm_psychro_t_kelvin_from_t_celsius_si_f32` | SI, single precision |
| `PSYCHRO.SI32_T_WET_BULB_FROM_HUM_RATIO` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_t_wet_bulb_from_hum_ratio_si_f32` | SI, single precision |
| `PSYCHRO.SI32_T_WET_BULB_FROM_REL_HUM` | t_dry_bulb, rel_hum, pressure | `rm_psychro_t_wet_bulb_from_rel_hum_si_f32` | SI, single precision |
| `PSYCHRO.SI32_T_WET_BULB_FROM_T_DEW_POINT` | t_dry_bulb, t_dew_point, pressure | `rm_psychro_t_wet_bulb_from_t_dew_point_si_f32` | SI, single precision |
| `PSYCHRO.SI32_VAP_PRES_FROM_HUM_RATIO` | hum_ratio, pressure | `rm_psychro_vap_pres_from_hum_ratio_si_f32` | SI, single precision |
| `PSYCHRO.SI32_VAP_PRES_FROM_REL_HUM` | t_dry_bulb, rel_hum | `rm_psychro_vap_pres_from_rel_hum_si_f32` | SI, single precision |
| `PSYCHRO.SI32_VAP_PRES_FROM_T_DEW_POINT` | t_dew_point | `rm_psychro_vap_pres_from_t_dew_point_si_f32` | SI, single precision |
| `PSYCHRO.SI32_VAPOR_PRESSURE_DEFICIT` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_vapor_pressure_deficit_si_f32` | SI, single precision |

### `calc_from_rel_hum`

**In plain words:** Gives you the whole moist-air state in one call, when you know the temperature, the relative humidity and the pressure. Use it when you need many properties at once.

**Call:**

- `=PSYCHRO.CALC_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)` (IP (inch-pound))
- `=PSYCHRO.SI_CALC_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)` (SI)
- `=PSYCHRO.IP32_CALC_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)` (IP, single precision)
- `=PSYCHRO.SI32_CALC_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)` (SI, single precision)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | IP and SI | IP: Dry-bulb temperature in degF, -148 to 392. SI: Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `rel_hum` | number | IP and SI | IP: Relative humidity fraction, 0 to 1. SI: Relative humidity fraction, 0 to 1. | see Meaning |
| `pressure` | number | IP and SI | IP: Total pressure in psi, above 0. SI: Total pressure in Pa, above 0. | see Meaning |

**Result:** a row of 7 numbers

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `#NUM!` | The library rejects an input value. | Give a value inside the limits in the table. |

**Example:** `=PSYCHRO.CALC_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)` with valid numbers gives the result in the cells. The section Example shows printed results of three UDFs.

**Method:** each UDF calls the C function `rm_psychro_calc_from_rel_hum_ip` (or the suffix form of it) and gives its result.

### `calc_from_t_dew_point`

**In plain words:** Gives you the whole moist-air state in one call, when you know the temperature, the dew point and the pressure. Use it when you need many properties at once.

**Call:**

- `=PSYCHRO.CALC_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)` (IP (inch-pound))
- `=PSYCHRO.SI_CALC_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)` (SI)
- `=PSYCHRO.IP32_CALC_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)` (IP, single precision)
- `=PSYCHRO.SI32_CALC_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)` (SI, single precision)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | IP and SI | IP: Dry-bulb temperature in degF, -148 to 392. SI: Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `t_dew_point` | number | IP and SI | IP: Dew-point temperature in degF, -148 to 392, at most the dry bulb. SI: Dew-point temperature in degC, at most the dry bulb. | see Meaning |
| `pressure` | number | IP and SI | IP: Total pressure in psi, above 0. SI: Total pressure in Pa, above 0. | see Meaning |

**Result:** a row of 7 numbers

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `#NUM!` | The library rejects an input value. | Give a value inside the limits in the table. |

**Example:** `=PSYCHRO.CALC_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)` with valid numbers gives the result in the cells. The section Example shows printed results of three UDFs.

**Method:** each UDF calls the C function `rm_psychro_calc_from_t_dew_point_ip` (or the suffix form of it) and gives its result.

### `calc_from_t_wet_bulb`

**In plain words:** Gives you the whole moist-air state in one call, when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you need many properties at once.

**Call:**

- `=PSYCHRO.CALC_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)` (IP (inch-pound))
- `=PSYCHRO.SI_CALC_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)` (SI)
- `=PSYCHRO.IP32_CALC_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)` (IP, single precision)
- `=PSYCHRO.SI32_CALC_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)` (SI, single precision)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | IP and SI | IP: Dry-bulb temperature in degF, -148 to 392. SI: Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `t_wet_bulb` | number | IP and SI | IP: Wet-bulb temperature in degF, -148 to 392, at most the dry bulb. SI: Wet-bulb temperature in degC, at most the dry bulb. | see Meaning |
| `pressure` | number | IP and SI | IP: Total pressure in psi, above 0. SI: Total pressure in Pa, above 0. | see Meaning |

**Result:** a row of 7 numbers

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `#NUM!` | The library rejects an input value. | Give a value inside the limits in the table. |

**Example:** `=PSYCHRO.CALC_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)` with valid numbers gives the result in the cells. The section Example shows printed results of three UDFs.

**Method:** each UDF calls the C function `rm_psychro_calc_from_t_wet_bulb_ip` (or the suffix form of it) and gives its result.

### `degree_of_saturation`

**In plain words:** Tells you how full of water the air is, compared with full air at the same temperature and pressure. The answer is 0 for dry air and 1 for full air.

**Call:**

- `=PSYCHRO.DEGREE_OF_SATURATION(t_dry_bulb, hum_ratio, pressure)` (IP (inch-pound))
- `=PSYCHRO.SI_DEGREE_OF_SATURATION(t_dry_bulb, hum_ratio, pressure)` (SI)
- `=PSYCHRO.IP32_DEGREE_OF_SATURATION(t_dry_bulb, hum_ratio, pressure)` (IP, single precision)
- `=PSYCHRO.SI32_DEGREE_OF_SATURATION(t_dry_bulb, hum_ratio, pressure)` (SI, single precision)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | IP and SI | IP: Dry-bulb temperature in degF, -148 to 392. SI: Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `hum_ratio` | number | IP and SI | IP: Humidity ratio in lb/lb, 0 or more; floored at 1e-7. SI: Humidity ratio in kg/kg, 0 or more. | see Meaning |
| `pressure` | number | IP and SI | IP: Total pressure in psi, above 0. SI: Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `#NUM!` | The library rejects an input value. | Give a value inside the limits in the table. |

**Example:** `=PSYCHRO.DEGREE_OF_SATURATION(t_dry_bulb, hum_ratio, pressure)` with valid numbers gives the result in the cells. The section Example shows printed results of three UDFs.

**Method:** each UDF calls the C function `rm_psychro_degree_of_saturation_ip` (or the suffix form of it) and gives its result.

### `dry_air_density`

**In plain words:** Tells you the mass of 1 m3 of dry air, at a temperature and a pressure. Use it to turn an air flow in volume into a flow in mass.

**Call:**

- `=PSYCHRO.DRY_AIR_DENSITY(t_dry_bulb, pressure)` (IP (inch-pound))
- `=PSYCHRO.SI_DRY_AIR_DENSITY(t_dry_bulb, pressure)` (SI)
- `=PSYCHRO.IP32_DRY_AIR_DENSITY(t_dry_bulb, pressure)` (IP, single precision)
- `=PSYCHRO.SI32_DRY_AIR_DENSITY(t_dry_bulb, pressure)` (SI, single precision)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | IP and SI | IP: Dry-bulb temperature in degF. SI: Dry-bulb temperature in degC. | see Meaning |
| `pressure` | number | IP and SI | IP: Total pressure in psi, above 0. SI: Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `#NUM!` | The library rejects an input value. | Give a value inside the limits in the table. |

**Example:** `=PSYCHRO.DRY_AIR_DENSITY(t_dry_bulb, pressure)` with valid numbers gives the result in the cells. The section Example shows printed results of three UDFs.

**Method:** each UDF calls the C function `rm_psychro_dry_air_density_ip` (or the suffix form of it) and gives its result.

### `dry_air_enthalpy`

**In plain words:** Tells you the heat content of 1 kg of dry air at a temperature. Use it to size heating or cooling.

**Call:**

- `=PSYCHRO.DRY_AIR_ENTHALPY(t_dry_bulb)` (IP (inch-pound))
- `=PSYCHRO.SI_DRY_AIR_ENTHALPY(t_dry_bulb)` (SI)
- `=PSYCHRO.IP32_DRY_AIR_ENTHALPY(t_dry_bulb)` (IP, single precision)
- `=PSYCHRO.SI32_DRY_AIR_ENTHALPY(t_dry_bulb)` (SI, single precision)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | IP and SI | IP: Dry-bulb temperature in degF. SI: Dry-bulb temperature in degC. | see Meaning |

**Result:** one number

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `#NUM!` | The library rejects an input value. | Give a value inside the limits in the table. |

**Example:** `=PSYCHRO.DRY_AIR_ENTHALPY(t_dry_bulb)` with valid numbers gives the result in the cells. The section Example shows printed results of three UDFs.

**Method:** each UDF calls the C function `rm_psychro_dry_air_enthalpy_ip` (or the suffix form of it) and gives its result.

### `dry_air_volume`

**In plain words:** Tells you how much space 1 kg of dry air takes, at a temperature and a pressure. Use it to size fans and ducts.

**Call:**

- `=PSYCHRO.DRY_AIR_VOLUME(t_dry_bulb, pressure)` (IP (inch-pound))
- `=PSYCHRO.SI_DRY_AIR_VOLUME(t_dry_bulb, pressure)` (SI)
- `=PSYCHRO.IP32_DRY_AIR_VOLUME(t_dry_bulb, pressure)` (IP, single precision)
- `=PSYCHRO.SI32_DRY_AIR_VOLUME(t_dry_bulb, pressure)` (SI, single precision)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | IP and SI | IP: Dry-bulb temperature in degF. SI: Dry-bulb temperature in degC. | see Meaning |
| `pressure` | number | IP and SI | IP: Total pressure in psi, above 0. SI: Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `#NUM!` | The library rejects an input value. | Give a value inside the limits in the table. |

**Example:** `=PSYCHRO.DRY_AIR_VOLUME(t_dry_bulb, pressure)` with valid numbers gives the result in the cells. The section Example shows printed results of three UDFs.

**Method:** each UDF calls the C function `rm_psychro_dry_air_volume_ip` (or the suffix form of it) and gives its result.

### `hum_ratio_from_enthalpy_and_t_dry_bulb`

**In plain words:** Tells you the humidity ratio when you know the heat content and the air temperature. Use it to undo a moist-air enthalpy calculation.

**Call:**

- `=PSYCHRO.HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB(enthalpy, t_dry_bulb)` (IP (inch-pound))
- `=PSYCHRO.SI_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB(enthalpy, t_dry_bulb)` (SI)
- `=PSYCHRO.IP32_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB(enthalpy, t_dry_bulb)` (IP, single precision)
- `=PSYCHRO.SI32_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB(enthalpy, t_dry_bulb)` (SI, single precision)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `enthalpy` | number | IP and SI | IP: Enthalpy in Btu/lb. SI: Enthalpy in J/kg. | see Meaning |
| `t_dry_bulb` | number | IP and SI | IP: Dry-bulb temperature in degF. SI: Dry-bulb temperature in degC. | see Meaning |

**Result:** one number

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `#NUM!` | The library rejects an input value. | Give a value inside the limits in the table. |

**Example:** `=PSYCHRO.HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB(enthalpy, t_dry_bulb)` with valid numbers gives the result in the cells. The section Example shows printed results of three UDFs.

**Method:** each UDF calls the C function `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_ip` (or the suffix form of it) and gives its result.

### `hum_ratio_from_rel_hum`

**In plain words:** Tells you how many kg of water the air holds for each kg of dry air, when you know the temperature, the relative humidity and the pressure. Use it when a sensor gives relative humidity.

**Call:**

- `=PSYCHRO.HUM_RATIO_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)` (IP (inch-pound))
- `=PSYCHRO.SI_HUM_RATIO_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)` (SI)
- `=PSYCHRO.IP32_HUM_RATIO_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)` (IP, single precision)
- `=PSYCHRO.SI32_HUM_RATIO_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)` (SI, single precision)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | IP and SI | IP: Dry-bulb temperature in degF, -148 to 392. SI: Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `rel_hum` | number | IP and SI | IP: Relative humidity fraction, 0 to 1. SI: Relative humidity fraction, 0 to 1. | see Meaning |
| `pressure` | number | IP and SI | IP: Total pressure in psi, above 0. SI: Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `#NUM!` | The library rejects an input value. | Give a value inside the limits in the table. |

**Example:** `=PSYCHRO.HUM_RATIO_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)` with valid numbers gives the result in the cells. The section Example shows printed results of three UDFs.

**Method:** each UDF calls the C function `rm_psychro_hum_ratio_from_rel_hum_ip` (or the suffix form of it) and gives its result.

### `hum_ratio_from_specific_hum`

**In plain words:** Changes a specific humidity into a humidity ratio. Use it when your data counts water per kg of moist air.

**Call:**

- `=PSYCHRO.HUM_RATIO_FROM_SPECIFIC_HUM(specific_hum)` (IP (inch-pound))
- `=PSYCHRO.SI_HUM_RATIO_FROM_SPECIFIC_HUM(specific_hum)` (SI)
- `=PSYCHRO.IP32_HUM_RATIO_FROM_SPECIFIC_HUM(specific_hum)` (IP, single precision)
- `=PSYCHRO.SI32_HUM_RATIO_FROM_SPECIFIC_HUM(specific_hum)` (SI, single precision)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `specific_hum` | number | IP and SI | IP: Specific humidity in lb/lb, 0 to below 1. SI: Specific humidity in kg/kg, 0 to below 1. | see Meaning |

**Result:** one number

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `#NUM!` | The library rejects an input value. | Give a value inside the limits in the table. |

**Example:** `=PSYCHRO.HUM_RATIO_FROM_SPECIFIC_HUM(specific_hum)` with valid numbers gives the result in the cells. The section Example shows printed results of three UDFs.

**Method:** each UDF calls the C function `rm_psychro_hum_ratio_from_specific_hum_ip` (or the suffix form of it) and gives its result.

### `hum_ratio_from_t_dew_point`

**In plain words:** Tells you the humidity ratio of the air when you know its dew point and the pressure. Use it when a dew-point sensor is your source.

**Call:**

- `=PSYCHRO.HUM_RATIO_FROM_T_DEW_POINT(t_dew_point, pressure)` (IP (inch-pound))
- `=PSYCHRO.SI_HUM_RATIO_FROM_T_DEW_POINT(t_dew_point, pressure)` (SI)
- `=PSYCHRO.IP32_HUM_RATIO_FROM_T_DEW_POINT(t_dew_point, pressure)` (IP, single precision)
- `=PSYCHRO.SI32_HUM_RATIO_FROM_T_DEW_POINT(t_dew_point, pressure)` (SI, single precision)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dew_point` | number | IP and SI | IP: Dew-point temperature in degF, -148 to 392. SI: Dew-point temperature in degC, -100 to 200. | see Meaning |
| `pressure` | number | IP and SI | IP: Total pressure in psi, above 0. SI: Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `#NUM!` | The library rejects an input value. | Give a value inside the limits in the table. |

**Example:** `=PSYCHRO.HUM_RATIO_FROM_T_DEW_POINT(t_dew_point, pressure)` with valid numbers gives the result in the cells. The section Example shows printed results of three UDFs.

**Method:** each UDF calls the C function `rm_psychro_hum_ratio_from_t_dew_point_ip` (or the suffix form of it) and gives its result.

### `hum_ratio_from_t_wet_bulb`

**In plain words:** Tells you the humidity ratio when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

**Call:**

- `=PSYCHRO.HUM_RATIO_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)` (IP (inch-pound))
- `=PSYCHRO.SI_HUM_RATIO_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)` (SI)
- `=PSYCHRO.IP32_HUM_RATIO_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)` (IP, single precision)
- `=PSYCHRO.SI32_HUM_RATIO_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)` (SI, single precision)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | IP and SI | IP: Dry-bulb temperature in degF, -148 to 392. SI: Dry-bulb temperature in degC. | see Meaning |
| `t_wet_bulb` | number | IP and SI | IP: Wet-bulb temperature in degF, at most the dry bulb. SI: Wet-bulb temperature in degC, at most the dry bulb. | see Meaning |
| `pressure` | number | IP and SI | IP: Total pressure in psi, above 0. SI: Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `#NUM!` | The library rejects an input value. | Give a value inside the limits in the table. |

**Example:** `=PSYCHRO.HUM_RATIO_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)` with valid numbers gives the result in the cells. The section Example shows printed results of three UDFs.

**Method:** each UDF calls the C function `rm_psychro_hum_ratio_from_t_wet_bulb_ip` (or the suffix form of it) and gives its result.

### `hum_ratio_from_vap_pres`

**In plain words:** Tells you how many kg of water the air holds for each kg of dry air, when you know the vapour pressure. Use it to move from a pressure view to a mass view.

**Call:**

- `=PSYCHRO.HUM_RATIO_FROM_VAP_PRES(vap_pres, pressure)` (IP (inch-pound))
- `=PSYCHRO.SI_HUM_RATIO_FROM_VAP_PRES(vap_pres, pressure)` (SI)
- `=PSYCHRO.IP32_HUM_RATIO_FROM_VAP_PRES(vap_pres, pressure)` (IP, single precision)
- `=PSYCHRO.SI32_HUM_RATIO_FROM_VAP_PRES(vap_pres, pressure)` (SI, single precision)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vap_pres` | number | IP and SI | IP: Vapour pressure in psi, 0 or more. SI: Vapour pressure in Pa, 0 or more. | see Meaning |
| `pressure` | number | IP and SI | IP: Total pressure in psi, above the vapour pressure. SI: Total pressure in Pa, above the vapour pressure. | see Meaning |

**Result:** one number

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `#NUM!` | The library rejects an input value. | Give a value inside the limits in the table. |

**Example:** `=PSYCHRO.HUM_RATIO_FROM_VAP_PRES(vap_pres, pressure)` with valid numbers gives the result in the cells. The section Example shows printed results of three UDFs.

**Method:** each UDF calls the C function `rm_psychro_hum_ratio_from_vap_pres_ip` (or the suffix form of it) and gives its result.

### `moist_air_density`

**In plain words:** Tells you the mass of 1 m3 of moist air, water included. Use it to turn an air flow in volume into a flow in mass.

**Call:**

- `=PSYCHRO.MOIST_AIR_DENSITY(t_dry_bulb, hum_ratio, pressure)` (IP (inch-pound))
- `=PSYCHRO.SI_MOIST_AIR_DENSITY(t_dry_bulb, hum_ratio, pressure)` (SI)
- `=PSYCHRO.IP32_MOIST_AIR_DENSITY(t_dry_bulb, hum_ratio, pressure)` (IP, single precision)
- `=PSYCHRO.SI32_MOIST_AIR_DENSITY(t_dry_bulb, hum_ratio, pressure)` (SI, single precision)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | IP and SI | IP: Dry-bulb temperature in degF. SI: Dry-bulb temperature in degC. | see Meaning |
| `hum_ratio` | number | IP and SI | IP: Humidity ratio in lb/lb, 0 or more. SI: Humidity ratio in kg/kg, 0 or more. | see Meaning |
| `pressure` | number | IP and SI | IP: Total pressure in psi, above 0. SI: Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `#NUM!` | The library rejects an input value. | Give a value inside the limits in the table. |

**Example:** `=PSYCHRO.MOIST_AIR_DENSITY(t_dry_bulb, hum_ratio, pressure)` with valid numbers gives the result in the cells. The section Example shows printed results of three UDFs.

**Method:** each UDF calls the C function `rm_psychro_moist_air_density_ip` (or the suffix form of it) and gives its result.

### `moist_air_enthalpy`

**In plain words:** Tells you the heat content of moist air, for each kg of dry air in it. Use it to size heating, cooling and drying.

**Call:**

- `=PSYCHRO.MOIST_AIR_ENTHALPY(t_dry_bulb, hum_ratio)` (IP (inch-pound))
- `=PSYCHRO.SI_MOIST_AIR_ENTHALPY(t_dry_bulb, hum_ratio)` (SI)
- `=PSYCHRO.IP32_MOIST_AIR_ENTHALPY(t_dry_bulb, hum_ratio)` (IP, single precision)
- `=PSYCHRO.SI32_MOIST_AIR_ENTHALPY(t_dry_bulb, hum_ratio)` (SI, single precision)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | IP and SI | IP: Dry-bulb temperature in degF. SI: Dry-bulb temperature in degC. | see Meaning |
| `hum_ratio` | number | IP and SI | IP: Humidity ratio in lb/lb, 0 or more. SI: Humidity ratio in kg/kg, 0 or more. | see Meaning |

**Result:** one number

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `#NUM!` | The library rejects an input value. | Give a value inside the limits in the table. |

**Example:** `=PSYCHRO.MOIST_AIR_ENTHALPY(t_dry_bulb, hum_ratio)` with valid numbers gives the result in the cells. The section Example shows printed results of three UDFs.

**Method:** each UDF calls the C function `rm_psychro_moist_air_enthalpy_ip` (or the suffix form of it) and gives its result.

### `moist_air_volume`

**In plain words:** Tells you how much space moist air takes, for each kg of dry air in it. Use it to size fans and ducts.

**Call:**

- `=PSYCHRO.MOIST_AIR_VOLUME(t_dry_bulb, hum_ratio, pressure)` (IP (inch-pound))
- `=PSYCHRO.SI_MOIST_AIR_VOLUME(t_dry_bulb, hum_ratio, pressure)` (SI)
- `=PSYCHRO.IP32_MOIST_AIR_VOLUME(t_dry_bulb, hum_ratio, pressure)` (IP, single precision)
- `=PSYCHRO.SI32_MOIST_AIR_VOLUME(t_dry_bulb, hum_ratio, pressure)` (SI, single precision)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | IP and SI | IP: Dry-bulb temperature in degF. SI: Dry-bulb temperature in degC. | see Meaning |
| `hum_ratio` | number | IP and SI | IP: Humidity ratio in lb/lb, 0 or more. SI: Humidity ratio in kg/kg, 0 or more. | see Meaning |
| `pressure` | number | IP and SI | IP: Total pressure in psi, above 0. SI: Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `#NUM!` | The library rejects an input value. | Give a value inside the limits in the table. |

**Example:** `=PSYCHRO.MOIST_AIR_VOLUME(t_dry_bulb, hum_ratio, pressure)` with valid numbers gives the result in the cells. The section Example shows printed results of three UDFs.

**Method:** each UDF calls the C function `rm_psychro_moist_air_volume_ip` (or the suffix form of it) and gives its result.

### `rel_hum_from_hum_ratio`

**In plain words:** Tells you the relative humidity when you know how much water the air holds by mass. Use it to show a humidity that people know.

**Call:**

- `=PSYCHRO.REL_HUM_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)` (IP (inch-pound))
- `=PSYCHRO.SI_REL_HUM_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)` (SI)
- `=PSYCHRO.IP32_REL_HUM_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)` (IP, single precision)
- `=PSYCHRO.SI32_REL_HUM_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)` (SI, single precision)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | IP and SI | IP: Dry-bulb temperature in degF, -148 to 392. SI: Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `hum_ratio` | number | IP and SI | IP: Humidity ratio in lb/lb, 0 or more. SI: Humidity ratio in kg/kg, 0 or more. | see Meaning |
| `pressure` | number | IP and SI | IP: Total pressure in psi, above 0. SI: Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `#NUM!` | The library rejects an input value. | Give a value inside the limits in the table. |

**Example:** `=PSYCHRO.REL_HUM_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)` with valid numbers gives the result in the cells. The section Example shows printed results of three UDFs.

**Method:** each UDF calls the C function `rm_psychro_rel_hum_from_hum_ratio_ip` (or the suffix form of it) and gives its result.

### `rel_hum_from_t_dew_point`

**In plain words:** Tells you the relative humidity when you know the air temperature and the dew point. Use it to turn a dew-point reading into a humidity that people know.

**Call:**

- `=PSYCHRO.REL_HUM_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point)` (IP (inch-pound))
- `=PSYCHRO.SI_REL_HUM_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point)` (SI)
- `=PSYCHRO.IP32_REL_HUM_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point)` (IP, single precision)
- `=PSYCHRO.SI32_REL_HUM_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point)` (SI, single precision)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | IP and SI | IP: Dry-bulb temperature in degF, -148 to 392. SI: Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `t_dew_point` | number | IP and SI | IP: Dew-point temperature in degF, at most the dry bulb. SI: Dew-point temperature in degC, at most the dry bulb. | see Meaning |

**Result:** one number

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `#NUM!` | The library rejects an input value. | Give a value inside the limits in the table. |

**Example:** `=PSYCHRO.REL_HUM_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point)` with valid numbers gives the result in the cells. The section Example shows printed results of three UDFs.

**Method:** each UDF calls the C function `rm_psychro_rel_hum_from_t_dew_point_ip` (or the suffix form of it) and gives its result.

### `rel_hum_from_t_wet_bulb`

**In plain words:** Tells you the relative humidity when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it with a wet-bulb thermometer.

**Call:**

- `=PSYCHRO.REL_HUM_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)` (IP (inch-pound))
- `=PSYCHRO.SI_REL_HUM_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)` (SI)
- `=PSYCHRO.IP32_REL_HUM_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)` (IP, single precision)
- `=PSYCHRO.SI32_REL_HUM_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)` (SI, single precision)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | IP and SI | IP: Dry-bulb temperature in degF, -148 to 392. SI: Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `t_wet_bulb` | number | IP and SI | IP: Wet-bulb temperature in degF, at most the dry bulb. SI: Wet-bulb temperature in degC, at most the dry bulb. | see Meaning |
| `pressure` | number | IP and SI | IP: Total pressure in psi, above 0. SI: Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `#NUM!` | The library rejects an input value. | Give a value inside the limits in the table. |

**Example:** `=PSYCHRO.REL_HUM_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)` with valid numbers gives the result in the cells. The section Example shows printed results of three UDFs.

**Method:** each UDF calls the C function `rm_psychro_rel_hum_from_t_wet_bulb_ip` (or the suffix form of it) and gives its result.

### `rel_hum_from_vap_pres`

**In plain words:** Tells you how full of water the air is, as a fraction, when you know the vapour pressure. Use it to show a humidity that people know.

**Call:**

- `=PSYCHRO.REL_HUM_FROM_VAP_PRES(t_dry_bulb, vap_pres)` (IP (inch-pound))
- `=PSYCHRO.SI_REL_HUM_FROM_VAP_PRES(t_dry_bulb, vap_pres)` (SI)
- `=PSYCHRO.IP32_REL_HUM_FROM_VAP_PRES(t_dry_bulb, vap_pres)` (IP, single precision)
- `=PSYCHRO.SI32_REL_HUM_FROM_VAP_PRES(t_dry_bulb, vap_pres)` (SI, single precision)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | IP and SI | IP: Dry-bulb temperature in degF, -148 to 392. SI: Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `vap_pres` | number | IP and SI | IP: Vapour pressure in psi, 0 or more. SI: Vapour pressure in Pa, 0 or more. | see Meaning |

**Result:** one number

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `#NUM!` | The library rejects an input value. | Give a value inside the limits in the table. |

**Example:** `=PSYCHRO.REL_HUM_FROM_VAP_PRES(t_dry_bulb, vap_pres)` with valid numbers gives the result in the cells. The section Example shows printed results of three UDFs.

**Method:** each UDF calls the C function `rm_psychro_rel_hum_from_vap_pres_ip` (or the suffix form of it) and gives its result.

### `sat_air_enthalpy`

**In plain words:** Tells you the heat content of air that is full of water, at a given temperature and pressure. Use it for cooling-coil and drying work.

**Call:**

- `=PSYCHRO.SAT_AIR_ENTHALPY(t_dry_bulb, pressure)` (IP (inch-pound))
- `=PSYCHRO.SI_SAT_AIR_ENTHALPY(t_dry_bulb, pressure)` (SI)
- `=PSYCHRO.IP32_SAT_AIR_ENTHALPY(t_dry_bulb, pressure)` (IP, single precision)
- `=PSYCHRO.SI32_SAT_AIR_ENTHALPY(t_dry_bulb, pressure)` (SI, single precision)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | IP and SI | IP: Dry-bulb temperature in degF, -148 to 392. SI: Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `pressure` | number | IP and SI | IP: Total pressure in psi, above 0. SI: Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `#NUM!` | The library rejects an input value. | Give a value inside the limits in the table. |

**Example:** `=PSYCHRO.SAT_AIR_ENTHALPY(t_dry_bulb, pressure)` with valid numbers gives the result in the cells. The section Example shows printed results of three UDFs.

**Method:** each UDF calls the C function `rm_psychro_sat_air_enthalpy_ip` (or the suffix form of it) and gives its result.

### `sat_hum_ratio`

**In plain words:** Tells you the most water that air can carry, in kg per kg of dry air, at a given temperature and pressure. Use it to know when air is full.

**Call:**

- `=PSYCHRO.SAT_HUM_RATIO(t_dry_bulb, pressure)` (IP (inch-pound))
- `=PSYCHRO.SI_SAT_HUM_RATIO(t_dry_bulb, pressure)` (SI)
- `=PSYCHRO.IP32_SAT_HUM_RATIO(t_dry_bulb, pressure)` (IP, single precision)
- `=PSYCHRO.SI32_SAT_HUM_RATIO(t_dry_bulb, pressure)` (SI, single precision)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | IP and SI | IP: Dry-bulb temperature in degF, -148 to 392. SI: Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `pressure` | number | IP and SI | IP: Total pressure in psi, above 0. SI: Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `#NUM!` | The library rejects an input value. | Give a value inside the limits in the table. |

**Example:** `=PSYCHRO.SAT_HUM_RATIO(t_dry_bulb, pressure)` with valid numbers gives the result in the cells. The section Example shows printed results of three UDFs.

**Method:** each UDF calls the C function `rm_psychro_sat_hum_ratio_ip` (or the suffix form of it) and gives its result.

### `sat_vap_pres`

**In plain words:** Tells you the most water vapour that air can hold at a given temperature, written as a pressure. Use it as the base of most humidity work.

**Call:**

- `=PSYCHRO.SAT_VAP_PRES(t_dry_bulb)` (IP (inch-pound))
- `=PSYCHRO.SI_SAT_VAP_PRES(t_dry_bulb)` (SI)
- `=PSYCHRO.IP32_SAT_VAP_PRES(t_dry_bulb)` (IP, single precision)
- `=PSYCHRO.SI32_SAT_VAP_PRES(t_dry_bulb)` (SI, single precision)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | IP and SI | IP: Dry-bulb temperature in degF, -148 to 392. SI: Dry-bulb temperature in degC, -100 to 200. | see Meaning |

**Result:** one number

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `#NUM!` | The library rejects an input value. | Give a value inside the limits in the table. |

**Example:** `=PSYCHRO.SAT_VAP_PRES(t_dry_bulb)` with valid numbers gives the result in the cells. The section Example shows printed results of three UDFs.

**Method:** each UDF calls the C function `rm_psychro_sat_vap_pres_ip` (or the suffix form of it) and gives its result.

### `sea_level_pressure`

**In plain words:** Tells you what the pressure would be at sea level, when you know the pressure at your height. Use it to compare readings from places at different heights.

**Call:**

- `=PSYCHRO.SEA_LEVEL_PRESSURE(station_pressure, altitude, t_dry_bulb)` (IP (inch-pound))
- `=PSYCHRO.SI_SEA_LEVEL_PRESSURE(station_pressure, altitude, t_dry_bulb)` (SI)
- `=PSYCHRO.IP32_SEA_LEVEL_PRESSURE(station_pressure, altitude, t_dry_bulb)` (IP, single precision)
- `=PSYCHRO.SI32_SEA_LEVEL_PRESSURE(station_pressure, altitude, t_dry_bulb)` (SI, single precision)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `station_pressure` | number | IP and SI | IP: Station pressure in psi, above 0. SI: Station pressure in Pa, above 0. | see Meaning |
| `altitude` | number | IP and SI | IP: Altitude in ft. SI: Altitude in m. | see Meaning |
| `t_dry_bulb` | number | IP and SI | IP: Dry-bulb temperature in degF. SI: Dry-bulb temperature in degC. | see Meaning |

**Result:** one number

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `#NUM!` | The library rejects an input value. | Give a value inside the limits in the table. |

**Example:** `=PSYCHRO.SEA_LEVEL_PRESSURE(station_pressure, altitude, t_dry_bulb)` with valid numbers gives the result in the cells. The section Example shows printed results of three UDFs.

**Method:** each UDF calls the C function `rm_psychro_sea_level_pressure_ip` (or the suffix form of it) and gives its result.

### `specific_hum_from_hum_ratio`

**In plain words:** Changes a humidity ratio into a specific humidity. The first counts water per kg of dry air. The second counts water per kg of moist air.

**Call:**

- `=PSYCHRO.SPECIFIC_HUM_FROM_HUM_RATIO(hum_ratio)` (IP (inch-pound))
- `=PSYCHRO.SI_SPECIFIC_HUM_FROM_HUM_RATIO(hum_ratio)` (SI)
- `=PSYCHRO.IP32_SPECIFIC_HUM_FROM_HUM_RATIO(hum_ratio)` (IP, single precision)
- `=PSYCHRO.SI32_SPECIFIC_HUM_FROM_HUM_RATIO(hum_ratio)` (SI, single precision)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hum_ratio` | number | IP and SI | IP: Humidity ratio in lb/lb, 0 or more. SI: Humidity ratio in kg/kg, 0 or more. | see Meaning |

**Result:** one number

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `#NUM!` | The library rejects an input value. | Give a value inside the limits in the table. |

**Example:** `=PSYCHRO.SPECIFIC_HUM_FROM_HUM_RATIO(hum_ratio)` with valid numbers gives the result in the cells. The section Example shows printed results of three UDFs.

**Method:** each UDF calls the C function `rm_psychro_specific_hum_from_hum_ratio_ip` (or the suffix form of it) and gives its result.

### `standard_atm_pressure`

**In plain words:** Tells you the air pressure of a standard atmosphere at a height above sea level. Use it when you have no barometer reading.

**Call:**

- `=PSYCHRO.STANDARD_ATM_PRESSURE(altitude)` (IP (inch-pound))
- `=PSYCHRO.SI_STANDARD_ATM_PRESSURE(altitude)` (SI)
- `=PSYCHRO.IP32_STANDARD_ATM_PRESSURE(altitude)` (IP, single precision)
- `=PSYCHRO.SI32_STANDARD_ATM_PRESSURE(altitude)` (SI, single precision)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `altitude` | number | IP and SI | IP: Altitude in ft, below about 145446. SI: Altitude in m, below about 44307. | see Meaning |

**Result:** one number

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `#NUM!` | The library rejects an input value. | Give a value inside the limits in the table. |

**Example:** `=PSYCHRO.STANDARD_ATM_PRESSURE(altitude)` with valid numbers gives the result in the cells. The section Example shows printed results of three UDFs.

**Method:** each UDF calls the C function `rm_psychro_standard_atm_pressure_ip` (or the suffix form of it) and gives its result.

### `standard_atm_temperature`

**In plain words:** Tells you the air temperature of a standard atmosphere at a height above sea level. Use it as a default when you have no measured temperature.

**Call:**

- `=PSYCHRO.STANDARD_ATM_TEMPERATURE(altitude)` (IP (inch-pound))
- `=PSYCHRO.SI_STANDARD_ATM_TEMPERATURE(altitude)` (SI)
- `=PSYCHRO.IP32_STANDARD_ATM_TEMPERATURE(altitude)` (IP, single precision)
- `=PSYCHRO.SI32_STANDARD_ATM_TEMPERATURE(altitude)` (SI, single precision)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `altitude` | number | IP and SI | IP: Altitude in ft. SI: Altitude in m. | see Meaning |

**Result:** one number

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `#NUM!` | The library rejects an input value. | Give a value inside the limits in the table. |

**Example:** `=PSYCHRO.STANDARD_ATM_TEMPERATURE(altitude)` with valid numbers gives the result in the cells. The section Example shows printed results of three UDFs.

**Method:** each UDF calls the C function `rm_psychro_standard_atm_temperature_ip` (or the suffix form of it) and gives its result.

### `station_pressure`

**In plain words:** Tells you the pressure that a barometer shows at your height, when you know the sea-level pressure of a weather report. It is the reverse of `sea_level_pressure`.

**Call:**

- `=PSYCHRO.STATION_PRESSURE(sea_level_pressure, altitude, t_dry_bulb)` (IP (inch-pound))
- `=PSYCHRO.SI_STATION_PRESSURE(sea_level_pressure, altitude, t_dry_bulb)` (SI)
- `=PSYCHRO.IP32_STATION_PRESSURE(sea_level_pressure, altitude, t_dry_bulb)` (IP, single precision)
- `=PSYCHRO.SI32_STATION_PRESSURE(sea_level_pressure, altitude, t_dry_bulb)` (SI, single precision)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sea_level_pressure` | number | IP and SI | IP: Sea-level pressure in psi, above 0. SI: Sea-level pressure in Pa, above 0. | see Meaning |
| `altitude` | number | IP and SI | IP: Altitude in ft. SI: Altitude in m. | see Meaning |
| `t_dry_bulb` | number | IP and SI | IP: Dry-bulb temperature in degF. SI: Dry-bulb temperature in degC. | see Meaning |

**Result:** one number

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `#NUM!` | The library rejects an input value. | Give a value inside the limits in the table. |

**Example:** `=PSYCHRO.STATION_PRESSURE(sea_level_pressure, altitude, t_dry_bulb)` with valid numbers gives the result in the cells. The section Example shows printed results of three UDFs.

**Method:** each UDF calls the C function `rm_psychro_station_pressure_ip` (or the suffix form of it) and gives its result.

### `t_dew_point_from_hum_ratio`

**In plain words:** Tells you the dew point when you know how much water the air holds by mass. Use it when your data is a humidity ratio.

**Call:**

- `=PSYCHRO.T_DEW_POINT_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)` (IP (inch-pound))
- `=PSYCHRO.SI_T_DEW_POINT_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)` (SI)
- `=PSYCHRO.IP32_T_DEW_POINT_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)` (IP, single precision)
- `=PSYCHRO.SI32_T_DEW_POINT_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)` (SI, single precision)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | IP and SI | IP: Dry-bulb temperature in degF, -148 to 392. SI: Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `hum_ratio` | number | IP and SI | IP: Humidity ratio in lb/lb, 0 or more. SI: Humidity ratio in kg/kg, 0 or more. | see Meaning |
| `pressure` | number | IP and SI | IP: Total pressure in psi, above 0. SI: Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `#NUM!` | The library rejects an input value. | Give a value inside the limits in the table. |

**Example:** `=PSYCHRO.T_DEW_POINT_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)` with valid numbers gives the result in the cells. The section Example shows printed results of three UDFs.

**Method:** each UDF calls the C function `rm_psychro_t_dew_point_from_hum_ratio_ip` (or the suffix form of it) and gives its result.

### `t_dew_point_from_rel_hum`

**In plain words:** Tells you the temperature at which the air starts to drop water, when you know the temperature and the relative humidity. Use it to check if a wall or a pipe will get wet.

**Call:**

- `=PSYCHRO.T_DEW_POINT_FROM_REL_HUM(t_dry_bulb, rel_hum)` (IP (inch-pound))
- `=PSYCHRO.SI_T_DEW_POINT_FROM_REL_HUM(t_dry_bulb, rel_hum)` (SI)
- `=PSYCHRO.IP32_T_DEW_POINT_FROM_REL_HUM(t_dry_bulb, rel_hum)` (IP, single precision)
- `=PSYCHRO.SI32_T_DEW_POINT_FROM_REL_HUM(t_dry_bulb, rel_hum)` (SI, single precision)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | IP and SI | IP: Dry-bulb temperature in degF, -148 to 392. SI: Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `rel_hum` | number | IP and SI | IP: Relative humidity fraction, 0 to 1. SI: Relative humidity fraction, 0 to 1. | see Meaning |

**Result:** one number

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `#NUM!` | The library rejects an input value. | Give a value inside the limits in the table. |

**Example:** `=PSYCHRO.T_DEW_POINT_FROM_REL_HUM(t_dry_bulb, rel_hum)` with valid numbers gives the result in the cells. The section Example shows printed results of three UDFs.

**Method:** each UDF calls the C function `rm_psychro_t_dew_point_from_rel_hum_ip` (or the suffix form of it) and gives its result.

### `t_dew_point_from_t_wet_bulb`

**In plain words:** Tells you the dew point when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

**Call:**

- `=PSYCHRO.T_DEW_POINT_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)` (IP (inch-pound))
- `=PSYCHRO.SI_T_DEW_POINT_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)` (SI)
- `=PSYCHRO.IP32_T_DEW_POINT_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)` (IP, single precision)
- `=PSYCHRO.SI32_T_DEW_POINT_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)` (SI, single precision)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | IP and SI | IP: Dry-bulb temperature in degF, -148 to 392. SI: Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `t_wet_bulb` | number | IP and SI | IP: Wet-bulb temperature in degF, at most the dry bulb. SI: Wet-bulb temperature in degC, at most the dry bulb. | see Meaning |
| `pressure` | number | IP and SI | IP: Total pressure in psi, above 0. SI: Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `#NUM!` | The library rejects an input value. | Give a value inside the limits in the table. |

**Example:** `=PSYCHRO.T_DEW_POINT_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)` with valid numbers gives the result in the cells. The section Example shows printed results of three UDFs.

**Method:** each UDF calls the C function `rm_psychro_t_dew_point_from_t_wet_bulb_ip` (or the suffix form of it) and gives its result.

### `t_dew_point_from_vap_pres`

**In plain words:** Tells you the dew point when you know the vapour pressure. Use it when your data is a pressure of water vapour.

**Call:**

- `=PSYCHRO.T_DEW_POINT_FROM_VAP_PRES(t_dry_bulb, vap_pres)` (IP (inch-pound))
- `=PSYCHRO.SI_T_DEW_POINT_FROM_VAP_PRES(t_dry_bulb, vap_pres)` (SI)
- `=PSYCHRO.IP32_T_DEW_POINT_FROM_VAP_PRES(t_dry_bulb, vap_pres)` (IP, single precision)
- `=PSYCHRO.SI32_T_DEW_POINT_FROM_VAP_PRES(t_dry_bulb, vap_pres)` (SI, single precision)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | IP and SI | IP: Dry-bulb temperature in degF, -148 to 392. SI: Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `vap_pres` | number | IP and SI | IP: Vapour pressure in psi, inside the saturation range. SI: Vapour pressure in Pa, inside the saturation range. | see Meaning |

**Result:** one number

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `#NUM!` | The library rejects an input value. | Give a value inside the limits in the table. |

**Example:** `=PSYCHRO.T_DEW_POINT_FROM_VAP_PRES(t_dry_bulb, vap_pres)` with valid numbers gives the result in the cells. The section Example shows printed results of three UDFs.

**Method:** each UDF calls the C function `rm_psychro_t_dew_point_from_vap_pres_ip` (or the suffix form of it) and gives its result.

### `t_dry_bulb_from_enthalpy_and_hum_ratio`

**In plain words:** Tells you the air temperature when you know the heat content and the humidity ratio. Use it to undo a moist-air enthalpy calculation.

**Call:**

- `=PSYCHRO.T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO(enthalpy, hum_ratio)` (IP (inch-pound))
- `=PSYCHRO.SI_T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO(enthalpy, hum_ratio)` (SI)
- `=PSYCHRO.IP32_T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO(enthalpy, hum_ratio)` (IP, single precision)
- `=PSYCHRO.SI32_T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO(enthalpy, hum_ratio)` (SI, single precision)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `enthalpy` | number | IP and SI | IP: Enthalpy in Btu/lb. SI: Enthalpy in J/kg. | see Meaning |
| `hum_ratio` | number | IP and SI | IP: Humidity ratio in lb/lb, 0 or more. SI: Humidity ratio in kg/kg, 0 or more. | see Meaning |

**Result:** one number

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `#NUM!` | The library rejects an input value. | Give a value inside the limits in the table. |

**Example:** `=PSYCHRO.T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO(enthalpy, hum_ratio)` with valid numbers gives the result in the cells. The section Example shows printed results of three UDFs.

**Method:** each UDF calls the C function `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip` (or the suffix form of it) and gives its result.

### `t_dry_bulb_from_moist_air_volume_and_hum_ratio`

**In plain words:** Tells you the air temperature when you know the volume of the air and the humidity ratio. Use it to undo a moist-air volume calculation.

**Call:**

- `=PSYCHRO.T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO(volume, hum_ratio, pressure)` (IP (inch-pound))
- `=PSYCHRO.SI_T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO(volume, hum_ratio, pressure)` (SI)
- `=PSYCHRO.IP32_T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO(volume, hum_ratio, pressure)` (IP, single precision)
- `=PSYCHRO.SI32_T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO(volume, hum_ratio, pressure)` (SI, single precision)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `volume` | number | IP and SI | IP: Specific volume in ft3/lb. SI: Specific volume in m3/kg. | see Meaning |
| `hum_ratio` | number | IP and SI | IP: Humidity ratio in lb/lb, 0 or more. SI: Humidity ratio in kg/kg, 0 or more. | see Meaning |
| `pressure` | number | IP and SI | IP: Total pressure in psi, above 0. SI: Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `#NUM!` | The library rejects an input value. | Give a value inside the limits in the table. |

**Example:** `=PSYCHRO.T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO(volume, hum_ratio, pressure)` with valid numbers gives the result in the cells. The section Example shows printed results of three UDFs.

**Method:** each UDF calls the C function `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip` (or the suffix form of it) and gives its result.

### `t_fahrenheit_from_t_rankine`

**In plain words:** Changes a temperature from degrees Rankine to degrees Fahrenheit. Use it to show an absolute IP temperature in a common scale.

**Call:**

- `=PSYCHRO.T_FAHRENHEIT_FROM_T_RANKINE(t_rankine)` (IP (inch-pound))
- `=PSYCHRO.IP32_T_FAHRENHEIT_FROM_T_RANKINE(t_rankine)` (IP, single precision)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_rankine` | number | IP and SI | IP: Temperature in degR. SI: Temperature in degR. | see Meaning |

**Result:** one number

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `#NUM!` | The library rejects an input value. | Give a value inside the limits in the table. |

**Example:** `=PSYCHRO.T_FAHRENHEIT_FROM_T_RANKINE(t_rankine)` with valid numbers gives the result in the cells. The section Example shows printed results of three UDFs.

**Method:** each UDF calls the C function `rm_psychro_t_fahrenheit_from_t_rankine_ip` (or the suffix form of it) and gives its result.

### `t_rankine_from_t_fahrenheit`

**In plain words:** Changes a temperature from degrees Fahrenheit to degrees Rankine. Use it for work in inch-pound (IP) units.

**Call:**

- `=PSYCHRO.T_RANKINE_FROM_T_FAHRENHEIT(t_fahrenheit)` (IP (inch-pound))
- `=PSYCHRO.IP32_T_RANKINE_FROM_T_FAHRENHEIT(t_fahrenheit)` (IP, single precision)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_fahrenheit` | number | IP and SI | IP: Temperature in degF. SI: Temperature in degF. | see Meaning |

**Result:** one number

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `#NUM!` | The library rejects an input value. | Give a value inside the limits in the table. |

**Example:** `=PSYCHRO.T_RANKINE_FROM_T_FAHRENHEIT(t_fahrenheit)` with valid numbers gives the result in the cells. The section Example shows printed results of three UDFs.

**Method:** each UDF calls the C function `rm_psychro_t_rankine_from_t_fahrenheit_ip` (or the suffix form of it) and gives its result.

### `t_wet_bulb_from_hum_ratio`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know how much water the air holds by mass. Use it when your data is a humidity ratio.

**Call:**

- `=PSYCHRO.T_WET_BULB_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)` (IP (inch-pound))
- `=PSYCHRO.SI_T_WET_BULB_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)` (SI)
- `=PSYCHRO.IP32_T_WET_BULB_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)` (IP, single precision)
- `=PSYCHRO.SI32_T_WET_BULB_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)` (SI, single precision)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | IP and SI | IP: Dry-bulb temperature in degF, -148 to 392. SI: Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `hum_ratio` | number | IP and SI | IP: Humidity ratio in lb/lb, 0 or more. SI: Humidity ratio in kg/kg, 0 or more. | see Meaning |
| `pressure` | number | IP and SI | IP: Total pressure in psi, above 0. SI: Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `#NUM!` | The library rejects an input value. | Give a value inside the limits in the table. |

**Example:** `=PSYCHRO.T_WET_BULB_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)` with valid numbers gives the result in the cells. The section Example shows printed results of three UDFs.

**Method:** each UDF calls the C function `rm_psychro_t_wet_bulb_from_hum_ratio_ip` (or the suffix form of it) and gives its result.

### `t_wet_bulb_from_rel_hum`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know the temperature, the relative humidity and the pressure. Use it for cooling and heat-stress work.

**Call:**

- `=PSYCHRO.T_WET_BULB_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)` (IP (inch-pound))
- `=PSYCHRO.SI_T_WET_BULB_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)` (SI)
- `=PSYCHRO.IP32_T_WET_BULB_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)` (IP, single precision)
- `=PSYCHRO.SI32_T_WET_BULB_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)` (SI, single precision)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | IP and SI | IP: Dry-bulb temperature in degF, -148 to 392. SI: Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `rel_hum` | number | IP and SI | IP: Relative humidity fraction, 0 to 1. SI: Relative humidity fraction, 0 to 1. | see Meaning |
| `pressure` | number | IP and SI | IP: Total pressure in psi, above 0. SI: Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `#NUM!` | The library rejects an input value. | Give a value inside the limits in the table. |

**Example:** `=PSYCHRO.T_WET_BULB_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)` with valid numbers gives the result in the cells. The section Example shows printed results of three UDFs.

**Method:** each UDF calls the C function `rm_psychro_t_wet_bulb_from_rel_hum_ip` (or the suffix form of it) and gives its result.

### `t_wet_bulb_from_t_dew_point`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know the dew point. Use it when a dew-point sensor is your source.

**Call:**

- `=PSYCHRO.T_WET_BULB_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)` (IP (inch-pound))
- `=PSYCHRO.SI_T_WET_BULB_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)` (SI)
- `=PSYCHRO.IP32_T_WET_BULB_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)` (IP, single precision)
- `=PSYCHRO.SI32_T_WET_BULB_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)` (SI, single precision)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | IP and SI | IP: Dry-bulb temperature in degF, -148 to 392. SI: Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `t_dew_point` | number | IP and SI | IP: Dew-point temperature in degF, at most the dry bulb. SI: Dew-point temperature in degC, at most the dry bulb. | see Meaning |
| `pressure` | number | IP and SI | IP: Total pressure in psi, above 0. SI: Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `#NUM!` | The library rejects an input value. | Give a value inside the limits in the table. |

**Example:** `=PSYCHRO.T_WET_BULB_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)` with valid numbers gives the result in the cells. The section Example shows printed results of three UDFs.

**Method:** each UDF calls the C function `rm_psychro_t_wet_bulb_from_t_dew_point_ip` (or the suffix form of it) and gives its result.

### `vap_pres_from_hum_ratio`

**In plain words:** Tells you the vapour pressure of the air when you know the humidity ratio and the air pressure. Use it to move from a mass view to a pressure view of the water.

**Call:**

- `=PSYCHRO.VAP_PRES_FROM_HUM_RATIO(hum_ratio, pressure)` (IP (inch-pound))
- `=PSYCHRO.SI_VAP_PRES_FROM_HUM_RATIO(hum_ratio, pressure)` (SI)
- `=PSYCHRO.IP32_VAP_PRES_FROM_HUM_RATIO(hum_ratio, pressure)` (IP, single precision)
- `=PSYCHRO.SI32_VAP_PRES_FROM_HUM_RATIO(hum_ratio, pressure)` (SI, single precision)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hum_ratio` | number | IP and SI | IP: Humidity ratio in lb/lb, 0 or more. SI: Humidity ratio in kg/kg, 0 or more. | see Meaning |
| `pressure` | number | IP and SI | IP: Total pressure in psi, above 0. SI: Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `#NUM!` | The library rejects an input value. | Give a value inside the limits in the table. |

**Example:** `=PSYCHRO.VAP_PRES_FROM_HUM_RATIO(hum_ratio, pressure)` with valid numbers gives the result in the cells. The section Example shows printed results of three UDFs.

**Method:** each UDF calls the C function `rm_psychro_vap_pres_from_hum_ratio_ip` (or the suffix form of it) and gives its result.

### `vap_pres_from_rel_hum`

**In plain words:** Tells you how much water vapour the air holds, as a pressure, when you know the temperature and the relative humidity. Use it when a sensor gives relative humidity.

**Call:**

- `=PSYCHRO.VAP_PRES_FROM_REL_HUM(t_dry_bulb, rel_hum)` (IP (inch-pound))
- `=PSYCHRO.SI_VAP_PRES_FROM_REL_HUM(t_dry_bulb, rel_hum)` (SI)
- `=PSYCHRO.IP32_VAP_PRES_FROM_REL_HUM(t_dry_bulb, rel_hum)` (IP, single precision)
- `=PSYCHRO.SI32_VAP_PRES_FROM_REL_HUM(t_dry_bulb, rel_hum)` (SI, single precision)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | IP and SI | IP: Dry-bulb temperature in degF, -148 to 392. SI: Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `rel_hum` | number | IP and SI | IP: Relative humidity fraction, 0 to 1. SI: Relative humidity fraction, 0 to 1. | see Meaning |

**Result:** one number

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `#NUM!` | The library rejects an input value. | Give a value inside the limits in the table. |

**Example:** `=PSYCHRO.VAP_PRES_FROM_REL_HUM(t_dry_bulb, rel_hum)` with valid numbers gives the result in the cells. The section Example shows printed results of three UDFs.

**Method:** each UDF calls the C function `rm_psychro_vap_pres_from_rel_hum_ip` (or the suffix form of it) and gives its result.

### `vap_pres_from_t_dew_point`

**In plain words:** Tells you how much water vapour the air holds when you know its dew point. Use it when a dew-point sensor is your source.

**Call:**

- `=PSYCHRO.VAP_PRES_FROM_T_DEW_POINT(t_dew_point)` (IP (inch-pound))
- `=PSYCHRO.SI_VAP_PRES_FROM_T_DEW_POINT(t_dew_point)` (SI)
- `=PSYCHRO.IP32_VAP_PRES_FROM_T_DEW_POINT(t_dew_point)` (IP, single precision)
- `=PSYCHRO.SI32_VAP_PRES_FROM_T_DEW_POINT(t_dew_point)` (SI, single precision)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dew_point` | number | IP and SI | IP: Dew-point temperature in degF, -148 to 392. SI: Dew-point temperature in degC, -100 to 200. | see Meaning |

**Result:** one number

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `#NUM!` | The library rejects an input value. | Give a value inside the limits in the table. |

**Example:** `=PSYCHRO.VAP_PRES_FROM_T_DEW_POINT(t_dew_point)` with valid numbers gives the result in the cells. The section Example shows printed results of three UDFs.

**Method:** each UDF calls the C function `rm_psychro_vap_pres_from_t_dew_point_ip` (or the suffix form of it) and gives its result.

### `vapor_pressure_deficit`

**In plain words:** Tells you how much more water vapour the air could still take. Use it for plants, drying and other work where dryness of the air matters.

**Call:**

- `=PSYCHRO.VAPOR_PRESSURE_DEFICIT(t_dry_bulb, hum_ratio, pressure)` (IP (inch-pound))
- `=PSYCHRO.SI_VAPOR_PRESSURE_DEFICIT(t_dry_bulb, hum_ratio, pressure)` (SI)
- `=PSYCHRO.IP32_VAPOR_PRESSURE_DEFICIT(t_dry_bulb, hum_ratio, pressure)` (IP, single precision)
- `=PSYCHRO.SI32_VAPOR_PRESSURE_DEFICIT(t_dry_bulb, hum_ratio, pressure)` (SI, single precision)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | IP and SI | IP: Dry-bulb temperature in degF, -148 to 392. SI: Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `hum_ratio` | number | IP and SI | IP: Humidity ratio in lb/lb, 0 or more. SI: Humidity ratio in kg/kg, 0 or more. | see Meaning |
| `pressure` | number | IP and SI | IP: Total pressure in psi, above 0. SI: Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `#NUM!` | The library rejects an input value. | Give a value inside the limits in the table. |

**Example:** `=PSYCHRO.VAPOR_PRESSURE_DEFICIT(t_dry_bulb, hum_ratio, pressure)` with valid numbers gives the result in the cells. The section Example shows printed results of three UDFs.

**Method:** each UDF calls the C function `rm_psychro_vapor_pressure_deficit_ip` (or the suffix form of it) and gives its result.

### `t_celsius_from_t_kelvin`

**In plain words:** Changes a temperature from kelvin to degrees Celsius. Use it to show an absolute temperature in a common scale.

**Call:**

- `=PSYCHRO.SI_T_CELSIUS_FROM_T_KELVIN(t_kelvin)` (SI)
- `=PSYCHRO.SI32_T_CELSIUS_FROM_T_KELVIN(t_kelvin)` (SI, single precision)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_kelvin` | number | IP and SI | IP: Temperature in K. SI: Temperature in K. | see Meaning |

**Result:** one number

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `#NUM!` | The library rejects an input value. | Give a value inside the limits in the table. |

**Example:** `=PSYCHRO.SI_T_CELSIUS_FROM_T_KELVIN(t_kelvin)` with valid numbers gives the result in the cells. The section Example shows printed results of three UDFs.

**Method:** each UDF calls the C function `rm_psychro_t_celsius_from_t_kelvin_si` (or the suffix form of it) and gives its result.

### `t_kelvin_from_t_celsius`

**In plain words:** Changes a temperature from degrees Celsius to kelvin. Use it when a formula needs absolute temperature.

**Call:**

- `=PSYCHRO.SI_T_KELVIN_FROM_T_CELSIUS(t_celsius)` (SI)
- `=PSYCHRO.SI32_T_KELVIN_FROM_T_CELSIUS(t_celsius)` (SI, single precision)

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_celsius` | number | IP and SI | IP: Temperature in degC. SI: Temperature in degC. | see Meaning |

**Result:** one number

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `#NUM!` | The library rejects an input value. | Give a value inside the limits in the table. |

**Example:** `=PSYCHRO.SI_T_KELVIN_FROM_T_CELSIUS(t_celsius)` with valid numbers gives the result in the cells. The section Example shows printed results of three UDFs.

**Method:** each UDF calls the C function `rm_psychro_t_kelvin_from_t_celsius_si` (or the suffix form of it) and gives its result.

## Errors

The UDFs give two error values. `#NUM!` is for a C status of kind input or value (the library rejected the numbers). `#VALUE!` is for any other C status.

## Number types

The ip and si UDFs use 64-bit numbers (`double`). The ip32 and si32 UDFs convert each input to a 32-bit `single`, call the f32 C function, and widen the result to a `double`.

## Accuracy

The XLL calls the same C library as the other language bindings. The harness compares the result of each UDF with the C result bit for bit, and replays the stored test results.

## Release notes

This is the first version. It is not published.

## Help

Read [the C API](c-api.md) for the C functions and [the Office.js add-in](excel.md) for the other Excel route.

## Build

Run `tools/gate.sh`. It builds the C library for the Rust target `x86_64-pc-windows-gnu`, builds the XLL with `x86_64-w64-mingw32-gcc` and writes `target/xll/ricemath_psychro.xll`. The gate stops when a tool is missing and names it.

## Technical notes

### The declarations

The file `excel-xll/src/xll_abi.h` holds our own text of the Excel XLL types and constants. We wrote it from the public reference. No Microsoft SDK file is in the tree or is fetched. We chose this because the SDK licence does not let us redistribute its files. Size checks in the build pin the layout of the types.

### Lint and tests

The gate compiles with gcc (`-std=c11 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -fanalyzer` and more), then runs clang-tidy and cppcheck. The harness `excel-xll/tests/harness.c` is a stand-in for Excel. It loads the XLL under wine with the prefix `target/xll/wine`. The DLL overrides are `WINEDLLOVERRIDES="mscoree,mshtml="`. The harness checks the registrations, the bits of each UDF, the fixture replay and this document. The XLL source uses no structured exception handling (`__try`, `__except`).

## Example

The harness prints three UDF results of different modules and one `#NUM!` case with 12 significant digits. It compares the lines with the block below, and it fails and prints the first line that differs.

<!-- expected output of the XLL harness example -->

```text
PSYCHRO.DRY_AIR_ENTHALPY(77) = 18.48
PSYCHRO.SI_DRY_AIR_DENSITY(25, 101325) = 1.18395814983
PSYCHRO.IP32_HUM_RATIO_FROM_REL_HUM(77, 0.5, 14.696) = 0.00988100469112
PSYCHRO.DRY_AIR_DENSITY(77, -1) = #NUM!
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-psychro/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-psychro/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
