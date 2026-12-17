import type { FunctionName } from "../../wasm/js/psychro.js";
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
/** Dry-bulb temperature from moist-air enthalpy and humidity ratio.
 * @customfunction T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO
 * @param enthalpy Enthalpy in Btu/lb; no stated range (tested -15 to 1010).
 * @param hum_ratio Humidity ratio in lb/lb, 0 or more; floored at 1e-7.
 * @returns Dry-bulb temperature, in degF. */
export function t_dry_bulb_from_enthalpy_and_hum_ratio(
  enthalpy: number,
  hum_ratio: number,
): number {
  return call(() => engine().f64.ip.t_dry_bulb_from_enthalpy_and_hum_ratio(enthalpy, hum_ratio));
}
/** Dry-bulb temperature from moist-air specific volume, humidity ratio and pressure.
 * @customfunction T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO
 * @param volume Specific volume in ft3/lb; no stated range (tested 8 to 25).
 * @param hum_ratio Humidity ratio in lb/lb, 0 or more; floored at 1e-7.
 * @param pressure Total pressure in psi, above 0.
 * @returns Dry-bulb temperature, in degF. */
export function t_dry_bulb_from_moist_air_volume_and_hum_ratio(
  volume: number,
  hum_ratio: number,
  pressure: number,
): number {
  return call(() =>
    engine().f64.ip.t_dry_bulb_from_moist_air_volume_and_hum_ratio(volume, hum_ratio, pressure),
  );
}
/** Convert a temperature from degrees Rankine to degrees Fahrenheit.
 * @customfunction T_FAHRENHEIT_FROM_T_RANKINE
 * @param t_rankine Rankine in degR; no stated range (tested 311.67 to 851.67).
 * @returns Temperature in degrees Fahrenheit, in degF. */
export function t_fahrenheit_from_t_rankine(t_rankine: number): number {
  return call(() => engine().f64.ip.t_fahrenheit_from_t_rankine(t_rankine));
}
/** Convert a temperature from degrees Fahrenheit to degrees Rankine.
 * @customfunction T_RANKINE_FROM_T_FAHRENHEIT
 * @param t_fahrenheit Fahrenheit in degF; no stated range (tested -148 to 392).
 * @returns Temperature in degrees Rankine, in degR. */
export function t_rankine_from_t_fahrenheit(t_fahrenheit: number): number {
  return call(() => engine().f64.ip.t_rankine_from_t_fahrenheit(t_fahrenheit));
}
/** Wet-bulb temperature from dry-bulb temperature, humidity ratio and pressure.
 * @customfunction T_WET_BULB_FROM_HUM_RATIO
 * @param t_dry_bulb Dry bulb in degF; -148 to 392.
 * @param hum_ratio Humidity ratio in lb/lb, 0 or more; floored at 1e-7.
 * @param pressure Total pressure in psi, above 0.
 * @returns Wet-bulb temperature, in degF. */
export function t_wet_bulb_from_hum_ratio(
  t_dry_bulb: number,
  hum_ratio: number,
  pressure: number,
): number {
  return call(() => engine().f64.ip.t_wet_bulb_from_hum_ratio(t_dry_bulb, hum_ratio, pressure));
}
/** Wet-bulb temperature from dry-bulb temperature, relative humidity and pressure.
 * @customfunction T_WET_BULB_FROM_REL_HUM
 * @param t_dry_bulb Dry bulb in degF; -148 to 392.
 * @param rel_hum Relative humidity fraction (1), 0 to 1.
 * @param pressure Total pressure in psi, above 0.
 * @returns Wet-bulb temperature, in degF. */
export function t_wet_bulb_from_rel_hum(
  t_dry_bulb: number,
  rel_hum: number,
  pressure: number,
): number {
  return call(() => engine().f64.ip.t_wet_bulb_from_rel_hum(t_dry_bulb, rel_hum, pressure));
}
/** Wet-bulb temperature from dry-bulb and dew-point temperatures and pressure.
 * @customfunction T_WET_BULB_FROM_T_DEW_POINT
 * @param t_dry_bulb Dry bulb in degF; -148 to 392.
 * @param t_dew_point Dew point in degF; -148 to 392.
 * @param pressure Total pressure in psi, above 0.
 * @returns Wet-bulb temperature, in degF. */
export function t_wet_bulb_from_t_dew_point(
  t_dry_bulb: number,
  t_dew_point: number,
  pressure: number,
): number {
  return call(() => engine().f64.ip.t_wet_bulb_from_t_dew_point(t_dry_bulb, t_dew_point, pressure));
}
/** Vapour pressure from humidity ratio and total pressure.
 * @customfunction VAP_PRES_FROM_HUM_RATIO
 * @param hum_ratio Humidity ratio in lb/lb, 0 or more; floored at 1e-7.
 * @param pressure Total pressure in psi, above 0.
 * @returns Partial pressure of water vapour in moist air, in psi. */
export function vap_pres_from_hum_ratio(hum_ratio: number, pressure: number): number {
  return call(() => engine().f64.ip.vap_pres_from_hum_ratio(hum_ratio, pressure));
}
/** Partial pressure of water vapour from dry-bulb temperature and relative humidity.
 * @customfunction VAP_PRES_FROM_REL_HUM
 * @param t_dry_bulb Dry bulb in degF; -148 to 392.
 * @param rel_hum Relative humidity fraction (1), 0 to 1.
 * @returns Partial pressure of water vapour in moist air, in psi. */
export function vap_pres_from_rel_hum(t_dry_bulb: number, rel_hum: number): number {
  return call(() => engine().f64.ip.vap_pres_from_rel_hum(t_dry_bulb, rel_hum));
}
/** Vapour pressure from dew-point temperature (the saturation pressure at the dew point).
 * @customfunction VAP_PRES_FROM_T_DEW_POINT
 * @param t_dew_point Dew point in degF; -148 to 392.
 * @returns Partial pressure of water vapour in moist air, in psi. */
export function vap_pres_from_t_dew_point(t_dew_point: number): number {
  return call(() => engine().f64.ip.vap_pres_from_t_dew_point(t_dew_point));
}
/** Vapour pressure deficit: saturation pressure minus actual vapour pressure.
 * @customfunction VAPOR_PRESSURE_DEFICIT
 * @param t_dry_bulb Dry bulb in degF; -148 to 392.
 * @param hum_ratio Humidity ratio in lb/lb, 0 or more; floored at 1e-7.
 * @param pressure Total pressure in psi, above 0.
 * @returns Vapour pressure deficit, in psi. */
export function vapor_pressure_deficit(
  t_dry_bulb: number,
  hum_ratio: number,
  pressure: number,
): number {
  return call(() => engine().f64.ip.vapor_pressure_deficit(t_dry_bulb, hum_ratio, pressure));
}
/** All main properties from dry-bulb temperature, relative humidity and pressure.
 * @customfunction SI_CALC_FROM_REL_HUM
 * @param t_dry_bulb Dry bulb in degC; -100 to 200.
 * @param rel_hum Relative humidity fraction (1), 0 to 1.
 * @param pressure Total pressure in Pa, above 0.
 * @returns Row: hum_ratio (kg/kg), t_wet_bulb (degC), t_dew_point (degC), rel_hum (1), vap_pres (Pa), moist_air_enthalpy (J/kg), moist_air_volume (m3/kg), degree_of_saturation (1). */
export function si_calc_from_rel_hum(
  t_dry_bulb: number,
  rel_hum: number,
  pressure: number,
): number[][] {
  return call(() => [Array.from(engine().f64.si.calc_from_rel_hum(t_dry_bulb, rel_hum, pressure))]);
}
/** All main properties from dry-bulb temperature, dew-point temperature and pressure.
 * @customfunction SI_CALC_FROM_T_DEW_POINT
 * @param t_dry_bulb Dry bulb in degC; -100 to 200.
 * @param t_dew_point Dew point in degC; -100 to 200.
 * @param pressure Total pressure in Pa, above 0.
 * @returns Row: hum_ratio (kg/kg), t_wet_bulb (degC), t_dew_point (degC), rel_hum (1), vap_pres (Pa), moist_air_enthalpy (J/kg), moist_air_volume (m3/kg), degree_of_saturation (1). */
export function si_calc_from_t_dew_point(
  t_dry_bulb: number,
  t_dew_point: number,
  pressure: number,
): number[][] {
  return call(() => [
    Array.from(engine().f64.si.calc_from_t_dew_point(t_dry_bulb, t_dew_point, pressure)),
  ]);
}
/** All main properties from dry-bulb temperature, wet-bulb temperature and pressure.
 * @customfunction SI_CALC_FROM_T_WET_BULB
 * @param t_dry_bulb Dry bulb in degC; -100 to 200.
 * @param t_wet_bulb Wet bulb in degC; -100 to 200.
 * @param pressure Total pressure in Pa, above 0.
 * @returns Row: hum_ratio (kg/kg), t_wet_bulb (degC), t_dew_point (degC), rel_hum (1), vap_pres (Pa), moist_air_enthalpy (J/kg), moist_air_volume (m3/kg), degree_of_saturation (1). */
export function si_calc_from_t_wet_bulb(
  t_dry_bulb: number,
  t_wet_bulb: number,
  pressure: number,
): number[][] {
  return call(() => [
    Array.from(engine().f64.si.calc_from_t_wet_bulb(t_dry_bulb, t_wet_bulb, pressure)),
  ]);
}
/** Humidity ratio divided by saturated humidity ratio.
 * @customfunction SI_DEGREE_OF_SATURATION
 * @param t_dry_bulb Dry bulb in degC; -100 to 200.
 * @param hum_ratio Humidity ratio in kg/kg, 0 or more; floored at 1e-7.
 * @param pressure Total pressure in Pa, above 0.
 * @returns Degree of saturation (1). */
export function si_degree_of_saturation(
  t_dry_bulb: number,
  hum_ratio: number,
  pressure: number,
): number {
  return call(() => engine().f64.si.degree_of_saturation(t_dry_bulb, hum_ratio, pressure));
}
/** Density of dry air from dry-bulb temperature and pressure.
 * @customfunction SI_DRY_AIR_DENSITY
 * @param t_dry_bulb Dry bulb in degC; no stated range (tested -100 to 200).
 * @param pressure Total pressure in Pa, above 0.
 * @returns Density of dry air, in kg/m3. */
export function si_dry_air_density(t_dry_bulb: number, pressure: number): number {
  return call(() => engine().f64.si.dry_air_density(t_dry_bulb, pressure));
}
/** Enthalpy of dry air from dry-bulb temperature.
 * @customfunction SI_DRY_AIR_ENTHALPY
 * @param t_dry_bulb Dry bulb in degC; no stated range (tested -100 to 200).
 * @returns Enthalpy of dry air, in J/kg. */
