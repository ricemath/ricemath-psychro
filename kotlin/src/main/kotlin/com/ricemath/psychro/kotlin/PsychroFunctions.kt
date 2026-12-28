// DO NOT EDIT. Written by tools/gen_kotlin.py from the Java class Psychro.
@file:JvmName("PsychroFunctions")

package com.ricemath.psychro.kotlin

import com.ricemath.psychro.Psychro as JPsychro
import com.ricemath.psychro.BulkStatistics as JBulkStatistics

/**
 * Returns the version text of the C library.
 *
 * C function:
 * - `rm_psychro_version`
 *
 * @return the version
 */
fun version(): String =
    JPsychro.version()

/**
 * All main properties from dry-bulb temperature, relative humidity and pressure. Precision f64.
 *
 * C function:
 * - `rm_psychro_calc_from_rel_hum_ip`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @param relHum Relative humidity, fraction, in 1
 * @param pressure Total (atmospheric) pressure, in psi
 * @return the properties as a record
 * @throws PsychroException when the C library rejects an input
 */
fun calcFromRelHumIp(
    tDryBulb: Double,
    relHum: Double,
    pressure: Double,
): JPsychro.CalcFromRelHum =
    JPsychro.calcFromRelHumIp(tDryBulb, relHum, pressure)

/**
 * All main properties from dry-bulb temperature, relative humidity and pressure. Precision f32.
 *
 * C function:
 * - `rm_psychro_calc_from_rel_hum_ip_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @param relHum Relative humidity, fraction, in 1
 * @param pressure Total (atmospheric) pressure, in psi
 * @return the properties as a record
 * @throws PsychroException when the C library rejects an input
 */
fun calcFromRelHumIp(
    tDryBulb: Float,
    relHum: Float,
    pressure: Float,
): JPsychro.CalcFromRelHum32 =
    JPsychro.calcFromRelHumIp(tDryBulb, relHum, pressure)

/**
 * All main properties from dry-bulb temperature, relative humidity and pressure. Precision f64.
 *
 * C function:
 * - `rm_psychro_calc_from_rel_hum_si`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @param relHum Relative humidity, fraction, in 1
 * @param pressure Total (atmospheric) pressure, in Pa
 * @return the properties as a record
 * @throws PsychroException when the C library rejects an input
 */
fun calcFromRelHumSi(
    tDryBulb: Double,
    relHum: Double,
    pressure: Double,
): JPsychro.CalcFromRelHum =
    JPsychro.calcFromRelHumSi(tDryBulb, relHum, pressure)

/**
 * All main properties from dry-bulb temperature, relative humidity and pressure. Precision f32.
 *
 * C function:
 * - `rm_psychro_calc_from_rel_hum_si_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @param relHum Relative humidity, fraction, in 1
 * @param pressure Total (atmospheric) pressure, in Pa
 * @return the properties as a record
 * @throws PsychroException when the C library rejects an input
 */
fun calcFromRelHumSi(
    tDryBulb: Float,
    relHum: Float,
    pressure: Float,
): JPsychro.CalcFromRelHum32 =
    JPsychro.calcFromRelHumSi(tDryBulb, relHum, pressure)

/**
 * All main properties from dry-bulb temperature, dew-point temperature and pressure. Precision f64.
 *
 * C function:
 * - `rm_psychro_calc_from_t_dew_point_ip`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @param tDewPoint Dew-point temperature, in degF
 * @param pressure Total (atmospheric) pressure, in psi
 * @return the properties as a record
 * @throws PsychroException when the C library rejects an input
 */
fun calcFromTDewPointIp(
    tDryBulb: Double,
    tDewPoint: Double,
    pressure: Double,
): JPsychro.CalcFromTDewPoint =
    JPsychro.calcFromTDewPointIp(tDryBulb, tDewPoint, pressure)

/**
 * All main properties from dry-bulb temperature, dew-point temperature and pressure. Precision f32.
 *
 * C function:
 * - `rm_psychro_calc_from_t_dew_point_ip_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @param tDewPoint Dew-point temperature, in degF
 * @param pressure Total (atmospheric) pressure, in psi
 * @return the properties as a record
 * @throws PsychroException when the C library rejects an input
 */
fun calcFromTDewPointIp(
    tDryBulb: Float,
    tDewPoint: Float,
    pressure: Float,
): JPsychro.CalcFromTDewPoint32 =
    JPsychro.calcFromTDewPointIp(tDryBulb, tDewPoint, pressure)

/**
 * All main properties from dry-bulb temperature, dew-point temperature and pressure. Precision f64.
 *
 * C function:
 * - `rm_psychro_calc_from_t_dew_point_si`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @param tDewPoint Dew-point temperature, in degC
 * @param pressure Total (atmospheric) pressure, in Pa
 * @return the properties as a record
 * @throws PsychroException when the C library rejects an input
 */
fun calcFromTDewPointSi(
    tDryBulb: Double,
    tDewPoint: Double,
    pressure: Double,
): JPsychro.CalcFromTDewPoint =
    JPsychro.calcFromTDewPointSi(tDryBulb, tDewPoint, pressure)

/**
 * All main properties from dry-bulb temperature, dew-point temperature and pressure. Precision f32.
 *
 * C function:
 * - `rm_psychro_calc_from_t_dew_point_si_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @param tDewPoint Dew-point temperature, in degC
 * @param pressure Total (atmospheric) pressure, in Pa
 * @return the properties as a record
 * @throws PsychroException when the C library rejects an input
 */
fun calcFromTDewPointSi(
    tDryBulb: Float,
    tDewPoint: Float,
    pressure: Float,
): JPsychro.CalcFromTDewPoint32 =
    JPsychro.calcFromTDewPointSi(tDryBulb, tDewPoint, pressure)

/**
 * All main properties from dry-bulb temperature, wet-bulb temperature and pressure. Precision f64.
 *
 * C function:
 * - `rm_psychro_calc_from_t_wet_bulb_ip`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @param tWetBulb Wet-bulb temperature, in degF
 * @param pressure Total (atmospheric) pressure, in psi
 * @return the properties as a record
 * @throws PsychroException when the C library rejects an input
 */
fun calcFromTWetBulbIp(
    tDryBulb: Double,
    tWetBulb: Double,
    pressure: Double,
): JPsychro.CalcFromTWetBulb =
    JPsychro.calcFromTWetBulbIp(tDryBulb, tWetBulb, pressure)

/**
 * All main properties from dry-bulb temperature, wet-bulb temperature and pressure. Precision f32.
 *
 * C function:
 * - `rm_psychro_calc_from_t_wet_bulb_ip_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @param tWetBulb Wet-bulb temperature, in degF
 * @param pressure Total (atmospheric) pressure, in psi
 * @return the properties as a record
 * @throws PsychroException when the C library rejects an input
 */
fun calcFromTWetBulbIp(
    tDryBulb: Float,
    tWetBulb: Float,
    pressure: Float,
): JPsychro.CalcFromTWetBulb32 =
    JPsychro.calcFromTWetBulbIp(tDryBulb, tWetBulb, pressure)

/**
 * All main properties from dry-bulb temperature, wet-bulb temperature and pressure. Precision f64.
 *
 * C function:
 * - `rm_psychro_calc_from_t_wet_bulb_si`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @param tWetBulb Wet-bulb temperature, in degC
 * @param pressure Total (atmospheric) pressure, in Pa
 * @return the properties as a record
 * @throws PsychroException when the C library rejects an input
 */
fun calcFromTWetBulbSi(
    tDryBulb: Double,
    tWetBulb: Double,
    pressure: Double,
): JPsychro.CalcFromTWetBulb =
    JPsychro.calcFromTWetBulbSi(tDryBulb, tWetBulb, pressure)

/**
 * All main properties from dry-bulb temperature, wet-bulb temperature and pressure. Precision f32.
 *
 * C function:
 * - `rm_psychro_calc_from_t_wet_bulb_si_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @param tWetBulb Wet-bulb temperature, in degC
 * @param pressure Total (atmospheric) pressure, in Pa
 * @return the properties as a record
 * @throws PsychroException when the C library rejects an input
 */
fun calcFromTWetBulbSi(
    tDryBulb: Float,
    tWetBulb: Float,
    pressure: Float,
): JPsychro.CalcFromTWetBulb32 =
    JPsychro.calcFromTWetBulbSi(tDryBulb, tWetBulb, pressure)

/**
 * Degree of saturation: humidity ratio over the humidity ratio of saturated air at the same temperature and pressure. Precision f64.
 *
 * C function:
 * - `rm_psychro_degree_of_saturation_ip`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @param humRatio Humidity ratio, mass of water per mass of dry air, in lb/lb
 * @param pressure Total (atmospheric) pressure, in psi
 * @return Degree of saturation, humidity ratio over saturated humidity ratio, in 1
 * @throws PsychroException when the C library rejects an input
 */
fun degreeOfSaturationIp(tDryBulb: Double, humRatio: Double, pressure: Double): Double =
    JPsychro.degreeOfSaturationIp(tDryBulb, humRatio, pressure)

/**
 * Degree of saturation: humidity ratio over the humidity ratio of saturated air at the same temperature and pressure. Precision f32.
 *
 * C function:
 * - `rm_psychro_degree_of_saturation_ip_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @param humRatio Humidity ratio, mass of water per mass of dry air, in lb/lb
 * @param pressure Total (atmospheric) pressure, in psi
 * @return Degree of saturation, humidity ratio over saturated humidity ratio, in 1
 * @throws PsychroException when the C library rejects an input
 */
fun degreeOfSaturationIp(tDryBulb: Float, humRatio: Float, pressure: Float): Float =
    JPsychro.degreeOfSaturationIp(tDryBulb, humRatio, pressure)

/**
 * Degree of saturation: humidity ratio over the humidity ratio of saturated air at the same temperature and pressure. Precision f64.
 *
 * C function:
 * - `rm_psychro_degree_of_saturation_si`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @param humRatio Humidity ratio, mass of water per mass of dry air, in kg/kg
 * @param pressure Total (atmospheric) pressure, in Pa
 * @return Degree of saturation, humidity ratio over saturated humidity ratio, in 1
 * @throws PsychroException when the C library rejects an input
 */
fun degreeOfSaturationSi(tDryBulb: Double, humRatio: Double, pressure: Double): Double =
    JPsychro.degreeOfSaturationSi(tDryBulb, humRatio, pressure)

/**
 * Degree of saturation: humidity ratio over the humidity ratio of saturated air at the same temperature and pressure. Precision f32.
 *
 * C function:
 * - `rm_psychro_degree_of_saturation_si_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @param humRatio Humidity ratio, mass of water per mass of dry air, in kg/kg
 * @param pressure Total (atmospheric) pressure, in Pa
 * @return Degree of saturation, humidity ratio over saturated humidity ratio, in 1
 * @throws PsychroException when the C library rejects an input
 */
fun degreeOfSaturationSi(tDryBulb: Float, humRatio: Float, pressure: Float): Float =
    JPsychro.degreeOfSaturationSi(tDryBulb, humRatio, pressure)

/**
 * Density of dry air from dry-bulb temperature and pressure. Precision f64.
 *
 * C function:
 * - `rm_psychro_dry_air_density_ip`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @param pressure Total (atmospheric) pressure, in psi
 * @return Density of dry air, in lb/ft3
 * @throws PsychroException when the C library rejects an input
 */
fun dryAirDensityIp(tDryBulb: Double, pressure: Double): Double =
    JPsychro.dryAirDensityIp(tDryBulb, pressure)

/**
 * Density of dry air from dry-bulb temperature and pressure. Precision f32.
 *
 * C function:
 * - `rm_psychro_dry_air_density_ip_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @param pressure Total (atmospheric) pressure, in psi
 * @return Density of dry air, in lb/ft3
 * @throws PsychroException when the C library rejects an input
 */
fun dryAirDensityIp(tDryBulb: Float, pressure: Float): Float =
    JPsychro.dryAirDensityIp(tDryBulb, pressure)

/**
 * Density of dry air from dry-bulb temperature and pressure. Precision f64.
 *
 * C function:
 * - `rm_psychro_dry_air_density_si`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @param pressure Total (atmospheric) pressure, in Pa
 * @return Density of dry air, in kg/m3
 * @throws PsychroException when the C library rejects an input
 */
fun dryAirDensitySi(tDryBulb: Double, pressure: Double): Double =
    JPsychro.dryAirDensitySi(tDryBulb, pressure)

/**
 * Density of dry air from dry-bulb temperature and pressure. Precision f32.
 *
 * C function:
 * - `rm_psychro_dry_air_density_si_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @param pressure Total (atmospheric) pressure, in Pa
 * @return Density of dry air, in kg/m3
 * @throws PsychroException when the C library rejects an input
 */
fun dryAirDensitySi(tDryBulb: Float, pressure: Float): Float =
    JPsychro.dryAirDensitySi(tDryBulb, pressure)

/**
 * Enthalpy of dry air from dry-bulb temperature. Precision f64.
 *
 * C function:
 * - `rm_psychro_dry_air_enthalpy_ip`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @return Enthalpy of dry air, in Btu/lb
 * @throws PsychroException when the C library rejects an input
 */
fun dryAirEnthalpyIp(tDryBulb: Double): Double =
    JPsychro.dryAirEnthalpyIp(tDryBulb)

/**
 * Enthalpy of dry air from dry-bulb temperature. Precision f32.
 *
 * C function:
 * - `rm_psychro_dry_air_enthalpy_ip_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @return Enthalpy of dry air, in Btu/lb
 * @throws PsychroException when the C library rejects an input
 */
fun dryAirEnthalpyIp(tDryBulb: Float): Float =
    JPsychro.dryAirEnthalpyIp(tDryBulb)

/**
 * Enthalpy of dry air from dry-bulb temperature. Precision f64.
 *
 * C function:
 * - `rm_psychro_dry_air_enthalpy_si`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @return Enthalpy of dry air, in J/kg
 * @throws PsychroException when the C library rejects an input
 */
fun dryAirEnthalpySi(tDryBulb: Double): Double =
    JPsychro.dryAirEnthalpySi(tDryBulb)

/**
 * Enthalpy of dry air from dry-bulb temperature. Precision f32.
 *
 * C function:
 * - `rm_psychro_dry_air_enthalpy_si_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @return Enthalpy of dry air, in J/kg
 * @throws PsychroException when the C library rejects an input
 */
fun dryAirEnthalpySi(tDryBulb: Float): Float =
    JPsychro.dryAirEnthalpySi(tDryBulb)

/**
 * Specific volume of dry air from dry-bulb temperature and pressure. Precision f64.
 *
 * C function:
 * - `rm_psychro_dry_air_volume_ip`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @param pressure Total (atmospheric) pressure, in psi
 * @return Specific volume of dry air, in ft3/lb
 * @throws PsychroException when the C library rejects an input
 */
fun dryAirVolumeIp(tDryBulb: Double, pressure: Double): Double =
    JPsychro.dryAirVolumeIp(tDryBulb, pressure)

/**
 * Specific volume of dry air from dry-bulb temperature and pressure. Precision f32.
 *
 * C function:
 * - `rm_psychro_dry_air_volume_ip_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @param pressure Total (atmospheric) pressure, in psi
 * @return Specific volume of dry air, in ft3/lb
 * @throws PsychroException when the C library rejects an input
 */
fun dryAirVolumeIp(tDryBulb: Float, pressure: Float): Float =
    JPsychro.dryAirVolumeIp(tDryBulb, pressure)

/**
 * Specific volume of dry air from dry-bulb temperature and pressure. Precision f64.
 *
 * C function:
 * - `rm_psychro_dry_air_volume_si`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @param pressure Total (atmospheric) pressure, in Pa
 * @return Specific volume of dry air, in m3/kg
 * @throws PsychroException when the C library rejects an input
 */
fun dryAirVolumeSi(tDryBulb: Double, pressure: Double): Double =
    JPsychro.dryAirVolumeSi(tDryBulb, pressure)

/**
 * Specific volume of dry air from dry-bulb temperature and pressure. Precision f32.
 *
 * C function:
 * - `rm_psychro_dry_air_volume_si_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @param pressure Total (atmospheric) pressure, in Pa
 * @return Specific volume of dry air, in m3/kg
 * @throws PsychroException when the C library rejects an input
 */
fun dryAirVolumeSi(tDryBulb: Float, pressure: Float): Float =
    JPsychro.dryAirVolumeSi(tDryBulb, pressure)

/**
 * Humidity ratio from moist-air enthalpy and dry-bulb temperature. Precision f64.
 *
 * C function:
 * - `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_ip`
 *
 * @param enthalpy Enthalpy of moist air per mass of dry air, in Btu/lb
 * @param tDryBulb Dry-bulb temperature, in degF
 * @return Humidity ratio, mass of water per mass of dry air, in lb/lb
 * @throws PsychroException when the C library rejects an input
 */
