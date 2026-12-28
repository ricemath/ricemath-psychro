<?php
// DO NOT EDIT. Written by tools/gen_php.py from the C headers.
declare(strict_types=1);

namespace RiceMath\Psychro;

/** The functions of the group Psychro. */
final class Psychro
{
    /**
     * All main properties from dry-bulb temperature, relative humidity and pressure.
     *
     * C function: `rm_psychro_calc_from_rel_hum_si`
     */
    public static function calcFromRelHumSi(
        float $tDryBulb,
        float $relHum,
        float $pressure,
    ): CalcFromRelHumSiResult
    {
        return new CalcFromRelHumSiResult(...Native::call('rm_psychro_calc_from_rel_hum_si', [$tDryBulb, $relHum, $pressure], ['double', 'double', 'double', 'double', 'double', 'double', 'double']));
    }

    /**
     * All main properties from dry-bulb temperature, relative humidity and pressure.
     *
     * C function: `rm_psychro_calc_from_rel_hum_si_f32`
     */
    public static function calcFromRelHumSiF32(
        float $tDryBulb,
        float $relHum,
        float $pressure,
    ): CalcFromRelHumSiF32Result
    {
        return new CalcFromRelHumSiF32Result(...Native::call('rm_psychro_calc_from_rel_hum_si_f32', [$tDryBulb, $relHum, $pressure], ['float', 'float', 'float', 'float', 'float', 'float', 'float']));
    }

    /**
     * All main properties from dry-bulb temperature, relative humidity and pressure.
     *
     * C function: `rm_psychro_calc_from_rel_hum_ip`
     */
    public static function calcFromRelHumIp(
        float $tDryBulb,
        float $relHum,
        float $pressure,
    ): CalcFromRelHumIpResult
    {
        return new CalcFromRelHumIpResult(...Native::call('rm_psychro_calc_from_rel_hum_ip', [$tDryBulb, $relHum, $pressure], ['double', 'double', 'double', 'double', 'double', 'double', 'double']));
    }

    /**
     * All main properties from dry-bulb temperature, relative humidity and pressure.
     *
     * C function: `rm_psychro_calc_from_rel_hum_ip_f32`
     */
    public static function calcFromRelHumIpF32(
        float $tDryBulb,
        float $relHum,
        float $pressure,
    ): CalcFromRelHumIpF32Result
    {
        return new CalcFromRelHumIpF32Result(...Native::call('rm_psychro_calc_from_rel_hum_ip_f32', [$tDryBulb, $relHum, $pressure], ['float', 'float', 'float', 'float', 'float', 'float', 'float']));
    }

    /**
     * All main properties from dry-bulb temperature, dew-point temperature and pressure.
     *
     * C function: `rm_psychro_calc_from_t_dew_point_si`
     */
    public static function calcFromTDewPointSi(
        float $tDryBulb,
        float $tDewPoint,
        float $pressure,
    ): CalcFromTDewPointSiResult
    {
        return new CalcFromTDewPointSiResult(...Native::call('rm_psychro_calc_from_t_dew_point_si', [$tDryBulb, $tDewPoint, $pressure], ['double', 'double', 'double', 'double', 'double', 'double', 'double']));
    }

    /**
     * All main properties from dry-bulb temperature, dew-point temperature and pressure.
     *
     * C function: `rm_psychro_calc_from_t_dew_point_si_f32`
     */
    public static function calcFromTDewPointSiF32(
        float $tDryBulb,
        float $tDewPoint,
        float $pressure,
    ): CalcFromTDewPointSiF32Result
    {
        return new CalcFromTDewPointSiF32Result(...Native::call('rm_psychro_calc_from_t_dew_point_si_f32', [$tDryBulb, $tDewPoint, $pressure], ['float', 'float', 'float', 'float', 'float', 'float', 'float']));
    }

    /**
     * All main properties from dry-bulb temperature, dew-point temperature and pressure.
     *
     * C function: `rm_psychro_calc_from_t_dew_point_ip`
     */
    public static function calcFromTDewPointIp(
        float $tDryBulb,
        float $tDewPoint,
        float $pressure,
    ): CalcFromTDewPointIpResult
    {
        return new CalcFromTDewPointIpResult(...Native::call('rm_psychro_calc_from_t_dew_point_ip', [$tDryBulb, $tDewPoint, $pressure], ['double', 'double', 'double', 'double', 'double', 'double', 'double']));
    }

    /**
     * All main properties from dry-bulb temperature, dew-point temperature and pressure.
     *
     * C function: `rm_psychro_calc_from_t_dew_point_ip_f32`
     */
    public static function calcFromTDewPointIpF32(
        float $tDryBulb,
        float $tDewPoint,
        float $pressure,
    ): CalcFromTDewPointIpF32Result
    {
        return new CalcFromTDewPointIpF32Result(...Native::call('rm_psychro_calc_from_t_dew_point_ip_f32', [$tDryBulb, $tDewPoint, $pressure], ['float', 'float', 'float', 'float', 'float', 'float', 'float']));
    }

    /**
     * All main properties from dry-bulb temperature, wet-bulb temperature and pressure.
     *
     * C function: `rm_psychro_calc_from_t_wet_bulb_si`
     */
    public static function calcFromTWetBulbSi(
        float $tDryBulb,
        float $tWetBulb,
        float $pressure,
    ): CalcFromTWetBulbSiResult
    {
        return new CalcFromTWetBulbSiResult(...Native::call('rm_psychro_calc_from_t_wet_bulb_si', [$tDryBulb, $tWetBulb, $pressure], ['double', 'double', 'double', 'double', 'double', 'double', 'double']));
    }

    /**
     * All main properties from dry-bulb temperature, wet-bulb temperature and pressure.
     *
     * C function: `rm_psychro_calc_from_t_wet_bulb_si_f32`
     */
    public static function calcFromTWetBulbSiF32(
        float $tDryBulb,
        float $tWetBulb,
        float $pressure,
    ): CalcFromTWetBulbSiF32Result
    {
        return new CalcFromTWetBulbSiF32Result(...Native::call('rm_psychro_calc_from_t_wet_bulb_si_f32', [$tDryBulb, $tWetBulb, $pressure], ['float', 'float', 'float', 'float', 'float', 'float', 'float']));
    }

    /**
     * All main properties from dry-bulb temperature, wet-bulb temperature and pressure.
     *
     * C function: `rm_psychro_calc_from_t_wet_bulb_ip`
     */
    public static function calcFromTWetBulbIp(
        float $tDryBulb,
        float $tWetBulb,
        float $pressure,
    ): CalcFromTWetBulbIpResult
    {
        return new CalcFromTWetBulbIpResult(...Native::call('rm_psychro_calc_from_t_wet_bulb_ip', [$tDryBulb, $tWetBulb, $pressure], ['double', 'double', 'double', 'double', 'double', 'double', 'double']));
    }

    /**
     * All main properties from dry-bulb temperature, wet-bulb temperature and pressure.
     *
     * C function: `rm_psychro_calc_from_t_wet_bulb_ip_f32`
     */
    public static function calcFromTWetBulbIpF32(
        float $tDryBulb,
        float $tWetBulb,
        float $pressure,
    ): CalcFromTWetBulbIpF32Result
    {
        return new CalcFromTWetBulbIpF32Result(...Native::call('rm_psychro_calc_from_t_wet_bulb_ip_f32', [$tDryBulb, $tWetBulb, $pressure], ['float', 'float', 'float', 'float', 'float', 'float', 'float']));
    }

    /**
     * Degree of saturation: humidity ratio over the humidity ratio of saturated air at the same temperature and pressure.
     *
     * C function: `rm_psychro_degree_of_saturation_si`
     */
    public static function degreeOfSaturationSi(
        float $tDryBulb,
        float $humRatio,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_degree_of_saturation_si', [$tDryBulb, $humRatio, $pressure], ['double'])[0];
    }

    /**
     * Degree of saturation: humidity ratio over the humidity ratio of saturated air at the same temperature and pressure.
     *
     * C function: `rm_psychro_degree_of_saturation_si_f32`
     */
    public static function degreeOfSaturationSiF32(
        float $tDryBulb,
        float $humRatio,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_degree_of_saturation_si_f32', [$tDryBulb, $humRatio, $pressure], ['float'])[0];
    }

    /**
     * Degree of saturation: humidity ratio over the humidity ratio of saturated air at the same temperature and pressure.
     *
     * C function: `rm_psychro_degree_of_saturation_ip`
     */
    public static function degreeOfSaturationIp(
        float $tDryBulb,
        float $humRatio,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_degree_of_saturation_ip', [$tDryBulb, $humRatio, $pressure], ['double'])[0];
    }

    /**
     * Degree of saturation: humidity ratio over the humidity ratio of saturated air at the same temperature and pressure.
     *
     * C function: `rm_psychro_degree_of_saturation_ip_f32`
     */
    public static function degreeOfSaturationIpF32(
        float $tDryBulb,
        float $humRatio,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_degree_of_saturation_ip_f32', [$tDryBulb, $humRatio, $pressure], ['float'])[0];
    }

    /**
     * Density of dry air from dry-bulb temperature and pressure.
     *
     * C function: `rm_psychro_dry_air_density_si`
     */
    public static function dryAirDensitySi(float $tDryBulb, float $pressure): float
    {
        return Native::call('rm_psychro_dry_air_density_si', [$tDryBulb, $pressure], ['double'])[0];
    }

    /**
     * Batch: scalar units and guards apply to every lane. Status 0 means success;
     * Each input is a list of numbers; the call gives one row for each place.
     *
     * C function: `rm_psychro_dry_air_density_si_batch`
     */
    public static function dryAirDensitySiBatch(array $tDryBulb, array $pressure): BatchResult
    {
        return Native::batch('rm_psychro_dry_air_density_si_batch', 'double', [$tDryBulb, $pressure], [['out', 'double']], null);
    }

    /**
     * Batch with statistics. Same values and status as the plain batch call; out and
     * Each input is a list of numbers; the call gives one row for each place.
     *
     * C function: `rm_psychro_dry_air_density_si_batch_stats`
     */
    public static function dryAirDensitySiBatchStats(
        array $tDryBulb,
        array $pressure,
        int $firstRow = 0,
    ): BatchResult
    {
        return Native::batch('rm_psychro_dry_air_density_si_batch_stats', 'double', [$tDryBulb, $pressure], [['out', 'double']], $firstRow);
    }

    /**
     * Density of dry air from dry-bulb temperature and pressure.
     *
     * C function: `rm_psychro_dry_air_density_si_f32`
     */
    public static function dryAirDensitySiF32(float $tDryBulb, float $pressure): float
    {
        return Native::call('rm_psychro_dry_air_density_si_f32', [$tDryBulb, $pressure], ['float'])[0];
    }

    /**
     * Batch: scalar units and guards apply to every lane. Status 0 means success;
     * Each input is a list of numbers; the call gives one row for each place.
     *
     * C function: `rm_psychro_dry_air_density_si_f32_batch`
     */
    public static function dryAirDensitySiF32Batch(array $tDryBulb, array $pressure): BatchResult
    {
        return Native::batch('rm_psychro_dry_air_density_si_f32_batch', 'float', [$tDryBulb, $pressure], [['out', 'float']], null);
    }

