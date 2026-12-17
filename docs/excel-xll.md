# Excel XLL add-in

**Languages:** [Rust](../README.md) | [C](c-api.md) | [Excel (Office.js)](excel.md) | Excel XLL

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

### `PSYCHRO.CALC_FROM_REL_HUM`

**In plain words:** All IP moist-air properties from relative humidity. Row: hum_ratio lb/lb, t_wet_bulb degF, t_dew_point degF, vap_pres psi, enthalpy Btu/lb, volume ft3/lb, degree_of_saturation.

**Call:** `=PSYCHRO.CALC_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF, -148 to 392. | see Meaning |
| `rel_hum` | number | see Meaning | Relative humidity fraction, 0 to 1. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in psi, above 0. | see Meaning |

**Result:** a row of 7 numbers

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.CALC_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_calc_from_rel_hum_ip` and gives its result.

### `PSYCHRO.CALC_FROM_T_DEW_POINT`

**In plain words:** All IP moist-air properties from dew-point temperature. Row: hum_ratio lb/lb, t_wet_bulb degF, rel_hum, vap_pres psi, enthalpy Btu/lb, volume ft3/lb, degree_of_saturation.

**Call:** `=PSYCHRO.CALC_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF, -148 to 392. | see Meaning |
| `t_dew_point` | number | see Meaning | Dew-point temperature in degF, -148 to 392, at most the dry bulb. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in psi, above 0. | see Meaning |

**Result:** a row of 7 numbers

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.CALC_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_calc_from_t_dew_point_ip` and gives its result.

### `PSYCHRO.CALC_FROM_T_WET_BULB`

**In plain words:** All IP moist-air properties from wet-bulb temperature. Row: hum_ratio lb/lb, t_dew_point degF, rel_hum, vap_pres psi, enthalpy Btu/lb, volume ft3/lb, degree_of_saturation.

**Call:** `=PSYCHRO.CALC_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF, -148 to 392. | see Meaning |
| `t_wet_bulb` | number | see Meaning | Wet-bulb temperature in degF, -148 to 392, at most the dry bulb. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in psi, above 0. | see Meaning |

**Result:** a row of 7 numbers

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.CALC_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_calc_from_t_wet_bulb_ip` and gives its result.

### `PSYCHRO.DEGREE_OF_SATURATION`

**In plain words:** IP humidity ratio divided by saturated humidity ratio. Returns degree of saturation, dimensionless (1).

**Call:** `=PSYCHRO.DEGREE_OF_SATURATION(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF, -148 to 392. | see Meaning |
| `hum_ratio` | number | see Meaning | Humidity ratio in lb/lb, 0 or more; floored at 1e-7. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in psi, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.DEGREE_OF_SATURATION(t_dry_bulb, hum_ratio, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_degree_of_saturation_ip` and gives its result.

### `PSYCHRO.DRY_AIR_DENSITY`

**In plain words:** Density of dry air. Returns lb/ft3.

**Call:** `=PSYCHRO.DRY_AIR_DENSITY(t_dry_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in psi, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.DRY_AIR_DENSITY(t_dry_bulb, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_dry_air_density_ip` and gives its result.

### `PSYCHRO.DRY_AIR_ENTHALPY`

**In plain words:** Enthalpy of dry air. Returns Btu/lb.

**Call:** `=PSYCHRO.DRY_AIR_ENTHALPY(t_dry_bulb)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.DRY_AIR_ENTHALPY(t_dry_bulb)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_dry_air_enthalpy_ip` and gives its result.

### `PSYCHRO.DRY_AIR_VOLUME`

**In plain words:** Specific volume of dry air. Returns ft3/lb.

**Call:** `=PSYCHRO.DRY_AIR_VOLUME(t_dry_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in psi, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.DRY_AIR_VOLUME(t_dry_bulb, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_dry_air_volume_ip` and gives its result.

### `PSYCHRO.HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB`

**In plain words:** Humidity ratio from enthalpy and dry-bulb temperature. Returns lb/lb.

**Call:** `=PSYCHRO.HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB(enthalpy, t_dry_bulb)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `enthalpy` | number | see Meaning | Enthalpy in Btu/lb. | see Meaning |
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB(enthalpy, t_dry_bulb)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_ip` and gives its result.

### `PSYCHRO.HUM_RATIO_FROM_REL_HUM`

**In plain words:** Humidity ratio from relative humidity. Returns lb/lb.

**Call:** `=PSYCHRO.HUM_RATIO_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF, -148 to 392. | see Meaning |
| `rel_hum` | number | see Meaning | Relative humidity fraction, 0 to 1. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in psi, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.HUM_RATIO_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_hum_ratio_from_rel_hum_ip` and gives its result.

### `PSYCHRO.HUM_RATIO_FROM_SPECIFIC_HUM`

**In plain words:** Humidity ratio from specific humidity. Returns lb/lb.

**Call:** `=PSYCHRO.HUM_RATIO_FROM_SPECIFIC_HUM(specific_hum)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `specific_hum` | number | see Meaning | Specific humidity in lb/lb, 0 to below 1. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.HUM_RATIO_FROM_SPECIFIC_HUM(specific_hum)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_hum_ratio_from_specific_hum_ip` and gives its result.

### `PSYCHRO.HUM_RATIO_FROM_T_DEW_POINT`

**In plain words:** Humidity ratio from dew-point temperature. Returns lb/lb.

