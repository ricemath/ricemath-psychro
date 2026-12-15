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

/** Density of dry air from dry-bulb temperature and pressure.
 * @customfunction DRY_AIR_DENSITY
 * @param t_dry_bulb Dry-bulb temperature, in degF. The source states no range. Tested from -148 to 392.
 * @param pressure Total pressure in psi, above 0.
 * @returns Density of dry air, in lb/ft3.
 */
export function dry_air_density(t_dry_bulb: number, pressure: number): number {
  return call(() => engine().f64.ip.dry_air_density(t_dry_bulb, pressure));
}
/** Enthalpy of dry air from dry-bulb temperature.
 * @customfunction DRY_AIR_ENTHALPY
 * @param t_dry_bulb Dry-bulb temperature, in degF. The source states no range. Tested from -148 to 392.
 * @returns Enthalpy of dry air, in Btu/lb.
 */
export function dry_air_enthalpy(t_dry_bulb: number): number {
  return call(() => engine().f64.ip.dry_air_enthalpy(t_dry_bulb));
}
/** Specific volume of dry air from dry-bulb temperature and pressure.
 * @customfunction DRY_AIR_VOLUME
 * @param t_dry_bulb Dry-bulb temperature, in degF. The source states no range. Tested from -148 to 392.
 * @param pressure Total pressure in psi, above 0.
 * @returns Specific volume of dry air, in ft3/lb.
 */
export function dry_air_volume(t_dry_bulb: number, pressure: number): number {
  return call(() => engine().f64.ip.dry_air_volume(t_dry_bulb, pressure));
}
/** Humidity ratio from moist-air enthalpy and dry-bulb temperature.
 * @customfunction HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB
 * @param enthalpy Enthalpy of moist air per mass of dry air, in Btu/lb. The source states no range. Tested from -15 to 1010.
 * @param t_dry_bulb Dry-bulb temperature, in degF. The source states no range. Tested from -148 to 392.
 * @returns Humidity ratio, mass of water per mass of dry air, in lb/lb.
 */
export function hum_ratio_from_enthalpy_and_t_dry_bulb(
  enthalpy: number,
  t_dry_bulb: number,
): number {
  return call(() => engine().f64.ip.hum_ratio_from_enthalpy_and_t_dry_bulb(enthalpy, t_dry_bulb));
}
/** Humidity ratio from dry-bulb temperature, relative humidity and pressure.
 * @customfunction HUM_RATIO_FROM_REL_HUM
 * @param t_dry_bulb Dry-bulb temperature, in degF. Valid from -148 to 392.
 * @param rel_hum Relative humidity, fraction, in 1. Valid from 0 to 1.
 * @param pressure Total pressure in psi, above 0.
 * @returns Humidity ratio, mass of water per mass of dry air, in lb/lb.
 */
export function hum_ratio_from_rel_hum(
  t_dry_bulb: number,
  rel_hum: number,
  pressure: number,
): number {
  return call(() => engine().f64.ip.hum_ratio_from_rel_hum(t_dry_bulb, rel_hum, pressure));
}
/** Humidity ratio from specific humidity.
 * @customfunction HUM_RATIO_FROM_SPECIFIC_HUM
 * @param specific_hum Specific humidity, mass of water per mass of moist air, in lb/lb. Valid from 0 to 1 (the upper limit is excluded).
 * @returns Humidity ratio, mass of water per mass of dry air, in lb/lb.
 */
export function hum_ratio_from_specific_hum(specific_hum: number): number {
  return call(() => engine().f64.ip.hum_ratio_from_specific_hum(specific_hum));
}
/** Humidity ratio from dew-point temperature and pressure.
 * @customfunction HUM_RATIO_FROM_T_DEW_POINT
 * @param t_dew_point Dew-point temperature, in degF. Valid from -148 to 392.
 * @param pressure Total pressure in psi, above 0.
 * @returns Humidity ratio, mass of water per mass of dry air, in lb/lb.
 */
export function hum_ratio_from_t_dew_point(t_dew_point: number, pressure: number): number {
  return call(() => engine().f64.ip.hum_ratio_from_t_dew_point(t_dew_point, pressure));
}
/** Humidity ratio from dry-bulb and wet-bulb temperatures and pressure.
 * @customfunction HUM_RATIO_FROM_T_WET_BULB
 * @param t_dry_bulb Dry-bulb temperature, in degF. The source states no range. Tested from -148 to 392.
 * @param t_wet_bulb Wet-bulb temperature, in degF. Valid from -148 to 392.
 * @param pressure Total pressure in psi, above 0.
 * @returns Humidity ratio, mass of water per mass of dry air, in lb/lb.
 */