    /**
     * Density of dry air from dry-bulb temperature and pressure.
     *
     * C function: `rm_psychro_dry_air_density_ip`
     */
    public static function dryAirDensityIp(float $tDryBulb, float $pressure): float
    {
        return Native::call('rm_psychro_dry_air_density_ip', [$tDryBulb, $pressure], ['double'])[0];
    }

    /**
     * Batch: scalar units and guards apply to every lane. Status 0 means success;
     * Each input is a list of numbers; the call gives one row for each place.
     *
     * C function: `rm_psychro_dry_air_density_ip_batch`
     */
    public static function dryAirDensityIpBatch(array $tDryBulb, array $pressure): BatchResult
    {
        return Native::batch('rm_psychro_dry_air_density_ip_batch', 'double', [$tDryBulb, $pressure], [['out', 'double']], null);
    }

    /**
     * Batch with statistics. Same values and status as the plain batch call; out and
     * Each input is a list of numbers; the call gives one row for each place.
     *
     * C function: `rm_psychro_dry_air_density_ip_batch_stats`
     */
    public static function dryAirDensityIpBatchStats(
        array $tDryBulb,
        array $pressure,
        int $firstRow = 0,
    ): BatchResult
    {
        return Native::batch('rm_psychro_dry_air_density_ip_batch_stats', 'double', [$tDryBulb, $pressure], [['out', 'double']], $firstRow);
    }

    /**
     * Density of dry air from dry-bulb temperature and pressure.
     *
     * C function: `rm_psychro_dry_air_density_ip_f32`
     */
    public static function dryAirDensityIpF32(float $tDryBulb, float $pressure): float
    {
        return Native::call('rm_psychro_dry_air_density_ip_f32', [$tDryBulb, $pressure], ['float'])[0];
    }

    /**
     * Batch: scalar units and guards apply to every lane. Status 0 means success;
     * Each input is a list of numbers; the call gives one row for each place.
     *
     * C function: `rm_psychro_dry_air_density_ip_f32_batch`
     */
    public static function dryAirDensityIpF32Batch(array $tDryBulb, array $pressure): BatchResult
    {
        return Native::batch('rm_psychro_dry_air_density_ip_f32_batch', 'float', [$tDryBulb, $pressure], [['out', 'float']], null);
    }

    /**
     * Enthalpy of dry air from dry-bulb temperature.
     *
     * C function: `rm_psychro_dry_air_enthalpy_si`
     */
    public static function dryAirEnthalpySi(float $tDryBulb): float
    {
        return Native::call('rm_psychro_dry_air_enthalpy_si', [$tDryBulb], ['double'])[0];
    }

    /**
     * Enthalpy of dry air from dry-bulb temperature.
     *
     * C function: `rm_psychro_dry_air_enthalpy_si_f32`
     */
    public static function dryAirEnthalpySiF32(float $tDryBulb): float
    {
        return Native::call('rm_psychro_dry_air_enthalpy_si_f32', [$tDryBulb], ['float'])[0];
    }

    /**
     * Enthalpy of dry air from dry-bulb temperature.
     *
     * C function: `rm_psychro_dry_air_enthalpy_ip`
     */
    public static function dryAirEnthalpyIp(float $tDryBulb): float
    {
        return Native::call('rm_psychro_dry_air_enthalpy_ip', [$tDryBulb], ['double'])[0];
    }

    /**
     * Enthalpy of dry air from dry-bulb temperature.
     *
     * C function: `rm_psychro_dry_air_enthalpy_ip_f32`
     */
    public static function dryAirEnthalpyIpF32(float $tDryBulb): float
    {
        return Native::call('rm_psychro_dry_air_enthalpy_ip_f32', [$tDryBulb], ['float'])[0];
    }

    /**
     * Specific volume of dry air from dry-bulb temperature and pressure.
     *
     * C function: `rm_psychro_dry_air_volume_si`
     */
    public static function dryAirVolumeSi(float $tDryBulb, float $pressure): float
    {
        return Native::call('rm_psychro_dry_air_volume_si', [$tDryBulb, $pressure], ['double'])[0];
    }

    /**
     * Specific volume of dry air from dry-bulb temperature and pressure.
     *
     * C function: `rm_psychro_dry_air_volume_si_f32`
     */
    public static function dryAirVolumeSiF32(float $tDryBulb, float $pressure): float
    {
        return Native::call('rm_psychro_dry_air_volume_si_f32', [$tDryBulb, $pressure], ['float'])[0];
    }

    /**
     * Specific volume of dry air from dry-bulb temperature and pressure.
     *
     * C function: `rm_psychro_dry_air_volume_ip`
     */
    public static function dryAirVolumeIp(float $tDryBulb, float $pressure): float
    {
        return Native::call('rm_psychro_dry_air_volume_ip', [$tDryBulb, $pressure], ['double'])[0];
    }

    /**
     * Specific volume of dry air from dry-bulb temperature and pressure.
     *
     * C function: `rm_psychro_dry_air_volume_ip_f32`
     */
    public static function dryAirVolumeIpF32(float $tDryBulb, float $pressure): float
    {
        return Native::call('rm_psychro_dry_air_volume_ip_f32', [$tDryBulb, $pressure], ['float'])[0];
    }

    /**
     * Humidity ratio from moist-air enthalpy and dry-bulb temperature.
     *
     * C function: `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_si`
     */
    public static function humRatioFromEnthalpyAndTDryBulbSi(
        float $enthalpy,
        float $tDryBulb,
    ): float
    {
        return Native::call('rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_si', [$enthalpy, $tDryBulb], ['double'])[0];
    }

    /**
     * Humidity ratio from moist-air enthalpy and dry-bulb temperature.
     *
     * C function: `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_si_f32`
     */
    public static function humRatioFromEnthalpyAndTDryBulbSiF32(
        float $enthalpy,
        float $tDryBulb,
    ): float
    {
        return Native::call('rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_si_f32', [$enthalpy, $tDryBulb], ['float'])[0];
    }

    /**
     * Humidity ratio from moist-air enthalpy and dry-bulb temperature.
     *
     * C function: `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_ip`
     */
    public static function humRatioFromEnthalpyAndTDryBulbIp(
        float $enthalpy,
        float $tDryBulb,
    ): float
    {
        return Native::call('rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_ip', [$enthalpy, $tDryBulb], ['double'])[0];
    }

    /**
     * Humidity ratio from moist-air enthalpy and dry-bulb temperature.
     *
     * C function: `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_ip_f32`
     */
    public static function humRatioFromEnthalpyAndTDryBulbIpF32(
        float $enthalpy,
        float $tDryBulb,
    ): float
    {
        return Native::call('rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_ip_f32', [$enthalpy, $tDryBulb], ['float'])[0];
    }

    /**
     * Humidity ratio from dry-bulb temperature, relative humidity and pressure.
     *
     * C function: `rm_psychro_hum_ratio_from_rel_hum_si`
     */
    public static function humRatioFromRelHumSi(
        float $tDryBulb,
        float $relHum,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_hum_ratio_from_rel_hum_si', [$tDryBulb, $relHum, $pressure], ['double'])[0];
    }

    /**
     * Humidity ratio from dry-bulb temperature, relative humidity and pressure.
     *
     * C function: `rm_psychro_hum_ratio_from_rel_hum_si_f32`
     */
    public static function humRatioFromRelHumSiF32(
        float $tDryBulb,
        float $relHum,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_hum_ratio_from_rel_hum_si_f32', [$tDryBulb, $relHum, $pressure], ['float'])[0];
    }

    /**
     * Humidity ratio from dry-bulb temperature, relative humidity and pressure.
     *
     * C function: `rm_psychro_hum_ratio_from_rel_hum_ip`
     */
    public static function humRatioFromRelHumIp(
        float $tDryBulb,
        float $relHum,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_hum_ratio_from_rel_hum_ip', [$tDryBulb, $relHum, $pressure], ['double'])[0];
    }

    /**
     * Humidity ratio from dry-bulb temperature, relative humidity and pressure.
     *
     * C function: `rm_psychro_hum_ratio_from_rel_hum_ip_f32`
     */
    public static function humRatioFromRelHumIpF32(
        float $tDryBulb,
        float $relHum,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_hum_ratio_from_rel_hum_ip_f32', [$tDryBulb, $relHum, $pressure], ['float'])[0];
    }

    /**
     * Humidity ratio from specific humidity.
     *
     * C function: `rm_psychro_hum_ratio_from_specific_hum_si`
     */
    public static function humRatioFromSpecificHumSi(float $specificHum): float
    {
        return Native::call('rm_psychro_hum_ratio_from_specific_hum_si', [$specificHum], ['double'])[0];
    }

    /**
     * Humidity ratio from specific humidity.
     *
     * C function: `rm_psychro_hum_ratio_from_specific_hum_si_f32`
     */
    public static function humRatioFromSpecificHumSiF32(float $specificHum): float
    {
        return Native::call('rm_psychro_hum_ratio_from_specific_hum_si_f32', [$specificHum], ['float'])[0];
    }

    /**
     * Humidity ratio from specific humidity.
     *
     * C function: `rm_psychro_hum_ratio_from_specific_hum_ip`
     */
    public static function humRatioFromSpecificHumIp(float $specificHum): float
    {
        return Native::call('rm_psychro_hum_ratio_from_specific_hum_ip', [$specificHum], ['double'])[0];
    }

    /**
     * Humidity ratio from specific humidity.
     *
     * C function: `rm_psychro_hum_ratio_from_specific_hum_ip_f32`
     */
    public static function humRatioFromSpecificHumIpF32(float $specificHum): float
    {
        return Native::call('rm_psychro_hum_ratio_from_specific_hum_ip_f32', [$specificHum], ['float'])[0];
    }

    /**
     * Humidity ratio from dew-point temperature and pressure.
     *
     * C function: `rm_psychro_hum_ratio_from_t_dew_point_si`
     */
    public static function humRatioFromTDewPointSi(float $tDewPoint, float $pressure): float
    {
        return Native::call('rm_psychro_hum_ratio_from_t_dew_point_si', [$tDewPoint, $pressure], ['double'])[0];
    }

    /**
     * Humidity ratio from dew-point temperature and pressure.
     *
     * C function: `rm_psychro_hum_ratio_from_t_dew_point_si_f32`
     */
    public static function humRatioFromTDewPointSiF32(float $tDewPoint, float $pressure): float
    {
        return Native::call('rm_psychro_hum_ratio_from_t_dew_point_si_f32', [$tDewPoint, $pressure], ['float'])[0];
    }

    /**
     * Humidity ratio from dew-point temperature and pressure.
     *
     * C function: `rm_psychro_hum_ratio_from_t_dew_point_ip`
     */
    public static function humRatioFromTDewPointIp(float $tDewPoint, float $pressure): float
    {
        return Native::call('rm_psychro_hum_ratio_from_t_dew_point_ip', [$tDewPoint, $pressure], ['double'])[0];
    }

    /**
     * Humidity ratio from dew-point temperature and pressure.
     *
     * C function: `rm_psychro_hum_ratio_from_t_dew_point_ip_f32`
     */
    public static function humRatioFromTDewPointIpF32(float $tDewPoint, float $pressure): float
    {
        return Native::call('rm_psychro_hum_ratio_from_t_dew_point_ip_f32', [$tDewPoint, $pressure], ['float'])[0];
    }

