import { call, engine } from "./engine.ts";

/**
 * Mixes two moist-air streams. In IP units.
 * @customfunction MIX_STREAMS
 * @param m1 Dry-air mass flow of stream 1, in lb/s.
 * @param t1 Dry-bulb temperature of stream 1, in degF.
 * @param w1 Humidity ratio of stream 1, in kg/kg.
 * @param m2 Dry-air mass flow of stream 2, in lb/s.
 * @param t2 Dry-bulb temperature of stream 2, in degF.
 * @param w2 Humidity ratio of stream 2, in kg/kg.
 * @param pressure Total pressure in psi, above 0.
 * @returns Row: dry_air_flow (lb/s), t_dry_bulb (degF), hum_ratio (kg/kg), enthalpy (Btu/lb), rel_hum (1), fog (1 when liquid water forms, else 0).
 */
export function mix_streams(
  m1: number,
  t1: number,
  w1: number,
  m2: number,
  t2: number,
  w2: number,
  pressure: number,
): number[][] {
  return call(() => [
    Array.from(engine().process.ip.mix_streams(m1, t1, w1, m2, t2, w2, pressure) as number[]),
  ]);
}
/**
 * Dry-air mass fraction of stream 1 that gives a target dry-bulb temperature. In IP units.
 * @customfunction MIX_FRACTION_FOR_TEMPERATURE
 * @param t1 Dry-bulb temperature of stream 1, in degF.
 * @param w1 Humidity ratio of stream 1, in kg/kg.
 * @param t2 Dry-bulb temperature of stream 2, in degF.
 * @param w2 Humidity ratio of stream 2, in kg/kg.
 * @param t_target Target dry-bulb temperature, in degF.
 * @param pressure Total pressure in psi, above 0.
 * @returns Mass fraction of stream 1, dimensionless (1).
 */
export function mix_fraction_for_temperature(
  t1: number,
  w1: number,
  t2: number,
  w2: number,
  t_target: number,
  pressure: number,
): number {
  return call(() =>
    engine().process.ip.mix_fraction_for_temperature(t1, w1, t2, w2, t_target, pressure),
  );
}
/**
 * Dry-air mass fraction of stream 1 that gives a target humidity ratio. In IP units.
 * @customfunction MIX_FRACTION_FOR_HUMIDITY
 * @param w1 Humidity ratio of stream 1, in kg/kg.
 * @param w2 Humidity ratio of stream 2, in kg/kg.
 * @param w_target Target humidity ratio, in kg/kg.
 * @returns Mass fraction of stream 1, dimensionless (1).
 */
export function mix_fraction_for_humidity(w1: number, w2: number, w_target: number): number {
  return call(() => engine().process.ip.mix_fraction_for_humidity(w1, w2, w_target));
}
/**
 * Sensible heat flow that heats or cools a moist-air stream. In IP units.
 * @customfunction SENSIBLE_HEAT
 * @param m Dry-air mass flow, in lb/s.
 * @param t_in Inlet dry-bulb temperature, in degF.
 * @param t_out Outlet dry-bulb temperature, in degF.
 * @param w Humidity ratio, in kg/kg.
 * @param pressure Total pressure in psi, above 0.
 * @returns Sensible heat flow, in Btu/s.
 */
export function sensible_heat(
  m: number,
  t_in: number,
  t_out: number,
  w: number,
  pressure: number,
): number {
  return call(() => engine().process.ip.sensible_heat(m, t_in, t_out, w, pressure));
}
/**
 * Loads of a cooling coil that dehumidifies a moist-air stream. In IP units.
 * @customfunction COIL_LOADS
 * @param m Dry-air mass flow, in lb/s.
 * @param t_in Inlet dry-bulb temperature, in degF.
 * @param w_in Inlet humidity ratio, in kg/kg.
 * @param t_out Outlet dry-bulb temperature, in degF.
 * @param w_out Outlet humidity ratio, in kg/kg.
 * @param t_condensate Condensate temperature, in degF.
 * @returns Row: condensate_flow (lb/s), total, sensible, latent (Btu/s), sensible_heat_ratio (1).
 */
