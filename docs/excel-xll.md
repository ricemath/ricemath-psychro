# Excel XLL add-in for psychro

**Languages:** [Rust](../README.md) | [C](c-api.md) | [Excel (Office.js)](excel.md) | Excel XLL

The XLL is a Windows desktop add-in for 64-bit Excel. It gives 172 worksheet functions named `PSYCHRO.<ID>`. Each function calls the C library of this repository. You give temperatures, pressures and humidity values, and the cell shows the air property. The functions are the same as those of the Office.js add-in (`docs/excel.md`), but the XLL runs inside Excel and needs no web server.

The XLL is not signed and it is not published. You build it from this repository.

## Install

Install is an owner step. Do it on the Windows computer that runs Excel.

1. Build the file `target/xll/ricemath_psychro.xll` (see "Build" in the technical notes).
2. Copy the file to a trusted folder, for example a folder you own that no other user can write to.
3. The XLL is never code-signed (owner decision D55). Windows marks a downloaded file as blocked. Unblock it: right-click the file, choose **Properties**, tick **Unblock**, and choose **OK**.
4. In Excel, choose **File > Options > Add-ins**. In the list **Manage**, choose **Excel Add-ins** and choose **Go**. Choose **Browse**, select the XLL, and choose **OK**.
5. Windows SmartScreen or Excel can show a warning that the add-in is not signed. This is normal for an unsigned add-in. Continue only if you built the file yourself or you trust its source.

The build has no signing step and no certificate placeholder.

Use only one of the two add-ins. The XLL and the Office.js add-in use the same names `PSYCHRO.<ID>`. If you load both, the names clash. Use the Office.js add-in for Excel on the web or on Mac. Use the XLL for Windows desktop Excel, where it is faster on large sheets.

## Quick start

Type these formulas in cells. The harness of this repository runs them and prints the lines below. The last line is an error case.

<!-- expected output of the XLL harness example -->
```text
x
```

`#NUM!` means that the input is outside the limits of the function (see "Errors").

## Functions

There are 172 functions. The name has a prefix that gives the unit system and the number type:

| Prefix | Units | Number type | C function ends with |
|---|---|---|---|
| none | IP (degF, psi, ft, Btu/lb) | 64-bit float | `_ip` |
| `SI_` | SI (degC, Pa, m, J/kg) | 64-bit float | `_si` |
| `IP32_` | IP | 32-bit float | `_ip_f32` |
| `SI32_` | SI | 32-bit float | `_si_f32` |