    /**
     * Humidity ratio from dry-bulb and wet-bulb temperatures and pressure.
     *
     * C function: `rm_psychro_hum_ratio_from_t_wet_bulb_si`
     */
    public static function humRatioFromTWetBulbSi(
        float $tDryBulb,
        float $tWetBulb,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_hum_ratio_from_t_wet_bulb_si', [$tDryBulb, $tWetBulb, $pressure], ['double'])[0];
    }

    /**
     * Humidity ratio from dry-bulb and wet-bulb temperatures and pressure.
     *
     * C function: `rm_psychro_hum_ratio_from_t_wet_bulb_si_f32`
     */
    public static function humRatioFromTWetBulbSiF32(
        float $tDryBulb,
        float $tWetBulb,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_hum_ratio_from_t_wet_bulb_si_f32', [$tDryBulb, $tWetBulb, $pressure], ['float'])[0];
    }

    /**
     * Humidity ratio from dry-bulb and wet-bulb temperatures and pressure.
     *
     * C function: `rm_psychro_hum_ratio_from_t_wet_bulb_ip`
     */
    public static function humRatioFromTWetBulbIp(
        float $tDryBulb,
        float $tWetBulb,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_hum_ratio_from_t_wet_bulb_ip', [$tDryBulb, $tWetBulb, $pressure], ['double'])[0];
    }

    /**
     * Humidity ratio from dry-bulb and wet-bulb temperatures and pressure.
     *
     * C function: `rm_psychro_hum_ratio_from_t_wet_bulb_ip_f32`
     */
    public static function humRatioFromTWetBulbIpF32(
        float $tDryBulb,
        float $tWetBulb,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_hum_ratio_from_t_wet_bulb_ip_f32', [$tDryBulb, $tWetBulb, $pressure], ['float'])[0];
    }

    /**
     * Humidity ratio from vapour pressure and total pressure.
     *
     * C function: `rm_psychro_hum_ratio_from_vap_pres_si`
     */
    public static function humRatioFromVapPresSi(float $vapPres, float $pressure): float
    {
        return Native::call('rm_psychro_hum_ratio_from_vap_pres_si', [$vapPres, $pressure], ['double'])[0];
    }

    /**
     * Batch: scalar units and guards apply to every lane. Status 0 means success;
     * Each input is a list of numbers; the call gives one row for each place.
     *
     * C function: `rm_psychro_hum_ratio_from_vap_pres_si_batch`
     */
    public static function humRatioFromVapPresSiBatch(array $vapPres, array $pressure): BatchResult
    {
        return Native::batch('rm_psychro_hum_ratio_from_vap_pres_si_batch', 'double', [$vapPres, $pressure], [['out', 'double']], null);
    }

    /**
     * Batch with statistics. Same values and status as the plain batch call; out and
     * Each input is a list of numbers; the call gives one row for each place.
     *
     * C function: `rm_psychro_hum_ratio_from_vap_pres_si_batch_stats`
     */
    public static function humRatioFromVapPresSiBatchStats(
        array $vapPres,
        array $pressure,
        int $firstRow = 0,
    ): BatchResult
    {
        return Native::batch('rm_psychro_hum_ratio_from_vap_pres_si_batch_stats', 'double', [$vapPres, $pressure], [['out', 'double']], $firstRow);
    }

    /**
     * Humidity ratio from vapour pressure and total pressure.
     *
     * C function: `rm_psychro_hum_ratio_from_vap_pres_si_f32`
     */
    public static function humRatioFromVapPresSiF32(float $vapPres, float $pressure): float
    {
        return Native::call('rm_psychro_hum_ratio_from_vap_pres_si_f32', [$vapPres, $pressure], ['float'])[0];
    }

    /**
     * Batch: scalar units and guards apply to every lane. Status 0 means success;
     * Each input is a list of numbers; the call gives one row for each place.
     *
     * C function: `rm_psychro_hum_ratio_from_vap_pres_si_f32_batch`
     */
    public static function humRatioFromVapPresSiF32Batch(
        array $vapPres,
        array $pressure,
    ): BatchResult
    {
        return Native::batch('rm_psychro_hum_ratio_from_vap_pres_si_f32_batch', 'float', [$vapPres, $pressure], [['out', 'float']], null);
    }

    /**
     * Humidity ratio from vapour pressure and total pressure.
     *
     * C function: `rm_psychro_hum_ratio_from_vap_pres_ip`
     */
    public static function humRatioFromVapPresIp(float $vapPres, float $pressure): float
    {
        return Native::call('rm_psychro_hum_ratio_from_vap_pres_ip', [$vapPres, $pressure], ['double'])[0];
    }

    /**
     * Batch: scalar units and guards apply to every lane. Status 0 means success;
     * Each input is a list of numbers; the call gives one row for each place.
     *
     * C function: `rm_psychro_hum_ratio_from_vap_pres_ip_batch`
     */
    public static function humRatioFromVapPresIpBatch(array $vapPres, array $pressure): BatchResult
    {
        return Native::batch('rm_psychro_hum_ratio_from_vap_pres_ip_batch', 'double', [$vapPres, $pressure], [['out', 'double']], null);
    }

    /**
     * Batch with statistics. Same values and status as the plain batch call; out and
     * Each input is a list of numbers; the call gives one row for each place.
     *
     * C function: `rm_psychro_hum_ratio_from_vap_pres_ip_batch_stats`
     */
    public static function humRatioFromVapPresIpBatchStats(
        array $vapPres,
        array $pressure,
        int $firstRow = 0,
    ): BatchResult
    {
        return Native::batch('rm_psychro_hum_ratio_from_vap_pres_ip_batch_stats', 'double', [$vapPres, $pressure], [['out', 'double']], $firstRow);
    }

    /**
     * Humidity ratio from vapour pressure and total pressure.
     *
     * C function: `rm_psychro_hum_ratio_from_vap_pres_ip_f32`
     */
    public static function humRatioFromVapPresIpF32(float $vapPres, float $pressure): float
    {
        return Native::call('rm_psychro_hum_ratio_from_vap_pres_ip_f32', [$vapPres, $pressure], ['float'])[0];
    }

    /**
     * Batch: scalar units and guards apply to every lane. Status 0 means success;
     * Each input is a list of numbers; the call gives one row for each place.
     *
     * C function: `rm_psychro_hum_ratio_from_vap_pres_ip_f32_batch`
     */
    public static function humRatioFromVapPresIpF32Batch(
        array $vapPres,
        array $pressure,
    ): BatchResult
    {
        return Native::batch('rm_psychro_hum_ratio_from_vap_pres_ip_f32_batch', 'float', [$vapPres, $pressure], [['out', 'float']], null);
    }

    /**
     * Density of moist air: mass of dry air plus water per volume.
     *
     * C function: `rm_psychro_moist_air_density_si`
     */
    public static function moistAirDensitySi(
        float $tDryBulb,
        float $humRatio,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_moist_air_density_si', [$tDryBulb, $humRatio, $pressure], ['double'])[0];
    }

    /**
     * Batch: scalar units and guards apply to every lane. Status 0 means success;
     * Each input is a list of numbers; the call gives one row for each place.
     *
     * C function: `rm_psychro_moist_air_density_si_batch`
     */
    public static function moistAirDensitySiBatch(
        array $tDryBulb,
        array $humRatio,
        array $pressure,
    ): BatchResult
    {
        return Native::batch('rm_psychro_moist_air_density_si_batch', 'double', [$tDryBulb, $humRatio, $pressure], [['out', 'double']], null);
    }

    /**
     * Batch with statistics. Same values and status as the plain batch call; out and
     * Each input is a list of numbers; the call gives one row for each place.
     *
     * C function: `rm_psychro_moist_air_density_si_batch_stats`
     */
    public static function moistAirDensitySiBatchStats(
        array $tDryBulb,
        array $humRatio,
        array $pressure,
        int $firstRow = 0,
    ): BatchResult
    {
        return Native::batch('rm_psychro_moist_air_density_si_batch_stats', 'double', [$tDryBulb, $humRatio, $pressure], [['out', 'double']], $firstRow);
    }

    /**
     * Density of moist air: mass of dry air plus water per volume.
     *
     * C function: `rm_psychro_moist_air_density_si_f32`
     */
    public static function moistAirDensitySiF32(
        float $tDryBulb,
        float $humRatio,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_moist_air_density_si_f32', [$tDryBulb, $humRatio, $pressure], ['float'])[0];
    }

    /**
     * Batch: scalar units and guards apply to every lane. Status 0 means success;
     * Each input is a list of numbers; the call gives one row for each place.
     *
     * C function: `rm_psychro_moist_air_density_si_f32_batch`
     */
    public static function moistAirDensitySiF32Batch(
        array $tDryBulb,
        array $humRatio,
        array $pressure,
    ): BatchResult
    {
        return Native::batch('rm_psychro_moist_air_density_si_f32_batch', 'float', [$tDryBulb, $humRatio, $pressure], [['out', 'float']], null);
    }

    /**
     * Density of moist air: mass of dry air plus water per volume.
     *
     * C function: `rm_psychro_moist_air_density_ip`
     */
    public static function moistAirDensityIp(
        float $tDryBulb,
        float $humRatio,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_moist_air_density_ip', [$tDryBulb, $humRatio, $pressure], ['double'])[0];
    }

    /**
     * Batch: scalar units and guards apply to every lane. Status 0 means success;
     * Each input is a list of numbers; the call gives one row for each place.
     *
     * C function: `rm_psychro_moist_air_density_ip_batch`
     */
    public static function moistAirDensityIpBatch(
        array $tDryBulb,
        array $humRatio,
        array $pressure,
    ): BatchResult
    {
        return Native::batch('rm_psychro_moist_air_density_ip_batch', 'double', [$tDryBulb, $humRatio, $pressure], [['out', 'double']], null);
    }

    /**
     * Batch with statistics. Same values and status as the plain batch call; out and
     * Each input is a list of numbers; the call gives one row for each place.
     *
     * C function: `rm_psychro_moist_air_density_ip_batch_stats`
     */
    public static function moistAirDensityIpBatchStats(
        array $tDryBulb,
        array $humRatio,
        array $pressure,
        int $firstRow = 0,
    ): BatchResult
    {
        return Native::batch('rm_psychro_moist_air_density_ip_batch_stats', 'double', [$tDryBulb, $humRatio, $pressure], [['out', 'double']], $firstRow);
    }

    /**
     * Density of moist air: mass of dry air plus water per volume.
     *
     * C function: `rm_psychro_moist_air_density_ip_f32`
     */
    public static function moistAirDensityIpF32(
        float $tDryBulb,
        float $humRatio,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_moist_air_density_ip_f32', [$tDryBulb, $humRatio, $pressure], ['float'])[0];
    }

    /**
     * Batch: scalar units and guards apply to every lane. Status 0 means success;
     * Each input is a list of numbers; the call gives one row for each place.
     *
     * C function: `rm_psychro_moist_air_density_ip_f32_batch`
     */
    public static function moistAirDensityIpF32Batch(
        array $tDryBulb,
        array $humRatio,
        array $pressure,
    ): BatchResult
    {
        return Native::batch('rm_psychro_moist_air_density_ip_f32_batch', 'float', [$tDryBulb, $humRatio, $pressure], [['out', 'float']], null);
    }