export function si_dry_air_enthalpy(t_dry_bulb: number): number {
  return call(() => engine().f64.si.dry_air_enthalpy(t_dry_bulb));
}
/** Specific volume of dry air from dry-bulb temperature and pressure.
 * @customfunction SI_DRY_AIR_VOLUME
 * @param t_dry_bulb Dry bulb in degC; no stated range (tested -100 to 200).
 * @param pressure Total pressure in Pa, above 0.
 * @returns Specific volume of dry air, in m3/kg. */
export function si_dry_air_volume(t_dry_bulb: number, pressure: number): number {
  return call(() => engine().f64.si.dry_air_volume(t_dry_bulb, pressure));
}
/** Humidity ratio from moist-air enthalpy and dry-bulb temperature.
 * @customfunction SI_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB
 * @param enthalpy Enthalpy in J/kg; no stated range (tested -60000 to 2400000).
 * @param t_dry_bulb Dry bulb in degC; no stated range (tested -100 to 200).
 * @returns Humidity ratio, mass of water per mass of dry air, in kg/kg. */
export function si_hum_ratio_from_enthalpy_and_t_dry_bulb(
  enthalpy: number,
  t_dry_bulb: number,
): number {
  return call(() => engine().f64.si.hum_ratio_from_enthalpy_and_t_dry_bulb(enthalpy, t_dry_bulb));
}
/** Humidity ratio from dry-bulb temperature, relative humidity and pressure.
 * @customfunction SI_HUM_RATIO_FROM_REL_HUM
 * @param t_dry_bulb Dry bulb in degC; -100 to 200.
 * @param rel_hum Relative humidity fraction (1), 0 to 1.
 * @param pressure Total pressure in Pa, above 0.
 * @returns Humidity ratio, mass of water per mass of dry air, in kg/kg. */
export function si_hum_ratio_from_rel_hum(
  t_dry_bulb: number,
  rel_hum: number,
  pressure: number,
): number {
  return call(() => engine().f64.si.hum_ratio_from_rel_hum(t_dry_bulb, rel_hum, pressure));
}
/** Humidity ratio from specific humidity.
 * @customfunction SI_HUM_RATIO_FROM_SPECIFIC_HUM
 * @param specific_hum Specific humidity in kg/kg, 0 to less than 1.
 * @returns Humidity ratio, mass of water per mass of dry air, in kg/kg. */
export function si_hum_ratio_from_specific_hum(specific_hum: number): number {
  return call(() => engine().f64.si.hum_ratio_from_specific_hum(specific_hum));
}
/** Humidity ratio from dew-point temperature and pressure.
 * @customfunction SI_HUM_RATIO_FROM_T_DEW_POINT
 * @param t_dew_point Dew point in degC; -100 to 200.
 * @param pressure Total pressure in Pa, above 0.
 * @returns Humidity ratio, mass of water per mass of dry air, in kg/kg. */
export function si_hum_ratio_from_t_dew_point(t_dew_point: number, pressure: number): number {
  return call(() => engine().f64.si.hum_ratio_from_t_dew_point(t_dew_point, pressure));
}
/** Humidity ratio from dry-bulb and wet-bulb temperatures and pressure.
 * @customfunction SI_HUM_RATIO_FROM_T_WET_BULB
 * @param t_dry_bulb Dry bulb in degC; no stated range (tested -100 to 200).
 * @param t_wet_bulb Wet bulb in degC; -100 to 200.
 * @param pressure Total pressure in Pa, above 0.
 * @returns Humidity ratio, mass of water per mass of dry air, in kg/kg. */
export function si_hum_ratio_from_t_wet_bulb(
  t_dry_bulb: number,
  t_wet_bulb: number,
  pressure: number,
): number {
  return call(() => engine().f64.si.hum_ratio_from_t_wet_bulb(t_dry_bulb, t_wet_bulb, pressure));
}
/** Humidity ratio from vapour pressure and total pressure.
 * @customfunction SI_HUM_RATIO_FROM_VAP_PRES
 * @param vap_pres Vapour pressure in Pa, 0 or more.
 * @param pressure Total pressure in Pa, above 0.
 * @returns Humidity ratio, mass of water per mass of dry air, in kg/kg. */
export function si_hum_ratio_from_vap_pres(vap_pres: number, pressure: number): number {
  return call(() => engine().f64.si.hum_ratio_from_vap_pres(vap_pres, pressure));
}
/** Density of moist air: mass of dry air plus water per volume.
 * @customfunction SI_MOIST_AIR_DENSITY
 * @param t_dry_bulb Dry bulb in degC; no stated range (tested -100 to 200).
 * @param hum_ratio Humidity ratio in kg/kg, 0 or more; floored at 1e-7.
 * @param pressure Total pressure in Pa, above 0.
 * @returns Density of moist air (mass of dry air plus water per volume), in kg/m3. */
export function si_moist_air_density(
  t_dry_bulb: number,
  hum_ratio: number,
  pressure: number,
): number {
  return call(() => engine().f64.si.moist_air_density(t_dry_bulb, hum_ratio, pressure));
}
/** Enthalpy of moist air per mass of dry air.
 * @customfunction SI_MOIST_AIR_ENTHALPY
 * @param t_dry_bulb Dry bulb in degC; no stated range (tested -100 to 200).
 * @param hum_ratio Humidity ratio in kg/kg, 0 or more; floored at 1e-7.
 * @returns Enthalpy of moist air per mass of dry air, in J/kg. */
export function si_moist_air_enthalpy(t_dry_bulb: number, hum_ratio: number): number {
  return call(() => engine().f64.si.moist_air_enthalpy(t_dry_bulb, hum_ratio));
}
/** Specific volume of moist air per mass of dry air.
 * @customfunction SI_MOIST_AIR_VOLUME
 * @param t_dry_bulb Dry bulb in degC; no stated range (tested -100 to 200).
 * @param hum_ratio Humidity ratio in kg/kg, 0 or more; floored at 1e-7.
 * @param pressure Total pressure in Pa, above 0.
 * @returns Specific volume of moist air per mass of dry air, in m3/kg. */
export function si_moist_air_volume(
  t_dry_bulb: number,
  hum_ratio: number,
  pressure: number,
): number {
  return call(() => engine().f64.si.moist_air_volume(t_dry_bulb, hum_ratio, pressure));
}
/** Relative humidity from dry-bulb temperature, humidity ratio and pressure.
 * @customfunction SI_REL_HUM_FROM_HUM_RATIO
 * @param t_dry_bulb Dry bulb in degC; -100 to 200.
 * @param hum_ratio Humidity ratio in kg/kg, 0 or more; floored at 1e-7.
 * @param pressure Total pressure in Pa, above 0.
 * @returns Relative humidity, fraction, in 1. */
export function si_rel_hum_from_hum_ratio(
  t_dry_bulb: number,
  hum_ratio: number,
  pressure: number,
): number {
  return call(() => engine().f64.si.rel_hum_from_hum_ratio(t_dry_bulb, hum_ratio, pressure));
}
/** Relative humidity from dry-bulb and dew-point temperatures.
 * @customfunction SI_REL_HUM_FROM_T_DEW_POINT
 * @param t_dry_bulb Dry bulb in degC; -100 to 200.
 * @param t_dew_point Dew point in degC; -100 to 200.
 * @returns Relative humidity, fraction, in 1. */
export function si_rel_hum_from_t_dew_point(t_dry_bulb: number, t_dew_point: number): number {
  return call(() => engine().f64.si.rel_hum_from_t_dew_point(t_dry_bulb, t_dew_point));
}
/** Relative humidity from dry-bulb and wet-bulb temperatures and pressure.
 * @customfunction SI_REL_HUM_FROM_T_WET_BULB
 * @param t_dry_bulb Dry bulb in degC; -100 to 200.
 * @param t_wet_bulb Wet bulb in degC; -100 to 200.
 * @param pressure Total pressure in Pa, above 0.
 * @returns Relative humidity, fraction, in 1. */
export function si_rel_hum_from_t_wet_bulb(
  t_dry_bulb: number,
  t_wet_bulb: number,
  pressure: number,
): number {
  return call(() => engine().f64.si.rel_hum_from_t_wet_bulb(t_dry_bulb, t_wet_bulb, pressure));
}
/** Relative humidity from dry-bulb temperature and vapour pressure.
 * @customfunction SI_REL_HUM_FROM_VAP_PRES
 * @param t_dry_bulb Dry bulb in degC; -100 to 200.
 * @param vap_pres Vapour pressure in Pa, 0 or more.
 * @returns Relative humidity, fraction, in 1. */
export function si_rel_hum_from_vap_pres(t_dry_bulb: number, vap_pres: number): number {
  return call(() => engine().f64.si.rel_hum_from_vap_pres(t_dry_bulb, vap_pres));
}
/** Enthalpy of saturated air from dry-bulb temperature and pressure.
 * @customfunction SI_SAT_AIR_ENTHALPY
 * @param t_dry_bulb Dry bulb in degC; -100 to 200.
 * @param pressure Total pressure in Pa, above 0.
 * @returns Enthalpy of saturated air per mass of dry air, in J/kg. */
export function si_sat_air_enthalpy(t_dry_bulb: number, pressure: number): number {
  return call(() => engine().f64.si.sat_air_enthalpy(t_dry_bulb, pressure));
}
/** Humidity ratio of saturated air from dry-bulb temperature and pressure.
 * @customfunction SI_SAT_HUM_RATIO
 * @param t_dry_bulb Dry bulb in degC; -100 to 200.
 * @param pressure Total pressure in Pa, above 0.
 * @returns Humidity ratio of saturated air, in kg/kg. */
export function si_sat_hum_ratio(t_dry_bulb: number, pressure: number): number {
  return call(() => engine().f64.si.sat_hum_ratio(t_dry_bulb, pressure));
}
/** Saturation vapour pressure from dry-bulb temperature.
 * @customfunction SI_SAT_VAP_PRES
 * @param t_dry_bulb Dry bulb in degC; -100 to 200.
 * @returns Saturation vapour pressure, in Pa. */
export function si_sat_vap_pres(t_dry_bulb: number): number {
  return call(() => engine().f64.si.sat_vap_pres(t_dry_bulb));
}
/** Sea-level pressure from station pressure, altitude and dry-bulb temperature.
 * @customfunction SI_SEA_LEVEL_PRESSURE
 * @param station_pressure Pressure at the station altitude, in Pa.
 * @param altitude Altitude above sea level, in m. No range stated in the source.
 * @param t_dry_bulb Dry bulb in degC. No range stated in the source.
 * @returns Pressure reduced to sea level, in Pa. */
export function si_sea_level_pressure(
  station_pressure: number,
  altitude: number,
  t_dry_bulb: number,
): number {
  return call(() => engine().f64.si.sea_level_pressure(station_pressure, altitude, t_dry_bulb));
}
/** Specific humidity (water per mass of moist air) from humidity ratio.
 * @customfunction SI_SPECIFIC_HUM_FROM_HUM_RATIO
 * @param hum_ratio Humidity ratio in kg/kg, 0 or more; floored at 1e-7.
 * @returns Specific humidity, in kg/kg. */
