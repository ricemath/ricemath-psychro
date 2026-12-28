// DO NOT EDIT. Written by tools/gen_kotlin.py from the Java class Comfort.
@file:JvmName("ComfortFunctions")

package com.ricemath.psychro.kotlin

import com.ricemath.psychro.Comfort as JComfort
import com.ricemath.psychro.BulkStatistics as JBulkStatistics

/**
 * T_f in degF, rel_hum a fraction; result degF.
 *
 * C function:
 * - `rm_psychro_heat_index_f`
 *
 * @param tF input t_f
 * @param relHum input rel_hum
 * @return the result
 * @throws PsychroException when the C library rejects an input
 */
fun heatIndexF(tF: Double, relHum: Double): Double =
    JComfort.heatIndexF(tF, relHum)

/**
 * T_c in degC, rel_hum a fraction; result degC.
 *
 * C function:
 * - `rm_psychro_heat_index_c`
 *
 * @param tC input t_c
 * @param relHum input rel_hum
 * @return the result
 * @throws PsychroException when the C library rejects an input
 */
fun heatIndexC(tC: Double, relHum: Double): Double =
    JComfort.heatIndexC(tC, relHum)

/**
 * As heat_index_f; the air temperature outside the fit.
 *
 * C function:
 * - `rm_psychro_heat_index_f_or_air`
 *
 * @param tF input t_f
 * @param relHum input rel_hum
 * @return the result
 * @throws PsychroException when the C library rejects an input
 */
fun heatIndexFOrAir(tF: Double, relHum: Double): Double =
    JComfort.heatIndexFOrAir(tF, relHum)

/**
 * As heat_index_c; the air temperature outside the fit.
 *
 * C function:
 * - `rm_psychro_heat_index_c_or_air`
 *
 * @param tC input t_c
 * @param relHum input rel_hum
 * @return the result
 * @throws PsychroException when the C library rejects an input
 */
fun heatIndexCOrAir(tC: Double, relHum: Double): Double =
    JComfort.heatIndexCOrAir(tC, relHum)

/**
 * T_f in degF, v_mph in mph; result degF.
 *
 * C function:
 * - `rm_psychro_wind_chill_f`
 *
 * @param tF input t_f
 * @param vMph input v_mph
 * @return the result
 * @throws PsychroException when the C library rejects an input
 */
fun windChillF(tF: Double, vMph: Double): Double =
    JComfort.windChillF(tF, vMph)

/**
 * T_c in degC, v_kmh in km/h; result degC.
 *
 * C function:
 * - `rm_psychro_wind_chill_c`
 *
 * @param tC input t_c
 * @param vKmh input v_kmh
 * @return the result
 * @throws PsychroException when the C library rejects an input
 */
fun windChillC(tC: Double, vKmh: Double): Double =
    JComfort.windChillC(tC, vKmh)

/**
 * As wind_chill_f; the air temperature outside the range.
 *
 * C function:
 * - `rm_psychro_wind_chill_f_or_air`
 *
 * @param tF input t_f
 * @param vMph input v_mph
 * @return the result
 * @throws PsychroException when the C library rejects an input
 */
fun windChillFOrAir(tF: Double, vMph: Double): Double =
    JComfort.windChillFOrAir(tF, vMph)

/**
 * As wind_chill_c; the air temperature outside the range.
 *
 * C function:
 * - `rm_psychro_wind_chill_c_or_air`
 *
 * @param tC input t_c
 * @param vKmh input v_kmh
 * @return the result
 * @throws PsychroException when the C library rejects an input
 */
fun windChillCOrAir(tC: Double, vKmh: Double): Double =
    JComfort.windChillCOrAir(tC, vKmh)

/**
 * T_c and dew_point_c in degC; result humidex number.
 *
 * C function:
 * - `rm_psychro_humidex`
 *
 * @param tC input t_c
 * @param dewPointC input dew_point_c
 * @return the result
 * @throws PsychroException when the C library rejects an input
 */
fun humidex(tC: Double, dewPointC: Double): Double =
    JComfort.humidex(tC, dewPointC)

/**
 * T_c in degC, rel_hum a fraction; result humidex number.
 *
 * C function:
 * - `rm_psychro_humidex_from_rh`
 *
 * @param tC input t_c
 * @param relHum input rel_hum
 * @return the result
 * @throws PsychroException when the C library rejects an input
 */
fun humidexFromRh(tC: Double, relHum: Double): Double =
    JComfort.humidexFromRh(tC, relHum)