**Call:** `=PSYCHRO.HUM_RATIO_FROM_T_DEW_POINT(t_dew_point, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dew_point` | number | see Meaning | Dew-point temperature in degF, -148 to 392. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in psi, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.HUM_RATIO_FROM_T_DEW_POINT(t_dew_point, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_hum_ratio_from_t_dew_point_ip` and gives its result.

### `PSYCHRO.HUM_RATIO_FROM_T_WET_BULB`

**In plain words:** Humidity ratio from wet-bulb temperature. Returns lb/lb.

**Call:** `=PSYCHRO.HUM_RATIO_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF, -148 to 392. | see Meaning |
| `t_wet_bulb` | number | see Meaning | Wet-bulb temperature in degF, at most the dry bulb. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in psi, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.HUM_RATIO_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_hum_ratio_from_t_wet_bulb_ip` and gives its result.

### `PSYCHRO.HUM_RATIO_FROM_VAP_PRES`

**In plain words:** Humidity ratio from vapour pressure. Returns lb/lb.

**Call:** `=PSYCHRO.HUM_RATIO_FROM_VAP_PRES(vap_pres, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vap_pres` | number | see Meaning | Vapour pressure in psi, 0 or more. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in psi, above the vapour pressure. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.HUM_RATIO_FROM_VAP_PRES(vap_pres, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_hum_ratio_from_vap_pres_ip` and gives its result.

### `PSYCHRO.MOIST_AIR_DENSITY`

**In plain words:** Density of moist air. Returns lb/ft3.

**Call:** `=PSYCHRO.MOIST_AIR_DENSITY(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF. | see Meaning |
| `hum_ratio` | number | see Meaning | Humidity ratio in lb/lb, 0 or more. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in psi, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.MOIST_AIR_DENSITY(t_dry_bulb, hum_ratio, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_moist_air_density_ip` and gives its result.

### `PSYCHRO.MOIST_AIR_ENTHALPY`

**In plain words:** Enthalpy of moist air. Returns Btu/lb.

**Call:** `=PSYCHRO.MOIST_AIR_ENTHALPY(t_dry_bulb, hum_ratio)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF. | see Meaning |
| `hum_ratio` | number | see Meaning | Humidity ratio in lb/lb, 0 or more. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.MOIST_AIR_ENTHALPY(t_dry_bulb, hum_ratio)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_moist_air_enthalpy_ip` and gives its result.

### `PSYCHRO.MOIST_AIR_VOLUME`

**In plain words:** Specific volume of moist air. Returns ft3/lb.

**Call:** `=PSYCHRO.MOIST_AIR_VOLUME(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF. | see Meaning |
| `hum_ratio` | number | see Meaning | Humidity ratio in lb/lb, 0 or more. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in psi, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.MOIST_AIR_VOLUME(t_dry_bulb, hum_ratio, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_moist_air_volume_ip` and gives its result.

### `PSYCHRO.REL_HUM_FROM_HUM_RATIO`

**In plain words:** Relative humidity from humidity ratio. Returns a fraction (1).

**Call:** `=PSYCHRO.REL_HUM_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF, -148 to 392. | see Meaning |
| `hum_ratio` | number | see Meaning | Humidity ratio in lb/lb, 0 or more. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in psi, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.REL_HUM_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_rel_hum_from_hum_ratio_ip` and gives its result.

### `PSYCHRO.REL_HUM_FROM_T_DEW_POINT`

**In plain words:** Relative humidity from dew-point temperature. Returns a fraction (1).

**Call:** `=PSYCHRO.REL_HUM_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF, -148 to 392. | see Meaning |
| `t_dew_point` | number | see Meaning | Dew-point temperature in degF, at most the dry bulb. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.REL_HUM_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_rel_hum_from_t_dew_point_ip` and gives its result.

### `PSYCHRO.REL_HUM_FROM_T_WET_BULB`

**In plain words:** Relative humidity from wet-bulb temperature. Returns a fraction (1).

**Call:** `=PSYCHRO.REL_HUM_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF, -148 to 392. | see Meaning |
| `t_wet_bulb` | number | see Meaning | Wet-bulb temperature in degF, at most the dry bulb. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in psi, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.REL_HUM_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_rel_hum_from_t_wet_bulb_ip` and gives its result.

### `PSYCHRO.REL_HUM_FROM_VAP_PRES`

**In plain words:** Relative humidity from vapour pressure. Returns a fraction (1).

**Call:** `=PSYCHRO.REL_HUM_FROM_VAP_PRES(t_dry_bulb, vap_pres)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF, -148 to 392. | see Meaning |
| `vap_pres` | number | see Meaning | Vapour pressure in psi, 0 or more. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.REL_HUM_FROM_VAP_PRES(t_dry_bulb, vap_pres)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_rel_hum_from_vap_pres_ip` and gives its result.

### `PSYCHRO.SAT_AIR_ENTHALPY`

**In plain words:** Enthalpy of saturated air. Returns Btu/lb.

**Call:** `=PSYCHRO.SAT_AIR_ENTHALPY(t_dry_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF, -148 to 392. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in psi, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SAT_AIR_ENTHALPY(t_dry_bulb, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_sat_air_enthalpy_ip` and gives its result.

### `PSYCHRO.SAT_HUM_RATIO`

**In plain words:** Humidity ratio of saturated air. Returns lb/lb.

**Call:** `=PSYCHRO.SAT_HUM_RATIO(t_dry_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF, -148 to 392. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in psi, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SAT_HUM_RATIO(t_dry_bulb, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_sat_hum_ratio_ip` and gives its result.

### `PSYCHRO.SAT_VAP_PRES`

**In plain words:** Saturation vapour pressure. Returns psi.

**Call:** `=PSYCHRO.SAT_VAP_PRES(t_dry_bulb)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF, -148 to 392. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SAT_VAP_PRES(t_dry_bulb)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_sat_vap_pres_ip` and gives its result.

### `PSYCHRO.SEA_LEVEL_PRESSURE`

**In plain words:** Sea-level pressure from station pressure. Returns psi.

**Call:** `=PSYCHRO.SEA_LEVEL_PRESSURE(station_pressure, altitude, t_dry_bulb)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `station_pressure` | number | see Meaning | Station pressure in psi, above 0. | see Meaning |
| `altitude` | number | see Meaning | Altitude in ft. | see Meaning |
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SEA_LEVEL_PRESSURE(station_pressure, altitude, t_dry_bulb)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_sea_level_pressure_ip` and gives its result.

### `PSYCHRO.SPECIFIC_HUM_FROM_HUM_RATIO`

**In plain words:** Specific humidity from humidity ratio. Returns lb/lb.

**Call:** `=PSYCHRO.SPECIFIC_HUM_FROM_HUM_RATIO(hum_ratio)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hum_ratio` | number | see Meaning | Humidity ratio in lb/lb, 0 or more. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SPECIFIC_HUM_FROM_HUM_RATIO(hum_ratio)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_specific_hum_from_hum_ratio_ip` and gives its result.

### `PSYCHRO.STANDARD_ATM_PRESSURE`

**In plain words:** Standard-atmosphere pressure. Returns psi.

**Call:** `=PSYCHRO.STANDARD_ATM_PRESSURE(altitude)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `altitude` | number | see Meaning | Altitude in ft, below about 145446. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.STANDARD_ATM_PRESSURE(altitude)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_standard_atm_pressure_ip` and gives its result.

### `PSYCHRO.STANDARD_ATM_TEMPERATURE`

**In plain words:** Standard-atmosphere temperature. Returns degF.

**Call:** `=PSYCHRO.STANDARD_ATM_TEMPERATURE(altitude)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `altitude` | number | see Meaning | Altitude in ft. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.STANDARD_ATM_TEMPERATURE(altitude)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_standard_atm_temperature_ip` and gives its result.

### `PSYCHRO.STATION_PRESSURE`

**In plain words:** Station pressure from sea-level pressure. Returns psi.

**Call:** `=PSYCHRO.STATION_PRESSURE(sea_level_pressure, altitude, t_dry_bulb)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sea_level_pressure` | number | see Meaning | Sea-level pressure in psi, above 0. | see Meaning |
| `altitude` | number | see Meaning | Altitude in ft. | see Meaning |
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.STATION_PRESSURE(sea_level_pressure, altitude, t_dry_bulb)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_station_pressure_ip` and gives its result.

### `PSYCHRO.T_DEW_POINT_FROM_HUM_RATIO`

**In plain words:** Dew-point temperature from humidity ratio. Returns degF.

**Call:** `=PSYCHRO.T_DEW_POINT_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF, -148 to 392. | see Meaning |
| `hum_ratio` | number | see Meaning | Humidity ratio in lb/lb, 0 or more. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in psi, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.T_DEW_POINT_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_t_dew_point_from_hum_ratio_ip` and gives its result.

### `PSYCHRO.T_DEW_POINT_FROM_REL_HUM`

**In plain words:** Dew-point temperature from relative humidity. Returns degF.

**Call:** `=PSYCHRO.T_DEW_POINT_FROM_REL_HUM(t_dry_bulb, rel_hum)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF, -148 to 392. | see Meaning |
| `rel_hum` | number | see Meaning | Relative humidity fraction, 0 to 1. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.T_DEW_POINT_FROM_REL_HUM(t_dry_bulb, rel_hum)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_t_dew_point_from_rel_hum_ip` and gives its result.

### `PSYCHRO.T_DEW_POINT_FROM_T_WET_BULB`

**In plain words:** Dew-point temperature from wet-bulb temperature. Returns degF.

**Call:** `=PSYCHRO.T_DEW_POINT_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF, -148 to 392. | see Meaning |
| `t_wet_bulb` | number | see Meaning | Wet-bulb temperature in degF, at most the dry bulb. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in psi, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.T_DEW_POINT_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_t_dew_point_from_t_wet_bulb_ip` and gives its result.

### `PSYCHRO.T_DEW_POINT_FROM_VAP_PRES`

**In plain words:** Dew-point temperature from vapour pressure. Returns degF.

**Call:** `=PSYCHRO.T_DEW_POINT_FROM_VAP_PRES(t_dry_bulb, vap_pres)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF, -148 to 392. | see Meaning |
| `vap_pres` | number | see Meaning | Vapour pressure in psi, inside the saturation range. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.T_DEW_POINT_FROM_VAP_PRES(t_dry_bulb, vap_pres)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_t_dew_point_from_vap_pres_ip` and gives its result.

### `PSYCHRO.T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO`

**In plain words:** Dry-bulb temperature from enthalpy and humidity ratio. Returns degF.

**Call:** `=PSYCHRO.T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO(enthalpy, hum_ratio)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `enthalpy` | number | see Meaning | Enthalpy in Btu/lb. | see Meaning |
| `hum_ratio` | number | see Meaning | Humidity ratio in lb/lb, 0 or more. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO(enthalpy, hum_ratio)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip` and gives its result.

### `PSYCHRO.T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO`

**In plain words:** Dry-bulb temperature from moist-air volume. Returns degF.

**Call:** `=PSYCHRO.T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO(volume, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `volume` | number | see Meaning | Specific volume in ft3/lb. | see Meaning |
| `hum_ratio` | number | see Meaning | Humidity ratio in lb/lb, 0 or more. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in psi, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO(volume, hum_ratio, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip` and gives its result.

### `PSYCHRO.T_FAHRENHEIT_FROM_T_RANKINE`

**In plain words:** Temperature in degrees Fahrenheit from degrees Rankine. Returns degF.

**Call:** `=PSYCHRO.T_FAHRENHEIT_FROM_T_RANKINE(t_rankine)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_rankine` | number | see Meaning | Temperature in degR. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.T_FAHRENHEIT_FROM_T_RANKINE(t_rankine)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_t_fahrenheit_from_t_rankine_ip` and gives its result.

### `PSYCHRO.T_RANKINE_FROM_T_FAHRENHEIT`

**In plain words:** Temperature in degrees Rankine from degrees Fahrenheit. Returns degR.

**Call:** `=PSYCHRO.T_RANKINE_FROM_T_FAHRENHEIT(t_fahrenheit)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_fahrenheit` | number | see Meaning | Temperature in degF. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.T_RANKINE_FROM_T_FAHRENHEIT(t_fahrenheit)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_t_rankine_from_t_fahrenheit_ip` and gives its result.

### `PSYCHRO.T_WET_BULB_FROM_HUM_RATIO`

**In plain words:** Wet-bulb temperature from humidity ratio. Returns degF.

**Call:** `=PSYCHRO.T_WET_BULB_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF, -148 to 392. | see Meaning |
| `hum_ratio` | number | see Meaning | Humidity ratio in lb/lb, 0 or more. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in psi, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.T_WET_BULB_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_t_wet_bulb_from_hum_ratio_ip` and gives its result.

### `PSYCHRO.T_WET_BULB_FROM_REL_HUM`

**In plain words:** Wet-bulb temperature from relative humidity. Returns degF.

**Call:** `=PSYCHRO.T_WET_BULB_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF, -148 to 392. | see Meaning |
| `rel_hum` | number | see Meaning | Relative humidity fraction, 0 to 1. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in psi, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.T_WET_BULB_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_t_wet_bulb_from_rel_hum_ip` and gives its result.

### `PSYCHRO.T_WET_BULB_FROM_T_DEW_POINT`

**In plain words:** Wet-bulb temperature from dew-point temperature. Returns degF.

**Call:** `=PSYCHRO.T_WET_BULB_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF, -148 to 392. | see Meaning |
| `t_dew_point` | number | see Meaning | Dew-point temperature in degF, at most the dry bulb. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in psi, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.T_WET_BULB_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_t_wet_bulb_from_t_dew_point_ip` and gives its result.

### `PSYCHRO.VAP_PRES_FROM_HUM_RATIO`

**In plain words:** Vapour pressure from humidity ratio. Returns psi.

**Call:** `=PSYCHRO.VAP_PRES_FROM_HUM_RATIO(hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hum_ratio` | number | see Meaning | Humidity ratio in lb/lb, 0 or more. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in psi, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.VAP_PRES_FROM_HUM_RATIO(hum_ratio, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_vap_pres_from_hum_ratio_ip` and gives its result.

### `PSYCHRO.VAP_PRES_FROM_REL_HUM`

**In plain words:** Vapour pressure from relative humidity. Returns psi.

**Call:** `=PSYCHRO.VAP_PRES_FROM_REL_HUM(t_dry_bulb, rel_hum)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF, -148 to 392. | see Meaning |
| `rel_hum` | number | see Meaning | Relative humidity fraction, 0 to 1. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.VAP_PRES_FROM_REL_HUM(t_dry_bulb, rel_hum)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_vap_pres_from_rel_hum_ip` and gives its result.

### `PSYCHRO.VAP_PRES_FROM_T_DEW_POINT`

**In plain words:** Vapour pressure from dew-point temperature. Returns psi.

**Call:** `=PSYCHRO.VAP_PRES_FROM_T_DEW_POINT(t_dew_point)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dew_point` | number | see Meaning | Dew-point temperature in degF, -148 to 392. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.VAP_PRES_FROM_T_DEW_POINT(t_dew_point)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_vap_pres_from_t_dew_point_ip` and gives its result.

### `PSYCHRO.VAPOR_PRESSURE_DEFICIT`

**In plain words:** Saturation vapour pressure minus vapour pressure. Returns psi.

**Call:** `=PSYCHRO.VAPOR_PRESSURE_DEFICIT(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF, -148 to 392. | see Meaning |
| `hum_ratio` | number | see Meaning | Humidity ratio in lb/lb, 0 or more. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in psi, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.VAPOR_PRESSURE_DEFICIT(t_dry_bulb, hum_ratio, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_vapor_pressure_deficit_ip` and gives its result.

### `PSYCHRO.SI_CALC_FROM_REL_HUM`

**In plain words:** All SI moist-air properties from relative humidity. Row: hum_ratio kg/kg, t_wet_bulb degC, t_dew_point degC, vap_pres Pa, enthalpy J/kg, volume m3/kg, degree_of_saturation.

**Call:** `=PSYCHRO.SI_CALC_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `rel_hum` | number | see Meaning | Relative humidity fraction, 0 to 1. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in Pa, above 0. | see Meaning |

**Result:** a row of 7 numbers

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI_CALC_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_calc_from_rel_hum_si` and gives its result.

### `PSYCHRO.SI_CALC_FROM_T_DEW_POINT`

**In plain words:** All SI moist-air properties from dew-point temperature. Row: hum_ratio kg/kg, t_wet_bulb degC, rel_hum, vap_pres Pa, enthalpy J/kg, volume m3/kg, degree_of_saturation.

**Call:** `=PSYCHRO.SI_CALC_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `t_dew_point` | number | see Meaning | Dew-point temperature in degC, at most the dry bulb. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in Pa, above 0. | see Meaning |

**Result:** a row of 7 numbers

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI_CALC_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_calc_from_t_dew_point_si` and gives its result.

### `PSYCHRO.SI_CALC_FROM_T_WET_BULB`

**In plain words:** All SI moist-air properties from wet-bulb temperature. Row: hum_ratio kg/kg, t_dew_point degC, rel_hum, vap_pres Pa, enthalpy J/kg, volume m3/kg, degree_of_saturation.

**Call:** `=PSYCHRO.SI_CALC_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `t_wet_bulb` | number | see Meaning | Wet-bulb temperature in degC, at most the dry bulb. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in Pa, above 0. | see Meaning |

**Result:** a row of 7 numbers

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI_CALC_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_calc_from_t_wet_bulb_si` and gives its result.

### `PSYCHRO.SI_DEGREE_OF_SATURATION`

**In plain words:** SI humidity ratio divided by saturated humidity ratio. Returns a fraction (1).

**Call:** `=PSYCHRO.SI_DEGREE_OF_SATURATION(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `hum_ratio` | number | see Meaning | Humidity ratio in kg/kg, 0 or more. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI_DEGREE_OF_SATURATION(t_dry_bulb, hum_ratio, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_degree_of_saturation_si` and gives its result.

### `PSYCHRO.SI_DRY_AIR_DENSITY`

**In plain words:** Density of dry air. Returns kg/m3.

**Call:** `=PSYCHRO.SI_DRY_AIR_DENSITY(t_dry_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI_DRY_AIR_DENSITY(t_dry_bulb, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_dry_air_density_si` and gives its result.

### `PSYCHRO.SI_DRY_AIR_ENTHALPY`

**In plain words:** Enthalpy of dry air. Returns J/kg.

**Call:** `=PSYCHRO.SI_DRY_AIR_ENTHALPY(t_dry_bulb)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI_DRY_AIR_ENTHALPY(t_dry_bulb)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_dry_air_enthalpy_si` and gives its result.

### `PSYCHRO.SI_DRY_AIR_VOLUME`

**In plain words:** Specific volume of dry air. Returns m3/kg.

**Call:** `=PSYCHRO.SI_DRY_AIR_VOLUME(t_dry_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI_DRY_AIR_VOLUME(t_dry_bulb, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_dry_air_volume_si` and gives its result.

### `PSYCHRO.SI_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB`

**In plain words:** Humidity ratio from enthalpy and dry-bulb temperature. Returns kg/kg.

**Call:** `=PSYCHRO.SI_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB(enthalpy, t_dry_bulb)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `enthalpy` | number | see Meaning | Enthalpy in J/kg. | see Meaning |
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB(enthalpy, t_dry_bulb)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_si` and gives its result.

### `PSYCHRO.SI_HUM_RATIO_FROM_REL_HUM`

**In plain words:** Humidity ratio from relative humidity. Returns kg/kg.

**Call:** `=PSYCHRO.SI_HUM_RATIO_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `rel_hum` | number | see Meaning | Relative humidity fraction, 0 to 1. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI_HUM_RATIO_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_hum_ratio_from_rel_hum_si` and gives its result.

### `PSYCHRO.SI_HUM_RATIO_FROM_SPECIFIC_HUM`

**In plain words:** Humidity ratio from specific humidity. Returns kg/kg.

**Call:** `=PSYCHRO.SI_HUM_RATIO_FROM_SPECIFIC_HUM(specific_hum)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `specific_hum` | number | see Meaning | Specific humidity in kg/kg, 0 to below 1. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI_HUM_RATIO_FROM_SPECIFIC_HUM(specific_hum)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_hum_ratio_from_specific_hum_si` and gives its result.

### `PSYCHRO.SI_HUM_RATIO_FROM_T_DEW_POINT`

**In plain words:** Humidity ratio from dew-point temperature. Returns kg/kg.

**Call:** `=PSYCHRO.SI_HUM_RATIO_FROM_T_DEW_POINT(t_dew_point, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dew_point` | number | see Meaning | Dew-point temperature in degC, -100 to 200. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI_HUM_RATIO_FROM_T_DEW_POINT(t_dew_point, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_hum_ratio_from_t_dew_point_si` and gives its result.

### `PSYCHRO.SI_HUM_RATIO_FROM_T_WET_BULB`

**In plain words:** Humidity ratio from wet-bulb temperature. Returns kg/kg.

**Call:** `=PSYCHRO.SI_HUM_RATIO_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC. | see Meaning |
| `t_wet_bulb` | number | see Meaning | Wet-bulb temperature in degC, at most the dry bulb. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI_HUM_RATIO_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_hum_ratio_from_t_wet_bulb_si` and gives its result.

### `PSYCHRO.SI_HUM_RATIO_FROM_VAP_PRES`

**In plain words:** Humidity ratio from vapour pressure. Returns kg/kg.

**Call:** `=PSYCHRO.SI_HUM_RATIO_FROM_VAP_PRES(vap_pres, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vap_pres` | number | see Meaning | Vapour pressure in Pa, 0 or more. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in Pa, above the vapour pressure. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI_HUM_RATIO_FROM_VAP_PRES(vap_pres, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_hum_ratio_from_vap_pres_si` and gives its result.

### `PSYCHRO.SI_MOIST_AIR_DENSITY`

**In plain words:** Density of moist air. Returns kg/m3.

**Call:** `=PSYCHRO.SI_MOIST_AIR_DENSITY(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC. | see Meaning |
| `hum_ratio` | number | see Meaning | Humidity ratio in kg/kg, 0 or more. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI_MOIST_AIR_DENSITY(t_dry_bulb, hum_ratio, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_moist_air_density_si` and gives its result.

### `PSYCHRO.SI_MOIST_AIR_ENTHALPY`

**In plain words:** Enthalpy of moist air. Returns J/kg.

**Call:** `=PSYCHRO.SI_MOIST_AIR_ENTHALPY(t_dry_bulb, hum_ratio)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC. | see Meaning |
| `hum_ratio` | number | see Meaning | Humidity ratio in kg/kg, 0 or more. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI_MOIST_AIR_ENTHALPY(t_dry_bulb, hum_ratio)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_moist_air_enthalpy_si` and gives its result.

### `PSYCHRO.SI_MOIST_AIR_VOLUME`

**In plain words:** Specific volume of moist air. Returns m3/kg.

**Call:** `=PSYCHRO.SI_MOIST_AIR_VOLUME(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC. | see Meaning |
| `hum_ratio` | number | see Meaning | Humidity ratio in kg/kg, 0 or more. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI_MOIST_AIR_VOLUME(t_dry_bulb, hum_ratio, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_moist_air_volume_si` and gives its result.

### `PSYCHRO.SI_REL_HUM_FROM_HUM_RATIO`

**In plain words:** Relative humidity from humidity ratio. Returns a fraction (1).

**Call:** `=PSYCHRO.SI_REL_HUM_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `hum_ratio` | number | see Meaning | Humidity ratio in kg/kg, 0 or more. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI_REL_HUM_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_rel_hum_from_hum_ratio_si` and gives its result.

### `PSYCHRO.SI_REL_HUM_FROM_T_DEW_POINT`

**In plain words:** Relative humidity from dew-point temperature. Returns a fraction (1).

**Call:** `=PSYCHRO.SI_REL_HUM_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `t_dew_point` | number | see Meaning | Dew-point temperature in degC, at most the dry bulb. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI_REL_HUM_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_rel_hum_from_t_dew_point_si` and gives its result.

### `PSYCHRO.SI_REL_HUM_FROM_T_WET_BULB`

**In plain words:** Relative humidity from wet-bulb temperature. Returns a fraction (1).

**Call:** `=PSYCHRO.SI_REL_HUM_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `t_wet_bulb` | number | see Meaning | Wet-bulb temperature in degC, at most the dry bulb. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI_REL_HUM_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_rel_hum_from_t_wet_bulb_si` and gives its result.

### `PSYCHRO.SI_REL_HUM_FROM_VAP_PRES`

**In plain words:** Relative humidity from vapour pressure. Returns a fraction (1).

**Call:** `=PSYCHRO.SI_REL_HUM_FROM_VAP_PRES(t_dry_bulb, vap_pres)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `vap_pres` | number | see Meaning | Vapour pressure in Pa, 0 or more. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI_REL_HUM_FROM_VAP_PRES(t_dry_bulb, vap_pres)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_rel_hum_from_vap_pres_si` and gives its result.

### `PSYCHRO.SI_SAT_AIR_ENTHALPY`

**In plain words:** Enthalpy of saturated air. Returns J/kg.

**Call:** `=PSYCHRO.SI_SAT_AIR_ENTHALPY(t_dry_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI_SAT_AIR_ENTHALPY(t_dry_bulb, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_sat_air_enthalpy_si` and gives its result.

### `PSYCHRO.SI_SAT_HUM_RATIO`

**In plain words:** Humidity ratio of saturated air. Returns kg/kg.

**Call:** `=PSYCHRO.SI_SAT_HUM_RATIO(t_dry_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI_SAT_HUM_RATIO(t_dry_bulb, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_sat_hum_ratio_si` and gives its result.

### `PSYCHRO.SI_SAT_VAP_PRES`

**In plain words:** Saturation vapour pressure. Returns Pa.

**Call:** `=PSYCHRO.SI_SAT_VAP_PRES(t_dry_bulb)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC, -100 to 200. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI_SAT_VAP_PRES(t_dry_bulb)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_sat_vap_pres_si` and gives its result.

### `PSYCHRO.SI_SEA_LEVEL_PRESSURE`

**In plain words:** Sea-level pressure from station pressure. Returns Pa.

**Call:** `=PSYCHRO.SI_SEA_LEVEL_PRESSURE(station_pressure, altitude, t_dry_bulb)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `station_pressure` | number | see Meaning | Station pressure in Pa, above 0. | see Meaning |
| `altitude` | number | see Meaning | Altitude in m. | see Meaning |
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI_SEA_LEVEL_PRESSURE(station_pressure, altitude, t_dry_bulb)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_sea_level_pressure_si` and gives its result.

### `PSYCHRO.SI_SPECIFIC_HUM_FROM_HUM_RATIO`

**In plain words:** Specific humidity from humidity ratio. Returns kg/kg.

**Call:** `=PSYCHRO.SI_SPECIFIC_HUM_FROM_HUM_RATIO(hum_ratio)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hum_ratio` | number | see Meaning | Humidity ratio in kg/kg, 0 or more. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI_SPECIFIC_HUM_FROM_HUM_RATIO(hum_ratio)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_specific_hum_from_hum_ratio_si` and gives its result.

### `PSYCHRO.SI_STANDARD_ATM_PRESSURE`

**In plain words:** Standard-atmosphere pressure. Returns Pa.

**Call:** `=PSYCHRO.SI_STANDARD_ATM_PRESSURE(altitude)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `altitude` | number | see Meaning | Altitude in m, below about 44307. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI_STANDARD_ATM_PRESSURE(altitude)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_standard_atm_pressure_si` and gives its result.

### `PSYCHRO.SI_STANDARD_ATM_TEMPERATURE`

**In plain words:** Standard-atmosphere temperature. Returns degC.

**Call:** `=PSYCHRO.SI_STANDARD_ATM_TEMPERATURE(altitude)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `altitude` | number | see Meaning | Altitude in m. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI_STANDARD_ATM_TEMPERATURE(altitude)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_standard_atm_temperature_si` and gives its result.

### `PSYCHRO.SI_STATION_PRESSURE`

**In plain words:** Station pressure from sea-level pressure. Returns Pa.

**Call:** `=PSYCHRO.SI_STATION_PRESSURE(sea_level_pressure, altitude, t_dry_bulb)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sea_level_pressure` | number | see Meaning | Sea-level pressure in Pa, above 0. | see Meaning |
| `altitude` | number | see Meaning | Altitude in m. | see Meaning |
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI_STATION_PRESSURE(sea_level_pressure, altitude, t_dry_bulb)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_station_pressure_si` and gives its result.

### `PSYCHRO.SI_T_CELSIUS_FROM_T_KELVIN`

**In plain words:** Temperature in degrees Celsius from kelvin. Returns degC.

**Call:** `=PSYCHRO.SI_T_CELSIUS_FROM_T_KELVIN(t_kelvin)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_kelvin` | number | see Meaning | Temperature in K. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI_T_CELSIUS_FROM_T_KELVIN(t_kelvin)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_t_celsius_from_t_kelvin_si` and gives its result.

### `PSYCHRO.SI_T_DEW_POINT_FROM_HUM_RATIO`

**In plain words:** Dew-point temperature from humidity ratio. Returns degC.

**Call:** `=PSYCHRO.SI_T_DEW_POINT_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `hum_ratio` | number | see Meaning | Humidity ratio in kg/kg, 0 or more. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI_T_DEW_POINT_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_t_dew_point_from_hum_ratio_si` and gives its result.

### `PSYCHRO.SI_T_DEW_POINT_FROM_REL_HUM`

**In plain words:** Dew-point temperature from relative humidity. Returns degC.

**Call:** `=PSYCHRO.SI_T_DEW_POINT_FROM_REL_HUM(t_dry_bulb, rel_hum)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `rel_hum` | number | see Meaning | Relative humidity fraction, 0 to 1. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI_T_DEW_POINT_FROM_REL_HUM(t_dry_bulb, rel_hum)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_t_dew_point_from_rel_hum_si` and gives its result.

### `PSYCHRO.SI_T_DEW_POINT_FROM_T_WET_BULB`

**In plain words:** Dew-point temperature from wet-bulb temperature. Returns degC.

**Call:** `=PSYCHRO.SI_T_DEW_POINT_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `t_wet_bulb` | number | see Meaning | Wet-bulb temperature in degC, at most the dry bulb. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI_T_DEW_POINT_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_t_dew_point_from_t_wet_bulb_si` and gives its result.

### `PSYCHRO.SI_T_DEW_POINT_FROM_VAP_PRES`

**In plain words:** Dew-point temperature from vapour pressure. Returns degC.

**Call:** `=PSYCHRO.SI_T_DEW_POINT_FROM_VAP_PRES(t_dry_bulb, vap_pres)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `vap_pres` | number | see Meaning | Vapour pressure in Pa, inside the saturation range. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI_T_DEW_POINT_FROM_VAP_PRES(t_dry_bulb, vap_pres)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_t_dew_point_from_vap_pres_si` and gives its result.

### `PSYCHRO.SI_T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO`

**In plain words:** Dry-bulb temperature from enthalpy and humidity ratio. Returns degC.

**Call:** `=PSYCHRO.SI_T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO(enthalpy, hum_ratio)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `enthalpy` | number | see Meaning | Enthalpy in J/kg. | see Meaning |
| `hum_ratio` | number | see Meaning | Humidity ratio in kg/kg, 0 or more. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI_T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO(enthalpy, hum_ratio)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si` and gives its result.

### `PSYCHRO.SI_T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO`

**In plain words:** Dry-bulb temperature from moist-air volume. Returns degC.

**Call:** `=PSYCHRO.SI_T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO(volume, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `volume` | number | see Meaning | Specific volume in m3/kg. | see Meaning |
| `hum_ratio` | number | see Meaning | Humidity ratio in kg/kg, 0 or more. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI_T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO(volume, hum_ratio, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_si` and gives its result.

### `PSYCHRO.SI_T_KELVIN_FROM_T_CELSIUS`

**In plain words:** Temperature in kelvin from degrees Celsius. Returns K.

**Call:** `=PSYCHRO.SI_T_KELVIN_FROM_T_CELSIUS(t_celsius)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_celsius` | number | see Meaning | Temperature in degC. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI_T_KELVIN_FROM_T_CELSIUS(t_celsius)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_t_kelvin_from_t_celsius_si` and gives its result.

### `PSYCHRO.SI_T_WET_BULB_FROM_HUM_RATIO`

**In plain words:** Wet-bulb temperature from humidity ratio. Returns degC.

**Call:** `=PSYCHRO.SI_T_WET_BULB_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `hum_ratio` | number | see Meaning | Humidity ratio in kg/kg, 0 or more. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI_T_WET_BULB_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_t_wet_bulb_from_hum_ratio_si` and gives its result.

### `PSYCHRO.SI_T_WET_BULB_FROM_REL_HUM`

**In plain words:** Wet-bulb temperature from relative humidity. Returns degC.

**Call:** `=PSYCHRO.SI_T_WET_BULB_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `rel_hum` | number | see Meaning | Relative humidity fraction, 0 to 1. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI_T_WET_BULB_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_t_wet_bulb_from_rel_hum_si` and gives its result.

### `PSYCHRO.SI_T_WET_BULB_FROM_T_DEW_POINT`

**In plain words:** Wet-bulb temperature from dew-point temperature. Returns degC.

**Call:** `=PSYCHRO.SI_T_WET_BULB_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `t_dew_point` | number | see Meaning | Dew-point temperature in degC, at most the dry bulb. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI_T_WET_BULB_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_t_wet_bulb_from_t_dew_point_si` and gives its result.

### `PSYCHRO.SI_VAP_PRES_FROM_HUM_RATIO`

**In plain words:** Vapour pressure from humidity ratio. Returns Pa.

**Call:** `=PSYCHRO.SI_VAP_PRES_FROM_HUM_RATIO(hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hum_ratio` | number | see Meaning | Humidity ratio in kg/kg, 0 or more. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI_VAP_PRES_FROM_HUM_RATIO(hum_ratio, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_vap_pres_from_hum_ratio_si` and gives its result.

### `PSYCHRO.SI_VAP_PRES_FROM_REL_HUM`

**In plain words:** Vapour pressure from relative humidity. Returns Pa.

**Call:** `=PSYCHRO.SI_VAP_PRES_FROM_REL_HUM(t_dry_bulb, rel_hum)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `rel_hum` | number | see Meaning | Relative humidity fraction, 0 to 1. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI_VAP_PRES_FROM_REL_HUM(t_dry_bulb, rel_hum)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_vap_pres_from_rel_hum_si` and gives its result.

### `PSYCHRO.SI_VAP_PRES_FROM_T_DEW_POINT`

**In plain words:** Vapour pressure from dew-point temperature. Returns Pa.

**Call:** `=PSYCHRO.SI_VAP_PRES_FROM_T_DEW_POINT(t_dew_point)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dew_point` | number | see Meaning | Dew-point temperature in degC, -100 to 200. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI_VAP_PRES_FROM_T_DEW_POINT(t_dew_point)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_vap_pres_from_t_dew_point_si` and gives its result.

### `PSYCHRO.SI_VAPOR_PRESSURE_DEFICIT`

**In plain words:** Saturation vapour pressure minus vapour pressure. Returns Pa.

**Call:** `=PSYCHRO.SI_VAPOR_PRESSURE_DEFICIT(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `hum_ratio` | number | see Meaning | Humidity ratio in kg/kg, 0 or more. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI_VAPOR_PRESSURE_DEFICIT(t_dry_bulb, hum_ratio, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_vapor_pressure_deficit_si` and gives its result.

### `PSYCHRO.IP32_CALC_FROM_REL_HUM`

**In plain words:** All IP moist-air properties from relative humidity. Row: hum_ratio lb/lb, t_wet_bulb degF, t_dew_point degF, vap_pres psi, enthalpy Btu/lb, volume ft3/lb, degree_of_saturation.

**Call:** `=PSYCHRO.IP32_CALC_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF, -148 to 392. | see Meaning |
| `rel_hum` | number | see Meaning | Relative humidity fraction, 0 to 1. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in psi, above 0. | see Meaning |

**Result:** a row of 7 numbers

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.IP32_CALC_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_calc_from_rel_hum_ip_f32` and gives its result.

### `PSYCHRO.IP32_CALC_FROM_T_DEW_POINT`

**In plain words:** All IP moist-air properties from dew-point temperature. Row: hum_ratio lb/lb, t_wet_bulb degF, rel_hum, vap_pres psi, enthalpy Btu/lb, volume ft3/lb, degree_of_saturation.

**Call:** `=PSYCHRO.IP32_CALC_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF, -148 to 392. | see Meaning |
| `t_dew_point` | number | see Meaning | Dew-point temperature in degF, -148 to 392, at most the dry bulb. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in psi, above 0. | see Meaning |

**Result:** a row of 7 numbers

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.IP32_CALC_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_calc_from_t_dew_point_ip_f32` and gives its result.

### `PSYCHRO.IP32_CALC_FROM_T_WET_BULB`

**In plain words:** All IP moist-air properties from wet-bulb temperature. Row: hum_ratio lb/lb, t_dew_point degF, rel_hum, vap_pres psi, enthalpy Btu/lb, volume ft3/lb, degree_of_saturation.

**Call:** `=PSYCHRO.IP32_CALC_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF, -148 to 392. | see Meaning |
| `t_wet_bulb` | number | see Meaning | Wet-bulb temperature in degF, -148 to 392, at most the dry bulb. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in psi, above 0. | see Meaning |

**Result:** a row of 7 numbers

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.IP32_CALC_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_calc_from_t_wet_bulb_ip_f32` and gives its result.

### `PSYCHRO.IP32_DEGREE_OF_SATURATION`

**In plain words:** IP humidity ratio divided by saturated humidity ratio. Returns degree of saturation, dimensionless (1).

**Call:** `=PSYCHRO.IP32_DEGREE_OF_SATURATION(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF, -148 to 392. | see Meaning |
| `hum_ratio` | number | see Meaning | Humidity ratio in lb/lb, 0 or more; floored at 1e-7. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in psi, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.IP32_DEGREE_OF_SATURATION(t_dry_bulb, hum_ratio, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_degree_of_saturation_ip_f32` and gives its result.

### `PSYCHRO.IP32_DRY_AIR_DENSITY`

**In plain words:** Density of dry air. Returns lb/ft3.

**Call:** `=PSYCHRO.IP32_DRY_AIR_DENSITY(t_dry_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in psi, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.IP32_DRY_AIR_DENSITY(t_dry_bulb, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_dry_air_density_ip_f32` and gives its result.

### `PSYCHRO.IP32_DRY_AIR_ENTHALPY`

**In plain words:** Enthalpy of dry air. Returns Btu/lb.

**Call:** `=PSYCHRO.IP32_DRY_AIR_ENTHALPY(t_dry_bulb)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.IP32_DRY_AIR_ENTHALPY(t_dry_bulb)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_dry_air_enthalpy_ip_f32` and gives its result.

### `PSYCHRO.IP32_DRY_AIR_VOLUME`

**In plain words:** Specific volume of dry air. Returns ft3/lb.

**Call:** `=PSYCHRO.IP32_DRY_AIR_VOLUME(t_dry_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in psi, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.IP32_DRY_AIR_VOLUME(t_dry_bulb, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_dry_air_volume_ip_f32` and gives its result.

### `PSYCHRO.IP32_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB`

**In plain words:** Humidity ratio from enthalpy and dry-bulb temperature. Returns lb/lb.

**Call:** `=PSYCHRO.IP32_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB(enthalpy, t_dry_bulb)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `enthalpy` | number | see Meaning | Enthalpy in Btu/lb. | see Meaning |
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.IP32_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB(enthalpy, t_dry_bulb)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_ip_f32` and gives its result.

### `PSYCHRO.IP32_HUM_RATIO_FROM_REL_HUM`

**In plain words:** Humidity ratio from relative humidity. Returns lb/lb.

**Call:** `=PSYCHRO.IP32_HUM_RATIO_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF, -148 to 392. | see Meaning |
| `rel_hum` | number | see Meaning | Relative humidity fraction, 0 to 1. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in psi, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.IP32_HUM_RATIO_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_hum_ratio_from_rel_hum_ip_f32` and gives its result.

### `PSYCHRO.IP32_HUM_RATIO_FROM_SPECIFIC_HUM`

**In plain words:** Humidity ratio from specific humidity. Returns lb/lb.

**Call:** `=PSYCHRO.IP32_HUM_RATIO_FROM_SPECIFIC_HUM(specific_hum)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `specific_hum` | number | see Meaning | Specific humidity in lb/lb, 0 to below 1. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.IP32_HUM_RATIO_FROM_SPECIFIC_HUM(specific_hum)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_hum_ratio_from_specific_hum_ip_f32` and gives its result.

### `PSYCHRO.IP32_HUM_RATIO_FROM_T_DEW_POINT`

**In plain words:** Humidity ratio from dew-point temperature. Returns lb/lb.

**Call:** `=PSYCHRO.IP32_HUM_RATIO_FROM_T_DEW_POINT(t_dew_point, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dew_point` | number | see Meaning | Dew-point temperature in degF, -148 to 392. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in psi, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.IP32_HUM_RATIO_FROM_T_DEW_POINT(t_dew_point, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_hum_ratio_from_t_dew_point_ip_f32` and gives its result.

### `PSYCHRO.IP32_HUM_RATIO_FROM_T_WET_BULB`

**In plain words:** Humidity ratio from wet-bulb temperature. Returns lb/lb.

**Call:** `=PSYCHRO.IP32_HUM_RATIO_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF, -148 to 392. | see Meaning |
| `t_wet_bulb` | number | see Meaning | Wet-bulb temperature in degF, at most the dry bulb. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in psi, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.IP32_HUM_RATIO_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_hum_ratio_from_t_wet_bulb_ip_f32` and gives its result.

### `PSYCHRO.IP32_HUM_RATIO_FROM_VAP_PRES`

**In plain words:** Humidity ratio from vapour pressure. Returns lb/lb.

**Call:** `=PSYCHRO.IP32_HUM_RATIO_FROM_VAP_PRES(vap_pres, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vap_pres` | number | see Meaning | Vapour pressure in psi, 0 or more. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in psi, above the vapour pressure. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.IP32_HUM_RATIO_FROM_VAP_PRES(vap_pres, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_hum_ratio_from_vap_pres_ip_f32` and gives its result.

### `PSYCHRO.IP32_MOIST_AIR_DENSITY`

**In plain words:** Density of moist air. Returns lb/ft3.

**Call:** `=PSYCHRO.IP32_MOIST_AIR_DENSITY(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF. | see Meaning |
| `hum_ratio` | number | see Meaning | Humidity ratio in lb/lb, 0 or more. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in psi, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.IP32_MOIST_AIR_DENSITY(t_dry_bulb, hum_ratio, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_moist_air_density_ip_f32` and gives its result.

### `PSYCHRO.IP32_MOIST_AIR_ENTHALPY`

**In plain words:** Enthalpy of moist air. Returns Btu/lb.

**Call:** `=PSYCHRO.IP32_MOIST_AIR_ENTHALPY(t_dry_bulb, hum_ratio)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF. | see Meaning |
| `hum_ratio` | number | see Meaning | Humidity ratio in lb/lb, 0 or more. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.IP32_MOIST_AIR_ENTHALPY(t_dry_bulb, hum_ratio)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_moist_air_enthalpy_ip_f32` and gives its result.

### `PSYCHRO.IP32_MOIST_AIR_VOLUME`

**In plain words:** Specific volume of moist air. Returns ft3/lb.

**Call:** `=PSYCHRO.IP32_MOIST_AIR_VOLUME(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF. | see Meaning |
| `hum_ratio` | number | see Meaning | Humidity ratio in lb/lb, 0 or more. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in psi, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.IP32_MOIST_AIR_VOLUME(t_dry_bulb, hum_ratio, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_moist_air_volume_ip_f32` and gives its result.

### `PSYCHRO.IP32_REL_HUM_FROM_HUM_RATIO`

**In plain words:** Relative humidity from humidity ratio. Returns a fraction (1).

**Call:** `=PSYCHRO.IP32_REL_HUM_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF, -148 to 392. | see Meaning |
| `hum_ratio` | number | see Meaning | Humidity ratio in lb/lb, 0 or more. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in psi, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.IP32_REL_HUM_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_rel_hum_from_hum_ratio_ip_f32` and gives its result.

### `PSYCHRO.IP32_REL_HUM_FROM_T_DEW_POINT`

**In plain words:** Relative humidity from dew-point temperature. Returns a fraction (1).

**Call:** `=PSYCHRO.IP32_REL_HUM_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF, -148 to 392. | see Meaning |
| `t_dew_point` | number | see Meaning | Dew-point temperature in degF, at most the dry bulb. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.IP32_REL_HUM_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_rel_hum_from_t_dew_point_ip_f32` and gives its result.

### `PSYCHRO.IP32_REL_HUM_FROM_T_WET_BULB`

**In plain words:** Relative humidity from wet-bulb temperature. Returns a fraction (1).

**Call:** `=PSYCHRO.IP32_REL_HUM_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF, -148 to 392. | see Meaning |
| `t_wet_bulb` | number | see Meaning | Wet-bulb temperature in degF, at most the dry bulb. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in psi, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.IP32_REL_HUM_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_rel_hum_from_t_wet_bulb_ip_f32` and gives its result.

### `PSYCHRO.IP32_REL_HUM_FROM_VAP_PRES`

**In plain words:** Relative humidity from vapour pressure. Returns a fraction (1).

**Call:** `=PSYCHRO.IP32_REL_HUM_FROM_VAP_PRES(t_dry_bulb, vap_pres)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF, -148 to 392. | see Meaning |
| `vap_pres` | number | see Meaning | Vapour pressure in psi, 0 or more. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.IP32_REL_HUM_FROM_VAP_PRES(t_dry_bulb, vap_pres)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_rel_hum_from_vap_pres_ip_f32` and gives its result.

### `PSYCHRO.IP32_SAT_AIR_ENTHALPY`

**In plain words:** Enthalpy of saturated air. Returns Btu/lb.

**Call:** `=PSYCHRO.IP32_SAT_AIR_ENTHALPY(t_dry_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF, -148 to 392. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in psi, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.IP32_SAT_AIR_ENTHALPY(t_dry_bulb, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_sat_air_enthalpy_ip_f32` and gives its result.

### `PSYCHRO.IP32_SAT_HUM_RATIO`

**In plain words:** Humidity ratio of saturated air. Returns lb/lb.

**Call:** `=PSYCHRO.IP32_SAT_HUM_RATIO(t_dry_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF, -148 to 392. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in psi, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.IP32_SAT_HUM_RATIO(t_dry_bulb, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_sat_hum_ratio_ip_f32` and gives its result.

### `PSYCHRO.IP32_SAT_VAP_PRES`

**In plain words:** Saturation vapour pressure. Returns psi.

**Call:** `=PSYCHRO.IP32_SAT_VAP_PRES(t_dry_bulb)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF, -148 to 392. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.IP32_SAT_VAP_PRES(t_dry_bulb)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_sat_vap_pres_ip_f32` and gives its result.

### `PSYCHRO.IP32_SEA_LEVEL_PRESSURE`

**In plain words:** Sea-level pressure from station pressure. Returns psi.

**Call:** `=PSYCHRO.IP32_SEA_LEVEL_PRESSURE(station_pressure, altitude, t_dry_bulb)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `station_pressure` | number | see Meaning | Station pressure in psi, above 0. | see Meaning |
| `altitude` | number | see Meaning | Altitude in ft. | see Meaning |
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.IP32_SEA_LEVEL_PRESSURE(station_pressure, altitude, t_dry_bulb)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_sea_level_pressure_ip_f32` and gives its result.

### `PSYCHRO.IP32_SPECIFIC_HUM_FROM_HUM_RATIO`

**In plain words:** Specific humidity from humidity ratio. Returns lb/lb.

**Call:** `=PSYCHRO.IP32_SPECIFIC_HUM_FROM_HUM_RATIO(hum_ratio)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hum_ratio` | number | see Meaning | Humidity ratio in lb/lb, 0 or more. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.IP32_SPECIFIC_HUM_FROM_HUM_RATIO(hum_ratio)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_specific_hum_from_hum_ratio_ip_f32` and gives its result.

### `PSYCHRO.IP32_STANDARD_ATM_PRESSURE`

**In plain words:** Standard-atmosphere pressure. Returns psi.

**Call:** `=PSYCHRO.IP32_STANDARD_ATM_PRESSURE(altitude)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `altitude` | number | see Meaning | Altitude in ft, below about 145446. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.IP32_STANDARD_ATM_PRESSURE(altitude)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_standard_atm_pressure_ip_f32` and gives its result.

### `PSYCHRO.IP32_STANDARD_ATM_TEMPERATURE`

**In plain words:** Standard-atmosphere temperature. Returns degF.

**Call:** `=PSYCHRO.IP32_STANDARD_ATM_TEMPERATURE(altitude)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `altitude` | number | see Meaning | Altitude in ft. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.IP32_STANDARD_ATM_TEMPERATURE(altitude)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_standard_atm_temperature_ip_f32` and gives its result.

### `PSYCHRO.IP32_STATION_PRESSURE`

**In plain words:** Station pressure from sea-level pressure. Returns psi.

**Call:** `=PSYCHRO.IP32_STATION_PRESSURE(sea_level_pressure, altitude, t_dry_bulb)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sea_level_pressure` | number | see Meaning | Sea-level pressure in psi, above 0. | see Meaning |
| `altitude` | number | see Meaning | Altitude in ft. | see Meaning |
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.IP32_STATION_PRESSURE(sea_level_pressure, altitude, t_dry_bulb)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_station_pressure_ip_f32` and gives its result.

### `PSYCHRO.IP32_T_DEW_POINT_FROM_HUM_RATIO`

**In plain words:** Dew-point temperature from humidity ratio. Returns degF.

**Call:** `=PSYCHRO.IP32_T_DEW_POINT_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF, -148 to 392. | see Meaning |
| `hum_ratio` | number | see Meaning | Humidity ratio in lb/lb, 0 or more. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in psi, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.IP32_T_DEW_POINT_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_t_dew_point_from_hum_ratio_ip_f32` and gives its result.

### `PSYCHRO.IP32_T_DEW_POINT_FROM_REL_HUM`

**In plain words:** Dew-point temperature from relative humidity. Returns degF.

**Call:** `=PSYCHRO.IP32_T_DEW_POINT_FROM_REL_HUM(t_dry_bulb, rel_hum)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF, -148 to 392. | see Meaning |
| `rel_hum` | number | see Meaning | Relative humidity fraction, 0 to 1. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.IP32_T_DEW_POINT_FROM_REL_HUM(t_dry_bulb, rel_hum)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_t_dew_point_from_rel_hum_ip_f32` and gives its result.

### `PSYCHRO.IP32_T_DEW_POINT_FROM_T_WET_BULB`

**In plain words:** Dew-point temperature from wet-bulb temperature. Returns degF.

**Call:** `=PSYCHRO.IP32_T_DEW_POINT_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF, -148 to 392. | see Meaning |
| `t_wet_bulb` | number | see Meaning | Wet-bulb temperature in degF, at most the dry bulb. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in psi, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.IP32_T_DEW_POINT_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_t_dew_point_from_t_wet_bulb_ip_f32` and gives its result.

### `PSYCHRO.IP32_T_DEW_POINT_FROM_VAP_PRES`

**In plain words:** Dew-point temperature from vapour pressure. Returns degF.

**Call:** `=PSYCHRO.IP32_T_DEW_POINT_FROM_VAP_PRES(t_dry_bulb, vap_pres)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF, -148 to 392. | see Meaning |
| `vap_pres` | number | see Meaning | Vapour pressure in psi, inside the saturation range. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.IP32_T_DEW_POINT_FROM_VAP_PRES(t_dry_bulb, vap_pres)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_t_dew_point_from_vap_pres_ip_f32` and gives its result.

### `PSYCHRO.IP32_T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO`

**In plain words:** Dry-bulb temperature from enthalpy and humidity ratio. Returns degF.

**Call:** `=PSYCHRO.IP32_T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO(enthalpy, hum_ratio)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `enthalpy` | number | see Meaning | Enthalpy in Btu/lb. | see Meaning |
| `hum_ratio` | number | see Meaning | Humidity ratio in lb/lb, 0 or more. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.IP32_T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO(enthalpy, hum_ratio)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_f32` and gives its result.

### `PSYCHRO.IP32_T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO`

**In plain words:** Dry-bulb temperature from moist-air volume. Returns degF.

**Call:** `=PSYCHRO.IP32_T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO(volume, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `volume` | number | see Meaning | Specific volume in ft3/lb. | see Meaning |
| `hum_ratio` | number | see Meaning | Humidity ratio in lb/lb, 0 or more. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in psi, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.IP32_T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO(volume, hum_ratio, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip_f32` and gives its result.

### `PSYCHRO.IP32_T_FAHRENHEIT_FROM_T_RANKINE`

**In plain words:** Temperature in degrees Fahrenheit from degrees Rankine. Returns degF.

**Call:** `=PSYCHRO.IP32_T_FAHRENHEIT_FROM_T_RANKINE(t_rankine)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_rankine` | number | see Meaning | Temperature in degR. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.IP32_T_FAHRENHEIT_FROM_T_RANKINE(t_rankine)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_t_fahrenheit_from_t_rankine_ip_f32` and gives its result.

### `PSYCHRO.IP32_T_RANKINE_FROM_T_FAHRENHEIT`

**In plain words:** Temperature in degrees Rankine from degrees Fahrenheit. Returns degR.

**Call:** `=PSYCHRO.IP32_T_RANKINE_FROM_T_FAHRENHEIT(t_fahrenheit)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_fahrenheit` | number | see Meaning | Temperature in degF. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.IP32_T_RANKINE_FROM_T_FAHRENHEIT(t_fahrenheit)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_t_rankine_from_t_fahrenheit_ip_f32` and gives its result.

### `PSYCHRO.IP32_T_WET_BULB_FROM_HUM_RATIO`

**In plain words:** Wet-bulb temperature from humidity ratio. Returns degF.

**Call:** `=PSYCHRO.IP32_T_WET_BULB_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF, -148 to 392. | see Meaning |
| `hum_ratio` | number | see Meaning | Humidity ratio in lb/lb, 0 or more. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in psi, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.IP32_T_WET_BULB_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_t_wet_bulb_from_hum_ratio_ip_f32` and gives its result.

### `PSYCHRO.IP32_T_WET_BULB_FROM_REL_HUM`

**In plain words:** Wet-bulb temperature from relative humidity. Returns degF.

**Call:** `=PSYCHRO.IP32_T_WET_BULB_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF, -148 to 392. | see Meaning |
| `rel_hum` | number | see Meaning | Relative humidity fraction, 0 to 1. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in psi, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.IP32_T_WET_BULB_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_t_wet_bulb_from_rel_hum_ip_f32` and gives its result.

### `PSYCHRO.IP32_T_WET_BULB_FROM_T_DEW_POINT`

**In plain words:** Wet-bulb temperature from dew-point temperature. Returns degF.

**Call:** `=PSYCHRO.IP32_T_WET_BULB_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF, -148 to 392. | see Meaning |
| `t_dew_point` | number | see Meaning | Dew-point temperature in degF, at most the dry bulb. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in psi, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.IP32_T_WET_BULB_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_t_wet_bulb_from_t_dew_point_ip_f32` and gives its result.

### `PSYCHRO.IP32_VAP_PRES_FROM_HUM_RATIO`

**In plain words:** Vapour pressure from humidity ratio. Returns psi.

**Call:** `=PSYCHRO.IP32_VAP_PRES_FROM_HUM_RATIO(hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hum_ratio` | number | see Meaning | Humidity ratio in lb/lb, 0 or more. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in psi, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.IP32_VAP_PRES_FROM_HUM_RATIO(hum_ratio, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_vap_pres_from_hum_ratio_ip_f32` and gives its result.

### `PSYCHRO.IP32_VAP_PRES_FROM_REL_HUM`

**In plain words:** Vapour pressure from relative humidity. Returns psi.

**Call:** `=PSYCHRO.IP32_VAP_PRES_FROM_REL_HUM(t_dry_bulb, rel_hum)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF, -148 to 392. | see Meaning |
| `rel_hum` | number | see Meaning | Relative humidity fraction, 0 to 1. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.IP32_VAP_PRES_FROM_REL_HUM(t_dry_bulb, rel_hum)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_vap_pres_from_rel_hum_ip_f32` and gives its result.

### `PSYCHRO.IP32_VAP_PRES_FROM_T_DEW_POINT`

**In plain words:** Vapour pressure from dew-point temperature. Returns psi.

**Call:** `=PSYCHRO.IP32_VAP_PRES_FROM_T_DEW_POINT(t_dew_point)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dew_point` | number | see Meaning | Dew-point temperature in degF, -148 to 392. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.IP32_VAP_PRES_FROM_T_DEW_POINT(t_dew_point)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_vap_pres_from_t_dew_point_ip_f32` and gives its result.

### `PSYCHRO.IP32_VAPOR_PRESSURE_DEFICIT`

**In plain words:** Saturation vapour pressure minus vapour pressure. Returns psi.

**Call:** `=PSYCHRO.IP32_VAPOR_PRESSURE_DEFICIT(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degF, -148 to 392. | see Meaning |
| `hum_ratio` | number | see Meaning | Humidity ratio in lb/lb, 0 or more. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in psi, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.IP32_VAPOR_PRESSURE_DEFICIT(t_dry_bulb, hum_ratio, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_vapor_pressure_deficit_ip_f32` and gives its result.

### `PSYCHRO.SI32_CALC_FROM_REL_HUM`

**In plain words:** All SI moist-air properties from relative humidity. Row: hum_ratio kg/kg, t_wet_bulb degC, t_dew_point degC, vap_pres Pa, enthalpy J/kg, volume m3/kg, degree_of_saturation.

**Call:** `=PSYCHRO.SI32_CALC_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `rel_hum` | number | see Meaning | Relative humidity fraction, 0 to 1. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in Pa, above 0. | see Meaning |

**Result:** a row of 7 numbers

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI32_CALC_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_calc_from_rel_hum_si_f32` and gives its result.

### `PSYCHRO.SI32_CALC_FROM_T_DEW_POINT`

**In plain words:** All SI moist-air properties from dew-point temperature. Row: hum_ratio kg/kg, t_wet_bulb degC, rel_hum, vap_pres Pa, enthalpy J/kg, volume m3/kg, degree_of_saturation.

**Call:** `=PSYCHRO.SI32_CALC_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `t_dew_point` | number | see Meaning | Dew-point temperature in degC, at most the dry bulb. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in Pa, above 0. | see Meaning |

**Result:** a row of 7 numbers

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI32_CALC_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_calc_from_t_dew_point_si_f32` and gives its result.

### `PSYCHRO.SI32_CALC_FROM_T_WET_BULB`

**In plain words:** All SI moist-air properties from wet-bulb temperature. Row: hum_ratio kg/kg, t_dew_point degC, rel_hum, vap_pres Pa, enthalpy J/kg, volume m3/kg, degree_of_saturation.

**Call:** `=PSYCHRO.SI32_CALC_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `t_wet_bulb` | number | see Meaning | Wet-bulb temperature in degC, at most the dry bulb. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in Pa, above 0. | see Meaning |

**Result:** a row of 7 numbers

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI32_CALC_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_calc_from_t_wet_bulb_si_f32` and gives its result.

### `PSYCHRO.SI32_DEGREE_OF_SATURATION`

**In plain words:** SI humidity ratio divided by saturated humidity ratio. Returns a fraction (1).

**Call:** `=PSYCHRO.SI32_DEGREE_OF_SATURATION(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `hum_ratio` | number | see Meaning | Humidity ratio in kg/kg, 0 or more. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI32_DEGREE_OF_SATURATION(t_dry_bulb, hum_ratio, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_degree_of_saturation_si_f32` and gives its result.

### `PSYCHRO.SI32_DRY_AIR_DENSITY`

**In plain words:** Density of dry air. Returns kg/m3.

**Call:** `=PSYCHRO.SI32_DRY_AIR_DENSITY(t_dry_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI32_DRY_AIR_DENSITY(t_dry_bulb, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_dry_air_density_si_f32` and gives its result.

### `PSYCHRO.SI32_DRY_AIR_ENTHALPY`

**In plain words:** Enthalpy of dry air. Returns J/kg.

**Call:** `=PSYCHRO.SI32_DRY_AIR_ENTHALPY(t_dry_bulb)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI32_DRY_AIR_ENTHALPY(t_dry_bulb)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_dry_air_enthalpy_si_f32` and gives its result.

### `PSYCHRO.SI32_DRY_AIR_VOLUME`

**In plain words:** Specific volume of dry air. Returns m3/kg.

**Call:** `=PSYCHRO.SI32_DRY_AIR_VOLUME(t_dry_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI32_DRY_AIR_VOLUME(t_dry_bulb, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_dry_air_volume_si_f32` and gives its result.

### `PSYCHRO.SI32_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB`

**In plain words:** Humidity ratio from enthalpy and dry-bulb temperature. Returns kg/kg.

**Call:** `=PSYCHRO.SI32_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB(enthalpy, t_dry_bulb)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `enthalpy` | number | see Meaning | Enthalpy in J/kg. | see Meaning |
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI32_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB(enthalpy, t_dry_bulb)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_si_f32` and gives its result.

### `PSYCHRO.SI32_HUM_RATIO_FROM_REL_HUM`

**In plain words:** Humidity ratio from relative humidity. Returns kg/kg.

**Call:** `=PSYCHRO.SI32_HUM_RATIO_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `rel_hum` | number | see Meaning | Relative humidity fraction, 0 to 1. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI32_HUM_RATIO_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_hum_ratio_from_rel_hum_si_f32` and gives its result.

### `PSYCHRO.SI32_HUM_RATIO_FROM_SPECIFIC_HUM`

**In plain words:** Humidity ratio from specific humidity. Returns kg/kg.

**Call:** `=PSYCHRO.SI32_HUM_RATIO_FROM_SPECIFIC_HUM(specific_hum)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `specific_hum` | number | see Meaning | Specific humidity in kg/kg, 0 to below 1. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI32_HUM_RATIO_FROM_SPECIFIC_HUM(specific_hum)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_hum_ratio_from_specific_hum_si_f32` and gives its result.

### `PSYCHRO.SI32_HUM_RATIO_FROM_T_DEW_POINT`

**In plain words:** Humidity ratio from dew-point temperature. Returns kg/kg.

**Call:** `=PSYCHRO.SI32_HUM_RATIO_FROM_T_DEW_POINT(t_dew_point, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dew_point` | number | see Meaning | Dew-point temperature in degC, -100 to 200. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI32_HUM_RATIO_FROM_T_DEW_POINT(t_dew_point, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_hum_ratio_from_t_dew_point_si_f32` and gives its result.

### `PSYCHRO.SI32_HUM_RATIO_FROM_T_WET_BULB`

**In plain words:** Humidity ratio from wet-bulb temperature. Returns kg/kg.

**Call:** `=PSYCHRO.SI32_HUM_RATIO_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC. | see Meaning |
| `t_wet_bulb` | number | see Meaning | Wet-bulb temperature in degC, at most the dry bulb. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI32_HUM_RATIO_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_hum_ratio_from_t_wet_bulb_si_f32` and gives its result.

### `PSYCHRO.SI32_HUM_RATIO_FROM_VAP_PRES`

**In plain words:** Humidity ratio from vapour pressure. Returns kg/kg.

**Call:** `=PSYCHRO.SI32_HUM_RATIO_FROM_VAP_PRES(vap_pres, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vap_pres` | number | see Meaning | Vapour pressure in Pa, 0 or more. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in Pa, above the vapour pressure. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI32_HUM_RATIO_FROM_VAP_PRES(vap_pres, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_hum_ratio_from_vap_pres_si_f32` and gives its result.

### `PSYCHRO.SI32_MOIST_AIR_DENSITY`

**In plain words:** Density of moist air. Returns kg/m3.

**Call:** `=PSYCHRO.SI32_MOIST_AIR_DENSITY(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC. | see Meaning |
| `hum_ratio` | number | see Meaning | Humidity ratio in kg/kg, 0 or more. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI32_MOIST_AIR_DENSITY(t_dry_bulb, hum_ratio, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_moist_air_density_si_f32` and gives its result.

### `PSYCHRO.SI32_MOIST_AIR_ENTHALPY`

**In plain words:** Enthalpy of moist air. Returns J/kg.

**Call:** `=PSYCHRO.SI32_MOIST_AIR_ENTHALPY(t_dry_bulb, hum_ratio)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC. | see Meaning |
| `hum_ratio` | number | see Meaning | Humidity ratio in kg/kg, 0 or more. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI32_MOIST_AIR_ENTHALPY(t_dry_bulb, hum_ratio)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_moist_air_enthalpy_si_f32` and gives its result.

### `PSYCHRO.SI32_MOIST_AIR_VOLUME`

**In plain words:** Specific volume of moist air. Returns m3/kg.

**Call:** `=PSYCHRO.SI32_MOIST_AIR_VOLUME(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC. | see Meaning |
| `hum_ratio` | number | see Meaning | Humidity ratio in kg/kg, 0 or more. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI32_MOIST_AIR_VOLUME(t_dry_bulb, hum_ratio, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_moist_air_volume_si_f32` and gives its result.

### `PSYCHRO.SI32_REL_HUM_FROM_HUM_RATIO`

**In plain words:** Relative humidity from humidity ratio. Returns a fraction (1).

**Call:** `=PSYCHRO.SI32_REL_HUM_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `hum_ratio` | number | see Meaning | Humidity ratio in kg/kg, 0 or more. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI32_REL_HUM_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_rel_hum_from_hum_ratio_si_f32` and gives its result.

### `PSYCHRO.SI32_REL_HUM_FROM_T_DEW_POINT`

**In plain words:** Relative humidity from dew-point temperature. Returns a fraction (1).

**Call:** `=PSYCHRO.SI32_REL_HUM_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `t_dew_point` | number | see Meaning | Dew-point temperature in degC, at most the dry bulb. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI32_REL_HUM_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_rel_hum_from_t_dew_point_si_f32` and gives its result.

### `PSYCHRO.SI32_REL_HUM_FROM_T_WET_BULB`

**In plain words:** Relative humidity from wet-bulb temperature. Returns a fraction (1).

**Call:** `=PSYCHRO.SI32_REL_HUM_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `t_wet_bulb` | number | see Meaning | Wet-bulb temperature in degC, at most the dry bulb. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI32_REL_HUM_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_rel_hum_from_t_wet_bulb_si_f32` and gives its result.

### `PSYCHRO.SI32_REL_HUM_FROM_VAP_PRES`

**In plain words:** Relative humidity from vapour pressure. Returns a fraction (1).

**Call:** `=PSYCHRO.SI32_REL_HUM_FROM_VAP_PRES(t_dry_bulb, vap_pres)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `vap_pres` | number | see Meaning | Vapour pressure in Pa, 0 or more. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI32_REL_HUM_FROM_VAP_PRES(t_dry_bulb, vap_pres)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_rel_hum_from_vap_pres_si_f32` and gives its result.

### `PSYCHRO.SI32_SAT_AIR_ENTHALPY`

**In plain words:** Enthalpy of saturated air. Returns J/kg.

**Call:** `=PSYCHRO.SI32_SAT_AIR_ENTHALPY(t_dry_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI32_SAT_AIR_ENTHALPY(t_dry_bulb, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_sat_air_enthalpy_si_f32` and gives its result.

### `PSYCHRO.SI32_SAT_HUM_RATIO`

**In plain words:** Humidity ratio of saturated air. Returns kg/kg.

**Call:** `=PSYCHRO.SI32_SAT_HUM_RATIO(t_dry_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI32_SAT_HUM_RATIO(t_dry_bulb, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_sat_hum_ratio_si_f32` and gives its result.

### `PSYCHRO.SI32_SAT_VAP_PRES`

**In plain words:** Saturation vapour pressure. Returns Pa.

**Call:** `=PSYCHRO.SI32_SAT_VAP_PRES(t_dry_bulb)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC, -100 to 200. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI32_SAT_VAP_PRES(t_dry_bulb)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_sat_vap_pres_si_f32` and gives its result.

### `PSYCHRO.SI32_SEA_LEVEL_PRESSURE`

**In plain words:** Sea-level pressure from station pressure. Returns Pa.

**Call:** `=PSYCHRO.SI32_SEA_LEVEL_PRESSURE(station_pressure, altitude, t_dry_bulb)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `station_pressure` | number | see Meaning | Station pressure in Pa, above 0. | see Meaning |
| `altitude` | number | see Meaning | Altitude in m. | see Meaning |
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI32_SEA_LEVEL_PRESSURE(station_pressure, altitude, t_dry_bulb)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_sea_level_pressure_si_f32` and gives its result.

### `PSYCHRO.SI32_SPECIFIC_HUM_FROM_HUM_RATIO`

**In plain words:** Specific humidity from humidity ratio. Returns kg/kg.

**Call:** `=PSYCHRO.SI32_SPECIFIC_HUM_FROM_HUM_RATIO(hum_ratio)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hum_ratio` | number | see Meaning | Humidity ratio in kg/kg, 0 or more. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI32_SPECIFIC_HUM_FROM_HUM_RATIO(hum_ratio)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_specific_hum_from_hum_ratio_si_f32` and gives its result.

### `PSYCHRO.SI32_STANDARD_ATM_PRESSURE`

**In plain words:** Standard-atmosphere pressure. Returns Pa.

**Call:** `=PSYCHRO.SI32_STANDARD_ATM_PRESSURE(altitude)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `altitude` | number | see Meaning | Altitude in m, below about 44307. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI32_STANDARD_ATM_PRESSURE(altitude)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_standard_atm_pressure_si_f32` and gives its result.

### `PSYCHRO.SI32_STANDARD_ATM_TEMPERATURE`

**In plain words:** Standard-atmosphere temperature. Returns degC.

**Call:** `=PSYCHRO.SI32_STANDARD_ATM_TEMPERATURE(altitude)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `altitude` | number | see Meaning | Altitude in m. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI32_STANDARD_ATM_TEMPERATURE(altitude)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_standard_atm_temperature_si_f32` and gives its result.

### `PSYCHRO.SI32_STATION_PRESSURE`

**In plain words:** Station pressure from sea-level pressure. Returns Pa.

**Call:** `=PSYCHRO.SI32_STATION_PRESSURE(sea_level_pressure, altitude, t_dry_bulb)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sea_level_pressure` | number | see Meaning | Sea-level pressure in Pa, above 0. | see Meaning |
| `altitude` | number | see Meaning | Altitude in m. | see Meaning |
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI32_STATION_PRESSURE(sea_level_pressure, altitude, t_dry_bulb)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_station_pressure_si_f32` and gives its result.

### `PSYCHRO.SI32_T_CELSIUS_FROM_T_KELVIN`

**In plain words:** Temperature in degrees Celsius from kelvin. Returns degC.

**Call:** `=PSYCHRO.SI32_T_CELSIUS_FROM_T_KELVIN(t_kelvin)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_kelvin` | number | see Meaning | Temperature in K. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI32_T_CELSIUS_FROM_T_KELVIN(t_kelvin)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_t_celsius_from_t_kelvin_si_f32` and gives its result.

### `PSYCHRO.SI32_T_DEW_POINT_FROM_HUM_RATIO`

**In plain words:** Dew-point temperature from humidity ratio. Returns degC.

**Call:** `=PSYCHRO.SI32_T_DEW_POINT_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `hum_ratio` | number | see Meaning | Humidity ratio in kg/kg, 0 or more. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI32_T_DEW_POINT_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_t_dew_point_from_hum_ratio_si_f32` and gives its result.

### `PSYCHRO.SI32_T_DEW_POINT_FROM_REL_HUM`

**In plain words:** Dew-point temperature from relative humidity. Returns degC.

**Call:** `=PSYCHRO.SI32_T_DEW_POINT_FROM_REL_HUM(t_dry_bulb, rel_hum)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `rel_hum` | number | see Meaning | Relative humidity fraction, 0 to 1. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI32_T_DEW_POINT_FROM_REL_HUM(t_dry_bulb, rel_hum)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_t_dew_point_from_rel_hum_si_f32` and gives its result.

### `PSYCHRO.SI32_T_DEW_POINT_FROM_T_WET_BULB`

**In plain words:** Dew-point temperature from wet-bulb temperature. Returns degC.

**Call:** `=PSYCHRO.SI32_T_DEW_POINT_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `t_wet_bulb` | number | see Meaning | Wet-bulb temperature in degC, at most the dry bulb. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI32_T_DEW_POINT_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_t_dew_point_from_t_wet_bulb_si_f32` and gives its result.

### `PSYCHRO.SI32_T_DEW_POINT_FROM_VAP_PRES`

**In plain words:** Dew-point temperature from vapour pressure. Returns degC.

**Call:** `=PSYCHRO.SI32_T_DEW_POINT_FROM_VAP_PRES(t_dry_bulb, vap_pres)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `vap_pres` | number | see Meaning | Vapour pressure in Pa, inside the saturation range. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI32_T_DEW_POINT_FROM_VAP_PRES(t_dry_bulb, vap_pres)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_t_dew_point_from_vap_pres_si_f32` and gives its result.

### `PSYCHRO.SI32_T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO`

**In plain words:** Dry-bulb temperature from enthalpy and humidity ratio. Returns degC.

**Call:** `=PSYCHRO.SI32_T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO(enthalpy, hum_ratio)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `enthalpy` | number | see Meaning | Enthalpy in J/kg. | see Meaning |
| `hum_ratio` | number | see Meaning | Humidity ratio in kg/kg, 0 or more. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI32_T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO(enthalpy, hum_ratio)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_f32` and gives its result.

### `PSYCHRO.SI32_T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO`

**In plain words:** Dry-bulb temperature from moist-air volume. Returns degC.

**Call:** `=PSYCHRO.SI32_T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO(volume, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `volume` | number | see Meaning | Specific volume in m3/kg. | see Meaning |
| `hum_ratio` | number | see Meaning | Humidity ratio in kg/kg, 0 or more. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI32_T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO(volume, hum_ratio, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_si_f32` and gives its result.

### `PSYCHRO.SI32_T_KELVIN_FROM_T_CELSIUS`

**In plain words:** Temperature in kelvin from degrees Celsius. Returns K.

**Call:** `=PSYCHRO.SI32_T_KELVIN_FROM_T_CELSIUS(t_celsius)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_celsius` | number | see Meaning | Temperature in degC. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI32_T_KELVIN_FROM_T_CELSIUS(t_celsius)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_t_kelvin_from_t_celsius_si_f32` and gives its result.

### `PSYCHRO.SI32_T_WET_BULB_FROM_HUM_RATIO`

**In plain words:** Wet-bulb temperature from humidity ratio. Returns degC.

**Call:** `=PSYCHRO.SI32_T_WET_BULB_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `hum_ratio` | number | see Meaning | Humidity ratio in kg/kg, 0 or more. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI32_T_WET_BULB_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_t_wet_bulb_from_hum_ratio_si_f32` and gives its result.

### `PSYCHRO.SI32_T_WET_BULB_FROM_REL_HUM`

**In plain words:** Wet-bulb temperature from relative humidity. Returns degC.

**Call:** `=PSYCHRO.SI32_T_WET_BULB_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `rel_hum` | number | see Meaning | Relative humidity fraction, 0 to 1. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI32_T_WET_BULB_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_t_wet_bulb_from_rel_hum_si_f32` and gives its result.

### `PSYCHRO.SI32_T_WET_BULB_FROM_T_DEW_POINT`

**In plain words:** Wet-bulb temperature from dew-point temperature. Returns degC.

**Call:** `=PSYCHRO.SI32_T_WET_BULB_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `t_dew_point` | number | see Meaning | Dew-point temperature in degC, at most the dry bulb. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI32_T_WET_BULB_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_t_wet_bulb_from_t_dew_point_si_f32` and gives its result.

### `PSYCHRO.SI32_VAP_PRES_FROM_HUM_RATIO`

**In plain words:** Vapour pressure from humidity ratio. Returns Pa.

**Call:** `=PSYCHRO.SI32_VAP_PRES_FROM_HUM_RATIO(hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hum_ratio` | number | see Meaning | Humidity ratio in kg/kg, 0 or more. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI32_VAP_PRES_FROM_HUM_RATIO(hum_ratio, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_vap_pres_from_hum_ratio_si_f32` and gives its result.

### `PSYCHRO.SI32_VAP_PRES_FROM_REL_HUM`

**In plain words:** Vapour pressure from relative humidity. Returns Pa.

**Call:** `=PSYCHRO.SI32_VAP_PRES_FROM_REL_HUM(t_dry_bulb, rel_hum)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `rel_hum` | number | see Meaning | Relative humidity fraction, 0 to 1. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI32_VAP_PRES_FROM_REL_HUM(t_dry_bulb, rel_hum)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_vap_pres_from_rel_hum_si_f32` and gives its result.

### `PSYCHRO.SI32_VAP_PRES_FROM_T_DEW_POINT`

**In plain words:** Vapour pressure from dew-point temperature. Returns Pa.

**Call:** `=PSYCHRO.SI32_VAP_PRES_FROM_T_DEW_POINT(t_dew_point)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dew_point` | number | see Meaning | Dew-point temperature in degC, -100 to 200. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI32_VAP_PRES_FROM_T_DEW_POINT(t_dew_point)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_vap_pres_from_t_dew_point_si_f32` and gives its result.

### `PSYCHRO.SI32_VAPOR_PRESSURE_DEFICIT`

**In plain words:** Saturation vapour pressure minus vapour pressure. Returns Pa.

**Call:** `=PSYCHRO.SI32_VAPOR_PRESSURE_DEFICIT(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | number | see Meaning | Dry-bulb temperature in degC, -100 to 200. | see Meaning |
| `hum_ratio` | number | see Meaning | Humidity ratio in kg/kg, 0 or more. | see Meaning |
| `pressure` | number | see Meaning | Total pressure in Pa, above 0. | see Meaning |

**Result:** one number

**Errors:** `#NUM!` when the library rejects an input; check the limits in the table and give a valid value.

**Example:** `=PSYCHRO.SI32_VAPOR_PRESSURE_DEFICIT(t_dry_bulb, hum_ratio, pressure)`. The section Example shows real printed results.

**Method:** the UDF calls the C function `rm_psychro_vapor_pressure_deficit_si_f32` and gives its result.

## Errors

The UDFs give two error values. `#NUM!` is for a C status of kind input or value (the library rejected the numbers). `#VALUE!` is for any other C status.

## Number types

The ip and si UDFs use 64-bit numbers (`double`). The ip32 and si32 UDFs convert each input to a 32-bit `single`, call the f32 C function, and widen the result to a `double`.

## Accuracy

The XLL calls the same C library as the other language bindings. The harness compares the result of each UDF with the C result bit for bit, and replays the fixture results.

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
PSYCHRO.DRY_AIR_ENTHALPY(77) = 0
PSYCHRO.SI_DRY_AIR_DENSITY(25, 101325) = 0
PSYCHRO.IP32_HUM_RATIO_FROM_REL_HUM(77, 0.5, 14.696) = 0
PSYCHRO.DRY_AIR_DENSITY(77, -1) = #NUM!
```

---

https://justanyone.com

<!-- user-page -->