| Excel name | Arguments | C function |
|---|---|---|
| `PSYCHRO.CALC_FROM_REL_HUM` | t_dry_bulb, rel_hum, pressure | `rm_psychro_calc_from_rel_hum_ip` |
| `PSYCHRO.CALC_FROM_T_DEW_POINT` | t_dry_bulb, t_dew_point, pressure | `rm_psychro_calc_from_t_dew_point_ip` |
| `PSYCHRO.CALC_FROM_T_WET_BULB` | t_dry_bulb, t_wet_bulb, pressure | `rm_psychro_calc_from_t_wet_bulb_ip` |
| `PSYCHRO.DEGREE_OF_SATURATION` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_degree_of_saturation_ip` |
| `PSYCHRO.DRY_AIR_DENSITY` | t_dry_bulb, pressure | `rm_psychro_dry_air_density_ip` |
| `PSYCHRO.DRY_AIR_ENTHALPY` | t_dry_bulb | `rm_psychro_dry_air_enthalpy_ip` |
| `PSYCHRO.DRY_AIR_VOLUME` | t_dry_bulb, pressure | `rm_psychro_dry_air_volume_ip` |
| `PSYCHRO.HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB` | enthalpy, t_dry_bulb | `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_ip` |
| `PSYCHRO.HUM_RATIO_FROM_REL_HUM` | t_dry_bulb, rel_hum, pressure | `rm_psychro_hum_ratio_from_rel_hum_ip` |
| `PSYCHRO.HUM_RATIO_FROM_SPECIFIC_HUM` | specific_hum | `rm_psychro_hum_ratio_from_specific_hum_ip` |
| `PSYCHRO.HUM_RATIO_FROM_T_DEW_POINT` | t_dew_point, pressure | `rm_psychro_hum_ratio_from_t_dew_point_ip` |
| `PSYCHRO.HUM_RATIO_FROM_T_WET_BULB` | t_dry_bulb, t_wet_bulb, pressure | `rm_psychro_hum_ratio_from_t_wet_bulb_ip` |
| `PSYCHRO.HUM_RATIO_FROM_VAP_PRES` | vap_pres, pressure | `rm_psychro_hum_ratio_from_vap_pres_ip` |
| `PSYCHRO.MOIST_AIR_DENSITY` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_moist_air_density_ip` |
| `PSYCHRO.MOIST_AIR_ENTHALPY` | t_dry_bulb, hum_ratio | `rm_psychro_moist_air_enthalpy_ip` |
| `PSYCHRO.MOIST_AIR_VOLUME` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_moist_air_volume_ip` |
| `PSYCHRO.REL_HUM_FROM_HUM_RATIO` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_rel_hum_from_hum_ratio_ip` |
| `PSYCHRO.REL_HUM_FROM_T_DEW_POINT` | t_dry_bulb, t_dew_point | `rm_psychro_rel_hum_from_t_dew_point_ip` |
| `PSYCHRO.REL_HUM_FROM_T_WET_BULB` | t_dry_bulb, t_wet_bulb, pressure | `rm_psychro_rel_hum_from_t_wet_bulb_ip` |
| `PSYCHRO.REL_HUM_FROM_VAP_PRES` | t_dry_bulb, vap_pres | `rm_psychro_rel_hum_from_vap_pres_ip` |
| `PSYCHRO.SAT_AIR_ENTHALPY` | t_dry_bulb, pressure | `rm_psychro_sat_air_enthalpy_ip` |
| `PSYCHRO.SAT_HUM_RATIO` | t_dry_bulb, pressure | `rm_psychro_sat_hum_ratio_ip` |
| `PSYCHRO.SAT_VAP_PRES` | t_dry_bulb | `rm_psychro_sat_vap_pres_ip` |
| `PSYCHRO.SEA_LEVEL_PRESSURE` | station_pressure, altitude, t_dry_bulb | `rm_psychro_sea_level_pressure_ip` |
| `PSYCHRO.SPECIFIC_HUM_FROM_HUM_RATIO` | hum_ratio | `rm_psychro_specific_hum_from_hum_ratio_ip` |
| `PSYCHRO.STANDARD_ATM_PRESSURE` | altitude | `rm_psychro_standard_atm_pressure_ip` |
| `PSYCHRO.STANDARD_ATM_TEMPERATURE` | altitude | `rm_psychro_standard_atm_temperature_ip` |
| `PSYCHRO.STATION_PRESSURE` | sea_level_pressure, altitude, t_dry_bulb | `rm_psychro_station_pressure_ip` |
| `PSYCHRO.T_DEW_POINT_FROM_HUM_RATIO` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_t_dew_point_from_hum_ratio_ip` |
| `PSYCHRO.T_DEW_POINT_FROM_REL_HUM` | t_dry_bulb, rel_hum | `rm_psychro_t_dew_point_from_rel_hum_ip` |
| `PSYCHRO.T_DEW_POINT_FROM_T_WET_BULB` | t_dry_bulb, t_wet_bulb, pressure | `rm_psychro_t_dew_point_from_t_wet_bulb_ip` |
| `PSYCHRO.T_DEW_POINT_FROM_VAP_PRES` | t_dry_bulb, vap_pres | `rm_psychro_t_dew_point_from_vap_pres_ip` |
| `PSYCHRO.T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO` | enthalpy, hum_ratio | `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip` |
| `PSYCHRO.T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO` | volume, hum_ratio, pressure | `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip` |
| `PSYCHRO.T_FAHRENHEIT_FROM_T_RANKINE` | t_rankine | `rm_psychro_t_fahrenheit_from_t_rankine_ip` |
| `PSYCHRO.T_RANKINE_FROM_T_FAHRENHEIT` | t_fahrenheit | `rm_psychro_t_rankine_from_t_fahrenheit_ip` |
| `PSYCHRO.T_WET_BULB_FROM_HUM_RATIO` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_t_wet_bulb_from_hum_ratio_ip` |
| `PSYCHRO.T_WET_BULB_FROM_REL_HUM` | t_dry_bulb, rel_hum, pressure | `rm_psychro_t_wet_bulb_from_rel_hum_ip` |
| `PSYCHRO.T_WET_BULB_FROM_T_DEW_POINT` | t_dry_bulb, t_dew_point, pressure | `rm_psychro_t_wet_bulb_from_t_dew_point_ip` |
| `PSYCHRO.VAP_PRES_FROM_HUM_RATIO` | hum_ratio, pressure | `rm_psychro_vap_pres_from_hum_ratio_ip` |
| `PSYCHRO.VAP_PRES_FROM_REL_HUM` | t_dry_bulb, rel_hum | `rm_psychro_vap_pres_from_rel_hum_ip` |
| `PSYCHRO.VAP_PRES_FROM_T_DEW_POINT` | t_dew_point | `rm_psychro_vap_pres_from_t_dew_point_ip` |
| `PSYCHRO.VAPOR_PRESSURE_DEFICIT` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_vapor_pressure_deficit_ip` |
| `PSYCHRO.SI_CALC_FROM_REL_HUM` | t_dry_bulb, rel_hum, pressure | `rm_psychro_calc_from_rel_hum_si` |
| `PSYCHRO.SI_CALC_FROM_T_DEW_POINT` | t_dry_bulb, t_dew_point, pressure | `rm_psychro_calc_from_t_dew_point_si` |
| `PSYCHRO.SI_CALC_FROM_T_WET_BULB` | t_dry_bulb, t_wet_bulb, pressure | `rm_psychro_calc_from_t_wet_bulb_si` |
| `PSYCHRO.SI_DEGREE_OF_SATURATION` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_degree_of_saturation_si` |
| `PSYCHRO.SI_DRY_AIR_DENSITY` | t_dry_bulb, pressure | `rm_psychro_dry_air_density_si` |
| `PSYCHRO.SI_DRY_AIR_ENTHALPY` | t_dry_bulb | `rm_psychro_dry_air_enthalpy_si` |
| `PSYCHRO.SI_DRY_AIR_VOLUME` | t_dry_bulb, pressure | `rm_psychro_dry_air_volume_si` |
| `PSYCHRO.SI_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB` | enthalpy, t_dry_bulb | `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_si` |
| `PSYCHRO.SI_HUM_RATIO_FROM_REL_HUM` | t_dry_bulb, rel_hum, pressure | `rm_psychro_hum_ratio_from_rel_hum_si` |
| `PSYCHRO.SI_HUM_RATIO_FROM_SPECIFIC_HUM` | specific_hum | `rm_psychro_hum_ratio_from_specific_hum_si` |
| `PSYCHRO.SI_HUM_RATIO_FROM_T_DEW_POINT` | t_dew_point, pressure | `rm_psychro_hum_ratio_from_t_dew_point_si` |
| `PSYCHRO.SI_HUM_RATIO_FROM_T_WET_BULB` | t_dry_bulb, t_wet_bulb, pressure | `rm_psychro_hum_ratio_from_t_wet_bulb_si` |
| `PSYCHRO.SI_HUM_RATIO_FROM_VAP_PRES` | vap_pres, pressure | `rm_psychro_hum_ratio_from_vap_pres_si` |
| `PSYCHRO.SI_MOIST_AIR_DENSITY` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_moist_air_density_si` |
| `PSYCHRO.SI_MOIST_AIR_ENTHALPY` | t_dry_bulb, hum_ratio | `rm_psychro_moist_air_enthalpy_si` |
| `PSYCHRO.SI_MOIST_AIR_VOLUME` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_moist_air_volume_si` |
| `PSYCHRO.SI_REL_HUM_FROM_HUM_RATIO` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_rel_hum_from_hum_ratio_si` |
| `PSYCHRO.SI_REL_HUM_FROM_T_DEW_POINT` | t_dry_bulb, t_dew_point | `rm_psychro_rel_hum_from_t_dew_point_si` |
| `PSYCHRO.SI_REL_HUM_FROM_T_WET_BULB` | t_dry_bulb, t_wet_bulb, pressure | `rm_psychro_rel_hum_from_t_wet_bulb_si` |
| `PSYCHRO.SI_REL_HUM_FROM_VAP_PRES` | t_dry_bulb, vap_pres | `rm_psychro_rel_hum_from_vap_pres_si` |
| `PSYCHRO.SI_SAT_AIR_ENTHALPY` | t_dry_bulb, pressure | `rm_psychro_sat_air_enthalpy_si` |
| `PSYCHRO.SI_SAT_HUM_RATIO` | t_dry_bulb, pressure | `rm_psychro_sat_hum_ratio_si` |
| `PSYCHRO.SI_SAT_VAP_PRES` | t_dry_bulb | `rm_psychro_sat_vap_pres_si` |
| `PSYCHRO.SI_SEA_LEVEL_PRESSURE` | station_pressure, altitude, t_dry_bulb | `rm_psychro_sea_level_pressure_si` |
| `PSYCHRO.SI_SPECIFIC_HUM_FROM_HUM_RATIO` | hum_ratio | `rm_psychro_specific_hum_from_hum_ratio_si` |
| `PSYCHRO.SI_STANDARD_ATM_PRESSURE` | altitude | `rm_psychro_standard_atm_pressure_si` |
| `PSYCHRO.SI_STANDARD_ATM_TEMPERATURE` | altitude | `rm_psychro_standard_atm_temperature_si` |
| `PSYCHRO.SI_STATION_PRESSURE` | sea_level_pressure, altitude, t_dry_bulb | `rm_psychro_station_pressure_si` |
| `PSYCHRO.SI_T_CELSIUS_FROM_T_KELVIN` | t_kelvin | `rm_psychro_t_celsius_from_t_kelvin_si` |
| `PSYCHRO.SI_T_DEW_POINT_FROM_HUM_RATIO` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_t_dew_point_from_hum_ratio_si` |
| `PSYCHRO.SI_T_DEW_POINT_FROM_REL_HUM` | t_dry_bulb, rel_hum | `rm_psychro_t_dew_point_from_rel_hum_si` |
| `PSYCHRO.SI_T_DEW_POINT_FROM_T_WET_BULB` | t_dry_bulb, t_wet_bulb, pressure | `rm_psychro_t_dew_point_from_t_wet_bulb_si` |
| `PSYCHRO.SI_T_DEW_POINT_FROM_VAP_PRES` | t_dry_bulb, vap_pres | `rm_psychro_t_dew_point_from_vap_pres_si` |
| `PSYCHRO.SI_T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO` | enthalpy, hum_ratio | `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si` |
| `PSYCHRO.SI_T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO` | volume, hum_ratio, pressure | `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_si` |
| `PSYCHRO.SI_T_KELVIN_FROM_T_CELSIUS` | t_celsius | `rm_psychro_t_kelvin_from_t_celsius_si` |
| `PSYCHRO.SI_T_WET_BULB_FROM_HUM_RATIO` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_t_wet_bulb_from_hum_ratio_si` |
| `PSYCHRO.SI_T_WET_BULB_FROM_REL_HUM` | t_dry_bulb, rel_hum, pressure | `rm_psychro_t_wet_bulb_from_rel_hum_si` |
| `PSYCHRO.SI_T_WET_BULB_FROM_T_DEW_POINT` | t_dry_bulb, t_dew_point, pressure | `rm_psychro_t_wet_bulb_from_t_dew_point_si` |
| `PSYCHRO.SI_VAP_PRES_FROM_HUM_RATIO` | hum_ratio, pressure | `rm_psychro_vap_pres_from_hum_ratio_si` |
| `PSYCHRO.SI_VAP_PRES_FROM_REL_HUM` | t_dry_bulb, rel_hum | `rm_psychro_vap_pres_from_rel_hum_si` |
| `PSYCHRO.SI_VAP_PRES_FROM_T_DEW_POINT` | t_dew_point | `rm_psychro_vap_pres_from_t_dew_point_si` |
| `PSYCHRO.SI_VAPOR_PRESSURE_DEFICIT` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_vapor_pressure_deficit_si` |
| `PSYCHRO.IP32_CALC_FROM_REL_HUM` | t_dry_bulb, rel_hum, pressure | `rm_psychro_calc_from_rel_hum_ip_f32` |
| `PSYCHRO.IP32_CALC_FROM_T_DEW_POINT` | t_dry_bulb, t_dew_point, pressure | `rm_psychro_calc_from_t_dew_point_ip_f32` |
| `PSYCHRO.IP32_CALC_FROM_T_WET_BULB` | t_dry_bulb, t_wet_bulb, pressure | `rm_psychro_calc_from_t_wet_bulb_ip_f32` |
| `PSYCHRO.IP32_DEGREE_OF_SATURATION` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_degree_of_saturation_ip_f32` |
| `PSYCHRO.IP32_DRY_AIR_DENSITY` | t_dry_bulb, pressure | `rm_psychro_dry_air_density_ip_f32` |
| `PSYCHRO.IP32_DRY_AIR_ENTHALPY` | t_dry_bulb | `rm_psychro_dry_air_enthalpy_ip_f32` |
| `PSYCHRO.IP32_DRY_AIR_VOLUME` | t_dry_bulb, pressure | `rm_psychro_dry_air_volume_ip_f32` |
| `PSYCHRO.IP32_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB` | enthalpy, t_dry_bulb | `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_ip_f32` |
| `PSYCHRO.IP32_HUM_RATIO_FROM_REL_HUM` | t_dry_bulb, rel_hum, pressure | `rm_psychro_hum_ratio_from_rel_hum_ip_f32` |
| `PSYCHRO.IP32_HUM_RATIO_FROM_SPECIFIC_HUM` | specific_hum | `rm_psychro_hum_ratio_from_specific_hum_ip_f32` |
| `PSYCHRO.IP32_HUM_RATIO_FROM_T_DEW_POINT` | t_dew_point, pressure | `rm_psychro_hum_ratio_from_t_dew_point_ip_f32` |
| `PSYCHRO.IP32_HUM_RATIO_FROM_T_WET_BULB` | t_dry_bulb, t_wet_bulb, pressure | `rm_psychro_hum_ratio_from_t_wet_bulb_ip_f32` |
| `PSYCHRO.IP32_HUM_RATIO_FROM_VAP_PRES` | vap_pres, pressure | `rm_psychro_hum_ratio_from_vap_pres_ip_f32` |
| `PSYCHRO.IP32_MOIST_AIR_DENSITY` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_moist_air_density_ip_f32` |
| `PSYCHRO.IP32_MOIST_AIR_ENTHALPY` | t_dry_bulb, hum_ratio | `rm_psychro_moist_air_enthalpy_ip_f32` |
| `PSYCHRO.IP32_MOIST_AIR_VOLUME` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_moist_air_volume_ip_f32` |
| `PSYCHRO.IP32_REL_HUM_FROM_HUM_RATIO` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_rel_hum_from_hum_ratio_ip_f32` |
| `PSYCHRO.IP32_REL_HUM_FROM_T_DEW_POINT` | t_dry_bulb, t_dew_point | `rm_psychro_rel_hum_from_t_dew_point_ip_f32` |
| `PSYCHRO.IP32_REL_HUM_FROM_T_WET_BULB` | t_dry_bulb, t_wet_bulb, pressure | `rm_psychro_rel_hum_from_t_wet_bulb_ip_f32` |
| `PSYCHRO.IP32_REL_HUM_FROM_VAP_PRES` | t_dry_bulb, vap_pres | `rm_psychro_rel_hum_from_vap_pres_ip_f32` |
| `PSYCHRO.IP32_SAT_AIR_ENTHALPY` | t_dry_bulb, pressure | `rm_psychro_sat_air_enthalpy_ip_f32` |
| `PSYCHRO.IP32_SAT_HUM_RATIO` | t_dry_bulb, pressure | `rm_psychro_sat_hum_ratio_ip_f32` |
| `PSYCHRO.IP32_SAT_VAP_PRES` | t_dry_bulb | `rm_psychro_sat_vap_pres_ip_f32` |
| `PSYCHRO.IP32_SEA_LEVEL_PRESSURE` | station_pressure, altitude, t_dry_bulb | `rm_psychro_sea_level_pressure_ip_f32` |
| `PSYCHRO.IP32_SPECIFIC_HUM_FROM_HUM_RATIO` | hum_ratio | `rm_psychro_specific_hum_from_hum_ratio_ip_f32` |
| `PSYCHRO.IP32_STANDARD_ATM_PRESSURE` | altitude | `rm_psychro_standard_atm_pressure_ip_f32` |
| `PSYCHRO.IP32_STANDARD_ATM_TEMPERATURE` | altitude | `rm_psychro_standard_atm_temperature_ip_f32` |
| `PSYCHRO.IP32_STATION_PRESSURE` | sea_level_pressure, altitude, t_dry_bulb | `rm_psychro_station_pressure_ip_f32` |
| `PSYCHRO.IP32_T_DEW_POINT_FROM_HUM_RATIO` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_t_dew_point_from_hum_ratio_ip_f32` |
| `PSYCHRO.IP32_T_DEW_POINT_FROM_REL_HUM` | t_dry_bulb, rel_hum | `rm_psychro_t_dew_point_from_rel_hum_ip_f32` |
| `PSYCHRO.IP32_T_DEW_POINT_FROM_T_WET_BULB` | t_dry_bulb, t_wet_bulb, pressure | `rm_psychro_t_dew_point_from_t_wet_bulb_ip_f32` |
| `PSYCHRO.IP32_T_DEW_POINT_FROM_VAP_PRES` | t_dry_bulb, vap_pres | `rm_psychro_t_dew_point_from_vap_pres_ip_f32` |
| `PSYCHRO.IP32_T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO` | enthalpy, hum_ratio | `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_f32` |
| `PSYCHRO.IP32_T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO` | volume, hum_ratio, pressure | `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip_f32` |
| `PSYCHRO.IP32_T_FAHRENHEIT_FROM_T_RANKINE` | t_rankine | `rm_psychro_t_fahrenheit_from_t_rankine_ip_f32` |
| `PSYCHRO.IP32_T_RANKINE_FROM_T_FAHRENHEIT` | t_fahrenheit | `rm_psychro_t_rankine_from_t_fahrenheit_ip_f32` |
| `PSYCHRO.IP32_T_WET_BULB_FROM_HUM_RATIO` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_t_wet_bulb_from_hum_ratio_ip_f32` |
| `PSYCHRO.IP32_T_WET_BULB_FROM_REL_HUM` | t_dry_bulb, rel_hum, pressure | `rm_psychro_t_wet_bulb_from_rel_hum_ip_f32` |
| `PSYCHRO.IP32_T_WET_BULB_FROM_T_DEW_POINT` | t_dry_bulb, t_dew_point, pressure | `rm_psychro_t_wet_bulb_from_t_dew_point_ip_f32` |
| `PSYCHRO.IP32_VAP_PRES_FROM_HUM_RATIO` | hum_ratio, pressure | `rm_psychro_vap_pres_from_hum_ratio_ip_f32` |
| `PSYCHRO.IP32_VAP_PRES_FROM_REL_HUM` | t_dry_bulb, rel_hum | `rm_psychro_vap_pres_from_rel_hum_ip_f32` |
| `PSYCHRO.IP32_VAP_PRES_FROM_T_DEW_POINT` | t_dew_point | `rm_psychro_vap_pres_from_t_dew_point_ip_f32` |
| `PSYCHRO.IP32_VAPOR_PRESSURE_DEFICIT` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_vapor_pressure_deficit_ip_f32` |
| `PSYCHRO.SI32_CALC_FROM_REL_HUM` | t_dry_bulb, rel_hum, pressure | `rm_psychro_calc_from_rel_hum_si_f32` |
| `PSYCHRO.SI32_CALC_FROM_T_DEW_POINT` | t_dry_bulb, t_dew_point, pressure | `rm_psychro_calc_from_t_dew_point_si_f32` |
| `PSYCHRO.SI32_CALC_FROM_T_WET_BULB` | t_dry_bulb, t_wet_bulb, pressure | `rm_psychro_calc_from_t_wet_bulb_si_f32` |
| `PSYCHRO.SI32_DEGREE_OF_SATURATION` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_degree_of_saturation_si_f32` |
| `PSYCHRO.SI32_DRY_AIR_DENSITY` | t_dry_bulb, pressure | `rm_psychro_dry_air_density_si_f32` |
| `PSYCHRO.SI32_DRY_AIR_ENTHALPY` | t_dry_bulb | `rm_psychro_dry_air_enthalpy_si_f32` |
| `PSYCHRO.SI32_DRY_AIR_VOLUME` | t_dry_bulb, pressure | `rm_psychro_dry_air_volume_si_f32` |
| `PSYCHRO.SI32_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB` | enthalpy, t_dry_bulb | `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_si_f32` |
| `PSYCHRO.SI32_HUM_RATIO_FROM_REL_HUM` | t_dry_bulb, rel_hum, pressure | `rm_psychro_hum_ratio_from_rel_hum_si_f32` |
| `PSYCHRO.SI32_HUM_RATIO_FROM_SPECIFIC_HUM` | specific_hum | `rm_psychro_hum_ratio_from_specific_hum_si_f32` |
| `PSYCHRO.SI32_HUM_RATIO_FROM_T_DEW_POINT` | t_dew_point, pressure | `rm_psychro_hum_ratio_from_t_dew_point_si_f32` |
| `PSYCHRO.SI32_HUM_RATIO_FROM_T_WET_BULB` | t_dry_bulb, t_wet_bulb, pressure | `rm_psychro_hum_ratio_from_t_wet_bulb_si_f32` |
| `PSYCHRO.SI32_HUM_RATIO_FROM_VAP_PRES` | vap_pres, pressure | `rm_psychro_hum_ratio_from_vap_pres_si_f32` |
| `PSYCHRO.SI32_MOIST_AIR_DENSITY` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_moist_air_density_si_f32` |
| `PSYCHRO.SI32_MOIST_AIR_ENTHALPY` | t_dry_bulb, hum_ratio | `rm_psychro_moist_air_enthalpy_si_f32` |
| `PSYCHRO.SI32_MOIST_AIR_VOLUME` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_moist_air_volume_si_f32` |
| `PSYCHRO.SI32_REL_HUM_FROM_HUM_RATIO` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_rel_hum_from_hum_ratio_si_f32` |
| `PSYCHRO.SI32_REL_HUM_FROM_T_DEW_POINT` | t_dry_bulb, t_dew_point | `rm_psychro_rel_hum_from_t_dew_point_si_f32` |
| `PSYCHRO.SI32_REL_HUM_FROM_T_WET_BULB` | t_dry_bulb, t_wet_bulb, pressure | `rm_psychro_rel_hum_from_t_wet_bulb_si_f32` |
| `PSYCHRO.SI32_REL_HUM_FROM_VAP_PRES` | t_dry_bulb, vap_pres | `rm_psychro_rel_hum_from_vap_pres_si_f32` |
| `PSYCHRO.SI32_SAT_AIR_ENTHALPY` | t_dry_bulb, pressure | `rm_psychro_sat_air_enthalpy_si_f32` |
| `PSYCHRO.SI32_SAT_HUM_RATIO` | t_dry_bulb, pressure | `rm_psychro_sat_hum_ratio_si_f32` |
| `PSYCHRO.SI32_SAT_VAP_PRES` | t_dry_bulb | `rm_psychro_sat_vap_pres_si_f32` |
| `PSYCHRO.SI32_SEA_LEVEL_PRESSURE` | station_pressure, altitude, t_dry_bulb | `rm_psychro_sea_level_pressure_si_f32` |
| `PSYCHRO.SI32_SPECIFIC_HUM_FROM_HUM_RATIO` | hum_ratio | `rm_psychro_specific_hum_from_hum_ratio_si_f32` |
| `PSYCHRO.SI32_STANDARD_ATM_PRESSURE` | altitude | `rm_psychro_standard_atm_pressure_si_f32` |
| `PSYCHRO.SI32_STANDARD_ATM_TEMPERATURE` | altitude | `rm_psychro_standard_atm_temperature_si_f32` |
| `PSYCHRO.SI32_STATION_PRESSURE` | sea_level_pressure, altitude, t_dry_bulb | `rm_psychro_station_pressure_si_f32` |
| `PSYCHRO.SI32_T_CELSIUS_FROM_T_KELVIN` | t_kelvin | `rm_psychro_t_celsius_from_t_kelvin_si_f32` |
| `PSYCHRO.SI32_T_DEW_POINT_FROM_HUM_RATIO` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_t_dew_point_from_hum_ratio_si_f32` |
| `PSYCHRO.SI32_T_DEW_POINT_FROM_REL_HUM` | t_dry_bulb, rel_hum | `rm_psychro_t_dew_point_from_rel_hum_si_f32` |
| `PSYCHRO.SI32_T_DEW_POINT_FROM_T_WET_BULB` | t_dry_bulb, t_wet_bulb, pressure | `rm_psychro_t_dew_point_from_t_wet_bulb_si_f32` |
| `PSYCHRO.SI32_T_DEW_POINT_FROM_VAP_PRES` | t_dry_bulb, vap_pres | `rm_psychro_t_dew_point_from_vap_pres_si_f32` |
| `PSYCHRO.SI32_T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO` | enthalpy, hum_ratio | `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_f32` |
| `PSYCHRO.SI32_T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO` | volume, hum_ratio, pressure | `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_si_f32` |
| `PSYCHRO.SI32_T_KELVIN_FROM_T_CELSIUS` | t_celsius | `rm_psychro_t_kelvin_from_t_celsius_si_f32` |
| `PSYCHRO.SI32_T_WET_BULB_FROM_HUM_RATIO` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_t_wet_bulb_from_hum_ratio_si_f32` |
| `PSYCHRO.SI32_T_WET_BULB_FROM_REL_HUM` | t_dry_bulb, rel_hum, pressure | `rm_psychro_t_wet_bulb_from_rel_hum_si_f32` |
| `PSYCHRO.SI32_T_WET_BULB_FROM_T_DEW_POINT` | t_dry_bulb, t_dew_point, pressure | `rm_psychro_t_wet_bulb_from_t_dew_point_si_f32` |
| `PSYCHRO.SI32_VAP_PRES_FROM_HUM_RATIO` | hum_ratio, pressure | `rm_psychro_vap_pres_from_hum_ratio_si_f32` |
| `PSYCHRO.SI32_VAP_PRES_FROM_REL_HUM` | t_dry_bulb, rel_hum | `rm_psychro_vap_pres_from_rel_hum_si_f32` |
| `PSYCHRO.SI32_VAP_PRES_FROM_T_DEW_POINT` | t_dew_point | `rm_psychro_vap_pres_from_t_dew_point_si_f32` |
| `PSYCHRO.SI32_VAPOR_PRESSURE_DEFICIT` | t_dry_bulb, hum_ratio, pressure | `rm_psychro_vapor_pressure_deficit_si_f32` |

### `PSYCHRO.CALC_FROM_REL_HUM`

**In plain words:** All IP moist-air properties from relative humidity. Row: hum_ratio lb/lb, t_wet_bulb degF, t_dew_point degF, vap_pres psi, enthalpy Btu/lb, volume ft3/lb, degree_of_saturation.

**Call:** `=PSYCHRO.CALC_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP | Dry-bulb temperature in degF, -148 to 392. | see meaning |
| rel_hum | number | IP | Relative humidity fraction, 0 to 1. | see meaning |
| pressure | number | IP | Total pressure in psi, above 0. | see meaning |