/**
 * 1 inside the fitted range (t_f degF), else 0; NaN gives 0.
 *
 * C function:
 * - `rm_psychro_heat_index_in_fitted_range`
 *
 * @param tF input t_f
 * @param relHum input rel_hum
 * @return the result
 * @throws PsychroException when the C library rejects an input
 */
fun heatIndexInFittedRange(tF: Double, relHum: Double): Int =
    JComfort.heatIndexInFittedRange(tF, relHum)

/**
 * Humidex band code 0 to 4.
 *
 * C function:
 * - `rm_psychro_humidex_band`
 *
 * @param h input h
 * @return the result
 * @throws PsychroException when the C library rejects an input
 */
fun humidexBand(h: Double): Int =
    JComfort.humidexBand(h)

/**
 * T_f in degF, rel_hum a fraction; result degF.
 *
 * C function:
 * - `rm_psychro_heat_index_f_f32`
 *
 * @param tF input t_f
 * @param relHum input rel_hum
 * @return the result
 * @throws PsychroException when the C library rejects an input
 */
fun heatIndexFF32(tF: Float, relHum: Float): Float =
    JComfort.heatIndexFF32(tF, relHum)

/**
 * T_c in degC, rel_hum a fraction; result degC.
 *
 * C function:
 * - `rm_psychro_heat_index_c_f32`
 *
 * @param tC input t_c
 * @param relHum input rel_hum
 * @return the result
 * @throws PsychroException when the C library rejects an input
 */
fun heatIndexCF32(tC: Float, relHum: Float): Float =
    JComfort.heatIndexCF32(tC, relHum)

/**
 * As heat_index_f; the air temperature outside the fit.
 *
 * C function:
 * - `rm_psychro_heat_index_f_or_air_f32`
 *
 * @param tF input t_f
 * @param relHum input rel_hum
 * @return the result
 * @throws PsychroException when the C library rejects an input
 */
fun heatIndexFOrAirF32(tF: Float, relHum: Float): Float =
    JComfort.heatIndexFOrAirF32(tF, relHum)

/**
 * As heat_index_c; the air temperature outside the fit.
 *
 * C function:
 * - `rm_psychro_heat_index_c_or_air_f32`
 *
 * @param tC input t_c
 * @param relHum input rel_hum
 * @return the result
 * @throws PsychroException when the C library rejects an input
 */
fun heatIndexCOrAirF32(tC: Float, relHum: Float): Float =
    JComfort.heatIndexCOrAirF32(tC, relHum)

/**
 * T_f in degF, v_mph in mph; result degF.
 *
 * C function:
 * - `rm_psychro_wind_chill_f_f32`
 *
 * @param tF input t_f
 * @param vMph input v_mph
 * @return the result
 * @throws PsychroException when the C library rejects an input
 */
fun windChillFF32(tF: Float, vMph: Float): Float =
    JComfort.windChillFF32(tF, vMph)

/**
 * T_c in degC, v_kmh in km/h; result degC.
 *
 * C function:
 * - `rm_psychro_wind_chill_c_f32`
 *
 * @param tC input t_c
 * @param vKmh input v_kmh
 * @return the result
 * @throws PsychroException when the C library rejects an input
 */
fun windChillCF32(tC: Float, vKmh: Float): Float =
    JComfort.windChillCF32(tC, vKmh)

/**
 * As wind_chill_f; the air temperature outside the range.
 *
 * C function:
 * - `rm_psychro_wind_chill_f_or_air_f32`
 *
 * @param tF input t_f
 * @param vMph input v_mph
 * @return the result
 * @throws PsychroException when the C library rejects an input
 */
fun windChillFOrAirF32(tF: Float, vMph: Float): Float =
    JComfort.windChillFOrAirF32(tF, vMph)

/**
 * As wind_chill_c; the air temperature outside the range.
 *
 * C function:
 * - `rm_psychro_wind_chill_c_or_air_f32`
 *
 * @param tC input t_c
 * @param vKmh input v_kmh
 * @return the result
 * @throws PsychroException when the C library rejects an input
 */
fun windChillCOrAirF32(tC: Float, vKmh: Float): Float =
    JComfort.windChillCOrAirF32(tC, vKmh)

/**
 * T_c and dew_point_c in degC; result humidex number.
 *
 * C function:
 * - `rm_psychro_humidex_f32`
 *
 * @param tC input t_c
 * @param dewPointC input dew_point_c
 * @return the result
 * @throws PsychroException when the C library rejects an input
 */
fun humidexF32(tC: Float, dewPointC: Float): Float =
    JComfort.humidexF32(tC, dewPointC)