export function coil_loads(
  m: number,
  t_in: number,
  w_in: number,
  t_out: number,
  w_out: number,
  t_condensate: number,
): number[][] {
  return call(() => [
    Array.from(
      engine().process.ip.coil_loads(m, t_in, w_in, t_out, w_out, t_condensate) as number[],
    ),
  ]);
}
/**
 * State of moist air after steam injection. In IP units.
 * @customfunction HUMIDIFY_STEAM
 * @param m Dry-air mass flow, in lb/s.
 * @param t_in Inlet dry-bulb temperature, in degF.
 * @param w_in Inlet humidity ratio, in kg/kg.
 * @param steam_flow Steam mass flow, in lb/s.
 * @param steam_enthalpy Steam enthalpy, in Btu/lb.
 * @param pressure Total pressure in psi, above 0.
 * @returns Row: t_dry_bulb (degF), hum_ratio (kg/kg), enthalpy (Btu/lb), rel_hum (1).
 */
export function humidify_steam(
  m: number,
  t_in: number,
  w_in: number,
  steam_flow: number,
  steam_enthalpy: number,
  pressure: number,
): number[][] {
  return call(() => [
    Array.from(
      engine().process.ip.humidify_steam(
        m,
        t_in,
        w_in,
        steam_flow,
        steam_enthalpy,
        pressure,
      ) as number[],
    ),
  ]);
}
/**
 * State of moist air after adiabatic humidification. In IP units.
 * @customfunction HUMIDIFY_ADIABATIC
 * @param t_in Inlet dry-bulb temperature, in degF.
 * @param w_in Inlet humidity ratio, in kg/kg.
 * @param effectiveness Saturation effectiveness, 0 to 1.
 * @param pressure Total pressure in psi, above 0.
 * @returns Row: t_dry_bulb (degF), hum_ratio (kg/kg), enthalpy (Btu/lb), rel_hum (1).
 */
export function humidify_adiabatic(
  t_in: number,
  w_in: number,
  effectiveness: number,
  pressure: number,
): number[][] {
  return call(() => [
    Array.from(
      engine().process.ip.humidify_adiabatic(t_in, w_in, effectiveness, pressure) as number[],
    ),
  ]);
}
/**
 * State of moist air that leaves a cooling coil with a bypass factor. In IP units.
 * @customfunction COIL_BYPASS
 * @param t_in Inlet dry-bulb temperature, in degF.
 * @param w_in Inlet humidity ratio, in kg/kg.
 * @param t_apparatus_dew_point Apparatus dew-point temperature, in degF.
 * @param bypass_factor Bypass factor, 0 to 1.
 * @param pressure Total pressure in psi, above 0.
 * @returns Row: t_dry_bulb (degF), hum_ratio (kg/kg), enthalpy (Btu/lb), rel_hum (1).
 */
export function coil_bypass(
  t_in: number,
  w_in: number,
  t_apparatus_dew_point: number,
  bypass_factor: number,
  pressure: number,
): number[][] {
  return call(() => [
    Array.from(
      engine().process.ip.coil_bypass(
        t_in,
        w_in,
        t_apparatus_dew_point,
        bypass_factor,
        pressure,
      ) as number[],
    ),
  ]);
}
/**
 * Bypass factor of a coil from three enthalpies. In IP units.
 * @customfunction BYPASS_FACTOR_OF
 * @param h_in Inlet enthalpy, in Btu/lb.
 * @param h_out Outlet enthalpy, in Btu/lb.
 * @param h_adp Enthalpy at the apparatus dew point, in Btu/lb.
 * @returns Bypass factor, dimensionless (1).
 */
export function bypass_factor_of(h_in: number, h_out: number, h_adp: number): number {
  return call(() => engine().process.ip.bypass_factor_of(h_in, h_out, h_adp));
}
/**
 * Dry-air mass flow from a volume flow. In IP units.
 * @customfunction DRY_AIR_MASS_FLOW
 * @param volume_flow Volume flow, in ft3/s.
 * @param t Dry-bulb temperature, in degF.
 * @param w Humidity ratio, in kg/kg.
 * @param pressure Total pressure in psi, above 0.
 * @returns Dry-air mass flow, in lb/s.
 */
