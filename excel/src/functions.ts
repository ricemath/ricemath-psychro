import { call, engine } from "./engine.ts";

/**
 * All IP moist-air properties from relative humidity.
 * @customfunction CALC_FROM_REL_HUM
 * @param t_dry_bulb Dry-bulb temperature in degF, -148 to 392.
 * @param rel_hum Relative humidity fraction, 0 to 1.
 * @param pressure Total pressure in psi, above 0.
 * @returns Row: hum_ratio (lb/lb), t_wet_bulb (degF), t_dew_point (degF), rel_hum (1), vap_pres (psi), moist_air_enthalpy (Btu/lb), moist_air_volume (ft3/lb), degree_of_saturation (1).
 */
export function calc_from_rel_hum(
  t_dry_bulb: number,
  rel_hum: number,
  pressure: number,
): number[][] {
  return call(() => [Array.from(engine().f64.ip.calc_from_rel_hum(t_dry_bulb, rel_hum, pressure))]);
}

/**
 * All IP moist-air properties from dew-point temperature.
 * @customfunction CALC_FROM_T_DEW_POINT
 * @param t_dry_bulb Dry-bulb temperature in degF, -148 to 392.
 * @param t_dew_point Dew-point temperature in degF, -148 to 392, at most the dry bulb.
 * @param pressure Total pressure in psi, above 0.
 * @returns Row: hum_ratio (lb/lb), t_wet_bulb (degF), t_dew_point (degF), rel_hum (1), vap_pres (psi), moist_air_enthalpy (Btu/lb), moist_air_volume (ft3/lb), degree_of_saturation (1).
 */
export function calc_from_t_dew_point(
  t_dry_bulb: number,
  t_dew_point: number,
  pressure: number,
): number[][] {
  return call(() => [
    Array.from(engine().f64.ip.calc_from_t_dew_point(t_dry_bulb, t_dew_point, pressure)),
  ]);
}

/**
 * All IP moist-air properties from wet-bulb temperature.
 * @customfunction CALC_FROM_T_WET_BULB
 * @param t_dry_bulb Dry-bulb temperature in degF, -148 to 392.
 * @param t_wet_bulb Wet-bulb temperature in degF, -148 to 392, at most the dry bulb.
 * @param pressure Total pressure in psi, above 0.
 * @returns Row: hum_ratio (lb/lb), t_wet_bulb (degF), t_dew_point (degF), rel_hum (1), vap_pres (psi), moist_air_enthalpy (Btu/lb), moist_air_volume (ft3/lb), degree_of_saturation (1).
 */
export function calc_from_t_wet_bulb(
  t_dry_bulb: number,
  t_wet_bulb: number,
  pressure: number,
): number[][] {
  return call(() => [
    Array.from(engine().f64.ip.calc_from_t_wet_bulb(t_dry_bulb, t_wet_bulb, pressure)),
  ]);
}

/**
 * IP humidity ratio divided by saturated humidity ratio.
 * @customfunction DEGREE_OF_SATURATION
 * @param t_dry_bulb Dry-bulb temperature in degF, -148 to 392.
 * @param hum_ratio Humidity ratio in lb/lb, 0 or more; floored at 1e-7.
 * @param pressure Total pressure in psi, above 0.
 * @returns Degree of saturation, dimensionless (1).
 */
export function degree_of_saturation(
  t_dry_bulb: number,
  hum_ratio: number,
  pressure: number,
): number {
  return call(() => engine().f64.ip.degree_of_saturation(t_dry_bulb, hum_ratio, pressure));
}