/**
 * T_c in degC, rel_hum a fraction; result humidex number.
 *
 * C function:
 * - `rm_psychro_humidex_from_rh_f32`
 *
 * @param tC input t_c
 * @param relHum input rel_hum
 * @return the result
 * @throws PsychroException when the C library rejects an input
 */
fun humidexFromRhF32(tC: Float, relHum: Float): Float =
    JComfort.humidexFromRhF32(tC, relHum)

/**
 * 1 inside the fitted range (t_f degF), else 0; NaN gives 0.
 *
 * C function:
 * - `rm_psychro_heat_index_in_fitted_range_f32`
 *
 * @param tF input t_f
 * @param relHum input rel_hum
 * @return the result
 * @throws PsychroException when the C library rejects an input
 */
fun heatIndexInFittedRangeF32(tF: Float, relHum: Float): Int =
    JComfort.heatIndexInFittedRangeF32(tF, relHum)

/**
 * Humidex band code 0 to 4.
 *
 * C function:
 * - `rm_psychro_humidex_band_f32`
 *
 * @param h input h
 * @return the result
 * @throws PsychroException when the C library rejects an input
 */
fun humidexBandF32(h: Float): Int =
    JComfort.humidexBandF32(h)

/**
 * Mix two streams; flows per dry air.
 *
 * C function:
 * - `rm_psychro_mix_streams_si`
 *
 * @param m1 input m1
 * @param t1 input t1
 * @param w1 input w1
 * @param m2 input m2
 * @param t2 input t2
 * @param w2 input w2
 * @param pressure input pressure
 * @return the result
 * @throws PsychroException when the C library rejects an input
 */
fun mixStreamsSi(
    m1: Double,
    t1: Double,
    w1: Double,
    m2: Double,
    t2: Double,
    w2: Double,
    pressure: Double,
): JComfort.MixResult =
    JComfort.mixStreamsSi(m1, t1, w1, m2, t2, w2, pressure)

/**
 * Fraction of stream 1 for a target temperature.
 *
 * C function:
 * - `rm_psychro_mix_fraction_for_temperature_si`
 *
 * @param t1 input t1
 * @param w1 input w1
 * @param t2 input t2
 * @param w2 input w2
 * @param tTarget input t_target
 * @param pressure input pressure
 * @return the result
 * @throws PsychroException when the C library rejects an input
 */
fun mixFractionForTemperatureSi(
    t1: Double,
    w1: Double,
    t2: Double,
    w2: Double,
    tTarget: Double,
    pressure: Double,
): Double =
    JComfort.mixFractionForTemperatureSi(t1, w1, t2, w2, tTarget, pressure)

/**
 * Fraction of stream 1 for a target humidity ratio.
 *
 * C function:
 * - `rm_psychro_mix_fraction_for_humidity_si`
 *
 * @param w1 input w1
 * @param w2 input w2
 * @param wTarget input w_target
 * @return the result
 * @throws PsychroException when the C library rejects an input
 */
fun mixFractionForHumiditySi(w1: Double, w2: Double, wTarget: Double): Double =
    JComfort.mixFractionForHumiditySi(w1, w2, wTarget)

/**
 * Sensible heat of a stream with no condensate.
 *
 * C function:
 * - `rm_psychro_sensible_heat_si`
 *
 * @param m input m
 * @param tIn input t_in
 * @param tOut input t_out
 * @param w input w
 * @param pressure input pressure
 * @return the result
 * @throws PsychroException when the C library rejects an input
 */
fun sensibleHeatSi(
    m: Double,
    tIn: Double,
    tOut: Double,
    w: Double,
    pressure: Double,
): Double =
    JComfort.sensibleHeatSi(m, tIn, tOut, w, pressure)

/**
 * Loads of a cooling and dehumidifying coil.
 *
 * C function:
 * - `rm_psychro_coil_loads_si`
 *
 * @param m input m
 * @param tIn input t_in
 * @param wIn input w_in
 * @param tOut input t_out
 * @param wOut input w_out
 * @param tCondensate input t_condensate
 * @return the result
 * @throws PsychroException when the C library rejects an input
 */
fun coilLoadsSi(
    m: Double,
    tIn: Double,
    wIn: Double,
    tOut: Double,
    wOut: Double,
    tCondensate: Double,
): JComfort.CoilLoads =
    JComfort.coilLoadsSi(m, tIn, wIn, tOut, wOut, tCondensate)

