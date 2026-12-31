# Excel add-in

**Languages:** [Rust](https://github.com/ricemath/ricemath-psychro/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-psychro/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-psychro/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-psychro/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-psychro/blob/main/docs/c-api.md) | [Ada](https://github.com/ricemath/ricemath-psychro/blob/main/docs/ada.md) | [Excel](https://github.com/ricemath/ricemath-psychro/blob/main/docs/excel.md) | [R](https://github.com/ricemath/ricemath-psychro/blob/main/r/README.md) | [COBOL](https://github.com/ricemath/ricemath-psychro/blob/main/cobol/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-psychro/blob/main/csharp/README.md) | [Perl](https://github.com/ricemath/ricemath-psychro/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-psychro/blob/main/java/README.md) | [Fortran](https://github.com/ricemath/ricemath-psychro/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-psychro/blob/main/docs/matlab.md) | [Kotlin](https://github.com/ricemath/ricemath-psychro/blob/main/kotlin/README.md) | [PHP](https://github.com/ricemath/ricemath-psychro/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-psychro/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-psychro/blob/main/vb/README.md)

The Excel add-in is a set of worksheet functions over the WebAssembly module of the crate. It has no formula of its own, and it is not published.

## Missing bulk statistics

Bulk summary, limits, histogram, group statistics and statistics merge are not offered yet for
`moist_air_enthalpy`, `t_dry_bulb_from_enthalpy_and_hum_ratio`, `moist_air_volume`,
`moist_air_density`, `dry_air_density` and `hum_ratio_from_vap_pres`.
See [bulk data](../docs/guide/bulk-data.md) for the six function names and available bindings.

## Install

```text
npm install @ricemath/psychro-excel@0.1.2
```

If the registry does not have this version, build it from the source:

The add-in runs under Office.js (a web page that Excel loads). A native add-in for Excel on Windows is not available yet. It is a different file: see the XLL page.

Do these steps by hand on your computer.

1. Build the add-in: `node excel/tools/addin.mjs build target/excel/dist`.
2. Serve the folder `target/excel/dist` over HTTPS on `localhost:3000`. Excel needs a certificate that it trusts.
3. In Excel, use Insert > Add-ins > Upload My Add-in, and choose `manifest.xml` of that folder.

The URLs in the manifest are placeholders for this local test. The online `office-addin-manifest validate` is a check that you can run.

## Functions

The namespace is `PSYCHRO`. A function is typed as `=PSYCHRO.<ID>(...)`. There are 172 functions, and 32 more for the comfort indices and air processes (see the last section). The set with no prefix uses IP units (degF, psi, Btu/lb). The prefix `SI_` is for SI units (degC, Pa, J/kg). The prefixes `IP32_` and `SI32_` are the same functions with inputs rounded to single precision. The result is always a double precision number. Functions that give several values return one row of cells.

The ranges in the table are those of the JSDoc of `excel/src/functions.ts`. The Rust function is in the crate `ricemath_psychro`.

| Excel name | Arguments | Rust function |
|---|---|---|
| `PSYCHRO.CALC_FROM_REL_HUM` | `t_dry_bulb`: Dry-bulb temperature in degF, -148 to 392.<br>`rel_hum`: Relative humidity fraction, 0 to 1.<br>`pressure`: Total pressure in psi, above 0. | `ricemath_psychro::ip::calc_from_rel_hum` |
| `PSYCHRO.CALC_FROM_T_DEW_POINT` | `t_dry_bulb`: Dry-bulb temperature in degF, -148 to 392.<br>`t_dew_point`: Dew-point temperature in degF, -148 to 392, at most the dry bulb.<br>`pressure`: Total pressure in psi, above 0. | `ricemath_psychro::ip::calc_from_t_dew_point` |
| `PSYCHRO.CALC_FROM_T_WET_BULB` | `t_dry_bulb`: Dry-bulb temperature in degF, -148 to 392.<br>`t_wet_bulb`: Wet-bulb temperature in degF, -148 to 392, at most the dry bulb.<br>`pressure`: Total pressure in psi, above 0. | `ricemath_psychro::ip::calc_from_t_wet_bulb` |
| `PSYCHRO.DEGREE_OF_SATURATION` | `t_dry_bulb`: Dry-bulb temperature in degF, -148 to 392.<br>`hum_ratio`: Humidity ratio in lb/lb, 0 or more; floored at 1e-7.<br>`pressure`: Total pressure in psi, above 0. | `ricemath_psychro::ip::degree_of_saturation` |
| `PSYCHRO.DRY_AIR_DENSITY` | `t_dry_bulb`: Dry-bulb temperature, in degF. The source states no range. Tested from -148 to 392.<br>`pressure`: Total pressure in psi, above 0. | `ricemath_psychro::ip::dry_air_density` |
| `PSYCHRO.DRY_AIR_ENTHALPY` | `t_dry_bulb`: Dry-bulb temperature, in degF. The source states no range. Tested from -148 to 392. | `ricemath_psychro::ip::dry_air_enthalpy` |
| `PSYCHRO.DRY_AIR_VOLUME` | `t_dry_bulb`: Dry-bulb temperature, in degF. The source states no range. Tested from -148 to 392.<br>`pressure`: Total pressure in psi, above 0. | `ricemath_psychro::ip::dry_air_volume` |
| `PSYCHRO.HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB` | `enthalpy`: Enthalpy of moist air per mass of dry air, in Btu/lb. The source states no range. Tested from -15 to 1010.<br>`t_dry_bulb`: Dry-bulb temperature, in degF. The source states no range. Tested from -148 to 392. | `ricemath_psychro::ip::hum_ratio_from_enthalpy_and_t_dry_bulb` |
| `PSYCHRO.HUM_RATIO_FROM_REL_HUM` | `t_dry_bulb`: Dry-bulb temperature, in degF. Valid from -148 to 392.<br>`rel_hum`: Relative humidity, fraction, in 1. Valid from 0 to 1.<br>`pressure`: Total pressure in psi, above 0. | `ricemath_psychro::ip::hum_ratio_from_rel_hum` |
| `PSYCHRO.HUM_RATIO_FROM_SPECIFIC_HUM` | `specific_hum`: Specific humidity, mass of water per mass of moist air, in lb/lb. Valid from 0 to 1 (the upper limit is excluded). | `ricemath_psychro::ip::hum_ratio_from_specific_hum` |
| `PSYCHRO.HUM_RATIO_FROM_T_DEW_POINT` | `t_dew_point`: Dew-point temperature, in degF. Valid from -148 to 392.<br>`pressure`: Total pressure in psi, above 0. | `ricemath_psychro::ip::hum_ratio_from_t_dew_point` |
| `PSYCHRO.HUM_RATIO_FROM_T_WET_BULB` | `t_dry_bulb`: Dry-bulb temperature, in degF. The source states no range. Tested from -148 to 392.<br>`t_wet_bulb`: Wet-bulb temperature, in degF. Valid from -148 to 392.<br>`pressure`: Total pressure in psi, above 0. | `ricemath_psychro::ip::hum_ratio_from_t_wet_bulb` |
| `PSYCHRO.HUM_RATIO_FROM_VAP_PRES` | `vap_pres`: Partial pressure of water vapour in moist air, in psi. Valid from 0 upward.<br>`pressure`: Total pressure in psi, above 0. | `ricemath_psychro::ip::hum_ratio_from_vap_pres` |
| `PSYCHRO.MOIST_AIR_DENSITY` | `t_dry_bulb`: Dry-bulb temperature, in degF. The source states no range. Tested from -148 to 392.<br>`hum_ratio`: Humidity ratio, mass of water per mass of dry air, in lb/lb. Valid from 0 upward.<br>`pressure`: Total pressure in psi, above 0. | `ricemath_psychro::ip::moist_air_density` |
| `PSYCHRO.MOIST_AIR_ENTHALPY` | `t_dry_bulb`: Dry-bulb temperature, in degF. The source states no range. Tested from -148 to 392.<br>`hum_ratio`: Humidity ratio, mass of water per mass of dry air, in lb/lb. Valid from 0 upward. | `ricemath_psychro::ip::moist_air_enthalpy` |
| `PSYCHRO.MOIST_AIR_VOLUME` | `t_dry_bulb`: Dry-bulb temperature, in degF. The source states no range. Tested from -148 to 392.<br>`hum_ratio`: Humidity ratio, mass of water per mass of dry air, in lb/lb. Valid from 0 upward.<br>`pressure`: Total pressure in psi, above 0. | `ricemath_psychro::ip::moist_air_volume` |
| `PSYCHRO.REL_HUM_FROM_HUM_RATIO` | `t_dry_bulb`: Dry-bulb temperature, in degF. Valid from -148 to 392.<br>`hum_ratio`: Humidity ratio, mass of water per mass of dry air, in lb/lb. Valid from 0 upward.<br>`pressure`: Total pressure in psi, above 0. | `ricemath_psychro::ip::rel_hum_from_hum_ratio` |
| `PSYCHRO.REL_HUM_FROM_T_DEW_POINT` | `t_dry_bulb`: Dry-bulb temperature, in degF. Valid from -148 to 392.<br>`t_dew_point`: Dew-point temperature, in degF. Valid from -148 to 392. | `ricemath_psychro::ip::rel_hum_from_t_dew_point` |
| `PSYCHRO.REL_HUM_FROM_T_WET_BULB` | `t_dry_bulb`: Dry-bulb temperature, in degF. Valid from -148 to 392.<br>`t_wet_bulb`: Wet-bulb temperature, in degF. Valid from -148 to 392.<br>`pressure`: Total pressure in psi, above 0. | `ricemath_psychro::ip::rel_hum_from_t_wet_bulb` |
| `PSYCHRO.REL_HUM_FROM_VAP_PRES` | `t_dry_bulb`: Dry-bulb temperature, in degF. Valid from -148 to 392.<br>`vap_pres`: Partial pressure of water vapour in moist air, in psi. Valid from 0 upward. | `ricemath_psychro::ip::rel_hum_from_vap_pres` |
| `PSYCHRO.SAT_AIR_ENTHALPY` | `t_dry_bulb`: Dry-bulb temperature, in degF. Valid from -148 to 392.<br>`pressure`: Total pressure in psi, above 0. | `ricemath_psychro::ip::sat_air_enthalpy` |
| `PSYCHRO.SAT_HUM_RATIO` | `t_dry_bulb`: Dry-bulb temperature, in degF. Valid from -148 to 392.<br>`pressure`: Total pressure in psi, above 0. | `ricemath_psychro::ip::sat_hum_ratio` |
| `PSYCHRO.SAT_VAP_PRES` | `t_dry_bulb`: Dry-bulb temperature, in degF. Valid from -148 to 392. | `ricemath_psychro::ip::sat_vap_pres` |
| `PSYCHRO.SEA_LEVEL_PRESSURE` | `station_pressure`: Observed pressure at the station altitude, in psi. The source states no range. Tested from 4.4 to 16.<br>`altitude`: Altitude above sea level, in ft. The source states no range. Tested from -1000 to 30000.<br>`t_dry_bulb`: Dry-bulb temperature, in degF. The source states no range. Tested from -148 to 392. | `ricemath_psychro::ip::sea_level_pressure` |
| `PSYCHRO.SPECIFIC_HUM_FROM_HUM_RATIO` | `hum_ratio`: Humidity ratio, mass of water per mass of dry air, in lb/lb. Valid from 0 upward. | `ricemath_psychro::ip::specific_hum_from_hum_ratio` |
| `PSYCHRO.STANDARD_ATM_PRESSURE` | `altitude`: Altitude above sea level, in ft. The source states no range. Tested from -1000 to 30000. | `ricemath_psychro::ip::standard_atm_pressure` |
| `PSYCHRO.STANDARD_ATM_TEMPERATURE` | `altitude`: Altitude above sea level, in ft. The source states no range. Tested from -1000 to 30000. | `ricemath_psychro::ip::standard_atm_temperature` |
| `PSYCHRO.STATION_PRESSURE` | `sea_level_pressure`: Pressure reduced to sea level, in psi. The source states no range. Tested from 4.4 to 16.<br>`altitude`: Altitude above sea level, in ft. The source states no range. Tested from -1000 to 30000.<br>`t_dry_bulb`: Dry-bulb temperature, in degF. The source states no range. Tested from -148 to 392. | `ricemath_psychro::ip::station_pressure` |
| `PSYCHRO.T_DEW_POINT_FROM_HUM_RATIO` | `t_dry_bulb`: Dry-bulb temperature, in degF. Valid from -148 to 392.<br>`hum_ratio`: Humidity ratio, mass of water per mass of dry air, in lb/lb. Valid from 0 upward.<br>`pressure`: Total pressure in psi, above 0. | `ricemath_psychro::ip::t_dew_point_from_hum_ratio` |
| `PSYCHRO.T_DEW_POINT_FROM_REL_HUM` | `t_dry_bulb`: Dry-bulb temperature, in degF. Valid from -148 to 392.<br>`rel_hum`: Relative humidity, fraction, in 1. Valid from 0 to 1. | `ricemath_psychro::ip::t_dew_point_from_rel_hum` |
| `PSYCHRO.T_DEW_POINT_FROM_T_WET_BULB` | `t_dry_bulb`: Dry-bulb temperature, in degF. Valid from -148 to 392.<br>`t_wet_bulb`: Wet-bulb temperature, in degF. Valid from -148 to 392.<br>`pressure`: Total pressure in psi, above 0. | `ricemath_psychro::ip::t_dew_point_from_t_wet_bulb` |
| `PSYCHRO.T_DEW_POINT_FROM_VAP_PRES` | `t_dry_bulb`: Dry-bulb temperature, in degF. Valid from -148 to 392.<br>`vap_pres`: Partial pressure of water vapour in moist air, in psi. Valid from 2.03793e-07 to 225.544. | `ricemath_psychro::ip::t_dew_point_from_vap_pres` |
| `PSYCHRO.T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO` | `enthalpy`: Enthalpy in Btu/lb; no stated range (tested -15 to 1010).<br>`hum_ratio`: Humidity ratio in lb/lb, 0 or more; floored at 1e-7. | `ricemath_psychro::ip::t_dry_bulb_from_enthalpy_and_hum_ratio` |
| `PSYCHRO.T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO` | `volume`: Specific volume in ft3/lb; no stated range (tested 8 to 25).<br>`hum_ratio`: Humidity ratio in lb/lb, 0 or more; floored at 1e-7.<br>`pressure`: Total pressure in psi, above 0. | `ricemath_psychro::ip::t_dry_bulb_from_moist_air_volume_and_hum_ratio` |
| `PSYCHRO.T_FAHRENHEIT_FROM_T_RANKINE` | `t_rankine`: Rankine in degR; no stated range (tested 311.67 to 851.67). | `ricemath_psychro::ip::t_fahrenheit_from_t_rankine` |
| `PSYCHRO.T_RANKINE_FROM_T_FAHRENHEIT` | `t_fahrenheit`: Fahrenheit in degF; no stated range (tested -148 to 392). | `ricemath_psychro::ip::t_rankine_from_t_fahrenheit` |
| `PSYCHRO.T_WET_BULB_FROM_HUM_RATIO` | `t_dry_bulb`: Dry bulb in degF; -148 to 392.<br>`hum_ratio`: Humidity ratio in lb/lb, 0 or more; floored at 1e-7.<br>`pressure`: Total pressure in psi, above 0. | `ricemath_psychro::ip::t_wet_bulb_from_hum_ratio` |
| `PSYCHRO.T_WET_BULB_FROM_REL_HUM` | `t_dry_bulb`: Dry bulb in degF; -148 to 392.<br>`rel_hum`: Relative humidity fraction (1), 0 to 1.<br>`pressure`: Total pressure in psi, above 0. | `ricemath_psychro::ip::t_wet_bulb_from_rel_hum` |
| `PSYCHRO.T_WET_BULB_FROM_T_DEW_POINT` | `t_dry_bulb`: Dry bulb in degF; -148 to 392.<br>`t_dew_point`: Dew point in degF; -148 to 392.<br>`pressure`: Total pressure in psi, above 0. | `ricemath_psychro::ip::t_wet_bulb_from_t_dew_point` |
| `PSYCHRO.VAP_PRES_FROM_HUM_RATIO` | `hum_ratio`: Humidity ratio in lb/lb, 0 or more; floored at 1e-7.<br>`pressure`: Total pressure in psi, above 0. | `ricemath_psychro::ip::vap_pres_from_hum_ratio` |
| `PSYCHRO.VAP_PRES_FROM_REL_HUM` | `t_dry_bulb`: Dry bulb in degF; -148 to 392.<br>`rel_hum`: Relative humidity fraction (1), 0 to 1. | `ricemath_psychro::ip::vap_pres_from_rel_hum` |
| `PSYCHRO.VAP_PRES_FROM_T_DEW_POINT` | `t_dew_point`: Dew point in degF; -148 to 392. | `ricemath_psychro::ip::vap_pres_from_t_dew_point` |
| `PSYCHRO.VAPOR_PRESSURE_DEFICIT` | `t_dry_bulb`: Dry bulb in degF; -148 to 392.<br>`hum_ratio`: Humidity ratio in lb/lb, 0 or more; floored at 1e-7.<br>`pressure`: Total pressure in psi, above 0. | `ricemath_psychro::ip::vapor_pressure_deficit` |
| `PSYCHRO.SI_CALC_FROM_REL_HUM` | `t_dry_bulb`: Dry bulb in degC; -100 to 200.<br>`rel_hum`: Relative humidity fraction (1), 0 to 1.<br>`pressure`: Total pressure in Pa, above 0. | `ricemath_psychro::si::calc_from_rel_hum` |
| `PSYCHRO.SI_CALC_FROM_T_DEW_POINT` | `t_dry_bulb`: Dry bulb in degC; -100 to 200.<br>`t_dew_point`: Dew point in degC; -100 to 200.<br>`pressure`: Total pressure in Pa, above 0. | `ricemath_psychro::si::calc_from_t_dew_point` |
| `PSYCHRO.SI_CALC_FROM_T_WET_BULB` | `t_dry_bulb`: Dry bulb in degC; -100 to 200.<br>`t_wet_bulb`: Wet bulb in degC; -100 to 200.<br>`pressure`: Total pressure in Pa, above 0. | `ricemath_psychro::si::calc_from_t_wet_bulb` |
| `PSYCHRO.SI_DEGREE_OF_SATURATION` | `t_dry_bulb`: Dry bulb in degC; -100 to 200.<br>`hum_ratio`: Humidity ratio in kg/kg, 0 or more; floored at 1e-7.<br>`pressure`: Total pressure in Pa, above 0. | `ricemath_psychro::si::degree_of_saturation` |
| `PSYCHRO.SI_DRY_AIR_DENSITY` | `t_dry_bulb`: Dry bulb in degC; no stated range (tested -100 to 200).<br>`pressure`: Total pressure in Pa, above 0. | `ricemath_psychro::si::dry_air_density` |
| `PSYCHRO.SI_DRY_AIR_ENTHALPY` | `t_dry_bulb`: Dry bulb in degC; no stated range (tested -100 to 200). | `ricemath_psychro::si::dry_air_enthalpy` |
| `PSYCHRO.SI_DRY_AIR_VOLUME` | `t_dry_bulb`: Dry bulb in degC; no stated range (tested -100 to 200).<br>`pressure`: Total pressure in Pa, above 0. | `ricemath_psychro::si::dry_air_volume` |
| `PSYCHRO.SI_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB` | `enthalpy`: Enthalpy in J/kg; no stated range (tested -60000 to 2400000).<br>`t_dry_bulb`: Dry bulb in degC; no stated range (tested -100 to 200). | `ricemath_psychro::si::hum_ratio_from_enthalpy_and_t_dry_bulb` |
| `PSYCHRO.SI_HUM_RATIO_FROM_REL_HUM` | `t_dry_bulb`: Dry bulb in degC; -100 to 200.<br>`rel_hum`: Relative humidity fraction (1), 0 to 1.<br>`pressure`: Total pressure in Pa, above 0. | `ricemath_psychro::si::hum_ratio_from_rel_hum` |
| `PSYCHRO.SI_HUM_RATIO_FROM_SPECIFIC_HUM` | `specific_hum`: Specific humidity in kg/kg, 0 to less than 1. | `ricemath_psychro::si::hum_ratio_from_specific_hum` |
| `PSYCHRO.SI_HUM_RATIO_FROM_T_DEW_POINT` | `t_dew_point`: Dew point in degC; -100 to 200.<br>`pressure`: Total pressure in Pa, above 0. | `ricemath_psychro::si::hum_ratio_from_t_dew_point` |
| `PSYCHRO.SI_HUM_RATIO_FROM_T_WET_BULB` | `t_dry_bulb`: Dry bulb in degC; no stated range (tested -100 to 200).<br>`t_wet_bulb`: Wet bulb in degC; -100 to 200.<br>`pressure`: Total pressure in Pa, above 0. | `ricemath_psychro::si::hum_ratio_from_t_wet_bulb` |
| `PSYCHRO.SI_HUM_RATIO_FROM_VAP_PRES` | `vap_pres`: Vapour pressure in Pa, 0 or more.<br>`pressure`: Total pressure in Pa, above 0. | `ricemath_psychro::si::hum_ratio_from_vap_pres` |
| `PSYCHRO.SI_MOIST_AIR_DENSITY` | `t_dry_bulb`: Dry bulb in degC; no stated range (tested -100 to 200).<br>`hum_ratio`: Humidity ratio in kg/kg, 0 or more; floored at 1e-7.<br>`pressure`: Total pressure in Pa, above 0. | `ricemath_psychro::si::moist_air_density` |
| `PSYCHRO.SI_MOIST_AIR_ENTHALPY` | `t_dry_bulb`: Dry bulb in degC; no stated range (tested -100 to 200).<br>`hum_ratio`: Humidity ratio in kg/kg, 0 or more; floored at 1e-7. | `ricemath_psychro::si::moist_air_enthalpy` |
| `PSYCHRO.SI_MOIST_AIR_VOLUME` | `t_dry_bulb`: Dry bulb in degC; no stated range (tested -100 to 200).<br>`hum_ratio`: Humidity ratio in kg/kg, 0 or more; floored at 1e-7.<br>`pressure`: Total pressure in Pa, above 0. | `ricemath_psychro::si::moist_air_volume` |
| `PSYCHRO.SI_REL_HUM_FROM_HUM_RATIO` | `t_dry_bulb`: Dry bulb in degC; -100 to 200.<br>`hum_ratio`: Humidity ratio in kg/kg, 0 or more; floored at 1e-7.<br>`pressure`: Total pressure in Pa, above 0. | `ricemath_psychro::si::rel_hum_from_hum_ratio` |
| `PSYCHRO.SI_REL_HUM_FROM_T_DEW_POINT` | `t_dry_bulb`: Dry bulb in degC; -100 to 200.<br>`t_dew_point`: Dew point in degC; -100 to 200. | `ricemath_psychro::si::rel_hum_from_t_dew_point` |
| `PSYCHRO.SI_REL_HUM_FROM_T_WET_BULB` | `t_dry_bulb`: Dry bulb in degC; -100 to 200.<br>`t_wet_bulb`: Wet bulb in degC; -100 to 200.<br>`pressure`: Total pressure in Pa, above 0. | `ricemath_psychro::si::rel_hum_from_t_wet_bulb` |
| `PSYCHRO.SI_REL_HUM_FROM_VAP_PRES` | `t_dry_bulb`: Dry bulb in degC; -100 to 200.<br>`vap_pres`: Vapour pressure in Pa, 0 or more. | `ricemath_psychro::si::rel_hum_from_vap_pres` |
| `PSYCHRO.SI_SAT_AIR_ENTHALPY` | `t_dry_bulb`: Dry bulb in degC; -100 to 200.<br>`pressure`: Total pressure in Pa, above 0. | `ricemath_psychro::si::sat_air_enthalpy` |
| `PSYCHRO.SI_SAT_HUM_RATIO` | `t_dry_bulb`: Dry bulb in degC; -100 to 200.<br>`pressure`: Total pressure in Pa, above 0. | `ricemath_psychro::si::sat_hum_ratio` |
| `PSYCHRO.SI_SAT_VAP_PRES` | `t_dry_bulb`: Dry bulb in degC; -100 to 200. | `ricemath_psychro::si::sat_vap_pres` |
| `PSYCHRO.SI_SEA_LEVEL_PRESSURE` | `station_pressure`: Pressure at the station altitude, in Pa.<br>`altitude`: Altitude above sea level, in m. No range stated in the source.<br>`t_dry_bulb`: Dry bulb in degC. No range stated in the source. | `ricemath_psychro::si::sea_level_pressure` |
| `PSYCHRO.SI_SPECIFIC_HUM_FROM_HUM_RATIO` | `hum_ratio`: Humidity ratio in kg/kg, 0 or more; floored at 1e-7. | `ricemath_psychro::si::specific_hum_from_hum_ratio` |
| `PSYCHRO.SI_STANDARD_ATM_PRESSURE` | `altitude`: Altitude above sea level, in m. No range stated in the source. | `ricemath_psychro::si::standard_atm_pressure` |
| `PSYCHRO.SI_STANDARD_ATM_TEMPERATURE` | `altitude`: Altitude above sea level, in m. No range stated in the source. | `ricemath_psychro::si::standard_atm_temperature` |
| `PSYCHRO.SI_STATION_PRESSURE` | `sea_level_pressure`: Pressure reduced to sea level, in Pa.<br>`altitude`: Altitude above sea level, in m. No range stated in the source.<br>`t_dry_bulb`: Dry bulb in degC. No range stated in the source. | `ricemath_psychro::si::station_pressure` |
| `PSYCHRO.SI_T_CELSIUS_FROM_T_KELVIN` | `t_kelvin`: Temperature in K. | `ricemath_psychro::si::t_celsius_from_t_kelvin` |
| `PSYCHRO.SI_T_DEW_POINT_FROM_HUM_RATIO` | `t_dry_bulb`: Dry bulb in degC; -100 to 200.<br>`hum_ratio`: Humidity ratio in kg/kg, 0 or more; floored at 1e-7.<br>`pressure`: Total pressure in Pa, above 0. | `ricemath_psychro::si::t_dew_point_from_hum_ratio` |
| `PSYCHRO.SI_T_DEW_POINT_FROM_REL_HUM` | `t_dry_bulb`: Dry bulb in degC; -100 to 200.<br>`rel_hum`: Relative humidity fraction (1), 0 to 1. | `ricemath_psychro::si::t_dew_point_from_rel_hum` |
| `PSYCHRO.SI_T_DEW_POINT_FROM_T_WET_BULB` | `t_dry_bulb`: Dry bulb in degC; -100 to 200.<br>`t_wet_bulb`: Wet bulb in degC; -100 to 200.<br>`pressure`: Total pressure in Pa, above 0. | `ricemath_psychro::si::t_dew_point_from_t_wet_bulb` |
| `PSYCHRO.SI_T_DEW_POINT_FROM_VAP_PRES` | `t_dry_bulb`: Dry bulb in degC; -100 to 200.<br>`vap_pres`: Vapour pressure in Pa, 0.0014051 to 1555074. | `ricemath_psychro::si::t_dew_point_from_vap_pres` |
| `PSYCHRO.SI_T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO` | `enthalpy`: Enthalpy of moist air per mass of dry air, in J/kg.<br>`hum_ratio`: Humidity ratio in kg/kg, 0 or more; floored at 1e-7. | `ricemath_psychro::si::t_dry_bulb_from_enthalpy_and_hum_ratio` |
| `PSYCHRO.SI_T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO` | `volume`: Specific volume of moist air, in m3/kg.<br>`hum_ratio`: Humidity ratio in kg/kg, 0 or more; floored at 1e-7.<br>`pressure`: Total pressure in Pa, above 0. | `ricemath_psychro::si::t_dry_bulb_from_moist_air_volume_and_hum_ratio` |
| `PSYCHRO.SI_T_KELVIN_FROM_T_CELSIUS` | `t_celsius`: Temperature in degC. | `ricemath_psychro::si::t_kelvin_from_t_celsius` |
| `PSYCHRO.SI_T_WET_BULB_FROM_HUM_RATIO` | `t_dry_bulb`: Dry bulb in degC; -100 to 200.<br>`hum_ratio`: Humidity ratio in kg/kg, 0 or more; floored at 1e-7.<br>`pressure`: Total pressure in Pa, above 0. | `ricemath_psychro::si::t_wet_bulb_from_hum_ratio` |
| `PSYCHRO.SI_T_WET_BULB_FROM_REL_HUM` | `t_dry_bulb`: Dry bulb in degC; -100 to 200.<br>`rel_hum`: Relative humidity fraction (1), 0 to 1.<br>`pressure`: Total pressure in Pa, above 0. | `ricemath_psychro::si::t_wet_bulb_from_rel_hum` |
| `PSYCHRO.SI_T_WET_BULB_FROM_T_DEW_POINT` | `t_dry_bulb`: Dry bulb in degC; -100 to 200.<br>`t_dew_point`: Dew point in degC; -100 to 200.<br>`pressure`: Total pressure in Pa, above 0. | `ricemath_psychro::si::t_wet_bulb_from_t_dew_point` |
| `PSYCHRO.SI_VAP_PRES_FROM_HUM_RATIO` | `hum_ratio`: Humidity ratio in kg/kg, 0 or more; floored at 1e-7.<br>`pressure`: Total pressure in Pa, above 0. | `ricemath_psychro::si::vap_pres_from_hum_ratio` |
| `PSYCHRO.SI_VAP_PRES_FROM_REL_HUM` | `t_dry_bulb`: Dry bulb in degC; -100 to 200.<br>`rel_hum`: Relative humidity fraction (1), 0 to 1. | `ricemath_psychro::si::vap_pres_from_rel_hum` |
| `PSYCHRO.SI_VAP_PRES_FROM_T_DEW_POINT` | `t_dew_point`: Dew point in degC; -100 to 200. | `ricemath_psychro::si::vap_pres_from_t_dew_point` |
| `PSYCHRO.SI_VAPOR_PRESSURE_DEFICIT` | `t_dry_bulb`: Dry bulb in degC; -100 to 200.<br>`hum_ratio`: Humidity ratio in kg/kg, 0 or more; floored at 1e-7.<br>`pressure`: Total pressure in Pa, above 0. | `ricemath_psychro::si::vapor_pressure_deficit` |
| `PSYCHRO.IP32_CALC_FROM_REL_HUM` | `t_dry_bulb`: Dry-bulb temperature in degF, -148 to 392; rounded to f32.<br>`rel_hum`: Relative humidity fraction, 0 to 1; rounded to f32.<br>`pressure`: Total pressure in psi, above 0 and dry-bulb saturation pressure; rounded to f32. | `ricemath_psychro::ip32::calc_from_rel_hum` |
| `PSYCHRO.IP32_CALC_FROM_T_DEW_POINT` | `t_dry_bulb`: Dry-bulb temperature in degF, -148 to 392; rounded to f32.<br>`t_dew_point`: Dew-point temperature in degF, -148 to 392, at most the dry bulb; rounded to f32.<br>`pressure`: Total pressure in psi, above 0 and dry-bulb saturation pressure; rounded to f32. | `ricemath_psychro::ip32::calc_from_t_dew_point` |
| `PSYCHRO.IP32_CALC_FROM_T_WET_BULB` | `t_dry_bulb`: Dry-bulb temperature in degF, -148 to 392; rounded to f32.<br>`t_wet_bulb`: Wet-bulb temperature in degF, -148 to 392, at most the dry bulb; rounded to f32.<br>`pressure`: Total pressure in psi, above 0; rounded to f32. | `ricemath_psychro::ip32::calc_from_t_wet_bulb` |
| `PSYCHRO.IP32_DEGREE_OF_SATURATION` | `t_dry_bulb`: Dry-bulb temperature in degF, -148 to 392; rounded to f32.<br>`hum_ratio`: Humidity ratio in lb/lb, 0 or more; floored at 1e-7.<br>`pressure`: Total pressure in psi, above 0. | `ricemath_psychro::ip32::degree_of_saturation` |
| `PSYCHRO.IP32_DRY_AIR_DENSITY` | `t_dry_bulb`: Dry-bulb temperature in degF. Tested from -148 to 392.<br>`pressure`: Total pressure in psi, above 0. | `ricemath_psychro::ip32::dry_air_density` |
| `PSYCHRO.IP32_DRY_AIR_ENTHALPY` | `t_dry_bulb`: Dry-bulb temperature in degF. Tested from -148 to 392. | `ricemath_psychro::ip32::dry_air_enthalpy` |
| `PSYCHRO.IP32_DRY_AIR_VOLUME` | `t_dry_bulb`: Dry-bulb temperature in degF. Tested from -148 to 392.<br>`pressure`: Total pressure in psi, above 0. | `ricemath_psychro::ip32::dry_air_volume` |
| `PSYCHRO.IP32_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB` | `enthalpy`: Enthalpy of moist air per mass of dry air, in Btu/lb. Tested from -15 to 1010.<br>`t_dry_bulb`: Dry-bulb temperature in degF. Tested from -148 to 392. | `ricemath_psychro::ip32::hum_ratio_from_enthalpy_and_t_dry_bulb` |
| `PSYCHRO.IP32_HUM_RATIO_FROM_REL_HUM` | `t_dry_bulb`: Dry-bulb temperature in degF, -148 to 392.<br>`rel_hum`: Relative humidity fraction (1), 0 to 1.<br>`pressure`: Total pressure in psi, above 0. | `ricemath_psychro::ip32::hum_ratio_from_rel_hum` |
| `PSYCHRO.IP32_HUM_RATIO_FROM_SPECIFIC_HUM` | `specific_hum`: Specific humidity in lb/lb, 0 to 1 (1 excluded). | `ricemath_psychro::ip32::hum_ratio_from_specific_hum` |
| `PSYCHRO.IP32_HUM_RATIO_FROM_T_DEW_POINT` | `t_dew_point`: Dew-point temperature in degF, -148 to 392.<br>`pressure`: Total pressure in psi, above 0. | `ricemath_psychro::ip32::hum_ratio_from_t_dew_point` |
| `PSYCHRO.IP32_HUM_RATIO_FROM_T_WET_BULB` | `t_dry_bulb`: Dry-bulb temperature in degF. Tested from -148 to 392.<br>`t_wet_bulb`: Wet-bulb temperature in degF, -148 to 392.<br>`pressure`: Total pressure in psi, above 0. | `ricemath_psychro::ip32::hum_ratio_from_t_wet_bulb` |
| `PSYCHRO.IP32_HUM_RATIO_FROM_VAP_PRES` | `vap_pres`: Partial pressure of water vapour in psi, 0 or more.<br>`pressure`: Total pressure in psi, above 0. | `ricemath_psychro::ip32::hum_ratio_from_vap_pres` |
| `PSYCHRO.IP32_MOIST_AIR_DENSITY` | `t_dry_bulb`: Dry-bulb temperature in degF. Tested from -148 to 392.<br>`hum_ratio`: Humidity ratio in lb/lb, 0 or more.<br>`pressure`: Total pressure in psi, above 0. | `ricemath_psychro::ip32::moist_air_density` |
| `PSYCHRO.IP32_MOIST_AIR_ENTHALPY` | `t_dry_bulb`: Dry-bulb temperature in degF. Tested from -148 to 392.<br>`hum_ratio`: Humidity ratio in lb/lb, 0 or more. | `ricemath_psychro::ip32::moist_air_enthalpy` |
| `PSYCHRO.IP32_MOIST_AIR_VOLUME` | `t_dry_bulb`: Dry-bulb temperature in degF. Tested from -148 to 392.<br>`hum_ratio`: Humidity ratio in lb/lb, 0 or more.<br>`pressure`: Total pressure in psi, above 0. | `ricemath_psychro::ip32::moist_air_volume` |
| `PSYCHRO.IP32_REL_HUM_FROM_HUM_RATIO` | `t_dry_bulb`: Dry-bulb temperature in degF, -148 to 392.<br>`hum_ratio`: Humidity ratio in lb/lb, 0 or more.<br>`pressure`: Total pressure in psi, above 0. | `ricemath_psychro::ip32::rel_hum_from_hum_ratio` |
| `PSYCHRO.IP32_REL_HUM_FROM_T_DEW_POINT` | `t_dry_bulb`: Dry-bulb temperature in degF, -148 to 392.<br>`t_dew_point`: Dew-point temperature in degF, -148 to 392. | `ricemath_psychro::ip32::rel_hum_from_t_dew_point` |
| `PSYCHRO.IP32_REL_HUM_FROM_T_WET_BULB` | `t_dry_bulb`: Dry-bulb temperature in degF, -148 to 392.<br>`t_wet_bulb`: Wet-bulb temperature in degF, -148 to 392.<br>`pressure`: Total pressure in psi, above 0. | `ricemath_psychro::ip32::rel_hum_from_t_wet_bulb` |
| `PSYCHRO.IP32_REL_HUM_FROM_VAP_PRES` | `t_dry_bulb`: Dry-bulb temperature in degF, -148 to 392.<br>`vap_pres`: Partial pressure of water vapour in psi, 0 or more. | `ricemath_psychro::ip32::rel_hum_from_vap_pres` |
| `PSYCHRO.IP32_SAT_AIR_ENTHALPY` | `t_dry_bulb`: Dry-bulb temperature in degF, -148 to 392.<br>`pressure`: Total pressure in psi, above 0. | `ricemath_psychro::ip32::sat_air_enthalpy` |
| `PSYCHRO.IP32_SAT_HUM_RATIO` | `t_dry_bulb`: Dry-bulb temperature in degF, -148 to 392.<br>`pressure`: Total pressure in psi, above 0. | `ricemath_psychro::ip32::sat_hum_ratio` |
| `PSYCHRO.IP32_SAT_VAP_PRES` | `t_dry_bulb`: Dry-bulb temperature in degF, -148 to 392. | `ricemath_psychro::ip32::sat_vap_pres` |
| `PSYCHRO.IP32_SEA_LEVEL_PRESSURE` | `station_pressure`: Observed pressure at the station altitude, in psi. Tested from 4.4 to 16.<br>`altitude`: Altitude above sea level, in ft. Tested from -1000 to 30000.<br>`t_dry_bulb`: Dry-bulb temperature in degF. Tested from -148 to 392. | `ricemath_psychro::ip32::sea_level_pressure` |
| `PSYCHRO.IP32_SPECIFIC_HUM_FROM_HUM_RATIO` | `hum_ratio`: Humidity ratio in lb/lb, 0 or more. | `ricemath_psychro::ip32::specific_hum_from_hum_ratio` |
| `PSYCHRO.IP32_STANDARD_ATM_PRESSURE` | `altitude`: Altitude above sea level, in ft. Tested from -1000 to 30000. | `ricemath_psychro::ip32::standard_atm_pressure` |
| `PSYCHRO.IP32_STANDARD_ATM_TEMPERATURE` | `altitude`: Altitude above sea level, in ft. Tested from -1000 to 30000. | `ricemath_psychro::ip32::standard_atm_temperature` |
| `PSYCHRO.IP32_STATION_PRESSURE` | `sea_level_pressure`: Pressure reduced to sea level, in psi. Tested from 4.4 to 16.<br>`altitude`: Altitude above sea level, in ft. Tested from -1000 to 30000.<br>`t_dry_bulb`: Dry-bulb temperature in degF. Tested from -148 to 392. | `ricemath_psychro::ip32::station_pressure` |
| `PSYCHRO.IP32_T_DEW_POINT_FROM_HUM_RATIO` | `t_dry_bulb`: Dry-bulb temperature in degF, -148 to 392.<br>`hum_ratio`: Humidity ratio in lb/lb, 0 or more.<br>`pressure`: Total pressure in psi, above 0. | `ricemath_psychro::ip32::t_dew_point_from_hum_ratio` |
| `PSYCHRO.IP32_T_DEW_POINT_FROM_REL_HUM` | `t_dry_bulb`: Dry-bulb temperature in degF, -148 to 392.<br>`rel_hum`: Relative humidity fraction (1), 0 to 1. | `ricemath_psychro::ip32::t_dew_point_from_rel_hum` |
| `PSYCHRO.IP32_T_DEW_POINT_FROM_T_WET_BULB` | `t_dry_bulb`: Dry-bulb temperature, in degF. Valid from -148 to 392.<br>`t_wet_bulb`: Wet-bulb temperature, in degF. Valid from -148 to 392.<br>`pressure`: Total pressure in psi, above 0. | `ricemath_psychro::ip32::t_dew_point_from_t_wet_bulb` |
| `PSYCHRO.IP32_T_DEW_POINT_FROM_VAP_PRES` | `t_dry_bulb`: Dry-bulb temperature, in degF. Valid from -148 to 392.<br>`vap_pres`: Partial pressure of water vapour in moist air, in psi. Valid from 2.03793e-07 to 225.544. | `ricemath_psychro::ip32::t_dew_point_from_vap_pres` |
| `PSYCHRO.IP32_T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO` | `enthalpy`: Enthalpy in Btu/lb; no stated range (tested -15 to 1010).<br>`hum_ratio`: Humidity ratio in lb/lb, 0 or more; floored at 1e-7. | `ricemath_psychro::ip32::t_dry_bulb_from_enthalpy_and_hum_ratio` |
| `PSYCHRO.IP32_T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO` | `volume`: Specific volume in ft3/lb; no stated range (tested 8 to 25).<br>`hum_ratio`: Humidity ratio in lb/lb, 0 or more; floored at 1e-7.<br>`pressure`: Total pressure in psi, above 0. | `ricemath_psychro::ip32::t_dry_bulb_from_moist_air_volume_and_hum_ratio` |
| `PSYCHRO.IP32_T_FAHRENHEIT_FROM_T_RANKINE` | `t_rankine`: Rankine in degR; no stated range (tested 311.67 to 851.67). | `ricemath_psychro::ip32::t_fahrenheit_from_t_rankine` |
| `PSYCHRO.IP32_T_RANKINE_FROM_T_FAHRENHEIT` | `t_fahrenheit`: Fahrenheit in degF; no stated range (tested -148 to 392). | `ricemath_psychro::ip32::t_rankine_from_t_fahrenheit` |
| `PSYCHRO.IP32_T_WET_BULB_FROM_HUM_RATIO` | `t_dry_bulb`: Dry bulb in degF; -148 to 392.<br>`hum_ratio`: Humidity ratio in lb/lb, 0 or more; floored at 1e-7.<br>`pressure`: Total pressure in psi, above 0. | `ricemath_psychro::ip32::t_wet_bulb_from_hum_ratio` |
| `PSYCHRO.IP32_T_WET_BULB_FROM_REL_HUM` | `t_dry_bulb`: Dry bulb in degF; -148 to 392.<br>`rel_hum`: Relative humidity fraction (1), 0 to 1.<br>`pressure`: Total pressure in psi, above 0. | `ricemath_psychro::ip32::t_wet_bulb_from_rel_hum` |
| `PSYCHRO.IP32_T_WET_BULB_FROM_T_DEW_POINT` | `t_dry_bulb`: Dry bulb in degF; -148 to 392.<br>`t_dew_point`: Dew point in degF; -148 to 392.<br>`pressure`: Total pressure in psi, above 0. | `ricemath_psychro::ip32::t_wet_bulb_from_t_dew_point` |
| `PSYCHRO.IP32_VAP_PRES_FROM_HUM_RATIO` | `hum_ratio`: Humidity ratio in lb/lb, 0 or more; floored at 1e-7.<br>`pressure`: Total pressure in psi, above 0. | `ricemath_psychro::ip32::vap_pres_from_hum_ratio` |
| `PSYCHRO.IP32_VAP_PRES_FROM_REL_HUM` | `t_dry_bulb`: Dry bulb in degF; -148 to 392.<br>`rel_hum`: Relative humidity fraction (1), 0 to 1. | `ricemath_psychro::ip32::vap_pres_from_rel_hum` |
| `PSYCHRO.IP32_VAP_PRES_FROM_T_DEW_POINT` | `t_dew_point`: Dew point in degF; -148 to 392. | `ricemath_psychro::ip32::vap_pres_from_t_dew_point` |
| `PSYCHRO.IP32_VAPOR_PRESSURE_DEFICIT` | `t_dry_bulb`: Dry bulb in degF; -148 to 392.<br>`hum_ratio`: Humidity ratio in lb/lb, 0 or more; floored at 1e-7.<br>`pressure`: Total pressure in psi, above 0. | `ricemath_psychro::ip32::vapor_pressure_deficit` |
| `PSYCHRO.SI32_CALC_FROM_REL_HUM` | `t_dry_bulb`: Dry bulb in degC; -100 to 200.<br>`rel_hum`: Relative humidity fraction (1), 0 to 1.<br>`pressure`: Total pressure in Pa, above 0. | `ricemath_psychro::si32::calc_from_rel_hum` |
| `PSYCHRO.SI32_CALC_FROM_T_DEW_POINT` | `t_dry_bulb`: Dry bulb in degC; -100 to 200.<br>`t_dew_point`: Dew point in degC; -100 to 200.<br>`pressure`: Total pressure in Pa, above 0. | `ricemath_psychro::si32::calc_from_t_dew_point` |
| `PSYCHRO.SI32_CALC_FROM_T_WET_BULB` | `t_dry_bulb`: Dry bulb in degC; -100 to 200.<br>`t_wet_bulb`: Wet bulb in degC; -100 to 200.<br>`pressure`: Total pressure in Pa, above 0. | `ricemath_psychro::si32::calc_from_t_wet_bulb` |
| `PSYCHRO.SI32_DEGREE_OF_SATURATION` | `t_dry_bulb`: Dry bulb in degC; -100 to 200.<br>`hum_ratio`: Humidity ratio in kg/kg, 0 or more; floored at 1e-7.<br>`pressure`: Total pressure in Pa, above 0. | `ricemath_psychro::si32::degree_of_saturation` |
| `PSYCHRO.SI32_DRY_AIR_DENSITY` | `t_dry_bulb`: Dry bulb in degC; no stated range (tested -100 to 200).<br>`pressure`: Total pressure in Pa, above 0. | `ricemath_psychro::si32::dry_air_density` |
| `PSYCHRO.SI32_DRY_AIR_ENTHALPY` | `t_dry_bulb`: Dry bulb in degC; no stated range (tested -100 to 200). | `ricemath_psychro::si32::dry_air_enthalpy` |
| `PSYCHRO.SI32_DRY_AIR_VOLUME` | `t_dry_bulb`: Dry bulb in degC; no stated range (tested -100 to 200).<br>`pressure`: Total pressure in Pa, above 0. | `ricemath_psychro::si32::dry_air_volume` |
| `PSYCHRO.SI32_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB` | `enthalpy`: Enthalpy in J/kg; no stated range (tested -60000 to 2400000).<br>`t_dry_bulb`: Dry bulb in degC; no stated range (tested -100 to 200). | `ricemath_psychro::si32::hum_ratio_from_enthalpy_and_t_dry_bulb` |
| `PSYCHRO.SI32_HUM_RATIO_FROM_REL_HUM` | `t_dry_bulb`: Dry bulb in degC; -100 to 200.<br>`rel_hum`: Relative humidity fraction (1), 0 to 1.<br>`pressure`: Total pressure in Pa, above 0. | `ricemath_psychro::si32::hum_ratio_from_rel_hum` |
| `PSYCHRO.SI32_HUM_RATIO_FROM_SPECIFIC_HUM` | `specific_hum`: Specific humidity in kg/kg, 0 to less than 1. | `ricemath_psychro::si32::hum_ratio_from_specific_hum` |
| `PSYCHRO.SI32_HUM_RATIO_FROM_T_DEW_POINT` | `t_dew_point`: Dew point in degC; -100 to 200.<br>`pressure`: Total pressure in Pa, above 0. | `ricemath_psychro::si32::hum_ratio_from_t_dew_point` |
| `PSYCHRO.SI32_HUM_RATIO_FROM_T_WET_BULB` | `t_dry_bulb`: Dry bulb in degC; no stated range (tested -100 to 200).<br>`t_wet_bulb`: Wet bulb in degC; -100 to 200.<br>`pressure`: Total pressure in Pa, above 0. | `ricemath_psychro::si32::hum_ratio_from_t_wet_bulb` |
| `PSYCHRO.SI32_HUM_RATIO_FROM_VAP_PRES` | `vap_pres`: Vapour pressure in Pa, 0 or more.<br>`pressure`: Total pressure in Pa, above 0. | `ricemath_psychro::si32::hum_ratio_from_vap_pres` |
| `PSYCHRO.SI32_MOIST_AIR_DENSITY` | `t_dry_bulb`: Dry bulb in degC; no stated range (tested -100 to 200).<br>`hum_ratio`: Humidity ratio in kg/kg, 0 or more; floored at 1e-7.<br>`pressure`: Total pressure in Pa, above 0. | `ricemath_psychro::si32::moist_air_density` |
| `PSYCHRO.SI32_MOIST_AIR_ENTHALPY` | `t_dry_bulb`: Dry bulb in degC; no stated range (tested -100 to 200).<br>`hum_ratio`: Humidity ratio in kg/kg, 0 or more; floored at 1e-7. | `ricemath_psychro::si32::moist_air_enthalpy` |
| `PSYCHRO.SI32_MOIST_AIR_VOLUME` | `t_dry_bulb`: Dry bulb in degC; no stated range (tested -100 to 200).<br>`hum_ratio`: Humidity ratio in kg/kg, 0 or more; floored at 1e-7.<br>`pressure`: Total pressure in Pa, above 0. | `ricemath_psychro::si32::moist_air_volume` |
| `PSYCHRO.SI32_REL_HUM_FROM_HUM_RATIO` | `t_dry_bulb`: Dry bulb in degC; -100 to 200.<br>`hum_ratio`: Humidity ratio in kg/kg, 0 or more; floored at 1e-7.<br>`pressure`: Total pressure in Pa, above 0. | `ricemath_psychro::si32::rel_hum_from_hum_ratio` |
| `PSYCHRO.SI32_REL_HUM_FROM_T_DEW_POINT` | `t_dry_bulb`: Dry bulb in degC; -100 to 200.<br>`t_dew_point`: Dew point in degC; -100 to 200. | `ricemath_psychro::si32::rel_hum_from_t_dew_point` |
| `PSYCHRO.SI32_REL_HUM_FROM_T_WET_BULB` | `t_dry_bulb`: Dry bulb in degC; -100 to 200.<br>`t_wet_bulb`: Wet bulb in degC; -100 to 200.<br>`pressure`: Total pressure in Pa, above 0. | `ricemath_psychro::si32::rel_hum_from_t_wet_bulb` |
| `PSYCHRO.SI32_REL_HUM_FROM_VAP_PRES` | `t_dry_bulb`: Dry bulb in degC; -100 to 200.<br>`vap_pres`: Vapour pressure in Pa, 0 or more. | `ricemath_psychro::si32::rel_hum_from_vap_pres` |
| `PSYCHRO.SI32_SAT_AIR_ENTHALPY` | `t_dry_bulb`: Dry bulb in degC; -100 to 200.<br>`pressure`: Total pressure in Pa, above 0. | `ricemath_psychro::si32::sat_air_enthalpy` |
| `PSYCHRO.SI32_SAT_HUM_RATIO` | `t_dry_bulb`: Dry bulb in degC; -100 to 200.<br>`pressure`: Total pressure in Pa, above 0. | `ricemath_psychro::si32::sat_hum_ratio` |
| `PSYCHRO.SI32_SAT_VAP_PRES` | `t_dry_bulb`: Dry bulb in degC; -100 to 200. | `ricemath_psychro::si32::sat_vap_pres` |
| `PSYCHRO.SI32_SEA_LEVEL_PRESSURE` | `station_pressure`: Pressure at the station altitude, in Pa.<br>`altitude`: Altitude above sea level, in m. No range stated in the source.<br>`t_dry_bulb`: Dry bulb in degC. No range stated in the source. | `ricemath_psychro::si32::sea_level_pressure` |
| `PSYCHRO.SI32_SPECIFIC_HUM_FROM_HUM_RATIO` | `hum_ratio`: Humidity ratio in kg/kg, 0 or more; floored at 1e-7. | `ricemath_psychro::si32::specific_hum_from_hum_ratio` |
| `PSYCHRO.SI32_STANDARD_ATM_PRESSURE` | `altitude`: Altitude above sea level, in m. No range stated in the source. | `ricemath_psychro::si32::standard_atm_pressure` |
| `PSYCHRO.SI32_STANDARD_ATM_TEMPERATURE` | `altitude`: Altitude above sea level, in m. No range stated in the source. | `ricemath_psychro::si32::standard_atm_temperature` |
| `PSYCHRO.SI32_STATION_PRESSURE` | `sea_level_pressure`: Pressure reduced to sea level, in Pa.<br>`altitude`: Altitude above sea level, in m. No range stated in the source.<br>`t_dry_bulb`: Dry bulb in degC. No range stated in the source. | `ricemath_psychro::si32::station_pressure` |
| `PSYCHRO.SI32_T_CELSIUS_FROM_T_KELVIN` | `t_kelvin`: Temperature in K. | `ricemath_psychro::si32::t_celsius_from_t_kelvin` |
| `PSYCHRO.SI32_T_DEW_POINT_FROM_HUM_RATIO` | `t_dry_bulb`: Dry bulb in degC; -100 to 200.<br>`hum_ratio`: Humidity ratio in kg/kg, 0 or more; floored at 1e-7.<br>`pressure`: Total pressure in Pa, above 0. | `ricemath_psychro::si32::t_dew_point_from_hum_ratio` |
| `PSYCHRO.SI32_T_DEW_POINT_FROM_REL_HUM` | `t_dry_bulb`: Dry bulb in degC; -100 to 200.<br>`rel_hum`: Relative humidity fraction (1), 0 to 1. | `ricemath_psychro::si32::t_dew_point_from_rel_hum` |
| `PSYCHRO.SI32_T_DEW_POINT_FROM_T_WET_BULB` | `t_dry_bulb`: Dry bulb in degC; -100 to 200.<br>`t_wet_bulb`: Wet bulb in degC; -100 to 200.<br>`pressure`: Total pressure in Pa, above 0. | `ricemath_psychro::si32::t_dew_point_from_t_wet_bulb` |
| `PSYCHRO.SI32_T_DEW_POINT_FROM_VAP_PRES` | `t_dry_bulb`: Dry bulb in degC; -100 to 200.<br>`vap_pres`: Vapour pressure in Pa, 0.0014051 to 1555074. | `ricemath_psychro::si32::t_dew_point_from_vap_pres` |
| `PSYCHRO.SI32_T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO` | `enthalpy`: Enthalpy of moist air per mass of dry air, in J/kg.<br>`hum_ratio`: Humidity ratio in kg/kg, 0 or more; floored at 1e-7. | `ricemath_psychro::si32::t_dry_bulb_from_enthalpy_and_hum_ratio` |
| `PSYCHRO.SI32_T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO` | `volume`: Specific volume of moist air, in m3/kg.<br>`hum_ratio`: Humidity ratio in kg/kg, 0 or more; floored at 1e-7.<br>`pressure`: Total pressure in Pa, above 0. | `ricemath_psychro::si32::t_dry_bulb_from_moist_air_volume_and_hum_ratio` |
| `PSYCHRO.SI32_T_KELVIN_FROM_T_CELSIUS` | `t_celsius`: Temperature in degC. | `ricemath_psychro::si32::t_kelvin_from_t_celsius` |
| `PSYCHRO.SI32_T_WET_BULB_FROM_HUM_RATIO` | `t_dry_bulb`: Dry bulb in degC; -100 to 200.<br>`hum_ratio`: Humidity ratio in kg/kg, 0 or more; floored at 1e-7.<br>`pressure`: Total pressure in Pa, above 0. | `ricemath_psychro::si32::t_wet_bulb_from_hum_ratio` |
| `PSYCHRO.SI32_T_WET_BULB_FROM_REL_HUM` | `t_dry_bulb`: Dry bulb in degC; -100 to 200.<br>`rel_hum`: Relative humidity fraction (1), 0 to 1.<br>`pressure`: Total pressure in Pa, above 0. | `ricemath_psychro::si32::t_wet_bulb_from_rel_hum` |
| `PSYCHRO.SI32_T_WET_BULB_FROM_T_DEW_POINT` | `t_dry_bulb`: Dry bulb in degC; -100 to 200.<br>`t_dew_point`: Dew point in degC; -100 to 200.<br>`pressure`: Total pressure in Pa, above 0. | `ricemath_psychro::si32::t_wet_bulb_from_t_dew_point` |
| `PSYCHRO.SI32_VAP_PRES_FROM_HUM_RATIO` | `hum_ratio`: Humidity ratio in kg/kg, 0 or more; floored at 1e-7.<br>`pressure`: Total pressure in Pa, above 0. | `ricemath_psychro::si32::vap_pres_from_hum_ratio` |
| `PSYCHRO.SI32_VAP_PRES_FROM_REL_HUM` | `t_dry_bulb`: Dry bulb in degC; -100 to 200.<br>`rel_hum`: Relative humidity fraction (1), 0 to 1. | `ricemath_psychro::si32::vap_pres_from_rel_hum` |
| `PSYCHRO.SI32_VAP_PRES_FROM_T_DEW_POINT` | `t_dew_point`: Dew point in degC; -100 to 200. | `ricemath_psychro::si32::vap_pres_from_t_dew_point` |
| `PSYCHRO.SI32_VAPOR_PRESSURE_DEFICIT` | `t_dry_bulb`: Dry bulb in degC; -100 to 200.<br>`hum_ratio`: Humidity ratio in kg/kg, 0 or more; floored at 1e-7.<br>`pressure`: Total pressure in Pa, above 0. | `ricemath_psychro::si32::vapor_pressure_deficit` |


## Uncertainty

Existing formulas do not change. Each existing function has a companion with `_U` at the end.
The same name cannot work because a cell holds one number.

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

Available companions:

- `PSYCHRO.CALC_FROM_REL_HUM_U`
- `PSYCHRO.CALC_FROM_T_DEW_POINT_U`
- `PSYCHRO.CALC_FROM_T_WET_BULB_U`
- `PSYCHRO.DEGREE_OF_SATURATION_U`
- `PSYCHRO.DRY_AIR_DENSITY_U`
- `PSYCHRO.DRY_AIR_ENTHALPY_U`
- `PSYCHRO.DRY_AIR_VOLUME_U`
- `PSYCHRO.HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB_U`
- `PSYCHRO.HUM_RATIO_FROM_REL_HUM_U`
- `PSYCHRO.HUM_RATIO_FROM_SPECIFIC_HUM_U`
- `PSYCHRO.HUM_RATIO_FROM_T_DEW_POINT_U`
- `PSYCHRO.HUM_RATIO_FROM_T_WET_BULB_U`
- `PSYCHRO.HUM_RATIO_FROM_VAP_PRES_U`
- `PSYCHRO.MOIST_AIR_DENSITY_U`
- `PSYCHRO.MOIST_AIR_ENTHALPY_U`
- `PSYCHRO.MOIST_AIR_VOLUME_U`
- `PSYCHRO.REL_HUM_FROM_HUM_RATIO_U`
- `PSYCHRO.REL_HUM_FROM_T_DEW_POINT_U`
- `PSYCHRO.REL_HUM_FROM_T_WET_BULB_U`
- `PSYCHRO.REL_HUM_FROM_VAP_PRES_U`
- `PSYCHRO.SAT_AIR_ENTHALPY_U`
- `PSYCHRO.SAT_HUM_RATIO_U`
- `PSYCHRO.SAT_VAP_PRES_U`
- `PSYCHRO.SEA_LEVEL_PRESSURE_U`
- `PSYCHRO.SPECIFIC_HUM_FROM_HUM_RATIO_U`
- `PSYCHRO.STANDARD_ATM_PRESSURE_U`
- `PSYCHRO.STANDARD_ATM_TEMPERATURE_U`
- `PSYCHRO.STATION_PRESSURE_U`
- `PSYCHRO.T_DEW_POINT_FROM_HUM_RATIO_U`
- `PSYCHRO.T_DEW_POINT_FROM_REL_HUM_U`
- `PSYCHRO.T_DEW_POINT_FROM_T_WET_BULB_U`
- `PSYCHRO.T_DEW_POINT_FROM_VAP_PRES_U`
- `PSYCHRO.T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO_U`
- `PSYCHRO.T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO_U`
- `PSYCHRO.T_FAHRENHEIT_FROM_T_RANKINE_U`
- `PSYCHRO.T_RANKINE_FROM_T_FAHRENHEIT_U`
- `PSYCHRO.T_WET_BULB_FROM_HUM_RATIO_U`
- `PSYCHRO.T_WET_BULB_FROM_REL_HUM_U`
- `PSYCHRO.T_WET_BULB_FROM_T_DEW_POINT_U`
- `PSYCHRO.VAP_PRES_FROM_HUM_RATIO_U`
- `PSYCHRO.VAP_PRES_FROM_REL_HUM_U`
- `PSYCHRO.VAP_PRES_FROM_T_DEW_POINT_U`
- `PSYCHRO.VAPOR_PRESSURE_DEFICIT_U`
- `PSYCHRO.SI_CALC_FROM_REL_HUM_U`
- `PSYCHRO.SI_CALC_FROM_T_DEW_POINT_U`
- `PSYCHRO.SI_CALC_FROM_T_WET_BULB_U`
- `PSYCHRO.SI_DEGREE_OF_SATURATION_U`
- `PSYCHRO.SI_DRY_AIR_DENSITY_U`
- `PSYCHRO.SI_DRY_AIR_ENTHALPY_U`
- `PSYCHRO.SI_DRY_AIR_VOLUME_U`
- `PSYCHRO.SI_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB_U`
- `PSYCHRO.SI_HUM_RATIO_FROM_REL_HUM_U`
- `PSYCHRO.SI_HUM_RATIO_FROM_SPECIFIC_HUM_U`
- `PSYCHRO.SI_HUM_RATIO_FROM_T_DEW_POINT_U`
- `PSYCHRO.SI_HUM_RATIO_FROM_T_WET_BULB_U`
- `PSYCHRO.SI_HUM_RATIO_FROM_VAP_PRES_U`
- `PSYCHRO.SI_MOIST_AIR_DENSITY_U`
- `PSYCHRO.SI_MOIST_AIR_ENTHALPY_U`
- `PSYCHRO.SI_MOIST_AIR_VOLUME_U`
- `PSYCHRO.SI_REL_HUM_FROM_HUM_RATIO_U`
- `PSYCHRO.SI_REL_HUM_FROM_T_DEW_POINT_U`
- `PSYCHRO.SI_REL_HUM_FROM_T_WET_BULB_U`
- `PSYCHRO.SI_REL_HUM_FROM_VAP_PRES_U`
- `PSYCHRO.SI_SAT_AIR_ENTHALPY_U`
- `PSYCHRO.SI_SAT_HUM_RATIO_U`
- `PSYCHRO.SI_SAT_VAP_PRES_U`
- `PSYCHRO.SI_SEA_LEVEL_PRESSURE_U`
- `PSYCHRO.SI_SPECIFIC_HUM_FROM_HUM_RATIO_U`
- `PSYCHRO.SI_STANDARD_ATM_PRESSURE_U`
- `PSYCHRO.SI_STANDARD_ATM_TEMPERATURE_U`
- `PSYCHRO.SI_STATION_PRESSURE_U`
- `PSYCHRO.SI_T_CELSIUS_FROM_T_KELVIN_U`
- `PSYCHRO.SI_T_DEW_POINT_FROM_HUM_RATIO_U`
- `PSYCHRO.SI_T_DEW_POINT_FROM_REL_HUM_U`
- `PSYCHRO.SI_T_DEW_POINT_FROM_T_WET_BULB_U`
- `PSYCHRO.SI_T_DEW_POINT_FROM_VAP_PRES_U`
- `PSYCHRO.SI_T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO_U`
- `PSYCHRO.SI_T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO_U`
- `PSYCHRO.SI_T_KELVIN_FROM_T_CELSIUS_U`
- `PSYCHRO.SI_T_WET_BULB_FROM_HUM_RATIO_U`
- `PSYCHRO.SI_T_WET_BULB_FROM_REL_HUM_U`
- `PSYCHRO.SI_T_WET_BULB_FROM_T_DEW_POINT_U`
- `PSYCHRO.SI_VAP_PRES_FROM_HUM_RATIO_U`
- `PSYCHRO.SI_VAP_PRES_FROM_REL_HUM_U`
- `PSYCHRO.SI_VAP_PRES_FROM_T_DEW_POINT_U`
- `PSYCHRO.SI_VAPOR_PRESSURE_DEFICIT_U`
- `PSYCHRO.IP32_CALC_FROM_REL_HUM_U`
- `PSYCHRO.IP32_CALC_FROM_T_DEW_POINT_U`
- `PSYCHRO.IP32_CALC_FROM_T_WET_BULB_U`
- `PSYCHRO.IP32_DEGREE_OF_SATURATION_U`
- `PSYCHRO.IP32_DRY_AIR_DENSITY_U`
- `PSYCHRO.IP32_DRY_AIR_ENTHALPY_U`
- `PSYCHRO.IP32_DRY_AIR_VOLUME_U`
- `PSYCHRO.IP32_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB_U`
- `PSYCHRO.IP32_HUM_RATIO_FROM_REL_HUM_U`
- `PSYCHRO.IP32_HUM_RATIO_FROM_SPECIFIC_HUM_U`
- `PSYCHRO.IP32_HUM_RATIO_FROM_T_DEW_POINT_U`
- `PSYCHRO.IP32_HUM_RATIO_FROM_T_WET_BULB_U`
- `PSYCHRO.IP32_HUM_RATIO_FROM_VAP_PRES_U`
- `PSYCHRO.IP32_MOIST_AIR_DENSITY_U`
- `PSYCHRO.IP32_MOIST_AIR_ENTHALPY_U`
- `PSYCHRO.IP32_MOIST_AIR_VOLUME_U`
- `PSYCHRO.IP32_REL_HUM_FROM_HUM_RATIO_U`
- `PSYCHRO.IP32_REL_HUM_FROM_T_DEW_POINT_U`
- `PSYCHRO.IP32_REL_HUM_FROM_T_WET_BULB_U`
- `PSYCHRO.IP32_REL_HUM_FROM_VAP_PRES_U`
- `PSYCHRO.IP32_SAT_AIR_ENTHALPY_U`
- `PSYCHRO.IP32_SAT_HUM_RATIO_U`
- `PSYCHRO.IP32_SAT_VAP_PRES_U`
- `PSYCHRO.IP32_SEA_LEVEL_PRESSURE_U`
- `PSYCHRO.IP32_SPECIFIC_HUM_FROM_HUM_RATIO_U`
- `PSYCHRO.IP32_STANDARD_ATM_PRESSURE_U`
- `PSYCHRO.IP32_STANDARD_ATM_TEMPERATURE_U`
- `PSYCHRO.IP32_STATION_PRESSURE_U`
- `PSYCHRO.IP32_T_DEW_POINT_FROM_HUM_RATIO_U`
- `PSYCHRO.IP32_T_DEW_POINT_FROM_REL_HUM_U`
- `PSYCHRO.IP32_T_DEW_POINT_FROM_T_WET_BULB_U`
- `PSYCHRO.IP32_T_DEW_POINT_FROM_VAP_PRES_U`
- `PSYCHRO.IP32_T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO_U`
- `PSYCHRO.IP32_T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO_U`
- `PSYCHRO.IP32_T_FAHRENHEIT_FROM_T_RANKINE_U`
- `PSYCHRO.IP32_T_RANKINE_FROM_T_FAHRENHEIT_U`
- `PSYCHRO.IP32_T_WET_BULB_FROM_HUM_RATIO_U`
- `PSYCHRO.IP32_T_WET_BULB_FROM_REL_HUM_U`
- `PSYCHRO.IP32_T_WET_BULB_FROM_T_DEW_POINT_U`
- `PSYCHRO.IP32_VAP_PRES_FROM_HUM_RATIO_U`
- `PSYCHRO.IP32_VAP_PRES_FROM_REL_HUM_U`
- `PSYCHRO.IP32_VAP_PRES_FROM_T_DEW_POINT_U`
- `PSYCHRO.IP32_VAPOR_PRESSURE_DEFICIT_U`
- `PSYCHRO.SI32_CALC_FROM_REL_HUM_U`
- `PSYCHRO.SI32_CALC_FROM_T_DEW_POINT_U`
- `PSYCHRO.SI32_CALC_FROM_T_WET_BULB_U`
- `PSYCHRO.SI32_DEGREE_OF_SATURATION_U`
- `PSYCHRO.SI32_DRY_AIR_DENSITY_U`
- `PSYCHRO.SI32_DRY_AIR_ENTHALPY_U`
- `PSYCHRO.SI32_DRY_AIR_VOLUME_U`
- `PSYCHRO.SI32_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB_U`
- `PSYCHRO.SI32_HUM_RATIO_FROM_REL_HUM_U`
- `PSYCHRO.SI32_HUM_RATIO_FROM_SPECIFIC_HUM_U`
- `PSYCHRO.SI32_HUM_RATIO_FROM_T_DEW_POINT_U`
- `PSYCHRO.SI32_HUM_RATIO_FROM_T_WET_BULB_U`
- `PSYCHRO.SI32_HUM_RATIO_FROM_VAP_PRES_U`
- `PSYCHRO.SI32_MOIST_AIR_DENSITY_U`
- `PSYCHRO.SI32_MOIST_AIR_ENTHALPY_U`
- `PSYCHRO.SI32_MOIST_AIR_VOLUME_U`
- `PSYCHRO.SI32_REL_HUM_FROM_HUM_RATIO_U`
- `PSYCHRO.SI32_REL_HUM_FROM_T_DEW_POINT_U`
- `PSYCHRO.SI32_REL_HUM_FROM_T_WET_BULB_U`
- `PSYCHRO.SI32_REL_HUM_FROM_VAP_PRES_U`
- `PSYCHRO.SI32_SAT_AIR_ENTHALPY_U`
- `PSYCHRO.SI32_SAT_HUM_RATIO_U`
- `PSYCHRO.SI32_SAT_VAP_PRES_U`
- `PSYCHRO.SI32_SEA_LEVEL_PRESSURE_U`
- `PSYCHRO.SI32_SPECIFIC_HUM_FROM_HUM_RATIO_U`
- `PSYCHRO.SI32_STANDARD_ATM_PRESSURE_U`
- `PSYCHRO.SI32_STANDARD_ATM_TEMPERATURE_U`
- `PSYCHRO.SI32_STATION_PRESSURE_U`
- `PSYCHRO.SI32_T_CELSIUS_FROM_T_KELVIN_U`
- `PSYCHRO.SI32_T_DEW_POINT_FROM_HUM_RATIO_U`
- `PSYCHRO.SI32_T_DEW_POINT_FROM_REL_HUM_U`
- `PSYCHRO.SI32_T_DEW_POINT_FROM_T_WET_BULB_U`
- `PSYCHRO.SI32_T_DEW_POINT_FROM_VAP_PRES_U`
- `PSYCHRO.SI32_T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO_U`
- `PSYCHRO.SI32_T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO_U`
- `PSYCHRO.SI32_T_KELVIN_FROM_T_CELSIUS_U`
- `PSYCHRO.SI32_T_WET_BULB_FROM_HUM_RATIO_U`
- `PSYCHRO.SI32_T_WET_BULB_FROM_REL_HUM_U`
- `PSYCHRO.SI32_T_WET_BULB_FROM_T_DEW_POINT_U`
- `PSYCHRO.SI32_VAP_PRES_FROM_HUM_RATIO_U`
- `PSYCHRO.SI32_VAP_PRES_FROM_REL_HUM_U`
- `PSYCHRO.SI32_VAP_PRES_FROM_T_DEW_POINT_U`
- `PSYCHRO.SI32_VAPOR_PRESSURE_DEFICIT_U`

The method is first order. Near a corner, the larger +/- is given with a `near_limit` warning.
See [numbers with an uncertainty](https://github.com/ricemath/ricemath-psychro/blob/main/docs/guide/numbers-with-an-uncertainty.md) for the same terms and worked examples in each language.

## Errors

The add-in maps a failure of the module to an Excel error.

| Module kind | Excel error |
|---|---|
| `out_of_range`, `non_finite`, `inconsistent_inputs`, `no_convergence`, `invalid_input`, `no_value` | `#NUM!` |
| any other kind (for example `unknown_function`) | `#VALUE!` |

The message of the error is the text of the module, for example `hum_ratio_from_rel_hum (si): out_of_range on input rel_hum`. The add-in gives it to Excel with the error.

## How it works

- One shared runtime page, `excel/src/functions.html`, loads `excel/src/register.ts`. The page fetches the wasm module `ricemath_psychro_wasm.wasm` that sits next to it, and calls `setEngine`.
- `excel/src/functions.ts` holds one exported function for each id. Each one calls the wasm wrapper `wasm/js/psychro.js`, which calls the Rust crate. There is no formula in TypeScript.
- `excel/generated/functions.json` is made from the JSDoc of `excel/src/functions.ts` by `node excel/tools/addin.mjs functions-json`. A check makes sure that the file is current.
- The Rust bits are the wasm module of `wasm/` (a plain C ABI, no imports) and the core crate. See `docs/wasm.md`.

## Example

The file is `excel/examples/example.ts`. It loads the module that its first argument names, calls `setEngine`, and prints each formula with the value or the error that a cell shows. Values have 12 significant digits. Run it with:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm32-unknown-unknown/release/ricemath_psychro_wasm.wasm
```

`excel/tests/docs.test.ts` runs it and compares the output with this block.

<!-- expected output of excel/examples/example.ts -->
```text
=PSYCHRO.SAT_VAP_PRES(77) -> 0.459655793986
=PSYCHRO.SI_SAT_VAP_PRES(25) -> 3169.21647014
=PSYCHRO.SI_HUM_RATIO_FROM_REL_HUM(25, 0.5, 101325) -> 0.00988104369075
=PSYCHRO.SI_T_DEW_POINT_FROM_REL_HUM(25, 0.5) -> 13.8639732695
=PSYCHRO.T_WET_BULB_FROM_REL_HUM(77, 0.5, 14.696) -> 64.1960550313
=PSYCHRO.SI_HUM_RATIO_FROM_REL_HUM(25, 1.5, 101325) -> #NUM! hum_ratio_from_rel_hum (si): out_of_range on input rel_hum
=PSYCHRO.NO_SUCH_FUNCTION(1) -> #VALUE! no_such_function (si): unknown_function
```

The source:

```ts
import { readFileSync } from "node:fs";
import { load, PsychroError } from "../../wasm/js/psychro.js";
import { call, setEngine } from "../src/engine.ts";
import * as fns from "../src/functions.ts";

// Usage: node --experimental-strip-types excel/examples/example.ts <module.wasm>
const path = process.argv[2];
if (path === undefined) throw new Error("usage: example.ts <module.wasm>");
setEngine(await load(readFileSync(path)));

// Each row is the text of a formula and the function the add-in runs for it.
const rows: readonly [string, () => number][] = [
  ["=PSYCHRO.SAT_VAP_PRES(77)", () => fns.sat_vap_pres(77)],
  ["=PSYCHRO.SI_SAT_VAP_PRES(25)", () => fns.si_sat_vap_pres(25)],
  [
    "=PSYCHRO.SI_HUM_RATIO_FROM_REL_HUM(25, 0.5, 101325)",
    () => fns.si_hum_ratio_from_rel_hum(25, 0.5, 101325),
  ],
  ["=PSYCHRO.SI_T_DEW_POINT_FROM_REL_HUM(25, 0.5)", () => fns.si_t_dew_point_from_rel_hum(25, 0.5)],
  [
    "=PSYCHRO.T_WET_BULB_FROM_REL_HUM(77, 0.5, 14.696)",
    () => fns.t_wet_bulb_from_rel_hum(77, 0.5, 14.696),
  ],
  // A relative humidity above 1 is out of range.
  [
    "=PSYCHRO.SI_HUM_RATIO_FROM_REL_HUM(25, 1.5, 101325)",
    () => fns.si_hum_ratio_from_rel_hum(25, 1.5, 101325),
  ],
  // A name that the module does not know. No cell can reach this by typing; the mapping is the same.
  [
    "=PSYCHRO.NO_SUCH_FUNCTION(1)",
    (): number =>
      call((): number => {
        throw new PsychroError(100, "unknown_function", "", "no_such_function", "si");
      }),
  ],
];

for (const [formula, run] of rows) {
  try {
    console.log(`${formula} -> ${Number(run().toPrecision(12))}`);
  } catch (error) {
    const { code } = error as { code: string };
    console.log(`${formula} -> ${code} ${(error as Error).message}`);
  }
}
```

## Comfort indices and air processes

The add-in has the 12 comfort functions and the 20 air process functions of the C library. They use the wasm tables `psy_comfort_*` and `psy_process_*` through the JavaScript package (`engine.comfort` and `engine.process`).

How the names map to the C names (the prefix `rm_psychro_` is not written):

- A comfort function has the same name as in C: `HEAT_INDEX_F` is `heat_index_f`. The unit is in the name (`_f` degF, `_c` degC). Relative humidity is a fraction from 0 to 1. `HEAT_INDEX_IN_FITTED_RANGE` gives 1 or 0. `HUMIDEX_BAND` gives the band number 0 to 4.
- An air process function follows the rule of the rest of the add-in: no prefix is IP units (the C name with `_ip`), and the prefix `SI_` is SI units (the C name with `_si`). `PSYCHRO.MIX_STREAMS` is `mix_streams_ip`; `PSYCHRO.SI_MIX_STREAMS` is `mix_streams_si`.
- A process that gives several values returns one row of cells (`MIX_STREAMS`, `COIL_LOADS`, `HUMIDIFY_STEAM`, `HUMIDIFY_ADIABATIC`, `COIL_BYPASS`). The last value of `MIX_STREAMS` is `fog`: 1 when liquid water forms, else 0.
- An invalid input gives `#NUM!`, as for the other functions.

Not in the add-in: the 12 `_f32` forms of the comfort indices of the C header. A worksheet number is a double, and the 32-bit forms give the same result as the double function with a lower precision, so call the double function. The `_u` forms (numbers with an uncertainty) of these functions are in Rust, not in the C library, so the add-in has no `_u` function for them.

### Comfort indices

| Excel name | Arguments | C function |
|---|---|---|
| `PSYCHRO.HEAT_INDEX_F` | `t_f`: Air temperature in degF, inside the fitted range of the formula.<br>`rel_hum`: Relative humidity fraction, 0 to 1. | `rm_psychro_heat_index_f` |
| `PSYCHRO.HEAT_INDEX_C` | `t_c`: Air temperature in degC, inside the fitted range of the formula.<br>`rel_hum`: Relative humidity fraction, 0 to 1. | `rm_psychro_heat_index_c` |
| `PSYCHRO.HEAT_INDEX_F_OR_AIR` | `t_f`: Air temperature in degF.<br>`rel_hum`: Relative humidity fraction, 0 to 1. | `rm_psychro_heat_index_f_or_air` |
| `PSYCHRO.HEAT_INDEX_C_OR_AIR` | `t_c`: Air temperature in degC.<br>`rel_hum`: Relative humidity fraction, 0 to 1. | `rm_psychro_heat_index_c_or_air` |
| `PSYCHRO.HEAT_INDEX_IN_FITTED_RANGE` | `t_f`: Air temperature in degF.<br>`rel_hum`: Relative humidity fraction, 0 to 1. | `rm_psychro_heat_index_in_fitted_range` |
| `PSYCHRO.WIND_CHILL_F` | `t_f`: Air temperature in degF.<br>`v_mph`: Wind speed in miles per hour. | `rm_psychro_wind_chill_f` |
| `PSYCHRO.WIND_CHILL_C` | `t_c`: Air temperature in degC.<br>`v_kmh`: Wind speed in kilometres per hour. | `rm_psychro_wind_chill_c` |
| `PSYCHRO.WIND_CHILL_F_OR_AIR` | `t_f`: Air temperature in degF.<br>`v_mph`: Wind speed in miles per hour. | `rm_psychro_wind_chill_f_or_air` |
| `PSYCHRO.WIND_CHILL_C_OR_AIR` | `t_c`: Air temperature in degC.<br>`v_kmh`: Wind speed in kilometres per hour. | `rm_psychro_wind_chill_c_or_air` |
| `PSYCHRO.HUMIDEX` | `t_c`: Air temperature in degC.<br>`dew_point_c`: Dew-point temperature in degC. | `rm_psychro_humidex` |
| `PSYCHRO.HUMIDEX_FROM_RH` | `t_c`: Air temperature in degC.<br>`rel_hum`: Relative humidity fraction, 0 to 1. | `rm_psychro_humidex_from_rh` |
| `PSYCHRO.HUMIDEX_BAND` | `humidex`: Humidex value. | `rm_psychro_humidex_band` |

### Air processes

Units: IP is degF, lb/s, Btu/lb, psi. SI is degC, kg/s, J/kg, Pa.

| Excel name | Arguments | C function |
|---|---|---|
| `PSYCHRO.MIX_STREAMS` | `m1`: Dry-air mass flow of stream 1, in lb/s.<br>`t1`: Dry-bulb temperature of stream 1, in degF.<br>`w1`: Humidity ratio of stream 1, in kg/kg.<br>`m2`: Dry-air mass flow of stream 2, in lb/s.<br>`t2`: Dry-bulb temperature of stream 2, in degF.<br>`w2`: Humidity ratio of stream 2, in kg/kg.<br>`pressure`: Total pressure in psi, above 0. | `rm_psychro_mix_streams_ip` |
| `PSYCHRO.MIX_FRACTION_FOR_TEMPERATURE` | `t1`: Dry-bulb temperature of stream 1, in degF.<br>`w1`: Humidity ratio of stream 1, in kg/kg.<br>`t2`: Dry-bulb temperature of stream 2, in degF.<br>`w2`: Humidity ratio of stream 2, in kg/kg.<br>`t_target`: Target dry-bulb temperature, in degF.<br>`pressure`: Total pressure in psi, above 0. | `rm_psychro_mix_fraction_for_temperature_ip` |
| `PSYCHRO.MIX_FRACTION_FOR_HUMIDITY` | `w1`: Humidity ratio of stream 1, in kg/kg.<br>`w2`: Humidity ratio of stream 2, in kg/kg.<br>`w_target`: Target humidity ratio, in kg/kg. | `rm_psychro_mix_fraction_for_humidity_ip` |
| `PSYCHRO.SENSIBLE_HEAT` | `m`: Dry-air mass flow, in lb/s.<br>`t_in`: Inlet dry-bulb temperature, in degF.<br>`t_out`: Outlet dry-bulb temperature, in degF.<br>`w`: Humidity ratio, in kg/kg.<br>`pressure`: Total pressure in psi, above 0. | `rm_psychro_sensible_heat_ip` |
| `PSYCHRO.COIL_LOADS` | `m`: Dry-air mass flow, in lb/s.<br>`t_in`: Inlet dry-bulb temperature, in degF.<br>`w_in`: Inlet humidity ratio, in kg/kg.<br>`t_out`: Outlet dry-bulb temperature, in degF.<br>`w_out`: Outlet humidity ratio, in kg/kg.<br>`t_condensate`: Condensate temperature, in degF. | `rm_psychro_coil_loads_ip` |
| `PSYCHRO.HUMIDIFY_STEAM` | `m`: Dry-air mass flow, in lb/s.<br>`t_in`: Inlet dry-bulb temperature, in degF.<br>`w_in`: Inlet humidity ratio, in kg/kg.<br>`steam_flow`: Steam mass flow, in lb/s.<br>`steam_enthalpy`: Steam enthalpy, in Btu/lb.<br>`pressure`: Total pressure in psi, above 0. | `rm_psychro_humidify_steam_ip` |
| `PSYCHRO.HUMIDIFY_ADIABATIC` | `t_in`: Inlet dry-bulb temperature, in degF.<br>`w_in`: Inlet humidity ratio, in kg/kg.<br>`effectiveness`: Saturation effectiveness, 0 to 1.<br>`pressure`: Total pressure in psi, above 0. | `rm_psychro_humidify_adiabatic_ip` |
| `PSYCHRO.COIL_BYPASS` | `t_in`: Inlet dry-bulb temperature, in degF.<br>`w_in`: Inlet humidity ratio, in kg/kg.<br>`t_apparatus_dew_point`: Apparatus dew-point temperature, in degF.<br>`bypass_factor`: Bypass factor, 0 to 1.<br>`pressure`: Total pressure in psi, above 0. | `rm_psychro_coil_bypass_ip` |
| `PSYCHRO.BYPASS_FACTOR_OF` | `h_in`: Inlet enthalpy, in Btu/lb.<br>`h_out`: Outlet enthalpy, in Btu/lb.<br>`h_adp`: Enthalpy at the apparatus dew point, in Btu/lb. | `rm_psychro_bypass_factor_of_ip` |
| `PSYCHRO.DRY_AIR_MASS_FLOW` | `volume_flow`: Volume flow, in ft3/s.<br>`t`: Dry-bulb temperature, in degF.<br>`w`: Humidity ratio, in kg/kg.<br>`pressure`: Total pressure in psi, above 0. | `rm_psychro_dry_air_mass_flow_ip` |
| `PSYCHRO.SI_MIX_STREAMS` | `m1`: Dry-air mass flow of stream 1, in kg/s.<br>`t1`: Dry-bulb temperature of stream 1, in degC.<br>`w1`: Humidity ratio of stream 1, in kg/kg.<br>`m2`: Dry-air mass flow of stream 2, in kg/s.<br>`t2`: Dry-bulb temperature of stream 2, in degC.<br>`w2`: Humidity ratio of stream 2, in kg/kg.<br>`pressure`: Total pressure in Pa, above 0. | `rm_psychro_mix_streams_si` |
| `PSYCHRO.SI_MIX_FRACTION_FOR_TEMPERATURE` | `t1`: Dry-bulb temperature of stream 1, in degC.<br>`w1`: Humidity ratio of stream 1, in kg/kg.<br>`t2`: Dry-bulb temperature of stream 2, in degC.<br>`w2`: Humidity ratio of stream 2, in kg/kg.<br>`t_target`: Target dry-bulb temperature, in degC.<br>`pressure`: Total pressure in Pa, above 0. | `rm_psychro_mix_fraction_for_temperature_si` |
| `PSYCHRO.SI_MIX_FRACTION_FOR_HUMIDITY` | `w1`: Humidity ratio of stream 1, in kg/kg.<br>`w2`: Humidity ratio of stream 2, in kg/kg.<br>`w_target`: Target humidity ratio, in kg/kg. | `rm_psychro_mix_fraction_for_humidity_si` |
| `PSYCHRO.SI_SENSIBLE_HEAT` | `m`: Dry-air mass flow, in kg/s.<br>`t_in`: Inlet dry-bulb temperature, in degC.<br>`t_out`: Outlet dry-bulb temperature, in degC.<br>`w`: Humidity ratio, in kg/kg.<br>`pressure`: Total pressure in Pa, above 0. | `rm_psychro_sensible_heat_si` |
| `PSYCHRO.SI_COIL_LOADS` | `m`: Dry-air mass flow, in kg/s.<br>`t_in`: Inlet dry-bulb temperature, in degC.<br>`w_in`: Inlet humidity ratio, in kg/kg.<br>`t_out`: Outlet dry-bulb temperature, in degC.<br>`w_out`: Outlet humidity ratio, in kg/kg.<br>`t_condensate`: Condensate temperature, in degC. | `rm_psychro_coil_loads_si` |
| `PSYCHRO.SI_HUMIDIFY_STEAM` | `m`: Dry-air mass flow, in kg/s.<br>`t_in`: Inlet dry-bulb temperature, in degC.<br>`w_in`: Inlet humidity ratio, in kg/kg.<br>`steam_flow`: Steam mass flow, in kg/s.<br>`steam_enthalpy`: Steam enthalpy, in J/kg.<br>`pressure`: Total pressure in Pa, above 0. | `rm_psychro_humidify_steam_si` |
| `PSYCHRO.SI_HUMIDIFY_ADIABATIC` | `t_in`: Inlet dry-bulb temperature, in degC.<br>`w_in`: Inlet humidity ratio, in kg/kg.<br>`effectiveness`: Saturation effectiveness, 0 to 1.<br>`pressure`: Total pressure in Pa, above 0. | `rm_psychro_humidify_adiabatic_si` |
| `PSYCHRO.SI_COIL_BYPASS` | `t_in`: Inlet dry-bulb temperature, in degC.<br>`w_in`: Inlet humidity ratio, in kg/kg.<br>`t_apparatus_dew_point`: Apparatus dew-point temperature, in degC.<br>`bypass_factor`: Bypass factor, 0 to 1.<br>`pressure`: Total pressure in Pa, above 0. | `rm_psychro_coil_bypass_si` |
| `PSYCHRO.SI_BYPASS_FACTOR_OF` | `h_in`: Inlet enthalpy, in J/kg.<br>`h_out`: Outlet enthalpy, in J/kg.<br>`h_adp`: Enthalpy at the apparatus dew point, in J/kg. | `rm_psychro_bypass_factor_of_si` |
| `PSYCHRO.SI_DRY_AIR_MASS_FLOW` | `volume_flow`: Volume flow, in m3/s.<br>`t`: Dry-bulb temperature, in degC.<br>`w`: Humidity ratio, in kg/kg.<br>`pressure`: Total pressure in Pa, above 0. | `rm_psychro_dry_air_mass_flow_si` |

The functions `heat_index_f_u`, `heat_index_c_u`, `wind_chill_f_u`, `wind_chill_c_u`, `humidex_u`, `humidex_from_rh_u`, `mix_streams_u` and `coil_loads_u` are in the add-in (see the last section of this page). They are not in the XLL. Use the C library for the uncertainty forms in the XLL.

## Comfort indices and air processes with an uncertainty

These 8 functions are in the add-in. They use the same convention: nominal inputs first,
then their standard deviations in the same order, and a blank cell means exact. The result spills
into two columns: value, std_dev (no note column). `MIX_STREAMS_U` and `COIL_LOADS_U` have one row
for each output. Only the comfort functions take a last input `fit_uncertainty`; the heat index,
wind chill and humidex functions give an error when it is negative. `MIX_STREAMS_U` takes `pressure`
as a plain number after the six nominal inputs. All process inputs are in SI units. An invalid
input gives the usual Excel error. No function of this group takes a callback, so none is left out.

- `PSYCHRO.HEAT_INDEX_F_U`
- `PSYCHRO.HEAT_INDEX_C_U`
- `PSYCHRO.WIND_CHILL_F_U`
- `PSYCHRO.WIND_CHILL_C_U`
- `PSYCHRO.HUMIDEX_U`
- `PSYCHRO.HUMIDEX_FROM_RH_U`
- `PSYCHRO.MIX_STREAMS_U`
- `PSYCHRO.COIL_LOADS_U`

## Function descriptions

### t_kelvin_from_t_celsius

**In plain words:** Changes a temperature from degrees Celsius to kelvin. Use it when a formula needs absolute temperature.

### t_celsius_from_t_kelvin

**In plain words:** Changes a temperature from kelvin to degrees Celsius. Use it to show an absolute temperature in a common scale.

### t_rankine_from_t_fahrenheit

**In plain words:** Changes a temperature from degrees Fahrenheit to degrees Rankine. Use it for work in inch-pound (IP) units.

### t_fahrenheit_from_t_rankine

**In plain words:** Changes a temperature from degrees Rankine to degrees Fahrenheit. Use it to show an absolute IP temperature in a common scale.

### sat_vap_pres

**In plain words:** Tells you the most water vapour that air can hold at a given temperature, written as a pressure. Use it as the base of most humidity work.

### vap_pres_from_rel_hum

**In plain words:** Tells you how much water vapour the air holds, as a pressure, when you know the temperature and the relative humidity. Use it when a sensor gives relative humidity.

### rel_hum_from_vap_pres

**In plain words:** Tells you how full of water the air is, as a fraction, when you know the vapour pressure. Use it to show a humidity that people know.

### vap_pres_from_t_dew_point

**In plain words:** Tells you how much water vapour the air holds when you know its dew point. Use it when a dew-point sensor is your source.

### vap_pres_from_hum_ratio

**In plain words:** Tells you the vapour pressure of the air when you know the humidity ratio and the air pressure. Use it to move from a mass view to a pressure view of the water.

### vapor_pressure_deficit

**In plain words:** Tells you how much more water vapour the air could still take. Use it for plants, drying and other work where dryness of the air matters.

### hum_ratio_from_vap_pres

**In plain words:** Tells you how many kg of water the air holds for each kg of dry air, when you know the vapour pressure. Use it to move from a pressure view to a mass view.

### hum_ratio_from_rel_hum

**In plain words:** Tells you how many kg of water the air holds for each kg of dry air, when you know the temperature, the relative humidity and the pressure. Use it when a sensor gives relative humidity.

### rel_hum_from_hum_ratio

**In plain words:** Tells you the relative humidity when you know how much water the air holds by mass. Use it to show a humidity that people know.

### hum_ratio_from_t_dew_point

**In plain words:** Tells you the humidity ratio of the air when you know its dew point and the pressure. Use it when a dew-point sensor is your source.

### hum_ratio_from_t_wet_bulb

**In plain words:** Tells you the humidity ratio when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

### specific_hum_from_hum_ratio

**In plain words:** Changes a humidity ratio into a specific humidity. The first counts water per kg of dry air. The second counts water per kg of moist air.

### hum_ratio_from_specific_hum

**In plain words:** Changes a specific humidity into a humidity ratio. Use it when your data counts water per kg of moist air.

### sat_hum_ratio

**In plain words:** Tells you the most water that air can carry, in kg per kg of dry air, at a given temperature and pressure. Use it to know when air is full.

### degree_of_saturation

**In plain words:** Tells you how full of water the air is, compared with full air at the same temperature and pressure. The answer is 0 for dry air and 1 for full air.

### t_dew_point_from_rel_hum

**In plain words:** Tells you the temperature at which the air starts to drop water, when you know the temperature and the relative humidity. Use it to check if a wall or a pipe will get wet.

### t_dew_point_from_vap_pres

**In plain words:** Tells you the dew point when you know the vapour pressure. Use it when your data is a pressure of water vapour.

### t_dew_point_from_hum_ratio

**In plain words:** Tells you the dew point when you know how much water the air holds by mass. Use it when your data is a humidity ratio.

### t_dew_point_from_t_wet_bulb

**In plain words:** Tells you the dew point when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

### t_wet_bulb_from_rel_hum

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know the temperature, the relative humidity and the pressure. Use it for cooling and heat-stress work.

### t_wet_bulb_from_hum_ratio

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know how much water the air holds by mass. Use it when your data is a humidity ratio.

### t_wet_bulb_from_t_dew_point

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know the dew point. Use it when a dew-point sensor is your source.

### rel_hum_from_t_dew_point

**In plain words:** Tells you the relative humidity when you know the air temperature and the dew point. Use it to turn a dew-point reading into a humidity that people know.

### rel_hum_from_t_wet_bulb

**In plain words:** Tells you the relative humidity when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it with a wet-bulb thermometer.

### dry_air_enthalpy

**In plain words:** Tells you the heat content of 1 kg of dry air at a temperature. Use it to size heating or cooling.

### dry_air_volume

**In plain words:** Tells you how much space 1 kg of dry air takes, at a temperature and a pressure. Use it to size fans and ducts.

### dry_air_density

**In plain words:** Tells you the mass of 1 m3 of dry air, at a temperature and a pressure. Use it to turn an air flow in volume into a flow in mass.

### moist_air_enthalpy

**In plain words:** Tells you the heat content of moist air, for each kg of dry air in it. Use it to size heating, cooling and drying.

### t_dry_bulb_from_enthalpy_and_hum_ratio

**In plain words:** Tells you the air temperature when you know the heat content and the humidity ratio. Use it to undo a moist-air enthalpy calculation.

### hum_ratio_from_enthalpy_and_t_dry_bulb

**In plain words:** Tells you the humidity ratio when you know the heat content and the air temperature. Use it to undo a moist-air enthalpy calculation.

### moist_air_volume

**In plain words:** Tells you how much space moist air takes, for each kg of dry air in it. Use it to size fans and ducts.

### t_dry_bulb_from_moist_air_volume_and_hum_ratio

**In plain words:** Tells you the air temperature when you know the volume of the air and the humidity ratio. Use it to undo a moist-air volume calculation.

### moist_air_density

**In plain words:** Tells you the mass of 1 m3 of moist air, water included. Use it to turn an air flow in volume into a flow in mass.

### sat_air_enthalpy

**In plain words:** Tells you the heat content of air that is full of water, at a given temperature and pressure. Use it for cooling-coil and drying work.

### standard_atm_pressure

**In plain words:** Tells you the air pressure of a standard atmosphere at a height above sea level. Use it when you have no barometer reading.

### standard_atm_temperature

**In plain words:** Tells you the air temperature of a standard atmosphere at a height above sea level. Use it as a default when you have no measured temperature.

### station_pressure

**In plain words:** Tells you the pressure that a barometer shows at your height, when you know the sea-level pressure of a weather report. It is the reverse of `sea_level_pressure`.

### sea_level_pressure

**In plain words:** Tells you what the pressure would be at sea level, when you know the pressure at your height. Use it to compare readings from places at different heights.

### calc_from_rel_hum

**In plain words:** Gives you the whole moist-air state in one call, when you know the temperature, the relative humidity and the pressure. Use it when you need many properties at once.

### calc_from_t_dew_point

**In plain words:** Gives you the whole moist-air state in one call, when you know the temperature, the dew point and the pressure. Use it when you need many properties at once.

### calc_from_t_wet_bulb

**In plain words:** Gives you the whole moist-air state in one call, when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you need many properties at once.

## Technical notes

### Lint and tests

The gate runs these Excel steps. They need no Excel:

- `node excel/tools/addin.mjs functions-json --check`: the JSON matches the JSDoc.
- `tsc --strict --noEmit` over `excel/` and over `excel/tests/*.test.ts`.
- `eslint` (typescript-eslint strict) and `prettier --check`.
- `node excel/tools/addin.mjs check-manifest`.
- `node --experimental-strip-types --test excel/tests/*.test.ts` with `RICEMATH_PSYCHRO_WASM` set to the wasm module.
- `node excel/tools/addin.mjs build target/excel/dist`.

The gate never runs `npm install`. Install the tools once on the host:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

A lint exception names the rule and gives a reason:

```ts
// eslint-disable-next-line <rule> -- <reason>
```

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-psychro/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-psychro/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
