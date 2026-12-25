import { call, engine } from "./engine.ts";

/**
 * Heat index in degF from air temperature and relative humidity.
 * @customfunction HEAT_INDEX_F
 * @param t_f Air temperature in degF, inside the fitted range of the formula.
 * @param rel_hum Relative humidity fraction, 0 to 1.
 * @returns Heat index in degF.
 */
export function heat_index_f(t_f: number, rel_hum: number): number {
  return call(() => engine().comfort.heat_index_f(t_f, rel_hum));
}
/**
 * Heat index in degC from air temperature and relative humidity.
 * @customfunction HEAT_INDEX_C
 * @param t_c Air temperature in degC, inside the fitted range of the formula.
 * @param rel_hum Relative humidity fraction, 0 to 1.
 * @returns Heat index in degC.
 */
export function heat_index_c(t_c: number, rel_hum: number): number {
  return call(() => engine().comfort.heat_index_c(t_c, rel_hum));
}
/**
 * Heat index in degF, or the air temperature when the heat index does not apply.
 * @customfunction HEAT_INDEX_F_OR_AIR
 * @param t_f Air temperature in degF.
 * @param rel_hum Relative humidity fraction, 0 to 1.
 * @returns Heat index or air temperature, in degF.
 */
export function heat_index_f_or_air(t_f: number, rel_hum: number): number {
  return call(() => engine().comfort.heat_index_f_or_air(t_f, rel_hum));
}
/**
 * Heat index in degC, or the air temperature when the heat index does not apply.
 * @customfunction HEAT_INDEX_C_OR_AIR
 * @param t_c Air temperature in degC.
 * @param rel_hum Relative humidity fraction, 0 to 1.
 * @returns Heat index or air temperature, in degC.
 */
export function heat_index_c_or_air(t_c: number, rel_hum: number): number {
  return call(() => engine().comfort.heat_index_c_or_air(t_c, rel_hum));
}
/**
 * Tells whether a point is inside the fitted range of the heat index formula.
 * @customfunction HEAT_INDEX_IN_FITTED_RANGE
 * @param t_f Air temperature in degF.
 * @param rel_hum Relative humidity fraction, 0 to 1.
 * @returns 1 when the point is inside the fitted range, else 0.
 */
export function heat_index_in_fitted_range(t_f: number, rel_hum: number): number {
  return call(() => engine().comfort.heat_index_in_fitted_range(t_f, rel_hum));
}
/**
 * Wind chill in degF from air temperature and wind speed.
 * @customfunction WIND_CHILL_F
 * @param t_f Air temperature in degF.
 * @param v_mph Wind speed in miles per hour.
 * @returns Wind chill in degF.
 */
export function wind_chill_f(t_f: number, v_mph: number): number {
  return call(() => engine().comfort.wind_chill_f(t_f, v_mph));
}
/**
 * Wind chill in degC from air temperature and wind speed.
 * @customfunction WIND_CHILL_C
 * @param t_c Air temperature in degC.
 * @param v_kmh Wind speed in kilometres per hour.
 * @returns Wind chill in degC.
 */
export function wind_chill_c(t_c: number, v_kmh: number): number {
  return call(() => engine().comfort.wind_chill_c(t_c, v_kmh));
}
/**
 * Wind chill in degF, or the air temperature when the wind chill does not apply.
 * @customfunction WIND_CHILL_F_OR_AIR
 * @param t_f Air temperature in degF.
 * @param v_mph Wind speed in miles per hour.
 * @returns Wind chill or air temperature, in degF.
 */
export function wind_chill_f_or_air(t_f: number, v_mph: number): number {
  return call(() => engine().comfort.wind_chill_f_or_air(t_f, v_mph));
}
/**
 * Wind chill in degC, or the air temperature when the wind chill does not apply.
 * @customfunction WIND_CHILL_C_OR_AIR
 * @param t_c Air temperature in degC.
 * @param v_kmh Wind speed in kilometres per hour.
 * @returns Wind chill or air temperature, in degC.
 */
export function wind_chill_c_or_air(t_c: number, v_kmh: number): number {
  return call(() => engine().comfort.wind_chill_c_or_air(t_c, v_kmh));
}
/**
 * Humidex from air temperature and dew-point temperature.
 * @customfunction HUMIDEX
 * @param t_c Air temperature in degC.
 * @param dew_point_c Dew-point temperature in degC.
 * @returns Humidex, dimensionless.
 */
export function humidex(t_c: number, dew_point_c: number): number {
  return call(() => engine().comfort.humidex(t_c, dew_point_c));
}
/**
 * Humidex from air temperature and relative humidity.
 * @customfunction HUMIDEX_FROM_RH
 * @param t_c Air temperature in degC.
 * @param rel_hum Relative humidity fraction, 0 to 1.
 * @returns Humidex, dimensionless.
 */
export function humidex_from_rh(t_c: number, rel_hum: number): number {
  return call(() => engine().comfort.humidex_from_rh(t_c, rel_hum));
}
/**
 * Comfort band of a humidex value.
 * @customfunction HUMIDEX_BAND
 * @param humidex Humidex value.
 * @returns Band number: 0 under 20, 1 from 20 to 29, 2 from 30 to 39, 3 from 40 to 45, 4 over 45.
 */
export function humidex_band(humidex: number): number {
  return call(() => engine().comfort.humidex_band(humidex));
}