export function si_specific_hum_from_hum_ratio(hum_ratio: number): number {
  return call(() => engine().f64.si.specific_hum_from_hum_ratio(hum_ratio));
}
/** Pressure of the standard atmosphere at an altitude.
 * @customfunction SI_STANDARD_ATM_PRESSURE
 * @param altitude Altitude above sea level, in m. No range stated in the source.
 * @returns Pressure of the standard atmosphere, in Pa. */
export function si_standard_atm_pressure(altitude: number): number {
  return call(() => engine().f64.si.standard_atm_pressure(altitude));
}
/** Temperature of the standard atmosphere at an altitude.
 * @customfunction SI_STANDARD_ATM_TEMPERATURE
 * @param altitude Altitude above sea level, in m. No range stated in the source.
 * @returns Temperature of the standard atmosphere, in degC. */
export function si_standard_atm_temperature(altitude: number): number {
  return call(() => engine().f64.si.standard_atm_temperature(altitude));
}
/** Station pressure from sea-level pressure, altitude and dry-bulb temperature.
 * @customfunction SI_STATION_PRESSURE
 * @param sea_level_pressure Pressure reduced to sea level, in Pa.
 * @param altitude Altitude above sea level, in m. No range stated in the source.
 * @param t_dry_bulb Dry bulb in degC. No range stated in the source.
 * @returns Pressure at the station altitude, in Pa. */
export function si_station_pressure(
  sea_level_pressure: number,
  altitude: number,
  t_dry_bulb: number,
): number {
  return call(() => engine().f64.si.station_pressure(sea_level_pressure, altitude, t_dry_bulb));
}
/** Temperature in degC from temperature in K.
 * @customfunction SI_T_CELSIUS_FROM_T_KELVIN
 * @param t_kelvin Temperature in K.
 * @returns Temperature, in degC. */
export function si_t_celsius_from_t_kelvin(t_kelvin: number): number {
  return call(() => engine().f64.si.t_celsius_from_t_kelvin(t_kelvin));
}
/** Dew-point temperature from dry-bulb temperature, humidity ratio and pressure.
 * @customfunction SI_T_DEW_POINT_FROM_HUM_RATIO
 * @param t_dry_bulb Dry bulb in degC; -100 to 200.
 * @param hum_ratio Humidity ratio in kg/kg, 0 or more; floored at 1e-7.
 * @param pressure Total pressure in Pa, above 0.
 * @returns Dew-point temperature, in degC. */
export function si_t_dew_point_from_hum_ratio(
  t_dry_bulb: number,
  hum_ratio: number,
  pressure: number,
): number {
  return call(() => engine().f64.si.t_dew_point_from_hum_ratio(t_dry_bulb, hum_ratio, pressure));
}
/** Dew-point temperature from dry-bulb temperature and relative humidity.
 * @customfunction SI_T_DEW_POINT_FROM_REL_HUM
 * @param t_dry_bulb Dry bulb in degC; -100 to 200.
 * @param rel_hum Relative humidity fraction (1), 0 to 1.
 * @returns Dew-point temperature, in degC. */
export function si_t_dew_point_from_rel_hum(t_dry_bulb: number, rel_hum: number): number {
  return call(() => engine().f64.si.t_dew_point_from_rel_hum(t_dry_bulb, rel_hum));
}
/** Dew-point temperature from dry-bulb and wet-bulb temperatures and pressure.
 * @customfunction SI_T_DEW_POINT_FROM_T_WET_BULB
 * @param t_dry_bulb Dry bulb in degC; -100 to 200.
 * @param t_wet_bulb Wet bulb in degC; -100 to 200.
 * @param pressure Total pressure in Pa, above 0.
 * @returns Dew-point temperature, in degC. */
export function si_t_dew_point_from_t_wet_bulb(
  t_dry_bulb: number,
  t_wet_bulb: number,
  pressure: number,
): number {
  return call(() => engine().f64.si.t_dew_point_from_t_wet_bulb(t_dry_bulb, t_wet_bulb, pressure));
}
/** Dew-point temperature from dry-bulb temperature and vapour pressure.
 * @customfunction SI_T_DEW_POINT_FROM_VAP_PRES
 * @param t_dry_bulb Dry bulb in degC; -100 to 200.
 * @param vap_pres Vapour pressure in Pa, 0.0014051 to 1555074.
 * @returns Dew-point temperature, in degC. */
export function si_t_dew_point_from_vap_pres(t_dry_bulb: number, vap_pres: number): number {
  return call(() => engine().f64.si.t_dew_point_from_vap_pres(t_dry_bulb, vap_pres));
}
/** Dry-bulb temperature from moist-air enthalpy and humidity ratio.
 * @customfunction SI_T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO
 * @param enthalpy Enthalpy of moist air per mass of dry air, in J/kg.
 * @param hum_ratio Humidity ratio in kg/kg, 0 or more; floored at 1e-7.
 * @returns Dry-bulb temperature, in degC. */
export function si_t_dry_bulb_from_enthalpy_and_hum_ratio(
  enthalpy: number,
  hum_ratio: number,
): number {
  return call(() => engine().f64.si.t_dry_bulb_from_enthalpy_and_hum_ratio(enthalpy, hum_ratio));
}
/** Dry-bulb temperature from moist-air volume, humidity ratio and pressure.
 * @customfunction SI_T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO
 * @param volume Specific volume of moist air, in m3/kg.
 * @param hum_ratio Humidity ratio in kg/kg, 0 or more; floored at 1e-7.
 * @param pressure Total pressure in Pa, above 0.
 * @returns Dry-bulb temperature, in degC. */
export function si_t_dry_bulb_from_moist_air_volume_and_hum_ratio(
  volume: number,
  hum_ratio: number,
  pressure: number,
): number {
  return call(() =>
    engine().f64.si.t_dry_bulb_from_moist_air_volume_and_hum_ratio(volume, hum_ratio, pressure),
  );
}
/** Temperature in K from temperature in degC.
 * @customfunction SI_T_KELVIN_FROM_T_CELSIUS
 * @param t_celsius Temperature in degC.
 * @returns Temperature, in K. */
export function si_t_kelvin_from_t_celsius(t_celsius: number): number {
  return call(() => engine().f64.si.t_kelvin_from_t_celsius(t_celsius));
}
/** Wet-bulb temperature from dry-bulb temperature, humidity ratio and pressure.
 * @customfunction SI_T_WET_BULB_FROM_HUM_RATIO
 * @param t_dry_bulb Dry bulb in degC; -100 to 200.
 * @param hum_ratio Humidity ratio in kg/kg, 0 or more; floored at 1e-7.
 * @param pressure Total pressure in Pa, above 0.
 * @returns Wet-bulb temperature, in degC. */
export function si_t_wet_bulb_from_hum_ratio(
  t_dry_bulb: number,
  hum_ratio: number,
  pressure: number,
): number {
  return call(() => engine().f64.si.t_wet_bulb_from_hum_ratio(t_dry_bulb, hum_ratio, pressure));
}
/** Wet-bulb temperature from dry-bulb temperature, relative humidity and pressure.
 * @customfunction SI_T_WET_BULB_FROM_REL_HUM
 * @param t_dry_bulb Dry bulb in degC; -100 to 200.
 * @param rel_hum Relative humidity fraction (1), 0 to 1.
 * @param pressure Total pressure in Pa, above 0.
 * @returns Wet-bulb temperature, in degC. */
export function si_t_wet_bulb_from_rel_hum(
  t_dry_bulb: number,
  rel_hum: number,
  pressure: number,
): number {
  return call(() => engine().f64.si.t_wet_bulb_from_rel_hum(t_dry_bulb, rel_hum, pressure));
}
/** Wet-bulb temperature from dry-bulb and dew-point temperatures and pressure.
 * @customfunction SI_T_WET_BULB_FROM_T_DEW_POINT
 * @param t_dry_bulb Dry bulb in degC; -100 to 200.
 * @param t_dew_point Dew point in degC; -100 to 200.
 * @param pressure Total pressure in Pa, above 0.
 * @returns Wet-bulb temperature, in degC. */
export function si_t_wet_bulb_from_t_dew_point(
  t_dry_bulb: number,
  t_dew_point: number,
  pressure: number,
): number {
  return call(() => engine().f64.si.t_wet_bulb_from_t_dew_point(t_dry_bulb, t_dew_point, pressure));
}
/** Vapour pressure from humidity ratio and total pressure.
 * @customfunction SI_VAP_PRES_FROM_HUM_RATIO
 * @param hum_ratio Humidity ratio in kg/kg, 0 or more; floored at 1e-7.
 * @param pressure Total pressure in Pa, above 0.
 * @returns Vapour pressure, in Pa. */
export function si_vap_pres_from_hum_ratio(hum_ratio: number, pressure: number): number {
  return call(() => engine().f64.si.vap_pres_from_hum_ratio(hum_ratio, pressure));
}
/** Vapour pressure from dry-bulb temperature and relative humidity.
 * @customfunction SI_VAP_PRES_FROM_REL_HUM
 * @param t_dry_bulb Dry bulb in degC; -100 to 200.
 * @param rel_hum Relative humidity fraction (1), 0 to 1.
 * @returns Vapour pressure, in Pa. */
export function si_vap_pres_from_rel_hum(t_dry_bulb: number, rel_hum: number): number {
  return call(() => engine().f64.si.vap_pres_from_rel_hum(t_dry_bulb, rel_hum));
}
/** Vapour pressure from dew-point temperature.
 * @customfunction SI_VAP_PRES_FROM_T_DEW_POINT
 * @param t_dew_point Dew point in degC; -100 to 200.
 * @returns Vapour pressure, in Pa. */
export function si_vap_pres_from_t_dew_point(t_dew_point: number): number {
  return call(() => engine().f64.si.vap_pres_from_t_dew_point(t_dew_point));
}
/** Vapour pressure deficit from dry-bulb temperature, humidity ratio and pressure.
 * @customfunction SI_VAPOR_PRESSURE_DEFICIT
 * @param t_dry_bulb Dry bulb in degC; -100 to 200.
 * @param hum_ratio Humidity ratio in kg/kg, 0 or more; floored at 1e-7.
 * @param pressure Total pressure in Pa, above 0.
 * @returns Vapour pressure deficit, in Pa. */
export function si_vapor_pressure_deficit(
  t_dry_bulb: number,
  hum_ratio: number,
  pressure: number,
): number {
  return call(() => engine().f64.si.vapor_pressure_deficit(t_dry_bulb, hum_ratio, pressure));
}