    /**
     * Enthalpy of moist air per mass of dry air.
     *
     * C function: `rm_psychro_moist_air_enthalpy_si`
     */
    public static function moistAirEnthalpySi(float $tDryBulb, float $humRatio): float
    {
        return Native::call('rm_psychro_moist_air_enthalpy_si', [$tDryBulb, $humRatio], ['double'])[0];
    }

    /**
     * Batch: scalar units and guards apply to every lane. Status 0 means success;
     * Each input is a list of numbers; the call gives one row for each place.
     *
     * C function: `rm_psychro_moist_air_enthalpy_si_batch`
     */
    public static function moistAirEnthalpySiBatch(array $tDryBulb, array $humRatio): BatchResult
    {
        return Native::batch('rm_psychro_moist_air_enthalpy_si_batch', 'double', [$tDryBulb, $humRatio], [['out', 'double']], null);
    }

    /**
     * Batch with statistics. Same values and status as the plain batch call; out and
     * Each input is a list of numbers; the call gives one row for each place.
     *
     * C function: `rm_psychro_moist_air_enthalpy_si_batch_stats`
     */
    public static function moistAirEnthalpySiBatchStats(
        array $tDryBulb,
        array $humRatio,
        int $firstRow = 0,
    ): BatchResult
    {
        return Native::batch('rm_psychro_moist_air_enthalpy_si_batch_stats', 'double', [$tDryBulb, $humRatio], [['out', 'double']], $firstRow);
    }

    /**
     * Enthalpy of moist air per mass of dry air.
     *
     * C function: `rm_psychro_moist_air_enthalpy_si_f32`
     */
    public static function moistAirEnthalpySiF32(float $tDryBulb, float $humRatio): float
    {
        return Native::call('rm_psychro_moist_air_enthalpy_si_f32', [$tDryBulb, $humRatio], ['float'])[0];
    }

    /**
     * Batch: scalar units and guards apply to every lane. Status 0 means success;
     * Each input is a list of numbers; the call gives one row for each place.
     *
     * C function: `rm_psychro_moist_air_enthalpy_si_f32_batch`
     */
    public static function moistAirEnthalpySiF32Batch(array $tDryBulb, array $humRatio): BatchResult
    {
        return Native::batch('rm_psychro_moist_air_enthalpy_si_f32_batch', 'float', [$tDryBulb, $humRatio], [['out', 'float']], null);
    }

    /**
     * Enthalpy of moist air per mass of dry air.
     *
     * C function: `rm_psychro_moist_air_enthalpy_ip`
     */
    public static function moistAirEnthalpyIp(float $tDryBulb, float $humRatio): float
    {
        return Native::call('rm_psychro_moist_air_enthalpy_ip', [$tDryBulb, $humRatio], ['double'])[0];
    }

    /**
     * Batch: scalar units and guards apply to every lane. Status 0 means success;
     * Each input is a list of numbers; the call gives one row for each place.
     *
     * C function: `rm_psychro_moist_air_enthalpy_ip_batch`
     */
    public static function moistAirEnthalpyIpBatch(array $tDryBulb, array $humRatio): BatchResult
    {
        return Native::batch('rm_psychro_moist_air_enthalpy_ip_batch', 'double', [$tDryBulb, $humRatio], [['out', 'double']], null);
    }

    /**
     * Batch with statistics. Same values and status as the plain batch call; out and
     * Each input is a list of numbers; the call gives one row for each place.
     *
     * C function: `rm_psychro_moist_air_enthalpy_ip_batch_stats`
     */
    public static function moistAirEnthalpyIpBatchStats(
        array $tDryBulb,
        array $humRatio,
        int $firstRow = 0,
    ): BatchResult
    {
        return Native::batch('rm_psychro_moist_air_enthalpy_ip_batch_stats', 'double', [$tDryBulb, $humRatio], [['out', 'double']], $firstRow);
    }

    /**
     * Enthalpy of moist air per mass of dry air.
     *
     * C function: `rm_psychro_moist_air_enthalpy_ip_f32`
     */
    public static function moistAirEnthalpyIpF32(float $tDryBulb, float $humRatio): float
    {
        return Native::call('rm_psychro_moist_air_enthalpy_ip_f32', [$tDryBulb, $humRatio], ['float'])[0];
    }

    /**
     * Batch: scalar units and guards apply to every lane. Status 0 means success;
     * Each input is a list of numbers; the call gives one row for each place.
     *
     * C function: `rm_psychro_moist_air_enthalpy_ip_f32_batch`
     */
    public static function moistAirEnthalpyIpF32Batch(array $tDryBulb, array $humRatio): BatchResult
    {
        return Native::batch('rm_psychro_moist_air_enthalpy_ip_f32_batch', 'float', [$tDryBulb, $humRatio], [['out', 'float']], null);
    }

    /**
     * Specific volume of moist air per mass of dry air.
     *
     * C function: `rm_psychro_moist_air_volume_si`
     */
    public static function moistAirVolumeSi(
        float $tDryBulb,
        float $humRatio,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_moist_air_volume_si', [$tDryBulb, $humRatio, $pressure], ['double'])[0];
    }

    /**
     * Batch: scalar units and guards apply to every lane. Status 0 means success;
     * Each input is a list of numbers; the call gives one row for each place.
     *
     * C function: `rm_psychro_moist_air_volume_si_batch`
     */
    public static function moistAirVolumeSiBatch(
        array $tDryBulb,
        array $humRatio,
        array $pressure,
    ): BatchResult
    {
        return Native::batch('rm_psychro_moist_air_volume_si_batch', 'double', [$tDryBulb, $humRatio, $pressure], [['out', 'double']], null);
    }

    /**
     * Batch with statistics. Same values and status as the plain batch call; out and
     * Each input is a list of numbers; the call gives one row for each place.
     *
     * C function: `rm_psychro_moist_air_volume_si_batch_stats`
     */
    public static function moistAirVolumeSiBatchStats(
        array $tDryBulb,
        array $humRatio,
        array $pressure,
        int $firstRow = 0,
    ): BatchResult
    {
        return Native::batch('rm_psychro_moist_air_volume_si_batch_stats', 'double', [$tDryBulb, $humRatio, $pressure], [['out', 'double']], $firstRow);
    }

    /**
     * Specific volume of moist air per mass of dry air.
     *
     * C function: `rm_psychro_moist_air_volume_si_f32`
     */
    public static function moistAirVolumeSiF32(
        float $tDryBulb,
        float $humRatio,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_moist_air_volume_si_f32', [$tDryBulb, $humRatio, $pressure], ['float'])[0];
    }

    /**
     * Batch: scalar units and guards apply to every lane. Status 0 means success;
     * Each input is a list of numbers; the call gives one row for each place.
     *
     * C function: `rm_psychro_moist_air_volume_si_f32_batch`
     */
    public static function moistAirVolumeSiF32Batch(
        array $tDryBulb,
        array $humRatio,
        array $pressure,
    ): BatchResult
    {
        return Native::batch('rm_psychro_moist_air_volume_si_f32_batch', 'float', [$tDryBulb, $humRatio, $pressure], [['out', 'float']], null);
    }

    /**
     * Specific volume of moist air per mass of dry air.
     *
     * C function: `rm_psychro_moist_air_volume_ip`
     */
    public static function moistAirVolumeIp(
        float $tDryBulb,
        float $humRatio,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_moist_air_volume_ip', [$tDryBulb, $humRatio, $pressure], ['double'])[0];
    }

    /**
     * Batch: scalar units and guards apply to every lane. Status 0 means success;
     * Each input is a list of numbers; the call gives one row for each place.
     *
     * C function: `rm_psychro_moist_air_volume_ip_batch`
     */
    public static function moistAirVolumeIpBatch(
        array $tDryBulb,
        array $humRatio,
        array $pressure,
    ): BatchResult
    {
        return Native::batch('rm_psychro_moist_air_volume_ip_batch', 'double', [$tDryBulb, $humRatio, $pressure], [['out', 'double']], null);
    }

    /**
     * Batch with statistics. Same values and status as the plain batch call; out and
     * Each input is a list of numbers; the call gives one row for each place.
     *
     * C function: `rm_psychro_moist_air_volume_ip_batch_stats`
     */
    public static function moistAirVolumeIpBatchStats(
        array $tDryBulb,
        array $humRatio,
        array $pressure,
        int $firstRow = 0,
    ): BatchResult
    {
        return Native::batch('rm_psychro_moist_air_volume_ip_batch_stats', 'double', [$tDryBulb, $humRatio, $pressure], [['out', 'double']], $firstRow);
    }

    /**
     * Specific volume of moist air per mass of dry air.
     *
     * C function: `rm_psychro_moist_air_volume_ip_f32`
     */
    public static function moistAirVolumeIpF32(
        float $tDryBulb,
        float $humRatio,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_moist_air_volume_ip_f32', [$tDryBulb, $humRatio, $pressure], ['float'])[0];
    }

    /**
     * Batch: scalar units and guards apply to every lane. Status 0 means success;
     * Each input is a list of numbers; the call gives one row for each place.
     *
     * C function: `rm_psychro_moist_air_volume_ip_f32_batch`
     */
    public static function moistAirVolumeIpF32Batch(
        array $tDryBulb,
        array $humRatio,
        array $pressure,
    ): BatchResult
    {
        return Native::batch('rm_psychro_moist_air_volume_ip_f32_batch', 'float', [$tDryBulb, $humRatio, $pressure], [['out', 'float']], null);
    }

    /**
     * Relative humidity from dry-bulb temperature, humidity ratio and pressure.
     *
     * C function: `rm_psychro_rel_hum_from_hum_ratio_si`
     */
    public static function relHumFromHumRatioSi(
        float $tDryBulb,
        float $humRatio,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_rel_hum_from_hum_ratio_si', [$tDryBulb, $humRatio, $pressure], ['double'])[0];
    }

    /**
     * Relative humidity from dry-bulb temperature, humidity ratio and pressure.
     *
     * C function: `rm_psychro_rel_hum_from_hum_ratio_si_f32`
     */
    public static function relHumFromHumRatioSiF32(
        float $tDryBulb,
        float $humRatio,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_rel_hum_from_hum_ratio_si_f32', [$tDryBulb, $humRatio, $pressure], ['float'])[0];
    }

    /**
     * Relative humidity from dry-bulb temperature, humidity ratio and pressure.
     *
     * C function: `rm_psychro_rel_hum_from_hum_ratio_ip`
     */
    public static function relHumFromHumRatioIp(
        float $tDryBulb,
        float $humRatio,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_rel_hum_from_hum_ratio_ip', [$tDryBulb, $humRatio, $pressure], ['double'])[0];
    }

    /**
     * Relative humidity from dry-bulb temperature, humidity ratio and pressure.
     *
     * C function: `rm_psychro_rel_hum_from_hum_ratio_ip_f32`
     */
    public static function relHumFromHumRatioIpF32(
        float $tDryBulb,
        float $humRatio,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_rel_hum_from_hum_ratio_ip_f32', [$tDryBulb, $humRatio, $pressure], ['float'])[0];
    }

    /**
     * Relative humidity from dry-bulb and dew-point temperatures.
     *
     * C function: `rm_psychro_rel_hum_from_t_dew_point_si`
     */
    public static function relHumFromTDewPointSi(float $tDryBulb, float $tDewPoint): float
    {
        return Native::call('rm_psychro_rel_hum_from_t_dew_point_si', [$tDryBulb, $tDewPoint], ['double'])[0];
    }

