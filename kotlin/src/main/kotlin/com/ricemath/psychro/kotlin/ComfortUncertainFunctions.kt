// DO NOT EDIT. Written by tools/gen_kotlin.py from the Java class ComfortUncertain.
@file:JvmName("ComfortUncertainFunctions")

package com.ricemath.psychro.kotlin

import com.ricemath.psychro.ComfortUncertain as JComfortUncertain
import com.ricemath.psychro.BulkStatistics as JBulkStatistics

/**
 * heat_index_f with a standard deviation for each input.
 *
 * C function:
 * - `rm_psychro_heat_index_f_u`
 *
 * @param tF input t_f
 * @param relHum input rel_hum
 * @param fitUncertainty fit uncertainty, in the unit of the result
 * @return the value, the standard deviation and the note
 * @throws PsychroException when the C library rejects an input or a standard deviation
 */
fun heatIndexFU(
    tF: Measured,
    relHum: Measured,
    fitUncertainty: Double = 0.0,
): JComfortUncertain.Out =
    JComfortUncertain.heatIndexFU(tF, relHum, fitUncertainty)

/**
 * Single precision form of heat_index_f_u; the result has float precision.
 *
 * C function:
 * - `rm_psychro_heat_index_f_u_f32`
 *
 * @param tF input t_f, value and standard deviation
 * @param relHum input rel_hum, value and standard deviation
 * @param fitUncertainty fit uncertainty, in the unit of the result
 * @return the value, the standard deviation and the note
 * @throws PsychroException when the C library rejects an input or a standard deviation
 */
fun heatIndexFUF32(
    tF: FloatArray,
    relHum: FloatArray,
    fitUncertainty: Double = 0.0,
): JComfortUncertain.Out =
    JComfortUncertain.heatIndexFUF32(tF, relHum, fitUncertainty)

/**
 * heat_index_c with a standard deviation for each input.
 *
 * C function:
 * - `rm_psychro_heat_index_c_u`
 *
 * @param tC input t_c
 * @param relHum input rel_hum
 * @param fitUncertainty fit uncertainty, in the unit of the result
 * @return the value, the standard deviation and the note
 * @throws PsychroException when the C library rejects an input or a standard deviation
 */
fun heatIndexCU(
    tC: Measured,
    relHum: Measured,
    fitUncertainty: Double = 0.0,
): JComfortUncertain.Out =
    JComfortUncertain.heatIndexCU(tC, relHum, fitUncertainty)

/**
 * Single precision form of heat_index_c_u; the result has float precision.
 *
 * C function:
 * - `rm_psychro_heat_index_c_u_f32`
 *
 * @param tC input t_c, value and standard deviation
 * @param relHum input rel_hum, value and standard deviation
 * @param fitUncertainty fit uncertainty, in the unit of the result
 * @return the value, the standard deviation and the note
 * @throws PsychroException when the C library rejects an input or a standard deviation
 */
fun heatIndexCUF32(
    tC: FloatArray,
    relHum: FloatArray,
    fitUncertainty: Double = 0.0,
): JComfortUncertain.Out =
    JComfortUncertain.heatIndexCUF32(tC, relHum, fitUncertainty)

/**
 * wind_chill_f with a standard deviation for each input.
 *
 * C function:
 * - `rm_psychro_wind_chill_f_u`
 *
 * @param tF input t_f
 * @param vMph input v_mph
 * @param fitUncertainty fit uncertainty, in the unit of the result
 * @return the value, the standard deviation and the note
 * @throws PsychroException when the C library rejects an input or a standard deviation
 */
fun windChillFU(
    tF: Measured,
    vMph: Measured,
    fitUncertainty: Double = 0.0,
): JComfortUncertain.Out =
    JComfortUncertain.windChillFU(tF, vMph, fitUncertainty)

/**
 * Single precision form of wind_chill_f_u; the result has float precision.
 *
 * C function:
 * - `rm_psychro_wind_chill_f_u_f32`
 *
 * @param tF input t_f, value and standard deviation
 * @param vMph input v_mph, value and standard deviation
 * @param fitUncertainty fit uncertainty, in the unit of the result
 * @return the value, the standard deviation and the note
 * @throws PsychroException when the C library rejects an input or a standard deviation
 */
fun windChillFUF32(
    tF: FloatArray,
    vMph: FloatArray,
    fitUncertainty: Double = 0.0,
): JComfortUncertain.Out =
    JComfortUncertain.windChillFUF32(tF, vMph, fitUncertainty)

/**
 * wind_chill_c with a standard deviation for each input.
 *
 * C function:
 * - `rm_psychro_wind_chill_c_u`
 *
 * @param tC input t_c
 * @param vKmh input v_kmh
 * @param fitUncertainty fit uncertainty, in the unit of the result
 * @return the value, the standard deviation and the note
 * @throws PsychroException when the C library rejects an input or a standard deviation
 */
fun windChillCU(
    tC: Measured,
    vKmh: Measured,
    fitUncertainty: Double = 0.0,
): JComfortUncertain.Out =
    JComfortUncertain.windChillCU(tC, vKmh, fitUncertainty)