/** All IP moist-air properties from relative humidity, with f32 inputs and results.
 * @customfunction IP32_CALC_FROM_REL_HUM
 * @param t_dry_bulb Dry-bulb temperature in degF, -148 to 392; rounded to f32.
 * @param rel_hum Relative humidity fraction, 0 to 1; rounded to f32.
 * @param pressure Total pressure in psi, above 0 and dry-bulb saturation pressure; rounded to f32.
 * @returns Row: hum_ratio (lb/lb), t_wet_bulb (degF), t_dew_point (degF), rel_hum (1), vap_pres (psi), moist_air_enthalpy (Btu/lb), moist_air_volume (ft3/lb), degree_of_saturation (1).
 */
export function ip32_calc_from_rel_hum(
  t_dry_bulb: number,
  rel_hum: number,
  pressure: number,
): number[][] {
  return call(() => [
    Object.values(engine().call32("calc_from_rel_hum", "ip", { t_dry_bulb, rel_hum, pressure })),
  ]);
}
/** All IP moist-air properties from dew-point temperature, with f32 inputs and results.
 * @customfunction IP32_CALC_FROM_T_DEW_POINT
 * @param t_dry_bulb Dry-bulb temperature in degF, -148 to 392; rounded to f32.
 * @param t_dew_point Dew-point temperature in degF, -148 to 392, at most the dry bulb; rounded to f32.
 * @param pressure Total pressure in psi, above 0 and dry-bulb saturation pressure; rounded to f32.
 * @returns Row: hum_ratio (lb/lb), t_wet_bulb (degF), t_dew_point (degF), rel_hum (1), vap_pres (psi), moist_air_enthalpy (Btu/lb), moist_air_volume (ft3/lb), degree_of_saturation (1).
 */
export function ip32_calc_from_t_dew_point(
  t_dry_bulb: number,
  t_dew_point: number,
  pressure: number,
): number[][] {
  return call(() => [
    Object.values(
      engine().call32("calc_from_t_dew_point", "ip", { t_dry_bulb, t_dew_point, pressure }),
    ),
  ]);
}
/** All IP moist-air properties from wet-bulb temperature, with f32 inputs and results.
 * @customfunction IP32_CALC_FROM_T_WET_BULB
 * @param t_dry_bulb Dry-bulb temperature in degF, -148 to 392; rounded to f32.
 * @param t_wet_bulb Wet-bulb temperature in degF, -148 to 392, at most the dry bulb; rounded to f32.
 * @param pressure Total pressure in psi, above 0; rounded to f32.
 * @returns Row: hum_ratio (lb/lb), t_wet_bulb (degF), t_dew_point (degF), rel_hum (1), vap_pres (psi), moist_air_enthalpy (Btu/lb), moist_air_volume (ft3/lb), degree_of_saturation (1).
 */
export function ip32_calc_from_t_wet_bulb(
  t_dry_bulb: number,
  t_wet_bulb: number,
  pressure: number,
): number[][] {
  return call(() => [
    Object.values(
      engine().call32("calc_from_t_wet_bulb", "ip", { t_dry_bulb, t_wet_bulb, pressure }),
    ),
  ]);
}
/** One f32 IP result of a scalar function; the wrapper rounds inputs and result to f32. */
function scalar32(
  name: FunctionName,
  inputs: Record<string, number>,
  variant: "si" | "ip" = "ip",
): number {
  return call(() => {
    const [value] = Object.values(engine().call32(name, variant, inputs));
    if (value === undefined) throw new Error(`${name} returned no value`);
    return value;
  });
}
/** IP degree of saturation, with f32 inputs and result.
 * @customfunction IP32_DEGREE_OF_SATURATION
 * @param t_dry_bulb Dry-bulb temperature in degF, -148 to 392; rounded to f32.
 * @param hum_ratio Humidity ratio in lb/lb, 0 or more; floored at 1e-7.
 * @param pressure Total pressure in psi, above 0.
 * @returns Degree of saturation, dimensionless (1).
 */
export function ip32_degree_of_saturation(
  t_dry_bulb: number,
  hum_ratio: number,
  pressure: number,
): number {
  return scalar32("degree_of_saturation", { t_dry_bulb, hum_ratio, pressure });
}
/** Density of dry air, with f32 inputs and result.
 * @customfunction IP32_DRY_AIR_DENSITY
 * @param t_dry_bulb Dry-bulb temperature in degF. Tested from -148 to 392.
 * @param pressure Total pressure in psi, above 0.
 * @returns Density of dry air, in lb/ft3.
 */
export function ip32_dry_air_density(t_dry_bulb: number, pressure: number): number {
  return scalar32("dry_air_density", { t_dry_bulb, pressure });
}
/** Enthalpy of dry air, with f32 input and result.
 * @customfunction IP32_DRY_AIR_ENTHALPY
 * @param t_dry_bulb Dry-bulb temperature in degF. Tested from -148 to 392.
 * @returns Enthalpy of dry air, in Btu/lb.
 */
export function ip32_dry_air_enthalpy(t_dry_bulb: number): number {
  return scalar32("dry_air_enthalpy", { t_dry_bulb });
}
/** Specific volume of dry air, with f32 inputs and result.
 * @customfunction IP32_DRY_AIR_VOLUME
 * @param t_dry_bulb Dry-bulb temperature in degF. Tested from -148 to 392.
 * @param pressure Total pressure in psi, above 0.
 * @returns Specific volume of dry air, in ft3/lb.
 */
export function ip32_dry_air_volume(t_dry_bulb: number, pressure: number): number {
  return scalar32("dry_air_volume", { t_dry_bulb, pressure });
}
/** Humidity ratio from moist-air enthalpy and dry-bulb temperature, with f32 values.
 * @customfunction IP32_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB
 * @param enthalpy Enthalpy of moist air per mass of dry air, in Btu/lb. Tested from -15 to 1010.
 * @param t_dry_bulb Dry-bulb temperature in degF. Tested from -148 to 392.
 * @returns Humidity ratio, in lb/lb.
 */
export function ip32_hum_ratio_from_enthalpy_and_t_dry_bulb(
  enthalpy: number,
  t_dry_bulb: number,
): number {
  return scalar32("hum_ratio_from_enthalpy_and_t_dry_bulb", { enthalpy, t_dry_bulb });
}
/** Humidity ratio from dry-bulb temperature, relative humidity and pressure, with f32 values.
 * @customfunction IP32_HUM_RATIO_FROM_REL_HUM
 * @param t_dry_bulb Dry-bulb temperature in degF, -148 to 392.
 * @param rel_hum Relative humidity fraction (1), 0 to 1.
 * @param pressure Total pressure in psi, above 0.
 * @returns Humidity ratio, in lb/lb.
 */
export function ip32_hum_ratio_from_rel_hum(
  t_dry_bulb: number,
  rel_hum: number,
  pressure: number,
): number {
  return scalar32("hum_ratio_from_rel_hum", { t_dry_bulb, rel_hum, pressure });
}
/** Humidity ratio from specific humidity, with f32 input and result.
 * @customfunction IP32_HUM_RATIO_FROM_SPECIFIC_HUM
 * @param specific_hum Specific humidity in lb/lb, 0 to 1 (1 excluded).
 * @returns Humidity ratio, in lb/lb.
 */
export function ip32_hum_ratio_from_specific_hum(specific_hum: number): number {
  return scalar32("hum_ratio_from_specific_hum", { specific_hum });
}
/** Humidity ratio from dew-point temperature and pressure, with f32 values.
 * @customfunction IP32_HUM_RATIO_FROM_T_DEW_POINT
 * @param t_dew_point Dew-point temperature in degF, -148 to 392.
 * @param pressure Total pressure in psi, above 0.
 * @returns Humidity ratio, in lb/lb.
 */
export function ip32_hum_ratio_from_t_dew_point(t_dew_point: number, pressure: number): number {
  return scalar32("hum_ratio_from_t_dew_point", { t_dew_point, pressure });
}
/** Humidity ratio from dry-bulb and wet-bulb temperatures and pressure, with f32 values.
 * @customfunction IP32_HUM_RATIO_FROM_T_WET_BULB
 * @param t_dry_bulb Dry-bulb temperature in degF. Tested from -148 to 392.
 * @param t_wet_bulb Wet-bulb temperature in degF, -148 to 392.
 * @param pressure Total pressure in psi, above 0.
 * @returns Humidity ratio, in lb/lb.
 */
export function ip32_hum_ratio_from_t_wet_bulb(
  t_dry_bulb: number,
  t_wet_bulb: number,
  pressure: number,
): number {
  return scalar32("hum_ratio_from_t_wet_bulb", { t_dry_bulb, t_wet_bulb, pressure });
}
/** Humidity ratio from vapour pressure and total pressure, with f32 values.
 * @customfunction IP32_HUM_RATIO_FROM_VAP_PRES
 * @param vap_pres Partial pressure of water vapour in psi, 0 or more.
 * @param pressure Total pressure in psi, above 0.
 * @returns Humidity ratio, in lb/lb.
 */
export function ip32_hum_ratio_from_vap_pres(vap_pres: number, pressure: number): number {
  return scalar32("hum_ratio_from_vap_pres", { vap_pres, pressure });
}
/** Density of moist air, with f32 inputs and result.
 * @customfunction IP32_MOIST_AIR_DENSITY
 * @param t_dry_bulb Dry-bulb temperature in degF. Tested from -148 to 392.
 * @param hum_ratio Humidity ratio in lb/lb, 0 or more.
 * @param pressure Total pressure in psi, above 0.
 * @returns Density of moist air, in lb/ft3.
 */
export function ip32_moist_air_density(
  t_dry_bulb: number,
  hum_ratio: number,
  pressure: number,
): number {
  return scalar32("moist_air_density", { t_dry_bulb, hum_ratio, pressure });
}
/** Enthalpy of moist air per mass of dry air, with f32 inputs and result.
 * @customfunction IP32_MOIST_AIR_ENTHALPY
 * @param t_dry_bulb Dry-bulb temperature in degF. Tested from -148 to 392.
 * @param hum_ratio Humidity ratio in lb/lb, 0 or more.
 * @returns Enthalpy of moist air per mass of dry air, in Btu/lb.
 */
export function ip32_moist_air_enthalpy(t_dry_bulb: number, hum_ratio: number): number {
  return scalar32("moist_air_enthalpy", { t_dry_bulb, hum_ratio });
}
/** Specific volume of moist air per mass of dry air, with f32 inputs and result.
 * @customfunction IP32_MOIST_AIR_VOLUME
 * @param t_dry_bulb Dry-bulb temperature in degF. Tested from -148 to 392.
 * @param hum_ratio Humidity ratio in lb/lb, 0 or more.
 * @param pressure Total pressure in psi, above 0.
 * @returns Specific volume of moist air per mass of dry air, in ft3/lb.
 */