/**
 * Add steam to a stream.
 *
 * C function:
 * - `rm_psychro_humidify_steam_si`
 *
 * @param m input m
 * @param tIn input t_in
 * @param wIn input w_in
 * @param steamFlow input steam_flow
 * @param steamEnthalpy input steam_enthalpy
 * @param pressure input pressure
 * @return the result
 * @throws PsychroException when the C library rejects an input
 */
fun humidifySteamSi(
    m: Double,
    tIn: Double,
    wIn: Double,
    steamFlow: Double,
    steamEnthalpy: Double,
    pressure: Double,
): JComfort.ProcessState =
    JComfort.humidifySteamSi(m, tIn, wIn, steamFlow, steamEnthalpy, pressure)

/**
 * Spray or pad humidifier.
 *
 * C function:
 * - `rm_psychro_humidify_adiabatic_si`
 *
 * @param tIn input t_in
 * @param wIn input w_in
 * @param effectiveness input effectiveness
 * @param pressure input pressure
 * @return the result
 * @throws PsychroException when the C library rejects an input
 */
fun humidifyAdiabaticSi(
    tIn: Double,
    wIn: Double,
    effectiveness: Double,
    pressure: Double,
): JComfort.ProcessState =
    JComfort.humidifyAdiabaticSi(tIn, wIn, effectiveness, pressure)

/**
 * Coil with a bypass factor.
 *
 * C function:
 * - `rm_psychro_coil_bypass_si`
 *
 * @param tIn input t_in
 * @param wIn input w_in
 * @param tApparatusDewPoint input t_apparatus_dew_point
 * @param bypassFactor input bypass_factor
 * @param pressure input pressure
 * @return the result
 * @throws PsychroException when the C library rejects an input
 */
fun coilBypassSi(
    tIn: Double,
    wIn: Double,
    tApparatusDewPoint: Double,
    bypassFactor: Double,
    pressure: Double,
): JComfort.ProcessState =
    JComfort.coilBypassSi(tIn, wIn, tApparatusDewPoint, bypassFactor, pressure)

/**
 * Bypass factor from enthalpies.
 *
 * C function:
 * - `rm_psychro_bypass_factor_of_si`
 *
 * @param hIn input h_in
 * @param hOut input h_out
 * @param hAdp input h_adp
 * @return the result
 * @throws PsychroException when the C library rejects an input
 */
fun bypassFactorOfSi(hIn: Double, hOut: Double, hAdp: Double): Double =
    JComfort.bypassFactorOfSi(hIn, hOut, hAdp)

/**
 * Dry-air mass flow from a volume flow.
 *
 * C function:
 * - `rm_psychro_dry_air_mass_flow_si`
 *
 * @param volumeFlow input volume_flow
 * @param t input t
 * @param w input w
 * @param pressure input pressure
 * @return the result
 * @throws PsychroException when the C library rejects an input
 */
fun dryAirMassFlowSi(volumeFlow: Double, t: Double, w: Double, pressure: Double): Double =
    JComfort.dryAirMassFlowSi(volumeFlow, t, w, pressure)

/**
 * Mix two streams; flows per dry air.
 *
 * C function:
 * - `rm_psychro_mix_streams_ip`
 *
 * @param m1 input m1
 * @param t1 input t1
 * @param w1 input w1
 * @param m2 input m2
 * @param t2 input t2
 * @param w2 input w2
 * @param pressure input pressure
 * @return the result
 * @throws PsychroException when the C library rejects an input
 */
fun mixStreamsIp(
    m1: Double,
    t1: Double,
    w1: Double,
    m2: Double,
    t2: Double,
    w2: Double,
    pressure: Double,
): JComfort.MixResult =
    JComfort.mixStreamsIp(m1, t1, w1, m2, t2, w2, pressure)

/**
 * Fraction of stream 1 for a target temperature.
 *
 * C function:
 * - `rm_psychro_mix_fraction_for_temperature_ip`
 *
 * @param t1 input t1
 * @param w1 input w1
 * @param t2 input t2
 * @param w2 input w2
 * @param tTarget input t_target
 * @param pressure input pressure
 * @return the result
 * @throws PsychroException when the C library rejects an input
 */
fun mixFractionForTemperatureIp(
    t1: Double,
    w1: Double,
    t2: Double,
    w2: Double,
    tTarget: Double,
    pressure: Double,
): Double =
    JComfort.mixFractionForTemperatureIp(t1, w1, t2, w2, tTarget, pressure)

/**
 * Fraction of stream 1 for a target humidity ratio.
 *
 * C function:
 * - `rm_psychro_mix_fraction_for_humidity_ip`
 *
 * @param w1 input w1
 * @param w2 input w2
 * @param wTarget input w_target
 * @return the result
 * @throws PsychroException when the C library rejects an input
 */