export function hum_ratio_from_t_wet_bulb(
  t_dry_bulb: number,
  t_wet_bulb: number,
  pressure: number,
): number {
  return call(() => engine().f64.ip.hum_ratio_from_t_wet_bulb(t_dry_bulb, t_wet_bulb, pressure));
}
/** Humidity ratio from vapour pressure and total pressure.
 * @customfunction HUM_RATIO_FROM_VAP_PRES
 * @param vap_pres Partial pressure of water vapour in moist air, in psi. Valid from 0 upward.
 * @param pressure Total pressure in psi, above 0.
 * @returns Humidity ratio, mass of water per mass of dry air, in lb/lb.
 */
export function hum_ratio_from_vap_pres(vap_pres: number, pressure: number): number {
  return call(() => engine().f64.ip.hum_ratio_from_vap_pres(vap_pres, pressure));
}
/** Density of moist air: mass of dry air plus water per volume.
 * @customfunction MOIST_AIR_DENSITY
 * @param t_dry_bulb Dry-bulb temperature, in degF. The source states no range. Tested from -148 to 392.
 * @param hum_ratio Humidity ratio, mass of water per mass of dry air, in lb/lb. Valid from 0 upward.
 * @param pressure Total pressure in psi, above 0.
 * @returns Density of moist air (mass of dry air plus water per volume), in lb/ft3.
 */
export function moist_air_density(t_dry_bulb: number, hum_ratio: number, pressure: number): number {
  return call(() => engine().f64.ip.moist_air_density(t_dry_bulb, hum_ratio, pressure));
}
/** Enthalpy of moist air per mass of dry air.
 * @customfunction MOIST_AIR_ENTHALPY
 * @param t_dry_bulb Dry-bulb temperature, in degF. The source states no range. Tested from -148 to 392.
 * @param hum_ratio Humidity ratio, mass of water per mass of dry air, in lb/lb. Valid from 0 upward.
 * @returns Enthalpy of moist air per mass of dry air, in Btu/lb.
 */
export function moist_air_enthalpy(t_dry_bulb: number, hum_ratio: number): number {
  return call(() => engine().f64.ip.moist_air_enthalpy(t_dry_bulb, hum_ratio));
}
/** Specific volume of moist air per mass of dry air.
 * @customfunction MOIST_AIR_VOLUME
 * @param t_dry_bulb Dry-bulb temperature, in degF. The source states no range. Tested from -148 to 392.
 * @param hum_ratio Humidity ratio, mass of water per mass of dry air, in lb/lb. Valid from 0 upward.
 * @param pressure Total pressure in psi, above 0.
 * @returns Specific volume of moist air per mass of dry air, in ft3/lb.
 */
export function moist_air_volume(t_dry_bulb: number, hum_ratio: number, pressure: number): number {
  return call(() => engine().f64.ip.moist_air_volume(t_dry_bulb, hum_ratio, pressure));
}
/** Relative humidity from dry-bulb temperature, humidity ratio and pressure.
 * @customfunction REL_HUM_FROM_HUM_RATIO
 * @param t_dry_bulb Dry-bulb temperature, in degF. Valid from -148 to 392.
 * @param hum_ratio Humidity ratio, mass of water per mass of dry air, in lb/lb. Valid from 0 upward.
 * @param pressure Total pressure in psi, above 0.
 * @returns Relative humidity, fraction, in 1.
 */
export function rel_hum_from_hum_ratio(
  t_dry_bulb: number,
  hum_ratio: number,
  pressure: number,
): number {
  return call(() => engine().f64.ip.rel_hum_from_hum_ratio(t_dry_bulb, hum_ratio, pressure));
}
/** Relative humidity from dry-bulb and dew-point temperatures.
 * @customfunction REL_HUM_FROM_T_DEW_POINT
 * @param t_dry_bulb Dry-bulb temperature, in degF. Valid from -148 to 392.
 * @param t_dew_point Dew-point temperature, in degF. Valid from -148 to 392.
 * @returns Relative humidity, fraction, in 1.
 */
