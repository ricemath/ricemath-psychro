import { call, engine } from "./engine.ts";

// Comfort indices and air processes with an uncertainty (inputs are independent).
// An empty standard deviation cell means the input is exact.
interface Record2 {
  readonly value: number;
  readonly stdDev: number;
}
const measured = (value: number, stdDev?: number | null): { value: number; stdDev: number } => ({
  value,
  stdDev: stdDev ?? 0,
});
const rowOf = (r: Record2): number[] => [r.value, r.stdDev];

/**
 * Heat index in degF with an uncertainty. Rows: value, std_dev.
 * @customfunction HEAT_INDEX_F_U
 * @param t_f Air temperature in degF.
 * @param rel_hum Relative humidity fraction, 0 to 1.
 * @param t_f_std_dev Standard deviation of t_f, same unit; empty means exact.
 * @param rel_hum_std_dev Standard deviation of rel_hum, same unit; empty means exact.
 * @param fit_uncertainty Standard deviation of the fit of the formula, same unit as the result; empty means 0.
 * @returns One row: value, std_dev.
 */
export function heat_index_f_u(
  t_f: number,
  rel_hum: number,
  t_f_std_dev?: number | null,
  rel_hum_std_dev?: number | null,
  fit_uncertainty?: number | null,
): number[][] {
  return call(() => [
    rowOf(
      engine().uncertain.heat_index_f_u(
        measured(t_f, t_f_std_dev),
        measured(rel_hum, rel_hum_std_dev),
        fit_uncertainty ?? 0,
      ),
    ),
  ]);
}

/**
 * Heat index in degC with an uncertainty. Rows: value, std_dev.
 * @customfunction HEAT_INDEX_C_U
 * @param t_c Air temperature in degC.
 * @param rel_hum Relative humidity fraction, 0 to 1.
 * @param t_c_std_dev Standard deviation of t_c, same unit; empty means exact.
 * @param rel_hum_std_dev Standard deviation of rel_hum, same unit; empty means exact.
 * @param fit_uncertainty Standard deviation of the fit of the formula, same unit as the result; empty means 0.
 * @returns One row: value, std_dev.
 */
export function heat_index_c_u(
  t_c: number,
  rel_hum: number,
  t_c_std_dev?: number | null,
  rel_hum_std_dev?: number | null,
  fit_uncertainty?: number | null,
): number[][] {
  return call(() => [
    rowOf(
      engine().uncertain.heat_index_c_u(
        measured(t_c, t_c_std_dev),
        measured(rel_hum, rel_hum_std_dev),
        fit_uncertainty ?? 0,
      ),
    ),
  ]);
}

/**
 * Wind chill in degF with an uncertainty. Rows: value, std_dev.
 * @customfunction WIND_CHILL_F_U
 * @param t_f Air temperature in degF.
 * @param v_mph Wind speed in miles per hour.
 * @param t_f_std_dev Standard deviation of t_f, same unit; empty means exact.
 * @param v_mph_std_dev Standard deviation of v_mph, same unit; empty means exact.
 * @param fit_uncertainty Standard deviation of the fit of the formula, same unit as the result; empty means 0.
 * @returns One row: value, std_dev.
 */
export function wind_chill_f_u(
  t_f: number,
  v_mph: number,
  t_f_std_dev?: number | null,
  v_mph_std_dev?: number | null,
  fit_uncertainty?: number | null,
): number[][] {
  return call(() => [
    rowOf(
      engine().uncertain.wind_chill_f_u(
        measured(t_f, t_f_std_dev),
        measured(v_mph, v_mph_std_dev),
        fit_uncertainty ?? 0,
      ),
    ),
  ]);
}

/**
 * Wind chill in degC with an uncertainty. Rows: value, std_dev.
 * @customfunction WIND_CHILL_C_U
 * @param t_c Air temperature in degC.
 * @param v_kmh Wind speed in km/h.
 * @param t_c_std_dev Standard deviation of t_c, same unit; empty means exact.
 * @param v_kmh_std_dev Standard deviation of v_kmh, same unit; empty means exact.
 * @param fit_uncertainty Standard deviation of the fit of the formula, same unit as the result; empty means 0.
 * @returns One row: value, std_dev.
 */
export function wind_chill_c_u(
  t_c: number,
  v_kmh: number,
  t_c_std_dev?: number | null,
  v_kmh_std_dev?: number | null,
  fit_uncertainty?: number | null,
): number[][] {
  return call(() => [
    rowOf(
      engine().uncertain.wind_chill_c_u(
        measured(t_c, t_c_std_dev),
        measured(v_kmh, v_kmh_std_dev),
        fit_uncertainty ?? 0,
      ),
    ),
  ]);
}

/**
 * Humidex with an uncertainty. Rows: value, std_dev.
 * @customfunction HUMIDEX_U
 * @param t_c Air temperature in degC.
 * @param dew_point_c Dew point in degC.
 * @param t_c_std_dev Standard deviation of t_c, same unit; empty means exact.
 * @param dew_point_c_std_dev Standard deviation of dew_point_c, same unit; empty means exact.
 * @param fit_uncertainty Standard deviation of the fit of the formula, same unit as the result; empty means 0.
 * @returns One row: value, std_dev.
 */
export function humidex_u(
  t_c: number,
  dew_point_c: number,
  t_c_std_dev?: number | null,
  dew_point_c_std_dev?: number | null,
  fit_uncertainty?: number | null,
): number[][] {
  return call(() => [
    rowOf(
      engine().uncertain.humidex_u(
        measured(t_c, t_c_std_dev),
        measured(dew_point_c, dew_point_c_std_dev),
        fit_uncertainty ?? 0,
      ),
    ),
  ]);
}

