/* One line for each UDF:
 * X(name, id, shape, argument names, function help, help of argument 1, 2, 3)
 * The C function is rm_psychro_<name>, the UDF export xll_<name>, the Excel name PSYCHRO.<id>.
 * Shapes: B3R1 = three doubles in, one value out; B3R7 = three doubles in, a row of seven. */
#ifndef RICEMATH_PSYCHRO_UDF_LIST_H
#define RICEMATH_PSYCHRO_UDF_LIST_H

/* For each shape: the count of values, and the C function's output arguments in `out`. */
#define COUNT_B3R1 1
#define COUNT_B3R7 7
#define OUT_B3R1 &out[0]
#define OUT_B3R7 &out[0], &out[1], &out[2], &out[3], &out[4], &out[5], &out[6]

#define XLL_UDF_LIST(X) \
    X(calc_from_rel_hum_ip, "CALC_FROM_REL_HUM", B3R7, "t_dry_bulb,rel_hum,pressure", "All IP moist-air properties from relative humidity. Row: hum_ratio lb/lb, t_wet_bulb degF, t_dew_point degF, vap_pres psi, enthalpy Btu/lb, volume ft3/lb, degree_of_saturation.", "Dry-bulb temperature in degF, -148 to 392.", "Relative humidity fraction, 0 to 1.", "Total pressure in psi, above 0.") \
    X(calc_from_t_dew_point_ip, "CALC_FROM_T_DEW_POINT", B3R7, "t_dry_bulb,t_dew_point,pressure", "All IP moist-air properties from dew-point temperature. Row: hum_ratio lb/lb, t_wet_bulb degF, rel_hum, vap_pres psi, enthalpy Btu/lb, volume ft3/lb, degree_of_saturation.", "Dry-bulb temperature in degF, -148 to 392.", "Dew-point temperature in degF, -148 to 392, at most the dry bulb.", "Total pressure in psi, above 0.") \
    X(calc_from_t_wet_bulb_ip, "CALC_FROM_T_WET_BULB", B3R7, "t_dry_bulb,t_wet_bulb,pressure", "All IP moist-air properties from wet-bulb temperature. Row: hum_ratio lb/lb, t_dew_point degF, rel_hum, vap_pres psi, enthalpy Btu/lb, volume ft3/lb, degree_of_saturation.", "Dry-bulb temperature in degF, -148 to 392.", "Wet-bulb temperature in degF, -148 to 392, at most the dry bulb.", "Total pressure in psi, above 0.") \
    X(degree_of_saturation_ip, "DEGREE_OF_SATURATION", B3R1, "t_dry_bulb,hum_ratio,pressure", "IP humidity ratio divided by saturated humidity ratio. Returns degree of saturation, dimensionless (1).", "Dry-bulb temperature in degF, -148 to 392.", "Humidity ratio in lb/lb, 0 or more; floored at 1e-7.", "Total pressure in psi, above 0.")

#endif