fun humRatioFromEnthalpyAndTDryBulbIp(enthalpy: Double, tDryBulb: Double): Double =
    JPsychro.humRatioFromEnthalpyAndTDryBulbIp(enthalpy, tDryBulb)

/**
 * Humidity ratio from moist-air enthalpy and dry-bulb temperature. Precision f32.
 *
 * C function:
 * - `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_ip_f32`
 *
 * @param enthalpy Enthalpy of moist air per mass of dry air, in Btu/lb
 * @param tDryBulb Dry-bulb temperature, in degF
 * @return Humidity ratio, mass of water per mass of dry air, in lb/lb
 * @throws PsychroException when the C library rejects an input
 */
fun humRatioFromEnthalpyAndTDryBulbIp(enthalpy: Float, tDryBulb: Float): Float =
    JPsychro.humRatioFromEnthalpyAndTDryBulbIp(enthalpy, tDryBulb)

/**
 * Humidity ratio from moist-air enthalpy and dry-bulb temperature. Precision f64.
 *
 * C function:
 * - `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_si`
 *
 * @param enthalpy Enthalpy of moist air per mass of dry air, in J/kg
 * @param tDryBulb Dry-bulb temperature, in degC
 * @return Humidity ratio, mass of water per mass of dry air, in kg/kg
 * @throws PsychroException when the C library rejects an input
 */
fun humRatioFromEnthalpyAndTDryBulbSi(enthalpy: Double, tDryBulb: Double): Double =
    JPsychro.humRatioFromEnthalpyAndTDryBulbSi(enthalpy, tDryBulb)

/**
 * Humidity ratio from moist-air enthalpy and dry-bulb temperature. Precision f32.
 *
 * C function:
 * - `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_si_f32`
 *
 * @param enthalpy Enthalpy of moist air per mass of dry air, in J/kg
 * @param tDryBulb Dry-bulb temperature, in degC
 * @return Humidity ratio, mass of water per mass of dry air, in kg/kg
 * @throws PsychroException when the C library rejects an input
 */
fun humRatioFromEnthalpyAndTDryBulbSi(enthalpy: Float, tDryBulb: Float): Float =
    JPsychro.humRatioFromEnthalpyAndTDryBulbSi(enthalpy, tDryBulb)

/**
 * Humidity ratio from dry-bulb temperature, relative humidity and pressure. Precision f64.
 *
 * C function:
 * - `rm_psychro_hum_ratio_from_rel_hum_ip`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @param relHum Relative humidity, fraction, in 1
 * @param pressure Total (atmospheric) pressure, in psi
 * @return Humidity ratio, mass of water per mass of dry air, in lb/lb
 * @throws PsychroException when the C library rejects an input
 */
fun humRatioFromRelHumIp(tDryBulb: Double, relHum: Double, pressure: Double): Double =
    JPsychro.humRatioFromRelHumIp(tDryBulb, relHum, pressure)

/**
 * Humidity ratio from dry-bulb temperature, relative humidity and pressure. Precision f32.
 *
 * C function:
 * - `rm_psychro_hum_ratio_from_rel_hum_ip_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @param relHum Relative humidity, fraction, in 1
 * @param pressure Total (atmospheric) pressure, in psi
 * @return Humidity ratio, mass of water per mass of dry air, in lb/lb
 * @throws PsychroException when the C library rejects an input
 */
fun humRatioFromRelHumIp(tDryBulb: Float, relHum: Float, pressure: Float): Float =
    JPsychro.humRatioFromRelHumIp(tDryBulb, relHum, pressure)

/**
 * Humidity ratio from dry-bulb temperature, relative humidity and pressure. Precision f64.
 *
 * C function:
 * - `rm_psychro_hum_ratio_from_rel_hum_si`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @param relHum Relative humidity, fraction, in 1
 * @param pressure Total (atmospheric) pressure, in Pa
 * @return Humidity ratio, mass of water per mass of dry air, in kg/kg
 * @throws PsychroException when the C library rejects an input
 */
fun humRatioFromRelHumSi(tDryBulb: Double, relHum: Double, pressure: Double): Double =
    JPsychro.humRatioFromRelHumSi(tDryBulb, relHum, pressure)

/**
 * Humidity ratio from dry-bulb temperature, relative humidity and pressure. Precision f32.
 *
 * C function:
 * - `rm_psychro_hum_ratio_from_rel_hum_si_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @param relHum Relative humidity, fraction, in 1
 * @param pressure Total (atmospheric) pressure, in Pa
 * @return Humidity ratio, mass of water per mass of dry air, in kg/kg
 * @throws PsychroException when the C library rejects an input
 */
fun humRatioFromRelHumSi(tDryBulb: Float, relHum: Float, pressure: Float): Float =
    JPsychro.humRatioFromRelHumSi(tDryBulb, relHum, pressure)

/**
 * Humidity ratio from specific humidity. Precision f64.
 *
 * C function:
 * - `rm_psychro_hum_ratio_from_specific_hum_ip`
 *
 * @param specificHum Specific humidity, mass of water per mass of moist air, in lb/lb
 * @return Humidity ratio, mass of water per mass of dry air, in lb/lb
 * @throws PsychroException when the C library rejects an input
 */
fun humRatioFromSpecificHumIp(specificHum: Double): Double =
    JPsychro.humRatioFromSpecificHumIp(specificHum)

/**
 * Humidity ratio from specific humidity. Precision f32.
 *
 * C function:
 * - `rm_psychro_hum_ratio_from_specific_hum_ip_f32`
 *
 * @param specificHum Specific humidity, mass of water per mass of moist air, in lb/lb
 * @return Humidity ratio, mass of water per mass of dry air, in lb/lb
 * @throws PsychroException when the C library rejects an input
 */
fun humRatioFromSpecificHumIp(specificHum: Float): Float =
    JPsychro.humRatioFromSpecificHumIp(specificHum)

/**
 * Humidity ratio from specific humidity. Precision f64.
 *
 * C function:
 * - `rm_psychro_hum_ratio_from_specific_hum_si`
 *
 * @param specificHum Specific humidity, mass of water per mass of moist air, in kg/kg
 * @return Humidity ratio, mass of water per mass of dry air, in kg/kg
 * @throws PsychroException when the C library rejects an input
 */
fun humRatioFromSpecificHumSi(specificHum: Double): Double =
    JPsychro.humRatioFromSpecificHumSi(specificHum)

/**
 * Humidity ratio from specific humidity. Precision f32.
 *
 * C function:
 * - `rm_psychro_hum_ratio_from_specific_hum_si_f32`
 *
 * @param specificHum Specific humidity, mass of water per mass of moist air, in kg/kg
 * @return Humidity ratio, mass of water per mass of dry air, in kg/kg
 * @throws PsychroException when the C library rejects an input
 */
fun humRatioFromSpecificHumSi(specificHum: Float): Float =
    JPsychro.humRatioFromSpecificHumSi(specificHum)

/**
 * Humidity ratio from dew-point temperature and pressure. Precision f64.
 *
 * C function:
 * - `rm_psychro_hum_ratio_from_t_dew_point_ip`
 *
 * @param tDewPoint Dew-point temperature, in degF
 * @param pressure Total (atmospheric) pressure, in psi
 * @return Humidity ratio, mass of water per mass of dry air, in lb/lb
 * @throws PsychroException when the C library rejects an input
 */
fun humRatioFromTDewPointIp(tDewPoint: Double, pressure: Double): Double =
    JPsychro.humRatioFromTDewPointIp(tDewPoint, pressure)

/**
 * Humidity ratio from dew-point temperature and pressure. Precision f32.
 *
 * C function:
 * - `rm_psychro_hum_ratio_from_t_dew_point_ip_f32`
 *
 * @param tDewPoint Dew-point temperature, in degF
 * @param pressure Total (atmospheric) pressure, in psi
 * @return Humidity ratio, mass of water per mass of dry air, in lb/lb
 * @throws PsychroException when the C library rejects an input
 */
fun humRatioFromTDewPointIp(tDewPoint: Float, pressure: Float): Float =
    JPsychro.humRatioFromTDewPointIp(tDewPoint, pressure)

/**
 * Humidity ratio from dew-point temperature and pressure. Precision f64.
 *
 * C function:
 * - `rm_psychro_hum_ratio_from_t_dew_point_si`
 *
 * @param tDewPoint Dew-point temperature, in degC
 * @param pressure Total (atmospheric) pressure, in Pa
 * @return Humidity ratio, mass of water per mass of dry air, in kg/kg
 * @throws PsychroException when the C library rejects an input
 */
fun humRatioFromTDewPointSi(tDewPoint: Double, pressure: Double): Double =
    JPsychro.humRatioFromTDewPointSi(tDewPoint, pressure)

/**
 * Humidity ratio from dew-point temperature and pressure. Precision f32.
 *
 * C function:
 * - `rm_psychro_hum_ratio_from_t_dew_point_si_f32`
 *
 * @param tDewPoint Dew-point temperature, in degC
 * @param pressure Total (atmospheric) pressure, in Pa
 * @return Humidity ratio, mass of water per mass of dry air, in kg/kg
 * @throws PsychroException when the C library rejects an input
 */
fun humRatioFromTDewPointSi(tDewPoint: Float, pressure: Float): Float =
    JPsychro.humRatioFromTDewPointSi(tDewPoint, pressure)

/**
 * Humidity ratio from dry-bulb and wet-bulb temperatures and pressure. Precision f64.
 *
 * C function:
 * - `rm_psychro_hum_ratio_from_t_wet_bulb_ip`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @param tWetBulb Wet-bulb temperature, in degF
 * @param pressure Total (atmospheric) pressure, in psi
 * @return Humidity ratio, mass of water per mass of dry air, in lb/lb
 * @throws PsychroException when the C library rejects an input
 */
fun humRatioFromTWetBulbIp(tDryBulb: Double, tWetBulb: Double, pressure: Double): Double =
    JPsychro.humRatioFromTWetBulbIp(tDryBulb, tWetBulb, pressure)

/**
 * Humidity ratio from dry-bulb and wet-bulb temperatures and pressure. Precision f32.
 *
 * C function:
 * - `rm_psychro_hum_ratio_from_t_wet_bulb_ip_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @param tWetBulb Wet-bulb temperature, in degF
 * @param pressure Total (atmospheric) pressure, in psi
 * @return Humidity ratio, mass of water per mass of dry air, in lb/lb
 * @throws PsychroException when the C library rejects an input
 */
fun humRatioFromTWetBulbIp(tDryBulb: Float, tWetBulb: Float, pressure: Float): Float =
    JPsychro.humRatioFromTWetBulbIp(tDryBulb, tWetBulb, pressure)

/**
 * Humidity ratio from dry-bulb and wet-bulb temperatures and pressure. Precision f64.
 *
 * C function:
 * - `rm_psychro_hum_ratio_from_t_wet_bulb_si`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @param tWetBulb Wet-bulb temperature, in degC
 * @param pressure Total (atmospheric) pressure, in Pa
 * @return Humidity ratio, mass of water per mass of dry air, in kg/kg
 * @throws PsychroException when the C library rejects an input
 */
fun humRatioFromTWetBulbSi(tDryBulb: Double, tWetBulb: Double, pressure: Double): Double =
    JPsychro.humRatioFromTWetBulbSi(tDryBulb, tWetBulb, pressure)

/**
 * Humidity ratio from dry-bulb and wet-bulb temperatures and pressure. Precision f32.
 *
 * C function:
 * - `rm_psychro_hum_ratio_from_t_wet_bulb_si_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @param tWetBulb Wet-bulb temperature, in degC
 * @param pressure Total (atmospheric) pressure, in Pa
 * @return Humidity ratio, mass of water per mass of dry air, in kg/kg
 * @throws PsychroException when the C library rejects an input
 */
fun humRatioFromTWetBulbSi(tDryBulb: Float, tWetBulb: Float, pressure: Float): Float =
    JPsychro.humRatioFromTWetBulbSi(tDryBulb, tWetBulb, pressure)

/**
 * Humidity ratio from vapour pressure and total pressure. Precision f64.
 *
 * C function:
 * - `rm_psychro_hum_ratio_from_vap_pres_ip`
 *
 * @param vapPres Partial pressure of water vapour in moist air, in psi
 * @param pressure Total (atmospheric) pressure, in psi
 * @return Humidity ratio, mass of water per mass of dry air, in lb/lb
 * @throws PsychroException when the C library rejects an input
 */
fun humRatioFromVapPresIp(vapPres: Double, pressure: Double): Double =
    JPsychro.humRatioFromVapPresIp(vapPres, pressure)

/**
 * Humidity ratio from vapour pressure and total pressure. Precision f32.
 *
 * C function:
 * - `rm_psychro_hum_ratio_from_vap_pres_ip_f32`
 *
 * @param vapPres Partial pressure of water vapour in moist air, in psi
 * @param pressure Total (atmospheric) pressure, in psi
 * @return Humidity ratio, mass of water per mass of dry air, in lb/lb
 * @throws PsychroException when the C library rejects an input
 */
fun humRatioFromVapPresIp(vapPres: Float, pressure: Float): Float =
    JPsychro.humRatioFromVapPresIp(vapPres, pressure)

/**
 * Humidity ratio from vapour pressure and total pressure. Precision f64.
 *
 * C function:
 * - `rm_psychro_hum_ratio_from_vap_pres_si`
 *
 * @param vapPres Partial pressure of water vapour in moist air, in Pa
 * @param pressure Total (atmospheric) pressure, in Pa
 * @return Humidity ratio, mass of water per mass of dry air, in kg/kg
 * @throws PsychroException when the C library rejects an input
 */
fun humRatioFromVapPresSi(vapPres: Double, pressure: Double): Double =
    JPsychro.humRatioFromVapPresSi(vapPres, pressure)

/**
 * Humidity ratio from vapour pressure and total pressure. Precision f32.
 *
 * C function:
 * - `rm_psychro_hum_ratio_from_vap_pres_si_f32`
 *
 * @param vapPres Partial pressure of water vapour in moist air, in Pa
 * @param pressure Total (atmospheric) pressure, in Pa
 * @return Humidity ratio, mass of water per mass of dry air, in kg/kg
 * @throws PsychroException when the C library rejects an input
 */
fun humRatioFromVapPresSi(vapPres: Float, pressure: Float): Float =
    JPsychro.humRatioFromVapPresSi(vapPres, pressure)

/**
 * Density of moist air: mass of dry air plus water per volume. Precision f64.
 *
 * C function:
 * - `rm_psychro_moist_air_density_ip`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @param humRatio Humidity ratio, mass of water per mass of dry air, in lb/lb
 * @param pressure Total (atmospheric) pressure, in psi
 * @return Density of moist air (mass of dry air plus water per volume), in lb/ft3
 * @throws PsychroException when the C library rejects an input
 */
fun moistAirDensityIp(tDryBulb: Double, humRatio: Double, pressure: Double): Double =
    JPsychro.moistAirDensityIp(tDryBulb, humRatio, pressure)

/**
 * Density of moist air: mass of dry air plus water per volume. Precision f32.
 *
 * C function:
 * - `rm_psychro_moist_air_density_ip_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @param humRatio Humidity ratio, mass of water per mass of dry air, in lb/lb
 * @param pressure Total (atmospheric) pressure, in psi
 * @return Density of moist air (mass of dry air plus water per volume), in lb/ft3
 * @throws PsychroException when the C library rejects an input
 */
fun moistAirDensityIp(tDryBulb: Float, humRatio: Float, pressure: Float): Float =
    JPsychro.moistAirDensityIp(tDryBulb, humRatio, pressure)

/**
 * Density of moist air: mass of dry air plus water per volume. Precision f64.
 *
 * C function:
 * - `rm_psychro_moist_air_density_si`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @param humRatio Humidity ratio, mass of water per mass of dry air, in kg/kg
 * @param pressure Total (atmospheric) pressure, in Pa
 * @return Density of moist air (mass of dry air plus water per volume), in kg/m3
 * @throws PsychroException when the C library rejects an input
 */
fun moistAirDensitySi(tDryBulb: Double, humRatio: Double, pressure: Double): Double =
    JPsychro.moistAirDensitySi(tDryBulb, humRatio, pressure)

/**
 * Density of moist air: mass of dry air plus water per volume. Precision f32.
 *
 * C function:
 * - `rm_psychro_moist_air_density_si_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @param humRatio Humidity ratio, mass of water per mass of dry air, in kg/kg
 * @param pressure Total (atmospheric) pressure, in Pa
 * @return Density of moist air (mass of dry air plus water per volume), in kg/m3
 * @throws PsychroException when the C library rejects an input
 */
