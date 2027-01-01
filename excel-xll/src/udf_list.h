/* One line for each UDF:
 * X(name, id, shape, argument names, function help, help of each argument); name is the C
 * function without rm_psychro_, id the Excel name after PSYCHRO. Shapes: B1R1, B2R1, B3R1 one
 * value from 1, 2 or 3 inputs; B3R7 a row of 7 from 3 inputs. I1R1 and I2R1
 * convert an integer result to one Excel number from 1 or 2 double inputs.
 * BnRm process shapes take n doubles and return m columns, flattening C structs
 * in field order (fog becomes 0 or 1). TYPE_ is the registration text. */
#ifndef RICEMATH_PSYCHRO_UDF_LIST_H
#define RICEMATH_PSYCHRO_UDF_LIST_H
#define COUNT_I1R1 1
#define COUNT_I2R1 1
#define NARGS_I1R1 1
#define NARGS_I2R1 2
#define TYPE_I1R1 "QB$"
#define TYPE_I2R1 "QBB$"
#define COUNT_B4R1 1
#define NARGS_B4R1 4
#define TYPE_B4R1 "QBBBB$"
#define COUNT_B5R1 1
#define NARGS_B5R1 5
#define TYPE_B5R1 "QBBBBB$"
#define COUNT_B6R1 1
#define NARGS_B6R1 6
#define TYPE_B6R1 "QBBBBBB$"
#define COUNT_B7R6 6
#define NARGS_B7R6 7
#define TYPE_B7R6 "QBBBBBBB$"
#define COUNT_B6R5 5
#define NARGS_B6R5 6
#define TYPE_B6R5 "QBBBBBB$"
#define COUNT_B6R4 4
#define NARGS_B6R4 6
#define TYPE_B6R4 "QBBBBBB$"
#define COUNT_B4R4 4
#define NARGS_B4R4 4
#define TYPE_B4R4 "QBBBB$"
#define COUNT_B5R4 4
#define NARGS_B5R4 5
#define TYPE_B5R4 "QBBBBB$"
#define COUNT_B1R1 1
#define COUNT_B2R1 1
#define COUNT_B3R1 1
#define COUNT_B3R7 7
#define COUNT_F1R1 1
#define COUNT_F2R1 1
#define COUNT_F3R1 1
#define COUNT_F3R7 7
#define NARGS_B1R1 1
#define NARGS_B2R1 2
#define NARGS_B3R1 3
#define NARGS_B3R7 3
#define NARGS_F1R1 1
#define NARGS_F2R1 2
#define NARGS_F3R1 3
#define NARGS_F3R7 3
#define TYPE_B1R1 "QB$"
#define TYPE_B2R1 "QBB$"
#define TYPE_B3R1 "QBBB$"
#define TYPE_B3R7 "QBBB$"
#define TYPE_F1R1 "QB$"
#define TYPE_F2R1 "QBB$"
#define TYPE_F3R1 "QBBB$"
#define TYPE_F3R7 "QBBB$"
#define CALL_B1R1(name, v, out) rm_psychro_##name((v)[0], &(out)[0])
#define CALL_B2R1(name, v, out) rm_psychro_##name((v)[0], (v)[1], &(out)[0])
#define CALL_B3R1(name, v, out) rm_psychro_##name((v)[0], (v)[1], (v)[2], &(out)[0])
#define CALL_B3R7(name, v, out)                                                                          \
    rm_psychro_##name((v)[0], (v)[1], (v)[2], &(out)[0], &(out)[1], &(out)[2], &(out)[3], &(out)[4], \
                      &(out)[5], &(out)[6])