export function ip32_moist_air_volume(
  t_dry_bulb: number,
  hum_ratio: number,
  pressure: number,
): number {
  return scalar32("moist_air_volume", { t_dry_bulb, hum_ratio, pressure });
}
/** Relative humidity from dry-bulb temperature, humidity ratio and pressure, with f32 values.
 * @customfunction IP32_REL_HUM_FROM_HUM_RATIO
 * @param t_dry_bulb Dry-bulb temperature in degF, -148 to 392.
 * @param hum_ratio Humidity ratio in lb/lb, 0 or more.
 * @param pressure Total pressure in psi, above 0.
 * @returns Relative humidity fraction, in 1.
 */
export function ip32_rel_hum_from_hum_ratio(
  t_dry_bulb: number,
  hum_ratio: number,
  pressure: number,
): number {
  return scalar32("rel_hum_from_hum_ratio", { t_dry_bulb, hum_ratio, pressure });
}
/** Relative humidity from dry-bulb and dew-point temperatures, with f32 values.
 * @customfunction IP32_REL_HUM_FROM_T_DEW_POINT
 * @param t_dry_bulb Dry-bulb temperature in degF, -148 to 392.
 * @param t_dew_point Dew-point temperature in degF, -148 to 392.
 * @returns Relative humidity fraction, in 1.
 */
export function ip32_rel_hum_from_t_dew_point(t_dry_bulb: number, t_dew_point: number): number {
  return scalar32("rel_hum_from_t_dew_point", { t_dry_bulb, t_dew_point });
}
/** Relative humidity from dry-bulb and wet-bulb temperatures and pressure, with f32 values.
 * @customfunction IP32_REL_HUM_FROM_T_WET_BULB
 * @param t_dry_bulb Dry-bulb temperature in degF, -148 to 392.
 * @param t_wet_bulb Wet-bulb temperature in degF, -148 to 392.
 * @param pressure Total pressure in psi, above 0.
 * @returns Relative humidity fraction, in 1.
 */
export function ip32_rel_hum_from_t_wet_bulb(
  t_dry_bulb: number,
  t_wet_bulb: number,
  pressure: number,
): number {
  return scalar32("rel_hum_from_t_wet_bulb", { t_dry_bulb, t_wet_bulb, pressure });
}
/** Relative humidity from dry-bulb temperature and vapour pressure, with f32 values.
 * @customfunction IP32_REL_HUM_FROM_VAP_PRES
 * @param t_dry_bulb Dry-bulb temperature in degF, -148 to 392.
 * @param vap_pres Partial pressure of water vapour in psi, 0 or more.
 * @returns Relative humidity fraction, in 1.
 */
export function ip32_rel_hum_from_vap_pres(t_dry_bulb: number, vap_pres: number): number {
  return scalar32("rel_hum_from_vap_pres", { t_dry_bulb, vap_pres });
}
/** Enthalpy of saturated air, with f32 inputs and result.
 * @customfunction IP32_SAT_AIR_ENTHALPY
 * @param t_dry_bulb Dry-bulb temperature in degF, -148 to 392.
 * @param pressure Total pressure in psi, above 0.
 * @returns Enthalpy of saturated air per mass of dry air, in Btu/lb.
 */
export function ip32_sat_air_enthalpy(t_dry_bulb: number, pressure: number): number {
  return scalar32("sat_air_enthalpy", { t_dry_bulb, pressure });
}
/** Humidity ratio of saturated air, with f32 inputs and result.
 * @customfunction IP32_SAT_HUM_RATIO
 * @param t_dry_bulb Dry-bulb temperature in degF, -148 to 392.
 * @param pressure Total pressure in psi, above 0.
 * @returns Humidity ratio of saturated air, in lb/lb.
 */
export function ip32_sat_hum_ratio(t_dry_bulb: number, pressure: number): number {
  return scalar32("sat_hum_ratio", { t_dry_bulb, pressure });
}
/** Saturation vapour pressure of water, with f32 input and result.
 * @customfunction IP32_SAT_VAP_PRES
 * @param t_dry_bulb Dry-bulb temperature in degF, -148 to 392.
 * @returns Saturation vapour pressure, in psi.
 */
export function ip32_sat_vap_pres(t_dry_bulb: number): number {
  return scalar32("sat_vap_pres", { t_dry_bulb });
}
/** Sea-level pressure from station pressure, altitude and temperature, with f32 values.
 * @customfunction IP32_SEA_LEVEL_PRESSURE
 * @param station_pressure Observed pressure at the station altitude, in psi. Tested from 4.4 to 16.
 * @param altitude Altitude above sea level, in ft. Tested from -1000 to 30000.
 * @param t_dry_bulb Dry-bulb temperature in degF. Tested from -148 to 392.
 * @returns Pressure reduced to sea level, in psi.
 */
export function ip32_sea_level_pressure(
  station_pressure: number,
  altitude: number,
  t_dry_bulb: number,
): number {
  return scalar32("sea_level_pressure", { station_pressure, altitude, t_dry_bulb });
}
/** Specific humidity from humidity ratio, with f32 input and result.
 * @customfunction IP32_SPECIFIC_HUM_FROM_HUM_RATIO
 * @param hum_ratio Humidity ratio in lb/lb, 0 or more.
 * @returns Specific humidity, in lb/lb.
 */
export function ip32_specific_hum_from_hum_ratio(hum_ratio: number): number {
  return scalar32("specific_hum_from_hum_ratio", { hum_ratio });
}
/** Pressure of the standard atmosphere at an altitude, with f32 input and result.
 * @customfunction IP32_STANDARD_ATM_PRESSURE
 * @param altitude Altitude above sea level, in ft. Tested from -1000 to 30000.
 * @returns Pressure of the standard atmosphere, in psi.
 */
export function ip32_standard_atm_pressure(altitude: number): number {
  return scalar32("standard_atm_pressure", { altitude });
}
/** Temperature of the standard atmosphere at an altitude, with f32 input and result.
 * @customfunction IP32_STANDARD_ATM_TEMPERATURE
 * @param altitude Altitude above sea level, in ft. Tested from -1000 to 30000.
 * @returns Temperature of the standard atmosphere, in degF.
 */
export function ip32_standard_atm_temperature(altitude: number): number {
  return scalar32("standard_atm_temperature", { altitude });
}
/** Station pressure from sea-level pressure, altitude and temperature, with f32 values.
 * @customfunction IP32_STATION_PRESSURE
 * @param sea_level_pressure Pressure reduced to sea level, in psi. Tested from 4.4 to 16.
 * @param altitude Altitude above sea level, in ft. Tested from -1000 to 30000.
 * @param t_dry_bulb Dry-bulb temperature in degF. Tested from -148 to 392.
 * @returns Observed pressure at the station altitude, in psi.
 */
export function ip32_station_pressure(
  sea_level_pressure: number,
  altitude: number,
  t_dry_bulb: number,
): number {
  return scalar32("station_pressure", { sea_level_pressure, altitude, t_dry_bulb });
}
/** Dew-point temperature from dry-bulb temperature, humidity ratio and pressure, with f32 values.
 * @customfunction IP32_T_DEW_POINT_FROM_HUM_RATIO
 * @param t_dry_bulb Dry-bulb temperature in degF, -148 to 392.
 * @param hum_ratio Humidity ratio in lb/lb, 0 or more.
 * @param pressure Total pressure in psi, above 0.
 * @returns Dew-point temperature, in degF.
 */
export function ip32_t_dew_point_from_hum_ratio(
  t_dry_bulb: number,
  hum_ratio: number,
  pressure: number,
): number {
  return scalar32("t_dew_point_from_hum_ratio", { t_dry_bulb, hum_ratio, pressure });
}
/** Dew-point temperature from dry-bulb temperature and relative humidity, with f32 values.
 * @customfunction IP32_T_DEW_POINT_FROM_REL_HUM
 * @param t_dry_bulb Dry-bulb temperature in degF, -148 to 392.
 * @param rel_hum Relative humidity fraction (1), 0 to 1.
 * @returns Dew-point temperature, in degF.
 */
export function ip32_t_dew_point_from_rel_hum(t_dry_bulb: number, rel_hum: number): number {
  return scalar32("t_dew_point_from_rel_hum", { t_dry_bulb, rel_hum });
}
/** Dew-point temperature from dry-bulb and wet-bulb temperatures and pressure, with f32 inputs and result.
 * @customfunction IP32_T_DEW_POINT_FROM_T_WET_BULB
 * @param t_dry_bulb Dry-bulb temperature, in degF. Valid from -148 to 392.
 * @param t_wet_bulb Wet-bulb temperature, in degF. Valid from -148 to 392.
 * @param pressure Total pressure in psi, above 0.
 * @returns Dew-point temperature, in degF.
 */
export function ip32_t_dew_point_from_t_wet_bulb(
  t_dry_bulb: number,
  t_wet_bulb: number,
  pressure: number,
): number {
  return scalar32("t_dew_point_from_t_wet_bulb", { t_dry_bulb, t_wet_bulb, pressure }, "ip");
}
/** Dew-point temperature from vapour pressure, by inverting `PsychroLib` `GetSatVapPres`, with f32 inputs and result.
 * @customfunction IP32_T_DEW_POINT_FROM_VAP_PRES
 * @param t_dry_bulb Dry-bulb temperature, in degF. Valid from -148 to 392.
 * @param vap_pres Partial pressure of water vapour in moist air, in psi. Valid from 2.03793e-07 to 225.544.
 * @returns Dew-point temperature, in degF.
 */
export function ip32_t_dew_point_from_vap_pres(t_dry_bulb: number, vap_pres: number): number {
  return scalar32("t_dew_point_from_vap_pres", { t_dry_bulb, vap_pres }, "ip");
}
/** Dry-bulb temperature from moist-air enthalpy and humidity ratio, with f32 inputs and result.
 * @customfunction IP32_T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO
 * @param enthalpy Enthalpy in Btu/lb; no stated range (tested -15 to 1010).
 * @param hum_ratio Humidity ratio in lb/lb, 0 or more; floored at 1e-7.
 * @returns Dry-bulb temperature, in degF. */
export function ip32_t_dry_bulb_from_enthalpy_and_hum_ratio(
  enthalpy: number,
  hum_ratio: number,
): number {
  return scalar32("t_dry_bulb_from_enthalpy_and_hum_ratio", { enthalpy, hum_ratio }, "ip");
}
/** Dry-bulb temperature from moist-air specific volume, humidity ratio and pressure, with f32 inputs and result.
 * @customfunction IP32_T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO
 * @param volume Specific volume in ft3/lb; no stated range (tested 8 to 25).
 * @param hum_ratio Humidity ratio in lb/lb, 0 or more; floored at 1e-7.
 * @param pressure Total pressure in psi, above 0.
 * @returns Dry-bulb temperature, in degF. */
export function ip32_t_dry_bulb_from_moist_air_volume_and_hum_ratio(
  volume: number,
  hum_ratio: number,
  pressure: number,
): number {
  return scalar32(
    "t_dry_bulb_from_moist_air_volume_and_hum_ratio",
    { volume, hum_ratio, pressure },
    "ip",
  );
}
/** Convert a temperature from degrees Rankine to degrees Fahrenheit, with f32 inputs and result.
 * @customfunction IP32_T_FAHRENHEIT_FROM_T_RANKINE
 * @param t_rankine Rankine in degR; no stated range (tested 311.67 to 851.67).
 * @returns Temperature in degrees Fahrenheit, in degF. */