fun moistAirDensitySi(tDryBulb: Float, humRatio: Float, pressure: Float): Float =
    JPsychro.moistAirDensitySi(tDryBulb, humRatio, pressure)

/**
 * Enthalpy of moist air per mass of dry air. Precision f64.
 *
 * C function:
 * - `rm_psychro_moist_air_enthalpy_ip`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @param humRatio Humidity ratio, mass of water per mass of dry air, in lb/lb
 * @return Enthalpy of moist air per mass of dry air, in Btu/lb
 * @throws PsychroException when the C library rejects an input
 */
fun moistAirEnthalpyIp(tDryBulb: Double, humRatio: Double): Double =
    JPsychro.moistAirEnthalpyIp(tDryBulb, humRatio)

/**
 * Enthalpy of moist air per mass of dry air. Precision f32.
 *
 * C function:
 * - `rm_psychro_moist_air_enthalpy_ip_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @param humRatio Humidity ratio, mass of water per mass of dry air, in lb/lb
 * @return Enthalpy of moist air per mass of dry air, in Btu/lb
 * @throws PsychroException when the C library rejects an input
 */
fun moistAirEnthalpyIp(tDryBulb: Float, humRatio: Float): Float =
    JPsychro.moistAirEnthalpyIp(tDryBulb, humRatio)

/**
 * Enthalpy of moist air per mass of dry air. Precision f64.
 *
 * C function:
 * - `rm_psychro_moist_air_enthalpy_si`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @param humRatio Humidity ratio, mass of water per mass of dry air, in kg/kg
 * @return Enthalpy of moist air per mass of dry air, in J/kg
 * @throws PsychroException when the C library rejects an input
 */
fun moistAirEnthalpySi(tDryBulb: Double, humRatio: Double): Double =
    JPsychro.moistAirEnthalpySi(tDryBulb, humRatio)

/**
 * Enthalpy of moist air per mass of dry air. Precision f32.
 *
 * C function:
 * - `rm_psychro_moist_air_enthalpy_si_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @param humRatio Humidity ratio, mass of water per mass of dry air, in kg/kg
 * @return Enthalpy of moist air per mass of dry air, in J/kg
 * @throws PsychroException when the C library rejects an input
 */
fun moistAirEnthalpySi(tDryBulb: Float, humRatio: Float): Float =
    JPsychro.moistAirEnthalpySi(tDryBulb, humRatio)

/**
 * Specific volume of moist air per mass of dry air. Precision f64.
 *
 * C function:
 * - `rm_psychro_moist_air_volume_ip`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @param humRatio Humidity ratio, mass of water per mass of dry air, in lb/lb
 * @param pressure Total (atmospheric) pressure, in psi
 * @return Specific volume of moist air per mass of dry air, in ft3/lb
 * @throws PsychroException when the C library rejects an input
 */
fun moistAirVolumeIp(tDryBulb: Double, humRatio: Double, pressure: Double): Double =
    JPsychro.moistAirVolumeIp(tDryBulb, humRatio, pressure)

/**
 * Specific volume of moist air per mass of dry air. Precision f32.
 *
 * C function:
 * - `rm_psychro_moist_air_volume_ip_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @param humRatio Humidity ratio, mass of water per mass of dry air, in lb/lb
 * @param pressure Total (atmospheric) pressure, in psi
 * @return Specific volume of moist air per mass of dry air, in ft3/lb
 * @throws PsychroException when the C library rejects an input
 */
fun moistAirVolumeIp(tDryBulb: Float, humRatio: Float, pressure: Float): Float =
    JPsychro.moistAirVolumeIp(tDryBulb, humRatio, pressure)

/**
 * Specific volume of moist air per mass of dry air. Precision f64.
 *
 * C function:
 * - `rm_psychro_moist_air_volume_si`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @param humRatio Humidity ratio, mass of water per mass of dry air, in kg/kg
 * @param pressure Total (atmospheric) pressure, in Pa
 * @return Specific volume of moist air per mass of dry air, in m3/kg
 * @throws PsychroException when the C library rejects an input
 */
fun moistAirVolumeSi(tDryBulb: Double, humRatio: Double, pressure: Double): Double =
    JPsychro.moistAirVolumeSi(tDryBulb, humRatio, pressure)

/**
 * Specific volume of moist air per mass of dry air. Precision f32.
 *
 * C function:
 * - `rm_psychro_moist_air_volume_si_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @param humRatio Humidity ratio, mass of water per mass of dry air, in kg/kg
 * @param pressure Total (atmospheric) pressure, in Pa
 * @return Specific volume of moist air per mass of dry air, in m3/kg
 * @throws PsychroException when the C library rejects an input
 */
fun moistAirVolumeSi(tDryBulb: Float, humRatio: Float, pressure: Float): Float =
    JPsychro.moistAirVolumeSi(tDryBulb, humRatio, pressure)

/**
 * Relative humidity from dry-bulb temperature, humidity ratio and pressure. Precision f64.
 *
 * C function:
 * - `rm_psychro_rel_hum_from_hum_ratio_ip`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @param humRatio Humidity ratio, mass of water per mass of dry air, in lb/lb
 * @param pressure Total (atmospheric) pressure, in psi
 * @return Relative humidity, fraction, in 1
 * @throws PsychroException when the C library rejects an input
 */
fun relHumFromHumRatioIp(tDryBulb: Double, humRatio: Double, pressure: Double): Double =
    JPsychro.relHumFromHumRatioIp(tDryBulb, humRatio, pressure)

/**
 * Relative humidity from dry-bulb temperature, humidity ratio and pressure. Precision f32.
 *
 * C function:
 * - `rm_psychro_rel_hum_from_hum_ratio_ip_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @param humRatio Humidity ratio, mass of water per mass of dry air, in lb/lb
 * @param pressure Total (atmospheric) pressure, in psi
 * @return Relative humidity, fraction, in 1
 * @throws PsychroException when the C library rejects an input
 */
fun relHumFromHumRatioIp(tDryBulb: Float, humRatio: Float, pressure: Float): Float =
    JPsychro.relHumFromHumRatioIp(tDryBulb, humRatio, pressure)

/**
 * Relative humidity from dry-bulb temperature, humidity ratio and pressure. Precision f64.
 *
 * C function:
 * - `rm_psychro_rel_hum_from_hum_ratio_si`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @param humRatio Humidity ratio, mass of water per mass of dry air, in kg/kg
 * @param pressure Total (atmospheric) pressure, in Pa
 * @return Relative humidity, fraction, in 1
 * @throws PsychroException when the C library rejects an input
 */
fun relHumFromHumRatioSi(tDryBulb: Double, humRatio: Double, pressure: Double): Double =
    JPsychro.relHumFromHumRatioSi(tDryBulb, humRatio, pressure)

/**
 * Relative humidity from dry-bulb temperature, humidity ratio and pressure. Precision f32.
 *
 * C function:
 * - `rm_psychro_rel_hum_from_hum_ratio_si_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @param humRatio Humidity ratio, mass of water per mass of dry air, in kg/kg
 * @param pressure Total (atmospheric) pressure, in Pa
 * @return Relative humidity, fraction, in 1
 * @throws PsychroException when the C library rejects an input
 */
fun relHumFromHumRatioSi(tDryBulb: Float, humRatio: Float, pressure: Float): Float =
    JPsychro.relHumFromHumRatioSi(tDryBulb, humRatio, pressure)

/**
 * Relative humidity from dry-bulb and dew-point temperatures. Precision f64.
 *
 * C function:
 * - `rm_psychro_rel_hum_from_t_dew_point_ip`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @param tDewPoint Dew-point temperature, in degF
 * @return Relative humidity, fraction, in 1
 * @throws PsychroException when the C library rejects an input
 */
fun relHumFromTDewPointIp(tDryBulb: Double, tDewPoint: Double): Double =
    JPsychro.relHumFromTDewPointIp(tDryBulb, tDewPoint)

/**
 * Relative humidity from dry-bulb and dew-point temperatures. Precision f32.
 *
 * C function:
 * - `rm_psychro_rel_hum_from_t_dew_point_ip_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @param tDewPoint Dew-point temperature, in degF
 * @return Relative humidity, fraction, in 1
 * @throws PsychroException when the C library rejects an input
 */
fun relHumFromTDewPointIp(tDryBulb: Float, tDewPoint: Float): Float =
    JPsychro.relHumFromTDewPointIp(tDryBulb, tDewPoint)

/**
 * Relative humidity from dry-bulb and dew-point temperatures. Precision f64.
 *
 * C function:
 * - `rm_psychro_rel_hum_from_t_dew_point_si`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @param tDewPoint Dew-point temperature, in degC
 * @return Relative humidity, fraction, in 1
 * @throws PsychroException when the C library rejects an input
 */
fun relHumFromTDewPointSi(tDryBulb: Double, tDewPoint: Double): Double =
    JPsychro.relHumFromTDewPointSi(tDryBulb, tDewPoint)

/**
 * Relative humidity from dry-bulb and dew-point temperatures. Precision f32.
 *
 * C function:
 * - `rm_psychro_rel_hum_from_t_dew_point_si_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @param tDewPoint Dew-point temperature, in degC
 * @return Relative humidity, fraction, in 1
 * @throws PsychroException when the C library rejects an input
 */
fun relHumFromTDewPointSi(tDryBulb: Float, tDewPoint: Float): Float =
    JPsychro.relHumFromTDewPointSi(tDryBulb, tDewPoint)

/**
 * Relative humidity from dry-bulb and wet-bulb temperatures and pressure. Precision f64.
 *
 * C function:
 * - `rm_psychro_rel_hum_from_t_wet_bulb_ip`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @param tWetBulb Wet-bulb temperature, in degF
 * @param pressure Total (atmospheric) pressure, in psi
 * @return Relative humidity, fraction, in 1
 * @throws PsychroException when the C library rejects an input
 */
fun relHumFromTWetBulbIp(tDryBulb: Double, tWetBulb: Double, pressure: Double): Double =
    JPsychro.relHumFromTWetBulbIp(tDryBulb, tWetBulb, pressure)

/**
 * Relative humidity from dry-bulb and wet-bulb temperatures and pressure. Precision f32.
 *
 * C function:
 * - `rm_psychro_rel_hum_from_t_wet_bulb_ip_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @param tWetBulb Wet-bulb temperature, in degF
 * @param pressure Total (atmospheric) pressure, in psi
 * @return Relative humidity, fraction, in 1
 * @throws PsychroException when the C library rejects an input
 */
fun relHumFromTWetBulbIp(tDryBulb: Float, tWetBulb: Float, pressure: Float): Float =
    JPsychro.relHumFromTWetBulbIp(tDryBulb, tWetBulb, pressure)

/**
 * Relative humidity from dry-bulb and wet-bulb temperatures and pressure. Precision f64.
 *
 * C function:
 * - `rm_psychro_rel_hum_from_t_wet_bulb_si`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @param tWetBulb Wet-bulb temperature, in degC
 * @param pressure Total (atmospheric) pressure, in Pa
 * @return Relative humidity, fraction, in 1
 * @throws PsychroException when the C library rejects an input
 */
fun relHumFromTWetBulbSi(tDryBulb: Double, tWetBulb: Double, pressure: Double): Double =
    JPsychro.relHumFromTWetBulbSi(tDryBulb, tWetBulb, pressure)

/**
 * Relative humidity from dry-bulb and wet-bulb temperatures and pressure. Precision f32.
 *
 * C function:
 * - `rm_psychro_rel_hum_from_t_wet_bulb_si_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @param tWetBulb Wet-bulb temperature, in degC
 * @param pressure Total (atmospheric) pressure, in Pa
 * @return Relative humidity, fraction, in 1
 * @throws PsychroException when the C library rejects an input
 */
fun relHumFromTWetBulbSi(tDryBulb: Float, tWetBulb: Float, pressure: Float): Float =
    JPsychro.relHumFromTWetBulbSi(tDryBulb, tWetBulb, pressure)

/**
 * Relative humidity from dry-bulb temperature and vapour pressure. Precision f64.
 *
 * C function:
 * - `rm_psychro_rel_hum_from_vap_pres_ip`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @param vapPres Partial pressure of water vapour in moist air, in psi
 * @return Relative humidity, fraction, in 1
 * @throws PsychroException when the C library rejects an input
 */
fun relHumFromVapPresIp(tDryBulb: Double, vapPres: Double): Double =
    JPsychro.relHumFromVapPresIp(tDryBulb, vapPres)

/**
 * Relative humidity from dry-bulb temperature and vapour pressure. Precision f32.
 *
 * C function:
 * - `rm_psychro_rel_hum_from_vap_pres_ip_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @param vapPres Partial pressure of water vapour in moist air, in psi
 * @return Relative humidity, fraction, in 1
 * @throws PsychroException when the C library rejects an input
 */
fun relHumFromVapPresIp(tDryBulb: Float, vapPres: Float): Float =
    JPsychro.relHumFromVapPresIp(tDryBulb, vapPres)

/**
 * Relative humidity from dry-bulb temperature and vapour pressure. Precision f64.
 *
 * C function:
 * - `rm_psychro_rel_hum_from_vap_pres_si`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @param vapPres Partial pressure of water vapour in moist air, in Pa
 * @return Relative humidity, fraction, in 1
 * @throws PsychroException when the C library rejects an input
 */
fun relHumFromVapPresSi(tDryBulb: Double, vapPres: Double): Double =
    JPsychro.relHumFromVapPresSi(tDryBulb, vapPres)

/**
 * Relative humidity from dry-bulb temperature and vapour pressure. Precision f32.
 *
 * C function:
 * - `rm_psychro_rel_hum_from_vap_pres_si_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @param vapPres Partial pressure of water vapour in moist air, in Pa
 * @return Relative humidity, fraction, in 1
 * @throws PsychroException when the C library rejects an input
 */
fun relHumFromVapPresSi(tDryBulb: Float, vapPres: Float): Float =
    JPsychro.relHumFromVapPresSi(tDryBulb, vapPres)

/**
 * Enthalpy of saturated air from dry-bulb temperature and pressure. Precision f64.
 *
 * C function:
 * - `rm_psychro_sat_air_enthalpy_ip`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @param pressure Total (atmospheric) pressure, in psi
 * @return Enthalpy of saturated air per mass of dry air, in Btu/lb
 * @throws PsychroException when the C library rejects an input
 */
fun satAirEnthalpyIp(tDryBulb: Double, pressure: Double): Double =
    JPsychro.satAirEnthalpyIp(tDryBulb, pressure)

/**
 * Enthalpy of saturated air from dry-bulb temperature and pressure. Precision f32.
 *
 * C function:
 * - `rm_psychro_sat_air_enthalpy_ip_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @param pressure Total (atmospheric) pressure, in psi
 * @return Enthalpy of saturated air per mass of dry air, in Btu/lb
 * @throws PsychroException when the C library rejects an input
 */
fun satAirEnthalpyIp(tDryBulb: Float, pressure: Float): Float =
    JPsychro.satAirEnthalpyIp(tDryBulb, pressure)

/**
 * Enthalpy of saturated air from dry-bulb temperature and pressure. Precision f64.
 *
 * C function:
 * - `rm_psychro_sat_air_enthalpy_si`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @param pressure Total (atmospheric) pressure, in Pa
 * @return Enthalpy of saturated air per mass of dry air, in J/kg
 * @throws PsychroException when the C library rejects an input
 */
fun satAirEnthalpySi(tDryBulb: Double, pressure: Double): Double =
    JPsychro.satAirEnthalpySi(tDryBulb, pressure)

/**
 * Enthalpy of saturated air from dry-bulb temperature and pressure. Precision f32.
 *
 * C function:
 * - `rm_psychro_sat_air_enthalpy_si_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @param pressure Total (atmospheric) pressure, in Pa
 * @return Enthalpy of saturated air per mass of dry air, in J/kg
 * @throws PsychroException when the C library rejects an input
 */
fun satAirEnthalpySi(tDryBulb: Float, pressure: Float): Float =
    JPsychro.satAirEnthalpySi(tDryBulb, pressure)

/**
 * Humidity ratio of saturated air from dry-bulb temperature and pressure. Precision f64.
 *
 * C function:
 * - `rm_psychro_sat_hum_ratio_ip`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @param pressure Total (atmospheric) pressure, in psi
 * @return Humidity ratio of saturated air, in lb/lb
 * @throws PsychroException when the C library rejects an input
 */
fun satHumRatioIp(tDryBulb: Double, pressure: Double): Double =
    JPsychro.satHumRatioIp(tDryBulb, pressure)

