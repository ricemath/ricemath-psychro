# psychro for LibreOffice Calc

Calc functions for psychrometrics (dew point, wet bulb, humidity ratio, enthalpy, pressure) in
IP units. The functions call the C library of this repository through `ctypes`. The extension
is one `.oxt` file.

## Install

1. Get the `.oxt` file for your platform (see "Build").
2. In Calc, choose Tools > Extension Manager > Add, and pick the file.
3. Restart LibreOffice.

## Example

Type `=PSYCHRO_SAT_VAP_PRES(70)` in a cell: the saturation vapour pressure in psi at 70 degF.
A function with several results (the `PSYCHRO_CALC_FROM_*` functions) returns one row of cells;
enter it as an array formula.

In a flat `.fods` file the internal name is needed, in upper case:
`of:=COM.RICEMATH.PSYCHRO.ADDIN.SATVAPPRES(21)`. The display name works for a person who types it.
An argument that is left out is an error. A range comes as rows of cells; the function maps over it.

## Errors

A UNO exception shows only a number code in a cell. So when the library rejects an input, the
cell holds a text that starts with `#`, the kind of error and the argument, for example
`#OUT_OF_RANGE: t_dry_bulb`.

## Build

```
python3 -I tools/gen_libreoffice.py
python3 -I tools/build_oxt.py --lib linux-x86_64=target/release/libricemath_psychro_capi.so --out target/libreoffice/psychro.oxt
```

`build_oxt.py` names the platforms for which no library file was given. The bridge needs
Python 3.8 or later and the standard library only. The library is loaded once.

## Functions

<!-- functions:start (written by tools/gen_libreoffice.py) -->

