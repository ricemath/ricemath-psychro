/* One line for each UDF:
 * X(name, id, shape, argument names, function help, help of argument 1, 2, 3); name is the C
 * function without rm_psychro_, id the Excel name after PSYCHRO. Shapes: B1R1, B2R1, B3R1 one
 * value from 1, 2 or 3 inputs; B3R7 a row of 7 from 3 inputs. TYPE_ is the registration text. */
#ifndef RICEMATH_PSYCHRO_UDF_LIST_H
#define RICEMATH_PSYCHRO_UDF_LIST_H
#define COUNT_B1R1 1
#define COUNT_B2R1 1
#define COUNT_B3R1 1
#define COUNT_B3R7 7
#define NARGS_B1R1 1
#define NARGS_B2R1 2
#define NARGS_B3R1 3
#define NARGS_B3R7 3
#define TYPE_B1R1 "QB$"
#define TYPE_B2R1 "QBB$"
#define TYPE_B3R1 "QBBB$"
#define TYPE_B3R7 "QBBB$"
#define CALL_B1R1(name, v, out) rm_psychro_##name((v)[0], &(out)[0])
#define CALL_B2R1(name, v, out) rm_psychro_##name((v)[0], (v)[1], &(out)[0])
#define CALL_B3R1(name, v, out) rm_psychro_##name((v)[0], (v)[1], (v)[2], &(out)[0])
#define CALL_B3R7(name, v, out)                                                                          \
    rm_psychro_##name((v)[0], (v)[1], (v)[2], &(out)[0], &(out)[1], &(out)[2], &(out)[3], &(out)[4], \
                      &(out)[5], &(out)[6])

#define XLL_UDF_LIST(X)                                                                                                      \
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
    X(rel_hum_from_hum_ratio_si, "SI_REL_HUM_FROM_HUM_RATIO", B3R1, "t_dry_bulb,hum_ratio,pressure", "Relative humidity from humidity ratio. Returns a fraction (1).", "Dry-bulb temperature in degC, -100 to 200.", "Humidity ratio in kg/kg, 0 or more.", "Total pressure in Pa, above 0.")

#endif