/**
 * Single precision form of wind_chill_c_u; the result has float precision.
 *
 * C function:
 * - `rm_psychro_wind_chill_c_u_f32`
 *
 * @param tC input t_c, value and standard deviation
 * @param vKmh input v_kmh, value and standard deviation
 * @param fitUncertainty fit uncertainty, in the unit of the result
 * @return the value, the standard deviation and the note
 * @throws PsychroException when the C library rejects an input or a standard deviation
 */
fun windChillCUF32(
    tC: FloatArray,
    vKmh: FloatArray,
    fitUncertainty: Double = 0.0,
): JComfortUncertain.Out =
    JComfortUncertain.windChillCUF32(tC, vKmh, fitUncertainty)

/**
 * humidex with a standard deviation for each input.
 *
 * C function:
 * - `rm_psychro_humidex_u`
 *
 * @param tC input t_c
 * @param dewPointC input dew_point_c
 * @param fitUncertainty fit uncertainty, in the unit of the result
 * @return the value, the standard deviation and the note
 * @throws PsychroException when the C library rejects an input or a standard deviation
 */
fun humidexU(
    tC: Measured,
    dewPointC: Measured,
    fitUncertainty: Double = 0.0,
): JComfortUncertain.Out =
    JComfortUncertain.humidexU(tC, dewPointC, fitUncertainty)

/**
 * Single precision form of humidex_u; the result has float precision.
 *
 * C function:
 * - `rm_psychro_humidex_u_f32`
 *
 * @param tC input t_c, value and standard deviation
 * @param dewPointC input dew_point_c, value and standard deviation
 * @param fitUncertainty fit uncertainty, in the unit of the result
 * @return the value, the standard deviation and the note
 * @throws PsychroException when the C library rejects an input or a standard deviation
 */
fun humidexUF32(
    tC: FloatArray,
    dewPointC: FloatArray,
    fitUncertainty: Double = 0.0,
): JComfortUncertain.Out =
    JComfortUncertain.humidexUF32(tC, dewPointC, fitUncertainty)

/**
 * humidex_from_rh with a standard deviation for each input.
 *
 * C function:
 * - `rm_psychro_humidex_from_rh_u`
 *
 * @param tC input t_c
 * @param relHum input rel_hum
 * @param fitUncertainty fit uncertainty, in the unit of the result
 * @return the value, the standard deviation and the note
 * @throws PsychroException when the C library rejects an input or a standard deviation
 */
fun humidexFromRhU(
    tC: Measured,
    relHum: Measured,
    fitUncertainty: Double = 0.0,
): JComfortUncertain.Out =
    JComfortUncertain.humidexFromRhU(tC, relHum, fitUncertainty)

/**
 * Single precision form of humidex_from_rh_u; the result has float precision.
 *
 * C function:
 * - `rm_psychro_humidex_from_rh_u_f32`
 *
 * @param tC input t_c, value and standard deviation
 * @param relHum input rel_hum, value and standard deviation
 * @param fitUncertainty fit uncertainty, in the unit of the result
 * @return the value, the standard deviation and the note
 * @throws PsychroException when the C library rejects an input or a standard deviation
 */
fun humidexFromRhUF32(
    tC: FloatArray,
    relHum: FloatArray,
    fitUncertainty: Double = 0.0,
): JComfortUncertain.Out =
    JComfortUncertain.humidexFromRhUF32(tC, relHum, fitUncertainty)

/**
 * Mixes two streams (SI) with a standard deviation for each output.
 *
 * C function:
 * - `rm_psychro_mix_streams_si_u`
 *
 * @param m1 mass flow of stream 1
 * @param t1 temperature of stream 1
 * @param w1 humidity ratio of stream 1
 * @param m2 mass flow of stream 2
 * @param t2 temperature of stream 2
 * @param w2 humidity ratio of stream 2
 * @param pressure pressure in Pa
 * @return the mixed state
 * @throws PsychroException when the C library rejects an input or a standard deviation
 */
fun mixStreamsU(
    m1: Measured,
    t1: Measured,
    w1: Measured,
    m2: Measured,
    t2: Measured,
    w2: Measured,
    pressure: Double,
): JComfortUncertain.MixResultU =
    JComfortUncertain.mixStreamsU(m1, t1, w1, m2, t2, w2, pressure)

/**
 * Loads of a cooling and dehumidifying coil (SI) with a standard deviation for each output.
 *
 * C function:
 * - `rm_psychro_coil_loads_si_u`
 *
 * @param m dry air mass flow
 * @param tIn inlet temperature
 * @param wIn inlet humidity ratio
 * @param tOut outlet temperature
 * @param wOut outlet humidity ratio
 * @param tCondensate condensate temperature
 * @return the loads
 * @throws PsychroException when the C library rejects an input or a standard deviation
 */
fun coilLoadsU(
    m: Measured,
    tIn: Measured,
    wIn: Measured,
    tOut: Measured,
    wOut: Measured,
    tCondensate: Measured,
): JComfortUncertain.CoilLoadsU =
    JComfortUncertain.coilLoadsU(m, tIn, wIn, tOut, wOut, tCondensate)