    /**
     * Relative humidity from dry-bulb and dew-point temperatures.
     *
     * C function: `rm_psychro_rel_hum_from_t_dew_point_si_f32`
     */
    public static function relHumFromTDewPointSiF32(float $tDryBulb, float $tDewPoint): float
    {
        return Native::call('rm_psychro_rel_hum_from_t_dew_point_si_f32', [$tDryBulb, $tDewPoint], ['float'])[0];
    }

    /**
     * Relative humidity from dry-bulb and dew-point temperatures.
     *
     * C function: `rm_psychro_rel_hum_from_t_dew_point_ip`
     */
    public static function relHumFromTDewPointIp(float $tDryBulb, float $tDewPoint): float
    {
        return Native::call('rm_psychro_rel_hum_from_t_dew_point_ip', [$tDryBulb, $tDewPoint], ['double'])[0];
    }

    /**
     * Relative humidity from dry-bulb and dew-point temperatures.
     *
     * C function: `rm_psychro_rel_hum_from_t_dew_point_ip_f32`
     */
    public static function relHumFromTDewPointIpF32(float $tDryBulb, float $tDewPoint): float
    {
        return Native::call('rm_psychro_rel_hum_from_t_dew_point_ip_f32', [$tDryBulb, $tDewPoint], ['float'])[0];
    }

    /**
     * Relative humidity from dry-bulb and wet-bulb temperatures and pressure.
     *
     * C function: `rm_psychro_rel_hum_from_t_wet_bulb_si`
     */
    public static function relHumFromTWetBulbSi(
        float $tDryBulb,
        float $tWetBulb,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_rel_hum_from_t_wet_bulb_si', [$tDryBulb, $tWetBulb, $pressure], ['double'])[0];
    }

    /**
     * Relative humidity from dry-bulb and wet-bulb temperatures and pressure.
     *
     * C function: `rm_psychro_rel_hum_from_t_wet_bulb_si_f32`
     */
    public static function relHumFromTWetBulbSiF32(
        float $tDryBulb,
        float $tWetBulb,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_rel_hum_from_t_wet_bulb_si_f32', [$tDryBulb, $tWetBulb, $pressure], ['float'])[0];
    }

    /**
     * Relative humidity from dry-bulb and wet-bulb temperatures and pressure.
     *
     * C function: `rm_psychro_rel_hum_from_t_wet_bulb_ip`
     */
    public static function relHumFromTWetBulbIp(
        float $tDryBulb,
        float $tWetBulb,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_rel_hum_from_t_wet_bulb_ip', [$tDryBulb, $tWetBulb, $pressure], ['double'])[0];
    }

    /**
     * Relative humidity from dry-bulb and wet-bulb temperatures and pressure.
     *
     * C function: `rm_psychro_rel_hum_from_t_wet_bulb_ip_f32`
     */
    public static function relHumFromTWetBulbIpF32(
        float $tDryBulb,
        float $tWetBulb,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_rel_hum_from_t_wet_bulb_ip_f32', [$tDryBulb, $tWetBulb, $pressure], ['float'])[0];
    }

    /**
     * Relative humidity from dry-bulb temperature and vapour pressure.
     *
     * C function: `rm_psychro_rel_hum_from_vap_pres_si`
     */
    public static function relHumFromVapPresSi(float $tDryBulb, float $vapPres): float
    {
        return Native::call('rm_psychro_rel_hum_from_vap_pres_si', [$tDryBulb, $vapPres], ['double'])[0];
    }

    /**
     * Relative humidity from dry-bulb temperature and vapour pressure.
     *
     * C function: `rm_psychro_rel_hum_from_vap_pres_si_f32`
     */
    public static function relHumFromVapPresSiF32(float $tDryBulb, float $vapPres): float
    {
        return Native::call('rm_psychro_rel_hum_from_vap_pres_si_f32', [$tDryBulb, $vapPres], ['float'])[0];
    }

    /**
     * Relative humidity from dry-bulb temperature and vapour pressure.
     *
     * C function: `rm_psychro_rel_hum_from_vap_pres_ip`
     */
    public static function relHumFromVapPresIp(float $tDryBulb, float $vapPres): float
    {
        return Native::call('rm_psychro_rel_hum_from_vap_pres_ip', [$tDryBulb, $vapPres], ['double'])[0];
    }

    /**
     * Relative humidity from dry-bulb temperature and vapour pressure.
     *
     * C function: `rm_psychro_rel_hum_from_vap_pres_ip_f32`
     */
    public static function relHumFromVapPresIpF32(float $tDryBulb, float $vapPres): float
    {
        return Native::call('rm_psychro_rel_hum_from_vap_pres_ip_f32', [$tDryBulb, $vapPres], ['float'])[0];
    }

    /**
     * Enthalpy of saturated air from dry-bulb temperature and pressure.
     *
     * C function: `rm_psychro_sat_air_enthalpy_si`
     */
    public static function satAirEnthalpySi(float $tDryBulb, float $pressure): float
    {
        return Native::call('rm_psychro_sat_air_enthalpy_si', [$tDryBulb, $pressure], ['double'])[0];
    }

    /**
     * Enthalpy of saturated air from dry-bulb temperature and pressure.
     *
     * C function: `rm_psychro_sat_air_enthalpy_si_f32`
     */
    public static function satAirEnthalpySiF32(float $tDryBulb, float $pressure): float
    {
        return Native::call('rm_psychro_sat_air_enthalpy_si_f32', [$tDryBulb, $pressure], ['float'])[0];
    }

    /**
     * Enthalpy of saturated air from dry-bulb temperature and pressure.
     *
     * C function: `rm_psychro_sat_air_enthalpy_ip`
     */
    public static function satAirEnthalpyIp(float $tDryBulb, float $pressure): float
    {
        return Native::call('rm_psychro_sat_air_enthalpy_ip', [$tDryBulb, $pressure], ['double'])[0];
    }

    /**
     * Enthalpy of saturated air from dry-bulb temperature and pressure.
     *
     * C function: `rm_psychro_sat_air_enthalpy_ip_f32`
     */
    public static function satAirEnthalpyIpF32(float $tDryBulb, float $pressure): float
    {
        return Native::call('rm_psychro_sat_air_enthalpy_ip_f32', [$tDryBulb, $pressure], ['float'])[0];
    }

    /**
     * Humidity ratio of saturated air from dry-bulb temperature and pressure.
     *
     * C function: `rm_psychro_sat_hum_ratio_si`
     */
    public static function satHumRatioSi(float $tDryBulb, float $pressure): float
    {
        return Native::call('rm_psychro_sat_hum_ratio_si', [$tDryBulb, $pressure], ['double'])[0];
    }

    /**
     * Humidity ratio of saturated air from dry-bulb temperature and pressure.
     *
     * C function: `rm_psychro_sat_hum_ratio_si_f32`
     */
    public static function satHumRatioSiF32(float $tDryBulb, float $pressure): float
    {
        return Native::call('rm_psychro_sat_hum_ratio_si_f32', [$tDryBulb, $pressure], ['float'])[0];
    }

    /**
     * Humidity ratio of saturated air from dry-bulb temperature and pressure.
     *
     * C function: `rm_psychro_sat_hum_ratio_ip`
     */
    public static function satHumRatioIp(float $tDryBulb, float $pressure): float
    {
        return Native::call('rm_psychro_sat_hum_ratio_ip', [$tDryBulb, $pressure], ['double'])[0];
    }

    /**
     * Humidity ratio of saturated air from dry-bulb temperature and pressure.
     *
     * C function: `rm_psychro_sat_hum_ratio_ip_f32`
     */
    public static function satHumRatioIpF32(float $tDryBulb, float $pressure): float
    {
        return Native::call('rm_psychro_sat_hum_ratio_ip_f32', [$tDryBulb, $pressure], ['float'])[0];
    }

    /**
     * Saturation vapour pressure of water over ice or liquid water, from dry-bulb temperature.
     *
     * C function: `rm_psychro_sat_vap_pres_si`
     */
    public static function satVapPresSi(float $tDryBulb): float
    {
        return Native::call('rm_psychro_sat_vap_pres_si', [$tDryBulb], ['double'])[0];
    }

    /**
     * Saturation vapour pressure of water over ice or liquid water, from dry-bulb temperature.
     *
     * C function: `rm_psychro_sat_vap_pres_si_f32`
     */
    public static function satVapPresSiF32(float $tDryBulb): float
    {
        return Native::call('rm_psychro_sat_vap_pres_si_f32', [$tDryBulb], ['float'])[0];
    }

    /**
     * Saturation vapour pressure of water over ice or liquid water, from dry-bulb temperature.
     *
     * C function: `rm_psychro_sat_vap_pres_ip`
     */
    public static function satVapPresIp(float $tDryBulb): float
    {
        return Native::call('rm_psychro_sat_vap_pres_ip', [$tDryBulb], ['double'])[0];
    }

    /**
     * Saturation vapour pressure of water over ice or liquid water, from dry-bulb temperature.
     *
     * C function: `rm_psychro_sat_vap_pres_ip_f32`
     */
    public static function satVapPresIpF32(float $tDryBulb): float
    {
        return Native::call('rm_psychro_sat_vap_pres_ip_f32', [$tDryBulb], ['float'])[0];
    }

    /**
     * Sea-level pressure from station pressure, altitude and dry-bulb temperature.
     *
     * C function: `rm_psychro_sea_level_pressure_si`
     */
    public static function seaLevelPressureSi(
        float $stationPressure,
        float $altitude,
        float $tDryBulb,
    ): float
    {
        return Native::call('rm_psychro_sea_level_pressure_si', [$stationPressure, $altitude, $tDryBulb], ['double'])[0];
    }

    /**
     * Sea-level pressure from station pressure, altitude and dry-bulb temperature.
     *
     * C function: `rm_psychro_sea_level_pressure_si_f32`
     */
    public static function seaLevelPressureSiF32(
        float $stationPressure,
        float $altitude,
        float $tDryBulb,
    ): float
    {
        return Native::call('rm_psychro_sea_level_pressure_si_f32', [$stationPressure, $altitude, $tDryBulb], ['float'])[0];
    }

    /**
     * Sea-level pressure from station pressure, altitude and dry-bulb temperature.
     *
     * C function: `rm_psychro_sea_level_pressure_ip`
     */
    public static function seaLevelPressureIp(
        float $stationPressure,
        float $altitude,
        float $tDryBulb,
    ): float
    {
        return Native::call('rm_psychro_sea_level_pressure_ip', [$stationPressure, $altitude, $tDryBulb], ['double'])[0];
    }

    /**
     * Sea-level pressure from station pressure, altitude and dry-bulb temperature.
     *
     * C function: `rm_psychro_sea_level_pressure_ip_f32`
     */
    public static function seaLevelPressureIpF32(
        float $stationPressure,
        float $altitude,
        float $tDryBulb,
    ): float
    {
        return Native::call('rm_psychro_sea_level_pressure_ip_f32', [$stationPressure, $altitude, $tDryBulb], ['float'])[0];
    }

