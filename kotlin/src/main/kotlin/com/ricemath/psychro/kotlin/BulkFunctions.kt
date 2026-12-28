// DO NOT EDIT. Written by tools/gen_kotlin.py from the Java class BulkStatistics.
@file:JvmName("BulkFunctions")

package com.ricemath.psychro.kotlin

import com.ricemath.psychro.BulkStatistics as JBulkStatistics

/**
 * Calculate a column without statistics.
 *
 * C function:
 * - `rm_psychro_moist_air_enthalpy_si_batch_stats`
 * - `rm_psychro_moist_air_enthalpy_ip_batch_stats`
 * - `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_batch_stats`
 * - `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_batch_stats`
 * - `rm_psychro_moist_air_volume_si_batch_stats`
 * - `rm_psychro_moist_air_volume_ip_batch_stats`
 * - `rm_psychro_moist_air_density_si_batch_stats`
 * - `rm_psychro_moist_air_density_ip_batch_stats`
 * - `rm_psychro_dry_air_density_si_batch_stats`
 * - `rm_psychro_dry_air_density_ip_batch_stats`
 * - `rm_psychro_hum_ratio_from_vap_pres_si_batch_stats`
 * - `rm_psychro_hum_ratio_from_vap_pres_ip_batch_stats`
 *
 * @param name one of the six bulk function names
 * @param unit si or ip
 * @param inputs input columns in C declaration order
 * @return named result
 */
fun bulk(name: String, unit: String, inputs: Array<DoubleArray>): JBulkStatistics.Result =
    JBulkStatistics.bulk(name, unit, inputs)

/**
 * Calculate a column and update statistics. Calculations happen in C.
 *
 * C function:
 * - `rm_psychro_moist_air_enthalpy_si_batch_stats`
 * - `rm_psychro_moist_air_enthalpy_ip_batch_stats`
 * - `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_batch_stats`
 * - `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_batch_stats`
 * - `rm_psychro_moist_air_volume_si_batch_stats`
 * - `rm_psychro_moist_air_volume_ip_batch_stats`
 * - `rm_psychro_moist_air_density_si_batch_stats`
 * - `rm_psychro_moist_air_density_ip_batch_stats`
 * - `rm_psychro_dry_air_density_si_batch_stats`
 * - `rm_psychro_dry_air_density_ip_batch_stats`
 * - `rm_psychro_hum_ratio_from_vap_pres_si_batch_stats`
 * - `rm_psychro_hum_ratio_from_vap_pres_ip_batch_stats`
 *
 * @param name one of the six bulk function names
 * @param unit si or ip
 * @param inputs input columns
 * @param stats statistics, or null
 * @param firstRow absolute first row
 * @param values store the result column
 * @return named result with the C status code
 */
fun bulkWithStatistics(
    name: String,
    unit: String,
    inputs: Array<DoubleArray>,
    stats: BulkStatistics? = null,
    firstRow: Long = 0L,
    values: Boolean = true,
): JBulkStatistics.Result =
    JBulkStatistics.bulkWithStatistics(name, unit, inputs, stats, firstRow, values)