| Function | Arguments | Result |
|---|---|---|
| `PSYCHRO_CALC_FROM_REL_HUM` | t_dry_bulb, rel_hum, pressure | one row of cells: hum_ratio, t_wet_bulb, t_dew_point, vap_pres, moist_air_enthalpy, moist_air_volume, degree_of_saturation |
| `PSYCHRO_CALC_FROM_T_DEW_POINT` | t_dry_bulb, t_dew_point, pressure | one row of cells: hum_ratio, t_wet_bulb, rel_hum, vap_pres, moist_air_enthalpy, moist_air_volume, degree_of_saturation |
| `PSYCHRO_CALC_FROM_T_WET_BULB` | t_dry_bulb, t_wet_bulb, pressure | one row of cells: hum_ratio, t_dew_point, rel_hum, vap_pres, moist_air_enthalpy, moist_air_volume, degree_of_saturation |
| `PSYCHRO_DEGREE_OF_SATURATION` | t_dry_bulb, hum_ratio, pressure | degree_of_saturation |
| `PSYCHRO_DRY_AIR_DENSITY` | t_dry_bulb, pressure | dry_air_density |
| `PSYCHRO_DRY_AIR_ENTHALPY` | t_dry_bulb | dry_air_enthalpy |
| `PSYCHRO_DRY_AIR_VOLUME` | t_dry_bulb, pressure | dry_air_volume |
| `PSYCHRO_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB` | enthalpy, t_dry_bulb | hum_ratio |
| `PSYCHRO_HUM_RATIO_FROM_REL_HUM` | t_dry_bulb, rel_hum, pressure | hum_ratio |
| `PSYCHRO_HUM_RATIO_FROM_SPECIFIC_HUM` | specific_hum | hum_ratio |
| `PSYCHRO_HUM_RATIO_FROM_T_DEW_POINT` | t_dew_point, pressure | hum_ratio |
| `PSYCHRO_HUM_RATIO_FROM_T_WET_BULB` | t_dry_bulb, t_wet_bulb, pressure | hum_ratio |
| `PSYCHRO_HUM_RATIO_FROM_VAP_PRES` | vap_pres, pressure | hum_ratio |
| `PSYCHRO_MOIST_AIR_DENSITY` | t_dry_bulb, hum_ratio, pressure | moist_air_density |
| `PSYCHRO_MOIST_AIR_ENTHALPY` | t_dry_bulb, hum_ratio | moist_air_enthalpy |
| `PSYCHRO_MOIST_AIR_VOLUME` | t_dry_bulb, hum_ratio, pressure | moist_air_volume |
| `PSYCHRO_REL_HUM_FROM_HUM_RATIO` | t_dry_bulb, hum_ratio, pressure | rel_hum |
| `PSYCHRO_REL_HUM_FROM_T_DEW_POINT` | t_dry_bulb, t_dew_point | rel_hum |
| `PSYCHRO_REL_HUM_FROM_T_WET_BULB` | t_dry_bulb, t_wet_bulb, pressure | rel_hum |
| `PSYCHRO_REL_HUM_FROM_VAP_PRES` | t_dry_bulb, vap_pres | rel_hum |
| `PSYCHRO_SAT_AIR_ENTHALPY` | t_dry_bulb, pressure | sat_air_enthalpy |
| `PSYCHRO_SAT_HUM_RATIO` | t_dry_bulb, pressure | sat_hum_ratio |
| `PSYCHRO_SAT_VAP_PRES` | t_dry_bulb | sat_vap_pres |
| `PSYCHRO_SEA_LEVEL_PRESSURE` | station_pressure, altitude, t_dry_bulb | sea_level_pressure |
| `PSYCHRO_SPECIFIC_HUM_FROM_HUM_RATIO` | hum_ratio | specific_hum |
| `PSYCHRO_STANDARD_ATM_PRESSURE` | altitude | standard_atm_pressure |
| `PSYCHRO_STANDARD_ATM_TEMPERATURE` | altitude | standard_atm_temperature |
| `PSYCHRO_STATION_PRESSURE` | sea_level_pressure, altitude, t_dry_bulb | station_pressure |
| `PSYCHRO_T_DEW_POINT_FROM_HUM_RATIO` | t_dry_bulb, hum_ratio, pressure | t_dew_point |
| `PSYCHRO_T_DEW_POINT_FROM_REL_HUM` | t_dry_bulb, rel_hum | t_dew_point |
| `PSYCHRO_T_DEW_POINT_FROM_T_WET_BULB` | t_dry_bulb, t_wet_bulb, pressure | t_dew_point |
| `PSYCHRO_T_DEW_POINT_FROM_VAP_PRES` | t_dry_bulb, vap_pres | t_dew_point |
| `PSYCHRO_T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO` | enthalpy, hum_ratio | t_dry_bulb |
| `PSYCHRO_T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO` | volume, hum_ratio, pressure | t_dry_bulb |
| `PSYCHRO_T_FAHRENHEIT_FROM_T_RANKINE` | t_rankine | t_fahrenheit |
| `PSYCHRO_T_RANKINE_FROM_T_FAHRENHEIT` | t_fahrenheit | t_rankine |
| `PSYCHRO_T_WET_BULB_FROM_HUM_RATIO` | t_dry_bulb, hum_ratio, pressure | t_wet_bulb |
| `PSYCHRO_T_WET_BULB_FROM_REL_HUM` | t_dry_bulb, rel_hum, pressure | t_wet_bulb |
| `PSYCHRO_T_WET_BULB_FROM_T_DEW_POINT` | t_dry_bulb, t_dew_point, pressure | t_wet_bulb |
| `PSYCHRO_VAP_PRES_FROM_HUM_RATIO` | hum_ratio, pressure | vap_pres |
| `PSYCHRO_VAP_PRES_FROM_REL_HUM` | t_dry_bulb, rel_hum | vap_pres |
| `PSYCHRO_VAP_PRES_FROM_T_DEW_POINT` | t_dew_point | vap_pres |
| `PSYCHRO_VAPOR_PRESSURE_DEFICIT` | t_dry_bulb, hum_ratio, pressure | vapor_pressure_deficit |

Functions of the Excel list that this extension does not offer:

- 53 functions (SI_CALC_FROM_REL_HUM and others): SI unit variant: the extension offers the IP functions only (limit of 50 functions).
- 22 functions (HEAT_INDEX_F and others): no IP symbol with this name in the C header.
- 86 functions (IP32_CALC_FROM_REL_HUM and others): single precision (f32) variant: Calc works in double precision.
- 172 functions (CALC_FROM_REL_HUM_U and others): uncertainty variant: it returns a value with an uncertainty, not one cell.

<!-- functions:end -->

## Licence

MIT or Apache-2.0, at your option (see `LICENSE-MIT` and `LICENSE-APACHE`).