/* The f32 shapes: the C function writes floats to `fl`; widen copies them to the doubles `out`. */
#include <stdint.h>
static inline int32_t widen(int32_t status, const float *fl, double *out, int count) {
    for (int i = 0; i < count; ++i) {
        out[i] = (double)fl[i];
    }
    return status;
}
#define CALL_F1R1(name, v, out) widen(rm_psychro_##name((float)(v)[0], &fl[0]), fl, out, COUNT_F1R1)
#define CALL_F2R1(name, v, out) \
    widen(rm_psychro_##name((float)(v)[0], (float)(v)[1], &fl[0]), fl, out, COUNT_F2R1)
#define CALL_F3R1(name, v, out) \
    widen(rm_psychro_##name((float)(v)[0], (float)(v)[1], (float)(v)[2], &fl[0]), fl, out, COUNT_F3R1)
#define CALL_F3R7(name, v, out)                                                                      \
    widen(rm_psychro_##name((float)(v)[0], (float)(v)[1], (float)(v)[2], &fl[0], &fl[1], &fl[2],  \
                            &fl[3], &fl[4], &fl[5], &fl[6]),                                      \
          fl, out, COUNT_F3R7)

#define XLL_CORE_UDF_LIST(X)                                                                                                      \
    X(calc_from_rel_hum_ip, "CALC_FROM_REL_HUM", B3R7, "t_dry_bulb,rel_hum,pressure", "All IP moist-air properties from relative humidity. Row: hum_ratio lb/lb, t_wet_bulb degF, t_dew_point degF, vap_pres psi, enthalpy Btu/lb, volume ft3/lb, degree_of_saturation.", "Dry-bulb temperature in degF, -148 to 392.", "Relative humidity fraction, 0 to 1.", "Total pressure in psi, above 0.") \
    X(calc_from_t_dew_point_ip, "CALC_FROM_T_DEW_POINT", B3R7, "t_dry_bulb,t_dew_point,pressure", "All IP moist-air properties from dew-point temperature. Row: hum_ratio lb/lb, t_wet_bulb degF, rel_hum, vap_pres psi, enthalpy Btu/lb, volume ft3/lb, degree_of_saturation.", "Dry-bulb temperature in degF, -148 to 392.", "Dew-point temperature in degF, -148 to 392, at most the dry bulb.", "Total pressure in psi, above 0.") \
    X(calc_from_t_wet_bulb_ip, "CALC_FROM_T_WET_BULB", B3R7, "t_dry_bulb,t_wet_bulb,pressure", "All IP moist-air properties from wet-bulb temperature. Row: hum_ratio lb/lb, t_dew_point degF, rel_hum, vap_pres psi, enthalpy Btu/lb, volume ft3/lb, degree_of_saturation.", "Dry-bulb temperature in degF, -148 to 392.", "Wet-bulb temperature in degF, -148 to 392, at most the dry bulb.", "Total pressure in psi, above 0.") \
    X(degree_of_saturation_ip, "DEGREE_OF_SATURATION", B3R1, "t_dry_bulb,hum_ratio,pressure", "IP humidity ratio divided by saturated humidity ratio. Returns degree of saturation, dimensionless (1).", "Dry-bulb temperature in degF, -148 to 392.", "Humidity ratio in lb/lb, 0 or more; floored at 1e-7.", "Total pressure in psi, above 0.") \
    X(dry_air_density_ip, "DRY_AIR_DENSITY", B2R1, "t_dry_bulb,pressure", "Density of dry air. Returns lb/ft3.", "Dry-bulb temperature in degF.", "Total pressure in psi, above 0.", NULL) \
    X(dry_air_enthalpy_ip, "DRY_AIR_ENTHALPY", B1R1, "t_dry_bulb", "Enthalpy of dry air. Returns Btu/lb.", "Dry-bulb temperature in degF.", NULL, NULL) \
    X(dry_air_volume_ip, "DRY_AIR_VOLUME", B2R1, "t_dry_bulb,pressure", "Specific volume of dry air. Returns ft3/lb.", "Dry-bulb temperature in degF.", "Total pressure in psi, above 0.", NULL) \
    X(hum_ratio_from_enthalpy_and_t_dry_bulb_ip, "HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB", B2R1, "enthalpy,t_dry_bulb", "Humidity ratio from enthalpy and dry-bulb temperature. Returns lb/lb.", "Enthalpy in Btu/lb.", "Dry-bulb temperature in degF.", NULL) \
    X(hum_ratio_from_rel_hum_ip, "HUM_RATIO_FROM_REL_HUM", B3R1, "t_dry_bulb,rel_hum,pressure", "Humidity ratio from relative humidity. Returns lb/lb.", "Dry-bulb temperature in degF, -148 to 392.", "Relative humidity fraction, 0 to 1.", "Total pressure in psi, above 0.") \
    X(hum_ratio_from_specific_hum_ip, "HUM_RATIO_FROM_SPECIFIC_HUM", B1R1, "specific_hum", "Humidity ratio from specific humidity. Returns lb/lb.", "Specific humidity in lb/lb, 0 to below 1.", NULL, NULL) \
    X(hum_ratio_from_t_dew_point_ip, "HUM_RATIO_FROM_T_DEW_POINT", B2R1, "t_dew_point,pressure", "Humidity ratio from dew-point temperature. Returns lb/lb.", "Dew-point temperature in degF, -148 to 392.", "Total pressure in psi, above 0.", NULL) \
    X(hum_ratio_from_t_wet_bulb_ip, "HUM_RATIO_FROM_T_WET_BULB", B3R1, "t_dry_bulb,t_wet_bulb,pressure", "Humidity ratio from wet-bulb temperature. Returns lb/lb.", "Dry-bulb temperature in degF, -148 to 392.", "Wet-bulb temperature in degF, at most the dry bulb.", "Total pressure in psi, above 0.") \
    X(hum_ratio_from_vap_pres_ip, "HUM_RATIO_FROM_VAP_PRES", B2R1, "vap_pres,pressure", "Humidity ratio from vapour pressure. Returns lb/lb.", "Vapour pressure in psi, 0 or more.", "Total pressure in psi, above the vapour pressure.", NULL) \
    X(moist_air_density_ip, "MOIST_AIR_DENSITY", B3R1, "t_dry_bulb,hum_ratio,pressure", "Density of moist air. Returns lb/ft3.", "Dry-bulb temperature in degF.", "Humidity ratio in lb/lb, 0 or more.", "Total pressure in psi, above 0.") \
    X(moist_air_enthalpy_ip, "MOIST_AIR_ENTHALPY", B2R1, "t_dry_bulb,hum_ratio", "Enthalpy of moist air. Returns Btu/lb.", "Dry-bulb temperature in degF.", "Humidity ratio in lb/lb, 0 or more.", NULL) \
    X(moist_air_volume_ip, "MOIST_AIR_VOLUME", B3R1, "t_dry_bulb,hum_ratio,pressure", "Specific volume of moist air. Returns ft3/lb.", "Dry-bulb temperature in degF.", "Humidity ratio in lb/lb, 0 or more.", "Total pressure in psi, above 0.") \
    X(rel_hum_from_hum_ratio_ip, "REL_HUM_FROM_HUM_RATIO", B3R1, "t_dry_bulb,hum_ratio,pressure", "Relative humidity from humidity ratio. Returns a fraction (1).", "Dry-bulb temperature in degF, -148 to 392.", "Humidity ratio in lb/lb, 0 or more.", "Total pressure in psi, above 0.") \
    X(rel_hum_from_t_dew_point_ip, "REL_HUM_FROM_T_DEW_POINT", B2R1, "t_dry_bulb,t_dew_point", "Relative humidity from dew-point temperature. Returns a fraction (1).", "Dry-bulb temperature in degF, -148 to 392.", "Dew-point temperature in degF, at most the dry bulb.", NULL) \
    X(rel_hum_from_t_wet_bulb_ip, "REL_HUM_FROM_T_WET_BULB", B3R1, "t_dry_bulb,t_wet_bulb,pressure", "Relative humidity from wet-bulb temperature. Returns a fraction (1).", "Dry-bulb temperature in degF, -148 to 392.", "Wet-bulb temperature in degF, at most the dry bulb.", "Total pressure in psi, above 0.") \
    X(rel_hum_from_vap_pres_ip, "REL_HUM_FROM_VAP_PRES", B2R1, "t_dry_bulb,vap_pres", "Relative humidity from vapour pressure. Returns a fraction (1).", "Dry-bulb temperature in degF, -148 to 392.", "Vapour pressure in psi, 0 or more.", NULL) \
    X(sat_air_enthalpy_ip, "SAT_AIR_ENTHALPY", B2R1, "t_dry_bulb,pressure", "Enthalpy of saturated air. Returns Btu/lb.", "Dry-bulb temperature in degF, -148 to 392.", "Total pressure in psi, above 0.", NULL) \
    X(sat_hum_ratio_ip, "SAT_HUM_RATIO", B2R1, "t_dry_bulb,pressure", "Humidity ratio of saturated air. Returns lb/lb.", "Dry-bulb temperature in degF, -148 to 392.", "Total pressure in psi, above 0.", NULL) \
    X(sat_vap_pres_ip, "SAT_VAP_PRES", B1R1, "t_dry_bulb", "Saturation vapour pressure. Returns psi.", "Dry-bulb temperature in degF, -148 to 392.", NULL, NULL) \
    X(sea_level_pressure_ip, "SEA_LEVEL_PRESSURE", B3R1, "station_pressure,altitude,t_dry_bulb", "Sea-level pressure from station pressure. Returns psi.", "Station pressure in psi, above 0.", "Altitude in ft.", "Dry-bulb temperature in degF.") \
    X(specific_hum_from_hum_ratio_ip, "SPECIFIC_HUM_FROM_HUM_RATIO", B1R1, "hum_ratio", "Specific humidity from humidity ratio. Returns lb/lb.", "Humidity ratio in lb/lb, 0 or more.", NULL, NULL) \
    X(standard_atm_pressure_ip, "STANDARD_ATM_PRESSURE", B1R1, "altitude", "Standard-atmosphere pressure. Returns psi.", "Altitude in ft, below about 145446.", NULL, NULL) \
    X(standard_atm_temperature_ip, "STANDARD_ATM_TEMPERATURE", B1R1, "altitude", "Standard-atmosphere temperature. Returns degF.", "Altitude in ft.", NULL, NULL) \
    X(station_pressure_ip, "STATION_PRESSURE", B3R1, "sea_level_pressure,altitude,t_dry_bulb", "Station pressure from sea-level pressure. Returns psi.", "Sea-level pressure in psi, above 0.", "Altitude in ft.", "Dry-bulb temperature in degF.") \
    X(t_dew_point_from_hum_ratio_ip, "T_DEW_POINT_FROM_HUM_RATIO", B3R1, "t_dry_bulb,hum_ratio,pressure", "Dew-point temperature from humidity ratio. Returns degF.", "Dry-bulb temperature in degF, -148 to 392.", "Humidity ratio in lb/lb, 0 or more.", "Total pressure in psi, above 0.") \
    X(t_dew_point_from_rel_hum_ip, "T_DEW_POINT_FROM_REL_HUM", B2R1, "t_dry_bulb,rel_hum", "Dew-point temperature from relative humidity. Returns degF.", "Dry-bulb temperature in degF, -148 to 392.", "Relative humidity fraction, 0 to 1.", NULL) \
    X(t_dew_point_from_t_wet_bulb_ip, "T_DEW_POINT_FROM_T_WET_BULB", B3R1, "t_dry_bulb,t_wet_bulb,pressure", "Dew-point temperature from wet-bulb temperature. Returns degF.", "Dry-bulb temperature in degF, -148 to 392.", "Wet-bulb temperature in degF, at most the dry bulb.", "Total pressure in psi, above 0.") \
    X(t_dew_point_from_vap_pres_ip, "T_DEW_POINT_FROM_VAP_PRES", B2R1, "t_dry_bulb,vap_pres", "Dew-point temperature from vapour pressure. Returns degF.", "Dry-bulb temperature in degF, -148 to 392.", "Vapour pressure in psi, inside the saturation range.", NULL) \
    X(t_dry_bulb_from_enthalpy_and_hum_ratio_ip, "T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO", B2R1, "enthalpy,hum_ratio", "Dry-bulb temperature from enthalpy and humidity ratio. Returns degF.", "Enthalpy in Btu/lb.", "Humidity ratio in lb/lb, 0 or more.", NULL) \
    X(t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip, "T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO", B3R1, "volume,hum_ratio,pressure", "Dry-bulb temperature from moist-air volume. Returns degF.", "Specific volume in ft3/lb.", "Humidity ratio in lb/lb, 0 or more.", "Total pressure in psi, above 0.") \
    X(t_fahrenheit_from_t_rankine_ip, "T_FAHRENHEIT_FROM_T_RANKINE", B1R1, "t_rankine", "Temperature in degrees Fahrenheit from degrees Rankine. Returns degF.", "Temperature in degR.", NULL, NULL) \
    X(t_rankine_from_t_fahrenheit_ip, "T_RANKINE_FROM_T_FAHRENHEIT", B1R1, "t_fahrenheit", "Temperature in degrees Rankine from degrees Fahrenheit. Returns degR.", "Temperature in degF.", NULL, NULL) \
    X(t_wet_bulb_from_hum_ratio_ip, "T_WET_BULB_FROM_HUM_RATIO", B3R1, "t_dry_bulb,hum_ratio,pressure", "Wet-bulb temperature from humidity ratio. Returns degF.", "Dry-bulb temperature in degF, -148 to 392.", "Humidity ratio in lb/lb, 0 or more.", "Total pressure in psi, above 0.") \
    X(t_wet_bulb_from_rel_hum_ip, "T_WET_BULB_FROM_REL_HUM", B3R1, "t_dry_bulb,rel_hum,pressure", "Wet-bulb temperature from relative humidity. Returns degF.", "Dry-bulb temperature in degF, -148 to 392.", "Relative humidity fraction, 0 to 1.", "Total pressure in psi, above 0.") \
    X(t_wet_bulb_from_t_dew_point_ip, "T_WET_BULB_FROM_T_DEW_POINT", B3R1, "t_dry_bulb,t_dew_point,pressure", "Wet-bulb temperature from dew-point temperature. Returns degF.", "Dry-bulb temperature in degF, -148 to 392.", "Dew-point temperature in degF, at most the dry bulb.", "Total pressure in psi, above 0.") \
    X(vap_pres_from_hum_ratio_ip, "VAP_PRES_FROM_HUM_RATIO", B2R1, "hum_ratio,pressure", "Vapour pressure from humidity ratio. Returns psi.", "Humidity ratio in lb/lb, 0 or more.", "Total pressure in psi, above 0.", NULL) \
    X(vap_pres_from_rel_hum_ip, "VAP_PRES_FROM_REL_HUM", B2R1, "t_dry_bulb,rel_hum", "Vapour pressure from relative humidity. Returns psi.", "Dry-bulb temperature in degF, -148 to 392.", "Relative humidity fraction, 0 to 1.", NULL) \
    X(vap_pres_from_t_dew_point_ip, "VAP_PRES_FROM_T_DEW_POINT", B1R1, "t_dew_point", "Vapour pressure from dew-point temperature. Returns psi.", "Dew-point temperature in degF, -148 to 392.", NULL, NULL) \
    X(vapor_pressure_deficit_ip, "VAPOR_PRESSURE_DEFICIT", B3R1, "t_dry_bulb,hum_ratio,pressure", "Saturation vapour pressure minus vapour pressure. Returns psi.", "Dry-bulb temperature in degF, -148 to 392.", "Humidity ratio in lb/lb, 0 or more.", "Total pressure in psi, above 0.") \
    X(calc_from_rel_hum_si, "SI_CALC_FROM_REL_HUM", B3R7, "t_dry_bulb,rel_hum,pressure", "All SI moist-air properties from relative humidity. Row: hum_ratio kg/kg, t_wet_bulb degC, t_dew_point degC, vap_pres Pa, enthalpy J/kg, volume m3/kg, degree_of_saturation.", "Dry-bulb temperature in degC, -100 to 200.", "Relative humidity fraction, 0 to 1.", "Total pressure in Pa, above 0.") \
    X(calc_from_t_dew_point_si, "SI_CALC_FROM_T_DEW_POINT", B3R7, "t_dry_bulb,t_dew_point,pressure", "All SI moist-air properties from dew-point temperature. Row: hum_ratio kg/kg, t_wet_bulb degC, rel_hum, vap_pres Pa, enthalpy J/kg, volume m3/kg, degree_of_saturation.", "Dry-bulb temperature in degC, -100 to 200.", "Dew-point temperature in degC, at most the dry bulb.", "Total pressure in Pa, above 0.") \
    X(calc_from_t_wet_bulb_si, "SI_CALC_FROM_T_WET_BULB", B3R7, "t_dry_bulb,t_wet_bulb,pressure", "All SI moist-air properties from wet-bulb temperature. Row: hum_ratio kg/kg, t_dew_point degC, rel_hum, vap_pres Pa, enthalpy J/kg, volume m3/kg, degree_of_saturation.", "Dry-bulb temperature in degC, -100 to 200.", "Wet-bulb temperature in degC, at most the dry bulb.", "Total pressure in Pa, above 0.") \
    X(degree_of_saturation_si, "SI_DEGREE_OF_SATURATION", B3R1, "t_dry_bulb,hum_ratio,pressure", "SI humidity ratio divided by saturated humidity ratio. Returns a fraction (1).", "Dry-bulb temperature in degC, -100 to 200.", "Humidity ratio in kg/kg, 0 or more.", "Total pressure in Pa, above 0.") \
    X(dry_air_density_si, "SI_DRY_AIR_DENSITY", B2R1, "t_dry_bulb,pressure", "Density of dry air. Returns kg/m3.", "Dry-bulb temperature in degC.", "Total pressure in Pa, above 0.", NULL) \
    X(dry_air_enthalpy_si, "SI_DRY_AIR_ENTHALPY", B1R1, "t_dry_bulb", "Enthalpy of dry air. Returns J/kg.", "Dry-bulb temperature in degC.", NULL, NULL) \
    X(dry_air_volume_si, "SI_DRY_AIR_VOLUME", B2R1, "t_dry_bulb,pressure", "Specific volume of dry air. Returns m3/kg.", "Dry-bulb temperature in degC.", "Total pressure in Pa, above 0.", NULL) \
    X(hum_ratio_from_enthalpy_and_t_dry_bulb_si, "SI_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB", B2R1, "enthalpy,t_dry_bulb", "Humidity ratio from enthalpy and dry-bulb temperature. Returns kg/kg.", "Enthalpy in J/kg.", "Dry-bulb temperature in degC.", NULL) \
    X(hum_ratio_from_rel_hum_si, "SI_HUM_RATIO_FROM_REL_HUM", B3R1, "t_dry_bulb,rel_hum,pressure", "Humidity ratio from relative humidity. Returns kg/kg.", "Dry-bulb temperature in degC, -100 to 200.", "Relative humidity fraction, 0 to 1.", "Total pressure in Pa, above 0.") \
    X(hum_ratio_from_specific_hum_si, "SI_HUM_RATIO_FROM_SPECIFIC_HUM", B1R1, "specific_hum", "Humidity ratio from specific humidity. Returns kg/kg.", "Specific humidity in kg/kg, 0 to below 1.", NULL, NULL) \
    X(hum_ratio_from_t_dew_point_si, "SI_HUM_RATIO_FROM_T_DEW_POINT", B2R1, "t_dew_point,pressure", "Humidity ratio from dew-point temperature. Returns kg/kg.", "Dew-point temperature in degC, -100 to 200.", "Total pressure in Pa, above 0.", NULL) \
    X(hum_ratio_from_t_wet_bulb_si, "SI_HUM_RATIO_FROM_T_WET_BULB", B3R1, "t_dry_bulb,t_wet_bulb,pressure", "Humidity ratio from wet-bulb temperature. Returns kg/kg.", "Dry-bulb temperature in degC.", "Wet-bulb temperature in degC, at most the dry bulb.", "Total pressure in Pa, above 0.") \
    X(hum_ratio_from_vap_pres_si, "SI_HUM_RATIO_FROM_VAP_PRES", B2R1, "vap_pres,pressure", "Humidity ratio from vapour pressure. Returns kg/kg.", "Vapour pressure in Pa, 0 or more.", "Total pressure in Pa, above the vapour pressure.", NULL) \
    X(moist_air_density_si, "SI_MOIST_AIR_DENSITY", B3R1, "t_dry_bulb,hum_ratio,pressure", "Density of moist air. Returns kg/m3.", "Dry-bulb temperature in degC.", "Humidity ratio in kg/kg, 0 or more.", "Total pressure in Pa, above 0.") \
    X(moist_air_enthalpy_si, "SI_MOIST_AIR_ENTHALPY", B2R1, "t_dry_bulb,hum_ratio", "Enthalpy of moist air. Returns J/kg.", "Dry-bulb temperature in degC.", "Humidity ratio in kg/kg, 0 or more.", NULL) \
    X(moist_air_volume_si, "SI_MOIST_AIR_VOLUME", B3R1, "t_dry_bulb,hum_ratio,pressure", "Specific volume of moist air. Returns m3/kg.", "Dry-bulb temperature in degC.", "Humidity ratio in kg/kg, 0 or more.", "Total pressure in Pa, above 0.") \
    X(rel_hum_from_hum_ratio_si, "SI_REL_HUM_FROM_HUM_RATIO", B3R1, "t_dry_bulb,hum_ratio,pressure", "Relative humidity from humidity ratio. Returns a fraction (1).", "Dry-bulb temperature in degC, -100 to 200.", "Humidity ratio in kg/kg, 0 or more.", "Total pressure in Pa, above 0.") \
    X(rel_hum_from_t_dew_point_si, "SI_REL_HUM_FROM_T_DEW_POINT", B2R1, "t_dry_bulb,t_dew_point", "Relative humidity from dew-point temperature. Returns a fraction (1).", "Dry-bulb temperature in degC, -100 to 200.", "Dew-point temperature in degC, at most the dry bulb.", NULL) \
    X(rel_hum_from_t_wet_bulb_si, "SI_REL_HUM_FROM_T_WET_BULB", B3R1, "t_dry_bulb,t_wet_bulb,pressure", "Relative humidity from wet-bulb temperature. Returns a fraction (1).", "Dry-bulb temperature in degC, -100 to 200.", "Wet-bulb temperature in degC, at most the dry bulb.", "Total pressure in Pa, above 0.") \
    X(rel_hum_from_vap_pres_si, "SI_REL_HUM_FROM_VAP_PRES", B2R1, "t_dry_bulb,vap_pres", "Relative humidity from vapour pressure. Returns a fraction (1).", "Dry-bulb temperature in degC, -100 to 200.", "Vapour pressure in Pa, 0 or more.", NULL) \
    X(sat_air_enthalpy_si, "SI_SAT_AIR_ENTHALPY", B2R1, "t_dry_bulb,pressure", "Enthalpy of saturated air. Returns J/kg.", "Dry-bulb temperature in degC, -100 to 200.", "Total pressure in Pa, above 0.", NULL) \
    X(sat_hum_ratio_si, "SI_SAT_HUM_RATIO", B2R1, "t_dry_bulb,pressure", "Humidity ratio of saturated air. Returns kg/kg.", "Dry-bulb temperature in degC, -100 to 200.", "Total pressure in Pa, above 0.", NULL) \
    X(sat_vap_pres_si, "SI_SAT_VAP_PRES", B1R1, "t_dry_bulb", "Saturation vapour pressure. Returns Pa.", "Dry-bulb temperature in degC, -100 to 200.", NULL, NULL) \
    X(sea_level_pressure_si, "SI_SEA_LEVEL_PRESSURE", B3R1, "station_pressure,altitude,t_dry_bulb", "Sea-level pressure from station pressure. Returns Pa.", "Station pressure in Pa, above 0.", "Altitude in m.", "Dry-bulb temperature in degC.") \
    X(specific_hum_from_hum_ratio_si, "SI_SPECIFIC_HUM_FROM_HUM_RATIO", B1R1, "hum_ratio", "Specific humidity from humidity ratio. Returns kg/kg.", "Humidity ratio in kg/kg, 0 or more.", NULL, NULL) \
    X(standard_atm_pressure_si, "SI_STANDARD_ATM_PRESSURE", B1R1, "altitude", "Standard-atmosphere pressure. Returns Pa.", "Altitude in m, below about 44307.", NULL, NULL) \
    X(standard_atm_temperature_si, "SI_STANDARD_ATM_TEMPERATURE", B1R1, "altitude", "Standard-atmosphere temperature. Returns degC.", "Altitude in m.", NULL, NULL) \
    X(station_pressure_si, "SI_STATION_PRESSURE", B3R1, "sea_level_pressure,altitude,t_dry_bulb", "Station pressure from sea-level pressure. Returns Pa.", "Sea-level pressure in Pa, above 0.", "Altitude in m.", "Dry-bulb temperature in degC.") \
    X(t_celsius_from_t_kelvin_si, "SI_T_CELSIUS_FROM_T_KELVIN", B1R1, "t_kelvin", "Temperature in degrees Celsius from kelvin. Returns degC.", "Temperature in K.", NULL, NULL) \
    X(t_dew_point_from_hum_ratio_si, "SI_T_DEW_POINT_FROM_HUM_RATIO", B3R1, "t_dry_bulb,hum_ratio,pressure", "Dew-point temperature from humidity ratio. Returns degC.", "Dry-bulb temperature in degC, -100 to 200.", "Humidity ratio in kg/kg, 0 or more.", "Total pressure in Pa, above 0.") \
    X(t_dew_point_from_rel_hum_si, "SI_T_DEW_POINT_FROM_REL_HUM", B2R1, "t_dry_bulb,rel_hum", "Dew-point temperature from relative humidity. Returns degC.", "Dry-bulb temperature in degC, -100 to 200.", "Relative humidity fraction, 0 to 1.", NULL) \
    X(t_dew_point_from_t_wet_bulb_si, "SI_T_DEW_POINT_FROM_T_WET_BULB", B3R1, "t_dry_bulb,t_wet_bulb,pressure", "Dew-point temperature from wet-bulb temperature. Returns degC.", "Dry-bulb temperature in degC, -100 to 200.", "Wet-bulb temperature in degC, at most the dry bulb.", "Total pressure in Pa, above 0.") \
    X(t_dew_point_from_vap_pres_si, "SI_T_DEW_POINT_FROM_VAP_PRES", B2R1, "t_dry_bulb,vap_pres", "Dew-point temperature from vapour pressure. Returns degC.", "Dry-bulb temperature in degC, -100 to 200.", "Vapour pressure in Pa, inside the saturation range.", NULL) \
    X(t_dry_bulb_from_enthalpy_and_hum_ratio_si, "SI_T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO", B2R1, "enthalpy,hum_ratio", "Dry-bulb temperature from enthalpy and humidity ratio. Returns degC.", "Enthalpy in J/kg.", "Humidity ratio in kg/kg, 0 or more.", NULL) \
    X(t_dry_bulb_from_moist_air_volume_and_hum_ratio_si, "SI_T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO", B3R1, "volume,hum_ratio,pressure", "Dry-bulb temperature from moist-air volume. Returns degC.", "Specific volume in m3/kg.", "Humidity ratio in kg/kg, 0 or more.", "Total pressure in Pa, above 0.") \
    X(t_kelvin_from_t_celsius_si, "SI_T_KELVIN_FROM_T_CELSIUS", B1R1, "t_celsius", "Temperature in kelvin from degrees Celsius. Returns K.", "Temperature in degC.", NULL, NULL) \
    X(t_wet_bulb_from_hum_ratio_si, "SI_T_WET_BULB_FROM_HUM_RATIO", B3R1, "t_dry_bulb,hum_ratio,pressure", "Wet-bulb temperature from humidity ratio. Returns degC.", "Dry-bulb temperature in degC, -100 to 200.", "Humidity ratio in kg/kg, 0 or more.", "Total pressure in Pa, above 0.") \
    X(t_wet_bulb_from_rel_hum_si, "SI_T_WET_BULB_FROM_REL_HUM", B3R1, "t_dry_bulb,rel_hum,pressure", "Wet-bulb temperature from relative humidity. Returns degC.", "Dry-bulb temperature in degC, -100 to 200.", "Relative humidity fraction, 0 to 1.", "Total pressure in Pa, above 0.") \
    X(t_wet_bulb_from_t_dew_point_si, "SI_T_WET_BULB_FROM_T_DEW_POINT", B3R1, "t_dry_bulb,t_dew_point,pressure", "Wet-bulb temperature from dew-point temperature. Returns degC.", "Dry-bulb temperature in degC, -100 to 200.", "Dew-point temperature in degC, at most the dry bulb.", "Total pressure in Pa, above 0.") \
    X(vap_pres_from_hum_ratio_si, "SI_VAP_PRES_FROM_HUM_RATIO", B2R1, "hum_ratio,pressure", "Vapour pressure from humidity ratio. Returns Pa.", "Humidity ratio in kg/kg, 0 or more.", "Total pressure in Pa, above 0.", NULL) \
    X(vap_pres_from_rel_hum_si, "SI_VAP_PRES_FROM_REL_HUM", B2R1, "t_dry_bulb,rel_hum", "Vapour pressure from relative humidity. Returns Pa.", "Dry-bulb temperature in degC, -100 to 200.", "Relative humidity fraction, 0 to 1.", NULL) \
    X(vap_pres_from_t_dew_point_si, "SI_VAP_PRES_FROM_T_DEW_POINT", B1R1, "t_dew_point", "Vapour pressure from dew-point temperature. Returns Pa.", "Dew-point temperature in degC, -100 to 200.", NULL, NULL) \
    X(vapor_pressure_deficit_si, "SI_VAPOR_PRESSURE_DEFICIT", B3R1, "t_dry_bulb,hum_ratio,pressure", "Saturation vapour pressure minus vapour pressure. Returns Pa.", "Dry-bulb temperature in degC, -100 to 200.", "Humidity ratio in kg/kg, 0 or more.", "Total pressure in Pa, above 0.") \
    X(calc_from_rel_hum_ip_f32, "IP32_CALC_FROM_REL_HUM", F3R7, "t_dry_bulb,rel_hum,pressure", "All IP moist-air properties from relative humidity. Row: hum_ratio lb/lb, t_wet_bulb degF, t_dew_point degF, vap_pres psi, enthalpy Btu/lb, volume ft3/lb, degree_of_saturation.", "Dry-bulb temperature in degF, -148 to 392.", "Relative humidity fraction, 0 to 1.", "Total pressure in psi, above 0.") \
    X(calc_from_t_dew_point_ip_f32, "IP32_CALC_FROM_T_DEW_POINT", F3R7, "t_dry_bulb,t_dew_point,pressure", "All IP moist-air properties from dew-point temperature. Row: hum_ratio lb/lb, t_wet_bulb degF, rel_hum, vap_pres psi, enthalpy Btu/lb, volume ft3/lb, degree_of_saturation.", "Dry-bulb temperature in degF, -148 to 392.", "Dew-point temperature in degF, -148 to 392, at most the dry bulb.", "Total pressure in psi, above 0.") \
    X(calc_from_t_wet_bulb_ip_f32, "IP32_CALC_FROM_T_WET_BULB", F3R7, "t_dry_bulb,t_wet_bulb,pressure", "All IP moist-air properties from wet-bulb temperature. Row: hum_ratio lb/lb, t_dew_point degF, rel_hum, vap_pres psi, enthalpy Btu/lb, volume ft3/lb, degree_of_saturation.", "Dry-bulb temperature in degF, -148 to 392.", "Wet-bulb temperature in degF, -148 to 392, at most the dry bulb.", "Total pressure in psi, above 0.") \
    X(degree_of_saturation_ip_f32, "IP32_DEGREE_OF_SATURATION", F3R1, "t_dry_bulb,hum_ratio,pressure", "IP humidity ratio divided by saturated humidity ratio. Returns degree of saturation, dimensionless (1).", "Dry-bulb temperature in degF, -148 to 392.", "Humidity ratio in lb/lb, 0 or more; floored at 1e-7.", "Total pressure in psi, above 0.") \
    X(dry_air_density_ip_f32, "IP32_DRY_AIR_DENSITY", F2R1, "t_dry_bulb,pressure", "Density of dry air. Returns lb/ft3.", "Dry-bulb temperature in degF.", "Total pressure in psi, above 0.", NULL) \
    X(dry_air_enthalpy_ip_f32, "IP32_DRY_AIR_ENTHALPY", F1R1, "t_dry_bulb", "Enthalpy of dry air. Returns Btu/lb.", "Dry-bulb temperature in degF.", NULL, NULL) \
    X(dry_air_volume_ip_f32, "IP32_DRY_AIR_VOLUME", F2R1, "t_dry_bulb,pressure", "Specific volume of dry air. Returns ft3/lb.", "Dry-bulb temperature in degF.", "Total pressure in psi, above 0.", NULL) \
    X(hum_ratio_from_enthalpy_and_t_dry_bulb_ip_f32, "IP32_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB", F2R1, "enthalpy,t_dry_bulb", "Humidity ratio from enthalpy and dry-bulb temperature. Returns lb/lb.", "Enthalpy in Btu/lb.", "Dry-bulb temperature in degF.", NULL) \
    X(hum_ratio_from_rel_hum_ip_f32, "IP32_HUM_RATIO_FROM_REL_HUM", F3R1, "t_dry_bulb,rel_hum,pressure", "Humidity ratio from relative humidity. Returns lb/lb.", "Dry-bulb temperature in degF, -148 to 392.", "Relative humidity fraction, 0 to 1.", "Total pressure in psi, above 0.") \
    X(hum_ratio_from_specific_hum_ip_f32, "IP32_HUM_RATIO_FROM_SPECIFIC_HUM", F1R1, "specific_hum", "Humidity ratio from specific humidity. Returns lb/lb.", "Specific humidity in lb/lb, 0 to below 1.", NULL, NULL) \
    X(hum_ratio_from_t_dew_point_ip_f32, "IP32_HUM_RATIO_FROM_T_DEW_POINT", F2R1, "t_dew_point,pressure", "Humidity ratio from dew-point temperature. Returns lb/lb.", "Dew-point temperature in degF, -148 to 392.", "Total pressure in psi, above 0.", NULL) \
    X(hum_ratio_from_t_wet_bulb_ip_f32, "IP32_HUM_RATIO_FROM_T_WET_BULB", F3R1, "t_dry_bulb,t_wet_bulb,pressure", "Humidity ratio from wet-bulb temperature. Returns lb/lb.", "Dry-bulb temperature in degF, -148 to 392.", "Wet-bulb temperature in degF, at most the dry bulb.", "Total pressure in psi, above 0.") \
    X(hum_ratio_from_vap_pres_ip_f32, "IP32_HUM_RATIO_FROM_VAP_PRES", F2R1, "vap_pres,pressure", "Humidity ratio from vapour pressure. Returns lb/lb.", "Vapour pressure in psi, 0 or more.", "Total pressure in psi, above the vapour pressure.", NULL) \
    X(moist_air_density_ip_f32, "IP32_MOIST_AIR_DENSITY", F3R1, "t_dry_bulb,hum_ratio,pressure", "Density of moist air. Returns lb/ft3.", "Dry-bulb temperature in degF.", "Humidity ratio in lb/lb, 0 or more.", "Total pressure in psi, above 0.") \
    X(moist_air_enthalpy_ip_f32, "IP32_MOIST_AIR_ENTHALPY", F2R1, "t_dry_bulb,hum_ratio", "Enthalpy of moist air. Returns Btu/lb.", "Dry-bulb temperature in degF.", "Humidity ratio in lb/lb, 0 or more.", NULL) \
    X(moist_air_volume_ip_f32, "IP32_MOIST_AIR_VOLUME", F3R1, "t_dry_bulb,hum_ratio,pressure", "Specific volume of moist air. Returns ft3/lb.", "Dry-bulb temperature in degF.", "Humidity ratio in lb/lb, 0 or more.", "Total pressure in psi, above 0.") \
    X(rel_hum_from_hum_ratio_ip_f32, "IP32_REL_HUM_FROM_HUM_RATIO", F3R1, "t_dry_bulb,hum_ratio,pressure", "Relative humidity from humidity ratio. Returns a fraction (1).", "Dry-bulb temperature in degF, -148 to 392.", "Humidity ratio in lb/lb, 0 or more.", "Total pressure in psi, above 0.") \
    X(rel_hum_from_t_dew_point_ip_f32, "IP32_REL_HUM_FROM_T_DEW_POINT", F2R1, "t_dry_bulb,t_dew_point", "Relative humidity from dew-point temperature. Returns a fraction (1).", "Dry-bulb temperature in degF, -148 to 392.", "Dew-point temperature in degF, at most the dry bulb.", NULL) \
    X(rel_hum_from_t_wet_bulb_ip_f32, "IP32_REL_HUM_FROM_T_WET_BULB", F3R1, "t_dry_bulb,t_wet_bulb,pressure", "Relative humidity from wet-bulb temperature. Returns a fraction (1).", "Dry-bulb temperature in degF, -148 to 392.", "Wet-bulb temperature in degF, at most the dry bulb.", "Total pressure in psi, above 0.") \
    X(rel_hum_from_vap_pres_ip_f32, "IP32_REL_HUM_FROM_VAP_PRES", F2R1, "t_dry_bulb,vap_pres", "Relative humidity from vapour pressure. Returns a fraction (1).", "Dry-bulb temperature in degF, -148 to 392.", "Vapour pressure in psi, 0 or more.", NULL) \
    X(sat_air_enthalpy_ip_f32, "IP32_SAT_AIR_ENTHALPY", F2R1, "t_dry_bulb,pressure", "Enthalpy of saturated air. Returns Btu/lb.", "Dry-bulb temperature in degF, -148 to 392.", "Total pressure in psi, above 0.", NULL) \
    X(sat_hum_ratio_ip_f32, "IP32_SAT_HUM_RATIO", F2R1, "t_dry_bulb,pressure", "Humidity ratio of saturated air. Returns lb/lb.", "Dry-bulb temperature in degF, -148 to 392.", "Total pressure in psi, above 0.", NULL) \
    X(sat_vap_pres_ip_f32, "IP32_SAT_VAP_PRES", F1R1, "t_dry_bulb", "Saturation vapour pressure. Returns psi.", "Dry-bulb temperature in degF, -148 to 392.", NULL, NULL) \
    X(sea_level_pressure_ip_f32, "IP32_SEA_LEVEL_PRESSURE", F3R1, "station_pressure,altitude,t_dry_bulb", "Sea-level pressure from station pressure. Returns psi.", "Station pressure in psi, above 0.", "Altitude in ft.", "Dry-bulb temperature in degF.") \
    X(specific_hum_from_hum_ratio_ip_f32, "IP32_SPECIFIC_HUM_FROM_HUM_RATIO", F1R1, "hum_ratio", "Specific humidity from humidity ratio. Returns lb/lb.", "Humidity ratio in lb/lb, 0 or more.", NULL, NULL) \
    X(standard_atm_pressure_ip_f32, "IP32_STANDARD_ATM_PRESSURE", F1R1, "altitude", "Standard-atmosphere pressure. Returns psi.", "Altitude in ft, below about 145446.", NULL, NULL) \
    X(standard_atm_temperature_ip_f32, "IP32_STANDARD_ATM_TEMPERATURE", F1R1, "altitude", "Standard-atmosphere temperature. Returns degF.", "Altitude in ft.", NULL, NULL) \
    X(station_pressure_ip_f32, "IP32_STATION_PRESSURE", F3R1, "sea_level_pressure,altitude,t_dry_bulb", "Station pressure from sea-level pressure. Returns psi.", "Sea-level pressure in psi, above 0.", "Altitude in ft.", "Dry-bulb temperature in degF.") \
    X(t_dew_point_from_hum_ratio_ip_f32, "IP32_T_DEW_POINT_FROM_HUM_RATIO", F3R1, "t_dry_bulb,hum_ratio,pressure", "Dew-point temperature from humidity ratio. Returns degF.", "Dry-bulb temperature in degF, -148 to 392.", "Humidity ratio in lb/lb, 0 or more.", "Total pressure in psi, above 0.") \
    X(t_dew_point_from_rel_hum_ip_f32, "IP32_T_DEW_POINT_FROM_REL_HUM", F2R1, "t_dry_bulb,rel_hum", "Dew-point temperature from relative humidity. Returns degF.", "Dry-bulb temperature in degF, -148 to 392.", "Relative humidity fraction, 0 to 1.", NULL) \
    X(t_dew_point_from_t_wet_bulb_ip_f32, "IP32_T_DEW_POINT_FROM_T_WET_BULB", F3R1, "t_dry_bulb,t_wet_bulb,pressure", "Dew-point temperature from wet-bulb temperature. Returns degF.", "Dry-bulb temperature in degF, -148 to 392.", "Wet-bulb temperature in degF, at most the dry bulb.", "Total pressure in psi, above 0.") \
    X(t_dew_point_from_vap_pres_ip_f32, "IP32_T_DEW_POINT_FROM_VAP_PRES", F2R1, "t_dry_bulb,vap_pres", "Dew-point temperature from vapour pressure. Returns degF.", "Dry-bulb temperature in degF, -148 to 392.", "Vapour pressure in psi, inside the saturation range.", NULL) \
    X(t_dry_bulb_from_enthalpy_and_hum_ratio_ip_f32, "IP32_T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO", F2R1, "enthalpy,hum_ratio", "Dry-bulb temperature from enthalpy and humidity ratio. Returns degF.", "Enthalpy in Btu/lb.", "Humidity ratio in lb/lb, 0 or more.", NULL) \
    X(t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip_f32, "IP32_T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO", F3R1, "volume,hum_ratio,pressure", "Dry-bulb temperature from moist-air volume. Returns degF.", "Specific volume in ft3/lb.", "Humidity ratio in lb/lb, 0 or more.", "Total pressure in psi, above 0.") \
    X(t_fahrenheit_from_t_rankine_ip_f32, "IP32_T_FAHRENHEIT_FROM_T_RANKINE", F1R1, "t_rankine", "Temperature in degrees Fahrenheit from degrees Rankine. Returns degF.", "Temperature in degR.", NULL, NULL) \
    X(t_rankine_from_t_fahrenheit_ip_f32, "IP32_T_RANKINE_FROM_T_FAHRENHEIT", F1R1, "t_fahrenheit", "Temperature in degrees Rankine from degrees Fahrenheit. Returns degR.", "Temperature in degF.", NULL, NULL) \
    X(t_wet_bulb_from_hum_ratio_ip_f32, "IP32_T_WET_BULB_FROM_HUM_RATIO", F3R1, "t_dry_bulb,hum_ratio,pressure", "Wet-bulb temperature from humidity ratio. Returns degF.", "Dry-bulb temperature in degF, -148 to 392.", "Humidity ratio in lb/lb, 0 or more.", "Total pressure in psi, above 0.") \
    X(t_wet_bulb_from_rel_hum_ip_f32, "IP32_T_WET_BULB_FROM_REL_HUM", F3R1, "t_dry_bulb,rel_hum,pressure", "Wet-bulb temperature from relative humidity. Returns degF.", "Dry-bulb temperature in degF, -148 to 392.", "Relative humidity fraction, 0 to 1.", "Total pressure in psi, above 0.") \
    X(t_wet_bulb_from_t_dew_point_ip_f32, "IP32_T_WET_BULB_FROM_T_DEW_POINT", F3R1, "t_dry_bulb,t_dew_point,pressure", "Wet-bulb temperature from dew-point temperature. Returns degF.", "Dry-bulb temperature in degF, -148 to 392.", "Dew-point temperature in degF, at most the dry bulb.", "Total pressure in psi, above 0.") \
    X(vap_pres_from_hum_ratio_ip_f32, "IP32_VAP_PRES_FROM_HUM_RATIO", F2R1, "hum_ratio,pressure", "Vapour pressure from humidity ratio. Returns psi.", "Humidity ratio in lb/lb, 0 or more.", "Total pressure in psi, above 0.", NULL) \
    X(vap_pres_from_rel_hum_ip_f32, "IP32_VAP_PRES_FROM_REL_HUM", F2R1, "t_dry_bulb,rel_hum", "Vapour pressure from relative humidity. Returns psi.", "Dry-bulb temperature in degF, -148 to 392.", "Relative humidity fraction, 0 to 1.", NULL) \
    X(vap_pres_from_t_dew_point_ip_f32, "IP32_VAP_PRES_FROM_T_DEW_POINT", F1R1, "t_dew_point", "Vapour pressure from dew-point temperature. Returns psi.", "Dew-point temperature in degF, -148 to 392.", NULL, NULL) \
    X(vapor_pressure_deficit_ip_f32, "IP32_VAPOR_PRESSURE_DEFICIT", F3R1, "t_dry_bulb,hum_ratio,pressure", "Saturation vapour pressure minus vapour pressure. Returns psi.", "Dry-bulb temperature in degF, -148 to 392.", "Humidity ratio in lb/lb, 0 or more.", "Total pressure in psi, above 0.") \
    X(calc_from_rel_hum_si_f32, "SI32_CALC_FROM_REL_HUM", F3R7, "t_dry_bulb,rel_hum,pressure", "All SI moist-air properties from relative humidity. Row: hum_ratio kg/kg, t_wet_bulb degC, t_dew_point degC, vap_pres Pa, enthalpy J/kg, volume m3/kg, degree_of_saturation.", "Dry-bulb temperature in degC, -100 to 200.", "Relative humidity fraction, 0 to 1.", "Total pressure in Pa, above 0.") \
    X(calc_from_t_dew_point_si_f32, "SI32_CALC_FROM_T_DEW_POINT", F3R7, "t_dry_bulb,t_dew_point,pressure", "All SI moist-air properties from dew-point temperature. Row: hum_ratio kg/kg, t_wet_bulb degC, rel_hum, vap_pres Pa, enthalpy J/kg, volume m3/kg, degree_of_saturation.", "Dry-bulb temperature in degC, -100 to 200.", "Dew-point temperature in degC, at most the dry bulb.", "Total pressure in Pa, above 0.") \
    X(calc_from_t_wet_bulb_si_f32, "SI32_CALC_FROM_T_WET_BULB", F3R7, "t_dry_bulb,t_wet_bulb,pressure", "All SI moist-air properties from wet-bulb temperature. Row: hum_ratio kg/kg, t_dew_point degC, rel_hum, vap_pres Pa, enthalpy J/kg, volume m3/kg, degree_of_saturation.", "Dry-bulb temperature in degC, -100 to 200.", "Wet-bulb temperature in degC, at most the dry bulb.", "Total pressure in Pa, above 0.") \
    X(degree_of_saturation_si_f32, "SI32_DEGREE_OF_SATURATION", F3R1, "t_dry_bulb,hum_ratio,pressure", "SI humidity ratio divided by saturated humidity ratio. Returns a fraction (1).", "Dry-bulb temperature in degC, -100 to 200.", "Humidity ratio in kg/kg, 0 or more.", "Total pressure in Pa, above 0.") \
    X(dry_air_density_si_f32, "SI32_DRY_AIR_DENSITY", F2R1, "t_dry_bulb,pressure", "Density of dry air. Returns kg/m3.", "Dry-bulb temperature in degC.", "Total pressure in Pa, above 0.", NULL) \
    X(dry_air_enthalpy_si_f32, "SI32_DRY_AIR_ENTHALPY", F1R1, "t_dry_bulb", "Enthalpy of dry air. Returns J/kg.", "Dry-bulb temperature in degC.", NULL, NULL) \
    X(dry_air_volume_si_f32, "SI32_DRY_AIR_VOLUME", F2R1, "t_dry_bulb,pressure", "Specific volume of dry air. Returns m3/kg.", "Dry-bulb temperature in degC.", "Total pressure in Pa, above 0.", NULL) \
    X(hum_ratio_from_enthalpy_and_t_dry_bulb_si_f32, "SI32_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB", F2R1, "enthalpy,t_dry_bulb", "Humidity ratio from enthalpy and dry-bulb temperature. Returns kg/kg.", "Enthalpy in J/kg.", "Dry-bulb temperature in degC.", NULL) \
    X(hum_ratio_from_rel_hum_si_f32, "SI32_HUM_RATIO_FROM_REL_HUM", F3R1, "t_dry_bulb,rel_hum,pressure", "Humidity ratio from relative humidity. Returns kg/kg.", "Dry-bulb temperature in degC, -100 to 200.", "Relative humidity fraction, 0 to 1.", "Total pressure in Pa, above 0.") \
    X(hum_ratio_from_specific_hum_si_f32, "SI32_HUM_RATIO_FROM_SPECIFIC_HUM", F1R1, "specific_hum", "Humidity ratio from specific humidity. Returns kg/kg.", "Specific humidity in kg/kg, 0 to below 1.", NULL, NULL) \
    X(hum_ratio_from_t_dew_point_si_f32, "SI32_HUM_RATIO_FROM_T_DEW_POINT", F2R1, "t_dew_point,pressure", "Humidity ratio from dew-point temperature. Returns kg/kg.", "Dew-point temperature in degC, -100 to 200.", "Total pressure in Pa, above 0.", NULL) \
    X(hum_ratio_from_t_wet_bulb_si_f32, "SI32_HUM_RATIO_FROM_T_WET_BULB", F3R1, "t_dry_bulb,t_wet_bulb,pressure", "Humidity ratio from wet-bulb temperature. Returns kg/kg.", "Dry-bulb temperature in degC.", "Wet-bulb temperature in degC, at most the dry bulb.", "Total pressure in Pa, above 0.") \
    X(hum_ratio_from_vap_pres_si_f32, "SI32_HUM_RATIO_FROM_VAP_PRES", F2R1, "vap_pres,pressure", "Humidity ratio from vapour pressure. Returns kg/kg.", "Vapour pressure in Pa, 0 or more.", "Total pressure in Pa, above the vapour pressure.", NULL) \
    X(moist_air_density_si_f32, "SI32_MOIST_AIR_DENSITY", F3R1, "t_dry_bulb,hum_ratio,pressure", "Density of moist air. Returns kg/m3.", "Dry-bulb temperature in degC.", "Humidity ratio in kg/kg, 0 or more.", "Total pressure in Pa, above 0.") \
    X(moist_air_enthalpy_si_f32, "SI32_MOIST_AIR_ENTHALPY", F2R1, "t_dry_bulb,hum_ratio", "Enthalpy of moist air. Returns J/kg.", "Dry-bulb temperature in degC.", "Humidity ratio in kg/kg, 0 or more.", NULL) \
    X(moist_air_volume_si_f32, "SI32_MOIST_AIR_VOLUME", F3R1, "t_dry_bulb,hum_ratio,pressure", "Specific volume of moist air. Returns m3/kg.", "Dry-bulb temperature in degC.", "Humidity ratio in kg/kg, 0 or more.", "Total pressure in Pa, above 0.") \
    X(rel_hum_from_hum_ratio_si_f32, "SI32_REL_HUM_FROM_HUM_RATIO", F3R1, "t_dry_bulb,hum_ratio,pressure", "Relative humidity from humidity ratio. Returns a fraction (1).", "Dry-bulb temperature in degC, -100 to 200.", "Humidity ratio in kg/kg, 0 or more.", "Total pressure in Pa, above 0.") \
    X(rel_hum_from_t_dew_point_si_f32, "SI32_REL_HUM_FROM_T_DEW_POINT", F2R1, "t_dry_bulb,t_dew_point", "Relative humidity from dew-point temperature. Returns a fraction (1).", "Dry-bulb temperature in degC, -100 to 200.", "Dew-point temperature in degC, at most the dry bulb.", NULL) \
    X(rel_hum_from_t_wet_bulb_si_f32, "SI32_REL_HUM_FROM_T_WET_BULB", F3R1, "t_dry_bulb,t_wet_bulb,pressure", "Relative humidity from wet-bulb temperature. Returns a fraction (1).", "Dry-bulb temperature in degC, -100 to 200.", "Wet-bulb temperature in degC, at most the dry bulb.", "Total pressure in Pa, above 0.") \
    X(rel_hum_from_vap_pres_si_f32, "SI32_REL_HUM_FROM_VAP_PRES", F2R1, "t_dry_bulb,vap_pres", "Relative humidity from vapour pressure. Returns a fraction (1).", "Dry-bulb temperature in degC, -100 to 200.", "Vapour pressure in Pa, 0 or more.", NULL) \
    X(sat_air_enthalpy_si_f32, "SI32_SAT_AIR_ENTHALPY", F2R1, "t_dry_bulb,pressure", "Enthalpy of saturated air. Returns J/kg.", "Dry-bulb temperature in degC, -100 to 200.", "Total pressure in Pa, above 0.", NULL) \
    X(sat_hum_ratio_si_f32, "SI32_SAT_HUM_RATIO", F2R1, "t_dry_bulb,pressure", "Humidity ratio of saturated air. Returns kg/kg.", "Dry-bulb temperature in degC, -100 to 200.", "Total pressure in Pa, above 0.", NULL) \
    X(sat_vap_pres_si_f32, "SI32_SAT_VAP_PRES", F1R1, "t_dry_bulb", "Saturation vapour pressure. Returns Pa.", "Dry-bulb temperature in degC, -100 to 200.", NULL, NULL) \
    X(sea_level_pressure_si_f32, "SI32_SEA_LEVEL_PRESSURE", F3R1, "station_pressure,altitude,t_dry_bulb", "Sea-level pressure from station pressure. Returns Pa.", "Station pressure in Pa, above 0.", "Altitude in m.", "Dry-bulb temperature in degC.") \
    X(specific_hum_from_hum_ratio_si_f32, "SI32_SPECIFIC_HUM_FROM_HUM_RATIO", F1R1, "hum_ratio", "Specific humidity from humidity ratio. Returns kg/kg.", "Humidity ratio in kg/kg, 0 or more.", NULL, NULL) \
    X(standard_atm_pressure_si_f32, "SI32_STANDARD_ATM_PRESSURE", F1R1, "altitude", "Standard-atmosphere pressure. Returns Pa.", "Altitude in m, below about 44307.", NULL, NULL) \
    X(standard_atm_temperature_si_f32, "SI32_STANDARD_ATM_TEMPERATURE", F1R1, "altitude", "Standard-atmosphere temperature. Returns degC.", "Altitude in m.", NULL, NULL) \
    X(station_pressure_si_f32, "SI32_STATION_PRESSURE", F3R1, "sea_level_pressure,altitude,t_dry_bulb", "Station pressure from sea-level pressure. Returns Pa.", "Sea-level pressure in Pa, above 0.", "Altitude in m.", "Dry-bulb temperature in degC.") \
    X(t_celsius_from_t_kelvin_si_f32, "SI32_T_CELSIUS_FROM_T_KELVIN", F1R1, "t_kelvin", "Temperature in degrees Celsius from kelvin. Returns degC.", "Temperature in K.", NULL, NULL) \
    X(t_dew_point_from_hum_ratio_si_f32, "SI32_T_DEW_POINT_FROM_HUM_RATIO", F3R1, "t_dry_bulb,hum_ratio,pressure", "Dew-point temperature from humidity ratio. Returns degC.", "Dry-bulb temperature in degC, -100 to 200.", "Humidity ratio in kg/kg, 0 or more.", "Total pressure in Pa, above 0.") \
    X(t_dew_point_from_rel_hum_si_f32, "SI32_T_DEW_POINT_FROM_REL_HUM", F2R1, "t_dry_bulb,rel_hum", "Dew-point temperature from relative humidity. Returns degC.", "Dry-bulb temperature in degC, -100 to 200.", "Relative humidity fraction, 0 to 1.", NULL) \
    X(t_dew_point_from_t_wet_bulb_si_f32, "SI32_T_DEW_POINT_FROM_T_WET_BULB", F3R1, "t_dry_bulb,t_wet_bulb,pressure", "Dew-point temperature from wet-bulb temperature. Returns degC.", "Dry-bulb temperature in degC, -100 to 200.", "Wet-bulb temperature in degC, at most the dry bulb.", "Total pressure in Pa, above 0.") \
    X(t_dew_point_from_vap_pres_si_f32, "SI32_T_DEW_POINT_FROM_VAP_PRES", F2R1, "t_dry_bulb,vap_pres", "Dew-point temperature from vapour pressure. Returns degC.", "Dry-bulb temperature in degC, -100 to 200.", "Vapour pressure in Pa, inside the saturation range.", NULL) \
    X(t_dry_bulb_from_enthalpy_and_hum_ratio_si_f32, "SI32_T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO", F2R1, "enthalpy,hum_ratio", "Dry-bulb temperature from enthalpy and humidity ratio. Returns degC.", "Enthalpy in J/kg.", "Humidity ratio in kg/kg, 0 or more.", NULL) \
    X(t_dry_bulb_from_moist_air_volume_and_hum_ratio_si_f32, "SI32_T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO", F3R1, "volume,hum_ratio,pressure", "Dry-bulb temperature from moist-air volume. Returns degC.", "Specific volume in m3/kg.", "Humidity ratio in kg/kg, 0 or more.", "Total pressure in Pa, above 0.") \
    X(t_kelvin_from_t_celsius_si_f32, "SI32_T_KELVIN_FROM_T_CELSIUS", F1R1, "t_celsius", "Temperature in kelvin from degrees Celsius. Returns K.", "Temperature in degC.", NULL, NULL) \
    X(t_wet_bulb_from_hum_ratio_si_f32, "SI32_T_WET_BULB_FROM_HUM_RATIO", F3R1, "t_dry_bulb,hum_ratio,pressure", "Wet-bulb temperature from humidity ratio. Returns degC.", "Dry-bulb temperature in degC, -100 to 200.", "Humidity ratio in kg/kg, 0 or more.", "Total pressure in Pa, above 0.") \
    X(t_wet_bulb_from_rel_hum_si_f32, "SI32_T_WET_BULB_FROM_REL_HUM", F3R1, "t_dry_bulb,rel_hum,pressure", "Wet-bulb temperature from relative humidity. Returns degC.", "Dry-bulb temperature in degC, -100 to 200.", "Relative humidity fraction, 0 to 1.", "Total pressure in Pa, above 0.") \
    X(t_wet_bulb_from_t_dew_point_si_f32, "SI32_T_WET_BULB_FROM_T_DEW_POINT", F3R1, "t_dry_bulb,t_dew_point,pressure", "Wet-bulb temperature from dew-point temperature. Returns degC.", "Dry-bulb temperature in degC, -100 to 200.", "Dew-point temperature in degC, at most the dry bulb.", "Total pressure in Pa, above 0.") \
    X(vap_pres_from_hum_ratio_si_f32, "SI32_VAP_PRES_FROM_HUM_RATIO", F2R1, "hum_ratio,pressure", "Vapour pressure from humidity ratio. Returns Pa.", "Humidity ratio in kg/kg, 0 or more.", "Total pressure in Pa, above 0.", NULL) \
    X(vap_pres_from_rel_hum_si_f32, "SI32_VAP_PRES_FROM_REL_HUM", F2R1, "t_dry_bulb,rel_hum", "Vapour pressure from relative humidity. Returns Pa.", "Dry-bulb temperature in degC, -100 to 200.", "Relative humidity fraction, 0 to 1.", NULL) \
    X(vap_pres_from_t_dew_point_si_f32, "SI32_VAP_PRES_FROM_T_DEW_POINT", F1R1, "t_dew_point", "Vapour pressure from dew-point temperature. Returns Pa.", "Dew-point temperature in degC, -100 to 200.", NULL, NULL) \
    X(vapor_pressure_deficit_si_f32, "SI32_VAPOR_PRESSURE_DEFICIT", F3R1, "t_dry_bulb,hum_ratio,pressure", "Saturation vapour pressure minus vapour pressure. Returns Pa.", "Dry-bulb temperature in degC, -100 to 200.", "Humidity ratio in kg/kg, 0 or more.", "Total pressure in Pa, above 0.")

#define XLL_COMFORT_UDF_LIST(X) \
    X(heat_index_f, "HEAT_INDEX_F", B2R1, "t_f,rel_hum", "Heat index in degF inside the fitted range.", "Air temperature in degF.", "Relative humidity fraction, 0 to 1.", NULL) \
    X(heat_index_f_or_air, "HEAT_INDEX_F_OR_AIR", B2R1, "t_f,rel_hum", "Heat index in degF or air temperature outside the fitted range.", "Air temperature in degF.", "Relative humidity fraction, 0 to 1.", NULL) \
    X(heat_index_c, "HEAT_INDEX_C", B2R1, "t_c,rel_hum", "Heat index in degC inside the fitted range.", "Air temperature in degC.", "Relative humidity fraction, 0 to 1.", NULL) \
    X(heat_index_c_or_air, "HEAT_INDEX_C_OR_AIR", B2R1, "t_c,rel_hum", "Heat index in degC or air temperature outside the fitted range.", "Air temperature in degC.", "Relative humidity fraction, 0 to 1.", NULL) \
    X(wind_chill_f, "WIND_CHILL_F", B2R1, "t_f,v_mph", "Wind chill in degF inside the wind-chill range.", "Air temperature in degF.", "Wind speed in miles per hour.", NULL) \
    X(wind_chill_f_or_air, "WIND_CHILL_F_OR_AIR", B2R1, "t_f,v_mph", "Wind chill in degF or air temperature outside the range.", "Air temperature in degF.", "Wind speed in miles per hour.", NULL) \
    X(wind_chill_c, "WIND_CHILL_C", B2R1, "t_c,v_kmh", "Wind chill in degC inside the wind-chill range.", "Air temperature in degC.", "Wind speed in kilometres per hour.", NULL) \
    X(wind_chill_c_or_air, "WIND_CHILL_C_OR_AIR", B2R1, "t_c,v_kmh", "Wind chill in degC or air temperature outside the range.", "Air temperature in degC.", "Wind speed in kilometres per hour.", NULL) \
    X(humidex, "HUMIDEX", B2R1, "t_c,dew_point_c", "Humidex number from air and dew-point temperatures.", "Air temperature in degC.", "Dew-point temperature in degC, at most the air temperature.", NULL) \
    X(humidex_from_rh, "HUMIDEX_FROM_RH", B2R1, "t_c,rel_hum", "Humidex number from air temperature and relative humidity.", "Air temperature in degC.", "Relative humidity fraction, 0 to 1.", NULL) \
    X(heat_index_in_fitted_range, "HEAT_INDEX_IN_FITTED_RANGE", I2R1, "t_f,rel_hum", "Returns 1 inside the heat-index fitted range, else 0; NaN gives 0.", "Air temperature in degF.", "Relative humidity fraction, 0 to 1.", NULL) \
    X(humidex_band, "HUMIDEX_BAND", I1R1, "humidex", "Humidex band: 0 under 20, 1 below 30, 2 below 40, 3 through 45, 4 above 45. NaN gives 0.", "Humidex number.", NULL, NULL)

#define XLL_PROCESS_UDF_LIST(X) \
    X(mix_streams_si, "SI_MIX_STREAMS", B7R6, "m1,t1,w1,m2,t2,w2,pressure", "Mixes two moist-air streams. In SI units. Row: dry_air_flow (kg/s), t_dry_bulb (degC), hum_ratio (kg/kg), enthalpy (J/kg), rel_hum (1), fog (1 when liquid water forms, else 0).", "Dry-air mass flow of stream 1, in kg/s.", "Dry-bulb temperature of stream 1, in degC.", "Humidity ratio of stream 1, in kg/kg.", "Dry-air mass flow of stream 2, in kg/s.", "Dry-bulb temperature of stream 2, in degC.", "Humidity ratio of stream 2, in kg/kg.", "Total pressure in Pa, above 0.") \
    X(mix_fraction_for_temperature_si, "SI_MIX_FRACTION_FOR_TEMPERATURE", B6R1, "t1,w1,t2,w2,t_target,pressure", "Dry-air mass fraction of stream 1 that gives a target dry-bulb temperature. In SI units. Mass fraction of stream 1, dimensionless (1).", "Dry-bulb temperature of stream 1, in degC.", "Humidity ratio of stream 1, in kg/kg.", "Dry-bulb temperature of stream 2, in degC.", "Humidity ratio of stream 2, in kg/kg.", "Target dry-bulb temperature, in degC.", "Total pressure in Pa, above 0.") \
    X(mix_fraction_for_humidity_si, "SI_MIX_FRACTION_FOR_HUMIDITY", B3R1, "w1,w2,w_target", "Dry-air mass fraction of stream 1 that gives a target humidity ratio. In SI units. Mass fraction of stream 1, dimensionless (1).", "Humidity ratio of stream 1, in kg/kg.", "Humidity ratio of stream 2, in kg/kg.", "Target humidity ratio, in kg/kg.") \
    X(sensible_heat_si, "SI_SENSIBLE_HEAT", B5R1, "m,t_in,t_out,w,pressure", "Sensible heat flow that heats or cools a moist-air stream. In SI units. Sensible heat flow, in W.", "Dry-air mass flow, in kg/s.", "Inlet dry-bulb temperature, in degC.", "Outlet dry-bulb temperature, in degC.", "Humidity ratio, in kg/kg.", "Total pressure in Pa, above 0.") \
    X(coil_loads_si, "SI_COIL_LOADS", B6R5, "m,t_in,w_in,t_out,w_out,t_condensate", "Loads of a cooling coil that dehumidifies a moist-air stream. In SI units. Row: condensate_flow (kg/s), total, sensible, latent (W), sensible_heat_ratio (1).", "Dry-air mass flow, in kg/s.", "Inlet dry-bulb temperature, in degC.", "Inlet humidity ratio, in kg/kg.", "Outlet dry-bulb temperature, in degC.", "Outlet humidity ratio, in kg/kg.", "Condensate temperature, in degC.") \
    X(humidify_steam_si, "SI_HUMIDIFY_STEAM", B6R4, "m,t_in,w_in,steam_flow,steam_enthalpy,pressure", "State of moist air after steam injection. In SI units. Row: t_dry_bulb (degC), hum_ratio (kg/kg), enthalpy (J/kg), rel_hum (1).", "Dry-air mass flow, in kg/s.", "Inlet dry-bulb temperature, in degC.", "Inlet humidity ratio, in kg/kg.", "Steam mass flow, in kg/s.", "Steam enthalpy, in J/kg.", "Total pressure in Pa, above 0.") \
    X(humidify_adiabatic_si, "SI_HUMIDIFY_ADIABATIC", B4R4, "t_in,w_in,effectiveness,pressure", "State of moist air after adiabatic humidification. In SI units. Row: t_dry_bulb (degC), hum_ratio (kg/kg), enthalpy (J/kg), rel_hum (1).", "Inlet dry-bulb temperature, in degC.", "Inlet humidity ratio, in kg/kg.", "Saturation effectiveness, 0 to 1.", "Total pressure in Pa, above 0.") \
    X(coil_bypass_si, "SI_COIL_BYPASS", B5R4, "t_in,w_in,t_apparatus_dew_point,bypass_factor,pressure", "State of moist air that leaves a cooling coil with a bypass factor. In SI units. Row: t_dry_bulb (degC), hum_ratio (kg/kg), enthalpy (J/kg), rel_hum (1).", "Inlet dry-bulb temperature, in degC.", "Inlet humidity ratio, in kg/kg.", "Apparatus dew-point temperature, in degC.", "Bypass factor, 0 to 1.", "Total pressure in Pa, above 0.") \
    X(bypass_factor_of_si, "SI_BYPASS_FACTOR_OF", B3R1, "h_in,h_out,h_adp", "Bypass factor of a coil from three enthalpies. In SI units. Bypass factor, dimensionless (1).", "Inlet enthalpy, in J/kg.", "Outlet enthalpy, in J/kg.", "Enthalpy at the apparatus dew point, in J/kg.") \
    X(dry_air_mass_flow_si, "SI_DRY_AIR_MASS_FLOW", B4R1, "volume_flow,t,w,pressure", "Dry-air mass flow from a volume flow. In SI units. Dry-air mass flow, in kg/s.", "Volume flow, in m3/s.", "Dry-bulb temperature, in degC.", "Humidity ratio, in kg/kg.", "Total pressure in Pa, above 0.") \
    X(mix_streams_ip, "MIX_STREAMS", B7R6, "m1,t1,w1,m2,t2,w2,pressure", "Mixes two moist-air streams. In IP units. Row: dry_air_flow (lb/s), t_dry_bulb (degF), hum_ratio (kg/kg), enthalpy (Btu/lb), rel_hum (1), fog (1 when liquid water forms, else 0).", "Dry-air mass flow of stream 1, in lb/s.", "Dry-bulb temperature of stream 1, in degF.", "Humidity ratio of stream 1, in kg/kg.", "Dry-air mass flow of stream 2, in lb/s.", "Dry-bulb temperature of stream 2, in degF.", "Humidity ratio of stream 2, in kg/kg.", "Total pressure in psi, above 0.") \
    X(mix_fraction_for_temperature_ip, "MIX_FRACTION_FOR_TEMPERATURE", B6R1, "t1,w1,t2,w2,t_target,pressure", "Dry-air mass fraction of stream 1 that gives a target dry-bulb temperature. In IP units. Mass fraction of stream 1, dimensionless (1).", "Dry-bulb temperature of stream 1, in degF.", "Humidity ratio of stream 1, in kg/kg.", "Dry-bulb temperature of stream 2, in degF.", "Humidity ratio of stream 2, in kg/kg.", "Target dry-bulb temperature, in degF.", "Total pressure in psi, above 0.") \
    X(mix_fraction_for_humidity_ip, "MIX_FRACTION_FOR_HUMIDITY", B3R1, "w1,w2,w_target", "Dry-air mass fraction of stream 1 that gives a target humidity ratio. In IP units. Mass fraction of stream 1, dimensionless (1).", "Humidity ratio of stream 1, in kg/kg.", "Humidity ratio of stream 2, in kg/kg.", "Target humidity ratio, in kg/kg.") \
    X(sensible_heat_ip, "SENSIBLE_HEAT", B5R1, "m,t_in,t_out,w,pressure", "Sensible heat flow that heats or cools a moist-air stream. In IP units. Sensible heat flow, in Btu/s.", "Dry-air mass flow, in lb/s.", "Inlet dry-bulb temperature, in degF.", "Outlet dry-bulb temperature, in degF.", "Humidity ratio, in kg/kg.", "Total pressure in psi, above 0.") \
    X(coil_loads_ip, "COIL_LOADS", B6R5, "m,t_in,w_in,t_out,w_out,t_condensate", "Loads of a cooling coil that dehumidifies a moist-air stream. In IP units. Row: condensate_flow (lb/s), total, sensible, latent (Btu/s), sensible_heat_ratio (1).", "Dry-air mass flow, in lb/s.", "Inlet dry-bulb temperature, in degF.", "Inlet humidity ratio, in kg/kg.", "Outlet dry-bulb temperature, in degF.", "Outlet humidity ratio, in kg/kg.", "Condensate temperature, in degF.") \
    X(humidify_steam_ip, "HUMIDIFY_STEAM", B6R4, "m,t_in,w_in,steam_flow,steam_enthalpy,pressure", "State of moist air after steam injection. In IP units. Row: t_dry_bulb (degF), hum_ratio (kg/kg), enthalpy (Btu/lb), rel_hum (1).", "Dry-air mass flow, in lb/s.", "Inlet dry-bulb temperature, in degF.", "Inlet humidity ratio, in kg/kg.", "Steam mass flow, in lb/s.", "Steam enthalpy, in Btu/lb.", "Total pressure in psi, above 0.") \
    X(humidify_adiabatic_ip, "HUMIDIFY_ADIABATIC", B4R4, "t_in,w_in,effectiveness,pressure", "State of moist air after adiabatic humidification. In IP units. Row: t_dry_bulb (degF), hum_ratio (kg/kg), enthalpy (Btu/lb), rel_hum (1).", "Inlet dry-bulb temperature, in degF.", "Inlet humidity ratio, in kg/kg.", "Saturation effectiveness, 0 to 1.", "Total pressure in psi, above 0.") \
    X(coil_bypass_ip, "COIL_BYPASS", B5R4, "t_in,w_in,t_apparatus_dew_point,bypass_factor,pressure", "State of moist air that leaves a cooling coil with a bypass factor. In IP units. Row: t_dry_bulb (degF), hum_ratio (kg/kg), enthalpy (Btu/lb), rel_hum (1).", "Inlet dry-bulb temperature, in degF.", "Inlet humidity ratio, in kg/kg.", "Apparatus dew-point temperature, in degF.", "Bypass factor, 0 to 1.", "Total pressure in psi, above 0.") \
    X(bypass_factor_of_ip, "BYPASS_FACTOR_OF", B3R1, "h_in,h_out,h_adp", "Bypass factor of a coil from three enthalpies. In IP units. Bypass factor, dimensionless (1).", "Inlet enthalpy, in Btu/lb.", "Outlet enthalpy, in Btu/lb.", "Enthalpy at the apparatus dew point, in Btu/lb.") \
    X(dry_air_mass_flow_ip, "DRY_AIR_MASS_FLOW", B4R1, "volume_flow,t,w,pressure", "Dry-air mass flow from a volume flow. In IP units. Dry-air mass flow, in lb/s.", "Volume flow, in ft3/s.", "Dry-bulb temperature, in degF.", "Humidity ratio, in kg/kg.", "Total pressure in psi, above 0.")

#define XLL_UDF_LIST(X) XLL_CORE_UDF_LIST(X) XLL_COMFORT_UDF_LIST(X) XLL_PROCESS_UDF_LIST(X)

#endif