export function dry_air_mass_flow(
  volume_flow: number,
  t: number,
  w: number,
  pressure: number,
): number {
  return call(() => engine().process.ip.dry_air_mass_flow(volume_flow, t, w, pressure));
}
/**
 * Mixes two moist-air streams. In SI units.
 * @customfunction SI_MIX_STREAMS
 * @param m1 Dry-air mass flow of stream 1, in kg/s.
 * @param t1 Dry-bulb temperature of stream 1, in degC.
 * @param w1 Humidity ratio of stream 1, in kg/kg.
 * @param m2 Dry-air mass flow of stream 2, in kg/s.
 * @param t2 Dry-bulb temperature of stream 2, in degC.
 * @param w2 Humidity ratio of stream 2, in kg/kg.
 * @param pressure Total pressure in Pa, above 0.
 * @returns Row: dry_air_flow (kg/s), t_dry_bulb (degC), hum_ratio (kg/kg), enthalpy (J/kg), rel_hum (1), fog (1 when liquid water forms, else 0).
 */
export function si_mix_streams(
  m1: number,
  t1: number,
  w1: number,
  m2: number,
  t2: number,
  w2: number,
  pressure: number,
): number[][] {
  return call(() => [
    Array.from(engine().process.si.mix_streams(m1, t1, w1, m2, t2, w2, pressure) as number[]),
  ]);
}
/**
 * Dry-air mass fraction of stream 1 that gives a target dry-bulb temperature. In SI units.
 * @customfunction SI_MIX_FRACTION_FOR_TEMPERATURE
 * @param t1 Dry-bulb temperature of stream 1, in degC.
 * @param w1 Humidity ratio of stream 1, in kg/kg.
 * @param t2 Dry-bulb temperature of stream 2, in degC.
 * @param w2 Humidity ratio of stream 2, in kg/kg.
 * @param t_target Target dry-bulb temperature, in degC.
 * @param pressure Total pressure in Pa, above 0.
 * @returns Mass fraction of stream 1, dimensionless (1).
 */
export function si_mix_fraction_for_temperature(
  t1: number,
  w1: number,
  t2: number,
  w2: number,
  t_target: number,
  pressure: number,
): number {
  return call(() =>
    engine().process.si.mix_fraction_for_temperature(t1, w1, t2, w2, t_target, pressure),
  );
}
/**
 * Dry-air mass fraction of stream 1 that gives a target humidity ratio. In SI units.
 * @customfunction SI_MIX_FRACTION_FOR_HUMIDITY
 * @param w1 Humidity ratio of stream 1, in kg/kg.
 * @param w2 Humidity ratio of stream 2, in kg/kg.
 * @param w_target Target humidity ratio, in kg/kg.
 * @returns Mass fraction of stream 1, dimensionless (1).
 */
export function si_mix_fraction_for_humidity(w1: number, w2: number, w_target: number): number {
  return call(() => engine().process.si.mix_fraction_for_humidity(w1, w2, w_target));
}
/**
 * Sensible heat flow that heats or cools a moist-air stream. In SI units.
 * @customfunction SI_SENSIBLE_HEAT
 * @param m Dry-air mass flow, in kg/s.
 * @param t_in Inlet dry-bulb temperature, in degC.
 * @param t_out Outlet dry-bulb temperature, in degC.
 * @param w Humidity ratio, in kg/kg.
 * @param pressure Total pressure in Pa, above 0.
 * @returns Sensible heat flow, in W.
 */
export function si_sensible_heat(
  m: number,
  t_in: number,
  t_out: number,
  w: number,
  pressure: number,
): number {
  return call(() => engine().process.si.sensible_heat(m, t_in, t_out, w, pressure));
}
/**
 * Loads of a cooling coil that dehumidifies a moist-air stream. In SI units.
 * @customfunction SI_COIL_LOADS
 * @param m Dry-air mass flow, in kg/s.
 * @param t_in Inlet dry-bulb temperature, in degC.
 * @param w_in Inlet humidity ratio, in kg/kg.
 * @param t_out Outlet dry-bulb temperature, in degC.
 * @param w_out Outlet humidity ratio, in kg/kg.
 * @param t_condensate Condensate temperature, in degC.
 * @returns Row: condensate_flow (kg/s), total, sensible, latent (W), sensible_heat_ratio (1).
 */