/**
 * Humidity ratio of saturated air from dry-bulb temperature and pressure. Precision f32.
 *
 * C function:
 * - `rm_psychro_sat_hum_ratio_ip_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @param pressure Total (atmospheric) pressure, in psi
 * @return Humidity ratio of saturated air, in lb/lb
 * @throws PsychroException when the C library rejects an input
 */
fun satHumRatioIp(tDryBulb: Float, pressure: Float): Float =
    JPsychro.satHumRatioIp(tDryBulb, pressure)

/**
 * Humidity ratio of saturated air from dry-bulb temperature and pressure. Precision f64.
 *
 * C function:
 * - `rm_psychro_sat_hum_ratio_si`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @param pressure Total (atmospheric) pressure, in Pa
 * @return Humidity ratio of saturated air, in kg/kg
 * @throws PsychroException when the C library rejects an input
 */
fun satHumRatioSi(tDryBulb: Double, pressure: Double): Double =
    JPsychro.satHumRatioSi(tDryBulb, pressure)

/**
 * Humidity ratio of saturated air from dry-bulb temperature and pressure. Precision f32.
 *
 * C function:
 * - `rm_psychro_sat_hum_ratio_si_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @param pressure Total (atmospheric) pressure, in Pa
 * @return Humidity ratio of saturated air, in kg/kg
 * @throws PsychroException when the C library rejects an input
 */
fun satHumRatioSi(tDryBulb: Float, pressure: Float): Float =
    JPsychro.satHumRatioSi(tDryBulb, pressure)

/**
 * Saturation vapour pressure of water over ice or liquid water, from dry-bulb temperature. Precision f64.
 *
 * C function:
 * - `rm_psychro_sat_vap_pres_ip`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @return Saturation vapour pressure, in psi
 * @throws PsychroException when the C library rejects an input
 */
fun satVapPresIp(tDryBulb: Double): Double =
    JPsychro.satVapPresIp(tDryBulb)

/**
 * Saturation vapour pressure of water over ice or liquid water, from dry-bulb temperature. Precision f32.
 *
 * C function:
 * - `rm_psychro_sat_vap_pres_ip_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @return Saturation vapour pressure, in psi
 * @throws PsychroException when the C library rejects an input
 */
fun satVapPresIp(tDryBulb: Float): Float =
    JPsychro.satVapPresIp(tDryBulb)

/**
 * Saturation vapour pressure of water over ice or liquid water, from dry-bulb temperature. Precision f64.
 *
 * C function:
 * - `rm_psychro_sat_vap_pres_si`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @return Saturation vapour pressure, in Pa
 * @throws PsychroException when the C library rejects an input
 */
fun satVapPresSi(tDryBulb: Double): Double =
    JPsychro.satVapPresSi(tDryBulb)

/**
 * Saturation vapour pressure of water over ice or liquid water, from dry-bulb temperature. Precision f32.
 *
 * C function:
 * - `rm_psychro_sat_vap_pres_si_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @return Saturation vapour pressure, in Pa
 * @throws PsychroException when the C library rejects an input
 */
fun satVapPresSi(tDryBulb: Float): Float =
    JPsychro.satVapPresSi(tDryBulb)

/**
 * Sea-level pressure from station pressure, altitude and dry-bulb temperature. Precision f64.
 *
 * C function:
 * - `rm_psychro_sea_level_pressure_ip`
 *
 * @param stationPressure Observed pressure at the station altitude, in psi
 * @param altitude Altitude above sea level, in ft
 * @param tDryBulb Dry-bulb temperature, in degF
 * @return Pressure reduced to sea level, in psi
 * @throws PsychroException when the C library rejects an input
 */
fun seaLevelPressureIp(
    stationPressure: Double,
    altitude: Double,
    tDryBulb: Double,
): Double =
    JPsychro.seaLevelPressureIp(stationPressure, altitude, tDryBulb)

/**
 * Sea-level pressure from station pressure, altitude and dry-bulb temperature. Precision f32.
 *
 * C function:
 * - `rm_psychro_sea_level_pressure_ip_f32`
 *
 * @param stationPressure Observed pressure at the station altitude, in psi
 * @param altitude Altitude above sea level, in ft
 * @param tDryBulb Dry-bulb temperature, in degF
 * @return Pressure reduced to sea level, in psi
 * @throws PsychroException when the C library rejects an input
 */
fun seaLevelPressureIp(stationPressure: Float, altitude: Float, tDryBulb: Float): Float =
    JPsychro.seaLevelPressureIp(stationPressure, altitude, tDryBulb)

/**
 * Sea-level pressure from station pressure, altitude and dry-bulb temperature. Precision f64.
 *
 * C function:
 * - `rm_psychro_sea_level_pressure_si`
 *
 * @param stationPressure Observed pressure at the station altitude, in Pa
 * @param altitude Altitude above sea level, in m
 * @param tDryBulb Dry-bulb temperature, in degC
 * @return Pressure reduced to sea level, in Pa
 * @throws PsychroException when the C library rejects an input
 */
fun seaLevelPressureSi(
    stationPressure: Double,
    altitude: Double,
    tDryBulb: Double,
): Double =
    JPsychro.seaLevelPressureSi(stationPressure, altitude, tDryBulb)

/**
 * Sea-level pressure from station pressure, altitude and dry-bulb temperature. Precision f32.
 *
 * C function:
 * - `rm_psychro_sea_level_pressure_si_f32`
 *
 * @param stationPressure Observed pressure at the station altitude, in Pa
 * @param altitude Altitude above sea level, in m
 * @param tDryBulb Dry-bulb temperature, in degC
 * @return Pressure reduced to sea level, in Pa
 * @throws PsychroException when the C library rejects an input
 */
fun seaLevelPressureSi(stationPressure: Float, altitude: Float, tDryBulb: Float): Float =
    JPsychro.seaLevelPressureSi(stationPressure, altitude, tDryBulb)

/**
 * Specific humidity (water per mass of moist air) from humidity ratio. Precision f64.
 *
 * C function:
 * - `rm_psychro_specific_hum_from_hum_ratio_ip`
 *
 * @param humRatio Humidity ratio, mass of water per mass of dry air, in lb/lb
 * @return Specific humidity, mass of water per mass of moist air, in lb/lb
 * @throws PsychroException when the C library rejects an input
 */
fun specificHumFromHumRatioIp(humRatio: Double): Double =
    JPsychro.specificHumFromHumRatioIp(humRatio)

/**
 * Specific humidity (water per mass of moist air) from humidity ratio. Precision f32.
 *
 * C function:
 * - `rm_psychro_specific_hum_from_hum_ratio_ip_f32`
 *
 * @param humRatio Humidity ratio, mass of water per mass of dry air, in lb/lb
 * @return Specific humidity, mass of water per mass of moist air, in lb/lb
 * @throws PsychroException when the C library rejects an input
 */
fun specificHumFromHumRatioIp(humRatio: Float): Float =
    JPsychro.specificHumFromHumRatioIp(humRatio)

/**
 * Specific humidity (water per mass of moist air) from humidity ratio. Precision f64.
 *
 * C function:
 * - `rm_psychro_specific_hum_from_hum_ratio_si`
 *
 * @param humRatio Humidity ratio, mass of water per mass of dry air, in kg/kg
 * @return Specific humidity, mass of water per mass of moist air, in kg/kg
 * @throws PsychroException when the C library rejects an input
 */
fun specificHumFromHumRatioSi(humRatio: Double): Double =
    JPsychro.specificHumFromHumRatioSi(humRatio)

/**
 * Specific humidity (water per mass of moist air) from humidity ratio. Precision f32.
 *
 * C function:
 * - `rm_psychro_specific_hum_from_hum_ratio_si_f32`
 *
 * @param humRatio Humidity ratio, mass of water per mass of dry air, in kg/kg
 * @return Specific humidity, mass of water per mass of moist air, in kg/kg
 * @throws PsychroException when the C library rejects an input
 */
fun specificHumFromHumRatioSi(humRatio: Float): Float =
    JPsychro.specificHumFromHumRatioSi(humRatio)

/**
 * Pressure of the standard atmosphere at an altitude. Precision f64.
 *
 * C function:
 * - `rm_psychro_standard_atm_pressure_ip`
 *
 * @param altitude Altitude above sea level, in ft
 * @return Pressure of the standard atmosphere at the altitude, in psi
 * @throws PsychroException when the C library rejects an input
 */
fun standardAtmPressureIp(altitude: Double): Double =
    JPsychro.standardAtmPressureIp(altitude)

/**
 * Pressure of the standard atmosphere at an altitude. Precision f32.
 *
 * C function:
 * - `rm_psychro_standard_atm_pressure_ip_f32`
 *
 * @param altitude Altitude above sea level, in ft
 * @return Pressure of the standard atmosphere at the altitude, in psi
 * @throws PsychroException when the C library rejects an input
 */
fun standardAtmPressureIp(altitude: Float): Float =
    JPsychro.standardAtmPressureIp(altitude)

/**
 * Pressure of the standard atmosphere at an altitude. Precision f64.
 *
 * C function:
 * - `rm_psychro_standard_atm_pressure_si`
 *
 * @param altitude Altitude above sea level, in m
 * @return Pressure of the standard atmosphere at the altitude, in Pa
 * @throws PsychroException when the C library rejects an input
 */
fun standardAtmPressureSi(altitude: Double): Double =
    JPsychro.standardAtmPressureSi(altitude)

/**
 * Pressure of the standard atmosphere at an altitude. Precision f32.
 *
 * C function:
 * - `rm_psychro_standard_atm_pressure_si_f32`
 *
 * @param altitude Altitude above sea level, in m
 * @return Pressure of the standard atmosphere at the altitude, in Pa
 * @throws PsychroException when the C library rejects an input
 */
fun standardAtmPressureSi(altitude: Float): Float =
    JPsychro.standardAtmPressureSi(altitude)

/**
 * Temperature of the standard atmosphere at an altitude. Precision f64.
 *
 * C function:
 * - `rm_psychro_standard_atm_temperature_ip`
 *
 * @param altitude Altitude above sea level, in ft
 * @return Temperature of the standard atmosphere at the altitude, in degF
 * @throws PsychroException when the C library rejects an input
 */
fun standardAtmTemperatureIp(altitude: Double): Double =
    JPsychro.standardAtmTemperatureIp(altitude)

/**
 * Temperature of the standard atmosphere at an altitude. Precision f32.
 *
 * C function:
 * - `rm_psychro_standard_atm_temperature_ip_f32`
 *
 * @param altitude Altitude above sea level, in ft
 * @return Temperature of the standard atmosphere at the altitude, in degF
 * @throws PsychroException when the C library rejects an input
 */
fun standardAtmTemperatureIp(altitude: Float): Float =
    JPsychro.standardAtmTemperatureIp(altitude)

/**
 * Temperature of the standard atmosphere at an altitude. Precision f64.
 *
 * C function:
 * - `rm_psychro_standard_atm_temperature_si`
 *
 * @param altitude Altitude above sea level, in m
 * @return Temperature of the standard atmosphere at the altitude, in degC
 * @throws PsychroException when the C library rejects an input
 */
fun standardAtmTemperatureSi(altitude: Double): Double =
    JPsychro.standardAtmTemperatureSi(altitude)

/**
 * Temperature of the standard atmosphere at an altitude. Precision f32.
 *
 * C function:
 * - `rm_psychro_standard_atm_temperature_si_f32`
 *
 * @param altitude Altitude above sea level, in m
 * @return Temperature of the standard atmosphere at the altitude, in degC
 * @throws PsychroException when the C library rejects an input
 */
fun standardAtmTemperatureSi(altitude: Float): Float =
    JPsychro.standardAtmTemperatureSi(altitude)

/**
 * Station pressure from sea-level pressure, altitude and dry-bulb temperature (inverse of sea_level_pressure). Precision f64.
 *
 * C function:
 * - `rm_psychro_station_pressure_ip`
 *
 * @param seaLevelPressure Pressure reduced to sea level, in psi
 * @param altitude Altitude above sea level, in ft
 * @param tDryBulb Dry-bulb temperature, in degF
 * @return Observed pressure at the station altitude, in psi
 * @throws PsychroException when the C library rejects an input
 */
fun stationPressureIp(
    seaLevelPressure: Double,
    altitude: Double,
    tDryBulb: Double,
): Double =
    JPsychro.stationPressureIp(seaLevelPressure, altitude, tDryBulb)

/**
 * Station pressure from sea-level pressure, altitude and dry-bulb temperature (inverse of sea_level_pressure). Precision f32.
 *
 * C function:
 * - `rm_psychro_station_pressure_ip_f32`
 *
 * @param seaLevelPressure Pressure reduced to sea level, in psi
 * @param altitude Altitude above sea level, in ft
 * @param tDryBulb Dry-bulb temperature, in degF
 * @return Observed pressure at the station altitude, in psi
 * @throws PsychroException when the C library rejects an input
 */
fun stationPressureIp(seaLevelPressure: Float, altitude: Float, tDryBulb: Float): Float =
    JPsychro.stationPressureIp(seaLevelPressure, altitude, tDryBulb)

/**
 * Station pressure from sea-level pressure, altitude and dry-bulb temperature (inverse of sea_level_pressure). Precision f64.
 *
 * C function:
 * - `rm_psychro_station_pressure_si`
 *
 * @param seaLevelPressure Pressure reduced to sea level, in Pa
 * @param altitude Altitude above sea level, in m
 * @param tDryBulb Dry-bulb temperature, in degC
 * @return Observed pressure at the station altitude, in Pa
 * @throws PsychroException when the C library rejects an input
 */
fun stationPressureSi(
    seaLevelPressure: Double,
    altitude: Double,
    tDryBulb: Double,
): Double =
    JPsychro.stationPressureSi(seaLevelPressure, altitude, tDryBulb)

/**
 * Station pressure from sea-level pressure, altitude and dry-bulb temperature (inverse of sea_level_pressure). Precision f32.
 *
 * C function:
 * - `rm_psychro_station_pressure_si_f32`
 *
 * @param seaLevelPressure Pressure reduced to sea level, in Pa
 * @param altitude Altitude above sea level, in m
 * @param tDryBulb Dry-bulb temperature, in degC
 * @return Observed pressure at the station altitude, in Pa
 * @throws PsychroException when the C library rejects an input
 */
fun stationPressureSi(seaLevelPressure: Float, altitude: Float, tDryBulb: Float): Float =
    JPsychro.stationPressureSi(seaLevelPressure, altitude, tDryBulb)

/**
 * Convert a temperature from kelvin to degrees Celsius. Precision f64.
 *
 * C function:
 * - `rm_psychro_t_celsius_from_t_kelvin_si`
 *
 * @param tKelvin Temperature in kelvin, in K
 * @return Temperature in degrees Celsius, in degC
 * @throws PsychroException when the C library rejects an input
 */
fun tCelsiusFromTKelvinSi(tKelvin: Double): Double =
    JPsychro.tCelsiusFromTKelvinSi(tKelvin)

/**
 * Convert a temperature from kelvin to degrees Celsius. Precision f32.
 *
 * C function:
 * - `rm_psychro_t_celsius_from_t_kelvin_si_f32`
 *
 * @param tKelvin Temperature in kelvin, in K
 * @return Temperature in degrees Celsius, in degC
 * @throws PsychroException when the C library rejects an input
 */
fun tCelsiusFromTKelvinSi(tKelvin: Float): Float =
    JPsychro.tCelsiusFromTKelvinSi(tKelvin)

/**
 * Dew-point temperature from dry-bulb temperature, humidity ratio and pressure. Precision f64.
 *
 * C function:
 * - `rm_psychro_t_dew_point_from_hum_ratio_ip`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @param humRatio Humidity ratio, mass of water per mass of dry air, in lb/lb
 * @param pressure Total (atmospheric) pressure, in psi
 * @return Dew-point temperature, in degF
 * @throws PsychroException when the C library rejects an input
 */
fun tDewPointFromHumRatioIp(
    tDryBulb: Double,
    humRatio: Double,
    pressure: Double,
): Double =
    JPsychro.tDewPointFromHumRatioIp(tDryBulb, humRatio, pressure)

/**
 * Dew-point temperature from dry-bulb temperature, humidity ratio and pressure. Precision f32.
 *
 * C function:
 * - `rm_psychro_t_dew_point_from_hum_ratio_ip_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @param humRatio Humidity ratio, mass of water per mass of dry air, in lb/lb
 * @param pressure Total (atmospheric) pressure, in psi
 * @return Dew-point temperature, in degF
 * @throws PsychroException when the C library rejects an input
 */
fun tDewPointFromHumRatioIp(tDryBulb: Float, humRatio: Float, pressure: Float): Float =
    JPsychro.tDewPointFromHumRatioIp(tDryBulb, humRatio, pressure)