    /**
     * Specific humidity (water per mass of moist air) from humidity ratio.
     *
     * C function: `rm_psychro_specific_hum_from_hum_ratio_si`
     */
    public static function specificHumFromHumRatioSi(float $humRatio): float
    {
        return Native::call('rm_psychro_specific_hum_from_hum_ratio_si', [$humRatio], ['double'])[0];
    }

    /**
     * Specific humidity (water per mass of moist air) from humidity ratio.
     *
     * C function: `rm_psychro_specific_hum_from_hum_ratio_si_f32`
     */
    public static function specificHumFromHumRatioSiF32(float $humRatio): float
    {
        return Native::call('rm_psychro_specific_hum_from_hum_ratio_si_f32', [$humRatio], ['float'])[0];
    }

    /**
     * Specific humidity (water per mass of moist air) from humidity ratio.
     *
     * C function: `rm_psychro_specific_hum_from_hum_ratio_ip`
     */
    public static function specificHumFromHumRatioIp(float $humRatio): float
    {
        return Native::call('rm_psychro_specific_hum_from_hum_ratio_ip', [$humRatio], ['double'])[0];
    }

    /**
     * Specific humidity (water per mass of moist air) from humidity ratio.
     *
     * C function: `rm_psychro_specific_hum_from_hum_ratio_ip_f32`
     */
    public static function specificHumFromHumRatioIpF32(float $humRatio): float
    {
        return Native::call('rm_psychro_specific_hum_from_hum_ratio_ip_f32', [$humRatio], ['float'])[0];
    }

    /**
     * Pressure of the standard atmosphere at an altitude.
     *
     * C function: `rm_psychro_standard_atm_pressure_si`
     */
    public static function standardAtmPressureSi(float $altitude): float
    {
        return Native::call('rm_psychro_standard_atm_pressure_si', [$altitude], ['double'])[0];
    }

    /**
     * Pressure of the standard atmosphere at an altitude.
     *
     * C function: `rm_psychro_standard_atm_pressure_si_f32`
     */
    public static function standardAtmPressureSiF32(float $altitude): float
    {
        return Native::call('rm_psychro_standard_atm_pressure_si_f32', [$altitude], ['float'])[0];
    }

    /**
     * Pressure of the standard atmosphere at an altitude.
     *
     * C function: `rm_psychro_standard_atm_pressure_ip`
     */
    public static function standardAtmPressureIp(float $altitude): float
    {
        return Native::call('rm_psychro_standard_atm_pressure_ip', [$altitude], ['double'])[0];
    }

    /**
     * Pressure of the standard atmosphere at an altitude.
     *
     * C function: `rm_psychro_standard_atm_pressure_ip_f32`
     */
    public static function standardAtmPressureIpF32(float $altitude): float
    {
        return Native::call('rm_psychro_standard_atm_pressure_ip_f32', [$altitude], ['float'])[0];
    }

    /**
     * Temperature of the standard atmosphere at an altitude.
     *
     * C function: `rm_psychro_standard_atm_temperature_si`
     */
    public static function standardAtmTemperatureSi(float $altitude): float
    {
        return Native::call('rm_psychro_standard_atm_temperature_si', [$altitude], ['double'])[0];
    }

    /**
     * Temperature of the standard atmosphere at an altitude.
     *
     * C function: `rm_psychro_standard_atm_temperature_si_f32`
     */
    public static function standardAtmTemperatureSiF32(float $altitude): float
    {
        return Native::call('rm_psychro_standard_atm_temperature_si_f32', [$altitude], ['float'])[0];
    }

    /**
     * Temperature of the standard atmosphere at an altitude.
     *
     * C function: `rm_psychro_standard_atm_temperature_ip`
     */
    public static function standardAtmTemperatureIp(float $altitude): float
    {
        return Native::call('rm_psychro_standard_atm_temperature_ip', [$altitude], ['double'])[0];
    }

    /**
     * Temperature of the standard atmosphere at an altitude.
     *
     * C function: `rm_psychro_standard_atm_temperature_ip_f32`
     */
    public static function standardAtmTemperatureIpF32(float $altitude): float
    {
        return Native::call('rm_psychro_standard_atm_temperature_ip_f32', [$altitude], ['float'])[0];
    }

    /**
     * Station pressure from sea-level pressure, altitude and dry-bulb temperature (inverse of sea_level_pressure).
     *
     * C function: `rm_psychro_station_pressure_si`
     */
    public static function stationPressureSi(
        float $seaLevelPressure,
        float $altitude,
        float $tDryBulb,
    ): float
    {
        return Native::call('rm_psychro_station_pressure_si', [$seaLevelPressure, $altitude, $tDryBulb], ['double'])[0];
    }

    /**
     * Station pressure from sea-level pressure, altitude and dry-bulb temperature (inverse of sea_level_pressure).
     *
     * C function: `rm_psychro_station_pressure_si_f32`
     */
    public static function stationPressureSiF32(
        float $seaLevelPressure,
        float $altitude,
        float $tDryBulb,
    ): float
    {
        return Native::call('rm_psychro_station_pressure_si_f32', [$seaLevelPressure, $altitude, $tDryBulb], ['float'])[0];
    }

    /**
     * Station pressure from sea-level pressure, altitude and dry-bulb temperature (inverse of sea_level_pressure).
     *
     * C function: `rm_psychro_station_pressure_ip`
     */
    public static function stationPressureIp(
        float $seaLevelPressure,
        float $altitude,
        float $tDryBulb,
    ): float
    {
        return Native::call('rm_psychro_station_pressure_ip', [$seaLevelPressure, $altitude, $tDryBulb], ['double'])[0];
    }

    /**
     * Station pressure from sea-level pressure, altitude and dry-bulb temperature (inverse of sea_level_pressure).
     *
     * C function: `rm_psychro_station_pressure_ip_f32`
     */
    public static function stationPressureIpF32(
        float $seaLevelPressure,
        float $altitude,
        float $tDryBulb,
    ): float
    {
        return Native::call('rm_psychro_station_pressure_ip_f32', [$seaLevelPressure, $altitude, $tDryBulb], ['float'])[0];
    }

    /**
     * Convert a temperature from kelvin to degrees Celsius.
     *
     * C function: `rm_psychro_t_celsius_from_t_kelvin_si`
     */
    public static function tCelsiusFromTKelvinSi(float $tKelvin): float
    {
        return Native::call('rm_psychro_t_celsius_from_t_kelvin_si', [$tKelvin], ['double'])[0];
    }

    /**
     * Convert a temperature from kelvin to degrees Celsius.
     *
     * C function: `rm_psychro_t_celsius_from_t_kelvin_si_f32`
     */
    public static function tCelsiusFromTKelvinSiF32(float $tKelvin): float
    {
        return Native::call('rm_psychro_t_celsius_from_t_kelvin_si_f32', [$tKelvin], ['float'])[0];
    }

    /**
     * Dew-point temperature from dry-bulb temperature, humidity ratio and pressure.
     *
     * C function: `rm_psychro_t_dew_point_from_hum_ratio_si`
     */
    public static function tDewPointFromHumRatioSi(
        float $tDryBulb,
        float $humRatio,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_t_dew_point_from_hum_ratio_si', [$tDryBulb, $humRatio, $pressure], ['double'])[0];
    }

    /**
     * Dew-point temperature from dry-bulb temperature, humidity ratio and pressure.
     *
     * C function: `rm_psychro_t_dew_point_from_hum_ratio_si_f32`
     */
    public static function tDewPointFromHumRatioSiF32(
        float $tDryBulb,
        float $humRatio,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_t_dew_point_from_hum_ratio_si_f32', [$tDryBulb, $humRatio, $pressure], ['float'])[0];
    }

    /**
     * Dew-point temperature from dry-bulb temperature, humidity ratio and pressure.
     *
     * C function: `rm_psychro_t_dew_point_from_hum_ratio_ip`
     */
    public static function tDewPointFromHumRatioIp(
        float $tDryBulb,
        float $humRatio,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_t_dew_point_from_hum_ratio_ip', [$tDryBulb, $humRatio, $pressure], ['double'])[0];
    }

    /**
     * Dew-point temperature from dry-bulb temperature, humidity ratio and pressure.
     *
     * C function: `rm_psychro_t_dew_point_from_hum_ratio_ip_f32`
     */
    public static function tDewPointFromHumRatioIpF32(
        float $tDryBulb,
        float $humRatio,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_t_dew_point_from_hum_ratio_ip_f32', [$tDryBulb, $humRatio, $pressure], ['float'])[0];
    }

    /**
     * Dew-point temperature from dry-bulb temperature and relative humidity.
     *
     * C function: `rm_psychro_t_dew_point_from_rel_hum_si`
     */
    public static function tDewPointFromRelHumSi(float $tDryBulb, float $relHum): float
    {
        return Native::call('rm_psychro_t_dew_point_from_rel_hum_si', [$tDryBulb, $relHum], ['double'])[0];
    }

    /**
     * Dew-point temperature from dry-bulb temperature and relative humidity.
     *
     * C function: `rm_psychro_t_dew_point_from_rel_hum_si_f32`
     */
    public static function tDewPointFromRelHumSiF32(float $tDryBulb, float $relHum): float
    {
        return Native::call('rm_psychro_t_dew_point_from_rel_hum_si_f32', [$tDryBulb, $relHum], ['float'])[0];
    }

    /**
     * Dew-point temperature from dry-bulb temperature and relative humidity.
     *
     * C function: `rm_psychro_t_dew_point_from_rel_hum_ip`
     */
    public static function tDewPointFromRelHumIp(float $tDryBulb, float $relHum): float
    {
        return Native::call('rm_psychro_t_dew_point_from_rel_hum_ip', [$tDryBulb, $relHum], ['double'])[0];
    }

    /**
     * Dew-point temperature from dry-bulb temperature and relative humidity.
     *
     * C function: `rm_psychro_t_dew_point_from_rel_hum_ip_f32`
     */
    public static function tDewPointFromRelHumIpF32(float $tDryBulb, float $relHum): float
    {
        return Native::call('rm_psychro_t_dew_point_from_rel_hum_ip_f32', [$tDryBulb, $relHum], ['float'])[0];
    }

    /**
     * Dew-point temperature from dry-bulb and wet-bulb temperatures and pressure.
     *
     * C function: `rm_psychro_t_dew_point_from_t_wet_bulb_si`
     */
    public static function tDewPointFromTWetBulbSi(
        float $tDryBulb,
        float $tWetBulb,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_t_dew_point_from_t_wet_bulb_si', [$tDryBulb, $tWetBulb, $pressure], ['double'])[0];
    }

    /**
     * Dew-point temperature from dry-bulb and wet-bulb temperatures and pressure.
     *
     * C function: `rm_psychro_t_dew_point_from_t_wet_bulb_si_f32`
     */
    public static function tDewPointFromTWetBulbSiF32(
        float $tDryBulb,
        float $tWetBulb,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_t_dew_point_from_t_wet_bulb_si_f32', [$tDryBulb, $tWetBulb, $pressure], ['float'])[0];
    }

    /**
     * Dew-point temperature from dry-bulb and wet-bulb temperatures and pressure.
     *
     * C function: `rm_psychro_t_dew_point_from_t_wet_bulb_ip`
     */
    public static function tDewPointFromTWetBulbIp(
        float $tDryBulb,
        float $tWetBulb,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_t_dew_point_from_t_wet_bulb_ip', [$tDryBulb, $tWetBulb, $pressure], ['double'])[0];
    }