export function si_coil_loads(
  m: number,
  t_in: number,
  w_in: number,
  t_out: number,
  w_out: number,
  t_condensate: number,
): number[][] {
  return call(() => [
    Array.from(
      engine().process.si.coil_loads(m, t_in, w_in, t_out, w_out, t_condensate) as number[],
    ),
  ]);
}
/**
 * State of moist air after steam injection. In SI units.
 * @customfunction SI_HUMIDIFY_STEAM
 * @param m Dry-air mass flow, in kg/s.
 * @param t_in Inlet dry-bulb temperature, in degC.
 * @param w_in Inlet humidity ratio, in kg/kg.
 * @param steam_flow Steam mass flow, in kg/s.
 * @param steam_enthalpy Steam enthalpy, in J/kg.
 * @param pressure Total pressure in Pa, above 0.
 * @returns Row: t_dry_bulb (degC), hum_ratio (kg/kg), enthalpy (J/kg), rel_hum (1).
 */
export function si_humidify_steam(
  m: number,
  t_in: number,
  w_in: number,
  steam_flow: number,
  steam_enthalpy: number,
  pressure: number,
): number[][] {
  return call(() => [
    Array.from(
      engine().process.si.humidify_steam(
        m,
        t_in,
        w_in,
        steam_flow,
        steam_enthalpy,
        pressure,
      ) as number[],
    ),
  ]);
}
/**
 * State of moist air after adiabatic humidification. In SI units.
 * @customfunction SI_HUMIDIFY_ADIABATIC
 * @param t_in Inlet dry-bulb temperature, in degC.
 * @param w_in Inlet humidity ratio, in kg/kg.
 * @param effectiveness Saturation effectiveness, 0 to 1.
 * @param pressure Total pressure in Pa, above 0.
 * @returns Row: t_dry_bulb (degC), hum_ratio (kg/kg), enthalpy (J/kg), rel_hum (1).
 */
export function si_humidify_adiabatic(
  t_in: number,
  w_in: number,
  effectiveness: number,
  pressure: number,
): number[][] {
  return call(() => [
    Array.from(
      engine().process.si.humidify_adiabatic(t_in, w_in, effectiveness, pressure) as number[],
    ),
  ]);
}
/**
 * State of moist air that leaves a cooling coil with a bypass factor. In SI units.
 * @customfunction SI_COIL_BYPASS
 * @param t_in Inlet dry-bulb temperature, in degC.
 * @param w_in Inlet humidity ratio, in kg/kg.
 * @param t_apparatus_dew_point Apparatus dew-point temperature, in degC.
 * @param bypass_factor Bypass factor, 0 to 1.
 * @param pressure Total pressure in Pa, above 0.
 * @returns Row: t_dry_bulb (degC), hum_ratio (kg/kg), enthalpy (J/kg), rel_hum (1).
 */
export function si_coil_bypass(
  t_in: number,
  w_in: number,
  t_apparatus_dew_point: number,
  bypass_factor: number,
  pressure: number,
): number[][] {
  return call(() => [
    Array.from(
      engine().process.si.coil_bypass(
        t_in,
        w_in,
        t_apparatus_dew_point,
        bypass_factor,
        pressure,
      ) as number[],
    ),
  ]);
}
/**
 * Bypass factor of a coil from three enthalpies. In SI units.
 * @customfunction SI_BYPASS_FACTOR_OF
 * @param h_in Inlet enthalpy, in J/kg.
 * @param h_out Outlet enthalpy, in J/kg.
 * @param h_adp Enthalpy at the apparatus dew point, in J/kg.
 * @returns Bypass factor, dimensionless (1).
 */
export function si_bypass_factor_of(h_in: number, h_out: number, h_adp: number): number {
  return call(() => engine().process.si.bypass_factor_of(h_in, h_out, h_adp));
}
/**
 * Dry-air mass flow from a volume flow. In SI units.
 * @customfunction SI_DRY_AIR_MASS_FLOW
 * @param volume_flow Volume flow, in m3/s.
 * @param t Dry-bulb temperature, in degC.
 * @param w Humidity ratio, in kg/kg.
 * @param pressure Total pressure in Pa, above 0.
 * @returns Dry-air mass flow, in kg/s.
 */
export function si_dry_air_mass_flow(
  volume_flow: number,
  t: number,
  w: number,
  pressure: number,
): number {
  return call(() => engine().process.si.dry_air_mass_flow(volume_flow, t, w, pressure));
}