fun mixFractionForHumidityIp(w1: Double, w2: Double, wTarget: Double): Double =
    JComfort.mixFractionForHumidityIp(w1, w2, wTarget)

/**
 * Sensible heat of a stream with no condensate.
 *
 * C function:
 * - `rm_psychro_sensible_heat_ip`
 *
 * @param m input m
 * @param tIn input t_in
 * @param tOut input t_out
 * @param w input w
 * @param pressure input pressure
 * @return the result
 * @throws PsychroException when the C library rejects an input
 */
fun sensibleHeatIp(
    m: Double,
    tIn: Double,
    tOut: Double,
    w: Double,
    pressure: Double,
): Double =
    JComfort.sensibleHeatIp(m, tIn, tOut, w, pressure)

/**
 * Loads of a cooling and dehumidifying coil.
 *
 * C function:
 * - `rm_psychro_coil_loads_ip`
 *
 * @param m input m
 * @param tIn input t_in
 * @param wIn input w_in
 * @param tOut input t_out
 * @param wOut input w_out
 * @param tCondensate input t_condensate
 * @return the result
 * @throws PsychroException when the C library rejects an input
 */
fun coilLoadsIp(
    m: Double,
    tIn: Double,
    wIn: Double,
    tOut: Double,
    wOut: Double,
    tCondensate: Double,
): JComfort.CoilLoads =
    JComfort.coilLoadsIp(m, tIn, wIn, tOut, wOut, tCondensate)

/**
 * Add steam to a stream.
 *
 * C function:
 * - `rm_psychro_humidify_steam_ip`
 *
 * @param m input m
 * @param tIn input t_in
 * @param wIn input w_in
 * @param steamFlow input steam_flow
 * @param steamEnthalpy input steam_enthalpy
 * @param pressure input pressure
 * @return the result
 * @throws PsychroException when the C library rejects an input
 */
fun humidifySteamIp(
    m: Double,
    tIn: Double,
    wIn: Double,
    steamFlow: Double,
    steamEnthalpy: Double,
    pressure: Double,
): JComfort.ProcessState =
    JComfort.humidifySteamIp(m, tIn, wIn, steamFlow, steamEnthalpy, pressure)

/**
 * Spray or pad humidifier.
 *
 * C function:
 * - `rm_psychro_humidify_adiabatic_ip`
 *
 * @param tIn input t_in
 * @param wIn input w_in
 * @param effectiveness input effectiveness
 * @param pressure input pressure
 * @return the result
 * @throws PsychroException when the C library rejects an input
 */
fun humidifyAdiabaticIp(
    tIn: Double,
    wIn: Double,
    effectiveness: Double,
    pressure: Double,
): JComfort.ProcessState =
    JComfort.humidifyAdiabaticIp(tIn, wIn, effectiveness, pressure)

/**
 * Coil with a bypass factor.
 *
 * C function:
 * - `rm_psychro_coil_bypass_ip`
 *
 * @param tIn input t_in
 * @param wIn input w_in
 * @param tApparatusDewPoint input t_apparatus_dew_point
 * @param bypassFactor input bypass_factor
 * @param pressure input pressure
 * @return the result
 * @throws PsychroException when the C library rejects an input
 */
fun coilBypassIp(
    tIn: Double,
    wIn: Double,
    tApparatusDewPoint: Double,
    bypassFactor: Double,
    pressure: Double,
): JComfort.ProcessState =
    JComfort.coilBypassIp(tIn, wIn, tApparatusDewPoint, bypassFactor, pressure)

/**
 * Bypass factor from enthalpies.
 *
 * C function:
 * - `rm_psychro_bypass_factor_of_ip`
 *
 * @param hIn input h_in
 * @param hOut input h_out
 * @param hAdp input h_adp
 * @return the result
 * @throws PsychroException when the C library rejects an input
 */
fun bypassFactorOfIp(hIn: Double, hOut: Double, hAdp: Double): Double =
    JComfort.bypassFactorOfIp(hIn, hOut, hAdp)

/**
 * Dry-air mass flow from a volume flow.
 *
 * C function:
 * - `rm_psychro_dry_air_mass_flow_ip`
 *
 * @param volumeFlow input volume_flow
 * @param t input t
 * @param w input w
 * @param pressure input pressure
 * @return the result
 * @throws PsychroException when the C library rejects an input
 */
fun dryAirMassFlowIp(volumeFlow: Double, t: Double, w: Double, pressure: Double): Double =
    JComfort.dryAirMassFlowIp(volumeFlow, t, w, pressure)