    /**
     * Dew-point temperature from dry-bulb and wet-bulb temperatures and pressure.
     *
     * C function: `rm_psychro_t_dew_point_from_t_wet_bulb_ip_f32`
     */
    public static function tDewPointFromTWetBulbIpF32(
        float $tDryBulb,
        float $tWetBulb,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_t_dew_point_from_t_wet_bulb_ip_f32', [$tDryBulb, $tWetBulb, $pressure], ['float'])[0];
    }

    /**
     * Dew-point temperature from vapour pressure, by inverting eqn 5 and 6.
     *
     * C function: `rm_psychro_t_dew_point_from_vap_pres_si`
     */
    public static function tDewPointFromVapPresSi(float $tDryBulb, float $vapPres): float
    {
        return Native::call('rm_psychro_t_dew_point_from_vap_pres_si', [$tDryBulb, $vapPres], ['double'])[0];
    }

    /**
     * Dew-point temperature from vapour pressure, by inverting eqn 5 and 6.
     *
     * C function: `rm_psychro_t_dew_point_from_vap_pres_si_f32`
     */
    public static function tDewPointFromVapPresSiF32(float $tDryBulb, float $vapPres): float
    {
        return Native::call('rm_psychro_t_dew_point_from_vap_pres_si_f32', [$tDryBulb, $vapPres], ['float'])[0];
    }

    /**
     * Dew-point temperature from vapour pressure, by inverting eqn 5 and 6.
     *
     * C function: `rm_psychro_t_dew_point_from_vap_pres_ip`
     */
    public static function tDewPointFromVapPresIp(float $tDryBulb, float $vapPres): float
    {
        return Native::call('rm_psychro_t_dew_point_from_vap_pres_ip', [$tDryBulb, $vapPres], ['double'])[0];
    }

    /**
     * Dew-point temperature from vapour pressure, by inverting eqn 5 and 6.
     *
     * C function: `rm_psychro_t_dew_point_from_vap_pres_ip_f32`
     */
    public static function tDewPointFromVapPresIpF32(float $tDryBulb, float $vapPres): float
    {
        return Native::call('rm_psychro_t_dew_point_from_vap_pres_ip_f32', [$tDryBulb, $vapPres], ['float'])[0];
    }

    /**
     * Dry-bulb temperature from moist-air enthalpy and humidity ratio.
     *
     * C function: `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si`
     */
    public static function tDryBulbFromEnthalpyAndHumRatioSi(
        float $enthalpy,
        float $humRatio,
    ): float
    {
        return Native::call('rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si', [$enthalpy, $humRatio], ['double'])[0];
    }

    /**
     * Batch: scalar units and guards apply to every lane. Status 0 means success;
     * Each input is a list of numbers; the call gives one row for each place.
     *
     * C function: `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_batch`
     */
    public static function tDryBulbFromEnthalpyAndHumRatioSiBatch(
        array $enthalpy,
        array $humRatio,
    ): BatchResult
    {
        return Native::batch('rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_batch', 'double', [$enthalpy, $humRatio], [['out', 'double']], null);
    }

    /**
     * Batch with statistics. Same values and status as the plain batch call; out and
     * Each input is a list of numbers; the call gives one row for each place.
     *
     * C function: `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_batch_stats`
     */
    public static function tDryBulbFromEnthalpyAndHumRatioSiBatchStats(
        array $enthalpy,
        array $humRatio,
        int $firstRow = 0,
    ): BatchResult
    {
        return Native::batch('rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_batch_stats', 'double', [$enthalpy, $humRatio], [['out', 'double']], $firstRow);
    }

    /**
     * Dry-bulb temperature from moist-air enthalpy and humidity ratio.
     *
     * C function: `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_f32`
     */
    public static function tDryBulbFromEnthalpyAndHumRatioSiF32(
        float $enthalpy,
        float $humRatio,
    ): float
    {
        return Native::call('rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_f32', [$enthalpy, $humRatio], ['float'])[0];
    }

    /**
     * Batch: scalar units and guards apply to every lane. Status 0 means success;
     * Each input is a list of numbers; the call gives one row for each place.
     *
     * C function: `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_f32_batch`
     */
    public static function tDryBulbFromEnthalpyAndHumRatioSiF32Batch(
        array $enthalpy,
        array $humRatio,
    ): BatchResult
    {
        return Native::batch('rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_f32_batch', 'float', [$enthalpy, $humRatio], [['out', 'float']], null);
    }

    /**
     * Dry-bulb temperature from moist-air enthalpy and humidity ratio.
     *
     * C function: `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip`
     */
    public static function tDryBulbFromEnthalpyAndHumRatioIp(
        float $enthalpy,
        float $humRatio,
    ): float
    {
        return Native::call('rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip', [$enthalpy, $humRatio], ['double'])[0];
    }

    /**
     * Batch: scalar units and guards apply to every lane. Status 0 means success;
     * Each input is a list of numbers; the call gives one row for each place.
     *
     * C function: `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_batch`
     */
    public static function tDryBulbFromEnthalpyAndHumRatioIpBatch(
        array $enthalpy,
        array $humRatio,
    ): BatchResult
    {
        return Native::batch('rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_batch', 'double', [$enthalpy, $humRatio], [['out', 'double']], null);
    }

    /**
     * Batch with statistics. Same values and status as the plain batch call; out and
     * Each input is a list of numbers; the call gives one row for each place.
     *
     * C function: `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_batch_stats`
     */
    public static function tDryBulbFromEnthalpyAndHumRatioIpBatchStats(
        array $enthalpy,
        array $humRatio,
        int $firstRow = 0,
    ): BatchResult
    {
        return Native::batch('rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_batch_stats', 'double', [$enthalpy, $humRatio], [['out', 'double']], $firstRow);
    }

    /**
     * Dry-bulb temperature from moist-air enthalpy and humidity ratio.
     *
     * C function: `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_f32`
     */
    public static function tDryBulbFromEnthalpyAndHumRatioIpF32(
        float $enthalpy,
        float $humRatio,
    ): float
    {
        return Native::call('rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_f32', [$enthalpy, $humRatio], ['float'])[0];
    }

    /**
     * Batch: scalar units and guards apply to every lane. Status 0 means success;
     * Each input is a list of numbers; the call gives one row for each place.
     *
     * C function: `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_f32_batch`
     */
    public static function tDryBulbFromEnthalpyAndHumRatioIpF32Batch(
        array $enthalpy,
        array $humRatio,
    ): BatchResult
    {
        return Native::batch('rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_f32_batch', 'float', [$enthalpy, $humRatio], [['out', 'float']], null);
    }

    /**
     * Dry-bulb temperature from moist-air specific volume, humidity ratio and pressure.
     *
     * C function: `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_si`
     */
    public static function tDryBulbFromMoistAirVolumeAndHumRatioSi(
        float $volume,
        float $humRatio,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_si', [$volume, $humRatio, $pressure], ['double'])[0];
    }

    /**
     * Dry-bulb temperature from moist-air specific volume, humidity ratio and pressure.
     *
     * C function: `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_si_f32`
     */
    public static function tDryBulbFromMoistAirVolumeAndHumRatioSiF32(
        float $volume,
        float $humRatio,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_si_f32', [$volume, $humRatio, $pressure], ['float'])[0];
    }

    /**
     * Dry-bulb temperature from moist-air specific volume, humidity ratio and pressure.
     *
     * C function: `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip`
     */
    public static function tDryBulbFromMoistAirVolumeAndHumRatioIp(
        float $volume,
        float $humRatio,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip', [$volume, $humRatio, $pressure], ['double'])[0];
    }

    /**
     * Dry-bulb temperature from moist-air specific volume, humidity ratio and pressure.
     *
     * C function: `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip_f32`
     */
    public static function tDryBulbFromMoistAirVolumeAndHumRatioIpF32(
        float $volume,
        float $humRatio,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip_f32', [$volume, $humRatio, $pressure], ['float'])[0];
    }

    /**
     * Convert a temperature from degrees Rankine to degrees Fahrenheit.
     *
     * C function: `rm_psychro_t_fahrenheit_from_t_rankine_ip`
     */
    public static function tFahrenheitFromTRankineIp(float $tRankine): float
    {
        return Native::call('rm_psychro_t_fahrenheit_from_t_rankine_ip', [$tRankine], ['double'])[0];
    }

    /**
     * Convert a temperature from degrees Rankine to degrees Fahrenheit.
     *
     * C function: `rm_psychro_t_fahrenheit_from_t_rankine_ip_f32`
     */
    public static function tFahrenheitFromTRankineIpF32(float $tRankine): float
    {
        return Native::call('rm_psychro_t_fahrenheit_from_t_rankine_ip_f32', [$tRankine], ['float'])[0];
    }

    /**
     * Convert a temperature from degrees Celsius to kelvin.
     *
     * C function: `rm_psychro_t_kelvin_from_t_celsius_si`
     */
    public static function tKelvinFromTCelsiusSi(float $tCelsius): float
    {
        return Native::call('rm_psychro_t_kelvin_from_t_celsius_si', [$tCelsius], ['double'])[0];
    }

    /**
     * Convert a temperature from degrees Celsius to kelvin.
     *
     * C function: `rm_psychro_t_kelvin_from_t_celsius_si_f32`
     */
    public static function tKelvinFromTCelsiusSiF32(float $tCelsius): float
    {
        return Native::call('rm_psychro_t_kelvin_from_t_celsius_si_f32', [$tCelsius], ['float'])[0];
    }

    /**
     * Convert a temperature from degrees Fahrenheit to degrees Rankine.
     *
     * C function: `rm_psychro_t_rankine_from_t_fahrenheit_ip`
     */
    public static function tRankineFromTFahrenheitIp(float $tFahrenheit): float
    {
        return Native::call('rm_psychro_t_rankine_from_t_fahrenheit_ip', [$tFahrenheit], ['double'])[0];
    }

    /**
     * Convert a temperature from degrees Fahrenheit to degrees Rankine.
     *
     * C function: `rm_psychro_t_rankine_from_t_fahrenheit_ip_f32`
     */
    public static function tRankineFromTFahrenheitIpF32(float $tFahrenheit): float
    {
        return Native::call('rm_psychro_t_rankine_from_t_fahrenheit_ip_f32', [$tFahrenheit], ['float'])[0];
    }

    /**
     * Wet-bulb temperature from dry-bulb temperature, humidity ratio and pressure, by solving eqn 33 and 35.
     *
     * C function: `rm_psychro_t_wet_bulb_from_hum_ratio_si`
     */
    public static function tWetBulbFromHumRatioSi(
        float $tDryBulb,
        float $humRatio,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_t_wet_bulb_from_hum_ratio_si', [$tDryBulb, $humRatio, $pressure], ['double'])[0];
    }

    /**
     * Wet-bulb temperature from dry-bulb temperature, humidity ratio and pressure, by solving eqn 33 and 35.
     *
     * C function: `rm_psychro_t_wet_bulb_from_hum_ratio_si_f32`
     */
    public static function tWetBulbFromHumRatioSiF32(
        float $tDryBulb,
        float $humRatio,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_t_wet_bulb_from_hum_ratio_si_f32', [$tDryBulb, $humRatio, $pressure], ['float'])[0];
    }