/**
 * Dew-point temperature from dry-bulb temperature, humidity ratio and pressure. Precision f64.
 *
 * C function:
 * - `rm_psychro_t_dew_point_from_hum_ratio_si`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @param humRatio Humidity ratio, mass of water per mass of dry air, in kg/kg
 * @param pressure Total (atmospheric) pressure, in Pa
 * @return Dew-point temperature, in degC
 * @throws PsychroException when the C library rejects an input
 */
fun tDewPointFromHumRatioSi(
    tDryBulb: Double,
    humRatio: Double,
    pressure: Double,
): Double =
    JPsychro.tDewPointFromHumRatioSi(tDryBulb, humRatio, pressure)

/**
 * Dew-point temperature from dry-bulb temperature, humidity ratio and pressure. Precision f32.
 *
 * C function:
 * - `rm_psychro_t_dew_point_from_hum_ratio_si_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @param humRatio Humidity ratio, mass of water per mass of dry air, in kg/kg
 * @param pressure Total (atmospheric) pressure, in Pa
 * @return Dew-point temperature, in degC
 * @throws PsychroException when the C library rejects an input
 */
fun tDewPointFromHumRatioSi(tDryBulb: Float, humRatio: Float, pressure: Float): Float =
    JPsychro.tDewPointFromHumRatioSi(tDryBulb, humRatio, pressure)

/**
 * Dew-point temperature from dry-bulb temperature and relative humidity. Precision f64.
 *
 * C function:
 * - `rm_psychro_t_dew_point_from_rel_hum_ip`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @param relHum Relative humidity, fraction, in 1
 * @return Dew-point temperature, in degF
 * @throws PsychroException when the C library rejects an input
 */
fun tDewPointFromRelHumIp(tDryBulb: Double, relHum: Double): Double =
    JPsychro.tDewPointFromRelHumIp(tDryBulb, relHum)

/**
 * Dew-point temperature from dry-bulb temperature and relative humidity. Precision f32.
 *
 * C function:
 * - `rm_psychro_t_dew_point_from_rel_hum_ip_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @param relHum Relative humidity, fraction, in 1
 * @return Dew-point temperature, in degF
 * @throws PsychroException when the C library rejects an input
 */
fun tDewPointFromRelHumIp(tDryBulb: Float, relHum: Float): Float =
    JPsychro.tDewPointFromRelHumIp(tDryBulb, relHum)

/**
 * Dew-point temperature from dry-bulb temperature and relative humidity. Precision f64.
 *
 * C function:
 * - `rm_psychro_t_dew_point_from_rel_hum_si`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @param relHum Relative humidity, fraction, in 1
 * @return Dew-point temperature, in degC
 * @throws PsychroException when the C library rejects an input
 */
fun tDewPointFromRelHumSi(tDryBulb: Double, relHum: Double): Double =
    JPsychro.tDewPointFromRelHumSi(tDryBulb, relHum)

/**
 * Dew-point temperature from dry-bulb temperature and relative humidity. Precision f32.
 *
 * C function:
 * - `rm_psychro_t_dew_point_from_rel_hum_si_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @param relHum Relative humidity, fraction, in 1
 * @return Dew-point temperature, in degC
 * @throws PsychroException when the C library rejects an input
 */
fun tDewPointFromRelHumSi(tDryBulb: Float, relHum: Float): Float =
    JPsychro.tDewPointFromRelHumSi(tDryBulb, relHum)

/**
 * Dew-point temperature from dry-bulb and wet-bulb temperatures and pressure. Precision f64.
 *
 * C function:
 * - `rm_psychro_t_dew_point_from_t_wet_bulb_ip`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @param tWetBulb Wet-bulb temperature, in degF
 * @param pressure Total (atmospheric) pressure, in psi
 * @return Dew-point temperature, in degF
 * @throws PsychroException when the C library rejects an input
 */
fun tDewPointFromTWetBulbIp(
    tDryBulb: Double,
    tWetBulb: Double,
    pressure: Double,
): Double =
    JPsychro.tDewPointFromTWetBulbIp(tDryBulb, tWetBulb, pressure)

/**
 * Dew-point temperature from dry-bulb and wet-bulb temperatures and pressure. Precision f32.
 *
 * C function:
 * - `rm_psychro_t_dew_point_from_t_wet_bulb_ip_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @param tWetBulb Wet-bulb temperature, in degF
 * @param pressure Total (atmospheric) pressure, in psi
 * @return Dew-point temperature, in degF
 * @throws PsychroException when the C library rejects an input
 */
fun tDewPointFromTWetBulbIp(tDryBulb: Float, tWetBulb: Float, pressure: Float): Float =
    JPsychro.tDewPointFromTWetBulbIp(tDryBulb, tWetBulb, pressure)

/**
 * Dew-point temperature from dry-bulb and wet-bulb temperatures and pressure. Precision f64.
 *
 * C function:
 * - `rm_psychro_t_dew_point_from_t_wet_bulb_si`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @param tWetBulb Wet-bulb temperature, in degC
 * @param pressure Total (atmospheric) pressure, in Pa
 * @return Dew-point temperature, in degC
 * @throws PsychroException when the C library rejects an input
 */
fun tDewPointFromTWetBulbSi(
    tDryBulb: Double,
    tWetBulb: Double,
    pressure: Double,
): Double =
    JPsychro.tDewPointFromTWetBulbSi(tDryBulb, tWetBulb, pressure)

/**
 * Dew-point temperature from dry-bulb and wet-bulb temperatures and pressure. Precision f32.
 *
 * C function:
 * - `rm_psychro_t_dew_point_from_t_wet_bulb_si_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @param tWetBulb Wet-bulb temperature, in degC
 * @param pressure Total (atmospheric) pressure, in Pa
 * @return Dew-point temperature, in degC
 * @throws PsychroException when the C library rejects an input
 */
fun tDewPointFromTWetBulbSi(tDryBulb: Float, tWetBulb: Float, pressure: Float): Float =
    JPsychro.tDewPointFromTWetBulbSi(tDryBulb, tWetBulb, pressure)

/**
 * Dew-point temperature from vapour pressure, by inverting eqn 5 and 6. Precision f64.
 *
 * C function:
 * - `rm_psychro_t_dew_point_from_vap_pres_ip`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @param vapPres Partial pressure of water vapour in moist air, in psi
 * @return Dew-point temperature, in degF
 * @throws PsychroException when the C library rejects an input
 */
fun tDewPointFromVapPresIp(tDryBulb: Double, vapPres: Double): Double =
    JPsychro.tDewPointFromVapPresIp(tDryBulb, vapPres)

/**
 * Dew-point temperature from vapour pressure, by inverting eqn 5 and 6. Precision f32.
 *
 * C function:
 * - `rm_psychro_t_dew_point_from_vap_pres_ip_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @param vapPres Partial pressure of water vapour in moist air, in psi
 * @return Dew-point temperature, in degF
 * @throws PsychroException when the C library rejects an input
 */
fun tDewPointFromVapPresIp(tDryBulb: Float, vapPres: Float): Float =
    JPsychro.tDewPointFromVapPresIp(tDryBulb, vapPres)

/**
 * Dew-point temperature from vapour pressure, by inverting eqn 5 and 6. Precision f64.
 *
 * C function:
 * - `rm_psychro_t_dew_point_from_vap_pres_si`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @param vapPres Partial pressure of water vapour in moist air, in Pa
 * @return Dew-point temperature, in degC
 * @throws PsychroException when the C library rejects an input
 */
fun tDewPointFromVapPresSi(tDryBulb: Double, vapPres: Double): Double =
    JPsychro.tDewPointFromVapPresSi(tDryBulb, vapPres)

/**
 * Dew-point temperature from vapour pressure, by inverting eqn 5 and 6. Precision f32.
 *
 * C function:
 * - `rm_psychro_t_dew_point_from_vap_pres_si_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @param vapPres Partial pressure of water vapour in moist air, in Pa
 * @return Dew-point temperature, in degC
 * @throws PsychroException when the C library rejects an input
 */
fun tDewPointFromVapPresSi(tDryBulb: Float, vapPres: Float): Float =
    JPsychro.tDewPointFromVapPresSi(tDryBulb, vapPres)

/**
 * Dry-bulb temperature from moist-air enthalpy and humidity ratio. Precision f64.
 *
 * C function:
 * - `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip`
 *
 * @param enthalpy Enthalpy of moist air per mass of dry air, in Btu/lb
 * @param humRatio Humidity ratio, mass of water per mass of dry air, in lb/lb
 * @return Dry-bulb temperature, in degF
 * @throws PsychroException when the C library rejects an input
 */
fun tDryBulbFromEnthalpyAndHumRatioIp(enthalpy: Double, humRatio: Double): Double =
    JPsychro.tDryBulbFromEnthalpyAndHumRatioIp(enthalpy, humRatio)

/**
 * Dry-bulb temperature from moist-air enthalpy and humidity ratio. Precision f32.
 *
 * C function:
 * - `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_f32`
 *
 * @param enthalpy Enthalpy of moist air per mass of dry air, in Btu/lb
 * @param humRatio Humidity ratio, mass of water per mass of dry air, in lb/lb
 * @return Dry-bulb temperature, in degF
 * @throws PsychroException when the C library rejects an input
 */
fun tDryBulbFromEnthalpyAndHumRatioIp(enthalpy: Float, humRatio: Float): Float =
    JPsychro.tDryBulbFromEnthalpyAndHumRatioIp(enthalpy, humRatio)

/**
 * Dry-bulb temperature from moist-air enthalpy and humidity ratio. Precision f64.
 *
 * C function:
 * - `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si`
 *
 * @param enthalpy Enthalpy of moist air per mass of dry air, in J/kg
 * @param humRatio Humidity ratio, mass of water per mass of dry air, in kg/kg
 * @return Dry-bulb temperature, in degC
 * @throws PsychroException when the C library rejects an input
 */
fun tDryBulbFromEnthalpyAndHumRatioSi(enthalpy: Double, humRatio: Double): Double =
    JPsychro.tDryBulbFromEnthalpyAndHumRatioSi(enthalpy, humRatio)

/**
 * Dry-bulb temperature from moist-air enthalpy and humidity ratio. Precision f32.
 *
 * C function:
 * - `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_f32`
 *
 * @param enthalpy Enthalpy of moist air per mass of dry air, in J/kg
 * @param humRatio Humidity ratio, mass of water per mass of dry air, in kg/kg
 * @return Dry-bulb temperature, in degC
 * @throws PsychroException when the C library rejects an input
 */
fun tDryBulbFromEnthalpyAndHumRatioSi(enthalpy: Float, humRatio: Float): Float =
    JPsychro.tDryBulbFromEnthalpyAndHumRatioSi(enthalpy, humRatio)

/**
 * Dry-bulb temperature from moist-air specific volume, humidity ratio and pressure. Precision f64.
 *
 * C function:
 * - `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip`
 *
 * @param volume Specific volume of moist air per mass of dry air, in ft3/lb
 * @param humRatio Humidity ratio, mass of water per mass of dry air, in lb/lb
 * @param pressure Total (atmospheric) pressure, in psi
 * @return Dry-bulb temperature, in degF
 * @throws PsychroException when the C library rejects an input
 */
fun tDryBulbFromMoistAirVolumeAndHumRatioIp(
    volume: Double,
    humRatio: Double,
    pressure: Double,
): Double =
    JPsychro.tDryBulbFromMoistAirVolumeAndHumRatioIp(volume, humRatio, pressure)

/**
 * Dry-bulb temperature from moist-air specific volume, humidity ratio and pressure. Precision f32.
 *
 * C function:
 * - `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip_f32`
 *
 * @param volume Specific volume of moist air per mass of dry air, in ft3/lb
 * @param humRatio Humidity ratio, mass of water per mass of dry air, in lb/lb
 * @param pressure Total (atmospheric) pressure, in psi
 * @return Dry-bulb temperature, in degF
 * @throws PsychroException when the C library rejects an input
 */
fun tDryBulbFromMoistAirVolumeAndHumRatioIp(
    volume: Float,
    humRatio: Float,
    pressure: Float,
): Float =
    JPsychro.tDryBulbFromMoistAirVolumeAndHumRatioIp(volume, humRatio, pressure)

/**
 * Dry-bulb temperature from moist-air specific volume, humidity ratio and pressure. Precision f64.
 *
 * C function:
 * - `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_si`
 *
 * @param volume Specific volume of moist air per mass of dry air, in m3/kg
 * @param humRatio Humidity ratio, mass of water per mass of dry air, in kg/kg
 * @param pressure Total (atmospheric) pressure, in Pa
 * @return Dry-bulb temperature, in degC
 * @throws PsychroException when the C library rejects an input
 */
fun tDryBulbFromMoistAirVolumeAndHumRatioSi(
    volume: Double,
    humRatio: Double,
    pressure: Double,
): Double =
    JPsychro.tDryBulbFromMoistAirVolumeAndHumRatioSi(volume, humRatio, pressure)

/**
 * Dry-bulb temperature from moist-air specific volume, humidity ratio and pressure. Precision f32.
 *
 * C function:
 * - `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_si_f32`
 *
 * @param volume Specific volume of moist air per mass of dry air, in m3/kg
 * @param humRatio Humidity ratio, mass of water per mass of dry air, in kg/kg
 * @param pressure Total (atmospheric) pressure, in Pa
 * @return Dry-bulb temperature, in degC
 * @throws PsychroException when the C library rejects an input
 */
fun tDryBulbFromMoistAirVolumeAndHumRatioSi(
    volume: Float,
    humRatio: Float,
    pressure: Float,
): Float =
    JPsychro.tDryBulbFromMoistAirVolumeAndHumRatioSi(volume, humRatio, pressure)

/**
 * Convert a temperature from degrees Rankine to degrees Fahrenheit. Precision f64.
 *
 * C function:
 * - `rm_psychro_t_fahrenheit_from_t_rankine_ip`
 *
 * @param tRankine Temperature in degrees Rankine, in degR
 * @return Temperature in degrees Fahrenheit, in degF
 * @throws PsychroException when the C library rejects an input
 */
fun tFahrenheitFromTRankineIp(tRankine: Double): Double =
    JPsychro.tFahrenheitFromTRankineIp(tRankine)

/**
 * Convert a temperature from degrees Rankine to degrees Fahrenheit. Precision f32.
 *
 * C function:
 * - `rm_psychro_t_fahrenheit_from_t_rankine_ip_f32`
 *
 * @param tRankine Temperature in degrees Rankine, in degR
 * @return Temperature in degrees Fahrenheit, in degF
 * @throws PsychroException when the C library rejects an input
 */
fun tFahrenheitFromTRankineIp(tRankine: Float): Float =
    JPsychro.tFahrenheitFromTRankineIp(tRankine)

/**
 * Convert a temperature from degrees Celsius to kelvin. Precision f64.
 *
 * C function:
 * - `rm_psychro_t_kelvin_from_t_celsius_si`
 *
 * @param tCelsius Temperature in degrees Celsius, in degC
 * @return Temperature in kelvin, in K
 * @throws PsychroException when the C library rejects an input
 */
fun tKelvinFromTCelsiusSi(tCelsius: Double): Double =
    JPsychro.tKelvinFromTCelsiusSi(tCelsius)

/**
 * Convert a temperature from degrees Celsius to kelvin. Precision f32.
 *
 * C function:
 * - `rm_psychro_t_kelvin_from_t_celsius_si_f32`
 *
 * @param tCelsius Temperature in degrees Celsius, in degC
 * @return Temperature in kelvin, in K
 * @throws PsychroException when the C library rejects an input
 */
fun tKelvinFromTCelsiusSi(tCelsius: Float): Float =
    JPsychro.tKelvinFromTCelsiusSi(tCelsius)

/**
 * Convert a temperature from degrees Fahrenheit to degrees Rankine. Precision f64.
 *
 * C function:
 * - `rm_psychro_t_rankine_from_t_fahrenheit_ip`
 *
 * @param tFahrenheit Temperature in degrees Fahrenheit, in degF
 * @return Temperature in degrees Rankine, in degR
 * @throws PsychroException when the C library rejects an input
 */
fun tRankineFromTFahrenheitIp(tFahrenheit: Double): Double =
    JPsychro.tRankineFromTFahrenheitIp(tFahrenheit)

/**
 * Convert a temperature from degrees Fahrenheit to degrees Rankine. Precision f32.
 *
 * C function:
 * - `rm_psychro_t_rankine_from_t_fahrenheit_ip_f32`
 *
 * @param tFahrenheit Temperature in degrees Fahrenheit, in degF
 * @return Temperature in degrees Rankine, in degR
 * @throws PsychroException when the C library rejects an input
 */
fun tRankineFromTFahrenheitIp(tFahrenheit: Float): Float =
    JPsychro.tRankineFromTFahrenheitIp(tFahrenheit)