export function rel_hum_from_t_dew_point(t_dry_bulb: number, t_dew_point: number): number {
  return call(() => engine().f64.ip.rel_hum_from_t_dew_point(t_dry_bulb, t_dew_point));
}
/** Relative humidity from dry-bulb and wet-bulb temperatures and pressure.
 * @customfunction REL_HUM_FROM_T_WET_BULB
 * @param t_dry_bulb Dry-bulb temperature, in degF. Valid from -148 to 392.
 * @param t_wet_bulb Wet-bulb temperature, in degF. Valid from -148 to 392.
 * @param pressure Total pressure in psi, above 0.
 * @returns Relative humidity, fraction, in 1.
 */
export function rel_hum_from_t_wet_bulb(
  t_dry_bulb: number,
  t_wet_bulb: number,
  pressure: number,
): number {
  return call(() => engine().f64.ip.rel_hum_from_t_wet_bulb(t_dry_bulb, t_wet_bulb, pressure));
}
/** Relative humidity from dry-bulb temperature and vapour pressure.
 * @customfunction REL_HUM_FROM_VAP_PRES
 * @param t_dry_bulb Dry-bulb temperature, in degF. Valid from -148 to 392.
 * @param vap_pres Partial pressure of water vapour in moist air, in psi. Valid from 0 upward.
 * @returns Relative humidity, fraction, in 1.
 */
export function rel_hum_from_vap_pres(t_dry_bulb: number, vap_pres: number): number {
  return call(() => engine().f64.ip.rel_hum_from_vap_pres(t_dry_bulb, vap_pres));
}
/** Enthalpy of saturated air from dry-bulb temperature and pressure.
 * @customfunction SAT_AIR_ENTHALPY
 * @param t_dry_bulb Dry-bulb temperature, in degF. Valid from -148 to 392.
 * @param pressure Total pressure in psi, above 0.
 * @returns Enthalpy of saturated air per mass of dry air, in Btu/lb.
 */
export function sat_air_enthalpy(t_dry_bulb: number, pressure: number): number {
  return call(() => engine().f64.ip.sat_air_enthalpy(t_dry_bulb, pressure));
}
/** Humidity ratio of saturated air from dry-bulb temperature and pressure.
 * @customfunction SAT_HUM_RATIO
 * @param t_dry_bulb Dry-bulb temperature, in degF. Valid from -148 to 392.
 * @param pressure Total pressure in psi, above 0.
 * @returns Humidity ratio of saturated air, in lb/lb.
 */
export function sat_hum_ratio(t_dry_bulb: number, pressure: number): number {
  return call(() => engine().f64.ip.sat_hum_ratio(t_dry_bulb, pressure));
}
/** Saturation vapour pressure of water over ice or liquid water, from dry-bulb temperature.
 * @customfunction SAT_VAP_PRES
 * @param t_dry_bulb Dry-bulb temperature, in degF. Valid from -148 to 392.
 * @returns Saturation vapour pressure, in psi.
 */
export function sat_vap_pres(t_dry_bulb: number): number {
  return call(() => engine().f64.ip.sat_vap_pres(t_dry_bulb));
}
/** Sea-level pressure from station pressure, altitude and dry-bulb temperature.
 * @customfunction SEA_LEVEL_PRESSURE
 * @param station_pressure Observed pressure at the station altitude, in psi. The source states no range. Tested from 4.4 to 16.
 * @param altitude Altitude above sea level, in ft. The source states no range. Tested from -1000 to 30000.
 * @param t_dry_bulb Dry-bulb temperature, in degF. The source states no range. Tested from -148 to 392.
 * @returns Pressure reduced to sea level, in psi.
 */
export function sea_level_pressure(
  station_pressure: number,
  altitude: number,
  t_dry_bulb: number,
): number {
  return call(() => engine().f64.ip.sea_level_pressure(station_pressure, altitude, t_dry_bulb));
}
/** Specific humidity (water per mass of moist air) from humidity ratio.
 * @customfunction SPECIFIC_HUM_FROM_HUM_RATIO
 * @param hum_ratio Humidity ratio, mass of water per mass of dry air, in lb/lb. Valid from 0 upward.
 * @returns Specific humidity, mass of water per mass of moist air, in lb/lb.
 */
export function specific_hum_from_hum_ratio(hum_ratio: number): number {
  return call(() => engine().f64.ip.specific_hum_from_hum_ratio(hum_ratio));
}
/** Pressure of the standard atmosphere at an altitude.
 * @customfunction STANDARD_ATM_PRESSURE
 * @param altitude Altitude above sea level, in ft. The source states no range. Tested from -1000 to 30000.
 * @returns Pressure of the standard atmosphere at the altitude, in psi.
 */