**Result:** a row of 7 numbers in the order of the help text. Use it as an array formula.

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.CALC_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)` with IP values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_calc_from_rel_hum_ip` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.CALC_FROM_T_DEW_POINT`

**In plain words:** All IP moist-air properties from dew-point temperature. Row: hum_ratio lb/lb, t_wet_bulb degF, rel_hum, vap_pres psi, enthalpy Btu/lb, volume ft3/lb, degree_of_saturation.

**Call:** `=PSYCHRO.CALC_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP | Dry-bulb temperature in degF, -148 to 392. | see meaning |
| t_dew_point | number | IP | Dew-point temperature in degF, -148 to 392, at most the dry bulb. | see meaning |
| pressure | number | IP | Total pressure in psi, above 0. | see meaning |

**Result:** a row of 7 numbers in the order of the help text. Use it as an array formula.

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.CALC_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)` with IP values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_calc_from_t_dew_point_ip` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.CALC_FROM_T_WET_BULB`

**In plain words:** All IP moist-air properties from wet-bulb temperature. Row: hum_ratio lb/lb, t_dew_point degF, rel_hum, vap_pres psi, enthalpy Btu/lb, volume ft3/lb, degree_of_saturation.

**Call:** `=PSYCHRO.CALC_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP | Dry-bulb temperature in degF, -148 to 392. | see meaning |
| t_wet_bulb | number | IP | Wet-bulb temperature in degF, -148 to 392, at most the dry bulb. | see meaning |
| pressure | number | IP | Total pressure in psi, above 0. | see meaning |

**Result:** a row of 7 numbers in the order of the help text. Use it as an array formula.

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.CALC_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)` with IP values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_calc_from_t_wet_bulb_ip` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.DEGREE_OF_SATURATION`

**In plain words:** IP humidity ratio divided by saturated humidity ratio. Returns degree of saturation, dimensionless (1).

**Call:** `=PSYCHRO.DEGREE_OF_SATURATION(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP | Dry-bulb temperature in degF, -148 to 392. | see meaning |
| hum_ratio | number | IP | Humidity ratio in lb/lb, 0 or more; floored at 1e-7. | see meaning |
| pressure | number | IP | Total pressure in psi, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.DEGREE_OF_SATURATION(t_dry_bulb, hum_ratio, pressure)` with IP values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_degree_of_saturation_ip` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.DRY_AIR_DENSITY`

**In plain words:** Density of dry air. Returns lb/ft3.

**Call:** `=PSYCHRO.DRY_AIR_DENSITY(t_dry_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP | Dry-bulb temperature in degF. | see meaning |
| pressure | number | IP | Total pressure in psi, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.DRY_AIR_DENSITY(t_dry_bulb, pressure)` with IP values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_dry_air_density_ip` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.DRY_AIR_ENTHALPY`

**In plain words:** Enthalpy of dry air. Returns Btu/lb.

**Call:** `=PSYCHRO.DRY_AIR_ENTHALPY(t_dry_bulb)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP | Dry-bulb temperature in degF. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.DRY_AIR_ENTHALPY(t_dry_bulb)` with IP values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_dry_air_enthalpy_ip` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.DRY_AIR_VOLUME`

**In plain words:** Specific volume of dry air. Returns ft3/lb.

**Call:** `=PSYCHRO.DRY_AIR_VOLUME(t_dry_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP | Dry-bulb temperature in degF. | see meaning |
| pressure | number | IP | Total pressure in psi, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.DRY_AIR_VOLUME(t_dry_bulb, pressure)` with IP values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_dry_air_volume_ip` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB`

**In plain words:** Humidity ratio from enthalpy and dry-bulb temperature. Returns lb/lb.

**Call:** `=PSYCHRO.HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB(enthalpy, t_dry_bulb)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| enthalpy | number | IP | Enthalpy in Btu/lb. | see meaning |
| t_dry_bulb | number | IP | Dry-bulb temperature in degF. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB(enthalpy, t_dry_bulb)` with IP values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_ip` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.HUM_RATIO_FROM_REL_HUM`

**In plain words:** Humidity ratio from relative humidity. Returns lb/lb.

**Call:** `=PSYCHRO.HUM_RATIO_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP | Dry-bulb temperature in degF, -148 to 392. | see meaning |
| rel_hum | number | IP | Relative humidity fraction, 0 to 1. | see meaning |
| pressure | number | IP | Total pressure in psi, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.HUM_RATIO_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)` with IP values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_hum_ratio_from_rel_hum_ip` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.HUM_RATIO_FROM_SPECIFIC_HUM`

**In plain words:** Humidity ratio from specific humidity. Returns lb/lb.

**Call:** `=PSYCHRO.HUM_RATIO_FROM_SPECIFIC_HUM(specific_hum)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| specific_hum | number | IP | Specific humidity in lb/lb, 0 to below 1. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.HUM_RATIO_FROM_SPECIFIC_HUM(specific_hum)` with IP values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_hum_ratio_from_specific_hum_ip` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.HUM_RATIO_FROM_T_DEW_POINT`

**In plain words:** Humidity ratio from dew-point temperature. Returns lb/lb.

**Call:** `=PSYCHRO.HUM_RATIO_FROM_T_DEW_POINT(t_dew_point, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dew_point | number | IP | Dew-point temperature in degF, -148 to 392. | see meaning |
| pressure | number | IP | Total pressure in psi, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.HUM_RATIO_FROM_T_DEW_POINT(t_dew_point, pressure)` with IP values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_hum_ratio_from_t_dew_point_ip` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.HUM_RATIO_FROM_T_WET_BULB`

**In plain words:** Humidity ratio from wet-bulb temperature. Returns lb/lb.

**Call:** `=PSYCHRO.HUM_RATIO_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP | Dry-bulb temperature in degF, -148 to 392. | see meaning |
| t_wet_bulb | number | IP | Wet-bulb temperature in degF, at most the dry bulb. | see meaning |
| pressure | number | IP | Total pressure in psi, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.HUM_RATIO_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)` with IP values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_hum_ratio_from_t_wet_bulb_ip` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.HUM_RATIO_FROM_VAP_PRES`

**In plain words:** Humidity ratio from vapour pressure. Returns lb/lb.

**Call:** `=PSYCHRO.HUM_RATIO_FROM_VAP_PRES(vap_pres, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| vap_pres | number | IP | Vapour pressure in psi, 0 or more. | see meaning |
| pressure | number | IP | Total pressure in psi, above the vapour pressure. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.HUM_RATIO_FROM_VAP_PRES(vap_pres, pressure)` with IP values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_hum_ratio_from_vap_pres_ip` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.MOIST_AIR_DENSITY`

**In plain words:** Density of moist air. Returns lb/ft3.

**Call:** `=PSYCHRO.MOIST_AIR_DENSITY(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP | Dry-bulb temperature in degF. | see meaning |
| hum_ratio | number | IP | Humidity ratio in lb/lb, 0 or more. | see meaning |
| pressure | number | IP | Total pressure in psi, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.MOIST_AIR_DENSITY(t_dry_bulb, hum_ratio, pressure)` with IP values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_moist_air_density_ip` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.MOIST_AIR_ENTHALPY`

**In plain words:** Enthalpy of moist air. Returns Btu/lb.

**Call:** `=PSYCHRO.MOIST_AIR_ENTHALPY(t_dry_bulb, hum_ratio)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP | Dry-bulb temperature in degF. | see meaning |
| hum_ratio | number | IP | Humidity ratio in lb/lb, 0 or more. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.MOIST_AIR_ENTHALPY(t_dry_bulb, hum_ratio)` with IP values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_moist_air_enthalpy_ip` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.MOIST_AIR_VOLUME`

**In plain words:** Specific volume of moist air. Returns ft3/lb.

**Call:** `=PSYCHRO.MOIST_AIR_VOLUME(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP | Dry-bulb temperature in degF. | see meaning |
| hum_ratio | number | IP | Humidity ratio in lb/lb, 0 or more. | see meaning |
| pressure | number | IP | Total pressure in psi, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.MOIST_AIR_VOLUME(t_dry_bulb, hum_ratio, pressure)` with IP values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_moist_air_volume_ip` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.REL_HUM_FROM_HUM_RATIO`

**In plain words:** Relative humidity from humidity ratio. Returns a fraction (1).

**Call:** `=PSYCHRO.REL_HUM_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP | Dry-bulb temperature in degF, -148 to 392. | see meaning |
| hum_ratio | number | IP | Humidity ratio in lb/lb, 0 or more. | see meaning |
| pressure | number | IP | Total pressure in psi, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.REL_HUM_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)` with IP values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_rel_hum_from_hum_ratio_ip` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.REL_HUM_FROM_T_DEW_POINT`

**In plain words:** Relative humidity from dew-point temperature. Returns a fraction (1).

**Call:** `=PSYCHRO.REL_HUM_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP | Dry-bulb temperature in degF, -148 to 392. | see meaning |
| t_dew_point | number | IP | Dew-point temperature in degF, at most the dry bulb. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.REL_HUM_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point)` with IP values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_rel_hum_from_t_dew_point_ip` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.REL_HUM_FROM_T_WET_BULB`

**In plain words:** Relative humidity from wet-bulb temperature. Returns a fraction (1).

**Call:** `=PSYCHRO.REL_HUM_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP | Dry-bulb temperature in degF, -148 to 392. | see meaning |
| t_wet_bulb | number | IP | Wet-bulb temperature in degF, at most the dry bulb. | see meaning |
| pressure | number | IP | Total pressure in psi, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.REL_HUM_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)` with IP values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_rel_hum_from_t_wet_bulb_ip` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.REL_HUM_FROM_VAP_PRES`

**In plain words:** Relative humidity from vapour pressure. Returns a fraction (1).

**Call:** `=PSYCHRO.REL_HUM_FROM_VAP_PRES(t_dry_bulb, vap_pres)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP | Dry-bulb temperature in degF, -148 to 392. | see meaning |
| vap_pres | number | IP | Vapour pressure in psi, 0 or more. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.REL_HUM_FROM_VAP_PRES(t_dry_bulb, vap_pres)` with IP values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_rel_hum_from_vap_pres_ip` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SAT_AIR_ENTHALPY`

**In plain words:** Enthalpy of saturated air. Returns Btu/lb.

**Call:** `=PSYCHRO.SAT_AIR_ENTHALPY(t_dry_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP | Dry-bulb temperature in degF, -148 to 392. | see meaning |
| pressure | number | IP | Total pressure in psi, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SAT_AIR_ENTHALPY(t_dry_bulb, pressure)` with IP values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_sat_air_enthalpy_ip` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SAT_HUM_RATIO`

**In plain words:** Humidity ratio of saturated air. Returns lb/lb.

**Call:** `=PSYCHRO.SAT_HUM_RATIO(t_dry_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP | Dry-bulb temperature in degF, -148 to 392. | see meaning |
| pressure | number | IP | Total pressure in psi, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SAT_HUM_RATIO(t_dry_bulb, pressure)` with IP values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_sat_hum_ratio_ip` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SAT_VAP_PRES`

**In plain words:** Saturation vapour pressure. Returns psi.

**Call:** `=PSYCHRO.SAT_VAP_PRES(t_dry_bulb)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP | Dry-bulb temperature in degF, -148 to 392. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SAT_VAP_PRES(t_dry_bulb)` with IP values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_sat_vap_pres_ip` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SEA_LEVEL_PRESSURE`

**In plain words:** Sea-level pressure from station pressure. Returns psi.

**Call:** `=PSYCHRO.SEA_LEVEL_PRESSURE(station_pressure, altitude, t_dry_bulb)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| station_pressure | number | IP | Station pressure in psi, above 0. | see meaning |
| altitude | number | IP | Altitude in ft. | see meaning |
| t_dry_bulb | number | IP | Dry-bulb temperature in degF. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SEA_LEVEL_PRESSURE(station_pressure, altitude, t_dry_bulb)` with IP values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_sea_level_pressure_ip` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SPECIFIC_HUM_FROM_HUM_RATIO`

**In plain words:** Specific humidity from humidity ratio. Returns lb/lb.

**Call:** `=PSYCHRO.SPECIFIC_HUM_FROM_HUM_RATIO(hum_ratio)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| hum_ratio | number | IP | Humidity ratio in lb/lb, 0 or more. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SPECIFIC_HUM_FROM_HUM_RATIO(hum_ratio)` with IP values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_specific_hum_from_hum_ratio_ip` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.STANDARD_ATM_PRESSURE`

**In plain words:** Standard-atmosphere pressure. Returns psi.

**Call:** `=PSYCHRO.STANDARD_ATM_PRESSURE(altitude)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| altitude | number | IP | Altitude in ft, below about 145446. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.STANDARD_ATM_PRESSURE(altitude)` with IP values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_standard_atm_pressure_ip` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.STANDARD_ATM_TEMPERATURE`

**In plain words:** Standard-atmosphere temperature. Returns degF.

**Call:** `=PSYCHRO.STANDARD_ATM_TEMPERATURE(altitude)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| altitude | number | IP | Altitude in ft. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.STANDARD_ATM_TEMPERATURE(altitude)` with IP values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_standard_atm_temperature_ip` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.STATION_PRESSURE`

**In plain words:** Station pressure from sea-level pressure. Returns psi.

**Call:** `=PSYCHRO.STATION_PRESSURE(sea_level_pressure, altitude, t_dry_bulb)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| sea_level_pressure | number | IP | Sea-level pressure in psi, above 0. | see meaning |
| altitude | number | IP | Altitude in ft. | see meaning |
| t_dry_bulb | number | IP | Dry-bulb temperature in degF. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.STATION_PRESSURE(sea_level_pressure, altitude, t_dry_bulb)` with IP values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_station_pressure_ip` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.T_DEW_POINT_FROM_HUM_RATIO`

**In plain words:** Dew-point temperature from humidity ratio. Returns degF.

**Call:** `=PSYCHRO.T_DEW_POINT_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP | Dry-bulb temperature in degF, -148 to 392. | see meaning |
| hum_ratio | number | IP | Humidity ratio in lb/lb, 0 or more. | see meaning |
| pressure | number | IP | Total pressure in psi, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.T_DEW_POINT_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)` with IP values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_t_dew_point_from_hum_ratio_ip` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.T_DEW_POINT_FROM_REL_HUM`

**In plain words:** Dew-point temperature from relative humidity. Returns degF.

**Call:** `=PSYCHRO.T_DEW_POINT_FROM_REL_HUM(t_dry_bulb, rel_hum)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP | Dry-bulb temperature in degF, -148 to 392. | see meaning |
| rel_hum | number | IP | Relative humidity fraction, 0 to 1. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.T_DEW_POINT_FROM_REL_HUM(t_dry_bulb, rel_hum)` with IP values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_t_dew_point_from_rel_hum_ip` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.T_DEW_POINT_FROM_T_WET_BULB`

**In plain words:** Dew-point temperature from wet-bulb temperature. Returns degF.

**Call:** `=PSYCHRO.T_DEW_POINT_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP | Dry-bulb temperature in degF, -148 to 392. | see meaning |
| t_wet_bulb | number | IP | Wet-bulb temperature in degF, at most the dry bulb. | see meaning |
| pressure | number | IP | Total pressure in psi, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.T_DEW_POINT_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)` with IP values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_t_dew_point_from_t_wet_bulb_ip` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.T_DEW_POINT_FROM_VAP_PRES`

**In plain words:** Dew-point temperature from vapour pressure. Returns degF.

**Call:** `=PSYCHRO.T_DEW_POINT_FROM_VAP_PRES(t_dry_bulb, vap_pres)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP | Dry-bulb temperature in degF, -148 to 392. | see meaning |
| vap_pres | number | IP | Vapour pressure in psi, inside the saturation range. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.T_DEW_POINT_FROM_VAP_PRES(t_dry_bulb, vap_pres)` with IP values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_t_dew_point_from_vap_pres_ip` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO`

**In plain words:** Dry-bulb temperature from enthalpy and humidity ratio. Returns degF.

**Call:** `=PSYCHRO.T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO(enthalpy, hum_ratio)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| enthalpy | number | IP | Enthalpy in Btu/lb. | see meaning |
| hum_ratio | number | IP | Humidity ratio in lb/lb, 0 or more. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO(enthalpy, hum_ratio)` with IP values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO`

**In plain words:** Dry-bulb temperature from moist-air volume. Returns degF.

**Call:** `=PSYCHRO.T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO(volume, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| volume | number | IP | Specific volume in ft3/lb. | see meaning |
| hum_ratio | number | IP | Humidity ratio in lb/lb, 0 or more. | see meaning |
| pressure | number | IP | Total pressure in psi, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO(volume, hum_ratio, pressure)` with IP values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.T_FAHRENHEIT_FROM_T_RANKINE`

**In plain words:** Temperature in degrees Fahrenheit from degrees Rankine. Returns degF.

**Call:** `=PSYCHRO.T_FAHRENHEIT_FROM_T_RANKINE(t_rankine)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_rankine | number | IP | Temperature in degR. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.T_FAHRENHEIT_FROM_T_RANKINE(t_rankine)` with IP values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_t_fahrenheit_from_t_rankine_ip` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.T_RANKINE_FROM_T_FAHRENHEIT`

**In plain words:** Temperature in degrees Rankine from degrees Fahrenheit. Returns degR.

**Call:** `=PSYCHRO.T_RANKINE_FROM_T_FAHRENHEIT(t_fahrenheit)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_fahrenheit | number | IP | Temperature in degF. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.T_RANKINE_FROM_T_FAHRENHEIT(t_fahrenheit)` with IP values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_t_rankine_from_t_fahrenheit_ip` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.T_WET_BULB_FROM_HUM_RATIO`

**In plain words:** Wet-bulb temperature from humidity ratio. Returns degF.

**Call:** `=PSYCHRO.T_WET_BULB_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP | Dry-bulb temperature in degF, -148 to 392. | see meaning |
| hum_ratio | number | IP | Humidity ratio in lb/lb, 0 or more. | see meaning |
| pressure | number | IP | Total pressure in psi, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.T_WET_BULB_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)` with IP values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_t_wet_bulb_from_hum_ratio_ip` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.T_WET_BULB_FROM_REL_HUM`

**In plain words:** Wet-bulb temperature from relative humidity. Returns degF.

**Call:** `=PSYCHRO.T_WET_BULB_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP | Dry-bulb temperature in degF, -148 to 392. | see meaning |
| rel_hum | number | IP | Relative humidity fraction, 0 to 1. | see meaning |
| pressure | number | IP | Total pressure in psi, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.T_WET_BULB_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)` with IP values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_t_wet_bulb_from_rel_hum_ip` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.T_WET_BULB_FROM_T_DEW_POINT`

**In plain words:** Wet-bulb temperature from dew-point temperature. Returns degF.

**Call:** `=PSYCHRO.T_WET_BULB_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP | Dry-bulb temperature in degF, -148 to 392. | see meaning |
| t_dew_point | number | IP | Dew-point temperature in degF, at most the dry bulb. | see meaning |
| pressure | number | IP | Total pressure in psi, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.T_WET_BULB_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)` with IP values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_t_wet_bulb_from_t_dew_point_ip` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.VAP_PRES_FROM_HUM_RATIO`

**In plain words:** Vapour pressure from humidity ratio. Returns psi.

**Call:** `=PSYCHRO.VAP_PRES_FROM_HUM_RATIO(hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| hum_ratio | number | IP | Humidity ratio in lb/lb, 0 or more. | see meaning |
| pressure | number | IP | Total pressure in psi, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.VAP_PRES_FROM_HUM_RATIO(hum_ratio, pressure)` with IP values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_vap_pres_from_hum_ratio_ip` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.VAP_PRES_FROM_REL_HUM`

**In plain words:** Vapour pressure from relative humidity. Returns psi.

**Call:** `=PSYCHRO.VAP_PRES_FROM_REL_HUM(t_dry_bulb, rel_hum)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP | Dry-bulb temperature in degF, -148 to 392. | see meaning |
| rel_hum | number | IP | Relative humidity fraction, 0 to 1. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.VAP_PRES_FROM_REL_HUM(t_dry_bulb, rel_hum)` with IP values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_vap_pres_from_rel_hum_ip` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.VAP_PRES_FROM_T_DEW_POINT`

**In plain words:** Vapour pressure from dew-point temperature. Returns psi.

**Call:** `=PSYCHRO.VAP_PRES_FROM_T_DEW_POINT(t_dew_point)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dew_point | number | IP | Dew-point temperature in degF, -148 to 392. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.VAP_PRES_FROM_T_DEW_POINT(t_dew_point)` with IP values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_vap_pres_from_t_dew_point_ip` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.VAPOR_PRESSURE_DEFICIT`

**In plain words:** Saturation vapour pressure minus vapour pressure. Returns psi.

**Call:** `=PSYCHRO.VAPOR_PRESSURE_DEFICIT(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP | Dry-bulb temperature in degF, -148 to 392. | see meaning |
| hum_ratio | number | IP | Humidity ratio in lb/lb, 0 or more. | see meaning |
| pressure | number | IP | Total pressure in psi, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.VAPOR_PRESSURE_DEFICIT(t_dry_bulb, hum_ratio, pressure)` with IP values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_vapor_pressure_deficit_ip` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI_CALC_FROM_REL_HUM`

**In plain words:** All SI moist-air properties from relative humidity. Row: hum_ratio kg/kg, t_wet_bulb degC, t_dew_point degC, vap_pres Pa, enthalpy J/kg, volume m3/kg, degree_of_saturation.

**Call:** `=PSYCHRO.SI_CALC_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI | Dry-bulb temperature in degC, -100 to 200. | see meaning |
| rel_hum | number | SI | Relative humidity fraction, 0 to 1. | see meaning |
| pressure | number | SI | Total pressure in Pa, above 0. | see meaning |

**Result:** a row of 7 numbers in the order of the help text. Use it as an array formula.

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI_CALC_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)` with SI values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_calc_from_rel_hum_si` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI_CALC_FROM_T_DEW_POINT`

**In plain words:** All SI moist-air properties from dew-point temperature. Row: hum_ratio kg/kg, t_wet_bulb degC, rel_hum, vap_pres Pa, enthalpy J/kg, volume m3/kg, degree_of_saturation.

**Call:** `=PSYCHRO.SI_CALC_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI | Dry-bulb temperature in degC, -100 to 200. | see meaning |
| t_dew_point | number | SI | Dew-point temperature in degC, at most the dry bulb. | see meaning |
| pressure | number | SI | Total pressure in Pa, above 0. | see meaning |

**Result:** a row of 7 numbers in the order of the help text. Use it as an array formula.

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI_CALC_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)` with SI values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_calc_from_t_dew_point_si` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI_CALC_FROM_T_WET_BULB`

**In plain words:** All SI moist-air properties from wet-bulb temperature. Row: hum_ratio kg/kg, t_dew_point degC, rel_hum, vap_pres Pa, enthalpy J/kg, volume m3/kg, degree_of_saturation.

**Call:** `=PSYCHRO.SI_CALC_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI | Dry-bulb temperature in degC, -100 to 200. | see meaning |
| t_wet_bulb | number | SI | Wet-bulb temperature in degC, at most the dry bulb. | see meaning |
| pressure | number | SI | Total pressure in Pa, above 0. | see meaning |