export function ip32_t_fahrenheit_from_t_rankine(t_rankine: number): number {
  return scalar32("t_fahrenheit_from_t_rankine", { t_rankine }, "ip");
}
/** Convert a temperature from degrees Fahrenheit to degrees Rankine, with f32 inputs and result.
 * @customfunction IP32_T_RANKINE_FROM_T_FAHRENHEIT
 * @param t_fahrenheit Fahrenheit in degF; no stated range (tested -148 to 392).
 * @returns Temperature in degrees Rankine, in degR. */
export function ip32_t_rankine_from_t_fahrenheit(t_fahrenheit: number): number {
  return scalar32("t_rankine_from_t_fahrenheit", { t_fahrenheit }, "ip");
}
/** Wet-bulb temperature from dry-bulb temperature, humidity ratio and pressure, with f32 inputs and result.
 * @customfunction IP32_T_WET_BULB_FROM_HUM_RATIO
 * @param t_dry_bulb Dry bulb in degF; -148 to 392.
 * @param hum_ratio Humidity ratio in lb/lb, 0 or more; floored at 1e-7.
 * @param pressure Total pressure in psi, above 0.
 * @returns Wet-bulb temperature, in degF. */
export function ip32_t_wet_bulb_from_hum_ratio(
  t_dry_bulb: number,
  hum_ratio: number,
  pressure: number,
): number {
  return scalar32("t_wet_bulb_from_hum_ratio", { t_dry_bulb, hum_ratio, pressure }, "ip");
}
/** Wet-bulb temperature from dry-bulb temperature, relative humidity and pressure, with f32 inputs and result.
 * @customfunction IP32_T_WET_BULB_FROM_REL_HUM
 * @param t_dry_bulb Dry bulb in degF; -148 to 392.
 * @param rel_hum Relative humidity fraction (1), 0 to 1.
 * @param pressure Total pressure in psi, above 0.
 * @returns Wet-bulb temperature, in degF. */
export function ip32_t_wet_bulb_from_rel_hum(
  t_dry_bulb: number,
  rel_hum: number,
  pressure: number,
): number {
  return scalar32("t_wet_bulb_from_rel_hum", { t_dry_bulb, rel_hum, pressure }, "ip");
}
/** Wet-bulb temperature from dry-bulb and dew-point temperatures and pressure, with f32 inputs and result.
 * @customfunction IP32_T_WET_BULB_FROM_T_DEW_POINT
 * @param t_dry_bulb Dry bulb in degF; -148 to 392.
 * @param t_dew_point Dew point in degF; -148 to 392.
 * @param pressure Total pressure in psi, above 0.
 * @returns Wet-bulb temperature, in degF. */
export function ip32_t_wet_bulb_from_t_dew_point(
  t_dry_bulb: number,
  t_dew_point: number,
  pressure: number,
): number {
  return scalar32("t_wet_bulb_from_t_dew_point", { t_dry_bulb, t_dew_point, pressure }, "ip");
}
/** Vapour pressure from humidity ratio and total pressure, with f32 inputs and result.
 * @customfunction IP32_VAP_PRES_FROM_HUM_RATIO
 * @param hum_ratio Humidity ratio in lb/lb, 0 or more; floored at 1e-7.
 * @param pressure Total pressure in psi, above 0.
 * @returns Partial pressure of water vapour in moist air, in psi. */
export function ip32_vap_pres_from_hum_ratio(hum_ratio: number, pressure: number): number {
  return scalar32("vap_pres_from_hum_ratio", { hum_ratio, pressure }, "ip");
}
/** Partial pressure of water vapour from dry-bulb temperature and relative humidity, with f32 inputs and result.
 * @customfunction IP32_VAP_PRES_FROM_REL_HUM
 * @param t_dry_bulb Dry bulb in degF; -148 to 392.
 * @param rel_hum Relative humidity fraction (1), 0 to 1.
 * @returns Partial pressure of water vapour in moist air, in psi. */
export function ip32_vap_pres_from_rel_hum(t_dry_bulb: number, rel_hum: number): number {
  return scalar32("vap_pres_from_rel_hum", { t_dry_bulb, rel_hum }, "ip");
}
/** Vapour pressure from dew-point temperature (the saturation pressure at the dew point), with f32 inputs and result.
 * @customfunction IP32_VAP_PRES_FROM_T_DEW_POINT
 * @param t_dew_point Dew point in degF; -148 to 392.
 * @returns Partial pressure of water vapour in moist air, in psi. */
export function ip32_vap_pres_from_t_dew_point(t_dew_point: number): number {
  return scalar32("vap_pres_from_t_dew_point", { t_dew_point }, "ip");
}
/** Vapour pressure deficit: saturation pressure minus actual vapour pressure, with f32 inputs and result.
 * @customfunction IP32_VAPOR_PRESSURE_DEFICIT
 * @param t_dry_bulb Dry bulb in degF; -148 to 392.
 * @param hum_ratio Humidity ratio in lb/lb, 0 or more; floored at 1e-7.
 * @param pressure Total pressure in psi, above 0.
 * @returns Vapour pressure deficit, in psi. */
export function ip32_vapor_pressure_deficit(
  t_dry_bulb: number,
  hum_ratio: number,
  pressure: number,
): number {
  return scalar32("vapor_pressure_deficit", { t_dry_bulb, hum_ratio, pressure }, "ip");
}
/** All main properties from dry-bulb temperature, relative humidity and pressure, with f32 inputs and result.
 * @customfunction SI32_CALC_FROM_REL_HUM
 * @param t_dry_bulb Dry bulb in degC; -100 to 200.
 * @param rel_hum Relative humidity fraction (1), 0 to 1.
 * @param pressure Total pressure in Pa, above 0.
 * @returns Row: hum_ratio (kg/kg), t_wet_bulb (degC), t_dew_point (degC), rel_hum (1), vap_pres (Pa), moist_air_enthalpy (J/kg), moist_air_volume (m3/kg), degree_of_saturation (1). */
export function si32_calc_from_rel_hum(
  t_dry_bulb: number,
  rel_hum: number,
  pressure: number,
): number[][] {
  return call(() => [
    Object.values(engine().call32("calc_from_rel_hum", "si", { t_dry_bulb, rel_hum, pressure })),
  ]);
}
/** All main properties from dry-bulb temperature, dew-point temperature and pressure, with f32 inputs and result.
 * @customfunction SI32_CALC_FROM_T_DEW_POINT
 * @param t_dry_bulb Dry bulb in degC; -100 to 200.
 * @param t_dew_point Dew point in degC; -100 to 200.
 * @param pressure Total pressure in Pa, above 0.
 * @returns Row: hum_ratio (kg/kg), t_wet_bulb (degC), t_dew_point (degC), rel_hum (1), vap_pres (Pa), moist_air_enthalpy (J/kg), moist_air_volume (m3/kg), degree_of_saturation (1). */
export function si32_calc_from_t_dew_point(
  t_dry_bulb: number,
  t_dew_point: number,
  pressure: number,
): number[][] {
  return call(() => [
    Object.values(
      engine().call32("calc_from_t_dew_point", "si", { t_dry_bulb, t_dew_point, pressure }),
    ),
  ]);
}
/** All main properties from dry-bulb temperature, wet-bulb temperature and pressure, with f32 inputs and result.
 * @customfunction SI32_CALC_FROM_T_WET_BULB
 * @param t_dry_bulb Dry bulb in degC; -100 to 200.
 * @param t_wet_bulb Wet bulb in degC; -100 to 200.
 * @param pressure Total pressure in Pa, above 0.
 * @returns Row: hum_ratio (kg/kg), t_wet_bulb (degC), t_dew_point (degC), rel_hum (1), vap_pres (Pa), moist_air_enthalpy (J/kg), moist_air_volume (m3/kg), degree_of_saturation (1). */
export function si32_calc_from_t_wet_bulb(
  t_dry_bulb: number,
  t_wet_bulb: number,
  pressure: number,
): number[][] {
  return call(() => [
    Object.values(
      engine().call32("calc_from_t_wet_bulb", "si", { t_dry_bulb, t_wet_bulb, pressure }),
    ),
  ]);
}
/** Humidity ratio divided by saturated humidity ratio, with f32 inputs and result.
 * @customfunction SI32_DEGREE_OF_SATURATION
 * @param t_dry_bulb Dry bulb in degC; -100 to 200.
 * @param hum_ratio Humidity ratio in kg/kg, 0 or more; floored at 1e-7.
 * @param pressure Total pressure in Pa, above 0.
 * @returns Degree of saturation (1). */
export function si32_degree_of_saturation(
  t_dry_bulb: number,
  hum_ratio: number,
  pressure: number,
): number {
  return scalar32("degree_of_saturation", { t_dry_bulb, hum_ratio, pressure }, "si");
}
/** Density of dry air from dry-bulb temperature and pressure, with f32 inputs and result.
 * @customfunction SI32_DRY_AIR_DENSITY
 * @param t_dry_bulb Dry bulb in degC; no stated range (tested -100 to 200).
 * @param pressure Total pressure in Pa, above 0.
 * @returns Density of dry air, in kg/m3. */
export function si32_dry_air_density(t_dry_bulb: number, pressure: number): number {
  return scalar32("dry_air_density", { t_dry_bulb, pressure }, "si");
}
/** Enthalpy of dry air from dry-bulb temperature, with f32 inputs and result.
 * @customfunction SI32_DRY_AIR_ENTHALPY
 * @param t_dry_bulb Dry bulb in degC; no stated range (tested -100 to 200).
 * @returns Enthalpy of dry air, in J/kg. */
export function si32_dry_air_enthalpy(t_dry_bulb: number): number {
  return scalar32("dry_air_enthalpy", { t_dry_bulb }, "si");
}
/** Specific volume of dry air from dry-bulb temperature and pressure, with f32 inputs and result.
 * @customfunction SI32_DRY_AIR_VOLUME
 * @param t_dry_bulb Dry bulb in degC; no stated range (tested -100 to 200).
 * @param pressure Total pressure in Pa, above 0.
 * @returns Specific volume of dry air, in m3/kg. */
export function si32_dry_air_volume(t_dry_bulb: number, pressure: number): number {
  return scalar32("dry_air_volume", { t_dry_bulb, pressure }, "si");
}
/** Humidity ratio from moist-air enthalpy and dry-bulb temperature, with f32 inputs and result.
 * @customfunction SI32_HUM_RATIO_FROM_ENTHALPY_AND_T_DRY_BULB
 * @param enthalpy Enthalpy in J/kg; no stated range (tested -60000 to 2400000).
 * @param t_dry_bulb Dry bulb in degC; no stated range (tested -100 to 200).
 * @returns Humidity ratio, mass of water per mass of dry air, in kg/kg. */