export function standard_atm_pressure(altitude: number): number {
  return call(() => engine().f64.ip.standard_atm_pressure(altitude));
}
/** Temperature of the standard atmosphere at an altitude.
 * @customfunction STANDARD_ATM_TEMPERATURE
 * @param altitude Altitude above sea level, in ft. The source states no range. Tested from -1000 to 30000.
 * @returns Temperature of the standard atmosphere at the altitude, in degF.
 */
export function standard_atm_temperature(altitude: number): number {
  return call(() => engine().f64.ip.standard_atm_temperature(altitude));
}
/** Station pressure from sea-level pressure, altitude and dry-bulb temperature (inverse of `sea_level_pressure`).
 * @customfunction STATION_PRESSURE
 * @param sea_level_pressure Pressure reduced to sea level, in psi. The source states no range. Tested from 4.4 to 16.
 * @param altitude Altitude above sea level, in ft. The source states no range. Tested from -1000 to 30000.
 * @param t_dry_bulb Dry-bulb temperature, in degF. The source states no range. Tested from -148 to 392.
 * @returns Observed pressure at the station altitude, in psi.
 */
export function station_pressure(
  sea_level_pressure: number,
  altitude: number,
  t_dry_bulb: number,
): number {
  return call(() => engine().f64.ip.station_pressure(sea_level_pressure, altitude, t_dry_bulb));
}
/** Dew-point temperature from dry-bulb temperature, humidity ratio and pressure.
 * @customfunction T_DEW_POINT_FROM_HUM_RATIO
 * @param t_dry_bulb Dry-bulb temperature, in degF. Valid from -148 to 392.
 * @param hum_ratio Humidity ratio, mass of water per mass of dry air, in lb/lb. Valid from 0 upward.
 * @param pressure Total pressure in psi, above 0.
 * @returns Dew-point temperature, in degF.
 */
export function t_dew_point_from_hum_ratio(
  t_dry_bulb: number,
  hum_ratio: number,
  pressure: number,
): number {
  return call(() => engine().f64.ip.t_dew_point_from_hum_ratio(t_dry_bulb, hum_ratio, pressure));
}
/** Dew-point temperature from dry-bulb temperature and relative humidity.
 * @customfunction T_DEW_POINT_FROM_REL_HUM
 * @param t_dry_bulb Dry-bulb temperature, in degF. Valid from -148 to 392.
 * @param rel_hum Relative humidity, fraction, in 1. Valid from 0 to 1.
 * @returns Dew-point temperature, in degF.
 */
export function t_dew_point_from_rel_hum(t_dry_bulb: number, rel_hum: number): number {
  return call(() => engine().f64.ip.t_dew_point_from_rel_hum(t_dry_bulb, rel_hum));
}
/** Dew-point temperature from dry-bulb and wet-bulb temperatures and pressure.
 * @customfunction T_DEW_POINT_FROM_T_WET_BULB
 * @param t_dry_bulb Dry-bulb temperature, in degF. Valid from -148 to 392.
 * @param t_wet_bulb Wet-bulb temperature, in degF. Valid from -148 to 392.
 * @param pressure Total pressure in psi, above 0.
 * @returns Dew-point temperature, in degF.
 */
export function t_dew_point_from_t_wet_bulb(
  t_dry_bulb: number,
  t_wet_bulb: number,
  pressure: number,
): number {
  return call(() => engine().f64.ip.t_dew_point_from_t_wet_bulb(t_dry_bulb, t_wet_bulb, pressure));
}
/** Dew-point temperature from vapour pressure, by inverting `PsychroLib` `GetSatVapPres`.
 * @customfunction T_DEW_POINT_FROM_VAP_PRES
 * @param t_dry_bulb Dry-bulb temperature, in degF. Valid from -148 to 392.
 * @param vap_pres Partial pressure of water vapour in moist air, in psi. Valid from 2.03793e-07 to 225.544.
 * @returns Dew-point temperature, in degF.
 */
export function t_dew_point_from_vap_pres(t_dry_bulb: number, vap_pres: number): number {
  return call(() => engine().f64.ip.t_dew_point_from_vap_pres(t_dry_bulb, vap_pres));
}