**Result:** a row of 7 numbers in the order of the help text. Use it as an array formula.

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI_CALC_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)` with SI values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_calc_from_t_wet_bulb_si` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI_DEGREE_OF_SATURATION`

**In plain words:** SI humidity ratio divided by saturated humidity ratio. Returns a fraction (1).

**Call:** `=PSYCHRO.SI_DEGREE_OF_SATURATION(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI | Dry-bulb temperature in degC, -100 to 200. | see meaning |
| hum_ratio | number | SI | Humidity ratio in kg/kg, 0 or more. | see meaning |
| pressure | number | SI | Total pressure in Pa, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI_DEGREE_OF_SATURATION(t_dry_bulb, hum_ratio, pressure)` with SI values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_degree_of_saturation_si` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI_DRY_AIR_DENSITY`

**In plain words:** Density of dry air. Returns kg/m3.

**Call:** `=PSYCHRO.SI_DRY_AIR_DENSITY(t_dry_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI | Dry-bulb temperature in degC. | see meaning |
| pressure | number | SI | Total pressure in Pa, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI_DRY_AIR_DENSITY(t_dry_bulb, pressure)` with SI values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_dry_air_density_si` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI_DRY_AIR_ENTHALPY`

**In plain words:** Enthalpy of dry air. Returns J/kg.

**Call:** `=PSYCHRO.SI_DRY_AIR_ENTHALPY(t_dry_bulb)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI | Dry-bulb temperature in degC. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI_DRY_AIR_ENTHALPY(t_dry_bulb)` with SI values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_dry_air_enthalpy_si` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI_DRY_AIR_VOLUME`

**In plain words:** Specific volume of dry air. Returns m3/kg.

**Call:** `=PSYCHRO.SI_DRY_AIR_VOLUME(t_dry_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI | Dry-bulb temperature in degC. | see meaning |
| pressure | number | SI | Total pressure in Pa, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI_DRY_AIR_VOLUME(t_dry_bulb, pressure)` with SI values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_dry_air_volume_si` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB`

**In plain words:** Humidity ratio from enthalpy and dry-bulb temperature. Returns kg/kg.

**Call:** `=PSYCHRO.SI_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB(enthalpy, t_dry_bulb)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| enthalpy | number | SI | Enthalpy in J/kg. | see meaning |
| t_dry_bulb | number | SI | Dry-bulb temperature in degC. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB(enthalpy, t_dry_bulb)` with SI values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_si` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI_HUM_RATIO_FROM_REL_HUM`

**In plain words:** Humidity ratio from relative humidity. Returns kg/kg.

**Call:** `=PSYCHRO.SI_HUM_RATIO_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI | Dry-bulb temperature in degC, -100 to 200. | see meaning |
| rel_hum | number | SI | Relative humidity fraction, 0 to 1. | see meaning |
| pressure | number | SI | Total pressure in Pa, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI_HUM_RATIO_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)` with SI values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_hum_ratio_from_rel_hum_si` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI_HUM_RATIO_FROM_SPECIFIC_HUM`

**In plain words:** Humidity ratio from specific humidity. Returns kg/kg.

**Call:** `=PSYCHRO.SI_HUM_RATIO_FROM_SPECIFIC_HUM(specific_hum)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| specific_hum | number | SI | Specific humidity in kg/kg, 0 to below 1. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI_HUM_RATIO_FROM_SPECIFIC_HUM(specific_hum)` with SI values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_hum_ratio_from_specific_hum_si` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI_HUM_RATIO_FROM_T_DEW_POINT`

**In plain words:** Humidity ratio from dew-point temperature. Returns kg/kg.

**Call:** `=PSYCHRO.SI_HUM_RATIO_FROM_T_DEW_POINT(t_dew_point, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dew_point | number | SI | Dew-point temperature in degC, -100 to 200. | see meaning |
| pressure | number | SI | Total pressure in Pa, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI_HUM_RATIO_FROM_T_DEW_POINT(t_dew_point, pressure)` with SI values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_hum_ratio_from_t_dew_point_si` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI_HUM_RATIO_FROM_T_WET_BULB`

**In plain words:** Humidity ratio from wet-bulb temperature. Returns kg/kg.

**Call:** `=PSYCHRO.SI_HUM_RATIO_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI | Dry-bulb temperature in degC. | see meaning |
| t_wet_bulb | number | SI | Wet-bulb temperature in degC, at most the dry bulb. | see meaning |
| pressure | number | SI | Total pressure in Pa, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI_HUM_RATIO_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)` with SI values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_hum_ratio_from_t_wet_bulb_si` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI_HUM_RATIO_FROM_VAP_PRES`

**In plain words:** Humidity ratio from vapour pressure. Returns kg/kg.

**Call:** `=PSYCHRO.SI_HUM_RATIO_FROM_VAP_PRES(vap_pres, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| vap_pres | number | SI | Vapour pressure in Pa, 0 or more. | see meaning |
| pressure | number | SI | Total pressure in Pa, above the vapour pressure. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI_HUM_RATIO_FROM_VAP_PRES(vap_pres, pressure)` with SI values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_hum_ratio_from_vap_pres_si` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI_MOIST_AIR_DENSITY`

**In plain words:** Density of moist air. Returns kg/m3.

**Call:** `=PSYCHRO.SI_MOIST_AIR_DENSITY(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI | Dry-bulb temperature in degC. | see meaning |
| hum_ratio | number | SI | Humidity ratio in kg/kg, 0 or more. | see meaning |
| pressure | number | SI | Total pressure in Pa, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI_MOIST_AIR_DENSITY(t_dry_bulb, hum_ratio, pressure)` with SI values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_moist_air_density_si` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI_MOIST_AIR_ENTHALPY`

**In plain words:** Enthalpy of moist air. Returns J/kg.

**Call:** `=PSYCHRO.SI_MOIST_AIR_ENTHALPY(t_dry_bulb, hum_ratio)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI | Dry-bulb temperature in degC. | see meaning |
| hum_ratio | number | SI | Humidity ratio in kg/kg, 0 or more. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI_MOIST_AIR_ENTHALPY(t_dry_bulb, hum_ratio)` with SI values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_moist_air_enthalpy_si` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI_MOIST_AIR_VOLUME`

**In plain words:** Specific volume of moist air. Returns m3/kg.

**Call:** `=PSYCHRO.SI_MOIST_AIR_VOLUME(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI | Dry-bulb temperature in degC. | see meaning |
| hum_ratio | number | SI | Humidity ratio in kg/kg, 0 or more. | see meaning |
| pressure | number | SI | Total pressure in Pa, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI_MOIST_AIR_VOLUME(t_dry_bulb, hum_ratio, pressure)` with SI values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_moist_air_volume_si` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI_REL_HUM_FROM_HUM_RATIO`

**In plain words:** Relative humidity from humidity ratio. Returns a fraction (1).

**Call:** `=PSYCHRO.SI_REL_HUM_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI | Dry-bulb temperature in degC, -100 to 200. | see meaning |
| hum_ratio | number | SI | Humidity ratio in kg/kg, 0 or more. | see meaning |
| pressure | number | SI | Total pressure in Pa, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI_REL_HUM_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)` with SI values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_rel_hum_from_hum_ratio_si` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI_REL_HUM_FROM_T_DEW_POINT`

**In plain words:** Relative humidity from dew-point temperature. Returns a fraction (1).

**Call:** `=PSYCHRO.SI_REL_HUM_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI | Dry-bulb temperature in degC, -100 to 200. | see meaning |
| t_dew_point | number | SI | Dew-point temperature in degC, at most the dry bulb. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI_REL_HUM_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point)` with SI values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_rel_hum_from_t_dew_point_si` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI_REL_HUM_FROM_T_WET_BULB`

**In plain words:** Relative humidity from wet-bulb temperature. Returns a fraction (1).

**Call:** `=PSYCHRO.SI_REL_HUM_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI | Dry-bulb temperature in degC, -100 to 200. | see meaning |
| t_wet_bulb | number | SI | Wet-bulb temperature in degC, at most the dry bulb. | see meaning |
| pressure | number | SI | Total pressure in Pa, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI_REL_HUM_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)` with SI values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_rel_hum_from_t_wet_bulb_si` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI_REL_HUM_FROM_VAP_PRES`

**In plain words:** Relative humidity from vapour pressure. Returns a fraction (1).

**Call:** `=PSYCHRO.SI_REL_HUM_FROM_VAP_PRES(t_dry_bulb, vap_pres)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI | Dry-bulb temperature in degC, -100 to 200. | see meaning |
| vap_pres | number | SI | Vapour pressure in Pa, 0 or more. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI_REL_HUM_FROM_VAP_PRES(t_dry_bulb, vap_pres)` with SI values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_rel_hum_from_vap_pres_si` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI_SAT_AIR_ENTHALPY`

**In plain words:** Enthalpy of saturated air. Returns J/kg.

**Call:** `=PSYCHRO.SI_SAT_AIR_ENTHALPY(t_dry_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI | Dry-bulb temperature in degC, -100 to 200. | see meaning |
| pressure | number | SI | Total pressure in Pa, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI_SAT_AIR_ENTHALPY(t_dry_bulb, pressure)` with SI values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_sat_air_enthalpy_si` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI_SAT_HUM_RATIO`

**In plain words:** Humidity ratio of saturated air. Returns kg/kg.

**Call:** `=PSYCHRO.SI_SAT_HUM_RATIO(t_dry_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI | Dry-bulb temperature in degC, -100 to 200. | see meaning |
| pressure | number | SI | Total pressure in Pa, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI_SAT_HUM_RATIO(t_dry_bulb, pressure)` with SI values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_sat_hum_ratio_si` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI_SAT_VAP_PRES`

**In plain words:** Saturation vapour pressure. Returns Pa.

**Call:** `=PSYCHRO.SI_SAT_VAP_PRES(t_dry_bulb)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI | Dry-bulb temperature in degC, -100 to 200. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI_SAT_VAP_PRES(t_dry_bulb)` with SI values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_sat_vap_pres_si` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI_SEA_LEVEL_PRESSURE`

**In plain words:** Sea-level pressure from station pressure. Returns Pa.

**Call:** `=PSYCHRO.SI_SEA_LEVEL_PRESSURE(station_pressure, altitude, t_dry_bulb)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| station_pressure | number | SI | Station pressure in Pa, above 0. | see meaning |
| altitude | number | SI | Altitude in m. | see meaning |
| t_dry_bulb | number | SI | Dry-bulb temperature in degC. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI_SEA_LEVEL_PRESSURE(station_pressure, altitude, t_dry_bulb)` with SI values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_sea_level_pressure_si` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI_SPECIFIC_HUM_FROM_HUM_RATIO`

**In plain words:** Specific humidity from humidity ratio. Returns kg/kg.

**Call:** `=PSYCHRO.SI_SPECIFIC_HUM_FROM_HUM_RATIO(hum_ratio)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| hum_ratio | number | SI | Humidity ratio in kg/kg, 0 or more. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI_SPECIFIC_HUM_FROM_HUM_RATIO(hum_ratio)` with SI values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_specific_hum_from_hum_ratio_si` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI_STANDARD_ATM_PRESSURE`

**In plain words:** Standard-atmosphere pressure. Returns Pa.

**Call:** `=PSYCHRO.SI_STANDARD_ATM_PRESSURE(altitude)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| altitude | number | SI | Altitude in m, below about 44307. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI_STANDARD_ATM_PRESSURE(altitude)` with SI values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_standard_atm_pressure_si` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI_STANDARD_ATM_TEMPERATURE`

**In plain words:** Standard-atmosphere temperature. Returns degC.

**Call:** `=PSYCHRO.SI_STANDARD_ATM_TEMPERATURE(altitude)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| altitude | number | SI | Altitude in m. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI_STANDARD_ATM_TEMPERATURE(altitude)` with SI values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_standard_atm_temperature_si` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI_STATION_PRESSURE`

**In plain words:** Station pressure from sea-level pressure. Returns Pa.

**Call:** `=PSYCHRO.SI_STATION_PRESSURE(sea_level_pressure, altitude, t_dry_bulb)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| sea_level_pressure | number | SI | Sea-level pressure in Pa, above 0. | see meaning |
| altitude | number | SI | Altitude in m. | see meaning |
| t_dry_bulb | number | SI | Dry-bulb temperature in degC. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI_STATION_PRESSURE(sea_level_pressure, altitude, t_dry_bulb)` with SI values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_station_pressure_si` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI_T_CELSIUS_FROM_T_KELVIN`

**In plain words:** Temperature in degrees Celsius from kelvin. Returns degC.

**Call:** `=PSYCHRO.SI_T_CELSIUS_FROM_T_KELVIN(t_kelvin)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_kelvin | number | SI | Temperature in K. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI_T_CELSIUS_FROM_T_KELVIN(t_kelvin)` with SI values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_t_celsius_from_t_kelvin_si` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI_T_DEW_POINT_FROM_HUM_RATIO`

**In plain words:** Dew-point temperature from humidity ratio. Returns degC.

**Call:** `=PSYCHRO.SI_T_DEW_POINT_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI | Dry-bulb temperature in degC, -100 to 200. | see meaning |
| hum_ratio | number | SI | Humidity ratio in kg/kg, 0 or more. | see meaning |
| pressure | number | SI | Total pressure in Pa, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI_T_DEW_POINT_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)` with SI values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_t_dew_point_from_hum_ratio_si` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI_T_DEW_POINT_FROM_REL_HUM`

**In plain words:** Dew-point temperature from relative humidity. Returns degC.

**Call:** `=PSYCHRO.SI_T_DEW_POINT_FROM_REL_HUM(t_dry_bulb, rel_hum)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI | Dry-bulb temperature in degC, -100 to 200. | see meaning |
| rel_hum | number | SI | Relative humidity fraction, 0 to 1. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI_T_DEW_POINT_FROM_REL_HUM(t_dry_bulb, rel_hum)` with SI values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_t_dew_point_from_rel_hum_si` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI_T_DEW_POINT_FROM_T_WET_BULB`

**In plain words:** Dew-point temperature from wet-bulb temperature. Returns degC.

**Call:** `=PSYCHRO.SI_T_DEW_POINT_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI | Dry-bulb temperature in degC, -100 to 200. | see meaning |
| t_wet_bulb | number | SI | Wet-bulb temperature in degC, at most the dry bulb. | see meaning |
| pressure | number | SI | Total pressure in Pa, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI_T_DEW_POINT_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)` with SI values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_t_dew_point_from_t_wet_bulb_si` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI_T_DEW_POINT_FROM_VAP_PRES`

**In plain words:** Dew-point temperature from vapour pressure. Returns degC.

**Call:** `=PSYCHRO.SI_T_DEW_POINT_FROM_VAP_PRES(t_dry_bulb, vap_pres)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI | Dry-bulb temperature in degC, -100 to 200. | see meaning |
| vap_pres | number | SI | Vapour pressure in Pa, inside the saturation range. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI_T_DEW_POINT_FROM_VAP_PRES(t_dry_bulb, vap_pres)` with SI values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_t_dew_point_from_vap_pres_si` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI_T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO`

**In plain words:** Dry-bulb temperature from enthalpy and humidity ratio. Returns degC.

**Call:** `=PSYCHRO.SI_T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO(enthalpy, hum_ratio)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| enthalpy | number | SI | Enthalpy in J/kg. | see meaning |
| hum_ratio | number | SI | Humidity ratio in kg/kg, 0 or more. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI_T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO(enthalpy, hum_ratio)` with SI values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI_T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO`

**In plain words:** Dry-bulb temperature from moist-air volume. Returns degC.

**Call:** `=PSYCHRO.SI_T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO(volume, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| volume | number | SI | Specific volume in m3/kg. | see meaning |
| hum_ratio | number | SI | Humidity ratio in kg/kg, 0 or more. | see meaning |
| pressure | number | SI | Total pressure in Pa, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI_T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO(volume, hum_ratio, pressure)` with SI values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_si` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI_T_KELVIN_FROM_T_CELSIUS`

**In plain words:** Temperature in kelvin from degrees Celsius. Returns K.

**Call:** `=PSYCHRO.SI_T_KELVIN_FROM_T_CELSIUS(t_celsius)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_celsius | number | SI | Temperature in degC. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI_T_KELVIN_FROM_T_CELSIUS(t_celsius)` with SI values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_t_kelvin_from_t_celsius_si` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI_T_WET_BULB_FROM_HUM_RATIO`

**In plain words:** Wet-bulb temperature from humidity ratio. Returns degC.

**Call:** `=PSYCHRO.SI_T_WET_BULB_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI | Dry-bulb temperature in degC, -100 to 200. | see meaning |
| hum_ratio | number | SI | Humidity ratio in kg/kg, 0 or more. | see meaning |
| pressure | number | SI | Total pressure in Pa, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI_T_WET_BULB_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)` with SI values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_t_wet_bulb_from_hum_ratio_si` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI_T_WET_BULB_FROM_REL_HUM`

**In plain words:** Wet-bulb temperature from relative humidity. Returns degC.

**Call:** `=PSYCHRO.SI_T_WET_BULB_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI | Dry-bulb temperature in degC, -100 to 200. | see meaning |
| rel_hum | number | SI | Relative humidity fraction, 0 to 1. | see meaning |
| pressure | number | SI | Total pressure in Pa, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI_T_WET_BULB_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)` with SI values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_t_wet_bulb_from_rel_hum_si` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI_T_WET_BULB_FROM_T_DEW_POINT`

**In plain words:** Wet-bulb temperature from dew-point temperature. Returns degC.

**Call:** `=PSYCHRO.SI_T_WET_BULB_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI | Dry-bulb temperature in degC, -100 to 200. | see meaning |
| t_dew_point | number | SI | Dew-point temperature in degC, at most the dry bulb. | see meaning |
| pressure | number | SI | Total pressure in Pa, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI_T_WET_BULB_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)` with SI values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_t_wet_bulb_from_t_dew_point_si` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI_VAP_PRES_FROM_HUM_RATIO`

**In plain words:** Vapour pressure from humidity ratio. Returns Pa.

**Call:** `=PSYCHRO.SI_VAP_PRES_FROM_HUM_RATIO(hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| hum_ratio | number | SI | Humidity ratio in kg/kg, 0 or more. | see meaning |
| pressure | number | SI | Total pressure in Pa, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI_VAP_PRES_FROM_HUM_RATIO(hum_ratio, pressure)` with SI values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_vap_pres_from_hum_ratio_si` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI_VAP_PRES_FROM_REL_HUM`

**In plain words:** Vapour pressure from relative humidity. Returns Pa.

**Call:** `=PSYCHRO.SI_VAP_PRES_FROM_REL_HUM(t_dry_bulb, rel_hum)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI | Dry-bulb temperature in degC, -100 to 200. | see meaning |
| rel_hum | number | SI | Relative humidity fraction, 0 to 1. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI_VAP_PRES_FROM_REL_HUM(t_dry_bulb, rel_hum)` with SI values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_vap_pres_from_rel_hum_si` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI_VAP_PRES_FROM_T_DEW_POINT`

**In plain words:** Vapour pressure from dew-point temperature. Returns Pa.

**Call:** `=PSYCHRO.SI_VAP_PRES_FROM_T_DEW_POINT(t_dew_point)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dew_point | number | SI | Dew-point temperature in degC, -100 to 200. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI_VAP_PRES_FROM_T_DEW_POINT(t_dew_point)` with SI values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_vap_pres_from_t_dew_point_si` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI_VAPOR_PRESSURE_DEFICIT`

**In plain words:** Saturation vapour pressure minus vapour pressure. Returns Pa.

**Call:** `=PSYCHRO.SI_VAPOR_PRESSURE_DEFICIT(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI | Dry-bulb temperature in degC, -100 to 200. | see meaning |
| hum_ratio | number | SI | Humidity ratio in kg/kg, 0 or more. | see meaning |
| pressure | number | SI | Total pressure in Pa, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI_VAPOR_PRESSURE_DEFICIT(t_dry_bulb, hum_ratio, pressure)` with SI values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_vapor_pressure_deficit_si` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.IP32_CALC_FROM_REL_HUM`

**In plain words:** All IP moist-air properties from relative humidity. Row: hum_ratio lb/lb, t_wet_bulb degF, t_dew_point degF, vap_pres psi, enthalpy Btu/lb, volume ft3/lb, degree_of_saturation.

**Call:** `=PSYCHRO.IP32_CALC_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP, 32-bit float | Dry-bulb temperature in degF, -148 to 392. | see meaning |
| rel_hum | number | IP, 32-bit float | Relative humidity fraction, 0 to 1. | see meaning |
| pressure | number | IP, 32-bit float | Total pressure in psi, above 0. | see meaning |

**Result:** a row of 7 numbers in the order of the help text. Use it as an array formula.

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.IP32_CALC_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)` with IP, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_calc_from_rel_hum_ip_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.IP32_CALC_FROM_T_DEW_POINT`

**In plain words:** All IP moist-air properties from dew-point temperature. Row: hum_ratio lb/lb, t_wet_bulb degF, rel_hum, vap_pres psi, enthalpy Btu/lb, volume ft3/lb, degree_of_saturation.

**Call:** `=PSYCHRO.IP32_CALC_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP, 32-bit float | Dry-bulb temperature in degF, -148 to 392. | see meaning |
| t_dew_point | number | IP, 32-bit float | Dew-point temperature in degF, -148 to 392, at most the dry bulb. | see meaning |
| pressure | number | IP, 32-bit float | Total pressure in psi, above 0. | see meaning |

**Result:** a row of 7 numbers in the order of the help text. Use it as an array formula.

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.IP32_CALC_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)` with IP, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_calc_from_t_dew_point_ip_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.IP32_CALC_FROM_T_WET_BULB`

**In plain words:** All IP moist-air properties from wet-bulb temperature. Row: hum_ratio lb/lb, t_dew_point degF, rel_hum, vap_pres psi, enthalpy Btu/lb, volume ft3/lb, degree_of_saturation.

**Call:** `=PSYCHRO.IP32_CALC_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP, 32-bit float | Dry-bulb temperature in degF, -148 to 392. | see meaning |
| t_wet_bulb | number | IP, 32-bit float | Wet-bulb temperature in degF, -148 to 392, at most the dry bulb. | see meaning |
| pressure | number | IP, 32-bit float | Total pressure in psi, above 0. | see meaning |

**Result:** a row of 7 numbers in the order of the help text. Use it as an array formula.

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.IP32_CALC_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)` with IP, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_calc_from_t_wet_bulb_ip_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.IP32_DEGREE_OF_SATURATION`

**In plain words:** IP humidity ratio divided by saturated humidity ratio. Returns degree of saturation, dimensionless (1).

**Call:** `=PSYCHRO.IP32_DEGREE_OF_SATURATION(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP, 32-bit float | Dry-bulb temperature in degF, -148 to 392. | see meaning |
| hum_ratio | number | IP, 32-bit float | Humidity ratio in lb/lb, 0 or more; floored at 1e-7. | see meaning |
| pressure | number | IP, 32-bit float | Total pressure in psi, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.IP32_DEGREE_OF_SATURATION(t_dry_bulb, hum_ratio, pressure)` with IP, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_degree_of_saturation_ip_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.IP32_DRY_AIR_DENSITY`

**In plain words:** Density of dry air. Returns lb/ft3.

**Call:** `=PSYCHRO.IP32_DRY_AIR_DENSITY(t_dry_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP, 32-bit float | Dry-bulb temperature in degF. | see meaning |
| pressure | number | IP, 32-bit float | Total pressure in psi, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.IP32_DRY_AIR_DENSITY(t_dry_bulb, pressure)` with IP, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_dry_air_density_ip_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.IP32_DRY_AIR_ENTHALPY`

**In plain words:** Enthalpy of dry air. Returns Btu/lb.

**Call:** `=PSYCHRO.IP32_DRY_AIR_ENTHALPY(t_dry_bulb)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP, 32-bit float | Dry-bulb temperature in degF. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.IP32_DRY_AIR_ENTHALPY(t_dry_bulb)` with IP, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_dry_air_enthalpy_ip_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.IP32_DRY_AIR_VOLUME`

**In plain words:** Specific volume of dry air. Returns ft3/lb.

**Call:** `=PSYCHRO.IP32_DRY_AIR_VOLUME(t_dry_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP, 32-bit float | Dry-bulb temperature in degF. | see meaning |
| pressure | number | IP, 32-bit float | Total pressure in psi, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.IP32_DRY_AIR_VOLUME(t_dry_bulb, pressure)` with IP, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_dry_air_volume_ip_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.IP32_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB`

**In plain words:** Humidity ratio from enthalpy and dry-bulb temperature. Returns lb/lb.

**Call:** `=PSYCHRO.IP32_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB(enthalpy, t_dry_bulb)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| enthalpy | number | IP, 32-bit float | Enthalpy in Btu/lb. | see meaning |
| t_dry_bulb | number | IP, 32-bit float | Dry-bulb temperature in degF. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.IP32_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB(enthalpy, t_dry_bulb)` with IP, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_ip_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.IP32_HUM_RATIO_FROM_REL_HUM`

**In plain words:** Humidity ratio from relative humidity. Returns lb/lb.

**Call:** `=PSYCHRO.IP32_HUM_RATIO_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP, 32-bit float | Dry-bulb temperature in degF, -148 to 392. | see meaning |
| rel_hum | number | IP, 32-bit float | Relative humidity fraction, 0 to 1. | see meaning |
| pressure | number | IP, 32-bit float | Total pressure in psi, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.IP32_HUM_RATIO_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)` with IP, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_hum_ratio_from_rel_hum_ip_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.IP32_HUM_RATIO_FROM_SPECIFIC_HUM`

**In plain words:** Humidity ratio from specific humidity. Returns lb/lb.

**Call:** `=PSYCHRO.IP32_HUM_RATIO_FROM_SPECIFIC_HUM(specific_hum)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| specific_hum | number | IP, 32-bit float | Specific humidity in lb/lb, 0 to below 1. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.IP32_HUM_RATIO_FROM_SPECIFIC_HUM(specific_hum)` with IP, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_hum_ratio_from_specific_hum_ip_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.IP32_HUM_RATIO_FROM_T_DEW_POINT`

**In plain words:** Humidity ratio from dew-point temperature. Returns lb/lb.

**Call:** `=PSYCHRO.IP32_HUM_RATIO_FROM_T_DEW_POINT(t_dew_point, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dew_point | number | IP, 32-bit float | Dew-point temperature in degF, -148 to 392. | see meaning |
| pressure | number | IP, 32-bit float | Total pressure in psi, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.IP32_HUM_RATIO_FROM_T_DEW_POINT(t_dew_point, pressure)` with IP, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_hum_ratio_from_t_dew_point_ip_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.IP32_HUM_RATIO_FROM_T_WET_BULB`

**In plain words:** Humidity ratio from wet-bulb temperature. Returns lb/lb.

**Call:** `=PSYCHRO.IP32_HUM_RATIO_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP, 32-bit float | Dry-bulb temperature in degF, -148 to 392. | see meaning |
| t_wet_bulb | number | IP, 32-bit float | Wet-bulb temperature in degF, at most the dry bulb. | see meaning |
| pressure | number | IP, 32-bit float | Total pressure in psi, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.IP32_HUM_RATIO_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)` with IP, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_hum_ratio_from_t_wet_bulb_ip_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.IP32_HUM_RATIO_FROM_VAP_PRES`

**In plain words:** Humidity ratio from vapour pressure. Returns lb/lb.

**Call:** `=PSYCHRO.IP32_HUM_RATIO_FROM_VAP_PRES(vap_pres, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| vap_pres | number | IP, 32-bit float | Vapour pressure in psi, 0 or more. | see meaning |
| pressure | number | IP, 32-bit float | Total pressure in psi, above the vapour pressure. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.IP32_HUM_RATIO_FROM_VAP_PRES(vap_pres, pressure)` with IP, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_hum_ratio_from_vap_pres_ip_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.IP32_MOIST_AIR_DENSITY`

**In plain words:** Density of moist air. Returns lb/ft3.

**Call:** `=PSYCHRO.IP32_MOIST_AIR_DENSITY(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP, 32-bit float | Dry-bulb temperature in degF. | see meaning |
| hum_ratio | number | IP, 32-bit float | Humidity ratio in lb/lb, 0 or more. | see meaning |
| pressure | number | IP, 32-bit float | Total pressure in psi, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.IP32_MOIST_AIR_DENSITY(t_dry_bulb, hum_ratio, pressure)` with IP, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_moist_air_density_ip_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.IP32_MOIST_AIR_ENTHALPY`

**In plain words:** Enthalpy of moist air. Returns Btu/lb.

**Call:** `=PSYCHRO.IP32_MOIST_AIR_ENTHALPY(t_dry_bulb, hum_ratio)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP, 32-bit float | Dry-bulb temperature in degF. | see meaning |
| hum_ratio | number | IP, 32-bit float | Humidity ratio in lb/lb, 0 or more. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.IP32_MOIST_AIR_ENTHALPY(t_dry_bulb, hum_ratio)` with IP, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_moist_air_enthalpy_ip_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.IP32_MOIST_AIR_VOLUME`

**In plain words:** Specific volume of moist air. Returns ft3/lb.

**Call:** `=PSYCHRO.IP32_MOIST_AIR_VOLUME(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP, 32-bit float | Dry-bulb temperature in degF. | see meaning |
| hum_ratio | number | IP, 32-bit float | Humidity ratio in lb/lb, 0 or more. | see meaning |
| pressure | number | IP, 32-bit float | Total pressure in psi, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.IP32_MOIST_AIR_VOLUME(t_dry_bulb, hum_ratio, pressure)` with IP, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_moist_air_volume_ip_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.IP32_REL_HUM_FROM_HUM_RATIO`

**In plain words:** Relative humidity from humidity ratio. Returns a fraction (1).

**Call:** `=PSYCHRO.IP32_REL_HUM_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP, 32-bit float | Dry-bulb temperature in degF, -148 to 392. | see meaning |
| hum_ratio | number | IP, 32-bit float | Humidity ratio in lb/lb, 0 or more. | see meaning |
| pressure | number | IP, 32-bit float | Total pressure in psi, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.IP32_REL_HUM_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)` with IP, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_rel_hum_from_hum_ratio_ip_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.IP32_REL_HUM_FROM_T_DEW_POINT`

**In plain words:** Relative humidity from dew-point temperature. Returns a fraction (1).

**Call:** `=PSYCHRO.IP32_REL_HUM_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP, 32-bit float | Dry-bulb temperature in degF, -148 to 392. | see meaning |
| t_dew_point | number | IP, 32-bit float | Dew-point temperature in degF, at most the dry bulb. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.IP32_REL_HUM_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point)` with IP, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_rel_hum_from_t_dew_point_ip_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.IP32_REL_HUM_FROM_T_WET_BULB`

**In plain words:** Relative humidity from wet-bulb temperature. Returns a fraction (1).

**Call:** `=PSYCHRO.IP32_REL_HUM_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP, 32-bit float | Dry-bulb temperature in degF, -148 to 392. | see meaning |
| t_wet_bulb | number | IP, 32-bit float | Wet-bulb temperature in degF, at most the dry bulb. | see meaning |
| pressure | number | IP, 32-bit float | Total pressure in psi, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.IP32_REL_HUM_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)` with IP, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_rel_hum_from_t_wet_bulb_ip_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.IP32_REL_HUM_FROM_VAP_PRES`

**In plain words:** Relative humidity from vapour pressure. Returns a fraction (1).

**Call:** `=PSYCHRO.IP32_REL_HUM_FROM_VAP_PRES(t_dry_bulb, vap_pres)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP, 32-bit float | Dry-bulb temperature in degF, -148 to 392. | see meaning |
| vap_pres | number | IP, 32-bit float | Vapour pressure in psi, 0 or more. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.IP32_REL_HUM_FROM_VAP_PRES(t_dry_bulb, vap_pres)` with IP, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_rel_hum_from_vap_pres_ip_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.IP32_SAT_AIR_ENTHALPY`

**In plain words:** Enthalpy of saturated air. Returns Btu/lb.

**Call:** `=PSYCHRO.IP32_SAT_AIR_ENTHALPY(t_dry_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP, 32-bit float | Dry-bulb temperature in degF, -148 to 392. | see meaning |
| pressure | number | IP, 32-bit float | Total pressure in psi, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.IP32_SAT_AIR_ENTHALPY(t_dry_bulb, pressure)` with IP, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_sat_air_enthalpy_ip_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.IP32_SAT_HUM_RATIO`

**In plain words:** Humidity ratio of saturated air. Returns lb/lb.

**Call:** `=PSYCHRO.IP32_SAT_HUM_RATIO(t_dry_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP, 32-bit float | Dry-bulb temperature in degF, -148 to 392. | see meaning |
| pressure | number | IP, 32-bit float | Total pressure in psi, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.IP32_SAT_HUM_RATIO(t_dry_bulb, pressure)` with IP, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_sat_hum_ratio_ip_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.IP32_SAT_VAP_PRES`

**In plain words:** Saturation vapour pressure. Returns psi.

**Call:** `=PSYCHRO.IP32_SAT_VAP_PRES(t_dry_bulb)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP, 32-bit float | Dry-bulb temperature in degF, -148 to 392. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.IP32_SAT_VAP_PRES(t_dry_bulb)` with IP, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_sat_vap_pres_ip_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.IP32_SEA_LEVEL_PRESSURE`

**In plain words:** Sea-level pressure from station pressure. Returns psi.

**Call:** `=PSYCHRO.IP32_SEA_LEVEL_PRESSURE(station_pressure, altitude, t_dry_bulb)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| station_pressure | number | IP, 32-bit float | Station pressure in psi, above 0. | see meaning |
| altitude | number | IP, 32-bit float | Altitude in ft. | see meaning |
| t_dry_bulb | number | IP, 32-bit float | Dry-bulb temperature in degF. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.IP32_SEA_LEVEL_PRESSURE(station_pressure, altitude, t_dry_bulb)` with IP, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_sea_level_pressure_ip_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.IP32_SPECIFIC_HUM_FROM_HUM_RATIO`

**In plain words:** Specific humidity from humidity ratio. Returns lb/lb.

**Call:** `=PSYCHRO.IP32_SPECIFIC_HUM_FROM_HUM_RATIO(hum_ratio)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| hum_ratio | number | IP, 32-bit float | Humidity ratio in lb/lb, 0 or more. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.IP32_SPECIFIC_HUM_FROM_HUM_RATIO(hum_ratio)` with IP, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_specific_hum_from_hum_ratio_ip_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.IP32_STANDARD_ATM_PRESSURE`

**In plain words:** Standard-atmosphere pressure. Returns psi.

**Call:** `=PSYCHRO.IP32_STANDARD_ATM_PRESSURE(altitude)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| altitude | number | IP, 32-bit float | Altitude in ft, below about 145446. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.IP32_STANDARD_ATM_PRESSURE(altitude)` with IP, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_standard_atm_pressure_ip_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.IP32_STANDARD_ATM_TEMPERATURE`

**In plain words:** Standard-atmosphere temperature. Returns degF.

**Call:** `=PSYCHRO.IP32_STANDARD_ATM_TEMPERATURE(altitude)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| altitude | number | IP, 32-bit float | Altitude in ft. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.IP32_STANDARD_ATM_TEMPERATURE(altitude)` with IP, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_standard_atm_temperature_ip_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.IP32_STATION_PRESSURE`

**In plain words:** Station pressure from sea-level pressure. Returns psi.

**Call:** `=PSYCHRO.IP32_STATION_PRESSURE(sea_level_pressure, altitude, t_dry_bulb)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| sea_level_pressure | number | IP, 32-bit float | Sea-level pressure in psi, above 0. | see meaning |
| altitude | number | IP, 32-bit float | Altitude in ft. | see meaning |
| t_dry_bulb | number | IP, 32-bit float | Dry-bulb temperature in degF. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.IP32_STATION_PRESSURE(sea_level_pressure, altitude, t_dry_bulb)` with IP, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_station_pressure_ip_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.IP32_T_DEW_POINT_FROM_HUM_RATIO`

**In plain words:** Dew-point temperature from humidity ratio. Returns degF.

**Call:** `=PSYCHRO.IP32_T_DEW_POINT_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP, 32-bit float | Dry-bulb temperature in degF, -148 to 392. | see meaning |
| hum_ratio | number | IP, 32-bit float | Humidity ratio in lb/lb, 0 or more. | see meaning |
| pressure | number | IP, 32-bit float | Total pressure in psi, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.IP32_T_DEW_POINT_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)` with IP, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_t_dew_point_from_hum_ratio_ip_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.IP32_T_DEW_POINT_FROM_REL_HUM`

**In plain words:** Dew-point temperature from relative humidity. Returns degF.

**Call:** `=PSYCHRO.IP32_T_DEW_POINT_FROM_REL_HUM(t_dry_bulb, rel_hum)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP, 32-bit float | Dry-bulb temperature in degF, -148 to 392. | see meaning |
| rel_hum | number | IP, 32-bit float | Relative humidity fraction, 0 to 1. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.IP32_T_DEW_POINT_FROM_REL_HUM(t_dry_bulb, rel_hum)` with IP, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_t_dew_point_from_rel_hum_ip_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.IP32_T_DEW_POINT_FROM_T_WET_BULB`

**In plain words:** Dew-point temperature from wet-bulb temperature. Returns degF.

**Call:** `=PSYCHRO.IP32_T_DEW_POINT_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP, 32-bit float | Dry-bulb temperature in degF, -148 to 392. | see meaning |
| t_wet_bulb | number | IP, 32-bit float | Wet-bulb temperature in degF, at most the dry bulb. | see meaning |
| pressure | number | IP, 32-bit float | Total pressure in psi, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.IP32_T_DEW_POINT_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)` with IP, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_t_dew_point_from_t_wet_bulb_ip_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.IP32_T_DEW_POINT_FROM_VAP_PRES`

**In plain words:** Dew-point temperature from vapour pressure. Returns degF.

**Call:** `=PSYCHRO.IP32_T_DEW_POINT_FROM_VAP_PRES(t_dry_bulb, vap_pres)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP, 32-bit float | Dry-bulb temperature in degF, -148 to 392. | see meaning |
| vap_pres | number | IP, 32-bit float | Vapour pressure in psi, inside the saturation range. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.IP32_T_DEW_POINT_FROM_VAP_PRES(t_dry_bulb, vap_pres)` with IP, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_t_dew_point_from_vap_pres_ip_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.IP32_T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO`

**In plain words:** Dry-bulb temperature from enthalpy and humidity ratio. Returns degF.

**Call:** `=PSYCHRO.IP32_T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO(enthalpy, hum_ratio)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| enthalpy | number | IP, 32-bit float | Enthalpy in Btu/lb. | see meaning |
| hum_ratio | number | IP, 32-bit float | Humidity ratio in lb/lb, 0 or more. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.IP32_T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO(enthalpy, hum_ratio)` with IP, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.IP32_T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO`

**In plain words:** Dry-bulb temperature from moist-air volume. Returns degF.

**Call:** `=PSYCHRO.IP32_T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO(volume, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| volume | number | IP, 32-bit float | Specific volume in ft3/lb. | see meaning |
| hum_ratio | number | IP, 32-bit float | Humidity ratio in lb/lb, 0 or more. | see meaning |
| pressure | number | IP, 32-bit float | Total pressure in psi, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.IP32_T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO(volume, hum_ratio, pressure)` with IP, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.IP32_T_FAHRENHEIT_FROM_T_RANKINE`

**In plain words:** Temperature in degrees Fahrenheit from degrees Rankine. Returns degF.

**Call:** `=PSYCHRO.IP32_T_FAHRENHEIT_FROM_T_RANKINE(t_rankine)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_rankine | number | IP, 32-bit float | Temperature in degR. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.IP32_T_FAHRENHEIT_FROM_T_RANKINE(t_rankine)` with IP, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_t_fahrenheit_from_t_rankine_ip_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.IP32_T_RANKINE_FROM_T_FAHRENHEIT`

**In plain words:** Temperature in degrees Rankine from degrees Fahrenheit. Returns degR.

**Call:** `=PSYCHRO.IP32_T_RANKINE_FROM_T_FAHRENHEIT(t_fahrenheit)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_fahrenheit | number | IP, 32-bit float | Temperature in degF. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.IP32_T_RANKINE_FROM_T_FAHRENHEIT(t_fahrenheit)` with IP, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_t_rankine_from_t_fahrenheit_ip_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.IP32_T_WET_BULB_FROM_HUM_RATIO`

**In plain words:** Wet-bulb temperature from humidity ratio. Returns degF.

**Call:** `=PSYCHRO.IP32_T_WET_BULB_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP, 32-bit float | Dry-bulb temperature in degF, -148 to 392. | see meaning |
| hum_ratio | number | IP, 32-bit float | Humidity ratio in lb/lb, 0 or more. | see meaning |
| pressure | number | IP, 32-bit float | Total pressure in psi, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.IP32_T_WET_BULB_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)` with IP, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_t_wet_bulb_from_hum_ratio_ip_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.IP32_T_WET_BULB_FROM_REL_HUM`

**In plain words:** Wet-bulb temperature from relative humidity. Returns degF.

**Call:** `=PSYCHRO.IP32_T_WET_BULB_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP, 32-bit float | Dry-bulb temperature in degF, -148 to 392. | see meaning |
| rel_hum | number | IP, 32-bit float | Relative humidity fraction, 0 to 1. | see meaning |
| pressure | number | IP, 32-bit float | Total pressure in psi, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.IP32_T_WET_BULB_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)` with IP, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_t_wet_bulb_from_rel_hum_ip_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.IP32_T_WET_BULB_FROM_T_DEW_POINT`

**In plain words:** Wet-bulb temperature from dew-point temperature. Returns degF.

**Call:** `=PSYCHRO.IP32_T_WET_BULB_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP, 32-bit float | Dry-bulb temperature in degF, -148 to 392. | see meaning |
| t_dew_point | number | IP, 32-bit float | Dew-point temperature in degF, at most the dry bulb. | see meaning |
| pressure | number | IP, 32-bit float | Total pressure in psi, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.IP32_T_WET_BULB_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)` with IP, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_t_wet_bulb_from_t_dew_point_ip_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.IP32_VAP_PRES_FROM_HUM_RATIO`

**In plain words:** Vapour pressure from humidity ratio. Returns psi.

**Call:** `=PSYCHRO.IP32_VAP_PRES_FROM_HUM_RATIO(hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| hum_ratio | number | IP, 32-bit float | Humidity ratio in lb/lb, 0 or more. | see meaning |
| pressure | number | IP, 32-bit float | Total pressure in psi, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.IP32_VAP_PRES_FROM_HUM_RATIO(hum_ratio, pressure)` with IP, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_vap_pres_from_hum_ratio_ip_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.IP32_VAP_PRES_FROM_REL_HUM`

**In plain words:** Vapour pressure from relative humidity. Returns psi.

**Call:** `=PSYCHRO.IP32_VAP_PRES_FROM_REL_HUM(t_dry_bulb, rel_hum)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP, 32-bit float | Dry-bulb temperature in degF, -148 to 392. | see meaning |
| rel_hum | number | IP, 32-bit float | Relative humidity fraction, 0 to 1. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.IP32_VAP_PRES_FROM_REL_HUM(t_dry_bulb, rel_hum)` with IP, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_vap_pres_from_rel_hum_ip_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.IP32_VAP_PRES_FROM_T_DEW_POINT`

**In plain words:** Vapour pressure from dew-point temperature. Returns psi.

**Call:** `=PSYCHRO.IP32_VAP_PRES_FROM_T_DEW_POINT(t_dew_point)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dew_point | number | IP, 32-bit float | Dew-point temperature in degF, -148 to 392. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.IP32_VAP_PRES_FROM_T_DEW_POINT(t_dew_point)` with IP, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_vap_pres_from_t_dew_point_ip_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.IP32_VAPOR_PRESSURE_DEFICIT`

**In plain words:** Saturation vapour pressure minus vapour pressure. Returns psi.

**Call:** `=PSYCHRO.IP32_VAPOR_PRESSURE_DEFICIT(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP, 32-bit float | Dry-bulb temperature in degF, -148 to 392. | see meaning |
| hum_ratio | number | IP, 32-bit float | Humidity ratio in lb/lb, 0 or more. | see meaning |
| pressure | number | IP, 32-bit float | Total pressure in psi, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.IP32_VAPOR_PRESSURE_DEFICIT(t_dry_bulb, hum_ratio, pressure)` with IP, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_vapor_pressure_deficit_ip_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI32_CALC_FROM_REL_HUM`

**In plain words:** All SI moist-air properties from relative humidity. Row: hum_ratio kg/kg, t_wet_bulb degC, t_dew_point degC, vap_pres Pa, enthalpy J/kg, volume m3/kg, degree_of_saturation.

**Call:** `=PSYCHRO.SI32_CALC_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI, 32-bit float | Dry-bulb temperature in degC, -100 to 200. | see meaning |
| rel_hum | number | SI, 32-bit float | Relative humidity fraction, 0 to 1. | see meaning |
| pressure | number | SI, 32-bit float | Total pressure in Pa, above 0. | see meaning |

**Result:** a row of 7 numbers in the order of the help text. Use it as an array formula.

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI32_CALC_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)` with SI, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_calc_from_rel_hum_si_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI32_CALC_FROM_T_DEW_POINT`

**In plain words:** All SI moist-air properties from dew-point temperature. Row: hum_ratio kg/kg, t_wet_bulb degC, rel_hum, vap_pres Pa, enthalpy J/kg, volume m3/kg, degree_of_saturation.

**Call:** `=PSYCHRO.SI32_CALC_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI, 32-bit float | Dry-bulb temperature in degC, -100 to 200. | see meaning |
| t_dew_point | number | SI, 32-bit float | Dew-point temperature in degC, at most the dry bulb. | see meaning |
| pressure | number | SI, 32-bit float | Total pressure in Pa, above 0. | see meaning |

**Result:** a row of 7 numbers in the order of the help text. Use it as an array formula.

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI32_CALC_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)` with SI, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_calc_from_t_dew_point_si_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI32_CALC_FROM_T_WET_BULB`

**In plain words:** All SI moist-air properties from wet-bulb temperature. Row: hum_ratio kg/kg, t_dew_point degC, rel_hum, vap_pres Pa, enthalpy J/kg, volume m3/kg, degree_of_saturation.

**Call:** `=PSYCHRO.SI32_CALC_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI, 32-bit float | Dry-bulb temperature in degC, -100 to 200. | see meaning |
| t_wet_bulb | number | SI, 32-bit float | Wet-bulb temperature in degC, at most the dry bulb. | see meaning |
| pressure | number | SI, 32-bit float | Total pressure in Pa, above 0. | see meaning |

**Result:** a row of 7 numbers in the order of the help text. Use it as an array formula.

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI32_CALC_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)` with SI, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_calc_from_t_wet_bulb_si_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI32_DEGREE_OF_SATURATION`

**In plain words:** SI humidity ratio divided by saturated humidity ratio. Returns a fraction (1).

**Call:** `=PSYCHRO.SI32_DEGREE_OF_SATURATION(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI, 32-bit float | Dry-bulb temperature in degC, -100 to 200. | see meaning |
| hum_ratio | number | SI, 32-bit float | Humidity ratio in kg/kg, 0 or more. | see meaning |
| pressure | number | SI, 32-bit float | Total pressure in Pa, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI32_DEGREE_OF_SATURATION(t_dry_bulb, hum_ratio, pressure)` with SI, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_degree_of_saturation_si_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI32_DRY_AIR_DENSITY`

**In plain words:** Density of dry air. Returns kg/m3.

**Call:** `=PSYCHRO.SI32_DRY_AIR_DENSITY(t_dry_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI, 32-bit float | Dry-bulb temperature in degC. | see meaning |
| pressure | number | SI, 32-bit float | Total pressure in Pa, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI32_DRY_AIR_DENSITY(t_dry_bulb, pressure)` with SI, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_dry_air_density_si_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI32_DRY_AIR_ENTHALPY`

**In plain words:** Enthalpy of dry air. Returns J/kg.

**Call:** `=PSYCHRO.SI32_DRY_AIR_ENTHALPY(t_dry_bulb)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI, 32-bit float | Dry-bulb temperature in degC. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI32_DRY_AIR_ENTHALPY(t_dry_bulb)` with SI, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_dry_air_enthalpy_si_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI32_DRY_AIR_VOLUME`

**In plain words:** Specific volume of dry air. Returns m3/kg.

**Call:** `=PSYCHRO.SI32_DRY_AIR_VOLUME(t_dry_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI, 32-bit float | Dry-bulb temperature in degC. | see meaning |
| pressure | number | SI, 32-bit float | Total pressure in Pa, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI32_DRY_AIR_VOLUME(t_dry_bulb, pressure)` with SI, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_dry_air_volume_si_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI32_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB`

**In plain words:** Humidity ratio from enthalpy and dry-bulb temperature. Returns kg/kg.

**Call:** `=PSYCHRO.SI32_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB(enthalpy, t_dry_bulb)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| enthalpy | number | SI, 32-bit float | Enthalpy in J/kg. | see meaning |
| t_dry_bulb | number | SI, 32-bit float | Dry-bulb temperature in degC. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI32_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB(enthalpy, t_dry_bulb)` with SI, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_si_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI32_HUM_RATIO_FROM_REL_HUM`

**In plain words:** Humidity ratio from relative humidity. Returns kg/kg.

**Call:** `=PSYCHRO.SI32_HUM_RATIO_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI, 32-bit float | Dry-bulb temperature in degC, -100 to 200. | see meaning |
| rel_hum | number | SI, 32-bit float | Relative humidity fraction, 0 to 1. | see meaning |
| pressure | number | SI, 32-bit float | Total pressure in Pa, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI32_HUM_RATIO_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)` with SI, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_hum_ratio_from_rel_hum_si_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI32_HUM_RATIO_FROM_SPECIFIC_HUM`

**In plain words:** Humidity ratio from specific humidity. Returns kg/kg.

**Call:** `=PSYCHRO.SI32_HUM_RATIO_FROM_SPECIFIC_HUM(specific_hum)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| specific_hum | number | SI, 32-bit float | Specific humidity in kg/kg, 0 to below 1. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI32_HUM_RATIO_FROM_SPECIFIC_HUM(specific_hum)` with SI, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_hum_ratio_from_specific_hum_si_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI32_HUM_RATIO_FROM_T_DEW_POINT`

**In plain words:** Humidity ratio from dew-point temperature. Returns kg/kg.

**Call:** `=PSYCHRO.SI32_HUM_RATIO_FROM_T_DEW_POINT(t_dew_point, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dew_point | number | SI, 32-bit float | Dew-point temperature in degC, -100 to 200. | see meaning |
| pressure | number | SI, 32-bit float | Total pressure in Pa, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI32_HUM_RATIO_FROM_T_DEW_POINT(t_dew_point, pressure)` with SI, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_hum_ratio_from_t_dew_point_si_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI32_HUM_RATIO_FROM_T_WET_BULB`

**In plain words:** Humidity ratio from wet-bulb temperature. Returns kg/kg.

**Call:** `=PSYCHRO.SI32_HUM_RATIO_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI, 32-bit float | Dry-bulb temperature in degC. | see meaning |
| t_wet_bulb | number | SI, 32-bit float | Wet-bulb temperature in degC, at most the dry bulb. | see meaning |
| pressure | number | SI, 32-bit float | Total pressure in Pa, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI32_HUM_RATIO_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)` with SI, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_hum_ratio_from_t_wet_bulb_si_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI32_HUM_RATIO_FROM_VAP_PRES`

**In plain words:** Humidity ratio from vapour pressure. Returns kg/kg.

**Call:** `=PSYCHRO.SI32_HUM_RATIO_FROM_VAP_PRES(vap_pres, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| vap_pres | number | SI, 32-bit float | Vapour pressure in Pa, 0 or more. | see meaning |
| pressure | number | SI, 32-bit float | Total pressure in Pa, above the vapour pressure. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI32_HUM_RATIO_FROM_VAP_PRES(vap_pres, pressure)` with SI, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_hum_ratio_from_vap_pres_si_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI32_MOIST_AIR_DENSITY`

**In plain words:** Density of moist air. Returns kg/m3.

**Call:** `=PSYCHRO.SI32_MOIST_AIR_DENSITY(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI, 32-bit float | Dry-bulb temperature in degC. | see meaning |
| hum_ratio | number | SI, 32-bit float | Humidity ratio in kg/kg, 0 or more. | see meaning |
| pressure | number | SI, 32-bit float | Total pressure in Pa, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI32_MOIST_AIR_DENSITY(t_dry_bulb, hum_ratio, pressure)` with SI, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_moist_air_density_si_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI32_MOIST_AIR_ENTHALPY`

**In plain words:** Enthalpy of moist air. Returns J/kg.

**Call:** `=PSYCHRO.SI32_MOIST_AIR_ENTHALPY(t_dry_bulb, hum_ratio)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI, 32-bit float | Dry-bulb temperature in degC. | see meaning |
| hum_ratio | number | SI, 32-bit float | Humidity ratio in kg/kg, 0 or more. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI32_MOIST_AIR_ENTHALPY(t_dry_bulb, hum_ratio)` with SI, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_moist_air_enthalpy_si_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI32_MOIST_AIR_VOLUME`

**In plain words:** Specific volume of moist air. Returns m3/kg.

**Call:** `=PSYCHRO.SI32_MOIST_AIR_VOLUME(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI, 32-bit float | Dry-bulb temperature in degC. | see meaning |
| hum_ratio | number | SI, 32-bit float | Humidity ratio in kg/kg, 0 or more. | see meaning |
| pressure | number | SI, 32-bit float | Total pressure in Pa, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI32_MOIST_AIR_VOLUME(t_dry_bulb, hum_ratio, pressure)` with SI, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_moist_air_volume_si_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI32_REL_HUM_FROM_HUM_RATIO`

**In plain words:** Relative humidity from humidity ratio. Returns a fraction (1).

**Call:** `=PSYCHRO.SI32_REL_HUM_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI, 32-bit float | Dry-bulb temperature in degC, -100 to 200. | see meaning |
| hum_ratio | number | SI, 32-bit float | Humidity ratio in kg/kg, 0 or more. | see meaning |
| pressure | number | SI, 32-bit float | Total pressure in Pa, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI32_REL_HUM_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)` with SI, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_rel_hum_from_hum_ratio_si_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI32_REL_HUM_FROM_T_DEW_POINT`

**In plain words:** Relative humidity from dew-point temperature. Returns a fraction (1).

**Call:** `=PSYCHRO.SI32_REL_HUM_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI, 32-bit float | Dry-bulb temperature in degC, -100 to 200. | see meaning |
| t_dew_point | number | SI, 32-bit float | Dew-point temperature in degC, at most the dry bulb. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI32_REL_HUM_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point)` with SI, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_rel_hum_from_t_dew_point_si_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI32_REL_HUM_FROM_T_WET_BULB`

**In plain words:** Relative humidity from wet-bulb temperature. Returns a fraction (1).

**Call:** `=PSYCHRO.SI32_REL_HUM_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI, 32-bit float | Dry-bulb temperature in degC, -100 to 200. | see meaning |
| t_wet_bulb | number | SI, 32-bit float | Wet-bulb temperature in degC, at most the dry bulb. | see meaning |
| pressure | number | SI, 32-bit float | Total pressure in Pa, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI32_REL_HUM_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)` with SI, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_rel_hum_from_t_wet_bulb_si_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI32_REL_HUM_FROM_VAP_PRES`

**In plain words:** Relative humidity from vapour pressure. Returns a fraction (1).

**Call:** `=PSYCHRO.SI32_REL_HUM_FROM_VAP_PRES(t_dry_bulb, vap_pres)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI, 32-bit float | Dry-bulb temperature in degC, -100 to 200. | see meaning |
| vap_pres | number | SI, 32-bit float | Vapour pressure in Pa, 0 or more. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI32_REL_HUM_FROM_VAP_PRES(t_dry_bulb, vap_pres)` with SI, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_rel_hum_from_vap_pres_si_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI32_SAT_AIR_ENTHALPY`

**In plain words:** Enthalpy of saturated air. Returns J/kg.

**Call:** `=PSYCHRO.SI32_SAT_AIR_ENTHALPY(t_dry_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI, 32-bit float | Dry-bulb temperature in degC, -100 to 200. | see meaning |
| pressure | number | SI, 32-bit float | Total pressure in Pa, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI32_SAT_AIR_ENTHALPY(t_dry_bulb, pressure)` with SI, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_sat_air_enthalpy_si_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI32_SAT_HUM_RATIO`

**In plain words:** Humidity ratio of saturated air. Returns kg/kg.

**Call:** `=PSYCHRO.SI32_SAT_HUM_RATIO(t_dry_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI, 32-bit float | Dry-bulb temperature in degC, -100 to 200. | see meaning |
| pressure | number | SI, 32-bit float | Total pressure in Pa, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI32_SAT_HUM_RATIO(t_dry_bulb, pressure)` with SI, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_sat_hum_ratio_si_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI32_SAT_VAP_PRES`

**In plain words:** Saturation vapour pressure. Returns Pa.

**Call:** `=PSYCHRO.SI32_SAT_VAP_PRES(t_dry_bulb)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI, 32-bit float | Dry-bulb temperature in degC, -100 to 200. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI32_SAT_VAP_PRES(t_dry_bulb)` with SI, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_sat_vap_pres_si_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI32_SEA_LEVEL_PRESSURE`

**In plain words:** Sea-level pressure from station pressure. Returns Pa.

**Call:** `=PSYCHRO.SI32_SEA_LEVEL_PRESSURE(station_pressure, altitude, t_dry_bulb)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| station_pressure | number | SI, 32-bit float | Station pressure in Pa, above 0. | see meaning |
| altitude | number | SI, 32-bit float | Altitude in m. | see meaning |
| t_dry_bulb | number | SI, 32-bit float | Dry-bulb temperature in degC. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI32_SEA_LEVEL_PRESSURE(station_pressure, altitude, t_dry_bulb)` with SI, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_sea_level_pressure_si_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI32_SPECIFIC_HUM_FROM_HUM_RATIO`

**In plain words:** Specific humidity from humidity ratio. Returns kg/kg.

**Call:** `=PSYCHRO.SI32_SPECIFIC_HUM_FROM_HUM_RATIO(hum_ratio)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| hum_ratio | number | SI, 32-bit float | Humidity ratio in kg/kg, 0 or more. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI32_SPECIFIC_HUM_FROM_HUM_RATIO(hum_ratio)` with SI, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_specific_hum_from_hum_ratio_si_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI32_STANDARD_ATM_PRESSURE`

**In plain words:** Standard-atmosphere pressure. Returns Pa.

**Call:** `=PSYCHRO.SI32_STANDARD_ATM_PRESSURE(altitude)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| altitude | number | SI, 32-bit float | Altitude in m, below about 44307. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI32_STANDARD_ATM_PRESSURE(altitude)` with SI, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_standard_atm_pressure_si_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI32_STANDARD_ATM_TEMPERATURE`

**In plain words:** Standard-atmosphere temperature. Returns degC.

**Call:** `=PSYCHRO.SI32_STANDARD_ATM_TEMPERATURE(altitude)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| altitude | number | SI, 32-bit float | Altitude in m. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI32_STANDARD_ATM_TEMPERATURE(altitude)` with SI, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_standard_atm_temperature_si_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI32_STATION_PRESSURE`

**In plain words:** Station pressure from sea-level pressure. Returns Pa.

**Call:** `=PSYCHRO.SI32_STATION_PRESSURE(sea_level_pressure, altitude, t_dry_bulb)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| sea_level_pressure | number | SI, 32-bit float | Sea-level pressure in Pa, above 0. | see meaning |
| altitude | number | SI, 32-bit float | Altitude in m. | see meaning |
| t_dry_bulb | number | SI, 32-bit float | Dry-bulb temperature in degC. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI32_STATION_PRESSURE(sea_level_pressure, altitude, t_dry_bulb)` with SI, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_station_pressure_si_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI32_T_CELSIUS_FROM_T_KELVIN`

**In plain words:** Temperature in degrees Celsius from kelvin. Returns degC.

**Call:** `=PSYCHRO.SI32_T_CELSIUS_FROM_T_KELVIN(t_kelvin)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_kelvin | number | SI, 32-bit float | Temperature in K. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI32_T_CELSIUS_FROM_T_KELVIN(t_kelvin)` with SI, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_t_celsius_from_t_kelvin_si_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI32_T_DEW_POINT_FROM_HUM_RATIO`

**In plain words:** Dew-point temperature from humidity ratio. Returns degC.

**Call:** `=PSYCHRO.SI32_T_DEW_POINT_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI, 32-bit float | Dry-bulb temperature in degC, -100 to 200. | see meaning |
| hum_ratio | number | SI, 32-bit float | Humidity ratio in kg/kg, 0 or more. | see meaning |
| pressure | number | SI, 32-bit float | Total pressure in Pa, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI32_T_DEW_POINT_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)` with SI, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_t_dew_point_from_hum_ratio_si_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI32_T_DEW_POINT_FROM_REL_HUM`

**In plain words:** Dew-point temperature from relative humidity. Returns degC.

**Call:** `=PSYCHRO.SI32_T_DEW_POINT_FROM_REL_HUM(t_dry_bulb, rel_hum)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI, 32-bit float | Dry-bulb temperature in degC, -100 to 200. | see meaning |
| rel_hum | number | SI, 32-bit float | Relative humidity fraction, 0 to 1. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI32_T_DEW_POINT_FROM_REL_HUM(t_dry_bulb, rel_hum)` with SI, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_t_dew_point_from_rel_hum_si_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI32_T_DEW_POINT_FROM_T_WET_BULB`

**In plain words:** Dew-point temperature from wet-bulb temperature. Returns degC.

**Call:** `=PSYCHRO.SI32_T_DEW_POINT_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI, 32-bit float | Dry-bulb temperature in degC, -100 to 200. | see meaning |
| t_wet_bulb | number | SI, 32-bit float | Wet-bulb temperature in degC, at most the dry bulb. | see meaning |
| pressure | number | SI, 32-bit float | Total pressure in Pa, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI32_T_DEW_POINT_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)` with SI, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_t_dew_point_from_t_wet_bulb_si_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI32_T_DEW_POINT_FROM_VAP_PRES`

**In plain words:** Dew-point temperature from vapour pressure. Returns degC.

**Call:** `=PSYCHRO.SI32_T_DEW_POINT_FROM_VAP_PRES(t_dry_bulb, vap_pres)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI, 32-bit float | Dry-bulb temperature in degC, -100 to 200. | see meaning |
| vap_pres | number | SI, 32-bit float | Vapour pressure in Pa, inside the saturation range. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI32_T_DEW_POINT_FROM_VAP_PRES(t_dry_bulb, vap_pres)` with SI, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_t_dew_point_from_vap_pres_si_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI32_T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO`

**In plain words:** Dry-bulb temperature from enthalpy and humidity ratio. Returns degC.

**Call:** `=PSYCHRO.SI32_T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO(enthalpy, hum_ratio)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| enthalpy | number | SI, 32-bit float | Enthalpy in J/kg. | see meaning |
| hum_ratio | number | SI, 32-bit float | Humidity ratio in kg/kg, 0 or more. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI32_T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO(enthalpy, hum_ratio)` with SI, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI32_T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO`

**In plain words:** Dry-bulb temperature from moist-air volume. Returns degC.

**Call:** `=PSYCHRO.SI32_T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO(volume, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| volume | number | SI, 32-bit float | Specific volume in m3/kg. | see meaning |
| hum_ratio | number | SI, 32-bit float | Humidity ratio in kg/kg, 0 or more. | see meaning |
| pressure | number | SI, 32-bit float | Total pressure in Pa, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI32_T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO(volume, hum_ratio, pressure)` with SI, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_si_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI32_T_KELVIN_FROM_T_CELSIUS`

**In plain words:** Temperature in kelvin from degrees Celsius. Returns K.

**Call:** `=PSYCHRO.SI32_T_KELVIN_FROM_T_CELSIUS(t_celsius)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_celsius | number | SI, 32-bit float | Temperature in degC. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI32_T_KELVIN_FROM_T_CELSIUS(t_celsius)` with SI, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_t_kelvin_from_t_celsius_si_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI32_T_WET_BULB_FROM_HUM_RATIO`

**In plain words:** Wet-bulb temperature from humidity ratio. Returns degC.

**Call:** `=PSYCHRO.SI32_T_WET_BULB_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI, 32-bit float | Dry-bulb temperature in degC, -100 to 200. | see meaning |
| hum_ratio | number | SI, 32-bit float | Humidity ratio in kg/kg, 0 or more. | see meaning |
| pressure | number | SI, 32-bit float | Total pressure in Pa, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI32_T_WET_BULB_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)` with SI, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_t_wet_bulb_from_hum_ratio_si_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI32_T_WET_BULB_FROM_REL_HUM`

**In plain words:** Wet-bulb temperature from relative humidity. Returns degC.

**Call:** `=PSYCHRO.SI32_T_WET_BULB_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI, 32-bit float | Dry-bulb temperature in degC, -100 to 200. | see meaning |
| rel_hum | number | SI, 32-bit float | Relative humidity fraction, 0 to 1. | see meaning |
| pressure | number | SI, 32-bit float | Total pressure in Pa, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI32_T_WET_BULB_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)` with SI, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_t_wet_bulb_from_rel_hum_si_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI32_T_WET_BULB_FROM_T_DEW_POINT`

**In plain words:** Wet-bulb temperature from dew-point temperature. Returns degC.

**Call:** `=PSYCHRO.SI32_T_WET_BULB_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI, 32-bit float | Dry-bulb temperature in degC, -100 to 200. | see meaning |
| t_dew_point | number | SI, 32-bit float | Dew-point temperature in degC, at most the dry bulb. | see meaning |
| pressure | number | SI, 32-bit float | Total pressure in Pa, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI32_T_WET_BULB_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)` with SI, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_t_wet_bulb_from_t_dew_point_si_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI32_VAP_PRES_FROM_HUM_RATIO`

**In plain words:** Vapour pressure from humidity ratio. Returns Pa.

**Call:** `=PSYCHRO.SI32_VAP_PRES_FROM_HUM_RATIO(hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| hum_ratio | number | SI, 32-bit float | Humidity ratio in kg/kg, 0 or more. | see meaning |
| pressure | number | SI, 32-bit float | Total pressure in Pa, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI32_VAP_PRES_FROM_HUM_RATIO(hum_ratio, pressure)` with SI, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_vap_pres_from_hum_ratio_si_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI32_VAP_PRES_FROM_REL_HUM`

**In plain words:** Vapour pressure from relative humidity. Returns Pa.

**Call:** `=PSYCHRO.SI32_VAP_PRES_FROM_REL_HUM(t_dry_bulb, rel_hum)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI, 32-bit float | Dry-bulb temperature in degC, -100 to 200. | see meaning |
| rel_hum | number | SI, 32-bit float | Relative humidity fraction, 0 to 1. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI32_VAP_PRES_FROM_REL_HUM(t_dry_bulb, rel_hum)` with SI, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_vap_pres_from_rel_hum_si_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI32_VAP_PRES_FROM_T_DEW_POINT`

**In plain words:** Vapour pressure from dew-point temperature. Returns Pa.

**Call:** `=PSYCHRO.SI32_VAP_PRES_FROM_T_DEW_POINT(t_dew_point)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dew_point | number | SI, 32-bit float | Dew-point temperature in degC, -100 to 200. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI32_VAP_PRES_FROM_T_DEW_POINT(t_dew_point)` with SI, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_vap_pres_from_t_dew_point_si_f32` of the C library (`docs/c-api.md`) and gives its result.

### `PSYCHRO.SI32_VAPOR_PRESSURE_DEFICIT`

**In plain words:** Saturation vapour pressure minus vapour pressure. Returns Pa.

**Call:** `=PSYCHRO.SI32_VAPOR_PRESSURE_DEFICIT(t_dry_bulb, hum_ratio, pressure)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | SI, 32-bit float | Dry-bulb temperature in degC, -100 to 200. | see meaning |
| hum_ratio | number | SI, 32-bit float | Humidity ratio in kg/kg, 0 or more. | see meaning |
| pressure | number | SI, 32-bit float | Total pressure in Pa, above 0. | see meaning |

**Result:** one number (see the help text for its unit).

**Errors:** `#NUM!`. Cause: an input is outside its limits. Fix: use a value inside the limits.

**Example:** `=PSYCHRO.SI32_VAPOR_PRESSURE_DEFICIT(t_dry_bulb, hum_ratio, pressure)` with SI, 32-bit float values in the argument cells. The printed results of three functions are in "Quick start".

**Method:** the XLL calls `rm_psychro_vapor_pressure_deficit_si_f32` of the C library (`docs/c-api.md`) and gives its result.

## Errors

- `#NUM!`: the C function returns a status that is not 0 (an input is outside its limits), or an integer argument is above 2^53.
- `#VALUE!`: an argument is text or is not a number.

## Number types

The plain and `SI_` functions use 64-bit floats. The `IP32_` and `SI32_` functions give the 64-bit value of a 32-bit float result and have less accuracy.

## Accuracy

The XLL gives the bits of the C function. See `docs/accuracy-measured.md`.

## Release notes

Nothing is published. The XLL is in this repository only.

## Help

Read `docs/c-api.md` for the C functions and `docs/excel.md` for the Office.js add-in.

## Technical notes

### Status

The XLL is for 64-bit Excel for Windows only. It is not signed and it is not published.

### Build

Run `tools/gate.sh`. It builds the static library of `capi/` for the target `x86_64-pc-windows-gnu`, links `excel-xll/src/xll.c` with mingw-w64 and writes `target/xll/ricemath_psychro.xll`.

### The declarations

`excel-xll/src/xll_abi.h` holds our own text of the Excel C API declarations, written from the public reference. No Microsoft SDK file is in the tree and none is fetched. Size checks in the header pin the layout of the structures.

### Lint and tests

- gcc flags: `-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -fanalyzer` and more (see `tools/gate.sh`).
- `clang-tidy` and `cppcheck` check `excel-xll/src/xll.c` and `excel-xll/tests/harness.c`.
- The harness `target/xll/harness.exe` runs under wine. The wine prefix is `target/xll/wine`. The gate sets `WINEDLLOVERRIDES="mscoree,mshtml="` so that wine does not ask for Mono or Gecko.
- The harness loads the XLL, records its registrations, calls each UDF, compares the result bit for bit with the C function, replays the fixture results, and checks this document (`excel-xll/tests/docs.c`). It prints the first differing example line.
- Exception syntax: `// NOLINT(<check>): <reason>` and `// cppcheck-suppress <id> ; <reason>`.

---

https://justanyone.com

<!-- user-page -->