export function si32_hum_ratio_from_enthalpy_and_t_dry_bulb(
  enthalpy: number,
  t_dry_bulb: number,
): number {
  return scalar32("hum_ratio_from_enthalpy_and_t_dry_bulb", { enthalpy, t_dry_bulb }, "si");
}
/** Humidity ratio from dry-bulb temperature, relative humidity and pressure, with f32 inputs and result.
 * @customfunction SI32_HUM_RATIO_FROM_REL_HUM
 * @param t_dry_bulb Dry bulb in degC; -100 to 200.
 * @param rel_hum Relative humidity fraction (1), 0 to 1.
 * @param pressure Total pressure in Pa, above 0.
 * @returns Humidity ratio, mass of water per mass of dry air, in kg/kg. */
export function si32_hum_ratio_from_rel_hum(
  t_dry_bulb: number,
  rel_hum: number,
  pressure: number,
): number {
  return scalar32("hum_ratio_from_rel_hum", { t_dry_bulb, rel_hum, pressure }, "si");
}
/** Humidity ratio from specific humidity, with f32 inputs and result.
 * @customfunction SI32_HUM_RATIO_FROM_SPECIFIC_HUM
 * @param specific_hum Specific humidity in kg/kg, 0 to less than 1.
 * @returns Humidity ratio, mass of water per mass of dry air, in kg/kg. */
export function si32_hum_ratio_from_specific_hum(specific_hum: number): number {
  return scalar32("hum_ratio_from_specific_hum", { specific_hum }, "si");
}
/** Humidity ratio from dew-point temperature and pressure, with f32 inputs and result.
 * @customfunction SI32_HUM_RATIO_FROM_T_DEW_POINT
 * @param t_dew_point Dew point in degC; -100 to 200.
 * @param pressure Total pressure in Pa, above 0.
 * @returns Humidity ratio, mass of water per mass of dry air, in kg/kg. */
export function si32_hum_ratio_from_t_dew_point(t_dew_point: number, pressure: number): number {
  return scalar32("hum_ratio_from_t_dew_point", { t_dew_point, pressure }, "si");
}
/** Humidity ratio from dry-bulb and wet-bulb temperatures and pressure, with f32 inputs and result.
 * @customfunction SI32_HUM_RATIO_FROM_T_WET_BULB
 * @param t_dry_bulb Dry bulb in degC; no stated range (tested -100 to 200).
 * @param t_wet_bulb Wet bulb in degC; -100 to 200.
 * @param pressure Total pressure in Pa, above 0.
 * @returns Humidity ratio, mass of water per mass of dry air, in kg/kg. */
export function si32_hum_ratio_from_t_wet_bulb(
  t_dry_bulb: number,
  t_wet_bulb: number,
  pressure: number,
): number {
  return scalar32("hum_ratio_from_t_wet_bulb", { t_dry_bulb, t_wet_bulb, pressure }, "si");
}
/** Humidity ratio from vapour pressure and total pressure, with f32 inputs and result.
 * @customfunction SI32_HUM_RATIO_FROM_VAP_PRES
 * @param vap_pres Vapour pressure in Pa, 0 or more.
 * @param pressure Total pressure in Pa, above 0.
 * @returns Humidity ratio, mass of water per mass of dry air, in kg/kg. */
export function si32_hum_ratio_from_vap_pres(vap_pres: number, pressure: number): number {
  return scalar32("hum_ratio_from_vap_pres", { vap_pres, pressure }, "si");
}
/** Density of moist air: mass of dry air plus water per volume, with f32 inputs and result.
 * @customfunction SI32_MOIST_AIR_DENSITY
 * @param t_dry_bulb Dry bulb in degC; no stated range (tested -100 to 200).
 * @param hum_ratio Humidity ratio in kg/kg, 0 or more; floored at 1e-7.
 * @param pressure Total pressure in Pa, above 0.
 * @returns Density of moist air (mass of dry air plus water per volume), in kg/m3. */
export function si32_moist_air_density(
  t_dry_bulb: number,
  hum_ratio: number,
  pressure: number,
): number {
  return scalar32("moist_air_density", { t_dry_bulb, hum_ratio, pressure }, "si");
}
/** Enthalpy of moist air per mass of dry air, with f32 inputs and result.
 * @customfunction SI32_MOIST_AIR_ENTHALPY
 * @param t_dry_bulb Dry bulb in degC; no stated range (tested -100 to 200).
 * @param hum_ratio Humidity ratio in kg/kg, 0 or more; floored at 1e-7.
 * @returns Enthalpy of moist air per mass of dry air, in J/kg. */
export function si32_moist_air_enthalpy(t_dry_bulb: number, hum_ratio: number): number {
  return scalar32("moist_air_enthalpy", { t_dry_bulb, hum_ratio }, "si");
}
/** Specific volume of moist air per mass of dry air, with f32 inputs and result.
 * @customfunction SI32_MOIST_AIR_VOLUME
 * @param t_dry_bulb Dry bulb in degC; no stated range (tested -100 to 200).
 * @param hum_ratio Humidity ratio in kg/kg, 0 or more; floored at 1e-7.
 * @param pressure Total pressure in Pa, above 0.
 * @returns Specific volume of moist air per mass of dry air, in m3/kg. */
export function si32_moist_air_volume(
  t_dry_bulb: number,
  hum_ratio: number,
  pressure: number,
): number {
  return scalar32("moist_air_volume", { t_dry_bulb, hum_ratio, pressure }, "si");
}
/** Relative humidity from dry-bulb temperature, humidity ratio and pressure, with f32 inputs and result.
 * @customfunction SI32_REL_HUM_FROM_HUM_RATIO
 * @param t_dry_bulb Dry bulb in degC; -100 to 200.
 * @param hum_ratio Humidity ratio in kg/kg, 0 or more; floored at 1e-7.
 * @param pressure Total pressure in Pa, above 0.
 * @returns Relative humidity, fraction, in 1. */
export function si32_rel_hum_from_hum_ratio(
  t_dry_bulb: number,
  hum_ratio: number,
  pressure: number,
): number {
  return scalar32("rel_hum_from_hum_ratio", { t_dry_bulb, hum_ratio, pressure }, "si");
}
/** Relative humidity from dry-bulb and dew-point temperatures, with f32 inputs and result.
 * @customfunction SI32_REL_HUM_FROM_T_DEW_POINT
 * @param t_dry_bulb Dry bulb in degC; -100 to 200.
 * @param t_dew_point Dew point in degC; -100 to 200.
 * @returns Relative humidity, fraction, in 1. */
export function si32_rel_hum_from_t_dew_point(t_dry_bulb: number, t_dew_point: number): number {
  return scalar32("rel_hum_from_t_dew_point", { t_dry_bulb, t_dew_point }, "si");
}
/** Relative humidity from dry-bulb and wet-bulb temperatures and pressure, with f32 inputs and result.
 * @customfunction SI32_REL_HUM_FROM_T_WET_BULB
 * @param t_dry_bulb Dry bulb in degC; -100 to 200.
 * @param t_wet_bulb Wet bulb in degC; -100 to 200.
 * @param pressure Total pressure in Pa, above 0.
 * @returns Relative humidity, fraction, in 1. */
export function si32_rel_hum_from_t_wet_bulb(
  t_dry_bulb: number,
  t_wet_bulb: number,
  pressure: number,
): number {
  return scalar32("rel_hum_from_t_wet_bulb", { t_dry_bulb, t_wet_bulb, pressure }, "si");
}
/** Relative humidity from dry-bulb temperature and vapour pressure, with f32 inputs and result.
 * @customfunction SI32_REL_HUM_FROM_VAP_PRES
 * @param t_dry_bulb Dry bulb in degC; -100 to 200.
 * @param vap_pres Vapour pressure in Pa, 0 or more.
 * @returns Relative humidity, fraction, in 1. */
export function si32_rel_hum_from_vap_pres(t_dry_bulb: number, vap_pres: number): number {
  return scalar32("rel_hum_from_vap_pres", { t_dry_bulb, vap_pres }, "si");
}
/** Enthalpy of saturated air from dry-bulb temperature and pressure, with f32 inputs and result.
 * @customfunction SI32_SAT_AIR_ENTHALPY
 * @param t_dry_bulb Dry bulb in degC; -100 to 200.
 * @param pressure Total pressure in Pa, above 0.
 * @returns Enthalpy of saturated air per mass of dry air, in J/kg. */
export function si32_sat_air_enthalpy(t_dry_bulb: number, pressure: number): number {
  return scalar32("sat_air_enthalpy", { t_dry_bulb, pressure }, "si");
}
/** Humidity ratio of saturated air from dry-bulb temperature and pressure, with f32 inputs and result.
 * @customfunction SI32_SAT_HUM_RATIO
 * @param t_dry_bulb Dry bulb in degC; -100 to 200.
 * @param pressure Total pressure in Pa, above 0.
 * @returns Humidity ratio of saturated air, in kg/kg. */
export function si32_sat_hum_ratio(t_dry_bulb: number, pressure: number): number {
  return scalar32("sat_hum_ratio", { t_dry_bulb, pressure }, "si");
}
/** Saturation vapour pressure from dry-bulb temperature, with f32 inputs and result.
 * @customfunction SI32_SAT_VAP_PRES
 * @param t_dry_bulb Dry bulb in degC; -100 to 200.
 * @returns Saturation vapour pressure, in Pa. */
export function si32_sat_vap_pres(t_dry_bulb: number): number {
  return scalar32("sat_vap_pres", { t_dry_bulb }, "si");
}
/** Sea-level pressure from station pressure, altitude and dry-bulb temperature, with f32 inputs and result.
 * @customfunction SI32_SEA_LEVEL_PRESSURE
 * @param station_pressure Pressure at the station altitude, in Pa.
 * @param altitude Altitude above sea level, in m. No range stated in the source.
 * @param t_dry_bulb Dry bulb in degC. No range stated in the source.
 * @returns Pressure reduced to sea level, in Pa. */
export function si32_sea_level_pressure(
  station_pressure: number,
  altitude: number,
  t_dry_bulb: number,
): number {
  return scalar32("sea_level_pressure", { station_pressure, altitude, t_dry_bulb }, "si");
}
/** Specific humidity (water per mass of moist air) from humidity ratio, with f32 inputs and result.
 * @customfunction SI32_SPECIFIC_HUM_FROM_HUM_RATIO
 * @param hum_ratio Humidity ratio in kg/kg, 0 or more; floored at 1e-7.
 * @returns Specific humidity, in kg/kg. */
export function si32_specific_hum_from_hum_ratio(hum_ratio: number): number {
  return scalar32("specific_hum_from_hum_ratio", { hum_ratio }, "si");
}
/** Pressure of the standard atmosphere at an altitude, with f32 inputs and result.
 * @customfunction SI32_STANDARD_ATM_PRESSURE
 * @param altitude Altitude above sea level, in m. No range stated in the source.
 * @returns Pressure of the standard atmosphere, in Pa. */