/**
 * Wet-bulb temperature from dry-bulb temperature, humidity ratio and pressure, by solving eqn 33 and 35. Precision f64.
 *
 * C function:
 * - `rm_psychro_t_wet_bulb_from_hum_ratio_ip`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @param humRatio Humidity ratio, mass of water per mass of dry air, in lb/lb
 * @param pressure Total (atmospheric) pressure, in psi
 * @return Wet-bulb temperature, in degF
 * @throws PsychroException when the C library rejects an input
 */
fun tWetBulbFromHumRatioIp(tDryBulb: Double, humRatio: Double, pressure: Double): Double =
    JPsychro.tWetBulbFromHumRatioIp(tDryBulb, humRatio, pressure)

/**
 * Wet-bulb temperature from dry-bulb temperature, humidity ratio and pressure, by solving eqn 33 and 35. Precision f32.
 *
 * C function:
 * - `rm_psychro_t_wet_bulb_from_hum_ratio_ip_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @param humRatio Humidity ratio, mass of water per mass of dry air, in lb/lb
 * @param pressure Total (atmospheric) pressure, in psi
 * @return Wet-bulb temperature, in degF
 * @throws PsychroException when the C library rejects an input
 */
fun tWetBulbFromHumRatioIp(tDryBulb: Float, humRatio: Float, pressure: Float): Float =
    JPsychro.tWetBulbFromHumRatioIp(tDryBulb, humRatio, pressure)

/**
 * Wet-bulb temperature from dry-bulb temperature, humidity ratio and pressure, by solving eqn 33 and 35. Precision f64.
 *
 * C function:
 * - `rm_psychro_t_wet_bulb_from_hum_ratio_si`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @param humRatio Humidity ratio, mass of water per mass of dry air, in kg/kg
 * @param pressure Total (atmospheric) pressure, in Pa
 * @return Wet-bulb temperature, in degC
 * @throws PsychroException when the C library rejects an input
 */
fun tWetBulbFromHumRatioSi(tDryBulb: Double, humRatio: Double, pressure: Double): Double =
    JPsychro.tWetBulbFromHumRatioSi(tDryBulb, humRatio, pressure)

/**
 * Wet-bulb temperature from dry-bulb temperature, humidity ratio and pressure, by solving eqn 33 and 35. Precision f32.
 *
 * C function:
 * - `rm_psychro_t_wet_bulb_from_hum_ratio_si_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @param humRatio Humidity ratio, mass of water per mass of dry air, in kg/kg
 * @param pressure Total (atmospheric) pressure, in Pa
 * @return Wet-bulb temperature, in degC
 * @throws PsychroException when the C library rejects an input
 */
fun tWetBulbFromHumRatioSi(tDryBulb: Float, humRatio: Float, pressure: Float): Float =
    JPsychro.tWetBulbFromHumRatioSi(tDryBulb, humRatio, pressure)

/**
 * Wet-bulb temperature from dry-bulb temperature, relative humidity and pressure. Precision f64.
 *
 * C function:
 * - `rm_psychro_t_wet_bulb_from_rel_hum_ip`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @param relHum Relative humidity, fraction, in 1
 * @param pressure Total (atmospheric) pressure, in psi
 * @return Wet-bulb temperature, in degF
 * @throws PsychroException when the C library rejects an input
 */
fun tWetBulbFromRelHumIp(tDryBulb: Double, relHum: Double, pressure: Double): Double =
    JPsychro.tWetBulbFromRelHumIp(tDryBulb, relHum, pressure)

/**
 * Wet-bulb temperature from dry-bulb temperature, relative humidity and pressure. Precision f32.
 *
 * C function:
 * - `rm_psychro_t_wet_bulb_from_rel_hum_ip_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @param relHum Relative humidity, fraction, in 1
 * @param pressure Total (atmospheric) pressure, in psi
 * @return Wet-bulb temperature, in degF
 * @throws PsychroException when the C library rejects an input
 */
fun tWetBulbFromRelHumIp(tDryBulb: Float, relHum: Float, pressure: Float): Float =
    JPsychro.tWetBulbFromRelHumIp(tDryBulb, relHum, pressure)

/**
 * Wet-bulb temperature from dry-bulb temperature, relative humidity and pressure. Precision f64.
 *
 * C function:
 * - `rm_psychro_t_wet_bulb_from_rel_hum_si`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @param relHum Relative humidity, fraction, in 1
 * @param pressure Total (atmospheric) pressure, in Pa
 * @return Wet-bulb temperature, in degC
 * @throws PsychroException when the C library rejects an input
 */
fun tWetBulbFromRelHumSi(tDryBulb: Double, relHum: Double, pressure: Double): Double =
    JPsychro.tWetBulbFromRelHumSi(tDryBulb, relHum, pressure)

/**
 * Wet-bulb temperature from dry-bulb temperature, relative humidity and pressure. Precision f32.
 *
 * C function:
 * - `rm_psychro_t_wet_bulb_from_rel_hum_si_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @param relHum Relative humidity, fraction, in 1
 * @param pressure Total (atmospheric) pressure, in Pa
 * @return Wet-bulb temperature, in degC
 * @throws PsychroException when the C library rejects an input
 */
fun tWetBulbFromRelHumSi(tDryBulb: Float, relHum: Float, pressure: Float): Float =
    JPsychro.tWetBulbFromRelHumSi(tDryBulb, relHum, pressure)

/**
 * Wet-bulb temperature from dry-bulb and dew-point temperatures and pressure. Precision f64.
 *
 * C function:
 * - `rm_psychro_t_wet_bulb_from_t_dew_point_ip`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @param tDewPoint Dew-point temperature, in degF
 * @param pressure Total (atmospheric) pressure, in psi
 * @return Wet-bulb temperature, in degF
 * @throws PsychroException when the C library rejects an input
 */
fun tWetBulbFromTDewPointIp(
    tDryBulb: Double,
    tDewPoint: Double,
    pressure: Double,
): Double =
    JPsychro.tWetBulbFromTDewPointIp(tDryBulb, tDewPoint, pressure)

/**
 * Wet-bulb temperature from dry-bulb and dew-point temperatures and pressure. Precision f32.
 *
 * C function:
 * - `rm_psychro_t_wet_bulb_from_t_dew_point_ip_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @param tDewPoint Dew-point temperature, in degF
 * @param pressure Total (atmospheric) pressure, in psi
 * @return Wet-bulb temperature, in degF
 * @throws PsychroException when the C library rejects an input
 */
fun tWetBulbFromTDewPointIp(tDryBulb: Float, tDewPoint: Float, pressure: Float): Float =
    JPsychro.tWetBulbFromTDewPointIp(tDryBulb, tDewPoint, pressure)

/**
 * Wet-bulb temperature from dry-bulb and dew-point temperatures and pressure. Precision f64.
 *
 * C function:
 * - `rm_psychro_t_wet_bulb_from_t_dew_point_si`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @param tDewPoint Dew-point temperature, in degC
 * @param pressure Total (atmospheric) pressure, in Pa
 * @return Wet-bulb temperature, in degC
 * @throws PsychroException when the C library rejects an input
 */
fun tWetBulbFromTDewPointSi(
    tDryBulb: Double,
    tDewPoint: Double,
    pressure: Double,
): Double =
    JPsychro.tWetBulbFromTDewPointSi(tDryBulb, tDewPoint, pressure)

/**
 * Wet-bulb temperature from dry-bulb and dew-point temperatures and pressure. Precision f32.
 *
 * C function:
 * - `rm_psychro_t_wet_bulb_from_t_dew_point_si_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @param tDewPoint Dew-point temperature, in degC
 * @param pressure Total (atmospheric) pressure, in Pa
 * @return Wet-bulb temperature, in degC
 * @throws PsychroException when the C library rejects an input
 */
fun tWetBulbFromTDewPointSi(tDryBulb: Float, tDewPoint: Float, pressure: Float): Float =
    JPsychro.tWetBulbFromTDewPointSi(tDryBulb, tDewPoint, pressure)

/**
 * Vapour pressure from humidity ratio and total pressure. Precision f64.
 *
 * C function:
 * - `rm_psychro_vap_pres_from_hum_ratio_ip`
 *
 * @param humRatio Humidity ratio, mass of water per mass of dry air, in lb/lb
 * @param pressure Total (atmospheric) pressure, in psi
 * @return Partial pressure of water vapour in moist air, in psi
 * @throws PsychroException when the C library rejects an input
 */
fun vapPresFromHumRatioIp(humRatio: Double, pressure: Double): Double =
    JPsychro.vapPresFromHumRatioIp(humRatio, pressure)

/**
 * Vapour pressure from humidity ratio and total pressure. Precision f32.
 *
 * C function:
 * - `rm_psychro_vap_pres_from_hum_ratio_ip_f32`
 *
 * @param humRatio Humidity ratio, mass of water per mass of dry air, in lb/lb
 * @param pressure Total (atmospheric) pressure, in psi
 * @return Partial pressure of water vapour in moist air, in psi
 * @throws PsychroException when the C library rejects an input
 */
fun vapPresFromHumRatioIp(humRatio: Float, pressure: Float): Float =
    JPsychro.vapPresFromHumRatioIp(humRatio, pressure)

/**
 * Vapour pressure from humidity ratio and total pressure. Precision f64.
 *
 * C function:
 * - `rm_psychro_vap_pres_from_hum_ratio_si`
 *
 * @param humRatio Humidity ratio, mass of water per mass of dry air, in kg/kg
 * @param pressure Total (atmospheric) pressure, in Pa
 * @return Partial pressure of water vapour in moist air, in Pa
 * @throws PsychroException when the C library rejects an input
 */
fun vapPresFromHumRatioSi(humRatio: Double, pressure: Double): Double =
    JPsychro.vapPresFromHumRatioSi(humRatio, pressure)

/**
 * Vapour pressure from humidity ratio and total pressure. Precision f32.
 *
 * C function:
 * - `rm_psychro_vap_pres_from_hum_ratio_si_f32`
 *
 * @param humRatio Humidity ratio, mass of water per mass of dry air, in kg/kg
 * @param pressure Total (atmospheric) pressure, in Pa
 * @return Partial pressure of water vapour in moist air, in Pa
 * @throws PsychroException when the C library rejects an input
 */
fun vapPresFromHumRatioSi(humRatio: Float, pressure: Float): Float =
    JPsychro.vapPresFromHumRatioSi(humRatio, pressure)

/**
 * Partial pressure of water vapour from dry-bulb temperature and relative humidity. Precision f64.
 *
 * C function:
 * - `rm_psychro_vap_pres_from_rel_hum_ip`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @param relHum Relative humidity, fraction, in 1
 * @return Partial pressure of water vapour in moist air, in psi
 * @throws PsychroException when the C library rejects an input
 */
fun vapPresFromRelHumIp(tDryBulb: Double, relHum: Double): Double =
    JPsychro.vapPresFromRelHumIp(tDryBulb, relHum)

/**
 * Partial pressure of water vapour from dry-bulb temperature and relative humidity. Precision f32.
 *
 * C function:
 * - `rm_psychro_vap_pres_from_rel_hum_ip_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @param relHum Relative humidity, fraction, in 1
 * @return Partial pressure of water vapour in moist air, in psi
 * @throws PsychroException when the C library rejects an input
 */
fun vapPresFromRelHumIp(tDryBulb: Float, relHum: Float): Float =
    JPsychro.vapPresFromRelHumIp(tDryBulb, relHum)

/**
 * Partial pressure of water vapour from dry-bulb temperature and relative humidity. Precision f64.
 *
 * C function:
 * - `rm_psychro_vap_pres_from_rel_hum_si`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @param relHum Relative humidity, fraction, in 1
 * @return Partial pressure of water vapour in moist air, in Pa
 * @throws PsychroException when the C library rejects an input
 */
fun vapPresFromRelHumSi(tDryBulb: Double, relHum: Double): Double =
    JPsychro.vapPresFromRelHumSi(tDryBulb, relHum)

/**
 * Partial pressure of water vapour from dry-bulb temperature and relative humidity. Precision f32.
 *
 * C function:
 * - `rm_psychro_vap_pres_from_rel_hum_si_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @param relHum Relative humidity, fraction, in 1
 * @return Partial pressure of water vapour in moist air, in Pa
 * @throws PsychroException when the C library rejects an input
 */
fun vapPresFromRelHumSi(tDryBulb: Float, relHum: Float): Float =
    JPsychro.vapPresFromRelHumSi(tDryBulb, relHum)

/**
 * Vapour pressure from dew-point temperature (the saturation pressure at the dew point). Precision f64.
 *
 * C function:
 * - `rm_psychro_vap_pres_from_t_dew_point_ip`
 *
 * @param tDewPoint Dew-point temperature, in degF
 * @return Partial pressure of water vapour in moist air, in psi
 * @throws PsychroException when the C library rejects an input
 */
fun vapPresFromTDewPointIp(tDewPoint: Double): Double =
    JPsychro.vapPresFromTDewPointIp(tDewPoint)

/**
 * Vapour pressure from dew-point temperature (the saturation pressure at the dew point). Precision f32.
 *
 * C function:
 * - `rm_psychro_vap_pres_from_t_dew_point_ip_f32`
 *
 * @param tDewPoint Dew-point temperature, in degF
 * @return Partial pressure of water vapour in moist air, in psi
 * @throws PsychroException when the C library rejects an input
 */
fun vapPresFromTDewPointIp(tDewPoint: Float): Float =
    JPsychro.vapPresFromTDewPointIp(tDewPoint)

/**
 * Vapour pressure from dew-point temperature (the saturation pressure at the dew point). Precision f64.
 *
 * C function:
 * - `rm_psychro_vap_pres_from_t_dew_point_si`
 *
 * @param tDewPoint Dew-point temperature, in degC
 * @return Partial pressure of water vapour in moist air, in Pa
 * @throws PsychroException when the C library rejects an input
 */
fun vapPresFromTDewPointSi(tDewPoint: Double): Double =
    JPsychro.vapPresFromTDewPointSi(tDewPoint)

/**
 * Vapour pressure from dew-point temperature (the saturation pressure at the dew point). Precision f32.
 *
 * C function:
 * - `rm_psychro_vap_pres_from_t_dew_point_si_f32`
 *
 * @param tDewPoint Dew-point temperature, in degC
 * @return Partial pressure of water vapour in moist air, in Pa
 * @throws PsychroException when the C library rejects an input
 */
fun vapPresFromTDewPointSi(tDewPoint: Float): Float =
    JPsychro.vapPresFromTDewPointSi(tDewPoint)

/**
 * Vapour pressure deficit: saturation pressure minus actual vapour pressure. Precision f64.
 *
 * C function:
 * - `rm_psychro_vapor_pressure_deficit_ip`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @param humRatio Humidity ratio, mass of water per mass of dry air, in lb/lb
 * @param pressure Total (atmospheric) pressure, in psi
 * @return Vapour pressure deficit, in psi
 * @throws PsychroException when the C library rejects an input
 */
fun vaporPressureDeficitIp(tDryBulb: Double, humRatio: Double, pressure: Double): Double =
    JPsychro.vaporPressureDeficitIp(tDryBulb, humRatio, pressure)

/**
 * Vapour pressure deficit: saturation pressure minus actual vapour pressure. Precision f32.
 *
 * C function:
 * - `rm_psychro_vapor_pressure_deficit_ip_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degF
 * @param humRatio Humidity ratio, mass of water per mass of dry air, in lb/lb
 * @param pressure Total (atmospheric) pressure, in psi
 * @return Vapour pressure deficit, in psi
 * @throws PsychroException when the C library rejects an input
 */
fun vaporPressureDeficitIp(tDryBulb: Float, humRatio: Float, pressure: Float): Float =
    JPsychro.vaporPressureDeficitIp(tDryBulb, humRatio, pressure)

/**
 * Vapour pressure deficit: saturation pressure minus actual vapour pressure. Precision f64.
 *
 * C function:
 * - `rm_psychro_vapor_pressure_deficit_si`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @param humRatio Humidity ratio, mass of water per mass of dry air, in kg/kg
 * @param pressure Total (atmospheric) pressure, in Pa
 * @return Vapour pressure deficit, in Pa
 * @throws PsychroException when the C library rejects an input
 */
fun vaporPressureDeficitSi(tDryBulb: Double, humRatio: Double, pressure: Double): Double =
    JPsychro.vaporPressureDeficitSi(tDryBulb, humRatio, pressure)

/**
 * Vapour pressure deficit: saturation pressure minus actual vapour pressure. Precision f32.
 *
 * C function:
 * - `rm_psychro_vapor_pressure_deficit_si_f32`
 *
 * @param tDryBulb Dry-bulb temperature, in degC
 * @param humRatio Humidity ratio, mass of water per mass of dry air, in kg/kg
 * @param pressure Total (atmospheric) pressure, in Pa
 * @return Vapour pressure deficit, in Pa
 * @throws PsychroException when the C library rejects an input
 */
