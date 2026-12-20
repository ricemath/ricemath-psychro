# Excel XLL add-in for psychro

**Languages:** [Rust](https://github.com/ricemath/ricemath-psychro/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-psychro/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-psychro/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-psychro/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-psychro/blob/main/docs/c-api.md) | [Ada](https://github.com/ricemath/ricemath-psychro/blob/main/docs/ada.md) | [Excel](https://github.com/ricemath/ricemath-psychro/blob/main/docs/excel.md) | [R](https://github.com/ricemath/ricemath-psychro/blob/main/r/README.md) | [COBOL](https://github.com/ricemath/ricemath-psychro/blob/main/cobol/README.md) | [Perl (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#perl) | [Java (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#java) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#matlab) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#csharp) | [PHP (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#vb)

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
PSYCHRO.SAT_VAP_PRES(77) = 0.459655793986
PSYCHRO.SI_HUM_RATIO_FROM_REL_HUM(25, 0.5, 101325) = 0.00988104369075
PSYCHRO.IP32_DRY_AIR_ENTHALPY(77) = 18.4799995422
PSYCHRO.SAT_VAP_PRES(-1e+30) = #NUM!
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

### `calc_from_rel_hum`

**In plain words:** Gives you the whole moist-air state in one call, when you know the temperature, the relative humidity and the pressure. Use it when you need many properties at once.

**Call:**

- `=PSYCHRO.CALC_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`: IP, C function `rm_psychro_calc_from_rel_hum_ip`
- `=PSYCHRO.SI_CALC_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`: SI, C function `rm_psychro_calc_from_rel_hum_si`
- `=PSYCHRO.IP32_CALC_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`: IP, 32-bit float, C function `rm_psychro_calc_from_rel_hum_ip_f32`
- `=PSYCHRO.SI32_CALC_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`: SI, 32-bit float, C function `rm_psychro_calc_from_rel_hum_si_f32`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP or SI, by the name | IP: Dry-bulb temperature in degF, -148 to 392. SI: Dry-bulb temperature in degC, -100 to 200. | in the Meaning column |
| rel_hum | number | IP or SI, by the name | IP: Relative humidity fraction, 0 to 1. SI: Relative humidity fraction, 0 to 1. | in the Meaning column |
| pressure | number | IP or SI, by the name | IP: Total pressure in psi, above 0. SI: Total pressure in Pa, above 0. | in the Meaning column |

**Result:** a row of 7 numbers. The help text of the function gives their order. Use it as an array formula.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is outside its limits. | Use a value inside the limits. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** `=PSYCHRO.CALC_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)` with IP values in the argument cells. The results of three functions are in "Quick start".

**Method:** each Excel name calls the C function of the same row. See `docs/c-api.md`.

### `calc_from_t_dew_point`

**In plain words:** Gives you the whole moist-air state in one call, when you know the temperature, the dew point and the pressure. Use it when you need many properties at once.

**Call:**

- `=PSYCHRO.CALC_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)`: IP, C function `rm_psychro_calc_from_t_dew_point_ip`
- `=PSYCHRO.SI_CALC_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)`: SI, C function `rm_psychro_calc_from_t_dew_point_si`
- `=PSYCHRO.IP32_CALC_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)`: IP, 32-bit float, C function `rm_psychro_calc_from_t_dew_point_ip_f32`
- `=PSYCHRO.SI32_CALC_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)`: SI, 32-bit float, C function `rm_psychro_calc_from_t_dew_point_si_f32`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP or SI, by the name | IP: Dry-bulb temperature in degF, -148 to 392. SI: Dry-bulb temperature in degC, -100 to 200. | in the Meaning column |
| t_dew_point | number | IP or SI, by the name | IP: Dew-point temperature in degF, -148 to 392, at most the dry bulb. SI: Dew-point temperature in degC, at most the dry bulb. | in the Meaning column |
| pressure | number | IP or SI, by the name | IP: Total pressure in psi, above 0. SI: Total pressure in Pa, above 0. | in the Meaning column |

**Result:** a row of 7 numbers. The help text of the function gives their order. Use it as an array formula.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is outside its limits. | Use a value inside the limits. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** `=PSYCHRO.CALC_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)` with IP values in the argument cells. The results of three functions are in "Quick start".

**Method:** each Excel name calls the C function of the same row. See `docs/c-api.md`.

### `calc_from_t_wet_bulb`

**In plain words:** Gives you the whole moist-air state in one call, when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you need many properties at once.

**Call:**

- `=PSYCHRO.CALC_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`: IP, C function `rm_psychro_calc_from_t_wet_bulb_ip`
- `=PSYCHRO.SI_CALC_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`: SI, C function `rm_psychro_calc_from_t_wet_bulb_si`
- `=PSYCHRO.IP32_CALC_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`: IP, 32-bit float, C function `rm_psychro_calc_from_t_wet_bulb_ip_f32`
- `=PSYCHRO.SI32_CALC_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`: SI, 32-bit float, C function `rm_psychro_calc_from_t_wet_bulb_si_f32`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP or SI, by the name | IP: Dry-bulb temperature in degF, -148 to 392. SI: Dry-bulb temperature in degC, -100 to 200. | in the Meaning column |
| t_wet_bulb | number | IP or SI, by the name | IP: Wet-bulb temperature in degF, -148 to 392, at most the dry bulb. SI: Wet-bulb temperature in degC, at most the dry bulb. | in the Meaning column |
| pressure | number | IP or SI, by the name | IP: Total pressure in psi, above 0. SI: Total pressure in Pa, above 0. | in the Meaning column |

**Result:** a row of 7 numbers. The help text of the function gives their order. Use it as an array formula.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is outside its limits. | Use a value inside the limits. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** `=PSYCHRO.CALC_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)` with IP values in the argument cells. The results of three functions are in "Quick start".

**Method:** each Excel name calls the C function of the same row. See `docs/c-api.md`.

### `degree_of_saturation`

**In plain words:** Tells you how full of water the air is, compared with full air at the same temperature and pressure. The answer is 0 for dry air and 1 for full air.

**Call:**

- `=PSYCHRO.DEGREE_OF_SATURATION(t_dry_bulb, hum_ratio, pressure)`: IP, C function `rm_psychro_degree_of_saturation_ip`
- `=PSYCHRO.SI_DEGREE_OF_SATURATION(t_dry_bulb, hum_ratio, pressure)`: SI, C function `rm_psychro_degree_of_saturation_si`
- `=PSYCHRO.IP32_DEGREE_OF_SATURATION(t_dry_bulb, hum_ratio, pressure)`: IP, 32-bit float, C function `rm_psychro_degree_of_saturation_ip_f32`
- `=PSYCHRO.SI32_DEGREE_OF_SATURATION(t_dry_bulb, hum_ratio, pressure)`: SI, 32-bit float, C function `rm_psychro_degree_of_saturation_si_f32`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP or SI, by the name | IP: Dry-bulb temperature in degF, -148 to 392. SI: Dry-bulb temperature in degC, -100 to 200. | in the Meaning column |
| hum_ratio | number | IP or SI, by the name | IP: Humidity ratio in lb/lb, 0 or more; floored at 1e-7. SI: Humidity ratio in kg/kg, 0 or more. | in the Meaning column |
| pressure | number | IP or SI, by the name | IP: Total pressure in psi, above 0. SI: Total pressure in Pa, above 0. | in the Meaning column |

**Result:** one number. The unit is in the help text of the function.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is outside its limits. | Use a value inside the limits. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** `=PSYCHRO.DEGREE_OF_SATURATION(t_dry_bulb, hum_ratio, pressure)` with IP values in the argument cells. The results of three functions are in "Quick start".

**Method:** each Excel name calls the C function of the same row. See `docs/c-api.md`.

### `dry_air_density`

**In plain words:** Tells you the mass of 1 m3 of dry air, at a temperature and a pressure. Use it to turn an air flow in volume into a flow in mass.

**Call:**

- `=PSYCHRO.DRY_AIR_DENSITY(t_dry_bulb, pressure)`: IP, C function `rm_psychro_dry_air_density_ip`
- `=PSYCHRO.SI_DRY_AIR_DENSITY(t_dry_bulb, pressure)`: SI, C function `rm_psychro_dry_air_density_si`
- `=PSYCHRO.IP32_DRY_AIR_DENSITY(t_dry_bulb, pressure)`: IP, 32-bit float, C function `rm_psychro_dry_air_density_ip_f32`
- `=PSYCHRO.SI32_DRY_AIR_DENSITY(t_dry_bulb, pressure)`: SI, 32-bit float, C function `rm_psychro_dry_air_density_si_f32`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP or SI, by the name | IP: Dry-bulb temperature in degF. SI: Dry-bulb temperature in degC. | in the Meaning column |
| pressure | number | IP or SI, by the name | IP: Total pressure in psi, above 0. SI: Total pressure in Pa, above 0. | in the Meaning column |

**Result:** one number. The unit is in the help text of the function.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is outside its limits. | Use a value inside the limits. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** `=PSYCHRO.DRY_AIR_DENSITY(t_dry_bulb, pressure)` with IP values in the argument cells. The results of three functions are in "Quick start".

**Method:** each Excel name calls the C function of the same row. See `docs/c-api.md`.

### `dry_air_enthalpy`

**In plain words:** Tells you the heat content of 1 kg of dry air at a temperature. Use it to size heating or cooling.

**Call:**

- `=PSYCHRO.DRY_AIR_ENTHALPY(t_dry_bulb)`: IP, C function `rm_psychro_dry_air_enthalpy_ip`
- `=PSYCHRO.SI_DRY_AIR_ENTHALPY(t_dry_bulb)`: SI, C function `rm_psychro_dry_air_enthalpy_si`
- `=PSYCHRO.IP32_DRY_AIR_ENTHALPY(t_dry_bulb)`: IP, 32-bit float, C function `rm_psychro_dry_air_enthalpy_ip_f32`
- `=PSYCHRO.SI32_DRY_AIR_ENTHALPY(t_dry_bulb)`: SI, 32-bit float, C function `rm_psychro_dry_air_enthalpy_si_f32`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP or SI, by the name | IP: Dry-bulb temperature in degF. SI: Dry-bulb temperature in degC. | in the Meaning column |

**Result:** one number. The unit is in the help text of the function.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is outside its limits. | Use a value inside the limits. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** `=PSYCHRO.DRY_AIR_ENTHALPY(t_dry_bulb)` with IP values in the argument cells. The results of three functions are in "Quick start".

**Method:** each Excel name calls the C function of the same row. See `docs/c-api.md`.

### `dry_air_volume`

**In plain words:** Tells you how much space 1 kg of dry air takes, at a temperature and a pressure. Use it to size fans and ducts.

**Call:**

- `=PSYCHRO.DRY_AIR_VOLUME(t_dry_bulb, pressure)`: IP, C function `rm_psychro_dry_air_volume_ip`
- `=PSYCHRO.SI_DRY_AIR_VOLUME(t_dry_bulb, pressure)`: SI, C function `rm_psychro_dry_air_volume_si`
- `=PSYCHRO.IP32_DRY_AIR_VOLUME(t_dry_bulb, pressure)`: IP, 32-bit float, C function `rm_psychro_dry_air_volume_ip_f32`
- `=PSYCHRO.SI32_DRY_AIR_VOLUME(t_dry_bulb, pressure)`: SI, 32-bit float, C function `rm_psychro_dry_air_volume_si_f32`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP or SI, by the name | IP: Dry-bulb temperature in degF. SI: Dry-bulb temperature in degC. | in the Meaning column |
| pressure | number | IP or SI, by the name | IP: Total pressure in psi, above 0. SI: Total pressure in Pa, above 0. | in the Meaning column |

**Result:** one number. The unit is in the help text of the function.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is outside its limits. | Use a value inside the limits. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** `=PSYCHRO.DRY_AIR_VOLUME(t_dry_bulb, pressure)` with IP values in the argument cells. The results of three functions are in "Quick start".

**Method:** each Excel name calls the C function of the same row. See `docs/c-api.md`.

### `hum_ratio_from_enthalpy_and_t_dry_bulb`

**In plain words:** Tells you the humidity ratio when you know the heat content and the air temperature. Use it to undo a moist-air enthalpy calculation.

**Call:**

- `=PSYCHRO.HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB(enthalpy, t_dry_bulb)`: IP, C function `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_ip`
- `=PSYCHRO.SI_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB(enthalpy, t_dry_bulb)`: SI, C function `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_si`
- `=PSYCHRO.IP32_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB(enthalpy, t_dry_bulb)`: IP, 32-bit float, C function `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_ip_f32`
- `=PSYCHRO.SI32_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB(enthalpy, t_dry_bulb)`: SI, 32-bit float, C function `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_si_f32`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| enthalpy | number | IP or SI, by the name | IP: Enthalpy in Btu/lb. SI: Enthalpy in J/kg. | in the Meaning column |
| t_dry_bulb | number | IP or SI, by the name | IP: Dry-bulb temperature in degF. SI: Dry-bulb temperature in degC. | in the Meaning column |

**Result:** one number. The unit is in the help text of the function.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is outside its limits. | Use a value inside the limits. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** `=PSYCHRO.HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB(enthalpy, t_dry_bulb)` with IP values in the argument cells. The results of three functions are in "Quick start".

**Method:** each Excel name calls the C function of the same row. See `docs/c-api.md`.

### `hum_ratio_from_rel_hum`

**In plain words:** Tells you how many kg of water the air holds for each kg of dry air, when you know the temperature, the relative humidity and the pressure. Use it when a sensor gives relative humidity.

**Call:**

- `=PSYCHRO.HUM_RATIO_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`: IP, C function `rm_psychro_hum_ratio_from_rel_hum_ip`
- `=PSYCHRO.SI_HUM_RATIO_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`: SI, C function `rm_psychro_hum_ratio_from_rel_hum_si`
- `=PSYCHRO.IP32_HUM_RATIO_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`: IP, 32-bit float, C function `rm_psychro_hum_ratio_from_rel_hum_ip_f32`
- `=PSYCHRO.SI32_HUM_RATIO_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`: SI, 32-bit float, C function `rm_psychro_hum_ratio_from_rel_hum_si_f32`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP or SI, by the name | IP: Dry-bulb temperature in degF, -148 to 392. SI: Dry-bulb temperature in degC, -100 to 200. | in the Meaning column |
| rel_hum | number | IP or SI, by the name | IP: Relative humidity fraction, 0 to 1. SI: Relative humidity fraction, 0 to 1. | in the Meaning column |
| pressure | number | IP or SI, by the name | IP: Total pressure in psi, above 0. SI: Total pressure in Pa, above 0. | in the Meaning column |

**Result:** one number. The unit is in the help text of the function.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is outside its limits. | Use a value inside the limits. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** `=PSYCHRO.HUM_RATIO_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)` with IP values in the argument cells. The results of three functions are in "Quick start".

**Method:** each Excel name calls the C function of the same row. See `docs/c-api.md`.

### `hum_ratio_from_specific_hum`

**In plain words:** Changes a specific humidity into a humidity ratio. Use it when your data counts water per kg of moist air.

**Call:**

- `=PSYCHRO.HUM_RATIO_FROM_SPECIFIC_HUM(specific_hum)`: IP, C function `rm_psychro_hum_ratio_from_specific_hum_ip`
- `=PSYCHRO.SI_HUM_RATIO_FROM_SPECIFIC_HUM(specific_hum)`: SI, C function `rm_psychro_hum_ratio_from_specific_hum_si`
- `=PSYCHRO.IP32_HUM_RATIO_FROM_SPECIFIC_HUM(specific_hum)`: IP, 32-bit float, C function `rm_psychro_hum_ratio_from_specific_hum_ip_f32`
- `=PSYCHRO.SI32_HUM_RATIO_FROM_SPECIFIC_HUM(specific_hum)`: SI, 32-bit float, C function `rm_psychro_hum_ratio_from_specific_hum_si_f32`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| specific_hum | number | IP or SI, by the name | IP: Specific humidity in lb/lb, 0 to below 1. SI: Specific humidity in kg/kg, 0 to below 1. | in the Meaning column |

**Result:** one number. The unit is in the help text of the function.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is outside its limits. | Use a value inside the limits. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** `=PSYCHRO.HUM_RATIO_FROM_SPECIFIC_HUM(specific_hum)` with IP values in the argument cells. The results of three functions are in "Quick start".

**Method:** each Excel name calls the C function of the same row. See `docs/c-api.md`.

### `hum_ratio_from_t_dew_point`

**In plain words:** Tells you the humidity ratio of the air when you know its dew point and the pressure. Use it when a dew-point sensor is your source.

**Call:**

- `=PSYCHRO.HUM_RATIO_FROM_T_DEW_POINT(t_dew_point, pressure)`: IP, C function `rm_psychro_hum_ratio_from_t_dew_point_ip`
- `=PSYCHRO.SI_HUM_RATIO_FROM_T_DEW_POINT(t_dew_point, pressure)`: SI, C function `rm_psychro_hum_ratio_from_t_dew_point_si`
- `=PSYCHRO.IP32_HUM_RATIO_FROM_T_DEW_POINT(t_dew_point, pressure)`: IP, 32-bit float, C function `rm_psychro_hum_ratio_from_t_dew_point_ip_f32`
- `=PSYCHRO.SI32_HUM_RATIO_FROM_T_DEW_POINT(t_dew_point, pressure)`: SI, 32-bit float, C function `rm_psychro_hum_ratio_from_t_dew_point_si_f32`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dew_point | number | IP or SI, by the name | IP: Dew-point temperature in degF, -148 to 392. SI: Dew-point temperature in degC, -100 to 200. | in the Meaning column |
| pressure | number | IP or SI, by the name | IP: Total pressure in psi, above 0. SI: Total pressure in Pa, above 0. | in the Meaning column |

**Result:** one number. The unit is in the help text of the function.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is outside its limits. | Use a value inside the limits. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** `=PSYCHRO.HUM_RATIO_FROM_T_DEW_POINT(t_dew_point, pressure)` with IP values in the argument cells. The results of three functions are in "Quick start".

**Method:** each Excel name calls the C function of the same row. See `docs/c-api.md`.

### `hum_ratio_from_t_wet_bulb`

**In plain words:** Tells you the humidity ratio when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

**Call:**

- `=PSYCHRO.HUM_RATIO_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`: IP, C function `rm_psychro_hum_ratio_from_t_wet_bulb_ip`
- `=PSYCHRO.SI_HUM_RATIO_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`: SI, C function `rm_psychro_hum_ratio_from_t_wet_bulb_si`
- `=PSYCHRO.IP32_HUM_RATIO_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`: IP, 32-bit float, C function `rm_psychro_hum_ratio_from_t_wet_bulb_ip_f32`
- `=PSYCHRO.SI32_HUM_RATIO_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`: SI, 32-bit float, C function `rm_psychro_hum_ratio_from_t_wet_bulb_si_f32`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP or SI, by the name | IP: Dry-bulb temperature in degF, -148 to 392. SI: Dry-bulb temperature in degC. | in the Meaning column |
| t_wet_bulb | number | IP or SI, by the name | IP: Wet-bulb temperature in degF, at most the dry bulb. SI: Wet-bulb temperature in degC, at most the dry bulb. | in the Meaning column |
| pressure | number | IP or SI, by the name | IP: Total pressure in psi, above 0. SI: Total pressure in Pa, above 0. | in the Meaning column |

**Result:** one number. The unit is in the help text of the function.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is outside its limits. | Use a value inside the limits. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** `=PSYCHRO.HUM_RATIO_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)` with IP values in the argument cells. The results of three functions are in "Quick start".

**Method:** each Excel name calls the C function of the same row. See `docs/c-api.md`.

### `hum_ratio_from_vap_pres`

**In plain words:** Tells you how many kg of water the air holds for each kg of dry air, when you know the vapour pressure. Use it to move from a pressure view to a mass view.

**Call:**

- `=PSYCHRO.HUM_RATIO_FROM_VAP_PRES(vap_pres, pressure)`: IP, C function `rm_psychro_hum_ratio_from_vap_pres_ip`
- `=PSYCHRO.SI_HUM_RATIO_FROM_VAP_PRES(vap_pres, pressure)`: SI, C function `rm_psychro_hum_ratio_from_vap_pres_si`
- `=PSYCHRO.IP32_HUM_RATIO_FROM_VAP_PRES(vap_pres, pressure)`: IP, 32-bit float, C function `rm_psychro_hum_ratio_from_vap_pres_ip_f32`
- `=PSYCHRO.SI32_HUM_RATIO_FROM_VAP_PRES(vap_pres, pressure)`: SI, 32-bit float, C function `rm_psychro_hum_ratio_from_vap_pres_si_f32`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| vap_pres | number | IP or SI, by the name | IP: Vapour pressure in psi, 0 or more. SI: Vapour pressure in Pa, 0 or more. | in the Meaning column |
| pressure | number | IP or SI, by the name | IP: Total pressure in psi, above the vapour pressure. SI: Total pressure in Pa, above the vapour pressure. | in the Meaning column |

**Result:** one number. The unit is in the help text of the function.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is outside its limits. | Use a value inside the limits. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** `=PSYCHRO.HUM_RATIO_FROM_VAP_PRES(vap_pres, pressure)` with IP values in the argument cells. The results of three functions are in "Quick start".

**Method:** each Excel name calls the C function of the same row. See `docs/c-api.md`.

### `moist_air_density`

**In plain words:** Tells you the mass of 1 m3 of moist air, water included. Use it to turn an air flow in volume into a flow in mass.

**Call:**

- `=PSYCHRO.MOIST_AIR_DENSITY(t_dry_bulb, hum_ratio, pressure)`: IP, C function `rm_psychro_moist_air_density_ip`
- `=PSYCHRO.SI_MOIST_AIR_DENSITY(t_dry_bulb, hum_ratio, pressure)`: SI, C function `rm_psychro_moist_air_density_si`
- `=PSYCHRO.IP32_MOIST_AIR_DENSITY(t_dry_bulb, hum_ratio, pressure)`: IP, 32-bit float, C function `rm_psychro_moist_air_density_ip_f32`
- `=PSYCHRO.SI32_MOIST_AIR_DENSITY(t_dry_bulb, hum_ratio, pressure)`: SI, 32-bit float, C function `rm_psychro_moist_air_density_si_f32`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP or SI, by the name | IP: Dry-bulb temperature in degF. SI: Dry-bulb temperature in degC. | in the Meaning column |
| hum_ratio | number | IP or SI, by the name | IP: Humidity ratio in lb/lb, 0 or more. SI: Humidity ratio in kg/kg, 0 or more. | in the Meaning column |
| pressure | number | IP or SI, by the name | IP: Total pressure in psi, above 0. SI: Total pressure in Pa, above 0. | in the Meaning column |

**Result:** one number. The unit is in the help text of the function.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is outside its limits. | Use a value inside the limits. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** `=PSYCHRO.MOIST_AIR_DENSITY(t_dry_bulb, hum_ratio, pressure)` with IP values in the argument cells. The results of three functions are in "Quick start".

**Method:** each Excel name calls the C function of the same row. See `docs/c-api.md`.

### `moist_air_enthalpy`

**In plain words:** Tells you the heat content of moist air, for each kg of dry air in it. Use it to size heating, cooling and drying.

**Call:**

- `=PSYCHRO.MOIST_AIR_ENTHALPY(t_dry_bulb, hum_ratio)`: IP, C function `rm_psychro_moist_air_enthalpy_ip`
- `=PSYCHRO.SI_MOIST_AIR_ENTHALPY(t_dry_bulb, hum_ratio)`: SI, C function `rm_psychro_moist_air_enthalpy_si`
- `=PSYCHRO.IP32_MOIST_AIR_ENTHALPY(t_dry_bulb, hum_ratio)`: IP, 32-bit float, C function `rm_psychro_moist_air_enthalpy_ip_f32`
- `=PSYCHRO.SI32_MOIST_AIR_ENTHALPY(t_dry_bulb, hum_ratio)`: SI, 32-bit float, C function `rm_psychro_moist_air_enthalpy_si_f32`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP or SI, by the name | IP: Dry-bulb temperature in degF. SI: Dry-bulb temperature in degC. | in the Meaning column |
| hum_ratio | number | IP or SI, by the name | IP: Humidity ratio in lb/lb, 0 or more. SI: Humidity ratio in kg/kg, 0 or more. | in the Meaning column |

**Result:** one number. The unit is in the help text of the function.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is outside its limits. | Use a value inside the limits. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** `=PSYCHRO.MOIST_AIR_ENTHALPY(t_dry_bulb, hum_ratio)` with IP values in the argument cells. The results of three functions are in "Quick start".

**Method:** each Excel name calls the C function of the same row. See `docs/c-api.md`.

### `moist_air_volume`

**In plain words:** Tells you how much space moist air takes, for each kg of dry air in it. Use it to size fans and ducts.

**Call:**

- `=PSYCHRO.MOIST_AIR_VOLUME(t_dry_bulb, hum_ratio, pressure)`: IP, C function `rm_psychro_moist_air_volume_ip`
- `=PSYCHRO.SI_MOIST_AIR_VOLUME(t_dry_bulb, hum_ratio, pressure)`: SI, C function `rm_psychro_moist_air_volume_si`
- `=PSYCHRO.IP32_MOIST_AIR_VOLUME(t_dry_bulb, hum_ratio, pressure)`: IP, 32-bit float, C function `rm_psychro_moist_air_volume_ip_f32`
- `=PSYCHRO.SI32_MOIST_AIR_VOLUME(t_dry_bulb, hum_ratio, pressure)`: SI, 32-bit float, C function `rm_psychro_moist_air_volume_si_f32`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP or SI, by the name | IP: Dry-bulb temperature in degF. SI: Dry-bulb temperature in degC. | in the Meaning column |
| hum_ratio | number | IP or SI, by the name | IP: Humidity ratio in lb/lb, 0 or more. SI: Humidity ratio in kg/kg, 0 or more. | in the Meaning column |
| pressure | number | IP or SI, by the name | IP: Total pressure in psi, above 0. SI: Total pressure in Pa, above 0. | in the Meaning column |

**Result:** one number. The unit is in the help text of the function.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is outside its limits. | Use a value inside the limits. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** `=PSYCHRO.MOIST_AIR_VOLUME(t_dry_bulb, hum_ratio, pressure)` with IP values in the argument cells. The results of three functions are in "Quick start".

**Method:** each Excel name calls the C function of the same row. See `docs/c-api.md`.

### `rel_hum_from_hum_ratio`

**In plain words:** Tells you the relative humidity when you know how much water the air holds by mass. Use it to show a humidity that people know.

**Call:**

- `=PSYCHRO.REL_HUM_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`: IP, C function `rm_psychro_rel_hum_from_hum_ratio_ip`
- `=PSYCHRO.SI_REL_HUM_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`: SI, C function `rm_psychro_rel_hum_from_hum_ratio_si`
- `=PSYCHRO.IP32_REL_HUM_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`: IP, 32-bit float, C function `rm_psychro_rel_hum_from_hum_ratio_ip_f32`
- `=PSYCHRO.SI32_REL_HUM_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`: SI, 32-bit float, C function `rm_psychro_rel_hum_from_hum_ratio_si_f32`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP or SI, by the name | IP: Dry-bulb temperature in degF, -148 to 392. SI: Dry-bulb temperature in degC, -100 to 200. | in the Meaning column |
| hum_ratio | number | IP or SI, by the name | IP: Humidity ratio in lb/lb, 0 or more. SI: Humidity ratio in kg/kg, 0 or more. | in the Meaning column |
| pressure | number | IP or SI, by the name | IP: Total pressure in psi, above 0. SI: Total pressure in Pa, above 0. | in the Meaning column |

**Result:** one number. The unit is in the help text of the function.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is outside its limits. | Use a value inside the limits. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** `=PSYCHRO.REL_HUM_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)` with IP values in the argument cells. The results of three functions are in "Quick start".

**Method:** each Excel name calls the C function of the same row. See `docs/c-api.md`.

### `rel_hum_from_t_dew_point`

**In plain words:** Tells you the relative humidity when you know the air temperature and the dew point. Use it to turn a dew-point reading into a humidity that people know.

**Call:**

- `=PSYCHRO.REL_HUM_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point)`: IP, C function `rm_psychro_rel_hum_from_t_dew_point_ip`
- `=PSYCHRO.SI_REL_HUM_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point)`: SI, C function `rm_psychro_rel_hum_from_t_dew_point_si`
- `=PSYCHRO.IP32_REL_HUM_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point)`: IP, 32-bit float, C function `rm_psychro_rel_hum_from_t_dew_point_ip_f32`
- `=PSYCHRO.SI32_REL_HUM_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point)`: SI, 32-bit float, C function `rm_psychro_rel_hum_from_t_dew_point_si_f32`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP or SI, by the name | IP: Dry-bulb temperature in degF, -148 to 392. SI: Dry-bulb temperature in degC, -100 to 200. | in the Meaning column |
| t_dew_point | number | IP or SI, by the name | IP: Dew-point temperature in degF, at most the dry bulb. SI: Dew-point temperature in degC, at most the dry bulb. | in the Meaning column |

**Result:** one number. The unit is in the help text of the function.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is outside its limits. | Use a value inside the limits. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** `=PSYCHRO.REL_HUM_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point)` with IP values in the argument cells. The results of three functions are in "Quick start".

**Method:** each Excel name calls the C function of the same row. See `docs/c-api.md`.

### `rel_hum_from_t_wet_bulb`

**In plain words:** Tells you the relative humidity when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it with a wet-bulb thermometer.

**Call:**

- `=PSYCHRO.REL_HUM_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`: IP, C function `rm_psychro_rel_hum_from_t_wet_bulb_ip`
- `=PSYCHRO.SI_REL_HUM_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`: SI, C function `rm_psychro_rel_hum_from_t_wet_bulb_si`
- `=PSYCHRO.IP32_REL_HUM_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`: IP, 32-bit float, C function `rm_psychro_rel_hum_from_t_wet_bulb_ip_f32`
- `=PSYCHRO.SI32_REL_HUM_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`: SI, 32-bit float, C function `rm_psychro_rel_hum_from_t_wet_bulb_si_f32`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP or SI, by the name | IP: Dry-bulb temperature in degF, -148 to 392. SI: Dry-bulb temperature in degC, -100 to 200. | in the Meaning column |
| t_wet_bulb | number | IP or SI, by the name | IP: Wet-bulb temperature in degF, at most the dry bulb. SI: Wet-bulb temperature in degC, at most the dry bulb. | in the Meaning column |
| pressure | number | IP or SI, by the name | IP: Total pressure in psi, above 0. SI: Total pressure in Pa, above 0. | in the Meaning column |

**Result:** one number. The unit is in the help text of the function.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is outside its limits. | Use a value inside the limits. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** `=PSYCHRO.REL_HUM_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)` with IP values in the argument cells. The results of three functions are in "Quick start".

**Method:** each Excel name calls the C function of the same row. See `docs/c-api.md`.

### `rel_hum_from_vap_pres`

**In plain words:** Tells you how full of water the air is, as a fraction, when you know the vapour pressure. Use it to show a humidity that people know.

**Call:**

- `=PSYCHRO.REL_HUM_FROM_VAP_PRES(t_dry_bulb, vap_pres)`: IP, C function `rm_psychro_rel_hum_from_vap_pres_ip`
- `=PSYCHRO.SI_REL_HUM_FROM_VAP_PRES(t_dry_bulb, vap_pres)`: SI, C function `rm_psychro_rel_hum_from_vap_pres_si`
- `=PSYCHRO.IP32_REL_HUM_FROM_VAP_PRES(t_dry_bulb, vap_pres)`: IP, 32-bit float, C function `rm_psychro_rel_hum_from_vap_pres_ip_f32`
- `=PSYCHRO.SI32_REL_HUM_FROM_VAP_PRES(t_dry_bulb, vap_pres)`: SI, 32-bit float, C function `rm_psychro_rel_hum_from_vap_pres_si_f32`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP or SI, by the name | IP: Dry-bulb temperature in degF, -148 to 392. SI: Dry-bulb temperature in degC, -100 to 200. | in the Meaning column |
| vap_pres | number | IP or SI, by the name | IP: Vapour pressure in psi, 0 or more. SI: Vapour pressure in Pa, 0 or more. | in the Meaning column |

**Result:** one number. The unit is in the help text of the function.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is outside its limits. | Use a value inside the limits. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** `=PSYCHRO.REL_HUM_FROM_VAP_PRES(t_dry_bulb, vap_pres)` with IP values in the argument cells. The results of three functions are in "Quick start".

**Method:** each Excel name calls the C function of the same row. See `docs/c-api.md`.

### `sat_air_enthalpy`

**In plain words:** Tells you the heat content of air that is full of water, at a given temperature and pressure. Use it for cooling-coil and drying work.

**Call:**

- `=PSYCHRO.SAT_AIR_ENTHALPY(t_dry_bulb, pressure)`: IP, C function `rm_psychro_sat_air_enthalpy_ip`
- `=PSYCHRO.SI_SAT_AIR_ENTHALPY(t_dry_bulb, pressure)`: SI, C function `rm_psychro_sat_air_enthalpy_si`
- `=PSYCHRO.IP32_SAT_AIR_ENTHALPY(t_dry_bulb, pressure)`: IP, 32-bit float, C function `rm_psychro_sat_air_enthalpy_ip_f32`
- `=PSYCHRO.SI32_SAT_AIR_ENTHALPY(t_dry_bulb, pressure)`: SI, 32-bit float, C function `rm_psychro_sat_air_enthalpy_si_f32`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP or SI, by the name | IP: Dry-bulb temperature in degF, -148 to 392. SI: Dry-bulb temperature in degC, -100 to 200. | in the Meaning column |
| pressure | number | IP or SI, by the name | IP: Total pressure in psi, above 0. SI: Total pressure in Pa, above 0. | in the Meaning column |

**Result:** one number. The unit is in the help text of the function.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is outside its limits. | Use a value inside the limits. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** `=PSYCHRO.SAT_AIR_ENTHALPY(t_dry_bulb, pressure)` with IP values in the argument cells. The results of three functions are in "Quick start".

**Method:** each Excel name calls the C function of the same row. See `docs/c-api.md`.

### `sat_hum_ratio`

**In plain words:** Tells you the most water that air can carry, in kg per kg of dry air, at a given temperature and pressure. Use it to know when air is full.

**Call:**

- `=PSYCHRO.SAT_HUM_RATIO(t_dry_bulb, pressure)`: IP, C function `rm_psychro_sat_hum_ratio_ip`
- `=PSYCHRO.SI_SAT_HUM_RATIO(t_dry_bulb, pressure)`: SI, C function `rm_psychro_sat_hum_ratio_si`
- `=PSYCHRO.IP32_SAT_HUM_RATIO(t_dry_bulb, pressure)`: IP, 32-bit float, C function `rm_psychro_sat_hum_ratio_ip_f32`
- `=PSYCHRO.SI32_SAT_HUM_RATIO(t_dry_bulb, pressure)`: SI, 32-bit float, C function `rm_psychro_sat_hum_ratio_si_f32`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP or SI, by the name | IP: Dry-bulb temperature in degF, -148 to 392. SI: Dry-bulb temperature in degC, -100 to 200. | in the Meaning column |
| pressure | number | IP or SI, by the name | IP: Total pressure in psi, above 0. SI: Total pressure in Pa, above 0. | in the Meaning column |

**Result:** one number. The unit is in the help text of the function.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is outside its limits. | Use a value inside the limits. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** `=PSYCHRO.SAT_HUM_RATIO(t_dry_bulb, pressure)` with IP values in the argument cells. The results of three functions are in "Quick start".

**Method:** each Excel name calls the C function of the same row. See `docs/c-api.md`.

### `sat_vap_pres`

**In plain words:** Tells you the most water vapour that air can hold at a given temperature, written as a pressure. Use it as the base of most humidity work.

**Call:**

- `=PSYCHRO.SAT_VAP_PRES(t_dry_bulb)`: IP, C function `rm_psychro_sat_vap_pres_ip`
- `=PSYCHRO.SI_SAT_VAP_PRES(t_dry_bulb)`: SI, C function `rm_psychro_sat_vap_pres_si`
- `=PSYCHRO.IP32_SAT_VAP_PRES(t_dry_bulb)`: IP, 32-bit float, C function `rm_psychro_sat_vap_pres_ip_f32`
- `=PSYCHRO.SI32_SAT_VAP_PRES(t_dry_bulb)`: SI, 32-bit float, C function `rm_psychro_sat_vap_pres_si_f32`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP or SI, by the name | IP: Dry-bulb temperature in degF, -148 to 392. SI: Dry-bulb temperature in degC, -100 to 200. | in the Meaning column |

**Result:** one number. The unit is in the help text of the function.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is outside its limits. | Use a value inside the limits. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** `=PSYCHRO.SAT_VAP_PRES(t_dry_bulb)` with IP values in the argument cells. The results of three functions are in "Quick start".

**Method:** each Excel name calls the C function of the same row. See `docs/c-api.md`.

### `sea_level_pressure`

**In plain words:** Tells you what the pressure would be at sea level, when you know the pressure at your height. Use it to compare readings from places at different heights.

**Call:**

- `=PSYCHRO.SEA_LEVEL_PRESSURE(station_pressure, altitude, t_dry_bulb)`: IP, C function `rm_psychro_sea_level_pressure_ip`
- `=PSYCHRO.SI_SEA_LEVEL_PRESSURE(station_pressure, altitude, t_dry_bulb)`: SI, C function `rm_psychro_sea_level_pressure_si`
- `=PSYCHRO.IP32_SEA_LEVEL_PRESSURE(station_pressure, altitude, t_dry_bulb)`: IP, 32-bit float, C function `rm_psychro_sea_level_pressure_ip_f32`
- `=PSYCHRO.SI32_SEA_LEVEL_PRESSURE(station_pressure, altitude, t_dry_bulb)`: SI, 32-bit float, C function `rm_psychro_sea_level_pressure_si_f32`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| station_pressure | number | IP or SI, by the name | IP: Station pressure in psi, above 0. SI: Station pressure in Pa, above 0. | in the Meaning column |
| altitude | number | IP or SI, by the name | IP: Altitude in ft. SI: Altitude in m. | in the Meaning column |
| t_dry_bulb | number | IP or SI, by the name | IP: Dry-bulb temperature in degF. SI: Dry-bulb temperature in degC. | in the Meaning column |

**Result:** one number. The unit is in the help text of the function.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is outside its limits. | Use a value inside the limits. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** `=PSYCHRO.SEA_LEVEL_PRESSURE(station_pressure, altitude, t_dry_bulb)` with IP values in the argument cells. The results of three functions are in "Quick start".

**Method:** each Excel name calls the C function of the same row. See `docs/c-api.md`.

### `specific_hum_from_hum_ratio`

**In plain words:** Changes a humidity ratio into a specific humidity. The first counts water per kg of dry air. The second counts water per kg of moist air.

**Call:**

- `=PSYCHRO.SPECIFIC_HUM_FROM_HUM_RATIO(hum_ratio)`: IP, C function `rm_psychro_specific_hum_from_hum_ratio_ip`
- `=PSYCHRO.SI_SPECIFIC_HUM_FROM_HUM_RATIO(hum_ratio)`: SI, C function `rm_psychro_specific_hum_from_hum_ratio_si`
- `=PSYCHRO.IP32_SPECIFIC_HUM_FROM_HUM_RATIO(hum_ratio)`: IP, 32-bit float, C function `rm_psychro_specific_hum_from_hum_ratio_ip_f32`
- `=PSYCHRO.SI32_SPECIFIC_HUM_FROM_HUM_RATIO(hum_ratio)`: SI, 32-bit float, C function `rm_psychro_specific_hum_from_hum_ratio_si_f32`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| hum_ratio | number | IP or SI, by the name | IP: Humidity ratio in lb/lb, 0 or more. SI: Humidity ratio in kg/kg, 0 or more. | in the Meaning column |

**Result:** one number. The unit is in the help text of the function.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is outside its limits. | Use a value inside the limits. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** `=PSYCHRO.SPECIFIC_HUM_FROM_HUM_RATIO(hum_ratio)` with IP values in the argument cells. The results of three functions are in "Quick start".

**Method:** each Excel name calls the C function of the same row. See `docs/c-api.md`.

### `standard_atm_pressure`

**In plain words:** Tells you the air pressure of a standard atmosphere at a height above sea level. Use it when you have no barometer reading.

**Call:**

- `=PSYCHRO.STANDARD_ATM_PRESSURE(altitude)`: IP, C function `rm_psychro_standard_atm_pressure_ip`
- `=PSYCHRO.SI_STANDARD_ATM_PRESSURE(altitude)`: SI, C function `rm_psychro_standard_atm_pressure_si`
- `=PSYCHRO.IP32_STANDARD_ATM_PRESSURE(altitude)`: IP, 32-bit float, C function `rm_psychro_standard_atm_pressure_ip_f32`
- `=PSYCHRO.SI32_STANDARD_ATM_PRESSURE(altitude)`: SI, 32-bit float, C function `rm_psychro_standard_atm_pressure_si_f32`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| altitude | number | IP or SI, by the name | IP: Altitude in ft, below about 145446. SI: Altitude in m, below about 44307. | in the Meaning column |

**Result:** one number. The unit is in the help text of the function.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is outside its limits. | Use a value inside the limits. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** `=PSYCHRO.STANDARD_ATM_PRESSURE(altitude)` with IP values in the argument cells. The results of three functions are in "Quick start".

**Method:** each Excel name calls the C function of the same row. See `docs/c-api.md`.

### `standard_atm_temperature`

**In plain words:** Tells you the air temperature of a standard atmosphere at a height above sea level. Use it as a default when you have no measured temperature.

**Call:**

- `=PSYCHRO.STANDARD_ATM_TEMPERATURE(altitude)`: IP, C function `rm_psychro_standard_atm_temperature_ip`
- `=PSYCHRO.SI_STANDARD_ATM_TEMPERATURE(altitude)`: SI, C function `rm_psychro_standard_atm_temperature_si`
- `=PSYCHRO.IP32_STANDARD_ATM_TEMPERATURE(altitude)`: IP, 32-bit float, C function `rm_psychro_standard_atm_temperature_ip_f32`
- `=PSYCHRO.SI32_STANDARD_ATM_TEMPERATURE(altitude)`: SI, 32-bit float, C function `rm_psychro_standard_atm_temperature_si_f32`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| altitude | number | IP or SI, by the name | IP: Altitude in ft. SI: Altitude in m. | in the Meaning column |

**Result:** one number. The unit is in the help text of the function.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is outside its limits. | Use a value inside the limits. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** `=PSYCHRO.STANDARD_ATM_TEMPERATURE(altitude)` with IP values in the argument cells. The results of three functions are in "Quick start".

**Method:** each Excel name calls the C function of the same row. See `docs/c-api.md`.

### `station_pressure`

**In plain words:** Tells you the pressure that a barometer shows at your height, when you know the sea-level pressure of a weather report. It is the reverse of `sea_level_pressure`.

**Call:**

- `=PSYCHRO.STATION_PRESSURE(sea_level_pressure, altitude, t_dry_bulb)`: IP, C function `rm_psychro_station_pressure_ip`
- `=PSYCHRO.SI_STATION_PRESSURE(sea_level_pressure, altitude, t_dry_bulb)`: SI, C function `rm_psychro_station_pressure_si`
- `=PSYCHRO.IP32_STATION_PRESSURE(sea_level_pressure, altitude, t_dry_bulb)`: IP, 32-bit float, C function `rm_psychro_station_pressure_ip_f32`
- `=PSYCHRO.SI32_STATION_PRESSURE(sea_level_pressure, altitude, t_dry_bulb)`: SI, 32-bit float, C function `rm_psychro_station_pressure_si_f32`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| sea_level_pressure | number | IP or SI, by the name | IP: Sea-level pressure in psi, above 0. SI: Sea-level pressure in Pa, above 0. | in the Meaning column |
| altitude | number | IP or SI, by the name | IP: Altitude in ft. SI: Altitude in m. | in the Meaning column |
| t_dry_bulb | number | IP or SI, by the name | IP: Dry-bulb temperature in degF. SI: Dry-bulb temperature in degC. | in the Meaning column |

**Result:** one number. The unit is in the help text of the function.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is outside its limits. | Use a value inside the limits. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** `=PSYCHRO.STATION_PRESSURE(sea_level_pressure, altitude, t_dry_bulb)` with IP values in the argument cells. The results of three functions are in "Quick start".

**Method:** each Excel name calls the C function of the same row. See `docs/c-api.md`.

### `t_dew_point_from_hum_ratio`

**In plain words:** Tells you the dew point when you know how much water the air holds by mass. Use it when your data is a humidity ratio.

**Call:**

- `=PSYCHRO.T_DEW_POINT_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`: IP, C function `rm_psychro_t_dew_point_from_hum_ratio_ip`
- `=PSYCHRO.SI_T_DEW_POINT_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`: SI, C function `rm_psychro_t_dew_point_from_hum_ratio_si`
- `=PSYCHRO.IP32_T_DEW_POINT_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`: IP, 32-bit float, C function `rm_psychro_t_dew_point_from_hum_ratio_ip_f32`
- `=PSYCHRO.SI32_T_DEW_POINT_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`: SI, 32-bit float, C function `rm_psychro_t_dew_point_from_hum_ratio_si_f32`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP or SI, by the name | IP: Dry-bulb temperature in degF, -148 to 392. SI: Dry-bulb temperature in degC, -100 to 200. | in the Meaning column |
| hum_ratio | number | IP or SI, by the name | IP: Humidity ratio in lb/lb, 0 or more. SI: Humidity ratio in kg/kg, 0 or more. | in the Meaning column |
| pressure | number | IP or SI, by the name | IP: Total pressure in psi, above 0. SI: Total pressure in Pa, above 0. | in the Meaning column |

**Result:** one number. The unit is in the help text of the function.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is outside its limits. | Use a value inside the limits. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** `=PSYCHRO.T_DEW_POINT_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)` with IP values in the argument cells. The results of three functions are in "Quick start".

**Method:** each Excel name calls the C function of the same row. See `docs/c-api.md`.

### `t_dew_point_from_rel_hum`

**In plain words:** Tells you the temperature at which the air starts to drop water, when you know the temperature and the relative humidity. Use it to check if a wall or a pipe will get wet.

**Call:**

- `=PSYCHRO.T_DEW_POINT_FROM_REL_HUM(t_dry_bulb, rel_hum)`: IP, C function `rm_psychro_t_dew_point_from_rel_hum_ip`
- `=PSYCHRO.SI_T_DEW_POINT_FROM_REL_HUM(t_dry_bulb, rel_hum)`: SI, C function `rm_psychro_t_dew_point_from_rel_hum_si`
- `=PSYCHRO.IP32_T_DEW_POINT_FROM_REL_HUM(t_dry_bulb, rel_hum)`: IP, 32-bit float, C function `rm_psychro_t_dew_point_from_rel_hum_ip_f32`
- `=PSYCHRO.SI32_T_DEW_POINT_FROM_REL_HUM(t_dry_bulb, rel_hum)`: SI, 32-bit float, C function `rm_psychro_t_dew_point_from_rel_hum_si_f32`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP or SI, by the name | IP: Dry-bulb temperature in degF, -148 to 392. SI: Dry-bulb temperature in degC, -100 to 200. | in the Meaning column |
| rel_hum | number | IP or SI, by the name | IP: Relative humidity fraction, 0 to 1. SI: Relative humidity fraction, 0 to 1. | in the Meaning column |

**Result:** one number. The unit is in the help text of the function.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is outside its limits. | Use a value inside the limits. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** `=PSYCHRO.T_DEW_POINT_FROM_REL_HUM(t_dry_bulb, rel_hum)` with IP values in the argument cells. The results of three functions are in "Quick start".

**Method:** each Excel name calls the C function of the same row. See `docs/c-api.md`.

### `t_dew_point_from_t_wet_bulb`

**In plain words:** Tells you the dew point when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

**Call:**

- `=PSYCHRO.T_DEW_POINT_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`: IP, C function `rm_psychro_t_dew_point_from_t_wet_bulb_ip`
- `=PSYCHRO.SI_T_DEW_POINT_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`: SI, C function `rm_psychro_t_dew_point_from_t_wet_bulb_si`
- `=PSYCHRO.IP32_T_DEW_POINT_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`: IP, 32-bit float, C function `rm_psychro_t_dew_point_from_t_wet_bulb_ip_f32`
- `=PSYCHRO.SI32_T_DEW_POINT_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)`: SI, 32-bit float, C function `rm_psychro_t_dew_point_from_t_wet_bulb_si_f32`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP or SI, by the name | IP: Dry-bulb temperature in degF, -148 to 392. SI: Dry-bulb temperature in degC, -100 to 200. | in the Meaning column |
| t_wet_bulb | number | IP or SI, by the name | IP: Wet-bulb temperature in degF, at most the dry bulb. SI: Wet-bulb temperature in degC, at most the dry bulb. | in the Meaning column |
| pressure | number | IP or SI, by the name | IP: Total pressure in psi, above 0. SI: Total pressure in Pa, above 0. | in the Meaning column |

**Result:** one number. The unit is in the help text of the function.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is outside its limits. | Use a value inside the limits. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** `=PSYCHRO.T_DEW_POINT_FROM_T_WET_BULB(t_dry_bulb, t_wet_bulb, pressure)` with IP values in the argument cells. The results of three functions are in "Quick start".

**Method:** each Excel name calls the C function of the same row. See `docs/c-api.md`.

### `t_dew_point_from_vap_pres`

**In plain words:** Tells you the dew point when you know the vapour pressure. Use it when your data is a pressure of water vapour.

**Call:**

- `=PSYCHRO.T_DEW_POINT_FROM_VAP_PRES(t_dry_bulb, vap_pres)`: IP, C function `rm_psychro_t_dew_point_from_vap_pres_ip`
- `=PSYCHRO.SI_T_DEW_POINT_FROM_VAP_PRES(t_dry_bulb, vap_pres)`: SI, C function `rm_psychro_t_dew_point_from_vap_pres_si`
- `=PSYCHRO.IP32_T_DEW_POINT_FROM_VAP_PRES(t_dry_bulb, vap_pres)`: IP, 32-bit float, C function `rm_psychro_t_dew_point_from_vap_pres_ip_f32`
- `=PSYCHRO.SI32_T_DEW_POINT_FROM_VAP_PRES(t_dry_bulb, vap_pres)`: SI, 32-bit float, C function `rm_psychro_t_dew_point_from_vap_pres_si_f32`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP or SI, by the name | IP: Dry-bulb temperature in degF, -148 to 392. SI: Dry-bulb temperature in degC, -100 to 200. | in the Meaning column |
| vap_pres | number | IP or SI, by the name | IP: Vapour pressure in psi, inside the saturation range. SI: Vapour pressure in Pa, inside the saturation range. | in the Meaning column |

**Result:** one number. The unit is in the help text of the function.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is outside its limits. | Use a value inside the limits. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** `=PSYCHRO.T_DEW_POINT_FROM_VAP_PRES(t_dry_bulb, vap_pres)` with IP values in the argument cells. The results of three functions are in "Quick start".

**Method:** each Excel name calls the C function of the same row. See `docs/c-api.md`.

### `t_dry_bulb_from_enthalpy_and_hum_ratio`

**In plain words:** Tells you the air temperature when you know the heat content and the humidity ratio. Use it to undo a moist-air enthalpy calculation.

**Call:**

- `=PSYCHRO.T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO(enthalpy, hum_ratio)`: IP, C function `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip`
- `=PSYCHRO.SI_T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO(enthalpy, hum_ratio)`: SI, C function `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si`
- `=PSYCHRO.IP32_T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO(enthalpy, hum_ratio)`: IP, 32-bit float, C function `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_f32`
- `=PSYCHRO.SI32_T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO(enthalpy, hum_ratio)`: SI, 32-bit float, C function `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_f32`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| enthalpy | number | IP or SI, by the name | IP: Enthalpy in Btu/lb. SI: Enthalpy in J/kg. | in the Meaning column |
| hum_ratio | number | IP or SI, by the name | IP: Humidity ratio in lb/lb, 0 or more. SI: Humidity ratio in kg/kg, 0 or more. | in the Meaning column |

**Result:** one number. The unit is in the help text of the function.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is outside its limits. | Use a value inside the limits. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** `=PSYCHRO.T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO(enthalpy, hum_ratio)` with IP values in the argument cells. The results of three functions are in "Quick start".

**Method:** each Excel name calls the C function of the same row. See `docs/c-api.md`.

### `t_dry_bulb_from_moist_air_volume_and_hum_ratio`

**In plain words:** Tells you the air temperature when you know the volume of the air and the humidity ratio. Use it to undo a moist-air volume calculation.

**Call:**

- `=PSYCHRO.T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO(volume, hum_ratio, pressure)`: IP, C function `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip`
- `=PSYCHRO.SI_T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO(volume, hum_ratio, pressure)`: SI, C function `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_si`
- `=PSYCHRO.IP32_T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO(volume, hum_ratio, pressure)`: IP, 32-bit float, C function `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip_f32`
- `=PSYCHRO.SI32_T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO(volume, hum_ratio, pressure)`: SI, 32-bit float, C function `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_si_f32`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| volume | number | IP or SI, by the name | IP: Specific volume in ft3/lb. SI: Specific volume in m3/kg. | in the Meaning column |
| hum_ratio | number | IP or SI, by the name | IP: Humidity ratio in lb/lb, 0 or more. SI: Humidity ratio in kg/kg, 0 or more. | in the Meaning column |
| pressure | number | IP or SI, by the name | IP: Total pressure in psi, above 0. SI: Total pressure in Pa, above 0. | in the Meaning column |

**Result:** one number. The unit is in the help text of the function.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is outside its limits. | Use a value inside the limits. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** `=PSYCHRO.T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO(volume, hum_ratio, pressure)` with IP values in the argument cells. The results of three functions are in "Quick start".

**Method:** each Excel name calls the C function of the same row. See `docs/c-api.md`.

### `t_fahrenheit_from_t_rankine`

**In plain words:** Changes a temperature from degrees Rankine to degrees Fahrenheit. Use it to show an absolute IP temperature in a common scale.

**Call:**

- `=PSYCHRO.T_FAHRENHEIT_FROM_T_RANKINE(t_rankine)`: IP, C function `rm_psychro_t_fahrenheit_from_t_rankine_ip`
- `=PSYCHRO.IP32_T_FAHRENHEIT_FROM_T_RANKINE(t_rankine)`: IP, 32-bit float, C function `rm_psychro_t_fahrenheit_from_t_rankine_ip_f32`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_rankine | number | IP or SI, by the name | IP: Temperature in degR. SI: Temperature in degR. | in the Meaning column |

**Result:** one number. The unit is in the help text of the function.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is outside its limits. | Use a value inside the limits. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** `=PSYCHRO.T_FAHRENHEIT_FROM_T_RANKINE(t_rankine)` with IP values in the argument cells. The results of three functions are in "Quick start".

**Method:** each Excel name calls the C function of the same row. See `docs/c-api.md`.

### `t_rankine_from_t_fahrenheit`

**In plain words:** Changes a temperature from degrees Fahrenheit to degrees Rankine. Use it for work in inch-pound (IP) units.

**Call:**

- `=PSYCHRO.T_RANKINE_FROM_T_FAHRENHEIT(t_fahrenheit)`: IP, C function `rm_psychro_t_rankine_from_t_fahrenheit_ip`
- `=PSYCHRO.IP32_T_RANKINE_FROM_T_FAHRENHEIT(t_fahrenheit)`: IP, 32-bit float, C function `rm_psychro_t_rankine_from_t_fahrenheit_ip_f32`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_fahrenheit | number | IP or SI, by the name | IP: Temperature in degF. SI: Temperature in degF. | in the Meaning column |

**Result:** one number. The unit is in the help text of the function.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is outside its limits. | Use a value inside the limits. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** `=PSYCHRO.T_RANKINE_FROM_T_FAHRENHEIT(t_fahrenheit)` with IP values in the argument cells. The results of three functions are in "Quick start".

**Method:** each Excel name calls the C function of the same row. See `docs/c-api.md`.

### `t_wet_bulb_from_hum_ratio`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know how much water the air holds by mass. Use it when your data is a humidity ratio.

**Call:**

- `=PSYCHRO.T_WET_BULB_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`: IP, C function `rm_psychro_t_wet_bulb_from_hum_ratio_ip`
- `=PSYCHRO.SI_T_WET_BULB_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`: SI, C function `rm_psychro_t_wet_bulb_from_hum_ratio_si`
- `=PSYCHRO.IP32_T_WET_BULB_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`: IP, 32-bit float, C function `rm_psychro_t_wet_bulb_from_hum_ratio_ip_f32`
- `=PSYCHRO.SI32_T_WET_BULB_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)`: SI, 32-bit float, C function `rm_psychro_t_wet_bulb_from_hum_ratio_si_f32`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP or SI, by the name | IP: Dry-bulb temperature in degF, -148 to 392. SI: Dry-bulb temperature in degC, -100 to 200. | in the Meaning column |
| hum_ratio | number | IP or SI, by the name | IP: Humidity ratio in lb/lb, 0 or more. SI: Humidity ratio in kg/kg, 0 or more. | in the Meaning column |
| pressure | number | IP or SI, by the name | IP: Total pressure in psi, above 0. SI: Total pressure in Pa, above 0. | in the Meaning column |

**Result:** one number. The unit is in the help text of the function.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is outside its limits. | Use a value inside the limits. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** `=PSYCHRO.T_WET_BULB_FROM_HUM_RATIO(t_dry_bulb, hum_ratio, pressure)` with IP values in the argument cells. The results of three functions are in "Quick start".

**Method:** each Excel name calls the C function of the same row. See `docs/c-api.md`.

### `t_wet_bulb_from_rel_hum`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know the temperature, the relative humidity and the pressure. Use it for cooling and heat-stress work.

**Call:**

- `=PSYCHRO.T_WET_BULB_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`: IP, C function `rm_psychro_t_wet_bulb_from_rel_hum_ip`
- `=PSYCHRO.SI_T_WET_BULB_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`: SI, C function `rm_psychro_t_wet_bulb_from_rel_hum_si`
- `=PSYCHRO.IP32_T_WET_BULB_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`: IP, 32-bit float, C function `rm_psychro_t_wet_bulb_from_rel_hum_ip_f32`
- `=PSYCHRO.SI32_T_WET_BULB_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)`: SI, 32-bit float, C function `rm_psychro_t_wet_bulb_from_rel_hum_si_f32`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP or SI, by the name | IP: Dry-bulb temperature in degF, -148 to 392. SI: Dry-bulb temperature in degC, -100 to 200. | in the Meaning column |
| rel_hum | number | IP or SI, by the name | IP: Relative humidity fraction, 0 to 1. SI: Relative humidity fraction, 0 to 1. | in the Meaning column |
| pressure | number | IP or SI, by the name | IP: Total pressure in psi, above 0. SI: Total pressure in Pa, above 0. | in the Meaning column |

**Result:** one number. The unit is in the help text of the function.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is outside its limits. | Use a value inside the limits. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** `=PSYCHRO.T_WET_BULB_FROM_REL_HUM(t_dry_bulb, rel_hum, pressure)` with IP values in the argument cells. The results of three functions are in "Quick start".

**Method:** each Excel name calls the C function of the same row. See `docs/c-api.md`.

### `t_wet_bulb_from_t_dew_point`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know the dew point. Use it when a dew-point sensor is your source.

**Call:**

- `=PSYCHRO.T_WET_BULB_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)`: IP, C function `rm_psychro_t_wet_bulb_from_t_dew_point_ip`
- `=PSYCHRO.SI_T_WET_BULB_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)`: SI, C function `rm_psychro_t_wet_bulb_from_t_dew_point_si`
- `=PSYCHRO.IP32_T_WET_BULB_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)`: IP, 32-bit float, C function `rm_psychro_t_wet_bulb_from_t_dew_point_ip_f32`
- `=PSYCHRO.SI32_T_WET_BULB_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)`: SI, 32-bit float, C function `rm_psychro_t_wet_bulb_from_t_dew_point_si_f32`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP or SI, by the name | IP: Dry-bulb temperature in degF, -148 to 392. SI: Dry-bulb temperature in degC, -100 to 200. | in the Meaning column |
| t_dew_point | number | IP or SI, by the name | IP: Dew-point temperature in degF, at most the dry bulb. SI: Dew-point temperature in degC, at most the dry bulb. | in the Meaning column |
| pressure | number | IP or SI, by the name | IP: Total pressure in psi, above 0. SI: Total pressure in Pa, above 0. | in the Meaning column |

**Result:** one number. The unit is in the help text of the function.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is outside its limits. | Use a value inside the limits. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** `=PSYCHRO.T_WET_BULB_FROM_T_DEW_POINT(t_dry_bulb, t_dew_point, pressure)` with IP values in the argument cells. The results of three functions are in "Quick start".

**Method:** each Excel name calls the C function of the same row. See `docs/c-api.md`.

### `vap_pres_from_hum_ratio`

**In plain words:** Tells you the vapour pressure of the air when you know the humidity ratio and the air pressure. Use it to move from a mass view to a pressure view of the water.

**Call:**

- `=PSYCHRO.VAP_PRES_FROM_HUM_RATIO(hum_ratio, pressure)`: IP, C function `rm_psychro_vap_pres_from_hum_ratio_ip`
- `=PSYCHRO.SI_VAP_PRES_FROM_HUM_RATIO(hum_ratio, pressure)`: SI, C function `rm_psychro_vap_pres_from_hum_ratio_si`
- `=PSYCHRO.IP32_VAP_PRES_FROM_HUM_RATIO(hum_ratio, pressure)`: IP, 32-bit float, C function `rm_psychro_vap_pres_from_hum_ratio_ip_f32`
- `=PSYCHRO.SI32_VAP_PRES_FROM_HUM_RATIO(hum_ratio, pressure)`: SI, 32-bit float, C function `rm_psychro_vap_pres_from_hum_ratio_si_f32`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| hum_ratio | number | IP or SI, by the name | IP: Humidity ratio in lb/lb, 0 or more. SI: Humidity ratio in kg/kg, 0 or more. | in the Meaning column |
| pressure | number | IP or SI, by the name | IP: Total pressure in psi, above 0. SI: Total pressure in Pa, above 0. | in the Meaning column |

**Result:** one number. The unit is in the help text of the function.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is outside its limits. | Use a value inside the limits. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** `=PSYCHRO.VAP_PRES_FROM_HUM_RATIO(hum_ratio, pressure)` with IP values in the argument cells. The results of three functions are in "Quick start".

**Method:** each Excel name calls the C function of the same row. See `docs/c-api.md`.

### `vap_pres_from_rel_hum`

**In plain words:** Tells you how much water vapour the air holds, as a pressure, when you know the temperature and the relative humidity. Use it when a sensor gives relative humidity.

**Call:**

- `=PSYCHRO.VAP_PRES_FROM_REL_HUM(t_dry_bulb, rel_hum)`: IP, C function `rm_psychro_vap_pres_from_rel_hum_ip`
- `=PSYCHRO.SI_VAP_PRES_FROM_REL_HUM(t_dry_bulb, rel_hum)`: SI, C function `rm_psychro_vap_pres_from_rel_hum_si`
- `=PSYCHRO.IP32_VAP_PRES_FROM_REL_HUM(t_dry_bulb, rel_hum)`: IP, 32-bit float, C function `rm_psychro_vap_pres_from_rel_hum_ip_f32`
- `=PSYCHRO.SI32_VAP_PRES_FROM_REL_HUM(t_dry_bulb, rel_hum)`: SI, 32-bit float, C function `rm_psychro_vap_pres_from_rel_hum_si_f32`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP or SI, by the name | IP: Dry-bulb temperature in degF, -148 to 392. SI: Dry-bulb temperature in degC, -100 to 200. | in the Meaning column |
| rel_hum | number | IP or SI, by the name | IP: Relative humidity fraction, 0 to 1. SI: Relative humidity fraction, 0 to 1. | in the Meaning column |

**Result:** one number. The unit is in the help text of the function.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is outside its limits. | Use a value inside the limits. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** `=PSYCHRO.VAP_PRES_FROM_REL_HUM(t_dry_bulb, rel_hum)` with IP values in the argument cells. The results of three functions are in "Quick start".

**Method:** each Excel name calls the C function of the same row. See `docs/c-api.md`.

### `vap_pres_from_t_dew_point`

**In plain words:** Tells you how much water vapour the air holds when you know its dew point. Use it when a dew-point sensor is your source.

**Call:**

- `=PSYCHRO.VAP_PRES_FROM_T_DEW_POINT(t_dew_point)`: IP, C function `rm_psychro_vap_pres_from_t_dew_point_ip`
- `=PSYCHRO.SI_VAP_PRES_FROM_T_DEW_POINT(t_dew_point)`: SI, C function `rm_psychro_vap_pres_from_t_dew_point_si`
- `=PSYCHRO.IP32_VAP_PRES_FROM_T_DEW_POINT(t_dew_point)`: IP, 32-bit float, C function `rm_psychro_vap_pres_from_t_dew_point_ip_f32`
- `=PSYCHRO.SI32_VAP_PRES_FROM_T_DEW_POINT(t_dew_point)`: SI, 32-bit float, C function `rm_psychro_vap_pres_from_t_dew_point_si_f32`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dew_point | number | IP or SI, by the name | IP: Dew-point temperature in degF, -148 to 392. SI: Dew-point temperature in degC, -100 to 200. | in the Meaning column |

**Result:** one number. The unit is in the help text of the function.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is outside its limits. | Use a value inside the limits. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** `=PSYCHRO.VAP_PRES_FROM_T_DEW_POINT(t_dew_point)` with IP values in the argument cells. The results of three functions are in "Quick start".

**Method:** each Excel name calls the C function of the same row. See `docs/c-api.md`.

### `vapor_pressure_deficit`

**In plain words:** Tells you how much more water vapour the air could still take. Use it for plants, drying and other work where dryness of the air matters.

**Call:**

- `=PSYCHRO.VAPOR_PRESSURE_DEFICIT(t_dry_bulb, hum_ratio, pressure)`: IP, C function `rm_psychro_vapor_pressure_deficit_ip`
- `=PSYCHRO.SI_VAPOR_PRESSURE_DEFICIT(t_dry_bulb, hum_ratio, pressure)`: SI, C function `rm_psychro_vapor_pressure_deficit_si`
- `=PSYCHRO.IP32_VAPOR_PRESSURE_DEFICIT(t_dry_bulb, hum_ratio, pressure)`: IP, 32-bit float, C function `rm_psychro_vapor_pressure_deficit_ip_f32`
- `=PSYCHRO.SI32_VAPOR_PRESSURE_DEFICIT(t_dry_bulb, hum_ratio, pressure)`: SI, 32-bit float, C function `rm_psychro_vapor_pressure_deficit_si_f32`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_dry_bulb | number | IP or SI, by the name | IP: Dry-bulb temperature in degF, -148 to 392. SI: Dry-bulb temperature in degC, -100 to 200. | in the Meaning column |
| hum_ratio | number | IP or SI, by the name | IP: Humidity ratio in lb/lb, 0 or more. SI: Humidity ratio in kg/kg, 0 or more. | in the Meaning column |
| pressure | number | IP or SI, by the name | IP: Total pressure in psi, above 0. SI: Total pressure in Pa, above 0. | in the Meaning column |

**Result:** one number. The unit is in the help text of the function.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is outside its limits. | Use a value inside the limits. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** `=PSYCHRO.VAPOR_PRESSURE_DEFICIT(t_dry_bulb, hum_ratio, pressure)` with IP values in the argument cells. The results of three functions are in "Quick start".

**Method:** each Excel name calls the C function of the same row. See `docs/c-api.md`.

### `t_celsius_from_t_kelvin`

**In plain words:** Changes a temperature from kelvin to degrees Celsius. Use it to show an absolute temperature in a common scale.

**Call:**

- `=PSYCHRO.SI_T_CELSIUS_FROM_T_KELVIN(t_kelvin)`: SI, C function `rm_psychro_t_celsius_from_t_kelvin_si`
- `=PSYCHRO.SI32_T_CELSIUS_FROM_T_KELVIN(t_kelvin)`: SI, 32-bit float, C function `rm_psychro_t_celsius_from_t_kelvin_si_f32`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_kelvin | number | IP or SI, by the name | IP: Temperature in K. SI: Temperature in K. | in the Meaning column |

**Result:** one number. The unit is in the help text of the function.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is outside its limits. | Use a value inside the limits. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** `=PSYCHRO.SI_T_CELSIUS_FROM_T_KELVIN(t_kelvin)` with IP values in the argument cells. The results of three functions are in "Quick start".

**Method:** each Excel name calls the C function of the same row. See `docs/c-api.md`.

### `t_kelvin_from_t_celsius`

**In plain words:** Changes a temperature from degrees Celsius to kelvin. Use it when a formula needs absolute temperature.

**Call:**

- `=PSYCHRO.SI_T_KELVIN_FROM_T_CELSIUS(t_celsius)`: SI, C function `rm_psychro_t_kelvin_from_t_celsius_si`
- `=PSYCHRO.SI32_T_KELVIN_FROM_T_CELSIUS(t_celsius)`: SI, 32-bit float, C function `rm_psychro_t_kelvin_from_t_celsius_si_f32`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_celsius | number | IP or SI, by the name | IP: Temperature in degC. SI: Temperature in degC. | in the Meaning column |

**Result:** one number. The unit is in the help text of the function.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is outside its limits. | Use a value inside the limits. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** `=PSYCHRO.SI_T_KELVIN_FROM_T_CELSIUS(t_celsius)` with IP values in the argument cells. The results of three functions are in "Quick start".

**Method:** each Excel name calls the C function of the same row. See `docs/c-api.md`.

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
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-psychro/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-psychro/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