export function si32_standard_atm_pressure(altitude: number): number {
  return scalar32("standard_atm_pressure", { altitude }, "si");
}
/** Temperature of the standard atmosphere at an altitude, with f32 inputs and result.
 * @customfunction SI32_STANDARD_ATM_TEMPERATURE
 * @param altitude Altitude above sea level, in m. No range stated in the source.
 * @returns Temperature of the standard atmosphere, in degC. */
export function si32_standard_atm_temperature(altitude: number): number {
  return scalar32("standard_atm_temperature", { altitude }, "si");
}
/** Station pressure from sea-level pressure, altitude and dry-bulb temperature, with f32 inputs and result.
 * @customfunction SI32_STATION_PRESSURE
 * @param sea_level_pressure Pressure reduced to sea level, in Pa.
 * @param altitude Altitude above sea level, in m. No range stated in the source.
 * @param t_dry_bulb Dry bulb in degC. No range stated in the source.
 * @returns Pressure at the station altitude, in Pa. */
export function si32_station_pressure(
  sea_level_pressure: number,
  altitude: number,
  t_dry_bulb: number,
): number {
  return scalar32("station_pressure", { sea_level_pressure, altitude, t_dry_bulb }, "si");
}
/** Temperature in degC from temperature in K, with f32 inputs and result.
 * @customfunction SI32_T_CELSIUS_FROM_T_KELVIN
 * @param t_kelvin Temperature in K.
 * @returns Temperature, in degC. */
export function si32_t_celsius_from_t_kelvin(t_kelvin: number): number {
  return scalar32("t_celsius_from_t_kelvin", { t_kelvin }, "si");
}
/** Dew-point temperature from dry-bulb temperature, humidity ratio and pressure, with f32 inputs and result.
 * @customfunction SI32_T_DEW_POINT_FROM_HUM_RATIO
 * @param t_dry_bulb Dry bulb in degC; -100 to 200.
 * @param hum_ratio Humidity ratio in kg/kg, 0 or more; floored at 1e-7.
 * @param pressure Total pressure in Pa, above 0.
 * @returns Dew-point temperature, in degC. */
export function si32_t_dew_point_from_hum_ratio(
  t_dry_bulb: number,
  hum_ratio: number,
  pressure: number,
): number {
  return scalar32("t_dew_point_from_hum_ratio", { t_dry_bulb, hum_ratio, pressure }, "si");
}
/** Dew-point temperature from dry-bulb temperature and relative humidity, with f32 inputs and result.
 * @customfunction SI32_T_DEW_POINT_FROM_REL_HUM
 * @param t_dry_bulb Dry bulb in degC; -100 to 200.
 * @param rel_hum Relative humidity fraction (1), 0 to 1.
 * @returns Dew-point temperature, in degC. */
export function si32_t_dew_point_from_rel_hum(t_dry_bulb: number, rel_hum: number): number {
  return scalar32("t_dew_point_from_rel_hum", { t_dry_bulb, rel_hum }, "si");
}
/** Dew-point temperature from dry-bulb and wet-bulb temperatures and pressure, with f32 inputs and result.
 * @customfunction SI32_T_DEW_POINT_FROM_T_WET_BULB
 * @param t_dry_bulb Dry bulb in degC; -100 to 200.
 * @param t_wet_bulb Wet bulb in degC; -100 to 200.
 * @param pressure Total pressure in Pa, above 0.
 * @returns Dew-point temperature, in degC. */
export function si32_t_dew_point_from_t_wet_bulb(
  t_dry_bulb: number,
  t_wet_bulb: number,
  pressure: number,
): number {
  return scalar32("t_dew_point_from_t_wet_bulb", { t_dry_bulb, t_wet_bulb, pressure }, "si");
}
/** Dew-point temperature from dry-bulb temperature and vapour pressure, with f32 inputs and result.
 * @customfunction SI32_T_DEW_POINT_FROM_VAP_PRES
 * @param t_dry_bulb Dry bulb in degC; -100 to 200.
 * @param vap_pres Vapour pressure in Pa, 0.0014051 to 1555074.
 * @returns Dew-point temperature, in degC. */
export function si32_t_dew_point_from_vap_pres(t_dry_bulb: number, vap_pres: number): number {
  return scalar32("t_dew_point_from_vap_pres", { t_dry_bulb, vap_pres }, "si");
}
/** Dry-bulb temperature from moist-air enthalpy and humidity ratio, with f32 inputs and result.
 * @customfunction SI32_T_DRY_BULB_FROM_ENTHALPY_AND_HUM_RATIO
 * @param enthalpy Enthalpy of moist air per mass of dry air, in J/kg.
 * @param hum_ratio Humidity ratio in kg/kg, 0 or more; floored at 1e-7.
 * @returns Dry-bulb temperature, in degC. */
export function si32_t_dry_bulb_from_enthalpy_and_hum_ratio(
  enthalpy: number,
  hum_ratio: number,
): number {
  return scalar32("t_dry_bulb_from_enthalpy_and_hum_ratio", { enthalpy, hum_ratio }, "si");
}
/** Dry-bulb temperature from moist-air volume, humidity ratio and pressure, with f32 inputs and result.
 * @customfunction SI32_T_DRY_BULB_FROM_MOIST_AIR_VOLUME_AND_HUM_RATIO
 * @param volume Specific volume of moist air, in m3/kg.
 * @param hum_ratio Humidity ratio in kg/kg, 0 or more; floored at 1e-7.
 * @param pressure Total pressure in Pa, above 0.
 * @returns Dry-bulb temperature, in degC. */
export function si32_t_dry_bulb_from_moist_air_volume_and_hum_ratio(
  volume: number,
  hum_ratio: number,
  pressure: number,
): number {
  return scalar32(
    "t_dry_bulb_from_moist_air_volume_and_hum_ratio",
    { volume, hum_ratio, pressure },
    "si",
  );
}
/** Temperature in K from temperature in degC, with f32 inputs and result.
 * @customfunction SI32_T_KELVIN_FROM_T_CELSIUS
 * @param t_celsius Temperature in degC.
 * @returns Temperature, in K. */
export function si32_t_kelvin_from_t_celsius(t_celsius: number): number {
  return scalar32("t_kelvin_from_t_celsius", { t_celsius }, "si");
}
/** Wet-bulb temperature from dry-bulb temperature, humidity ratio and pressure, with f32 inputs and result.
 * @customfunction SI32_T_WET_BULB_FROM_HUM_RATIO
 * @param t_dry_bulb Dry bulb in degC; -100 to 200.
 * @param hum_ratio Humidity ratio in kg/kg, 0 or more; floored at 1e-7.
 * @param pressure Total pressure in Pa, above 0.
 * @returns Wet-bulb temperature, in degC. */
export function si32_t_wet_bulb_from_hum_ratio(
  t_dry_bulb: number,
  hum_ratio: number,
  pressure: number,
): number {
  return scalar32("t_wet_bulb_from_hum_ratio", { t_dry_bulb, hum_ratio, pressure }, "si");
}
/** Wet-bulb temperature from dry-bulb temperature, relative humidity and pressure, with f32 inputs and result.
 * @customfunction SI32_T_WET_BULB_FROM_REL_HUM
 * @param t_dry_bulb Dry bulb in degC; -100 to 200.
 * @param rel_hum Relative humidity fraction (1), 0 to 1.
 * @param pressure Total pressure in Pa, above 0.
 * @returns Wet-bulb temperature, in degC. */
export function si32_t_wet_bulb_from_rel_hum(
  t_dry_bulb: number,
  rel_hum: number,
  pressure: number,
): number {
  return scalar32("t_wet_bulb_from_rel_hum", { t_dry_bulb, rel_hum, pressure }, "si");
}
/** Wet-bulb temperature from dry-bulb and dew-point temperatures and pressure, with f32 inputs and result.
 * @customfunction SI32_T_WET_BULB_FROM_T_DEW_POINT
 * @param t_dry_bulb Dry bulb in degC; -100 to 200.
 * @param t_dew_point Dew point in degC; -100 to 200.
 * @param pressure Total pressure in Pa, above 0.
 * @returns Wet-bulb temperature, in degC. */
export function si32_t_wet_bulb_from_t_dew_point(
  t_dry_bulb: number,
  t_dew_point: number,
  pressure: number,
): number {
  return scalar32("t_wet_bulb_from_t_dew_point", { t_dry_bulb, t_dew_point, pressure }, "si");
}
/** Vapour pressure from humidity ratio and total pressure, with f32 inputs and result.
 * @customfunction SI32_VAP_PRES_FROM_HUM_RATIO
 * @param hum_ratio Humidity ratio in kg/kg, 0 or more; floored at 1e-7.
 * @param pressure Total pressure in Pa, above 0.
 * @returns Vapour pressure, in Pa. */
export function si32_vap_pres_from_hum_ratio(hum_ratio: number, pressure: number): number {
  return scalar32("vap_pres_from_hum_ratio", { hum_ratio, pressure }, "si");
}
/** Vapour pressure from dry-bulb temperature and relative humidity, with f32 inputs and result.
 * @customfunction SI32_VAP_PRES_FROM_REL_HUM
 * @param t_dry_bulb Dry bulb in degC; -100 to 200.
 * @param rel_hum Relative humidity fraction (1), 0 to 1.
 * @returns Vapour pressure, in Pa. */
export function si32_vap_pres_from_rel_hum(t_dry_bulb: number, rel_hum: number): number {
  return scalar32("vap_pres_from_rel_hum", { t_dry_bulb, rel_hum }, "si");
}
/** Vapour pressure from dew-point temperature, with f32 inputs and result.
 * @customfunction SI32_VAP_PRES_FROM_T_DEW_POINT
 * @param t_dew_point Dew point in degC; -100 to 200.
 * @returns Vapour pressure, in Pa. */
export function si32_vap_pres_from_t_dew_point(t_dew_point: number): number {
  return scalar32("vap_pres_from_t_dew_point", { t_dew_point }, "si");
}
/** Vapour pressure deficit from dry-bulb temperature, humidity ratio and pressure, with f32 inputs and result.
 * @customfunction SI32_VAPOR_PRESSURE_DEFICIT
 * @param t_dry_bulb Dry bulb in degC; -100 to 200.
 * @param hum_ratio Humidity ratio in kg/kg, 0 or more; floored at 1e-7.
 * @param pressure Total pressure in Pa, above 0.
 * @returns Vapour pressure deficit, in Pa. */
export function si32_vapor_pressure_deficit(
  t_dry_bulb: number,
  hum_ratio: number,
  pressure: number,
): number {
  return scalar32("vapor_pressure_deficit", { t_dry_bulb, hum_ratio, pressure }, "si");
}
