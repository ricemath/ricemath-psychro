# Excel XLL add-in for psychro

**Languages:** [Rust](https://github.com/ricemath/ricemath-psychro/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-psychro/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-psychro/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-psychro/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-psychro/blob/main/docs/c-api.md) | [Ada](https://github.com/ricemath/ricemath-psychro/blob/main/docs/ada.md) | [Excel](https://github.com/ricemath/ricemath-psychro/blob/main/docs/excel.md) | [R](https://github.com/ricemath/ricemath-psychro/blob/main/r/README.md) | [COBOL](https://github.com/ricemath/ricemath-psychro/blob/main/cobol/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-psychro/blob/main/csharp/README.md) | [Perl](https://github.com/ricemath/ricemath-psychro/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-psychro/blob/main/java/README.md) | [Fortran](https://github.com/ricemath/ricemath-psychro/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-psychro/blob/main/docs/matlab.md) | [Kotlin](https://github.com/ricemath/ricemath-psychro/blob/main/kotlin/README.md) | [PHP](https://github.com/ricemath/ricemath-psychro/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-psychro/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-psychro/blob/main/vb/README.md)

The XLL is a Windows desktop add-in for 64-bit Excel. It gives 204 plain worksheet functions and 186 functions with uncertainty named `PSYCHRO.<ID>`. Each function calls the C library of this repository. You give temperatures, pressures and humidity values, and the cell shows the air property. The XLL runs inside Excel and needs no web server; both this add-in and the Office.js add-in (`docs/excel.md`) offer air-process functions.

The XLL is not signed and it is not published. You build it from this repository.

## Install

Do these steps by hand on the Windows computer that runs Excel.

1. Build the file `target/xll/ricemath_psychro.xll` (see "Build" in the technical notes).
2. Copy the file to a trusted folder, for example a folder you own that no other user can write to.
3. The XLL is never code-signed. Windows marks a downloaded file as blocked. Unblock it: right-click the file, choose **Properties**, tick **Unblock**, and choose **OK**.
4. In Excel, choose **File > Options > Add-ins**. In the list **Manage**, choose **Excel Add-ins** and choose **Go**. Choose **Browse**, select the XLL, and choose **OK**.
5. Windows SmartScreen or Excel can show a warning that the add-in is not signed. This is normal for an unsigned add-in. Continue only if you built the file yourself or you trust its source.

The build has no signing step and no certificate placeholder.

Use only one of the two add-ins. The XLL and the Office.js add-in use the same names `PSYCHRO.<ID>`. If you load both, the names clash. Use the Office.js add-in for Excel on the web or on Mac. Use the XLL for Windows desktop Excel, where it is faster on large sheets.

## Quick start

Enter one formula in each cell. The first formula gives a number. The second formula gives an error.

```excel
=PSYCHRO.SAT_VAP_PRES(77)
=PSYCHRO.SAT_VAP_PRES(-1E30)
```

The harness runs these calls and two more calls. It prints the lines below with 12 significant digits. The last line is an error case.

<!-- expected output of the XLL harness example -->
```text
PSYCHRO.SAT_VAP_PRES(77) = 0.459655793986
PSYCHRO.SI_HUM_RATIO_FROM_REL_HUM(25, 0.5, 101325) = 0.00988104369075
PSYCHRO.IP32_DRY_AIR_ENTHALPY(77) = 18.4799995422
PSYCHRO.SAT_VAP_PRES(-1e+30) = #NUM!
```

`#NUM!` means that the input is outside the limits of the function (see "Errors").

## Functions

There are 204 plain scalar and bundle functions. The core psychrometric names have a prefix that gives the unit system and number type; the twelve comfort functions below use explicit units:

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

**Result:** A row of seven numbers, in the order below. Let Excel place the row in seven empty cells.

| Name | Unit | Meaning |
|---|---|---|
| hum_ratio | kg/kg (SI); lb/lb (IP) | Humidity ratio, mass of water per mass of dry air |
| t_wet_bulb | degC (SI); degF (IP) | Wet-bulb temperature |
| t_dew_point | degC (SI); degF (IP) | Dew-point temperature |
| vap_pres | Pa (SI); psi (IP) | Partial pressure of water vapour in moist air |
| moist_air_enthalpy | J/kg (SI); Btu/lb (IP) | Enthalpy of moist air per mass of dry air |
| moist_air_volume | m3/kg (SI); ft3/lb (IP) | Specific volume of moist air per mass of dry air |
| degree_of_saturation | 1 (SI); 1 (IP) | Degree of saturation, humidity ratio over saturated humidity ratio |

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is NaN (not a number) or infinite. | Pass finite numbers. |
| `#NUM!` | An input is outside its range, or the dew point of the state is below -100. | Pass a value inside the allowed range. |
| `#NUM!` | The vapour pressure is not below `pressure`. | Pass inputs that agree with each other. |
| `#NUM!` | The search for the answer does not reach its aim. | The search always ends, so this error is very rare. This is very rare. Change the inputs a little. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** Enter this formula in an empty cell. The result below uses 9 significant digits.

```text
=PSYCHRO.SI_CALC_FROM_REL_HUM(25.0, 0.5, 101325.0)
hum_ratio = 0.00988104369
t_wet_bulb = 17.8893423
t_dew_point = 13.8639733
vap_pres = 1584.60824
moist_air_enthalpy = 50321.9588
moist_air_volume = 0.858043264
degree_of_saturation = 0.492056336
```

**Method:** It calls the single functions in order and collects the results in one state.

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

**Result:** A row of seven numbers, in the order below. Let Excel place the row in seven empty cells.

| Name | Unit | Meaning |
|---|---|---|
| hum_ratio | kg/kg (SI); lb/lb (IP) | Humidity ratio, mass of water per mass of dry air |
| t_wet_bulb | degC (SI); degF (IP) | Wet-bulb temperature |
| rel_hum | 1 (SI); 1 (IP) | Relative humidity, fraction |
| vap_pres | Pa (SI); psi (IP) | Partial pressure of water vapour in moist air |
| moist_air_enthalpy | J/kg (SI); Btu/lb (IP) | Enthalpy of moist air per mass of dry air |
| moist_air_volume | m3/kg (SI); ft3/lb (IP) | Specific volume of moist air per mass of dry air |
| degree_of_saturation | 1 (SI); 1 (IP) | Degree of saturation, humidity ratio over saturated humidity ratio |

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is NaN (not a number) or infinite. | Pass finite numbers. |
| `#NUM!` | A temperature is outside -100 to 200, or `pressure` is 0 or below. | Pass a value inside the allowed range. |
| `#NUM!` | `t_dew_point` is above `t_dry_bulb`, or the saturation pressure at the dew point is not below `pressure`. | Pass inputs that agree with each other. |
| `#NUM!` | The search for the answer does not reach its aim. | The search always ends, so this error is very rare. This is very rare. Change the inputs a little. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** Enter this formula in an empty cell. The result below uses 9 significant digits.

```text
=PSYCHRO.SI_CALC_FROM_T_DEW_POINT(25.0, 14.0, 101325.0)
hum_ratio = 0.00997012813
t_wet_bulb = 17.9615192
rel_hum = 0.504436722
vap_pres = 1598.66917
moist_air_enthalpy = 50548.9014
moist_air_volume = 0.858164244
degree_of_saturation = 0.496492564
```

**Method:** It calls the single functions in order and collects the results in one state.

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

**Result:** A row of seven numbers, in the order below. Let Excel place the row in seven empty cells.

| Name | Unit | Meaning |
|---|---|---|
| hum_ratio | kg/kg (SI); lb/lb (IP) | Humidity ratio, mass of water per mass of dry air |
| t_dew_point | degC (SI); degF (IP) | Dew-point temperature |
| rel_hum | 1 (SI); 1 (IP) | Relative humidity, fraction |
| vap_pres | Pa (SI); psi (IP) | Partial pressure of water vapour in moist air |
| moist_air_enthalpy | J/kg (SI); Btu/lb (IP) | Enthalpy of moist air per mass of dry air |
| moist_air_volume | m3/kg (SI); ft3/lb (IP) | Specific volume of moist air per mass of dry air |
| degree_of_saturation | 1 (SI); 1 (IP) | Degree of saturation, humidity ratio over saturated humidity ratio |

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is NaN (not a number) or infinite. | Pass finite numbers. |
| `#NUM!` | A temperature is outside -100 to 200, `pressure` is 0 or below, or the dew point of the state is below -100. | Pass a value inside the allowed range. |
| `#NUM!` | `t_wet_bulb` is above `t_dry_bulb`, or a saturation or vapour pressure is not below `pressure`. | Pass inputs that agree with each other. |
| `#NUM!` | The search for the answer does not reach its aim. | The search always ends, so this error is very rare. This is very rare. Change the inputs a little. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** Enter this formula in an empty cell. The result below uses 9 significant digits.

```text
=PSYCHRO.SI_CALC_FROM_T_WET_BULB(25.0, 18.0, 101325.0)
hum_ratio = 0.01001773
t_dew_point = 14.0722392
rel_hum = 0.506806953
vap_pres = 1606.18094
moist_air_enthalpy = 50670.1672
moist_air_volume = 0.858228889
degree_of_saturation = 0.498863044
```

**Method:** It calls the single functions in order and collects the results in one state.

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

**Result:** One number.

| Name | Unit | Meaning |
|---|---|---|
| degree_of_saturation | 1 (SI); 1 (IP) | Degree of saturation, humidity ratio over saturated humidity ratio |

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is NaN (not a number) or infinite. | Pass finite numbers. |
| `#NUM!` | `t_dry_bulb` is outside -100 to 200, `hum_ratio` is negative, `pressure` is 0 or below, or the result overflows. | Pass a value inside the allowed range. |
| `#NUM!` | The saturation pressure at `t_dry_bulb` is not below `pressure`. | Pass inputs that agree with each other. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** Enter this formula in an empty cell. The result below uses 9 significant digits.

```text
=PSYCHRO.SI_DEGREE_OF_SATURATION(25.0, 0.01, 101325.0)
degree_of_saturation = 0.497980124
```

**Method:** It divides the humidity ratio by the saturated humidity ratio.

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

**Result:** One number.

| Name | Unit | Meaning |
|---|---|---|
| dry_air_density | kg/m3 (SI); lb/ft3 (IP) | Density of dry air |

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is NaN (not a number) or infinite. | Pass finite numbers. |
| `#NUM!` | `pressure` is 0 or below, `t_dry_bulb` is at or below -273.15, or the result overflows. | Pass a value inside the allowed range. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** Enter this formula in an empty cell. The result below uses 9 significant digits.

```text
=PSYCHRO.SI_DRY_AIR_DENSITY(25.0, 101325.0)
dry_air_density = 1.18395815
```

**Method:** It applies the ideal gas law to dry air.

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

**Result:** One number.

| Name | Unit | Meaning |
|---|---|---|
| dry_air_enthalpy | J/kg (SI); Btu/lb (IP) | Enthalpy of dry air |

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is NaN (not a number) or infinite. | Pass finite numbers. |
| `#NUM!` | The result overflows. | Pass a value inside the allowed range. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** Enter this formula in an empty cell. The result below uses 9 significant digits.

```text
=PSYCHRO.SI_DRY_AIR_ENTHALPY(25.0)
dry_air_enthalpy = 25150
```

**Method:** It multiplies the specific heat of dry air by the temperature.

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

**Result:** One number.

| Name | Unit | Meaning |
|---|---|---|
| dry_air_volume | m3/kg (SI); ft3/lb (IP) | Specific volume of dry air |

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is NaN (not a number) or infinite. | Pass finite numbers. |
| `#NUM!` | `pressure` is 0 or below, `t_dry_bulb` is at or below -273.15, or the result overflows. | Pass a value inside the allowed range. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** Enter this formula in an empty cell. The result below uses 9 significant digits.

```text
=PSYCHRO.SI_DRY_AIR_VOLUME(25.0, 101325.0)
dry_air_volume = 0.844624449
```

**Method:** It applies the ideal gas law to dry air.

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

**Result:** One number.

| Name | Unit | Meaning |
|---|---|---|
| hum_ratio | kg/kg (SI); lb/lb (IP) | Humidity ratio, mass of water per mass of dry air |

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is NaN (not a number) or infinite. | Pass finite numbers. |
| `#NUM!` | `t_dry_bulb` is so low (below about -1344) that the latent term is not positive, or the result overflows. | Pass a value inside the allowed range. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** Enter this formula in an empty cell. The result below uses 9 significant digits.

```text
=PSYCHRO.SI_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB(50000.0, 25.0)
hum_ratio = 0.00975466143
```

**Method:** It solves the enthalpy equation for the humidity ratio.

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

**Result:** One number.

| Name | Unit | Meaning |
|---|---|---|
| hum_ratio | kg/kg (SI); lb/lb (IP) | Humidity ratio, mass of water per mass of dry air |

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is NaN (not a number) or infinite. | Pass finite numbers. |
| `#NUM!` | An input is outside its allowed range. | Pass a value inside the allowed range. |
| `#NUM!` | The vapour pressure is not below `pressure`. | Pass inputs that agree with each other. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** Enter this formula in an empty cell. The result below uses 9 significant digits.

```text
=PSYCHRO.SI_HUM_RATIO_FROM_REL_HUM(25.0, 0.5, 101325.0)
hum_ratio = 0.00988104369
```

**Method:** It finds the vapour pressure from the relative humidity, then converts it to a humidity ratio.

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

**Result:** One number.

| Name | Unit | Meaning |
|---|---|---|
| hum_ratio | kg/kg (SI); lb/lb (IP) | Humidity ratio, mass of water per mass of dry air |

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is NaN (not a number) or infinite. | Pass finite numbers. |
| `#NUM!` | `specific_hum` is below 0, or is 1 or above. | Pass a value inside the allowed range. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** Enter this formula in an empty cell. The result below uses 9 significant digits.

```text
=PSYCHRO.SI_HUM_RATIO_FROM_SPECIFIC_HUM(0.01)
hum_ratio = 0.0101010101
```

**Method:** It divides the specific humidity by one minus the specific humidity.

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

**Result:** One number.

| Name | Unit | Meaning |
|---|---|---|
| hum_ratio | kg/kg (SI); lb/lb (IP) | Humidity ratio, mass of water per mass of dry air |

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is NaN (not a number) or infinite. | Pass finite numbers. |
| `#NUM!` | `t_dew_point` is outside -100 to 200 or `pressure` is 0 or below. | Pass a value inside the allowed range. |
| `#NUM!` | The saturation pressure at the dew point is not below `pressure`. | Pass inputs that agree with each other. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** Enter this formula in an empty cell. The result below uses 9 significant digits.

```text
=PSYCHRO.SI_HUM_RATIO_FROM_T_DEW_POINT(14.0, 101325.0)
hum_ratio = 0.00997012813
```

**Method:** It takes the saturation pressure at the dew point, then converts it to a humidity ratio.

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

**Result:** One number.

| Name | Unit | Meaning |
|---|---|---|
| hum_ratio | kg/kg (SI); lb/lb (IP) | Humidity ratio, mass of water per mass of dry air |

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is NaN (not a number) or infinite. | Pass finite numbers. |
| `#NUM!` | `t_wet_bulb` is outside -100 to 200, `pressure` is 0 or below, or an extreme `t_dry_bulb` makes the equation undefined. | Pass a value inside the allowed range. |
| `#NUM!` | `t_wet_bulb` is above `t_dry_bulb`, or the saturation pressure at the wet bulb is not below `pressure`. | Pass inputs that agree with each other. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** Enter this formula in an empty cell. The result below uses 9 significant digits.

```text
=PSYCHRO.SI_HUM_RATIO_FROM_T_WET_BULB(25.0, 18.0, 101325.0)
hum_ratio = 0.01001773
```

**Method:** It applies the published wet-bulb equation to the saturated humidity ratio at the wet bulb.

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

**Result:** One number.

| Name | Unit | Meaning |
|---|---|---|
| hum_ratio | kg/kg (SI); lb/lb (IP) | Humidity ratio, mass of water per mass of dry air |

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is NaN (not a number) or infinite. | Pass finite numbers. |
| `#NUM!` | `vap_pres` is negative, `pressure` is 0 or below, or the result overflows. | Pass a value inside the allowed range. |
| `#NUM!` | `vap_pres` is not below `pressure`. | Pass inputs that agree with each other. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** Enter this formula in an empty cell. The result below uses 9 significant digits.

```text
=PSYCHRO.SI_HUM_RATIO_FROM_VAP_PRES(1600.0, 101325.0)
hum_ratio = 0.00997856104
```

**Method:** It uses the ratio of the molar masses of water and dry air.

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

**Result:** One number.

| Name | Unit | Meaning |
|---|---|---|
| moist_air_density | kg/m3 (SI); lb/ft3 (IP) | Density of moist air (mass of dry air plus water per volume) |

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is NaN (not a number) or infinite. | Pass finite numbers. |
| `#NUM!` | `hum_ratio` is negative, `pressure` is 0 or below, `t_dry_bulb` is at or below -273.15, or the result overflows. | Pass a value inside the allowed range. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** Enter this formula in an empty cell. The result below uses 9 significant digits.

```text
=PSYCHRO.SI_MOIST_AIR_DENSITY(25.0, 0.01, 101325.0)
moist_air_density = 1.17687525
```

**Method:** It divides the mass of dry air plus water by the volume of the moist air.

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

**Result:** One number.

| Name | Unit | Meaning |
|---|---|---|
| moist_air_enthalpy | J/kg (SI); Btu/lb (IP) | Enthalpy of moist air per mass of dry air |

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is NaN (not a number) or infinite. | Pass finite numbers. |
| `#NUM!` | `hum_ratio` is negative or the result overflows. | Pass a value inside the allowed range. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** Enter this formula in an empty cell. The result below uses 9 significant digits.

```text
=PSYCHRO.SI_MOIST_AIR_ENTHALPY(25.0, 0.01)
moist_air_enthalpy = 50625
```

**Method:** It adds the heat of the dry air and the heat of the water vapour.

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

**Result:** One number.

| Name | Unit | Meaning |
|---|---|---|
| moist_air_volume | m3/kg (SI); ft3/lb (IP) | Specific volume of moist air per mass of dry air |

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is NaN (not a number) or infinite. | Pass finite numbers. |
| `#NUM!` | `hum_ratio` is negative, `pressure` is 0 or below, `t_dry_bulb` is at or below absolute zero, or the result overflows. | Pass a value inside the allowed range. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** Enter this formula in an empty cell. The result below uses 9 significant digits.

```text
=PSYCHRO.SI_MOIST_AIR_VOLUME(25.0, 0.01, 101325.0)
moist_air_volume = 0.858204811
```

**Method:** It applies the ideal gas law to the mix of dry air and water vapour.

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

**Result:** One number.

| Name | Unit | Meaning |
|---|---|---|
| rel_hum | 1 (SI); 1 (IP) | Relative humidity, fraction |

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is NaN (not a number) or infinite. | Pass finite numbers. |
| `#NUM!` | `hum_ratio` is negative, `pressure` is 0 or below, `t_dry_bulb` is outside -100 to 200, or the result overflows. | Pass a value inside the allowed range. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** Enter this formula in an empty cell. The result below uses 9 significant digits.

```text
=PSYCHRO.SI_REL_HUM_FROM_HUM_RATIO(25.0, 0.01, 101325.0)
rel_hum = 0.505924168
```

**Method:** It converts the humidity ratio to a vapour pressure, then divides by the saturation pressure.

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

**Result:** One number.

| Name | Unit | Meaning |
|---|---|---|
| rel_hum | 1 (SI); 1 (IP) | Relative humidity, fraction |

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is NaN (not a number) or infinite. | Pass finite numbers. |
| `#NUM!` | A temperature is outside -100 to 200. | Pass a value inside the allowed range. |
| `#NUM!` | `t_dew_point` is above `t_dry_bulb`. | Pass inputs that agree with each other. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** Enter this formula in an empty cell. The result below uses 9 significant digits.

```text
=PSYCHRO.SI_REL_HUM_FROM_T_DEW_POINT(25.0, 14.0)
rel_hum = 0.504436722
```

**Method:** It divides the saturation pressure at the dew point by the saturation pressure at the dry bulb.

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

**Result:** One number.

| Name | Unit | Meaning |
|---|---|---|
| rel_hum | 1 (SI); 1 (IP) | Relative humidity, fraction |

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is NaN (not a number) or infinite. | Pass finite numbers. |
| `#NUM!` | A temperature is outside -100 to 200 or `pressure` is 0 or below. | Pass a value inside the allowed range. |
| `#NUM!` | `t_wet_bulb` is above `t_dry_bulb`, or the saturation pressure at the wet bulb is not below `pressure`. | Pass inputs that agree with each other. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** Enter this formula in an empty cell. The result below uses 9 significant digits.

```text
=PSYCHRO.SI_REL_HUM_FROM_T_WET_BULB(25.0, 18.0, 101325.0)
rel_hum = 0.506806953
```

**Method:** It finds the humidity ratio from the wet bulb, then the relative humidity from that ratio.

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

**Result:** One number.

| Name | Unit | Meaning |
|---|---|---|
| rel_hum | 1 (SI); 1 (IP) | Relative humidity, fraction |

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is NaN (not a number) or infinite. | Pass finite numbers. |
| `#NUM!` | `vap_pres` is negative, `t_dry_bulb` is outside -100 to 200, or the result overflows. | Pass a value inside the allowed range. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** Enter this formula in an empty cell. The result below uses 9 significant digits.

```text
=PSYCHRO.SI_REL_HUM_FROM_VAP_PRES(25.0, 1600.0)
rel_hum = 0.504856647
```

**Method:** It divides the vapour pressure by the saturation pressure.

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

**Result:** One number.

| Name | Unit | Meaning |
|---|---|---|
| sat_air_enthalpy | J/kg (SI); Btu/lb (IP) | Enthalpy of saturated air per mass of dry air |

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is NaN (not a number) or infinite. | Pass finite numbers. |
| `#NUM!` | An input is outside its allowed range. | Pass a value inside the allowed range. |
| `#NUM!` | The saturation pressure is not below `pressure`. | Pass inputs that agree with each other. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** Enter this formula in an empty cell. The result below uses 9 significant digits.

```text
=PSYCHRO.SI_SAT_AIR_ENTHALPY(25.0, 101325.0)
sat_air_enthalpy = 76306.6602
```

**Method:** It finds the saturated humidity ratio, then the moist-air enthalpy at that ratio.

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

**Result:** One number.

| Name | Unit | Meaning |
|---|---|---|
| sat_hum_ratio | kg/kg (SI); lb/lb (IP) | Humidity ratio of saturated air |

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is NaN (not a number) or infinite. | Pass finite numbers. |
| `#NUM!` | An input is outside its allowed range. | Pass a value inside the allowed range. |
| `#NUM!` | The saturation pressure is not below `pressure`. | Pass inputs that agree with each other. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** Enter this formula in an empty cell. The result below uses 9 significant digits.

```text
=PSYCHRO.SI_SAT_HUM_RATIO(25.0, 101325.0)
sat_hum_ratio = 0.0200811227
```

**Method:** It converts the saturation vapour pressure to a humidity ratio.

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

**Result:** One number.

| Name | Unit | Meaning |
|---|---|---|
| sat_vap_pres | Pa (SI); psi (IP) | Saturation vapour pressure |

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is NaN (not a number) or infinite. | Pass finite numbers. |
| `#NUM!` | `t_dry_bulb` is outside -100 to 200. | Pass a value inside the allowed range. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** Enter this formula in an empty cell. The result below uses 9 significant digits.

```text
=PSYCHRO.SI_SAT_VAP_PRES(25.0)
sat_vap_pres = 3169.21647
```

**Method:** It evaluates the published saturation-pressure formulas, one for ice and one for liquid water.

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

**Result:** One number.

| Name | Unit | Meaning |
|---|---|---|
| sea_level_pressure | Pa (SI); psi (IP) | Pressure reduced to sea level |

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is NaN (not a number) or infinite. | Pass finite numbers. |
| `#NUM!` | The mean temperature of the air column, found from `t_dry_bulb` and `altitude`, is at or below absolute zero, or the result overflows. | Pass a value inside the allowed range. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** Enter this formula in an empty cell. The result below uses 9 significant digits.

```text
=PSYCHRO.SI_SEA_LEVEL_PRESSURE(90000.0, 1000.0, 25.0)
sea_level_pressure = 100802.314
```

**Method:** It applies the hypsometric formula with the mean temperature of the air column.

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

**Result:** One number.

| Name | Unit | Meaning |
|---|---|---|
| specific_hum | kg/kg (SI); lb/lb (IP) | Specific humidity, mass of water per mass of moist air |

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is NaN (not a number) or infinite. | Pass finite numbers. |
| `#NUM!` | `hum_ratio` is negative. | Pass a value inside the allowed range. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** Enter this formula in an empty cell. The result below uses 9 significant digits.

```text
=PSYCHRO.SI_SPECIFIC_HUM_FROM_HUM_RATIO(0.01)
specific_hum = 0.0099009901
```

**Method:** It divides the humidity ratio by one plus the humidity ratio.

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

**Result:** One number.

| Name | Unit | Meaning |
|---|---|---|
| standard_atm_pressure | Pa (SI); psi (IP) | Pressure of the standard atmosphere at the altitude |

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is NaN (not a number) or infinite. | Pass finite numbers. |
| `#NUM!` | `altitude` is so high that the base of the formula is negative, or the result overflows. | Pass a value inside the allowed range. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** Enter this formula in an empty cell. The result below uses 9 significant digits.

```text
=PSYCHRO.SI_STANDARD_ATM_PRESSURE(1000.0)
standard_atm_pressure = 89874.5194
```

**Method:** It applies the published standard-atmosphere formula for pressure.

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

**Result:** One number.

| Name | Unit | Meaning |
|---|---|---|
| standard_atm_temperature | degC (SI); degF (IP) | Temperature of the standard atmosphere at the altitude |

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is NaN (not a number) or infinite. | Pass finite numbers. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** Enter this formula in an empty cell. The result below uses 9 significant digits.

```text
=PSYCHRO.SI_STANDARD_ATM_TEMPERATURE(1000.0)
standard_atm_temperature = 8.5
```

**Method:** It applies the published standard-atmosphere formula for temperature.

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

**Result:** One number.

| Name | Unit | Meaning |
|---|---|---|
| station_pressure | Pa (SI); psi (IP) | Observed pressure at the station altitude |

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is NaN (not a number) or infinite. | Pass finite numbers. |
| `#NUM!` | The mean temperature of the air column, found from `t_dry_bulb` and `altitude`, is at or below absolute zero, or the result overflows. | Pass a value inside the allowed range. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** Enter this formula in an empty cell. The result below uses 9 significant digits.

```text
=PSYCHRO.SI_STATION_PRESSURE(101325.0, 1000.0, 25.0)
station_pressure = 90466.6733
```

**Method:** It applies the hypsometric formula with the mean temperature of the air column.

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

**Result:** One number.

| Name | Unit | Meaning |
|---|---|---|
| t_dew_point | degC (SI); degF (IP) | Dew-point temperature |

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is NaN (not a number) or infinite. | Pass finite numbers. |
| `#NUM!` | `hum_ratio` is negative, `pressure` is 0 or below, `t_dry_bulb` is outside -100 to 200, or the vapour pressure has no dew point in -100 to 200. | Pass a value inside the allowed range. |
| `#NUM!` | The search for the answer does not reach its aim. | The search always ends, so this error is very rare. This is very rare. Change the inputs a little. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** Enter this formula in an empty cell. The result below uses 9 significant digits.

```text
=PSYCHRO.SI_T_DEW_POINT_FROM_HUM_RATIO(25.0, 0.01, 101325.0)
t_dew_point = 14.0453687
```

**Method:** It converts the humidity ratio to a vapour pressure, then searches by bisection for the dew point.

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

**Result:** One number.

| Name | Unit | Meaning |
|---|---|---|
| t_dew_point | degC (SI); degF (IP) | Dew-point temperature |

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is NaN (not a number) or infinite. | Pass finite numbers. |
| `#NUM!` | `t_dry_bulb` or `rel_hum` is outside its range, or `rel_hum` gives a vapour pressure below saturation at -100 degC. | Pass a value inside the allowed range. |
| `#NUM!` | The search for the answer does not reach its aim. | The search always ends, so this error is very rare. This is very rare. Change the inputs a little. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** Enter this formula in an empty cell. The result below uses 9 significant digits.

```text
=PSYCHRO.SI_T_DEW_POINT_FROM_REL_HUM(25.0, 0.5)
t_dew_point = 13.8639733
```

**Method:** It finds the vapour pressure, then searches by bisection for the temperature where that pressure is the saturation pressure.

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

**Result:** One number.

| Name | Unit | Meaning |
|---|---|---|
| t_dew_point | degC (SI); degF (IP) | Dew-point temperature |

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is NaN (not a number) or infinite. | Pass finite numbers. |
| `#NUM!` | A temperature that the calculation needs is outside -100 to 200 degC, or `pressure` is 0 or below. | Pass a value inside the allowed range. |
| `#NUM!` | `t_wet_bulb` is above `t_dry_bulb`, or `pressure` is not above the saturation pressure that the calculation needs. | Pass inputs that agree with each other. |
| `#NUM!` | The search for the answer does not reach its aim. | The search always ends, so this error is very rare. This is very rare. Change the inputs a little. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** Enter this formula in an empty cell. The result below uses 9 significant digits.

```text
=PSYCHRO.SI_T_DEW_POINT_FROM_T_WET_BULB(25.0, 18.0, 101325.0)
t_dew_point = 14.0722392
```

**Method:** It finds the humidity ratio from the wet bulb, then the dew point from that ratio.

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

**Result:** One number.

| Name | Unit | Meaning |
|---|---|---|
| t_dew_point | degC (SI); degF (IP) | Dew-point temperature |

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is NaN (not a number) or infinite. | Pass finite numbers. |
| `#NUM!` | `vap_pres` or `t_dry_bulb` is outside its range. | Pass a value inside the allowed range. |
| `#NUM!` | The search for the answer does not reach its aim. | The search always ends, so this error is very rare. This is very rare. Change the inputs a little. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** Enter this formula in an empty cell. The result below uses 9 significant digits.

```text
=PSYCHRO.SI_T_DEW_POINT_FROM_VAP_PRES(25.0, 1600.0)
t_dew_point = 14.0128201
```

**Method:** It searches by bisection for the temperature where the saturation pressure equals the vapour pressure.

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

**Result:** One number.

| Name | Unit | Meaning |
|---|---|---|
| t_dry_bulb | degC (SI); degF (IP) | Dry-bulb temperature |

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is NaN (not a number) or infinite. | Pass finite numbers. |
| `#NUM!` | `hum_ratio` is negative or the result is not finite. | Pass a value inside the allowed range. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** Enter this formula in an empty cell. The result below uses 9 significant digits.

```text
=PSYCHRO.SI_T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO(50000.0, 0.01)
t_dry_bulb = 24.3900059
```

**Method:** It solves the enthalpy equation for the temperature.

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

**Result:** One number.

| Name | Unit | Meaning |
|---|---|---|
| t_dry_bulb | degC (SI); degF (IP) | Dry-bulb temperature |

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is NaN (not a number) or infinite. | Pass finite numbers. |
| `#NUM!` | `hum_ratio` is negative, `pressure` is 0 or below, or the result is not finite. | Pass a value inside the allowed range. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** Enter this formula in an empty cell. The result below uses 9 significant digits.

```text
=PSYCHRO.SI_T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO(0.86, 0.01, 101325.0)
t_dry_bulb = 25.6236689
```

**Method:** It solves the ideal gas law for the temperature.

### `t_fahrenheit_from_t_rankine`

**In plain words:** Changes a temperature from degrees Rankine to degrees Fahrenheit. Use it to show an absolute IP temperature in a common scale.

**Call:**

- `=PSYCHRO.T_FAHRENHEIT_FROM_T_RANKINE(t_rankine)`: IP, C function `rm_psychro_t_fahrenheit_from_t_rankine_ip`
- `=PSYCHRO.IP32_T_FAHRENHEIT_FROM_T_RANKINE(t_rankine)`: IP, 32-bit float, C function `rm_psychro_t_fahrenheit_from_t_rankine_ip_f32`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_rankine | number | IP or SI, by the name | IP: Temperature in degR. SI: Temperature in degR. | in the Meaning column |

**Result:** One number.

| Name | Unit | Meaning |
|---|---|---|
| t_fahrenheit | degF | Temperature in degrees Fahrenheit |

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is NaN (not a number) or infinite. | Pass finite numbers. |
| `#NUM!` | The shift gives a result that is not finite. | Pass a value inside the allowed range. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** Enter this formula in an empty cell. The result below uses 9 significant digits.

```text
=PSYCHRO.T_FAHRENHEIT_FROM_T_RANKINE(530.0)
t_fahrenheit = 70.33
```

**Method:** It subtracts 459.67 from the input.

### `t_rankine_from_t_fahrenheit`

**In plain words:** Changes a temperature from degrees Fahrenheit to degrees Rankine. Use it for work in inch-pound (IP) units.

**Call:**

- `=PSYCHRO.T_RANKINE_FROM_T_FAHRENHEIT(t_fahrenheit)`: IP, C function `rm_psychro_t_rankine_from_t_fahrenheit_ip`
- `=PSYCHRO.IP32_T_RANKINE_FROM_T_FAHRENHEIT(t_fahrenheit)`: IP, 32-bit float, C function `rm_psychro_t_rankine_from_t_fahrenheit_ip_f32`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_fahrenheit | number | IP or SI, by the name | IP: Temperature in degF. SI: Temperature in degF. | in the Meaning column |

**Result:** One number.

| Name | Unit | Meaning |
|---|---|---|
| t_rankine | degR | Temperature in degrees Rankine |

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is NaN (not a number) or infinite. | Pass finite numbers. |
| `#NUM!` | The shift gives a result that is not finite. | Pass a value inside the allowed range. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** Enter this formula in an empty cell. The result below uses 9 significant digits.

```text
=PSYCHRO.T_RANKINE_FROM_T_FAHRENHEIT(68.0)
t_rankine = 527.67
```

**Method:** It adds 459.67 to the input.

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

**Result:** One number.

| Name | Unit | Meaning |
|---|---|---|
| t_wet_bulb | degC (SI); degF (IP) | Wet-bulb temperature |

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is NaN (not a number) or infinite. | Pass finite numbers. |
| `#NUM!` | `hum_ratio` is negative, `pressure` is 0 or below, a temperature that the solver needs is outside -100 to 200 degC, or the vapour pressure has no dew point in that range. | Pass a value inside the allowed range. |
| `#NUM!` | The search for the answer does not reach its aim. | The search always ends, so this error is very rare. This is very rare. Change the inputs a little. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** Enter this formula in an empty cell. The result below uses 9 significant digits.

```text
=PSYCHRO.SI_T_WET_BULB_FROM_HUM_RATIO(25.0, 0.01, 101325.0)
t_wet_bulb = 17.9856743
```

**Method:** It searches by bisection for the wet bulb whose humidity ratio equals the input.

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

**Result:** One number.

| Name | Unit | Meaning |
|---|---|---|
| t_wet_bulb | degC (SI); degF (IP) | Wet-bulb temperature |

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is NaN (not a number) or infinite. | Pass finite numbers. |
| `#NUM!` | `t_dry_bulb` or `rel_hum` is outside its range, `pressure` is 0 or below, or the solver needs a temperature outside -100 to 200 degC. | Pass a value inside the allowed range. |
| `#NUM!` | The vapour pressure is not below `pressure`. | Pass inputs that agree with each other. |
| `#NUM!` | The search for the answer does not reach its aim. | The search always ends, so this error is very rare. This is very rare. Change the inputs a little. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** Enter this formula in an empty cell. The result below uses 9 significant digits.

```text
=PSYCHRO.SI_T_WET_BULB_FROM_REL_HUM(25.0, 0.5, 101325.0)
t_wet_bulb = 17.8893423
```

**Method:** It finds the humidity ratio, then searches by bisection for the wet bulb that gives that ratio.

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

**Result:** One number.

| Name | Unit | Meaning |
|---|---|---|
| t_wet_bulb | degC (SI); degF (IP) | Wet-bulb temperature |

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is NaN (not a number) or infinite. | Pass finite numbers. |
| `#NUM!` | A temperature that the calculation needs is outside -100 to 200 degC, or `pressure` is 0 or below. | Pass a value inside the allowed range. |
| `#NUM!` | `t_dew_point` is above `t_dry_bulb`, or `pressure` is not above the saturation pressure that the calculation needs. | Pass inputs that agree with each other. |
| `#NUM!` | The search for the answer does not reach its aim. | The search always ends, so this error is very rare. This is very rare. Change the inputs a little. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** Enter this formula in an empty cell. The result below uses 9 significant digits.

```text
=PSYCHRO.SI_T_WET_BULB_FROM_T_DEW_POINT(25.0, 14.0, 101325.0)
t_wet_bulb = 17.9615192
```

**Method:** It finds the humidity ratio from the dew point, then the wet bulb from that ratio.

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

**Result:** One number.

| Name | Unit | Meaning |
|---|---|---|
| vap_pres | Pa (SI); psi (IP) | Partial pressure of water vapour in moist air |

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is NaN (not a number) or infinite. | Pass finite numbers. |
| `#NUM!` | `hum_ratio` is negative or `pressure` is 0 or below. | Pass a value inside the allowed range. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** Enter this formula in an empty cell. The result below uses 9 significant digits.

```text
=PSYCHRO.SI_VAP_PRES_FROM_HUM_RATIO(0.01, 101325.0)
vap_pres = 1603.38321
```

**Method:** It splits the total pressure in proportion to the amounts of water and dry air.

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

**Result:** One number.

| Name | Unit | Meaning |
|---|---|---|
| vap_pres | Pa (SI); psi (IP) | Partial pressure of water vapour in moist air |

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is NaN (not a number) or infinite. | Pass finite numbers. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** Enter this formula in an empty cell. The result below uses 9 significant digits.

```text
=PSYCHRO.SI_VAP_PRES_FROM_REL_HUM(25.0, 0.5)
vap_pres = 1584.60824
```

**Method:** It multiplies the saturation pressure by the relative humidity.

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

**Result:** One number.

| Name | Unit | Meaning |
|---|---|---|
| vap_pres | Pa (SI); psi (IP) | Partial pressure of water vapour in moist air |

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is NaN (not a number) or infinite. | Pass finite numbers. |
| `#NUM!` | `t_dew_point` is outside -100 to 200. | Pass a value inside the allowed range. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** Enter this formula in an empty cell. The result below uses 9 significant digits.

```text
=PSYCHRO.SI_VAP_PRES_FROM_T_DEW_POINT(14.0)
vap_pres = 1598.66917
```

**Method:** It takes the saturation pressure at the dew point.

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

**Result:** One number.

| Name | Unit | Meaning |
|---|---|---|
| vapor_pressure_deficit | Pa (SI); psi (IP) | Vapour pressure deficit |

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is NaN (not a number) or infinite. | Pass finite numbers. |
| `#NUM!` | `t_dry_bulb` is outside its range, `hum_ratio` is negative, or `pressure` is 0 or below. | Pass a value inside the allowed range. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** Enter this formula in an empty cell. The result below uses 9 significant digits.

```text
=PSYCHRO.SI_VAPOR_PRESSURE_DEFICIT(25.0, 0.01, 101325.0)
vapor_pressure_deficit = 1565.83326
```

**Method:** It subtracts the actual vapour pressure from the saturation pressure.

### `t_celsius_from_t_kelvin`

**In plain words:** Changes a temperature from kelvin to degrees Celsius. Use it to show an absolute temperature in a common scale.

**Call:**

- `=PSYCHRO.SI_T_CELSIUS_FROM_T_KELVIN(t_kelvin)`: SI, C function `rm_psychro_t_celsius_from_t_kelvin_si`
- `=PSYCHRO.SI32_T_CELSIUS_FROM_T_KELVIN(t_kelvin)`: SI, 32-bit float, C function `rm_psychro_t_celsius_from_t_kelvin_si_f32`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_kelvin | number | IP or SI, by the name | IP: Temperature in K. SI: Temperature in K. | in the Meaning column |

**Result:** One number.

| Name | Unit | Meaning |
|---|---|---|
| t_celsius | degC | Temperature in degrees Celsius |

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is NaN (not a number) or infinite. | Pass finite numbers. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** Enter this formula in an empty cell. The result below uses 9 significant digits.

```text
=PSYCHRO.SI_T_CELSIUS_FROM_T_KELVIN(293.15)
t_celsius = 20
```

**Method:** It subtracts 273.15 from the input.

### `t_kelvin_from_t_celsius`

**In plain words:** Changes a temperature from degrees Celsius to kelvin. Use it when a formula needs absolute temperature.

**Call:**

- `=PSYCHRO.SI_T_KELVIN_FROM_T_CELSIUS(t_celsius)`: SI, C function `rm_psychro_t_kelvin_from_t_celsius_si`
- `=PSYCHRO.SI32_T_KELVIN_FROM_T_CELSIUS(t_celsius)`: SI, 32-bit float, C function `rm_psychro_t_kelvin_from_t_celsius_si_f32`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| t_celsius | number | IP or SI, by the name | IP: Temperature in degC. SI: Temperature in degC. | in the Meaning column |

**Result:** One number.

| Name | Unit | Meaning |
|---|---|---|
| t_kelvin | K | Temperature in kelvin |

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | An input is NaN (not a number) or infinite. | Pass finite numbers. |
| `#VALUE!` | An input is text. | Use a number. |

**Example:** Enter this formula in an empty cell. The result below uses 9 significant digits.

```text
=PSYCHRO.SI_T_KELVIN_FROM_T_CELSIUS(20.0)
t_kelvin = 293.15
```

**Method:** It adds 273.15 to the input.


### Comfort functions

These scalar functions use explicit temperature units in their names or arguments. Each returns one Excel number; fitted-range and band results are numbers as well. The `_or_air` forms return air temperature outside the applicable range. Input errors use the mapping in Errors.

| Excel name | Arguments | C function | Result |
|---|---|---|---|
| `PSYCHRO.HEAT_INDEX_F` | t_f, rel_hum | `rm_psychro_heat_index_f` | Heat index in degF inside the fitted range. |
| `PSYCHRO.HEAT_INDEX_F_OR_AIR` | t_f, rel_hum | `rm_psychro_heat_index_f_or_air` | Heat index in degF or air temperature outside the fitted range. |
| `PSYCHRO.HEAT_INDEX_C` | t_c, rel_hum | `rm_psychro_heat_index_c` | Heat index in degC inside the fitted range. |
| `PSYCHRO.HEAT_INDEX_C_OR_AIR` | t_c, rel_hum | `rm_psychro_heat_index_c_or_air` | Heat index in degC or air temperature outside the fitted range. |
| `PSYCHRO.WIND_CHILL_F` | t_f, v_mph | `rm_psychro_wind_chill_f` | Wind chill in degF inside the wind-chill range. |
| `PSYCHRO.WIND_CHILL_F_OR_AIR` | t_f, v_mph | `rm_psychro_wind_chill_f_or_air` | Wind chill in degF or air temperature outside the range. |
| `PSYCHRO.WIND_CHILL_C` | t_c, v_kmh | `rm_psychro_wind_chill_c` | Wind chill in degC inside the wind-chill range. |
| `PSYCHRO.WIND_CHILL_C_OR_AIR` | t_c, v_kmh | `rm_psychro_wind_chill_c_or_air` | Wind chill in degC or air temperature outside the range. |
| `PSYCHRO.HUMIDEX` | t_c, dew_point_c | `rm_psychro_humidex` | Humidex number from air and dew-point temperatures. |
| `PSYCHRO.HUMIDEX_FROM_RH` | t_c, rel_hum | `rm_psychro_humidex_from_rh` | Humidex number from air temperature and relative humidity. |
| `PSYCHRO.HEAT_INDEX_IN_FITTED_RANGE` | t_f, rel_hum | `rm_psychro_heat_index_in_fitted_range` | Returns 1 inside the heat-index fitted range, else 0; NaN gives 0. |
| `PSYCHRO.HUMIDEX_BAND` | humidex | `rm_psychro_humidex_band` | Humidex band: 0 under 20, 1 below 30, 2 below 40, 3 through 45, 4 above 45. NaN gives 0. |

### Air-process functions

Inputs follow the C argument order. SI uses degC, kg/s, J/kg and Pa; IP uses degF, lb/s, Btu/lb and psi. Heat flows are W (SI) or Btu/s (IP). Volume flows are m3/s or ft3/s. Humidity ratios and fractions are dimensionless. Multiple results spill into one row in C field order; fog is 1 or 0. Invalid inputs give the same `#NUM!` error as core functions. These functions have no `_U` companion.

| Excel name | Arguments | C function | Result |
|---|---|---|---|
| `PSYCHRO.SI_MIX_STREAMS` | m1, t1, w1, m2, t2, w2, pressure | `rm_psychro_mix_streams_si` | Mixes two moist-air streams. In SI units. Row: dry_air_flow (kg/s), t_dry_bulb (degC), hum_ratio (kg/kg), enthalpy (J/kg), rel_hum (1), fog (1 when liquid water forms, else 0). |
| `PSYCHRO.SI_MIX_FRACTION_FOR_TEMPERATURE` | t1, w1, t2, w2, t_target, pressure | `rm_psychro_mix_fraction_for_temperature_si` | Dry-air mass fraction of stream 1 that gives a target dry-bulb temperature. In SI units. Mass fraction of stream 1, dimensionless (1). |
| `PSYCHRO.SI_MIX_FRACTION_FOR_HUMIDITY` | w1, w2, w_target | `rm_psychro_mix_fraction_for_humidity_si` | Dry-air mass fraction of stream 1 that gives a target humidity ratio. In SI units. Mass fraction of stream 1, dimensionless (1). |
| `PSYCHRO.SI_SENSIBLE_HEAT` | m, t_in, t_out, w, pressure | `rm_psychro_sensible_heat_si` | Sensible heat flow that heats or cools a moist-air stream. In SI units. Sensible heat flow, in W. |
| `PSYCHRO.SI_COIL_LOADS` | m, t_in, w_in, t_out, w_out, t_condensate | `rm_psychro_coil_loads_si` | Loads of a cooling coil that dehumidifies a moist-air stream. In SI units. Row: condensate_flow (kg/s), total, sensible, latent (W), sensible_heat_ratio (1). |
| `PSYCHRO.SI_HUMIDIFY_STEAM` | m, t_in, w_in, steam_flow, steam_enthalpy, pressure | `rm_psychro_humidify_steam_si` | State of moist air after steam injection. In SI units. Row: t_dry_bulb (degC), hum_ratio (kg/kg), enthalpy (J/kg), rel_hum (1). |
| `PSYCHRO.SI_HUMIDIFY_ADIABATIC` | t_in, w_in, effectiveness, pressure | `rm_psychro_humidify_adiabatic_si` | State of moist air after adiabatic humidification. In SI units. Row: t_dry_bulb (degC), hum_ratio (kg/kg), enthalpy (J/kg), rel_hum (1). |
| `PSYCHRO.SI_COIL_BYPASS` | t_in, w_in, t_apparatus_dew_point, bypass_factor, pressure | `rm_psychro_coil_bypass_si` | State of moist air that leaves a cooling coil with a bypass factor. In SI units. Row: t_dry_bulb (degC), hum_ratio (kg/kg), enthalpy (J/kg), rel_hum (1). |
| `PSYCHRO.SI_BYPASS_FACTOR_OF` | h_in, h_out, h_adp | `rm_psychro_bypass_factor_of_si` | Bypass factor of a coil from three enthalpies. In SI units. Bypass factor, dimensionless (1). |
| `PSYCHRO.SI_DRY_AIR_MASS_FLOW` | volume_flow, t, w, pressure | `rm_psychro_dry_air_mass_flow_si` | Dry-air mass flow from a volume flow. In SI units. Dry-air mass flow, in kg/s. |
| `PSYCHRO.MIX_STREAMS` | m1, t1, w1, m2, t2, w2, pressure | `rm_psychro_mix_streams_ip` | Mixes two moist-air streams. In IP units. Row: dry_air_flow (lb/s), t_dry_bulb (degF), hum_ratio (kg/kg), enthalpy (Btu/lb), rel_hum (1), fog (1 when liquid water forms, else 0). |
| `PSYCHRO.MIX_FRACTION_FOR_TEMPERATURE` | t1, w1, t2, w2, t_target, pressure | `rm_psychro_mix_fraction_for_temperature_ip` | Dry-air mass fraction of stream 1 that gives a target dry-bulb temperature. In IP units. Mass fraction of stream 1, dimensionless (1). |
| `PSYCHRO.MIX_FRACTION_FOR_HUMIDITY` | w1, w2, w_target | `rm_psychro_mix_fraction_for_humidity_ip` | Dry-air mass fraction of stream 1 that gives a target humidity ratio. In IP units. Mass fraction of stream 1, dimensionless (1). |
| `PSYCHRO.SENSIBLE_HEAT` | m, t_in, t_out, w, pressure | `rm_psychro_sensible_heat_ip` | Sensible heat flow that heats or cools a moist-air stream. In IP units. Sensible heat flow, in Btu/s. |
| `PSYCHRO.COIL_LOADS` | m, t_in, w_in, t_out, w_out, t_condensate | `rm_psychro_coil_loads_ip` | Loads of a cooling coil that dehumidifies a moist-air stream. In IP units. Row: condensate_flow (lb/s), total, sensible, latent (Btu/s), sensible_heat_ratio (1). |
| `PSYCHRO.HUMIDIFY_STEAM` | m, t_in, w_in, steam_flow, steam_enthalpy, pressure | `rm_psychro_humidify_steam_ip` | State of moist air after steam injection. In IP units. Row: t_dry_bulb (degF), hum_ratio (kg/kg), enthalpy (Btu/lb), rel_hum (1). |
| `PSYCHRO.HUMIDIFY_ADIABATIC` | t_in, w_in, effectiveness, pressure | `rm_psychro_humidify_adiabatic_ip` | State of moist air after adiabatic humidification. In IP units. Row: t_dry_bulb (degF), hum_ratio (kg/kg), enthalpy (Btu/lb), rel_hum (1). |
| `PSYCHRO.COIL_BYPASS` | t_in, w_in, t_apparatus_dew_point, bypass_factor, pressure | `rm_psychro_coil_bypass_ip` | State of moist air that leaves a cooling coil with a bypass factor. In IP units. Row: t_dry_bulb (degF), hum_ratio (kg/kg), enthalpy (Btu/lb), rel_hum (1). |
| `PSYCHRO.BYPASS_FACTOR_OF` | h_in, h_out, h_adp | `rm_psychro_bypass_factor_of_ip` | Bypass factor of a coil from three enthalpies. In IP units. Bypass factor, dimensionless (1). |
| `PSYCHRO.DRY_AIR_MASS_FLOW` | volume_flow, t, w, pressure | `rm_psychro_dry_air_mass_flow_ip` | Dry-air mass flow from a volume flow. In IP units. Dry-air mass flow, in lb/s. |

## Uncertainty

Each core psychrometric function has a companion with `_U` at the end.
Six comfort indices also have measured `_U` and `_U_F32` companions, and SI mixing and coil loads have `_U` companions. These 14 functions are listed below.

| Plain formula | With independent standard deviations |
|---|---|
| `=PSYCHRO.SI_SAT_VAP_PRES(A1)` | `=PSYCHRO.SI_SAT_VAP_PRES_U(A1,B1)` |

Put the nominal temperature in A1 and its standard deviation in B1.
Supply all nominal inputs in the plain order, then their standard deviations in the same order.
A blank standard deviation cell counts as 0 (an exact input). Standard deviations use the input unit;
for temperatures they are differences. Negative, infinite and NaN standard deviations are errors.
The inputs count as independent; these worksheet functions do not take correlations.

The result spills into three columns: value, std_dev, note. Bundles have one row per output,
in the same output order as the plain call. A note is empty or contains `near_limit` and the input
name. A nearby formula seam can also cause a `near_limit` note. A jump leaves the affected row's
first two cells as `#N/A` and places the reason in the note; other rows remain available.
If no output is available, the call returns `#NUM!`. Nominal inputs outside their ranges also return
`#NUM!`. The Office.js add-in includes the reason in the error message. The XLL uses Excel's
numeric error cell; Excel's C error values cannot carry a custom message.

All 45 functions in the Rust API already have Excel equivalents. No additional function is in scope.
The prefixes and precision of the plain call also apply to `_U`; f32 calls round inputs and results
in the same way as their plain companions.

The method is first order. Near a corner, the larger +/- is given with a `near_limit` warning.
See [numbers with an uncertainty](https://github.com/ricemath/ricemath-psychro/blob/main/docs/guide/numbers-with-an-uncertainty.md) for the same terms and worked examples in each language.


### Comfort and process functions with uncertainty

Supply nominal inputs first, then `fit_uncertainty` for a comfort index (in the result unit),
or exact pressure for mixing, then each measured input standard deviation. Blank spreads mean exact.
`_U_F32` rounds measured inputs and outputs to 32-bit floats; fit uncertainty stays a double.
Each output occupies a row of value, std_dev, warning. Mixing rows are dry_air_flow, t_dry_bulb,
hum_ratio, enthalpy, rel_hum, fog; fog has zero deviation and an empty warning. Coil rows are
condensate_flow, total, sensible, latent, sensible_heat_ratio. Units match the plain functions.

| Excel name | Arguments | C function | Output rows |
|---|---|---|---|
| `PSYCHRO.HEAT_INDEX_F_U` | `t_f,rel_hum,fit_uncertainty,t_f_std_dev,rel_hum_std_dev` | `rm_psychro_heat_index_f_u` | 1 |
| `PSYCHRO.HEAT_INDEX_C_U` | `t_c,rel_hum,fit_uncertainty,t_c_std_dev,rel_hum_std_dev` | `rm_psychro_heat_index_c_u` | 1 |
| `PSYCHRO.WIND_CHILL_F_U` | `t_f,v_mph,fit_uncertainty,t_f_std_dev,v_mph_std_dev` | `rm_psychro_wind_chill_f_u` | 1 |
| `PSYCHRO.WIND_CHILL_C_U` | `t_c,v_kmh,fit_uncertainty,t_c_std_dev,v_kmh_std_dev` | `rm_psychro_wind_chill_c_u` | 1 |
| `PSYCHRO.HUMIDEX_U` | `t_c,dew_point_c,fit_uncertainty,t_c_std_dev,dew_point_c_std_dev` | `rm_psychro_humidex_u` | 1 |
| `PSYCHRO.HUMIDEX_FROM_RH_U` | `t_c,rel_hum,fit_uncertainty,t_c_std_dev,rel_hum_std_dev` | `rm_psychro_humidex_from_rh_u` | 1 |
| `PSYCHRO.HEAT_INDEX_F_U_F32` | `t_f,rel_hum,fit_uncertainty,t_f_std_dev,rel_hum_std_dev` | `rm_psychro_heat_index_f_u_f32` | 1 |
| `PSYCHRO.HEAT_INDEX_C_U_F32` | `t_c,rel_hum,fit_uncertainty,t_c_std_dev,rel_hum_std_dev` | `rm_psychro_heat_index_c_u_f32` | 1 |
| `PSYCHRO.WIND_CHILL_F_U_F32` | `t_f,v_mph,fit_uncertainty,t_f_std_dev,v_mph_std_dev` | `rm_psychro_wind_chill_f_u_f32` | 1 |
| `PSYCHRO.WIND_CHILL_C_U_F32` | `t_c,v_kmh,fit_uncertainty,t_c_std_dev,v_kmh_std_dev` | `rm_psychro_wind_chill_c_u_f32` | 1 |
| `PSYCHRO.HUMIDEX_U_F32` | `t_c,dew_point_c,fit_uncertainty,t_c_std_dev,dew_point_c_std_dev` | `rm_psychro_humidex_u_f32` | 1 |
| `PSYCHRO.HUMIDEX_FROM_RH_U_F32` | `t_c,rel_hum,fit_uncertainty,t_c_std_dev,rel_hum_std_dev` | `rm_psychro_humidex_from_rh_u_f32` | 1 |
| `PSYCHRO.SI_MIX_STREAMS_U` | `m1,t1,w1,m2,t2,w2,pressure,m1_std_dev,t1_std_dev,w1_std_dev,m2_std_dev,t2_std_dev,w2_std_dev` | `rm_psychro_mix_streams_si_u` | 6 |
| `PSYCHRO.SI_COIL_LOADS_U` | `m,t_in,w_in,t_out,w_out,t_condensate,m_std_dev,t_in_std_dev,w_in_std_dev,t_out_std_dev,w_out_std_dev,t_condensate_std_dev` | `rm_psychro_coil_loads_si_u` | 5 |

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

The XLL is for 64-bit Excel for Windows only. It is not signed and it is not published.

### Build

Run `tools/gate.sh`. It builds the static library of `capi/` for the target `x86_64-pc-windows-gnu`, links `excel-xll/src/xll.c` with mingw-w64 and writes `target/xll/ricemath_psychro.xll`.

### The declarations

`excel-xll/src/xll_abi.h` holds our own text of the Excel C API declarations, written from the public reference. No Microsoft SDK file is in the tree and none is fetched. Size checks in the header pin the layout of the structures. The declarations use the MIT or Apache Licence 2.0 terms of this repository.

### Lint and tests

- gcc flags: `-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -fanalyzer` and more (see `tools/gate.sh`).
- `clang-tidy` and `cppcheck` check `excel-xll/src/xll.c` and `excel-xll/tests/harness.c`.
- The harness `target/xll/harness.exe` runs under wine. The wine prefix is `target/xll/wine`. The gate sets `WINEDLLOVERRIDES="mscoree,mshtml="` so that wine does not ask for Mono or Gecko.
- The harness loads the XLL, records its registrations, calls each UDF, compares the result bit for bit with the C function, replays the fixture results, and checks this document (`excel-xll/tests/docs.h`). It prints the first differing example line.
- Exception syntax: `// NOLINT(<check>): <reason>` and `// cppcheck-suppress <id> ; <reason>`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-psychro/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-psychro/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