/**
 * Humidex from relative humidity with an uncertainty. Rows: value, std_dev.
 * @customfunction HUMIDEX_FROM_RH_U
 * @param t_c Air temperature in degC.
 * @param rel_hum Relative humidity fraction, 0 to 1.
 * @param t_c_std_dev Standard deviation of t_c, same unit; empty means exact.
 * @param rel_hum_std_dev Standard deviation of rel_hum, same unit; empty means exact.
 * @param fit_uncertainty Standard deviation of the fit of the formula, same unit as the result; empty means 0.
 * @returns One row: value, std_dev.
 */
export function humidex_from_rh_u(
  t_c: number,
  rel_hum: number,
  t_c_std_dev?: number | null,
  rel_hum_std_dev?: number | null,
  fit_uncertainty?: number | null,
): number[][] {
  return call(() => [
    rowOf(
      engine().uncertain.humidex_from_rh_u(
        measured(t_c, t_c_std_dev),
        measured(rel_hum, rel_hum_std_dev),
        fit_uncertainty ?? 0,
      ),
    ),
  ]);
}

/**
 * Mixes two moist-air streams with an uncertainty, in SI units. Rows, one for each output: dry_air_flow, t_dry_bulb, hum_ratio, enthalpy, rel_hum, fog; each row is value, std_dev.
 * @customfunction MIX_STREAMS_U
 * @param m1 Dry-air mass flow of stream 1, in kg/s.
 * @param t1 Dry-bulb temperature of stream 1, in degC.
 * @param w1 Humidity ratio of stream 1, in kg/kg.
 * @param m2 Dry-air mass flow of stream 2, in kg/s.
 * @param t2 Dry-bulb temperature of stream 2, in degC.
 * @param w2 Humidity ratio of stream 2, in kg/kg.
 * @param pressure Total pressure in Pa, above 0.
 * @param m1_std_dev Standard deviation of m1, same unit; empty means exact.
 * @param t1_std_dev Standard deviation of t1, same unit; empty means exact.
 * @param w1_std_dev Standard deviation of w1, same unit; empty means exact.
 * @param m2_std_dev Standard deviation of m2, same unit; empty means exact.
 * @param t2_std_dev Standard deviation of t2, same unit; empty means exact.
 * @param w2_std_dev Standard deviation of w2, same unit; empty means exact.
 * @returns One row for each output, in the order above: value, std_dev.
 */
export function mix_streams_u(
  m1: number,
  t1: number,
  w1: number,
  m2: number,
  t2: number,
  w2: number,
  pressure: number,
  m1_std_dev?: number | null,
  t1_std_dev?: number | null,
  w1_std_dev?: number | null,
  m2_std_dev?: number | null,
  t2_std_dev?: number | null,
  w2_std_dev?: number | null,
): number[][] {
  return call(() => {
    const r = engine().uncertain.mix_streams_u(
      measured(m1, m1_std_dev),
      measured(t1, t1_std_dev),
      measured(w1, w1_std_dev),
      measured(m2, m2_std_dev),
      measured(t2, t2_std_dev),
      measured(w2, w2_std_dev),
      pressure,
    );
    return [
      rowOf(r.dry_air_flow),
      rowOf(r.t_dry_bulb),
      rowOf(r.hum_ratio),
      rowOf(r.enthalpy),
      rowOf(r.rel_hum),
      rowOf(r.fog),
    ];
  });
}

/**
 * Cooling coil loads with an uncertainty, in SI units. Rows, one for each output: condensate_flow, total, sensible, latent, sensible_heat_ratio; each row is value, std_dev.
 * @customfunction COIL_LOADS_U
 * @param m Dry-air mass flow, in kg/s.
 * @param t_in Inlet dry-bulb temperature, in degC.
 * @param w_in Inlet humidity ratio, in kg/kg.
 * @param t_out Outlet dry-bulb temperature, in degC.
 * @param w_out Outlet humidity ratio, in kg/kg.
 * @param t_condensate Condensate temperature, in degC.
 * @param m_std_dev Standard deviation of m, same unit; empty means exact.
 * @param t_in_std_dev Standard deviation of t_in, same unit; empty means exact.
 * @param w_in_std_dev Standard deviation of w_in, same unit; empty means exact.
 * @param t_out_std_dev Standard deviation of t_out, same unit; empty means exact.
 * @param w_out_std_dev Standard deviation of w_out, same unit; empty means exact.
 * @param t_condensate_std_dev Standard deviation of t_condensate, same unit; empty means exact.
 * @returns One row for each output, in the order above: value, std_dev.
 */
export function coil_loads_u(
  m: number,
  t_in: number,
  w_in: number,
  t_out: number,
  w_out: number,
  t_condensate: number,
  m_std_dev?: number | null,
  t_in_std_dev?: number | null,
  w_in_std_dev?: number | null,
  t_out_std_dev?: number | null,
  w_out_std_dev?: number | null,
  t_condensate_std_dev?: number | null,
): number[][] {
  return call(() => {
    const r = engine().uncertain.coil_loads_u(
      measured(m, m_std_dev),
      measured(t_in, t_in_std_dev),
      measured(w_in, w_in_std_dev),
      measured(t_out, t_out_std_dev),
      measured(w_out, w_out_std_dev),
      measured(t_condensate, t_condensate_std_dev),
    );
    return [
      rowOf(r.condensate_flow),
      rowOf(r.total),
      rowOf(r.sensible),
      rowOf(r.latent),
      rowOf(r.sensible_heat_ratio),
    ];
  });
}