fun vaporPressureDeficitSi(tDryBulb: Float, humRatio: Float, pressure: Float): Float =
    JPsychro.vaporPressureDeficitSi(tDryBulb, humRatio, pressure)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @param relHum measured input in the plain unit
 * @param pressure measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun calcFromRelHumIp(
    tDryBulb: Measured,
    relHum: Measured,
    pressure: Measured,
): JPsychro.CalcFromRelHumMeasured =
    JPsychro.calcFromRelHumIp(tDryBulb, relHum, pressure)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_calc_from_rel_hum_ip_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun calcFromRelHumIpPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): JPsychro.CalcFromRelHumMeasured =
    JPsychro.calcFromRelHumIpPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @param relHum measured input in the plain unit
 * @param pressure measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun calcFromRelHumSi(
    tDryBulb: Measured,
    relHum: Measured,
    pressure: Measured,
): JPsychro.CalcFromRelHumMeasured =
    JPsychro.calcFromRelHumSi(tDryBulb, relHum, pressure)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_calc_from_rel_hum_si_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun calcFromRelHumSiPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): JPsychro.CalcFromRelHumMeasured =
    JPsychro.calcFromRelHumSiPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @param tDewPoint measured input in the plain unit
 * @param pressure measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun calcFromTDewPointIp(
    tDryBulb: Measured,
    tDewPoint: Measured,
    pressure: Measured,
): JPsychro.CalcFromTDewPointMeasured =
    JPsychro.calcFromTDewPointIp(tDryBulb, tDewPoint, pressure)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_calc_from_t_dew_point_ip_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun calcFromTDewPointIpPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): JPsychro.CalcFromTDewPointMeasured =
    JPsychro.calcFromTDewPointIpPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @param tDewPoint measured input in the plain unit
 * @param pressure measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun calcFromTDewPointSi(
    tDryBulb: Measured,
    tDewPoint: Measured,
    pressure: Measured,
): JPsychro.CalcFromTDewPointMeasured =
    JPsychro.calcFromTDewPointSi(tDryBulb, tDewPoint, pressure)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_calc_from_t_dew_point_si_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun calcFromTDewPointSiPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): JPsychro.CalcFromTDewPointMeasured =
    JPsychro.calcFromTDewPointSiPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @param tWetBulb measured input in the plain unit
 * @param pressure measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun calcFromTWetBulbIp(
    tDryBulb: Measured,
    tWetBulb: Measured,
    pressure: Measured,
): JPsychro.CalcFromTWetBulbMeasured =
    JPsychro.calcFromTWetBulbIp(tDryBulb, tWetBulb, pressure)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_calc_from_t_wet_bulb_ip_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun calcFromTWetBulbIpPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): JPsychro.CalcFromTWetBulbMeasured =
    JPsychro.calcFromTWetBulbIpPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @param tWetBulb measured input in the plain unit
 * @param pressure measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun calcFromTWetBulbSi(
    tDryBulb: Measured,
    tWetBulb: Measured,
    pressure: Measured,
): JPsychro.CalcFromTWetBulbMeasured =
    JPsychro.calcFromTWetBulbSi(tDryBulb, tWetBulb, pressure)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_calc_from_t_wet_bulb_si_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun calcFromTWetBulbSiPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): JPsychro.CalcFromTWetBulbMeasured =
    JPsychro.calcFromTWetBulbSiPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @param humRatio measured input in the plain unit
 * @param pressure measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun degreeOfSaturationIp(
    tDryBulb: Measured,
    humRatio: Measured,
    pressure: Measured,
): MeasuredResult =
    JPsychro.degreeOfSaturationIp(tDryBulb, humRatio, pressure)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_degree_of_saturation_ip_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun degreeOfSaturationIpPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.degreeOfSaturationIpPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @param humRatio measured input in the plain unit
 * @param pressure measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun degreeOfSaturationSi(
    tDryBulb: Measured,
    humRatio: Measured,
    pressure: Measured,
): MeasuredResult =
    JPsychro.degreeOfSaturationSi(tDryBulb, humRatio, pressure)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_degree_of_saturation_si_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun degreeOfSaturationSiPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.degreeOfSaturationSiPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @param pressure measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun dryAirDensityIp(tDryBulb: Measured, pressure: Measured): MeasuredResult =
    JPsychro.dryAirDensityIp(tDryBulb, pressure)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_dry_air_density_ip_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun dryAirDensityIpPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.dryAirDensityIpPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @param pressure measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun dryAirDensitySi(tDryBulb: Measured, pressure: Measured): MeasuredResult =
    JPsychro.dryAirDensitySi(tDryBulb, pressure)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_dry_air_density_si_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun dryAirDensitySiPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.dryAirDensitySiPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun dryAirEnthalpyIp(tDryBulb: Measured): MeasuredResult =
    JPsychro.dryAirEnthalpyIp(tDryBulb)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_dry_air_enthalpy_ip_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun dryAirEnthalpyIpPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.dryAirEnthalpyIpPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun dryAirEnthalpySi(tDryBulb: Measured): MeasuredResult =
    JPsychro.dryAirEnthalpySi(tDryBulb)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_dry_air_enthalpy_si_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun dryAirEnthalpySiPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.dryAirEnthalpySiPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @param pressure measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun dryAirVolumeIp(tDryBulb: Measured, pressure: Measured): MeasuredResult =
    JPsychro.dryAirVolumeIp(tDryBulb, pressure)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_dry_air_volume_ip_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun dryAirVolumeIpPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.dryAirVolumeIpPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @param pressure measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun dryAirVolumeSi(tDryBulb: Measured, pressure: Measured): MeasuredResult =
    JPsychro.dryAirVolumeSi(tDryBulb, pressure)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_dry_air_volume_si_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun dryAirVolumeSiPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.dryAirVolumeSiPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param enthalpy measured input in the plain unit
 * @param tDryBulb measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun humRatioFromEnthalpyAndTDryBulbIp(
    enthalpy: Measured,
    tDryBulb: Measured,
): MeasuredResult =
    JPsychro.humRatioFromEnthalpyAndTDryBulbIp(enthalpy, tDryBulb)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_ip_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun humRatioFromEnthalpyAndTDryBulbIpPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.humRatioFromEnthalpyAndTDryBulbIpPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param enthalpy measured input in the plain unit
 * @param tDryBulb measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun humRatioFromEnthalpyAndTDryBulbSi(
    enthalpy: Measured,
    tDryBulb: Measured,
): MeasuredResult =
    JPsychro.humRatioFromEnthalpyAndTDryBulbSi(enthalpy, tDryBulb)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_si_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun humRatioFromEnthalpyAndTDryBulbSiPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.humRatioFromEnthalpyAndTDryBulbSiPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @param relHum measured input in the plain unit
 * @param pressure measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun humRatioFromRelHumIp(
    tDryBulb: Measured,
    relHum: Measured,
    pressure: Measured,
): MeasuredResult =
    JPsychro.humRatioFromRelHumIp(tDryBulb, relHum, pressure)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_hum_ratio_from_rel_hum_ip_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun humRatioFromRelHumIpPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.humRatioFromRelHumIpPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @param relHum measured input in the plain unit
 * @param pressure measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun humRatioFromRelHumSi(
    tDryBulb: Measured,
    relHum: Measured,
    pressure: Measured,
): MeasuredResult =
    JPsychro.humRatioFromRelHumSi(tDryBulb, relHum, pressure)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_hum_ratio_from_rel_hum_si_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun humRatioFromRelHumSiPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.humRatioFromRelHumSiPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param specificHum measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun humRatioFromSpecificHumIp(specificHum: Measured): MeasuredResult =
    JPsychro.humRatioFromSpecificHumIp(specificHum)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_hum_ratio_from_specific_hum_ip_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun humRatioFromSpecificHumIpPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.humRatioFromSpecificHumIpPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param specificHum measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun humRatioFromSpecificHumSi(specificHum: Measured): MeasuredResult =
    JPsychro.humRatioFromSpecificHumSi(specificHum)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_hum_ratio_from_specific_hum_si_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun humRatioFromSpecificHumSiPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.humRatioFromSpecificHumSiPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDewPoint measured input in the plain unit
 * @param pressure measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun humRatioFromTDewPointIp(tDewPoint: Measured, pressure: Measured): MeasuredResult =
    JPsychro.humRatioFromTDewPointIp(tDewPoint, pressure)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_hum_ratio_from_t_dew_point_ip_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun humRatioFromTDewPointIpPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.humRatioFromTDewPointIpPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDewPoint measured input in the plain unit
 * @param pressure measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun humRatioFromTDewPointSi(tDewPoint: Measured, pressure: Measured): MeasuredResult =
    JPsychro.humRatioFromTDewPointSi(tDewPoint, pressure)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_hum_ratio_from_t_dew_point_si_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun humRatioFromTDewPointSiPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.humRatioFromTDewPointSiPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @param tWetBulb measured input in the plain unit
 * @param pressure measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun humRatioFromTWetBulbIp(
    tDryBulb: Measured,
    tWetBulb: Measured,
    pressure: Measured,
): MeasuredResult =
    JPsychro.humRatioFromTWetBulbIp(tDryBulb, tWetBulb, pressure)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_hum_ratio_from_t_wet_bulb_ip_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun humRatioFromTWetBulbIpPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.humRatioFromTWetBulbIpPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @param tWetBulb measured input in the plain unit
 * @param pressure measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun humRatioFromTWetBulbSi(
    tDryBulb: Measured,
    tWetBulb: Measured,
    pressure: Measured,
): MeasuredResult =
    JPsychro.humRatioFromTWetBulbSi(tDryBulb, tWetBulb, pressure)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_hum_ratio_from_t_wet_bulb_si_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun humRatioFromTWetBulbSiPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.humRatioFromTWetBulbSiPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param vapPres measured input in the plain unit
 * @param pressure measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun humRatioFromVapPresIp(vapPres: Measured, pressure: Measured): MeasuredResult =
    JPsychro.humRatioFromVapPresIp(vapPres, pressure)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_hum_ratio_from_vap_pres_ip_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun humRatioFromVapPresIpPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.humRatioFromVapPresIpPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param vapPres measured input in the plain unit
 * @param pressure measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun humRatioFromVapPresSi(vapPres: Measured, pressure: Measured): MeasuredResult =
    JPsychro.humRatioFromVapPresSi(vapPres, pressure)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_hum_ratio_from_vap_pres_si_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun humRatioFromVapPresSiPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.humRatioFromVapPresSiPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @param humRatio measured input in the plain unit
 * @param pressure measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun moistAirDensityIp(
    tDryBulb: Measured,
    humRatio: Measured,
    pressure: Measured,
): MeasuredResult =
    JPsychro.moistAirDensityIp(tDryBulb, humRatio, pressure)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_moist_air_density_ip_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun moistAirDensityIpPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.moistAirDensityIpPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @param humRatio measured input in the plain unit
 * @param pressure measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun moistAirDensitySi(
    tDryBulb: Measured,
    humRatio: Measured,
    pressure: Measured,
): MeasuredResult =
    JPsychro.moistAirDensitySi(tDryBulb, humRatio, pressure)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_moist_air_density_si_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun moistAirDensitySiPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.moistAirDensitySiPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @param humRatio measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun moistAirEnthalpyIp(tDryBulb: Measured, humRatio: Measured): MeasuredResult =
    JPsychro.moistAirEnthalpyIp(tDryBulb, humRatio)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_moist_air_enthalpy_ip_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun moistAirEnthalpyIpPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.moistAirEnthalpyIpPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @param humRatio measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun moistAirEnthalpySi(tDryBulb: Measured, humRatio: Measured): MeasuredResult =
    JPsychro.moistAirEnthalpySi(tDryBulb, humRatio)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_moist_air_enthalpy_si_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun moistAirEnthalpySiPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.moistAirEnthalpySiPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @param humRatio measured input in the plain unit
 * @param pressure measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun moistAirVolumeIp(
    tDryBulb: Measured,
    humRatio: Measured,
    pressure: Measured,
): MeasuredResult =
    JPsychro.moistAirVolumeIp(tDryBulb, humRatio, pressure)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_moist_air_volume_ip_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun moistAirVolumeIpPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.moistAirVolumeIpPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @param humRatio measured input in the plain unit
 * @param pressure measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun moistAirVolumeSi(
    tDryBulb: Measured,
    humRatio: Measured,
    pressure: Measured,
): MeasuredResult =
    JPsychro.moistAirVolumeSi(tDryBulb, humRatio, pressure)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_moist_air_volume_si_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun moistAirVolumeSiPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.moistAirVolumeSiPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @param humRatio measured input in the plain unit
 * @param pressure measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun relHumFromHumRatioIp(
    tDryBulb: Measured,
    humRatio: Measured,
    pressure: Measured,
): MeasuredResult =
    JPsychro.relHumFromHumRatioIp(tDryBulb, humRatio, pressure)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_rel_hum_from_hum_ratio_ip_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun relHumFromHumRatioIpPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.relHumFromHumRatioIpPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @param humRatio measured input in the plain unit
 * @param pressure measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun relHumFromHumRatioSi(
    tDryBulb: Measured,
    humRatio: Measured,
    pressure: Measured,
): MeasuredResult =
    JPsychro.relHumFromHumRatioSi(tDryBulb, humRatio, pressure)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_rel_hum_from_hum_ratio_si_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun relHumFromHumRatioSiPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.relHumFromHumRatioSiPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @param tDewPoint measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun relHumFromTDewPointIp(tDryBulb: Measured, tDewPoint: Measured): MeasuredResult =
    JPsychro.relHumFromTDewPointIp(tDryBulb, tDewPoint)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_rel_hum_from_t_dew_point_ip_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun relHumFromTDewPointIpPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.relHumFromTDewPointIpPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @param tDewPoint measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun relHumFromTDewPointSi(tDryBulb: Measured, tDewPoint: Measured): MeasuredResult =
    JPsychro.relHumFromTDewPointSi(tDryBulb, tDewPoint)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_rel_hum_from_t_dew_point_si_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun relHumFromTDewPointSiPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.relHumFromTDewPointSiPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @param tWetBulb measured input in the plain unit
 * @param pressure measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun relHumFromTWetBulbIp(
    tDryBulb: Measured,
    tWetBulb: Measured,
    pressure: Measured,
): MeasuredResult =
    JPsychro.relHumFromTWetBulbIp(tDryBulb, tWetBulb, pressure)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_rel_hum_from_t_wet_bulb_ip_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun relHumFromTWetBulbIpPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.relHumFromTWetBulbIpPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @param tWetBulb measured input in the plain unit
 * @param pressure measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun relHumFromTWetBulbSi(
    tDryBulb: Measured,
    tWetBulb: Measured,
    pressure: Measured,
): MeasuredResult =
    JPsychro.relHumFromTWetBulbSi(tDryBulb, tWetBulb, pressure)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_rel_hum_from_t_wet_bulb_si_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun relHumFromTWetBulbSiPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.relHumFromTWetBulbSiPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @param vapPres measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun relHumFromVapPresIp(tDryBulb: Measured, vapPres: Measured): MeasuredResult =
    JPsychro.relHumFromVapPresIp(tDryBulb, vapPres)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_rel_hum_from_vap_pres_ip_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun relHumFromVapPresIpPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.relHumFromVapPresIpPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @param vapPres measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun relHumFromVapPresSi(tDryBulb: Measured, vapPres: Measured): MeasuredResult =
    JPsychro.relHumFromVapPresSi(tDryBulb, vapPres)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_rel_hum_from_vap_pres_si_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun relHumFromVapPresSiPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.relHumFromVapPresSiPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @param pressure measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun satAirEnthalpyIp(tDryBulb: Measured, pressure: Measured): MeasuredResult =
    JPsychro.satAirEnthalpyIp(tDryBulb, pressure)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_sat_air_enthalpy_ip_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun satAirEnthalpyIpPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.satAirEnthalpyIpPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @param pressure measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun satAirEnthalpySi(tDryBulb: Measured, pressure: Measured): MeasuredResult =
    JPsychro.satAirEnthalpySi(tDryBulb, pressure)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_sat_air_enthalpy_si_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun satAirEnthalpySiPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.satAirEnthalpySiPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @param pressure measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun satHumRatioIp(tDryBulb: Measured, pressure: Measured): MeasuredResult =
    JPsychro.satHumRatioIp(tDryBulb, pressure)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_sat_hum_ratio_ip_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun satHumRatioIpPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.satHumRatioIpPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @param pressure measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun satHumRatioSi(tDryBulb: Measured, pressure: Measured): MeasuredResult =
    JPsychro.satHumRatioSi(tDryBulb, pressure)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_sat_hum_ratio_si_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun satHumRatioSiPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.satHumRatioSiPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun satVapPresIp(tDryBulb: Measured): MeasuredResult =
    JPsychro.satVapPresIp(tDryBulb)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_sat_vap_pres_ip_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun satVapPresIpPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.satVapPresIpPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun satVapPresSi(tDryBulb: Measured): MeasuredResult =
    JPsychro.satVapPresSi(tDryBulb)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_sat_vap_pres_si_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun satVapPresSiPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.satVapPresSiPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param stationPressure measured input in the plain unit
 * @param altitude measured input in the plain unit
 * @param tDryBulb measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun seaLevelPressureIp(
    stationPressure: Measured,
    altitude: Measured,
    tDryBulb: Measured,
): MeasuredResult =
    JPsychro.seaLevelPressureIp(stationPressure, altitude, tDryBulb)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_sea_level_pressure_ip_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun seaLevelPressureIpPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.seaLevelPressureIpPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param stationPressure measured input in the plain unit
 * @param altitude measured input in the plain unit
 * @param tDryBulb measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun seaLevelPressureSi(
    stationPressure: Measured,
    altitude: Measured,
    tDryBulb: Measured,
): MeasuredResult =
    JPsychro.seaLevelPressureSi(stationPressure, altitude, tDryBulb)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_sea_level_pressure_si_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun seaLevelPressureSiPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.seaLevelPressureSiPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param humRatio measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun specificHumFromHumRatioIp(humRatio: Measured): MeasuredResult =
    JPsychro.specificHumFromHumRatioIp(humRatio)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_specific_hum_from_hum_ratio_ip_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun specificHumFromHumRatioIpPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.specificHumFromHumRatioIpPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param humRatio measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun specificHumFromHumRatioSi(humRatio: Measured): MeasuredResult =
    JPsychro.specificHumFromHumRatioSi(humRatio)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_specific_hum_from_hum_ratio_si_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun specificHumFromHumRatioSiPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.specificHumFromHumRatioSiPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param altitude measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun standardAtmPressureIp(altitude: Measured): MeasuredResult =
    JPsychro.standardAtmPressureIp(altitude)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_standard_atm_pressure_ip_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun standardAtmPressureIpPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.standardAtmPressureIpPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param altitude measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun standardAtmPressureSi(altitude: Measured): MeasuredResult =
    JPsychro.standardAtmPressureSi(altitude)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_standard_atm_pressure_si_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun standardAtmPressureSiPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.standardAtmPressureSiPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param altitude measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun standardAtmTemperatureIp(altitude: Measured): MeasuredResult =
    JPsychro.standardAtmTemperatureIp(altitude)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_standard_atm_temperature_ip_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun standardAtmTemperatureIpPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.standardAtmTemperatureIpPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param altitude measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun standardAtmTemperatureSi(altitude: Measured): MeasuredResult =
    JPsychro.standardAtmTemperatureSi(altitude)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_standard_atm_temperature_si_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun standardAtmTemperatureSiPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.standardAtmTemperatureSiPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param seaLevelPressure measured input in the plain unit
 * @param altitude measured input in the plain unit
 * @param tDryBulb measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun stationPressureIp(
    seaLevelPressure: Measured,
    altitude: Measured,
    tDryBulb: Measured,
): MeasuredResult =
    JPsychro.stationPressureIp(seaLevelPressure, altitude, tDryBulb)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_station_pressure_ip_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun stationPressureIpPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.stationPressureIpPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param seaLevelPressure measured input in the plain unit
 * @param altitude measured input in the plain unit
 * @param tDryBulb measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun stationPressureSi(
    seaLevelPressure: Measured,
    altitude: Measured,
    tDryBulb: Measured,
): MeasuredResult =
    JPsychro.stationPressureSi(seaLevelPressure, altitude, tDryBulb)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_station_pressure_si_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun stationPressureSiPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.stationPressureSiPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tKelvin measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun tCelsiusFromTKelvinSi(tKelvin: Measured): MeasuredResult =
    JPsychro.tCelsiusFromTKelvinSi(tKelvin)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_t_celsius_from_t_kelvin_si_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun tCelsiusFromTKelvinSiPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.tCelsiusFromTKelvinSiPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @param humRatio measured input in the plain unit
 * @param pressure measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun tDewPointFromHumRatioIp(
    tDryBulb: Measured,
    humRatio: Measured,
    pressure: Measured,
): MeasuredResult =
    JPsychro.tDewPointFromHumRatioIp(tDryBulb, humRatio, pressure)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_t_dew_point_from_hum_ratio_ip_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun tDewPointFromHumRatioIpPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.tDewPointFromHumRatioIpPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @param humRatio measured input in the plain unit
 * @param pressure measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun tDewPointFromHumRatioSi(
    tDryBulb: Measured,
    humRatio: Measured,
    pressure: Measured,
): MeasuredResult =
    JPsychro.tDewPointFromHumRatioSi(tDryBulb, humRatio, pressure)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_t_dew_point_from_hum_ratio_si_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun tDewPointFromHumRatioSiPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.tDewPointFromHumRatioSiPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @param relHum measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun tDewPointFromRelHumIp(tDryBulb: Measured, relHum: Measured): MeasuredResult =
    JPsychro.tDewPointFromRelHumIp(tDryBulb, relHum)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_t_dew_point_from_rel_hum_ip_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun tDewPointFromRelHumIpPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.tDewPointFromRelHumIpPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @param relHum measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun tDewPointFromRelHumSi(tDryBulb: Measured, relHum: Measured): MeasuredResult =
    JPsychro.tDewPointFromRelHumSi(tDryBulb, relHum)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_t_dew_point_from_rel_hum_si_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun tDewPointFromRelHumSiPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.tDewPointFromRelHumSiPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @param tWetBulb measured input in the plain unit
 * @param pressure measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun tDewPointFromTWetBulbIp(
    tDryBulb: Measured,
    tWetBulb: Measured,
    pressure: Measured,
): MeasuredResult =
    JPsychro.tDewPointFromTWetBulbIp(tDryBulb, tWetBulb, pressure)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_t_dew_point_from_t_wet_bulb_ip_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun tDewPointFromTWetBulbIpPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.tDewPointFromTWetBulbIpPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @param tWetBulb measured input in the plain unit
 * @param pressure measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun tDewPointFromTWetBulbSi(
    tDryBulb: Measured,
    tWetBulb: Measured,
    pressure: Measured,
): MeasuredResult =
    JPsychro.tDewPointFromTWetBulbSi(tDryBulb, tWetBulb, pressure)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_t_dew_point_from_t_wet_bulb_si_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun tDewPointFromTWetBulbSiPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.tDewPointFromTWetBulbSiPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @param vapPres measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun tDewPointFromVapPresIp(tDryBulb: Measured, vapPres: Measured): MeasuredResult =
    JPsychro.tDewPointFromVapPresIp(tDryBulb, vapPres)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_t_dew_point_from_vap_pres_ip_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun tDewPointFromVapPresIpPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.tDewPointFromVapPresIpPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @param vapPres measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun tDewPointFromVapPresSi(tDryBulb: Measured, vapPres: Measured): MeasuredResult =
    JPsychro.tDewPointFromVapPresSi(tDryBulb, vapPres)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_t_dew_point_from_vap_pres_si_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun tDewPointFromVapPresSiPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.tDewPointFromVapPresSiPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param enthalpy measured input in the plain unit
 * @param humRatio measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun tDryBulbFromEnthalpyAndHumRatioIp(
    enthalpy: Measured,
    humRatio: Measured,
): MeasuredResult =
    JPsychro.tDryBulbFromEnthalpyAndHumRatioIp(enthalpy, humRatio)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun tDryBulbFromEnthalpyAndHumRatioIpPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.tDryBulbFromEnthalpyAndHumRatioIpPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param enthalpy measured input in the plain unit
 * @param humRatio measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun tDryBulbFromEnthalpyAndHumRatioSi(
    enthalpy: Measured,
    humRatio: Measured,
): MeasuredResult =
    JPsychro.tDryBulbFromEnthalpyAndHumRatioSi(enthalpy, humRatio)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun tDryBulbFromEnthalpyAndHumRatioSiPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.tDryBulbFromEnthalpyAndHumRatioSiPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param volume measured input in the plain unit
 * @param humRatio measured input in the plain unit
 * @param pressure measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun tDryBulbFromMoistAirVolumeAndHumRatioIp(
    volume: Measured,
    humRatio: Measured,
    pressure: Measured,
): MeasuredResult =
    JPsychro.tDryBulbFromMoistAirVolumeAndHumRatioIp(volume, humRatio, pressure)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun tDryBulbFromMoistAirVolumeAndHumRatioIpPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.tDryBulbFromMoistAirVolumeAndHumRatioIpPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param volume measured input in the plain unit
 * @param humRatio measured input in the plain unit
 * @param pressure measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun tDryBulbFromMoistAirVolumeAndHumRatioSi(
    volume: Measured,
    humRatio: Measured,
    pressure: Measured,
): MeasuredResult =
    JPsychro.tDryBulbFromMoistAirVolumeAndHumRatioSi(volume, humRatio, pressure)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_si_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun tDryBulbFromMoistAirVolumeAndHumRatioSiPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.tDryBulbFromMoistAirVolumeAndHumRatioSiPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tRankine measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun tFahrenheitFromTRankineIp(tRankine: Measured): MeasuredResult =
    JPsychro.tFahrenheitFromTRankineIp(tRankine)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_t_fahrenheit_from_t_rankine_ip_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun tFahrenheitFromTRankineIpPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.tFahrenheitFromTRankineIpPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tCelsius measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun tKelvinFromTCelsiusSi(tCelsius: Measured): MeasuredResult =
    JPsychro.tKelvinFromTCelsiusSi(tCelsius)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_t_kelvin_from_t_celsius_si_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun tKelvinFromTCelsiusSiPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.tKelvinFromTCelsiusSiPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tFahrenheit measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun tRankineFromTFahrenheitIp(tFahrenheit: Measured): MeasuredResult =
    JPsychro.tRankineFromTFahrenheitIp(tFahrenheit)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_t_rankine_from_t_fahrenheit_ip_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun tRankineFromTFahrenheitIpPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.tRankineFromTFahrenheitIpPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @param humRatio measured input in the plain unit
 * @param pressure measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun tWetBulbFromHumRatioIp(
    tDryBulb: Measured,
    humRatio: Measured,
    pressure: Measured,
): MeasuredResult =
    JPsychro.tWetBulbFromHumRatioIp(tDryBulb, humRatio, pressure)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_t_wet_bulb_from_hum_ratio_ip_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun tWetBulbFromHumRatioIpPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.tWetBulbFromHumRatioIpPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @param humRatio measured input in the plain unit
 * @param pressure measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun tWetBulbFromHumRatioSi(
    tDryBulb: Measured,
    humRatio: Measured,
    pressure: Measured,
): MeasuredResult =
    JPsychro.tWetBulbFromHumRatioSi(tDryBulb, humRatio, pressure)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_t_wet_bulb_from_hum_ratio_si_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun tWetBulbFromHumRatioSiPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.tWetBulbFromHumRatioSiPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @param relHum measured input in the plain unit
 * @param pressure measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun tWetBulbFromRelHumIp(
    tDryBulb: Measured,
    relHum: Measured,
    pressure: Measured,
): MeasuredResult =
    JPsychro.tWetBulbFromRelHumIp(tDryBulb, relHum, pressure)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_t_wet_bulb_from_rel_hum_ip_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun tWetBulbFromRelHumIpPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.tWetBulbFromRelHumIpPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @param relHum measured input in the plain unit
 * @param pressure measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun tWetBulbFromRelHumSi(
    tDryBulb: Measured,
    relHum: Measured,
    pressure: Measured,
): MeasuredResult =
    JPsychro.tWetBulbFromRelHumSi(tDryBulb, relHum, pressure)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_t_wet_bulb_from_rel_hum_si_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun tWetBulbFromRelHumSiPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.tWetBulbFromRelHumSiPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @param tDewPoint measured input in the plain unit
 * @param pressure measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun tWetBulbFromTDewPointIp(
    tDryBulb: Measured,
    tDewPoint: Measured,
    pressure: Measured,
): MeasuredResult =
    JPsychro.tWetBulbFromTDewPointIp(tDryBulb, tDewPoint, pressure)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_t_wet_bulb_from_t_dew_point_ip_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun tWetBulbFromTDewPointIpPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.tWetBulbFromTDewPointIpPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @param tDewPoint measured input in the plain unit
 * @param pressure measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun tWetBulbFromTDewPointSi(
    tDryBulb: Measured,
    tDewPoint: Measured,
    pressure: Measured,
): MeasuredResult =
    JPsychro.tWetBulbFromTDewPointSi(tDryBulb, tDewPoint, pressure)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_t_wet_bulb_from_t_dew_point_si_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun tWetBulbFromTDewPointSiPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.tWetBulbFromTDewPointSiPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param humRatio measured input in the plain unit
 * @param pressure measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun vapPresFromHumRatioIp(humRatio: Measured, pressure: Measured): MeasuredResult =
    JPsychro.vapPresFromHumRatioIp(humRatio, pressure)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_vap_pres_from_hum_ratio_ip_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun vapPresFromHumRatioIpPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.vapPresFromHumRatioIpPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param humRatio measured input in the plain unit
 * @param pressure measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun vapPresFromHumRatioSi(humRatio: Measured, pressure: Measured): MeasuredResult =
    JPsychro.vapPresFromHumRatioSi(humRatio, pressure)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_vap_pres_from_hum_ratio_si_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun vapPresFromHumRatioSiPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.vapPresFromHumRatioSiPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @param relHum measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun vapPresFromRelHumIp(tDryBulb: Measured, relHum: Measured): MeasuredResult =
    JPsychro.vapPresFromRelHumIp(tDryBulb, relHum)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_vap_pres_from_rel_hum_ip_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun vapPresFromRelHumIpPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.vapPresFromRelHumIpPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @param relHum measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun vapPresFromRelHumSi(tDryBulb: Measured, relHum: Measured): MeasuredResult =
    JPsychro.vapPresFromRelHumSi(tDryBulb, relHum)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_vap_pres_from_rel_hum_si_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun vapPresFromRelHumSiPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.vapPresFromRelHumSiPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDewPoint measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun vapPresFromTDewPointIp(tDewPoint: Measured): MeasuredResult =
    JPsychro.vapPresFromTDewPointIp(tDewPoint)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_vap_pres_from_t_dew_point_ip_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun vapPresFromTDewPointIpPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.vapPresFromTDewPointIpPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDewPoint measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun vapPresFromTDewPointSi(tDewPoint: Measured): MeasuredResult =
    JPsychro.vapPresFromTDewPointSi(tDewPoint)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_vap_pres_from_t_dew_point_si_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun vapPresFromTDewPointSiPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.vapPresFromTDewPointSiPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @param humRatio measured input in the plain unit
 * @param pressure measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun vaporPressureDeficitIp(
    tDryBulb: Measured,
    humRatio: Measured,
    pressure: Measured,
): MeasuredResult =
    JPsychro.vaporPressureDeficitIp(tDryBulb, humRatio, pressure)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_vapor_pressure_deficit_ip_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun vaporPressureDeficitIpPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.vaporPressureDeficitIpPropagate(value, stdDev, correlation)

/**
 * Propagates measured inputs in plain input order.
 *
 * @param tDryBulb measured input in the plain unit
 * @param humRatio measured input in the plain unit
 * @param pressure measured input in the plain unit
 * @return propagated output with gradient and warnings
 * @throws PsychroException when propagation fails
 */
fun vaporPressureDeficitSi(
    tDryBulb: Measured,
    humRatio: Measured,
    pressure: Measured,
): MeasuredResult =
    JPsychro.vaporPressureDeficitSi(tDryBulb, humRatio, pressure)

/**
 * Propagates arrays with an optional correlation matrix.
 *
 * C function:
 * - `rm_psychro_vapor_pressure_deficit_si_propagate`
 *
 * @param value nominal inputs in plain input order
 * @param stdDev standard deviations in the input units
 * @param correlation square correlation matrix, or null for independent inputs
 * @return propagated output with gradient and warnings
 * @throws PsychroException for invalid arrays, inputs or unavailable outputs
 */
fun vaporPressureDeficitSiPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    JPsychro.vaporPressureDeficitSiPropagate(value, stdDev, correlation)