    /**
     * Wet-bulb temperature from dry-bulb temperature, humidity ratio and pressure, by solving eqn 33 and 35.
     *
     * C function: `rm_psychro_t_wet_bulb_from_hum_ratio_ip`
     */
    public static function tWetBulbFromHumRatioIp(
        float $tDryBulb,
        float $humRatio,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_t_wet_bulb_from_hum_ratio_ip', [$tDryBulb, $humRatio, $pressure], ['double'])[0];
    }

    /**
     * Wet-bulb temperature from dry-bulb temperature, humidity ratio and pressure, by solving eqn 33 and 35.
     *
     * C function: `rm_psychro_t_wet_bulb_from_hum_ratio_ip_f32`
     */
    public static function tWetBulbFromHumRatioIpF32(
        float $tDryBulb,
        float $humRatio,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_t_wet_bulb_from_hum_ratio_ip_f32', [$tDryBulb, $humRatio, $pressure], ['float'])[0];
    }

    /**
     * Wet-bulb temperature from dry-bulb temperature, relative humidity and pressure.
     *
     * C function: `rm_psychro_t_wet_bulb_from_rel_hum_si`
     */
    public static function tWetBulbFromRelHumSi(
        float $tDryBulb,
        float $relHum,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_t_wet_bulb_from_rel_hum_si', [$tDryBulb, $relHum, $pressure], ['double'])[0];
    }

    /**
     * Wet-bulb temperature from dry-bulb temperature, relative humidity and pressure.
     *
     * C function: `rm_psychro_t_wet_bulb_from_rel_hum_si_f32`
     */
    public static function tWetBulbFromRelHumSiF32(
        float $tDryBulb,
        float $relHum,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_t_wet_bulb_from_rel_hum_si_f32', [$tDryBulb, $relHum, $pressure], ['float'])[0];
    }

    /**
     * Wet-bulb temperature from dry-bulb temperature, relative humidity and pressure.
     *
     * C function: `rm_psychro_t_wet_bulb_from_rel_hum_ip`
     */
    public static function tWetBulbFromRelHumIp(
        float $tDryBulb,
        float $relHum,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_t_wet_bulb_from_rel_hum_ip', [$tDryBulb, $relHum, $pressure], ['double'])[0];
    }

    /**
     * Wet-bulb temperature from dry-bulb temperature, relative humidity and pressure.
     *
     * C function: `rm_psychro_t_wet_bulb_from_rel_hum_ip_f32`
     */
    public static function tWetBulbFromRelHumIpF32(
        float $tDryBulb,
        float $relHum,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_t_wet_bulb_from_rel_hum_ip_f32', [$tDryBulb, $relHum, $pressure], ['float'])[0];
    }

    /**
     * Wet-bulb temperature from dry-bulb and dew-point temperatures and pressure.
     *
     * C function: `rm_psychro_t_wet_bulb_from_t_dew_point_si`
     */
    public static function tWetBulbFromTDewPointSi(
        float $tDryBulb,
        float $tDewPoint,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_t_wet_bulb_from_t_dew_point_si', [$tDryBulb, $tDewPoint, $pressure], ['double'])[0];
    }

    /**
     * Wet-bulb temperature from dry-bulb and dew-point temperatures and pressure.
     *
     * C function: `rm_psychro_t_wet_bulb_from_t_dew_point_si_f32`
     */
    public static function tWetBulbFromTDewPointSiF32(
        float $tDryBulb,
        float $tDewPoint,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_t_wet_bulb_from_t_dew_point_si_f32', [$tDryBulb, $tDewPoint, $pressure], ['float'])[0];
    }

    /**
     * Wet-bulb temperature from dry-bulb and dew-point temperatures and pressure.
     *
     * C function: `rm_psychro_t_wet_bulb_from_t_dew_point_ip`
     */
    public static function tWetBulbFromTDewPointIp(
        float $tDryBulb,
        float $tDewPoint,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_t_wet_bulb_from_t_dew_point_ip', [$tDryBulb, $tDewPoint, $pressure], ['double'])[0];
    }

    /**
     * Wet-bulb temperature from dry-bulb and dew-point temperatures and pressure.
     *
     * C function: `rm_psychro_t_wet_bulb_from_t_dew_point_ip_f32`
     */
    public static function tWetBulbFromTDewPointIpF32(
        float $tDryBulb,
        float $tDewPoint,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_t_wet_bulb_from_t_dew_point_ip_f32', [$tDryBulb, $tDewPoint, $pressure], ['float'])[0];
    }

    /**
     * Vapour pressure from humidity ratio and total pressure.
     *
     * C function: `rm_psychro_vap_pres_from_hum_ratio_si`
     */
    public static function vapPresFromHumRatioSi(float $humRatio, float $pressure): float
    {
        return Native::call('rm_psychro_vap_pres_from_hum_ratio_si', [$humRatio, $pressure], ['double'])[0];
    }

    /**
     * Vapour pressure from humidity ratio and total pressure.
     *
     * C function: `rm_psychro_vap_pres_from_hum_ratio_si_f32`
     */
    public static function vapPresFromHumRatioSiF32(float $humRatio, float $pressure): float
    {
        return Native::call('rm_psychro_vap_pres_from_hum_ratio_si_f32', [$humRatio, $pressure], ['float'])[0];
    }

    /**
     * Vapour pressure from humidity ratio and total pressure.
     *
     * C function: `rm_psychro_vap_pres_from_hum_ratio_ip`
     */
    public static function vapPresFromHumRatioIp(float $humRatio, float $pressure): float
    {
        return Native::call('rm_psychro_vap_pres_from_hum_ratio_ip', [$humRatio, $pressure], ['double'])[0];
    }

    /**
     * Vapour pressure from humidity ratio and total pressure.
     *
     * C function: `rm_psychro_vap_pres_from_hum_ratio_ip_f32`
     */
    public static function vapPresFromHumRatioIpF32(float $humRatio, float $pressure): float
    {
        return Native::call('rm_psychro_vap_pres_from_hum_ratio_ip_f32', [$humRatio, $pressure], ['float'])[0];
    }

    /**
     * Partial pressure of water vapour from dry-bulb temperature and relative humidity.
     *
     * C function: `rm_psychro_vap_pres_from_rel_hum_si`
     */
    public static function vapPresFromRelHumSi(float $tDryBulb, float $relHum): float
    {
        return Native::call('rm_psychro_vap_pres_from_rel_hum_si', [$tDryBulb, $relHum], ['double'])[0];
    }

    /**
     * Partial pressure of water vapour from dry-bulb temperature and relative humidity.
     *
     * C function: `rm_psychro_vap_pres_from_rel_hum_si_f32`
     */
    public static function vapPresFromRelHumSiF32(float $tDryBulb, float $relHum): float
    {
        return Native::call('rm_psychro_vap_pres_from_rel_hum_si_f32', [$tDryBulb, $relHum], ['float'])[0];
    }

    /**
     * Partial pressure of water vapour from dry-bulb temperature and relative humidity.
     *
     * C function: `rm_psychro_vap_pres_from_rel_hum_ip`
     */
    public static function vapPresFromRelHumIp(float $tDryBulb, float $relHum): float
    {
        return Native::call('rm_psychro_vap_pres_from_rel_hum_ip', [$tDryBulb, $relHum], ['double'])[0];
    }

    /**
     * Partial pressure of water vapour from dry-bulb temperature and relative humidity.
     *
     * C function: `rm_psychro_vap_pres_from_rel_hum_ip_f32`
     */
    public static function vapPresFromRelHumIpF32(float $tDryBulb, float $relHum): float
    {
        return Native::call('rm_psychro_vap_pres_from_rel_hum_ip_f32', [$tDryBulb, $relHum], ['float'])[0];
    }

    /**
     * Vapour pressure from dew-point temperature (the saturation pressure at the dew point).
     *
     * C function: `rm_psychro_vap_pres_from_t_dew_point_si`
     */
    public static function vapPresFromTDewPointSi(float $tDewPoint): float
    {
        return Native::call('rm_psychro_vap_pres_from_t_dew_point_si', [$tDewPoint], ['double'])[0];
    }

    /**
     * Vapour pressure from dew-point temperature (the saturation pressure at the dew point).
     *
     * C function: `rm_psychro_vap_pres_from_t_dew_point_si_f32`
     */
    public static function vapPresFromTDewPointSiF32(float $tDewPoint): float
    {
        return Native::call('rm_psychro_vap_pres_from_t_dew_point_si_f32', [$tDewPoint], ['float'])[0];
    }

    /**
     * Vapour pressure from dew-point temperature (the saturation pressure at the dew point).
     *
     * C function: `rm_psychro_vap_pres_from_t_dew_point_ip`
     */
    public static function vapPresFromTDewPointIp(float $tDewPoint): float
    {
        return Native::call('rm_psychro_vap_pres_from_t_dew_point_ip', [$tDewPoint], ['double'])[0];
    }

    /**
     * Vapour pressure from dew-point temperature (the saturation pressure at the dew point).
     *
     * C function: `rm_psychro_vap_pres_from_t_dew_point_ip_f32`
     */
    public static function vapPresFromTDewPointIpF32(float $tDewPoint): float
    {
        return Native::call('rm_psychro_vap_pres_from_t_dew_point_ip_f32', [$tDewPoint], ['float'])[0];
    }

    /**
     * Vapour pressure deficit: saturation pressure minus actual vapour pressure.
     *
     * C function: `rm_psychro_vapor_pressure_deficit_si`
     */
    public static function vaporPressureDeficitSi(
        float $tDryBulb,
        float $humRatio,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_vapor_pressure_deficit_si', [$tDryBulb, $humRatio, $pressure], ['double'])[0];
    }

    /**
     * Vapour pressure deficit: saturation pressure minus actual vapour pressure.
     *
     * C function: `rm_psychro_vapor_pressure_deficit_si_f32`
     */
    public static function vaporPressureDeficitSiF32(
        float $tDryBulb,
        float $humRatio,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_vapor_pressure_deficit_si_f32', [$tDryBulb, $humRatio, $pressure], ['float'])[0];
    }

    /**
     * Vapour pressure deficit: saturation pressure minus actual vapour pressure.
     *
     * C function: `rm_psychro_vapor_pressure_deficit_ip`
     */
    public static function vaporPressureDeficitIp(
        float $tDryBulb,
        float $humRatio,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_vapor_pressure_deficit_ip', [$tDryBulb, $humRatio, $pressure], ['double'])[0];
    }

    /**
     * Vapour pressure deficit: saturation pressure minus actual vapour pressure.
     *
     * C function: `rm_psychro_vapor_pressure_deficit_ip_f32`
     */
    public static function vaporPressureDeficitIpF32(
        float $tDryBulb,
        float $humRatio,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_vapor_pressure_deficit_ip_f32', [$tDryBulb, $humRatio, $pressure], ['float'])[0];
    }

    /**
     * Whole state of moist air; kind is RM_PSYCHRO_AIR_INPUT_*, second is a fraction
     *
     * C function: `rm_psychro_air_state_si`
     */
    public static function airStateSi(
        float $tDryBulb,
        int $kind,
        float $second,
        float $pressure,
    ): AirState
    {
        return AirState::fromC(Native::call('rm_psychro_air_state_si', [$tDryBulb, $kind, $second, $pressure], ['rm_psychro_air_state'])[0]);
    }
}
