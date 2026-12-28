<?php
// DO NOT EDIT. Written by tools/gen_php.py from the C headers.
declare(strict_types=1);

namespace RiceMath\Psychro;

/** The functions of the group PsychroUncertain. */
final class PsychroUncertain
{
    /**
     * calc_from_rel_hum: 3 inputs (t_dry_bulb, rel_hum, pressure); 7 outputs (hum_ratio, t_wet_bulb, t_dew_point, vap_pres, moist_air_enthalpy, moist_air_volume, degree_of_saturation).
     *
     * C function: `rm_psychro_calc_from_rel_hum_si_u`
     */
    public static function calcFromRelHumSiU(
        Measured $tDryBulb,
        Measured $relHum,
        Measured $pressure,
    ): CalcFromRelHumSiUResult
    {
        return new CalcFromRelHumSiUResult(...Native::call('rm_psychro_calc_from_rel_hum_si_u', [$tDryBulb->toC('rm_measured'), $relHum->toC('rm_measured'), $pressure->toC('rm_measured')], ['rm_measured_out', 'rm_measured_out', 'rm_measured_out', 'rm_measured_out', 'rm_measured_out', 'rm_measured_out', 'rm_measured_out']));
    }

    /**
     * calc_from_rel_hum: 3 inputs (t_dry_bulb, rel_hum, pressure); 7 outputs (hum_ratio, t_wet_bulb, t_dew_point, vap_pres, moist_air_enthalpy, moist_air_volume, degree_of_saturation).
     * Inputs in order: tDryBulb, relHum, pressure (3). Outputs: 7.
     *
     * C function: `rm_psychro_calc_from_rel_hum_si_propagate`
     */
    public static function calcFromRelHumSiPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_calc_from_rel_hum_si_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_calc_from_rel_hum_si_propagate', 'double', $values, $stdDevs, $corr, ['humRatio', 'tWetBulb', 'tDewPoint', 'vapPres', 'moistAirEnthalpy', 'moistAirVolume', 'degreeOfSaturation']);
    }

    /**
     * calc_from_rel_hum: 3 inputs (t_dry_bulb, rel_hum, pressure); 7 outputs (hum_ratio, t_wet_bulb, t_dew_point, vap_pres, moist_air_enthalpy, moist_air_volume, degree_of_saturation).
     *
     * C function: `rm_psychro_calc_from_rel_hum_si_f32_u`
     */
    public static function calcFromRelHumSiF32U(
        Measured $tDryBulb,
        Measured $relHum,
        Measured $pressure,
    ): CalcFromRelHumSiF32UResult
    {
        return new CalcFromRelHumSiF32UResult(...Native::call('rm_psychro_calc_from_rel_hum_si_f32_u', [$tDryBulb->toC('rm_measured_f32'), $relHum->toC('rm_measured_f32'), $pressure->toC('rm_measured_f32')], ['rm_measured_out_f32', 'rm_measured_out_f32', 'rm_measured_out_f32', 'rm_measured_out_f32', 'rm_measured_out_f32', 'rm_measured_out_f32', 'rm_measured_out_f32']));
    }

    /**
     * calc_from_rel_hum: 3 inputs (t_dry_bulb, rel_hum, pressure); 7 outputs (hum_ratio, t_wet_bulb, t_dew_point, vap_pres, moist_air_enthalpy, moist_air_volume, degree_of_saturation).
     * Inputs in order: tDryBulb, relHum, pressure (3). Outputs: 7.
     *
     * C function: `rm_psychro_calc_from_rel_hum_si_f32_propagate`
     */
    public static function calcFromRelHumSiF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_calc_from_rel_hum_si_f32_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_calc_from_rel_hum_si_f32_propagate', 'float', $values, $stdDevs, $corr, ['humRatio', 'tWetBulb', 'tDewPoint', 'vapPres', 'moistAirEnthalpy', 'moistAirVolume', 'degreeOfSaturation']);
    }

    /**
     * calc_from_rel_hum: 3 inputs (t_dry_bulb, rel_hum, pressure); 7 outputs (hum_ratio, t_wet_bulb, t_dew_point, vap_pres, moist_air_enthalpy, moist_air_volume, degree_of_saturation).
     *
     * C function: `rm_psychro_calc_from_rel_hum_ip_u`
     */
    public static function calcFromRelHumIpU(
        Measured $tDryBulb,
        Measured $relHum,
        Measured $pressure,
    ): CalcFromRelHumIpUResult
    {
        return new CalcFromRelHumIpUResult(...Native::call('rm_psychro_calc_from_rel_hum_ip_u', [$tDryBulb->toC('rm_measured'), $relHum->toC('rm_measured'), $pressure->toC('rm_measured')], ['rm_measured_out', 'rm_measured_out', 'rm_measured_out', 'rm_measured_out', 'rm_measured_out', 'rm_measured_out', 'rm_measured_out']));
    }

    /**
     * calc_from_rel_hum: 3 inputs (t_dry_bulb, rel_hum, pressure); 7 outputs (hum_ratio, t_wet_bulb, t_dew_point, vap_pres, moist_air_enthalpy, moist_air_volume, degree_of_saturation).
     * Inputs in order: tDryBulb, relHum, pressure (3). Outputs: 7.
     *
     * C function: `rm_psychro_calc_from_rel_hum_ip_propagate`
     */
    public static function calcFromRelHumIpPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_calc_from_rel_hum_ip_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_calc_from_rel_hum_ip_propagate', 'double', $values, $stdDevs, $corr, ['humRatio', 'tWetBulb', 'tDewPoint', 'vapPres', 'moistAirEnthalpy', 'moistAirVolume', 'degreeOfSaturation']);
    }

    /**
     * calc_from_rel_hum: 3 inputs (t_dry_bulb, rel_hum, pressure); 7 outputs (hum_ratio, t_wet_bulb, t_dew_point, vap_pres, moist_air_enthalpy, moist_air_volume, degree_of_saturation).
     *
     * C function: `rm_psychro_calc_from_rel_hum_ip_f32_u`
     */
    public static function calcFromRelHumIpF32U(
        Measured $tDryBulb,
        Measured $relHum,
        Measured $pressure,
    ): CalcFromRelHumIpF32UResult
    {
        return new CalcFromRelHumIpF32UResult(...Native::call('rm_psychro_calc_from_rel_hum_ip_f32_u', [$tDryBulb->toC('rm_measured_f32'), $relHum->toC('rm_measured_f32'), $pressure->toC('rm_measured_f32')], ['rm_measured_out_f32', 'rm_measured_out_f32', 'rm_measured_out_f32', 'rm_measured_out_f32', 'rm_measured_out_f32', 'rm_measured_out_f32', 'rm_measured_out_f32']));
    }

    /**
     * calc_from_rel_hum: 3 inputs (t_dry_bulb, rel_hum, pressure); 7 outputs (hum_ratio, t_wet_bulb, t_dew_point, vap_pres, moist_air_enthalpy, moist_air_volume, degree_of_saturation).
     * Inputs in order: tDryBulb, relHum, pressure (3). Outputs: 7.
     *
     * C function: `rm_psychro_calc_from_rel_hum_ip_f32_propagate`
     */
    public static function calcFromRelHumIpF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_calc_from_rel_hum_ip_f32_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_calc_from_rel_hum_ip_f32_propagate', 'float', $values, $stdDevs, $corr, ['humRatio', 'tWetBulb', 'tDewPoint', 'vapPres', 'moistAirEnthalpy', 'moistAirVolume', 'degreeOfSaturation']);
    }

    /**
     * calc_from_t_dew_point: 3 inputs (t_dry_bulb, t_dew_point, pressure); 7 outputs (hum_ratio, t_wet_bulb, rel_hum, vap_pres, moist_air_enthalpy, moist_air_volume, degree_of_saturation).
     *
     * C function: `rm_psychro_calc_from_t_dew_point_si_u`
     */
    public static function calcFromTDewPointSiU(
        Measured $tDryBulb,
        Measured $tDewPoint,
        Measured $pressure,
    ): CalcFromTDewPointSiUResult
    {
        return new CalcFromTDewPointSiUResult(...Native::call('rm_psychro_calc_from_t_dew_point_si_u', [$tDryBulb->toC('rm_measured'), $tDewPoint->toC('rm_measured'), $pressure->toC('rm_measured')], ['rm_measured_out', 'rm_measured_out', 'rm_measured_out', 'rm_measured_out', 'rm_measured_out', 'rm_measured_out', 'rm_measured_out']));
    }

    /**
     * calc_from_t_dew_point: 3 inputs (t_dry_bulb, t_dew_point, pressure); 7 outputs (hum_ratio, t_wet_bulb, rel_hum, vap_pres, moist_air_enthalpy, moist_air_volume, degree_of_saturation).
     * Inputs in order: tDryBulb, tDewPoint, pressure (3). Outputs: 7.
     *
     * C function: `rm_psychro_calc_from_t_dew_point_si_propagate`
     */
    public static function calcFromTDewPointSiPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_calc_from_t_dew_point_si_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_calc_from_t_dew_point_si_propagate', 'double', $values, $stdDevs, $corr, ['humRatio', 'tWetBulb', 'relHum', 'vapPres', 'moistAirEnthalpy', 'moistAirVolume', 'degreeOfSaturation']);
    }

    /**
     * calc_from_t_dew_point: 3 inputs (t_dry_bulb, t_dew_point, pressure); 7 outputs (hum_ratio, t_wet_bulb, rel_hum, vap_pres, moist_air_enthalpy, moist_air_volume, degree_of_saturation).
     *
     * C function: `rm_psychro_calc_from_t_dew_point_si_f32_u`
     */
    public static function calcFromTDewPointSiF32U(
        Measured $tDryBulb,
        Measured $tDewPoint,
        Measured $pressure,
    ): CalcFromTDewPointSiF32UResult
    {
        return new CalcFromTDewPointSiF32UResult(...Native::call('rm_psychro_calc_from_t_dew_point_si_f32_u', [$tDryBulb->toC('rm_measured_f32'), $tDewPoint->toC('rm_measured_f32'), $pressure->toC('rm_measured_f32')], ['rm_measured_out_f32', 'rm_measured_out_f32', 'rm_measured_out_f32', 'rm_measured_out_f32', 'rm_measured_out_f32', 'rm_measured_out_f32', 'rm_measured_out_f32']));
    }

    /**
     * calc_from_t_dew_point: 3 inputs (t_dry_bulb, t_dew_point, pressure); 7 outputs (hum_ratio, t_wet_bulb, rel_hum, vap_pres, moist_air_enthalpy, moist_air_volume, degree_of_saturation).
     * Inputs in order: tDryBulb, tDewPoint, pressure (3). Outputs: 7.
     *
     * C function: `rm_psychro_calc_from_t_dew_point_si_f32_propagate`
     */
    public static function calcFromTDewPointSiF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_calc_from_t_dew_point_si_f32_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_calc_from_t_dew_point_si_f32_propagate', 'float', $values, $stdDevs, $corr, ['humRatio', 'tWetBulb', 'relHum', 'vapPres', 'moistAirEnthalpy', 'moistAirVolume', 'degreeOfSaturation']);
    }

    /**
     * calc_from_t_dew_point: 3 inputs (t_dry_bulb, t_dew_point, pressure); 7 outputs (hum_ratio, t_wet_bulb, rel_hum, vap_pres, moist_air_enthalpy, moist_air_volume, degree_of_saturation).
     *
     * C function: `rm_psychro_calc_from_t_dew_point_ip_u`
     */
    public static function calcFromTDewPointIpU(
        Measured $tDryBulb,
        Measured $tDewPoint,
        Measured $pressure,
    ): CalcFromTDewPointIpUResult
    {
        return new CalcFromTDewPointIpUResult(...Native::call('rm_psychro_calc_from_t_dew_point_ip_u', [$tDryBulb->toC('rm_measured'), $tDewPoint->toC('rm_measured'), $pressure->toC('rm_measured')], ['rm_measured_out', 'rm_measured_out', 'rm_measured_out', 'rm_measured_out', 'rm_measured_out', 'rm_measured_out', 'rm_measured_out']));
    }

    /**
     * calc_from_t_dew_point: 3 inputs (t_dry_bulb, t_dew_point, pressure); 7 outputs (hum_ratio, t_wet_bulb, rel_hum, vap_pres, moist_air_enthalpy, moist_air_volume, degree_of_saturation).
     * Inputs in order: tDryBulb, tDewPoint, pressure (3). Outputs: 7.
     *
     * C function: `rm_psychro_calc_from_t_dew_point_ip_propagate`
     */
    public static function calcFromTDewPointIpPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_calc_from_t_dew_point_ip_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_calc_from_t_dew_point_ip_propagate', 'double', $values, $stdDevs, $corr, ['humRatio', 'tWetBulb', 'relHum', 'vapPres', 'moistAirEnthalpy', 'moistAirVolume', 'degreeOfSaturation']);
    }

    /**
     * calc_from_t_dew_point: 3 inputs (t_dry_bulb, t_dew_point, pressure); 7 outputs (hum_ratio, t_wet_bulb, rel_hum, vap_pres, moist_air_enthalpy, moist_air_volume, degree_of_saturation).
     *
     * C function: `rm_psychro_calc_from_t_dew_point_ip_f32_u`
     */
    public static function calcFromTDewPointIpF32U(
        Measured $tDryBulb,
        Measured $tDewPoint,
        Measured $pressure,
    ): CalcFromTDewPointIpF32UResult
    {
        return new CalcFromTDewPointIpF32UResult(...Native::call('rm_psychro_calc_from_t_dew_point_ip_f32_u', [$tDryBulb->toC('rm_measured_f32'), $tDewPoint->toC('rm_measured_f32'), $pressure->toC('rm_measured_f32')], ['rm_measured_out_f32', 'rm_measured_out_f32', 'rm_measured_out_f32', 'rm_measured_out_f32', 'rm_measured_out_f32', 'rm_measured_out_f32', 'rm_measured_out_f32']));
    }

    /**
     * calc_from_t_dew_point: 3 inputs (t_dry_bulb, t_dew_point, pressure); 7 outputs (hum_ratio, t_wet_bulb, rel_hum, vap_pres, moist_air_enthalpy, moist_air_volume, degree_of_saturation).
     * Inputs in order: tDryBulb, tDewPoint, pressure (3). Outputs: 7.
     *
     * C function: `rm_psychro_calc_from_t_dew_point_ip_f32_propagate`
     */
    public static function calcFromTDewPointIpF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_calc_from_t_dew_point_ip_f32_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_calc_from_t_dew_point_ip_f32_propagate', 'float', $values, $stdDevs, $corr, ['humRatio', 'tWetBulb', 'relHum', 'vapPres', 'moistAirEnthalpy', 'moistAirVolume', 'degreeOfSaturation']);
    }

    /**
     * calc_from_t_wet_bulb: 3 inputs (t_dry_bulb, t_wet_bulb, pressure); 7 outputs (hum_ratio, t_dew_point, rel_hum, vap_pres, moist_air_enthalpy, moist_air_volume, degree_of_saturation).
     *
     * C function: `rm_psychro_calc_from_t_wet_bulb_si_u`
     */
    public static function calcFromTWetBulbSiU(
        Measured $tDryBulb,
        Measured $tWetBulb,
        Measured $pressure,
    ): CalcFromTWetBulbSiUResult
    {
        return new CalcFromTWetBulbSiUResult(...Native::call('rm_psychro_calc_from_t_wet_bulb_si_u', [$tDryBulb->toC('rm_measured'), $tWetBulb->toC('rm_measured'), $pressure->toC('rm_measured')], ['rm_measured_out', 'rm_measured_out', 'rm_measured_out', 'rm_measured_out', 'rm_measured_out', 'rm_measured_out', 'rm_measured_out']));
    }

    /**
     * calc_from_t_wet_bulb: 3 inputs (t_dry_bulb, t_wet_bulb, pressure); 7 outputs (hum_ratio, t_dew_point, rel_hum, vap_pres, moist_air_enthalpy, moist_air_volume, degree_of_saturation).
     * Inputs in order: tDryBulb, tWetBulb, pressure (3). Outputs: 7.
     *
     * C function: `rm_psychro_calc_from_t_wet_bulb_si_propagate`
     */
    public static function calcFromTWetBulbSiPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_calc_from_t_wet_bulb_si_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_calc_from_t_wet_bulb_si_propagate', 'double', $values, $stdDevs, $corr, ['humRatio', 'tDewPoint', 'relHum', 'vapPres', 'moistAirEnthalpy', 'moistAirVolume', 'degreeOfSaturation']);
    }

    /**
     * calc_from_t_wet_bulb: 3 inputs (t_dry_bulb, t_wet_bulb, pressure); 7 outputs (hum_ratio, t_dew_point, rel_hum, vap_pres, moist_air_enthalpy, moist_air_volume, degree_of_saturation).
     *
     * C function: `rm_psychro_calc_from_t_wet_bulb_si_f32_u`
     */
    public static function calcFromTWetBulbSiF32U(
        Measured $tDryBulb,
        Measured $tWetBulb,
        Measured $pressure,
    ): CalcFromTWetBulbSiF32UResult
    {
        return new CalcFromTWetBulbSiF32UResult(...Native::call('rm_psychro_calc_from_t_wet_bulb_si_f32_u', [$tDryBulb->toC('rm_measured_f32'), $tWetBulb->toC('rm_measured_f32'), $pressure->toC('rm_measured_f32')], ['rm_measured_out_f32', 'rm_measured_out_f32', 'rm_measured_out_f32', 'rm_measured_out_f32', 'rm_measured_out_f32', 'rm_measured_out_f32', 'rm_measured_out_f32']));
    }

    /**
     * calc_from_t_wet_bulb: 3 inputs (t_dry_bulb, t_wet_bulb, pressure); 7 outputs (hum_ratio, t_dew_point, rel_hum, vap_pres, moist_air_enthalpy, moist_air_volume, degree_of_saturation).
     * Inputs in order: tDryBulb, tWetBulb, pressure (3). Outputs: 7.
     *
     * C function: `rm_psychro_calc_from_t_wet_bulb_si_f32_propagate`
     */
    public static function calcFromTWetBulbSiF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_calc_from_t_wet_bulb_si_f32_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_calc_from_t_wet_bulb_si_f32_propagate', 'float', $values, $stdDevs, $corr, ['humRatio', 'tDewPoint', 'relHum', 'vapPres', 'moistAirEnthalpy', 'moistAirVolume', 'degreeOfSaturation']);
    }

    /**
     * calc_from_t_wet_bulb: 3 inputs (t_dry_bulb, t_wet_bulb, pressure); 7 outputs (hum_ratio, t_dew_point, rel_hum, vap_pres, moist_air_enthalpy, moist_air_volume, degree_of_saturation).
     *
     * C function: `rm_psychro_calc_from_t_wet_bulb_ip_u`
     */
    public static function calcFromTWetBulbIpU(
        Measured $tDryBulb,
        Measured $tWetBulb,
        Measured $pressure,
    ): CalcFromTWetBulbIpUResult
    {
        return new CalcFromTWetBulbIpUResult(...Native::call('rm_psychro_calc_from_t_wet_bulb_ip_u', [$tDryBulb->toC('rm_measured'), $tWetBulb->toC('rm_measured'), $pressure->toC('rm_measured')], ['rm_measured_out', 'rm_measured_out', 'rm_measured_out', 'rm_measured_out', 'rm_measured_out', 'rm_measured_out', 'rm_measured_out']));
    }

    /**
     * calc_from_t_wet_bulb: 3 inputs (t_dry_bulb, t_wet_bulb, pressure); 7 outputs (hum_ratio, t_dew_point, rel_hum, vap_pres, moist_air_enthalpy, moist_air_volume, degree_of_saturation).
     * Inputs in order: tDryBulb, tWetBulb, pressure (3). Outputs: 7.
     *
     * C function: `rm_psychro_calc_from_t_wet_bulb_ip_propagate`
     */
    public static function calcFromTWetBulbIpPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_calc_from_t_wet_bulb_ip_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_calc_from_t_wet_bulb_ip_propagate', 'double', $values, $stdDevs, $corr, ['humRatio', 'tDewPoint', 'relHum', 'vapPres', 'moistAirEnthalpy', 'moistAirVolume', 'degreeOfSaturation']);
    }

    /**
     * calc_from_t_wet_bulb: 3 inputs (t_dry_bulb, t_wet_bulb, pressure); 7 outputs (hum_ratio, t_dew_point, rel_hum, vap_pres, moist_air_enthalpy, moist_air_volume, degree_of_saturation).
     *
     * C function: `rm_psychro_calc_from_t_wet_bulb_ip_f32_u`
     */
    public static function calcFromTWetBulbIpF32U(
        Measured $tDryBulb,
        Measured $tWetBulb,
        Measured $pressure,
    ): CalcFromTWetBulbIpF32UResult
    {
        return new CalcFromTWetBulbIpF32UResult(...Native::call('rm_psychro_calc_from_t_wet_bulb_ip_f32_u', [$tDryBulb->toC('rm_measured_f32'), $tWetBulb->toC('rm_measured_f32'), $pressure->toC('rm_measured_f32')], ['rm_measured_out_f32', 'rm_measured_out_f32', 'rm_measured_out_f32', 'rm_measured_out_f32', 'rm_measured_out_f32', 'rm_measured_out_f32', 'rm_measured_out_f32']));
    }

    /**
     * calc_from_t_wet_bulb: 3 inputs (t_dry_bulb, t_wet_bulb, pressure); 7 outputs (hum_ratio, t_dew_point, rel_hum, vap_pres, moist_air_enthalpy, moist_air_volume, degree_of_saturation).
     * Inputs in order: tDryBulb, tWetBulb, pressure (3). Outputs: 7.
     *
     * C function: `rm_psychro_calc_from_t_wet_bulb_ip_f32_propagate`
     */
    public static function calcFromTWetBulbIpF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_calc_from_t_wet_bulb_ip_f32_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_calc_from_t_wet_bulb_ip_f32_propagate', 'float', $values, $stdDevs, $corr, ['humRatio', 'tDewPoint', 'relHum', 'vapPres', 'moistAirEnthalpy', 'moistAirVolume', 'degreeOfSaturation']);
    }

    /**
     * degree_of_saturation: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (degree_of_saturation).
     *
     * C function: `rm_psychro_degree_of_saturation_si_u`
     */
    public static function degreeOfSaturationSiU(
        Measured $tDryBulb,
        Measured $humRatio,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_degree_of_saturation_si_u', [$tDryBulb->toC('rm_measured'), $humRatio->toC('rm_measured'), $pressure->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * degree_of_saturation: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (degree_of_saturation).
     * Inputs in order: tDryBulb, humRatio, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_degree_of_saturation_si_propagate`
     */
    public static function degreeOfSaturationSiPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_degree_of_saturation_si_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_degree_of_saturation_si_propagate', 'double', $values, $stdDevs, $corr, ['degreeOfSaturation']);
    }

    /**
     * degree_of_saturation: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (degree_of_saturation).
     *
     * C function: `rm_psychro_degree_of_saturation_si_f32_u`
     */
    public static function degreeOfSaturationSiF32U(
        Measured $tDryBulb,
        Measured $humRatio,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_degree_of_saturation_si_f32_u', [$tDryBulb->toC('rm_measured_f32'), $humRatio->toC('rm_measured_f32'), $pressure->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * degree_of_saturation: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (degree_of_saturation).
     * Inputs in order: tDryBulb, humRatio, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_degree_of_saturation_si_f32_propagate`
     */
    public static function degreeOfSaturationSiF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_degree_of_saturation_si_f32_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_degree_of_saturation_si_f32_propagate', 'float', $values, $stdDevs, $corr, ['degreeOfSaturation']);
    }

    /**
     * degree_of_saturation: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (degree_of_saturation).
     *
     * C function: `rm_psychro_degree_of_saturation_ip_u`
     */
    public static function degreeOfSaturationIpU(
        Measured $tDryBulb,
        Measured $humRatio,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_degree_of_saturation_ip_u', [$tDryBulb->toC('rm_measured'), $humRatio->toC('rm_measured'), $pressure->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * degree_of_saturation: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (degree_of_saturation).
     * Inputs in order: tDryBulb, humRatio, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_degree_of_saturation_ip_propagate`
     */
    public static function degreeOfSaturationIpPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_degree_of_saturation_ip_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_degree_of_saturation_ip_propagate', 'double', $values, $stdDevs, $corr, ['degreeOfSaturation']);
    }

    /**
     * degree_of_saturation: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (degree_of_saturation).
     *
     * C function: `rm_psychro_degree_of_saturation_ip_f32_u`
     */
    public static function degreeOfSaturationIpF32U(
        Measured $tDryBulb,
        Measured $humRatio,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_degree_of_saturation_ip_f32_u', [$tDryBulb->toC('rm_measured_f32'), $humRatio->toC('rm_measured_f32'), $pressure->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * degree_of_saturation: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (degree_of_saturation).
     * Inputs in order: tDryBulb, humRatio, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_degree_of_saturation_ip_f32_propagate`
     */
    public static function degreeOfSaturationIpF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_degree_of_saturation_ip_f32_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_degree_of_saturation_ip_f32_propagate', 'float', $values, $stdDevs, $corr, ['degreeOfSaturation']);
    }

    /**
     * dry_air_density: 2 inputs (t_dry_bulb, pressure); 1 outputs (dry_air_density).
     *
     * C function: `rm_psychro_dry_air_density_si_u`
     */
    public static function dryAirDensitySiU(Measured $tDryBulb, Measured $pressure): MeasuredOut
    {
        return Native::call('rm_psychro_dry_air_density_si_u', [$tDryBulb->toC('rm_measured'), $pressure->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * dry_air_density: 2 inputs (t_dry_bulb, pressure); 1 outputs (dry_air_density).
     * Inputs in order: tDryBulb, pressure (2). Outputs: 1.
     *
     * C function: `rm_psychro_dry_air_density_si_propagate`
     */
    public static function dryAirDensitySiPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_dry_air_density_si_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_dry_air_density_si_propagate', 'double', $values, $stdDevs, $corr, ['dryAirDensity']);
    }

    /**
     * dry_air_density: 2 inputs (t_dry_bulb, pressure); 1 outputs (dry_air_density).
     *
     * C function: `rm_psychro_dry_air_density_si_f32_u`
     */
    public static function dryAirDensitySiF32U(Measured $tDryBulb, Measured $pressure): MeasuredOut
    {
        return Native::call('rm_psychro_dry_air_density_si_f32_u', [$tDryBulb->toC('rm_measured_f32'), $pressure->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * dry_air_density: 2 inputs (t_dry_bulb, pressure); 1 outputs (dry_air_density).
     * Inputs in order: tDryBulb, pressure (2). Outputs: 1.
     *
     * C function: `rm_psychro_dry_air_density_si_f32_propagate`
     */
    public static function dryAirDensitySiF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_dry_air_density_si_f32_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_dry_air_density_si_f32_propagate', 'float', $values, $stdDevs, $corr, ['dryAirDensity']);
    }

    /**
     * dry_air_density: 2 inputs (t_dry_bulb, pressure); 1 outputs (dry_air_density).
     *
     * C function: `rm_psychro_dry_air_density_ip_u`
     */
    public static function dryAirDensityIpU(Measured $tDryBulb, Measured $pressure): MeasuredOut
    {
        return Native::call('rm_psychro_dry_air_density_ip_u', [$tDryBulb->toC('rm_measured'), $pressure->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * dry_air_density: 2 inputs (t_dry_bulb, pressure); 1 outputs (dry_air_density).
     * Inputs in order: tDryBulb, pressure (2). Outputs: 1.
     *
     * C function: `rm_psychro_dry_air_density_ip_propagate`
     */
    public static function dryAirDensityIpPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_dry_air_density_ip_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_dry_air_density_ip_propagate', 'double', $values, $stdDevs, $corr, ['dryAirDensity']);
    }

    /**
     * dry_air_density: 2 inputs (t_dry_bulb, pressure); 1 outputs (dry_air_density).
     *
     * C function: `rm_psychro_dry_air_density_ip_f32_u`
     */
    public static function dryAirDensityIpF32U(Measured $tDryBulb, Measured $pressure): MeasuredOut
    {
        return Native::call('rm_psychro_dry_air_density_ip_f32_u', [$tDryBulb->toC('rm_measured_f32'), $pressure->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * dry_air_density: 2 inputs (t_dry_bulb, pressure); 1 outputs (dry_air_density).
     * Inputs in order: tDryBulb, pressure (2). Outputs: 1.
     *
     * C function: `rm_psychro_dry_air_density_ip_f32_propagate`
     */
    public static function dryAirDensityIpF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_dry_air_density_ip_f32_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_dry_air_density_ip_f32_propagate', 'float', $values, $stdDevs, $corr, ['dryAirDensity']);
    }

    /**
     * dry_air_enthalpy: 1 inputs (t_dry_bulb); 1 outputs (dry_air_enthalpy).
     *
     * C function: `rm_psychro_dry_air_enthalpy_si_u`
     */
    public static function dryAirEnthalpySiU(Measured $tDryBulb): MeasuredOut
    {
        return Native::call('rm_psychro_dry_air_enthalpy_si_u', [$tDryBulb->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * dry_air_enthalpy: 1 inputs (t_dry_bulb); 1 outputs (dry_air_enthalpy).
     * Inputs in order: tDryBulb (1). Outputs: 1.
     *
     * C function: `rm_psychro_dry_air_enthalpy_si_propagate`
     */
    public static function dryAirEnthalpySiPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 1) {
            throw PsychroException::badArgument('rm_psychro_dry_air_enthalpy_si_propagate', 'values needs 1 numbers');
        }
        return Native::propagate('rm_psychro_dry_air_enthalpy_si_propagate', 'double', $values, $stdDevs, $corr, ['dryAirEnthalpy']);
    }

    /**
     * dry_air_enthalpy: 1 inputs (t_dry_bulb); 1 outputs (dry_air_enthalpy).
     *
     * C function: `rm_psychro_dry_air_enthalpy_si_f32_u`
     */
    public static function dryAirEnthalpySiF32U(Measured $tDryBulb): MeasuredOut
    {
        return Native::call('rm_psychro_dry_air_enthalpy_si_f32_u', [$tDryBulb->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * dry_air_enthalpy: 1 inputs (t_dry_bulb); 1 outputs (dry_air_enthalpy).
     * Inputs in order: tDryBulb (1). Outputs: 1.
     *
     * C function: `rm_psychro_dry_air_enthalpy_si_f32_propagate`
     */
    public static function dryAirEnthalpySiF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 1) {
            throw PsychroException::badArgument('rm_psychro_dry_air_enthalpy_si_f32_propagate', 'values needs 1 numbers');
        }
        return Native::propagate('rm_psychro_dry_air_enthalpy_si_f32_propagate', 'float', $values, $stdDevs, $corr, ['dryAirEnthalpy']);
    }

    /**
     * dry_air_enthalpy: 1 inputs (t_dry_bulb); 1 outputs (dry_air_enthalpy).
     *
     * C function: `rm_psychro_dry_air_enthalpy_ip_u`
     */
    public static function dryAirEnthalpyIpU(Measured $tDryBulb): MeasuredOut
    {
        return Native::call('rm_psychro_dry_air_enthalpy_ip_u', [$tDryBulb->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * dry_air_enthalpy: 1 inputs (t_dry_bulb); 1 outputs (dry_air_enthalpy).
     * Inputs in order: tDryBulb (1). Outputs: 1.
     *
     * C function: `rm_psychro_dry_air_enthalpy_ip_propagate`
     */
    public static function dryAirEnthalpyIpPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 1) {
            throw PsychroException::badArgument('rm_psychro_dry_air_enthalpy_ip_propagate', 'values needs 1 numbers');
        }
        return Native::propagate('rm_psychro_dry_air_enthalpy_ip_propagate', 'double', $values, $stdDevs, $corr, ['dryAirEnthalpy']);
    }

    /**
     * dry_air_enthalpy: 1 inputs (t_dry_bulb); 1 outputs (dry_air_enthalpy).
     *
     * C function: `rm_psychro_dry_air_enthalpy_ip_f32_u`
     */
    public static function dryAirEnthalpyIpF32U(Measured $tDryBulb): MeasuredOut
    {
        return Native::call('rm_psychro_dry_air_enthalpy_ip_f32_u', [$tDryBulb->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * dry_air_enthalpy: 1 inputs (t_dry_bulb); 1 outputs (dry_air_enthalpy).
     * Inputs in order: tDryBulb (1). Outputs: 1.
     *
     * C function: `rm_psychro_dry_air_enthalpy_ip_f32_propagate`
     */
    public static function dryAirEnthalpyIpF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 1) {
            throw PsychroException::badArgument('rm_psychro_dry_air_enthalpy_ip_f32_propagate', 'values needs 1 numbers');
        }
        return Native::propagate('rm_psychro_dry_air_enthalpy_ip_f32_propagate', 'float', $values, $stdDevs, $corr, ['dryAirEnthalpy']);
    }

    /**
     * dry_air_volume: 2 inputs (t_dry_bulb, pressure); 1 outputs (dry_air_volume).
     *
     * C function: `rm_psychro_dry_air_volume_si_u`
     */
    public static function dryAirVolumeSiU(Measured $tDryBulb, Measured $pressure): MeasuredOut
    {
        return Native::call('rm_psychro_dry_air_volume_si_u', [$tDryBulb->toC('rm_measured'), $pressure->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * dry_air_volume: 2 inputs (t_dry_bulb, pressure); 1 outputs (dry_air_volume).
     * Inputs in order: tDryBulb, pressure (2). Outputs: 1.
     *
     * C function: `rm_psychro_dry_air_volume_si_propagate`
     */
    public static function dryAirVolumeSiPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_dry_air_volume_si_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_dry_air_volume_si_propagate', 'double', $values, $stdDevs, $corr, ['dryAirVolume']);
    }

    /**
     * dry_air_volume: 2 inputs (t_dry_bulb, pressure); 1 outputs (dry_air_volume).
     *
     * C function: `rm_psychro_dry_air_volume_si_f32_u`
     */
    public static function dryAirVolumeSiF32U(Measured $tDryBulb, Measured $pressure): MeasuredOut
    {
        return Native::call('rm_psychro_dry_air_volume_si_f32_u', [$tDryBulb->toC('rm_measured_f32'), $pressure->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * dry_air_volume: 2 inputs (t_dry_bulb, pressure); 1 outputs (dry_air_volume).
     * Inputs in order: tDryBulb, pressure (2). Outputs: 1.
     *
     * C function: `rm_psychro_dry_air_volume_si_f32_propagate`
     */
    public static function dryAirVolumeSiF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_dry_air_volume_si_f32_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_dry_air_volume_si_f32_propagate', 'float', $values, $stdDevs, $corr, ['dryAirVolume']);
    }

    /**
     * dry_air_volume: 2 inputs (t_dry_bulb, pressure); 1 outputs (dry_air_volume).
     *
     * C function: `rm_psychro_dry_air_volume_ip_u`
     */
    public static function dryAirVolumeIpU(Measured $tDryBulb, Measured $pressure): MeasuredOut
    {
        return Native::call('rm_psychro_dry_air_volume_ip_u', [$tDryBulb->toC('rm_measured'), $pressure->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * dry_air_volume: 2 inputs (t_dry_bulb, pressure); 1 outputs (dry_air_volume).
     * Inputs in order: tDryBulb, pressure (2). Outputs: 1.
     *
     * C function: `rm_psychro_dry_air_volume_ip_propagate`
     */
    public static function dryAirVolumeIpPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_dry_air_volume_ip_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_dry_air_volume_ip_propagate', 'double', $values, $stdDevs, $corr, ['dryAirVolume']);
    }

    /**
     * dry_air_volume: 2 inputs (t_dry_bulb, pressure); 1 outputs (dry_air_volume).
     *
     * C function: `rm_psychro_dry_air_volume_ip_f32_u`
     */
    public static function dryAirVolumeIpF32U(Measured $tDryBulb, Measured $pressure): MeasuredOut
    {
        return Native::call('rm_psychro_dry_air_volume_ip_f32_u', [$tDryBulb->toC('rm_measured_f32'), $pressure->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * dry_air_volume: 2 inputs (t_dry_bulb, pressure); 1 outputs (dry_air_volume).
     * Inputs in order: tDryBulb, pressure (2). Outputs: 1.
     *
     * C function: `rm_psychro_dry_air_volume_ip_f32_propagate`
     */
    public static function dryAirVolumeIpF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_dry_air_volume_ip_f32_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_dry_air_volume_ip_f32_propagate', 'float', $values, $stdDevs, $corr, ['dryAirVolume']);
    }

    /**
     * hum_ratio_from_enthalpy_and_t_dry_bulb: 2 inputs (enthalpy, t_dry_bulb); 1 outputs (hum_ratio).
     *
     * C function: `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_si_u`
     */
    public static function humRatioFromEnthalpyAndTDryBulbSiU(
        Measured $enthalpy,
        Measured $tDryBulb,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_si_u', [$enthalpy->toC('rm_measured'), $tDryBulb->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * hum_ratio_from_enthalpy_and_t_dry_bulb: 2 inputs (enthalpy, t_dry_bulb); 1 outputs (hum_ratio).
     * Inputs in order: enthalpy, tDryBulb (2). Outputs: 1.
     *
     * C function: `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_si_propagate`
     */
    public static function humRatioFromEnthalpyAndTDryBulbSiPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_si_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_si_propagate', 'double', $values, $stdDevs, $corr, ['humRatio']);
    }

    /**
     * hum_ratio_from_enthalpy_and_t_dry_bulb: 2 inputs (enthalpy, t_dry_bulb); 1 outputs (hum_ratio).
     *
     * C function: `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_si_f32_u`
     */
    public static function humRatioFromEnthalpyAndTDryBulbSiF32U(
        Measured $enthalpy,
        Measured $tDryBulb,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_si_f32_u', [$enthalpy->toC('rm_measured_f32'), $tDryBulb->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * hum_ratio_from_enthalpy_and_t_dry_bulb: 2 inputs (enthalpy, t_dry_bulb); 1 outputs (hum_ratio).
     * Inputs in order: enthalpy, tDryBulb (2). Outputs: 1.
     *
     * C function: `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_si_f32_propagate`
     */
    public static function humRatioFromEnthalpyAndTDryBulbSiF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_si_f32_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_si_f32_propagate', 'float', $values, $stdDevs, $corr, ['humRatio']);
    }

    /**
     * hum_ratio_from_enthalpy_and_t_dry_bulb: 2 inputs (enthalpy, t_dry_bulb); 1 outputs (hum_ratio).
     *
     * C function: `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_ip_u`
     */
    public static function humRatioFromEnthalpyAndTDryBulbIpU(
        Measured $enthalpy,
        Measured $tDryBulb,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_ip_u', [$enthalpy->toC('rm_measured'), $tDryBulb->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * hum_ratio_from_enthalpy_and_t_dry_bulb: 2 inputs (enthalpy, t_dry_bulb); 1 outputs (hum_ratio).
     * Inputs in order: enthalpy, tDryBulb (2). Outputs: 1.
     *
     * C function: `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_ip_propagate`
     */
    public static function humRatioFromEnthalpyAndTDryBulbIpPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_ip_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_ip_propagate', 'double', $values, $stdDevs, $corr, ['humRatio']);
    }

    /**
     * hum_ratio_from_enthalpy_and_t_dry_bulb: 2 inputs (enthalpy, t_dry_bulb); 1 outputs (hum_ratio).
     *
     * C function: `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_ip_f32_u`
     */
    public static function humRatioFromEnthalpyAndTDryBulbIpF32U(
        Measured $enthalpy,
        Measured $tDryBulb,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_ip_f32_u', [$enthalpy->toC('rm_measured_f32'), $tDryBulb->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * hum_ratio_from_enthalpy_and_t_dry_bulb: 2 inputs (enthalpy, t_dry_bulb); 1 outputs (hum_ratio).
     * Inputs in order: enthalpy, tDryBulb (2). Outputs: 1.
     *
     * C function: `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_ip_f32_propagate`
     */
    public static function humRatioFromEnthalpyAndTDryBulbIpF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_ip_f32_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_ip_f32_propagate', 'float', $values, $stdDevs, $corr, ['humRatio']);
    }

    /**
     * hum_ratio_from_rel_hum: 3 inputs (t_dry_bulb, rel_hum, pressure); 1 outputs (hum_ratio).
     *
     * C function: `rm_psychro_hum_ratio_from_rel_hum_si_u`
     */
    public static function humRatioFromRelHumSiU(
        Measured $tDryBulb,
        Measured $relHum,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_hum_ratio_from_rel_hum_si_u', [$tDryBulb->toC('rm_measured'), $relHum->toC('rm_measured'), $pressure->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * hum_ratio_from_rel_hum: 3 inputs (t_dry_bulb, rel_hum, pressure); 1 outputs (hum_ratio).
     * Inputs in order: tDryBulb, relHum, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_hum_ratio_from_rel_hum_si_propagate`
     */
    public static function humRatioFromRelHumSiPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_hum_ratio_from_rel_hum_si_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_hum_ratio_from_rel_hum_si_propagate', 'double', $values, $stdDevs, $corr, ['humRatio']);
    }

    /**
     * hum_ratio_from_rel_hum: 3 inputs (t_dry_bulb, rel_hum, pressure); 1 outputs (hum_ratio).
     *
     * C function: `rm_psychro_hum_ratio_from_rel_hum_si_f32_u`
     */
    public static function humRatioFromRelHumSiF32U(
        Measured $tDryBulb,
        Measured $relHum,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_hum_ratio_from_rel_hum_si_f32_u', [$tDryBulb->toC('rm_measured_f32'), $relHum->toC('rm_measured_f32'), $pressure->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * hum_ratio_from_rel_hum: 3 inputs (t_dry_bulb, rel_hum, pressure); 1 outputs (hum_ratio).
     * Inputs in order: tDryBulb, relHum, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_hum_ratio_from_rel_hum_si_f32_propagate`
     */
    public static function humRatioFromRelHumSiF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_hum_ratio_from_rel_hum_si_f32_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_hum_ratio_from_rel_hum_si_f32_propagate', 'float', $values, $stdDevs, $corr, ['humRatio']);
    }

    /**
     * hum_ratio_from_rel_hum: 3 inputs (t_dry_bulb, rel_hum, pressure); 1 outputs (hum_ratio).
     *
     * C function: `rm_psychro_hum_ratio_from_rel_hum_ip_u`
     */
    public static function humRatioFromRelHumIpU(
        Measured $tDryBulb,
        Measured $relHum,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_hum_ratio_from_rel_hum_ip_u', [$tDryBulb->toC('rm_measured'), $relHum->toC('rm_measured'), $pressure->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * hum_ratio_from_rel_hum: 3 inputs (t_dry_bulb, rel_hum, pressure); 1 outputs (hum_ratio).
     * Inputs in order: tDryBulb, relHum, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_hum_ratio_from_rel_hum_ip_propagate`
     */
    public static function humRatioFromRelHumIpPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_hum_ratio_from_rel_hum_ip_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_hum_ratio_from_rel_hum_ip_propagate', 'double', $values, $stdDevs, $corr, ['humRatio']);
    }

    /**
     * hum_ratio_from_rel_hum: 3 inputs (t_dry_bulb, rel_hum, pressure); 1 outputs (hum_ratio).
     *
     * C function: `rm_psychro_hum_ratio_from_rel_hum_ip_f32_u`
     */
    public static function humRatioFromRelHumIpF32U(
        Measured $tDryBulb,
        Measured $relHum,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_hum_ratio_from_rel_hum_ip_f32_u', [$tDryBulb->toC('rm_measured_f32'), $relHum->toC('rm_measured_f32'), $pressure->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * hum_ratio_from_rel_hum: 3 inputs (t_dry_bulb, rel_hum, pressure); 1 outputs (hum_ratio).
     * Inputs in order: tDryBulb, relHum, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_hum_ratio_from_rel_hum_ip_f32_propagate`
     */
    public static function humRatioFromRelHumIpF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_hum_ratio_from_rel_hum_ip_f32_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_hum_ratio_from_rel_hum_ip_f32_propagate', 'float', $values, $stdDevs, $corr, ['humRatio']);
    }

    /**
     * hum_ratio_from_specific_hum: 1 inputs (specific_hum); 1 outputs (hum_ratio).
     *
     * C function: `rm_psychro_hum_ratio_from_specific_hum_si_u`
     */
    public static function humRatioFromSpecificHumSiU(Measured $specificHum): MeasuredOut
    {
        return Native::call('rm_psychro_hum_ratio_from_specific_hum_si_u', [$specificHum->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * hum_ratio_from_specific_hum: 1 inputs (specific_hum); 1 outputs (hum_ratio).
     * Inputs in order: specificHum (1). Outputs: 1.
     *
     * C function: `rm_psychro_hum_ratio_from_specific_hum_si_propagate`
     */
    public static function humRatioFromSpecificHumSiPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 1) {
            throw PsychroException::badArgument('rm_psychro_hum_ratio_from_specific_hum_si_propagate', 'values needs 1 numbers');
        }
        return Native::propagate('rm_psychro_hum_ratio_from_specific_hum_si_propagate', 'double', $values, $stdDevs, $corr, ['humRatio']);
    }

    /**
     * hum_ratio_from_specific_hum: 1 inputs (specific_hum); 1 outputs (hum_ratio).
     *
     * C function: `rm_psychro_hum_ratio_from_specific_hum_si_f32_u`
     */
    public static function humRatioFromSpecificHumSiF32U(Measured $specificHum): MeasuredOut
    {
        return Native::call('rm_psychro_hum_ratio_from_specific_hum_si_f32_u', [$specificHum->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * hum_ratio_from_specific_hum: 1 inputs (specific_hum); 1 outputs (hum_ratio).
     * Inputs in order: specificHum (1). Outputs: 1.
     *
     * C function: `rm_psychro_hum_ratio_from_specific_hum_si_f32_propagate`
     */
    public static function humRatioFromSpecificHumSiF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 1) {
            throw PsychroException::badArgument('rm_psychro_hum_ratio_from_specific_hum_si_f32_propagate', 'values needs 1 numbers');
        }
        return Native::propagate('rm_psychro_hum_ratio_from_specific_hum_si_f32_propagate', 'float', $values, $stdDevs, $corr, ['humRatio']);
    }

    /**
     * hum_ratio_from_specific_hum: 1 inputs (specific_hum); 1 outputs (hum_ratio).
     *
     * C function: `rm_psychro_hum_ratio_from_specific_hum_ip_u`
     */
    public static function humRatioFromSpecificHumIpU(Measured $specificHum): MeasuredOut
    {
        return Native::call('rm_psychro_hum_ratio_from_specific_hum_ip_u', [$specificHum->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * hum_ratio_from_specific_hum: 1 inputs (specific_hum); 1 outputs (hum_ratio).
     * Inputs in order: specificHum (1). Outputs: 1.
     *
     * C function: `rm_psychro_hum_ratio_from_specific_hum_ip_propagate`
     */
    public static function humRatioFromSpecificHumIpPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 1) {
            throw PsychroException::badArgument('rm_psychro_hum_ratio_from_specific_hum_ip_propagate', 'values needs 1 numbers');
        }
        return Native::propagate('rm_psychro_hum_ratio_from_specific_hum_ip_propagate', 'double', $values, $stdDevs, $corr, ['humRatio']);
    }

    /**
     * hum_ratio_from_specific_hum: 1 inputs (specific_hum); 1 outputs (hum_ratio).
     *
     * C function: `rm_psychro_hum_ratio_from_specific_hum_ip_f32_u`
     */
    public static function humRatioFromSpecificHumIpF32U(Measured $specificHum): MeasuredOut
    {
        return Native::call('rm_psychro_hum_ratio_from_specific_hum_ip_f32_u', [$specificHum->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * hum_ratio_from_specific_hum: 1 inputs (specific_hum); 1 outputs (hum_ratio).
     * Inputs in order: specificHum (1). Outputs: 1.
     *
     * C function: `rm_psychro_hum_ratio_from_specific_hum_ip_f32_propagate`
     */
    public static function humRatioFromSpecificHumIpF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 1) {
            throw PsychroException::badArgument('rm_psychro_hum_ratio_from_specific_hum_ip_f32_propagate', 'values needs 1 numbers');
        }
        return Native::propagate('rm_psychro_hum_ratio_from_specific_hum_ip_f32_propagate', 'float', $values, $stdDevs, $corr, ['humRatio']);
    }

    /**
     * hum_ratio_from_t_dew_point: 2 inputs (t_dew_point, pressure); 1 outputs (hum_ratio).
     *
     * C function: `rm_psychro_hum_ratio_from_t_dew_point_si_u`
     */
    public static function humRatioFromTDewPointSiU(
        Measured $tDewPoint,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_hum_ratio_from_t_dew_point_si_u', [$tDewPoint->toC('rm_measured'), $pressure->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * hum_ratio_from_t_dew_point: 2 inputs (t_dew_point, pressure); 1 outputs (hum_ratio).
     * Inputs in order: tDewPoint, pressure (2). Outputs: 1.
     *
     * C function: `rm_psychro_hum_ratio_from_t_dew_point_si_propagate`
     */
    public static function humRatioFromTDewPointSiPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_hum_ratio_from_t_dew_point_si_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_hum_ratio_from_t_dew_point_si_propagate', 'double', $values, $stdDevs, $corr, ['humRatio']);
    }

    /**
     * hum_ratio_from_t_dew_point: 2 inputs (t_dew_point, pressure); 1 outputs (hum_ratio).
     *
     * C function: `rm_psychro_hum_ratio_from_t_dew_point_si_f32_u`
     */
    public static function humRatioFromTDewPointSiF32U(
        Measured $tDewPoint,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_hum_ratio_from_t_dew_point_si_f32_u', [$tDewPoint->toC('rm_measured_f32'), $pressure->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * hum_ratio_from_t_dew_point: 2 inputs (t_dew_point, pressure); 1 outputs (hum_ratio).
     * Inputs in order: tDewPoint, pressure (2). Outputs: 1.
     *
     * C function: `rm_psychro_hum_ratio_from_t_dew_point_si_f32_propagate`
     */
    public static function humRatioFromTDewPointSiF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_hum_ratio_from_t_dew_point_si_f32_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_hum_ratio_from_t_dew_point_si_f32_propagate', 'float', $values, $stdDevs, $corr, ['humRatio']);
    }

    /**
     * hum_ratio_from_t_dew_point: 2 inputs (t_dew_point, pressure); 1 outputs (hum_ratio).
     *
     * C function: `rm_psychro_hum_ratio_from_t_dew_point_ip_u`
     */
    public static function humRatioFromTDewPointIpU(
        Measured $tDewPoint,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_hum_ratio_from_t_dew_point_ip_u', [$tDewPoint->toC('rm_measured'), $pressure->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * hum_ratio_from_t_dew_point: 2 inputs (t_dew_point, pressure); 1 outputs (hum_ratio).
     * Inputs in order: tDewPoint, pressure (2). Outputs: 1.
     *
     * C function: `rm_psychro_hum_ratio_from_t_dew_point_ip_propagate`
     */
    public static function humRatioFromTDewPointIpPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_hum_ratio_from_t_dew_point_ip_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_hum_ratio_from_t_dew_point_ip_propagate', 'double', $values, $stdDevs, $corr, ['humRatio']);
    }

    /**
     * hum_ratio_from_t_dew_point: 2 inputs (t_dew_point, pressure); 1 outputs (hum_ratio).
     *
     * C function: `rm_psychro_hum_ratio_from_t_dew_point_ip_f32_u`
     */
    public static function humRatioFromTDewPointIpF32U(
        Measured $tDewPoint,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_hum_ratio_from_t_dew_point_ip_f32_u', [$tDewPoint->toC('rm_measured_f32'), $pressure->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * hum_ratio_from_t_dew_point: 2 inputs (t_dew_point, pressure); 1 outputs (hum_ratio).
     * Inputs in order: tDewPoint, pressure (2). Outputs: 1.
     *
     * C function: `rm_psychro_hum_ratio_from_t_dew_point_ip_f32_propagate`
     */
    public static function humRatioFromTDewPointIpF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_hum_ratio_from_t_dew_point_ip_f32_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_hum_ratio_from_t_dew_point_ip_f32_propagate', 'float', $values, $stdDevs, $corr, ['humRatio']);
    }

    /**
     * hum_ratio_from_t_wet_bulb: 3 inputs (t_dry_bulb, t_wet_bulb, pressure); 1 outputs (hum_ratio).
     *
     * C function: `rm_psychro_hum_ratio_from_t_wet_bulb_si_u`
     */
    public static function humRatioFromTWetBulbSiU(
        Measured $tDryBulb,
        Measured $tWetBulb,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_hum_ratio_from_t_wet_bulb_si_u', [$tDryBulb->toC('rm_measured'), $tWetBulb->toC('rm_measured'), $pressure->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * hum_ratio_from_t_wet_bulb: 3 inputs (t_dry_bulb, t_wet_bulb, pressure); 1 outputs (hum_ratio).
     * Inputs in order: tDryBulb, tWetBulb, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_hum_ratio_from_t_wet_bulb_si_propagate`
     */
    public static function humRatioFromTWetBulbSiPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_hum_ratio_from_t_wet_bulb_si_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_hum_ratio_from_t_wet_bulb_si_propagate', 'double', $values, $stdDevs, $corr, ['humRatio']);
    }

    /**
     * hum_ratio_from_t_wet_bulb: 3 inputs (t_dry_bulb, t_wet_bulb, pressure); 1 outputs (hum_ratio).
     *
     * C function: `rm_psychro_hum_ratio_from_t_wet_bulb_si_f32_u`
     */
    public static function humRatioFromTWetBulbSiF32U(
        Measured $tDryBulb,
        Measured $tWetBulb,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_hum_ratio_from_t_wet_bulb_si_f32_u', [$tDryBulb->toC('rm_measured_f32'), $tWetBulb->toC('rm_measured_f32'), $pressure->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * hum_ratio_from_t_wet_bulb: 3 inputs (t_dry_bulb, t_wet_bulb, pressure); 1 outputs (hum_ratio).
     * Inputs in order: tDryBulb, tWetBulb, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_hum_ratio_from_t_wet_bulb_si_f32_propagate`
     */
    public static function humRatioFromTWetBulbSiF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_hum_ratio_from_t_wet_bulb_si_f32_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_hum_ratio_from_t_wet_bulb_si_f32_propagate', 'float', $values, $stdDevs, $corr, ['humRatio']);
    }

    /**
     * hum_ratio_from_t_wet_bulb: 3 inputs (t_dry_bulb, t_wet_bulb, pressure); 1 outputs (hum_ratio).
     *
     * C function: `rm_psychro_hum_ratio_from_t_wet_bulb_ip_u`
     */
    public static function humRatioFromTWetBulbIpU(
        Measured $tDryBulb,
        Measured $tWetBulb,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_hum_ratio_from_t_wet_bulb_ip_u', [$tDryBulb->toC('rm_measured'), $tWetBulb->toC('rm_measured'), $pressure->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * hum_ratio_from_t_wet_bulb: 3 inputs (t_dry_bulb, t_wet_bulb, pressure); 1 outputs (hum_ratio).
     * Inputs in order: tDryBulb, tWetBulb, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_hum_ratio_from_t_wet_bulb_ip_propagate`
     */
    public static function humRatioFromTWetBulbIpPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_hum_ratio_from_t_wet_bulb_ip_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_hum_ratio_from_t_wet_bulb_ip_propagate', 'double', $values, $stdDevs, $corr, ['humRatio']);
    }

    /**
     * hum_ratio_from_t_wet_bulb: 3 inputs (t_dry_bulb, t_wet_bulb, pressure); 1 outputs (hum_ratio).
     *
     * C function: `rm_psychro_hum_ratio_from_t_wet_bulb_ip_f32_u`
     */
    public static function humRatioFromTWetBulbIpF32U(
        Measured $tDryBulb,
        Measured $tWetBulb,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_hum_ratio_from_t_wet_bulb_ip_f32_u', [$tDryBulb->toC('rm_measured_f32'), $tWetBulb->toC('rm_measured_f32'), $pressure->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * hum_ratio_from_t_wet_bulb: 3 inputs (t_dry_bulb, t_wet_bulb, pressure); 1 outputs (hum_ratio).
     * Inputs in order: tDryBulb, tWetBulb, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_hum_ratio_from_t_wet_bulb_ip_f32_propagate`
     */
    public static function humRatioFromTWetBulbIpF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_hum_ratio_from_t_wet_bulb_ip_f32_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_hum_ratio_from_t_wet_bulb_ip_f32_propagate', 'float', $values, $stdDevs, $corr, ['humRatio']);
    }

    /**
     * hum_ratio_from_vap_pres: 2 inputs (vap_pres, pressure); 1 outputs (hum_ratio).
     *
     * C function: `rm_psychro_hum_ratio_from_vap_pres_si_u`
     */
    public static function humRatioFromVapPresSiU(
        Measured $vapPres,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_hum_ratio_from_vap_pres_si_u', [$vapPres->toC('rm_measured'), $pressure->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * hum_ratio_from_vap_pres: 2 inputs (vap_pres, pressure); 1 outputs (hum_ratio).
     * Inputs in order: vapPres, pressure (2). Outputs: 1.
     *
     * C function: `rm_psychro_hum_ratio_from_vap_pres_si_propagate`
     */
    public static function humRatioFromVapPresSiPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_hum_ratio_from_vap_pres_si_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_hum_ratio_from_vap_pres_si_propagate', 'double', $values, $stdDevs, $corr, ['humRatio']);
    }

    /**
     * hum_ratio_from_vap_pres: 2 inputs (vap_pres, pressure); 1 outputs (hum_ratio).
     *
     * C function: `rm_psychro_hum_ratio_from_vap_pres_si_f32_u`
     */
    public static function humRatioFromVapPresSiF32U(
        Measured $vapPres,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_hum_ratio_from_vap_pres_si_f32_u', [$vapPres->toC('rm_measured_f32'), $pressure->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * hum_ratio_from_vap_pres: 2 inputs (vap_pres, pressure); 1 outputs (hum_ratio).
     * Inputs in order: vapPres, pressure (2). Outputs: 1.
     *
     * C function: `rm_psychro_hum_ratio_from_vap_pres_si_f32_propagate`
     */
    public static function humRatioFromVapPresSiF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_hum_ratio_from_vap_pres_si_f32_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_hum_ratio_from_vap_pres_si_f32_propagate', 'float', $values, $stdDevs, $corr, ['humRatio']);
    }

    /**
     * hum_ratio_from_vap_pres: 2 inputs (vap_pres, pressure); 1 outputs (hum_ratio).
     *
     * C function: `rm_psychro_hum_ratio_from_vap_pres_ip_u`
     */
    public static function humRatioFromVapPresIpU(
        Measured $vapPres,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_hum_ratio_from_vap_pres_ip_u', [$vapPres->toC('rm_measured'), $pressure->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * hum_ratio_from_vap_pres: 2 inputs (vap_pres, pressure); 1 outputs (hum_ratio).
     * Inputs in order: vapPres, pressure (2). Outputs: 1.
     *
     * C function: `rm_psychro_hum_ratio_from_vap_pres_ip_propagate`
     */
    public static function humRatioFromVapPresIpPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_hum_ratio_from_vap_pres_ip_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_hum_ratio_from_vap_pres_ip_propagate', 'double', $values, $stdDevs, $corr, ['humRatio']);
    }

    /**
     * hum_ratio_from_vap_pres: 2 inputs (vap_pres, pressure); 1 outputs (hum_ratio).
     *
     * C function: `rm_psychro_hum_ratio_from_vap_pres_ip_f32_u`
     */
    public static function humRatioFromVapPresIpF32U(
        Measured $vapPres,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_hum_ratio_from_vap_pres_ip_f32_u', [$vapPres->toC('rm_measured_f32'), $pressure->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * hum_ratio_from_vap_pres: 2 inputs (vap_pres, pressure); 1 outputs (hum_ratio).
     * Inputs in order: vapPres, pressure (2). Outputs: 1.
     *
     * C function: `rm_psychro_hum_ratio_from_vap_pres_ip_f32_propagate`
     */
    public static function humRatioFromVapPresIpF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_hum_ratio_from_vap_pres_ip_f32_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_hum_ratio_from_vap_pres_ip_f32_propagate', 'float', $values, $stdDevs, $corr, ['humRatio']);
    }

    /**
     * moist_air_density: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (moist_air_density).
     *
     * C function: `rm_psychro_moist_air_density_si_u`
     */
    public static function moistAirDensitySiU(
        Measured $tDryBulb,
        Measured $humRatio,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_moist_air_density_si_u', [$tDryBulb->toC('rm_measured'), $humRatio->toC('rm_measured'), $pressure->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * moist_air_density: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (moist_air_density).
     * Inputs in order: tDryBulb, humRatio, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_moist_air_density_si_propagate`
     */
    public static function moistAirDensitySiPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_moist_air_density_si_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_moist_air_density_si_propagate', 'double', $values, $stdDevs, $corr, ['moistAirDensity']);
    }

    /**
     * moist_air_density: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (moist_air_density).
     *
     * C function: `rm_psychro_moist_air_density_si_f32_u`
     */
    public static function moistAirDensitySiF32U(
        Measured $tDryBulb,
        Measured $humRatio,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_moist_air_density_si_f32_u', [$tDryBulb->toC('rm_measured_f32'), $humRatio->toC('rm_measured_f32'), $pressure->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * moist_air_density: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (moist_air_density).
     * Inputs in order: tDryBulb, humRatio, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_moist_air_density_si_f32_propagate`
     */
    public static function moistAirDensitySiF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_moist_air_density_si_f32_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_moist_air_density_si_f32_propagate', 'float', $values, $stdDevs, $corr, ['moistAirDensity']);
    }

    /**
     * moist_air_density: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (moist_air_density).
     *
     * C function: `rm_psychro_moist_air_density_ip_u`
     */
    public static function moistAirDensityIpU(
        Measured $tDryBulb,
        Measured $humRatio,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_moist_air_density_ip_u', [$tDryBulb->toC('rm_measured'), $humRatio->toC('rm_measured'), $pressure->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * moist_air_density: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (moist_air_density).
     * Inputs in order: tDryBulb, humRatio, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_moist_air_density_ip_propagate`
     */
    public static function moistAirDensityIpPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_moist_air_density_ip_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_moist_air_density_ip_propagate', 'double', $values, $stdDevs, $corr, ['moistAirDensity']);
    }

    /**
     * moist_air_density: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (moist_air_density).
     *
     * C function: `rm_psychro_moist_air_density_ip_f32_u`
     */
    public static function moistAirDensityIpF32U(
        Measured $tDryBulb,
        Measured $humRatio,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_moist_air_density_ip_f32_u', [$tDryBulb->toC('rm_measured_f32'), $humRatio->toC('rm_measured_f32'), $pressure->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * moist_air_density: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (moist_air_density).
     * Inputs in order: tDryBulb, humRatio, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_moist_air_density_ip_f32_propagate`
     */
    public static function moistAirDensityIpF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_moist_air_density_ip_f32_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_moist_air_density_ip_f32_propagate', 'float', $values, $stdDevs, $corr, ['moistAirDensity']);
    }

    /**
     * moist_air_enthalpy: 2 inputs (t_dry_bulb, hum_ratio); 1 outputs (moist_air_enthalpy).
     *
     * C function: `rm_psychro_moist_air_enthalpy_si_u`
     */
    public static function moistAirEnthalpySiU(Measured $tDryBulb, Measured $humRatio): MeasuredOut
    {
        return Native::call('rm_psychro_moist_air_enthalpy_si_u', [$tDryBulb->toC('rm_measured'), $humRatio->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * moist_air_enthalpy: 2 inputs (t_dry_bulb, hum_ratio); 1 outputs (moist_air_enthalpy).
     * Inputs in order: tDryBulb, humRatio (2). Outputs: 1.
     *
     * C function: `rm_psychro_moist_air_enthalpy_si_propagate`
     */
    public static function moistAirEnthalpySiPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_moist_air_enthalpy_si_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_moist_air_enthalpy_si_propagate', 'double', $values, $stdDevs, $corr, ['moistAirEnthalpy']);
    }

    /**
     * moist_air_enthalpy: 2 inputs (t_dry_bulb, hum_ratio); 1 outputs (moist_air_enthalpy).
     *
     * C function: `rm_psychro_moist_air_enthalpy_si_f32_u`
     */
    public static function moistAirEnthalpySiF32U(
        Measured $tDryBulb,
        Measured $humRatio,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_moist_air_enthalpy_si_f32_u', [$tDryBulb->toC('rm_measured_f32'), $humRatio->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * moist_air_enthalpy: 2 inputs (t_dry_bulb, hum_ratio); 1 outputs (moist_air_enthalpy).
     * Inputs in order: tDryBulb, humRatio (2). Outputs: 1.
     *
     * C function: `rm_psychro_moist_air_enthalpy_si_f32_propagate`
     */
    public static function moistAirEnthalpySiF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_moist_air_enthalpy_si_f32_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_moist_air_enthalpy_si_f32_propagate', 'float', $values, $stdDevs, $corr, ['moistAirEnthalpy']);
    }

    /**
     * moist_air_enthalpy: 2 inputs (t_dry_bulb, hum_ratio); 1 outputs (moist_air_enthalpy).
     *
     * C function: `rm_psychro_moist_air_enthalpy_ip_u`
     */
    public static function moistAirEnthalpyIpU(Measured $tDryBulb, Measured $humRatio): MeasuredOut
    {
        return Native::call('rm_psychro_moist_air_enthalpy_ip_u', [$tDryBulb->toC('rm_measured'), $humRatio->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * moist_air_enthalpy: 2 inputs (t_dry_bulb, hum_ratio); 1 outputs (moist_air_enthalpy).
     * Inputs in order: tDryBulb, humRatio (2). Outputs: 1.
     *
     * C function: `rm_psychro_moist_air_enthalpy_ip_propagate`
     */
    public static function moistAirEnthalpyIpPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_moist_air_enthalpy_ip_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_moist_air_enthalpy_ip_propagate', 'double', $values, $stdDevs, $corr, ['moistAirEnthalpy']);
    }

    /**
     * moist_air_enthalpy: 2 inputs (t_dry_bulb, hum_ratio); 1 outputs (moist_air_enthalpy).
     *
     * C function: `rm_psychro_moist_air_enthalpy_ip_f32_u`
     */
    public static function moistAirEnthalpyIpF32U(
        Measured $tDryBulb,
        Measured $humRatio,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_moist_air_enthalpy_ip_f32_u', [$tDryBulb->toC('rm_measured_f32'), $humRatio->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * moist_air_enthalpy: 2 inputs (t_dry_bulb, hum_ratio); 1 outputs (moist_air_enthalpy).
     * Inputs in order: tDryBulb, humRatio (2). Outputs: 1.
     *
     * C function: `rm_psychro_moist_air_enthalpy_ip_f32_propagate`
     */
    public static function moistAirEnthalpyIpF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_moist_air_enthalpy_ip_f32_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_moist_air_enthalpy_ip_f32_propagate', 'float', $values, $stdDevs, $corr, ['moistAirEnthalpy']);
    }

    /**
     * moist_air_volume: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (moist_air_volume).
     *
     * C function: `rm_psychro_moist_air_volume_si_u`
     */
    public static function moistAirVolumeSiU(
        Measured $tDryBulb,
        Measured $humRatio,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_moist_air_volume_si_u', [$tDryBulb->toC('rm_measured'), $humRatio->toC('rm_measured'), $pressure->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * moist_air_volume: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (moist_air_volume).
     * Inputs in order: tDryBulb, humRatio, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_moist_air_volume_si_propagate`
     */
    public static function moistAirVolumeSiPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_moist_air_volume_si_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_moist_air_volume_si_propagate', 'double', $values, $stdDevs, $corr, ['moistAirVolume']);
    }

    /**
     * moist_air_volume: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (moist_air_volume).
     *
     * C function: `rm_psychro_moist_air_volume_si_f32_u`
     */
    public static function moistAirVolumeSiF32U(
        Measured $tDryBulb,
        Measured $humRatio,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_moist_air_volume_si_f32_u', [$tDryBulb->toC('rm_measured_f32'), $humRatio->toC('rm_measured_f32'), $pressure->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * moist_air_volume: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (moist_air_volume).
     * Inputs in order: tDryBulb, humRatio, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_moist_air_volume_si_f32_propagate`
     */
    public static function moistAirVolumeSiF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_moist_air_volume_si_f32_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_moist_air_volume_si_f32_propagate', 'float', $values, $stdDevs, $corr, ['moistAirVolume']);
    }

    /**
     * moist_air_volume: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (moist_air_volume).
     *
     * C function: `rm_psychro_moist_air_volume_ip_u`
     */
    public static function moistAirVolumeIpU(
        Measured $tDryBulb,
        Measured $humRatio,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_moist_air_volume_ip_u', [$tDryBulb->toC('rm_measured'), $humRatio->toC('rm_measured'), $pressure->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * moist_air_volume: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (moist_air_volume).
     * Inputs in order: tDryBulb, humRatio, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_moist_air_volume_ip_propagate`
     */
    public static function moistAirVolumeIpPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_moist_air_volume_ip_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_moist_air_volume_ip_propagate', 'double', $values, $stdDevs, $corr, ['moistAirVolume']);
    }

    /**
     * moist_air_volume: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (moist_air_volume).
     *
     * C function: `rm_psychro_moist_air_volume_ip_f32_u`
     */
    public static function moistAirVolumeIpF32U(
        Measured $tDryBulb,
        Measured $humRatio,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_moist_air_volume_ip_f32_u', [$tDryBulb->toC('rm_measured_f32'), $humRatio->toC('rm_measured_f32'), $pressure->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * moist_air_volume: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (moist_air_volume).
     * Inputs in order: tDryBulb, humRatio, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_moist_air_volume_ip_f32_propagate`
     */
    public static function moistAirVolumeIpF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_moist_air_volume_ip_f32_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_moist_air_volume_ip_f32_propagate', 'float', $values, $stdDevs, $corr, ['moistAirVolume']);
    }

    /**
     * rel_hum_from_hum_ratio: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (rel_hum).
     *
     * C function: `rm_psychro_rel_hum_from_hum_ratio_si_u`
     */
    public static function relHumFromHumRatioSiU(
        Measured $tDryBulb,
        Measured $humRatio,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_rel_hum_from_hum_ratio_si_u', [$tDryBulb->toC('rm_measured'), $humRatio->toC('rm_measured'), $pressure->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * rel_hum_from_hum_ratio: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (rel_hum).
     * Inputs in order: tDryBulb, humRatio, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_rel_hum_from_hum_ratio_si_propagate`
     */
    public static function relHumFromHumRatioSiPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_rel_hum_from_hum_ratio_si_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_rel_hum_from_hum_ratio_si_propagate', 'double', $values, $stdDevs, $corr, ['relHum']);
    }

    /**
     * rel_hum_from_hum_ratio: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (rel_hum).
     *
     * C function: `rm_psychro_rel_hum_from_hum_ratio_si_f32_u`
     */
    public static function relHumFromHumRatioSiF32U(
        Measured $tDryBulb,
        Measured $humRatio,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_rel_hum_from_hum_ratio_si_f32_u', [$tDryBulb->toC('rm_measured_f32'), $humRatio->toC('rm_measured_f32'), $pressure->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * rel_hum_from_hum_ratio: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (rel_hum).
     * Inputs in order: tDryBulb, humRatio, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_rel_hum_from_hum_ratio_si_f32_propagate`
     */
    public static function relHumFromHumRatioSiF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_rel_hum_from_hum_ratio_si_f32_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_rel_hum_from_hum_ratio_si_f32_propagate', 'float', $values, $stdDevs, $corr, ['relHum']);
    }

    /**
     * rel_hum_from_hum_ratio: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (rel_hum).
     *
     * C function: `rm_psychro_rel_hum_from_hum_ratio_ip_u`
     */
    public static function relHumFromHumRatioIpU(
        Measured $tDryBulb,
        Measured $humRatio,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_rel_hum_from_hum_ratio_ip_u', [$tDryBulb->toC('rm_measured'), $humRatio->toC('rm_measured'), $pressure->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * rel_hum_from_hum_ratio: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (rel_hum).
     * Inputs in order: tDryBulb, humRatio, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_rel_hum_from_hum_ratio_ip_propagate`
     */
    public static function relHumFromHumRatioIpPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_rel_hum_from_hum_ratio_ip_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_rel_hum_from_hum_ratio_ip_propagate', 'double', $values, $stdDevs, $corr, ['relHum']);
    }

    /**
     * rel_hum_from_hum_ratio: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (rel_hum).
     *
     * C function: `rm_psychro_rel_hum_from_hum_ratio_ip_f32_u`
     */
    public static function relHumFromHumRatioIpF32U(
        Measured $tDryBulb,
        Measured $humRatio,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_rel_hum_from_hum_ratio_ip_f32_u', [$tDryBulb->toC('rm_measured_f32'), $humRatio->toC('rm_measured_f32'), $pressure->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * rel_hum_from_hum_ratio: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (rel_hum).
     * Inputs in order: tDryBulb, humRatio, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_rel_hum_from_hum_ratio_ip_f32_propagate`
     */
    public static function relHumFromHumRatioIpF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_rel_hum_from_hum_ratio_ip_f32_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_rel_hum_from_hum_ratio_ip_f32_propagate', 'float', $values, $stdDevs, $corr, ['relHum']);
    }

    /**
     * rel_hum_from_t_dew_point: 2 inputs (t_dry_bulb, t_dew_point); 1 outputs (rel_hum).
     *
     * C function: `rm_psychro_rel_hum_from_t_dew_point_si_u`
     */
    public static function relHumFromTDewPointSiU(
        Measured $tDryBulb,
        Measured $tDewPoint,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_rel_hum_from_t_dew_point_si_u', [$tDryBulb->toC('rm_measured'), $tDewPoint->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * rel_hum_from_t_dew_point: 2 inputs (t_dry_bulb, t_dew_point); 1 outputs (rel_hum).
     * Inputs in order: tDryBulb, tDewPoint (2). Outputs: 1.
     *
     * C function: `rm_psychro_rel_hum_from_t_dew_point_si_propagate`
     */
    public static function relHumFromTDewPointSiPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_rel_hum_from_t_dew_point_si_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_rel_hum_from_t_dew_point_si_propagate', 'double', $values, $stdDevs, $corr, ['relHum']);
    }

    /**
     * rel_hum_from_t_dew_point: 2 inputs (t_dry_bulb, t_dew_point); 1 outputs (rel_hum).
     *
     * C function: `rm_psychro_rel_hum_from_t_dew_point_si_f32_u`
     */
    public static function relHumFromTDewPointSiF32U(
        Measured $tDryBulb,
        Measured $tDewPoint,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_rel_hum_from_t_dew_point_si_f32_u', [$tDryBulb->toC('rm_measured_f32'), $tDewPoint->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * rel_hum_from_t_dew_point: 2 inputs (t_dry_bulb, t_dew_point); 1 outputs (rel_hum).
     * Inputs in order: tDryBulb, tDewPoint (2). Outputs: 1.
     *
     * C function: `rm_psychro_rel_hum_from_t_dew_point_si_f32_propagate`
     */
    public static function relHumFromTDewPointSiF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_rel_hum_from_t_dew_point_si_f32_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_rel_hum_from_t_dew_point_si_f32_propagate', 'float', $values, $stdDevs, $corr, ['relHum']);
    }

    /**
     * rel_hum_from_t_dew_point: 2 inputs (t_dry_bulb, t_dew_point); 1 outputs (rel_hum).
     *
     * C function: `rm_psychro_rel_hum_from_t_dew_point_ip_u`
     */
    public static function relHumFromTDewPointIpU(
        Measured $tDryBulb,
        Measured $tDewPoint,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_rel_hum_from_t_dew_point_ip_u', [$tDryBulb->toC('rm_measured'), $tDewPoint->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * rel_hum_from_t_dew_point: 2 inputs (t_dry_bulb, t_dew_point); 1 outputs (rel_hum).
     * Inputs in order: tDryBulb, tDewPoint (2). Outputs: 1.
     *
     * C function: `rm_psychro_rel_hum_from_t_dew_point_ip_propagate`
     */
    public static function relHumFromTDewPointIpPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_rel_hum_from_t_dew_point_ip_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_rel_hum_from_t_dew_point_ip_propagate', 'double', $values, $stdDevs, $corr, ['relHum']);
    }

    /**
     * rel_hum_from_t_dew_point: 2 inputs (t_dry_bulb, t_dew_point); 1 outputs (rel_hum).
     *
     * C function: `rm_psychro_rel_hum_from_t_dew_point_ip_f32_u`
     */
    public static function relHumFromTDewPointIpF32U(
        Measured $tDryBulb,
        Measured $tDewPoint,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_rel_hum_from_t_dew_point_ip_f32_u', [$tDryBulb->toC('rm_measured_f32'), $tDewPoint->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * rel_hum_from_t_dew_point: 2 inputs (t_dry_bulb, t_dew_point); 1 outputs (rel_hum).
     * Inputs in order: tDryBulb, tDewPoint (2). Outputs: 1.
     *
     * C function: `rm_psychro_rel_hum_from_t_dew_point_ip_f32_propagate`
     */
    public static function relHumFromTDewPointIpF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_rel_hum_from_t_dew_point_ip_f32_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_rel_hum_from_t_dew_point_ip_f32_propagate', 'float', $values, $stdDevs, $corr, ['relHum']);
    }

    /**
     * rel_hum_from_t_wet_bulb: 3 inputs (t_dry_bulb, t_wet_bulb, pressure); 1 outputs (rel_hum).
     *
     * C function: `rm_psychro_rel_hum_from_t_wet_bulb_si_u`
     */
    public static function relHumFromTWetBulbSiU(
        Measured $tDryBulb,
        Measured $tWetBulb,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_rel_hum_from_t_wet_bulb_si_u', [$tDryBulb->toC('rm_measured'), $tWetBulb->toC('rm_measured'), $pressure->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * rel_hum_from_t_wet_bulb: 3 inputs (t_dry_bulb, t_wet_bulb, pressure); 1 outputs (rel_hum).
     * Inputs in order: tDryBulb, tWetBulb, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_rel_hum_from_t_wet_bulb_si_propagate`
     */
    public static function relHumFromTWetBulbSiPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_rel_hum_from_t_wet_bulb_si_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_rel_hum_from_t_wet_bulb_si_propagate', 'double', $values, $stdDevs, $corr, ['relHum']);
    }

    /**
     * rel_hum_from_t_wet_bulb: 3 inputs (t_dry_bulb, t_wet_bulb, pressure); 1 outputs (rel_hum).
     *
     * C function: `rm_psychro_rel_hum_from_t_wet_bulb_si_f32_u`
     */
    public static function relHumFromTWetBulbSiF32U(
        Measured $tDryBulb,
        Measured $tWetBulb,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_rel_hum_from_t_wet_bulb_si_f32_u', [$tDryBulb->toC('rm_measured_f32'), $tWetBulb->toC('rm_measured_f32'), $pressure->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * rel_hum_from_t_wet_bulb: 3 inputs (t_dry_bulb, t_wet_bulb, pressure); 1 outputs (rel_hum).
     * Inputs in order: tDryBulb, tWetBulb, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_rel_hum_from_t_wet_bulb_si_f32_propagate`
     */
    public static function relHumFromTWetBulbSiF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_rel_hum_from_t_wet_bulb_si_f32_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_rel_hum_from_t_wet_bulb_si_f32_propagate', 'float', $values, $stdDevs, $corr, ['relHum']);
    }

    /**
     * rel_hum_from_t_wet_bulb: 3 inputs (t_dry_bulb, t_wet_bulb, pressure); 1 outputs (rel_hum).
     *
     * C function: `rm_psychro_rel_hum_from_t_wet_bulb_ip_u`
     */
    public static function relHumFromTWetBulbIpU(
        Measured $tDryBulb,
        Measured $tWetBulb,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_rel_hum_from_t_wet_bulb_ip_u', [$tDryBulb->toC('rm_measured'), $tWetBulb->toC('rm_measured'), $pressure->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * rel_hum_from_t_wet_bulb: 3 inputs (t_dry_bulb, t_wet_bulb, pressure); 1 outputs (rel_hum).
     * Inputs in order: tDryBulb, tWetBulb, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_rel_hum_from_t_wet_bulb_ip_propagate`
     */
    public static function relHumFromTWetBulbIpPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_rel_hum_from_t_wet_bulb_ip_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_rel_hum_from_t_wet_bulb_ip_propagate', 'double', $values, $stdDevs, $corr, ['relHum']);
    }

    /**
     * rel_hum_from_t_wet_bulb: 3 inputs (t_dry_bulb, t_wet_bulb, pressure); 1 outputs (rel_hum).
     *
     * C function: `rm_psychro_rel_hum_from_t_wet_bulb_ip_f32_u`
     */
    public static function relHumFromTWetBulbIpF32U(
        Measured $tDryBulb,
        Measured $tWetBulb,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_rel_hum_from_t_wet_bulb_ip_f32_u', [$tDryBulb->toC('rm_measured_f32'), $tWetBulb->toC('rm_measured_f32'), $pressure->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * rel_hum_from_t_wet_bulb: 3 inputs (t_dry_bulb, t_wet_bulb, pressure); 1 outputs (rel_hum).
     * Inputs in order: tDryBulb, tWetBulb, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_rel_hum_from_t_wet_bulb_ip_f32_propagate`
     */
    public static function relHumFromTWetBulbIpF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_rel_hum_from_t_wet_bulb_ip_f32_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_rel_hum_from_t_wet_bulb_ip_f32_propagate', 'float', $values, $stdDevs, $corr, ['relHum']);
    }

    /**
     * rel_hum_from_vap_pres: 2 inputs (t_dry_bulb, vap_pres); 1 outputs (rel_hum).
     *
     * C function: `rm_psychro_rel_hum_from_vap_pres_si_u`
     */
    public static function relHumFromVapPresSiU(Measured $tDryBulb, Measured $vapPres): MeasuredOut
    {
        return Native::call('rm_psychro_rel_hum_from_vap_pres_si_u', [$tDryBulb->toC('rm_measured'), $vapPres->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * rel_hum_from_vap_pres: 2 inputs (t_dry_bulb, vap_pres); 1 outputs (rel_hum).
     * Inputs in order: tDryBulb, vapPres (2). Outputs: 1.
     *
     * C function: `rm_psychro_rel_hum_from_vap_pres_si_propagate`
     */
    public static function relHumFromVapPresSiPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_rel_hum_from_vap_pres_si_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_rel_hum_from_vap_pres_si_propagate', 'double', $values, $stdDevs, $corr, ['relHum']);
    }

    /**
     * rel_hum_from_vap_pres: 2 inputs (t_dry_bulb, vap_pres); 1 outputs (rel_hum).
     *
     * C function: `rm_psychro_rel_hum_from_vap_pres_si_f32_u`
     */
    public static function relHumFromVapPresSiF32U(
        Measured $tDryBulb,
        Measured $vapPres,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_rel_hum_from_vap_pres_si_f32_u', [$tDryBulb->toC('rm_measured_f32'), $vapPres->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * rel_hum_from_vap_pres: 2 inputs (t_dry_bulb, vap_pres); 1 outputs (rel_hum).
     * Inputs in order: tDryBulb, vapPres (2). Outputs: 1.
     *
     * C function: `rm_psychro_rel_hum_from_vap_pres_si_f32_propagate`
     */
    public static function relHumFromVapPresSiF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_rel_hum_from_vap_pres_si_f32_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_rel_hum_from_vap_pres_si_f32_propagate', 'float', $values, $stdDevs, $corr, ['relHum']);
    }

    /**
     * rel_hum_from_vap_pres: 2 inputs (t_dry_bulb, vap_pres); 1 outputs (rel_hum).
     *
     * C function: `rm_psychro_rel_hum_from_vap_pres_ip_u`
     */
    public static function relHumFromVapPresIpU(Measured $tDryBulb, Measured $vapPres): MeasuredOut
    {
        return Native::call('rm_psychro_rel_hum_from_vap_pres_ip_u', [$tDryBulb->toC('rm_measured'), $vapPres->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * rel_hum_from_vap_pres: 2 inputs (t_dry_bulb, vap_pres); 1 outputs (rel_hum).
     * Inputs in order: tDryBulb, vapPres (2). Outputs: 1.
     *
     * C function: `rm_psychro_rel_hum_from_vap_pres_ip_propagate`
     */
    public static function relHumFromVapPresIpPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_rel_hum_from_vap_pres_ip_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_rel_hum_from_vap_pres_ip_propagate', 'double', $values, $stdDevs, $corr, ['relHum']);
    }

    /**
     * rel_hum_from_vap_pres: 2 inputs (t_dry_bulb, vap_pres); 1 outputs (rel_hum).
     *
     * C function: `rm_psychro_rel_hum_from_vap_pres_ip_f32_u`
     */
    public static function relHumFromVapPresIpF32U(
        Measured $tDryBulb,
        Measured $vapPres,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_rel_hum_from_vap_pres_ip_f32_u', [$tDryBulb->toC('rm_measured_f32'), $vapPres->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * rel_hum_from_vap_pres: 2 inputs (t_dry_bulb, vap_pres); 1 outputs (rel_hum).
     * Inputs in order: tDryBulb, vapPres (2). Outputs: 1.
     *
     * C function: `rm_psychro_rel_hum_from_vap_pres_ip_f32_propagate`
     */
    public static function relHumFromVapPresIpF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_rel_hum_from_vap_pres_ip_f32_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_rel_hum_from_vap_pres_ip_f32_propagate', 'float', $values, $stdDevs, $corr, ['relHum']);
    }

    /**
     * sat_air_enthalpy: 2 inputs (t_dry_bulb, pressure); 1 outputs (sat_air_enthalpy).
     *
     * C function: `rm_psychro_sat_air_enthalpy_si_u`
     */
    public static function satAirEnthalpySiU(Measured $tDryBulb, Measured $pressure): MeasuredOut
    {
        return Native::call('rm_psychro_sat_air_enthalpy_si_u', [$tDryBulb->toC('rm_measured'), $pressure->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * sat_air_enthalpy: 2 inputs (t_dry_bulb, pressure); 1 outputs (sat_air_enthalpy).
     * Inputs in order: tDryBulb, pressure (2). Outputs: 1.
     *
     * C function: `rm_psychro_sat_air_enthalpy_si_propagate`
     */
    public static function satAirEnthalpySiPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_sat_air_enthalpy_si_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_sat_air_enthalpy_si_propagate', 'double', $values, $stdDevs, $corr, ['satAirEnthalpy']);
    }

    /**
     * sat_air_enthalpy: 2 inputs (t_dry_bulb, pressure); 1 outputs (sat_air_enthalpy).
     *
     * C function: `rm_psychro_sat_air_enthalpy_si_f32_u`
     */
    public static function satAirEnthalpySiF32U(Measured $tDryBulb, Measured $pressure): MeasuredOut
    {
        return Native::call('rm_psychro_sat_air_enthalpy_si_f32_u', [$tDryBulb->toC('rm_measured_f32'), $pressure->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * sat_air_enthalpy: 2 inputs (t_dry_bulb, pressure); 1 outputs (sat_air_enthalpy).
     * Inputs in order: tDryBulb, pressure (2). Outputs: 1.
     *
     * C function: `rm_psychro_sat_air_enthalpy_si_f32_propagate`
     */
    public static function satAirEnthalpySiF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_sat_air_enthalpy_si_f32_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_sat_air_enthalpy_si_f32_propagate', 'float', $values, $stdDevs, $corr, ['satAirEnthalpy']);
    }

    /**
     * sat_air_enthalpy: 2 inputs (t_dry_bulb, pressure); 1 outputs (sat_air_enthalpy).
     *
     * C function: `rm_psychro_sat_air_enthalpy_ip_u`
     */
    public static function satAirEnthalpyIpU(Measured $tDryBulb, Measured $pressure): MeasuredOut
    {
        return Native::call('rm_psychro_sat_air_enthalpy_ip_u', [$tDryBulb->toC('rm_measured'), $pressure->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * sat_air_enthalpy: 2 inputs (t_dry_bulb, pressure); 1 outputs (sat_air_enthalpy).
     * Inputs in order: tDryBulb, pressure (2). Outputs: 1.
     *
     * C function: `rm_psychro_sat_air_enthalpy_ip_propagate`
     */
    public static function satAirEnthalpyIpPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_sat_air_enthalpy_ip_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_sat_air_enthalpy_ip_propagate', 'double', $values, $stdDevs, $corr, ['satAirEnthalpy']);
    }

    /**
     * sat_air_enthalpy: 2 inputs (t_dry_bulb, pressure); 1 outputs (sat_air_enthalpy).
     *
     * C function: `rm_psychro_sat_air_enthalpy_ip_f32_u`
     */
    public static function satAirEnthalpyIpF32U(Measured $tDryBulb, Measured $pressure): MeasuredOut
    {
        return Native::call('rm_psychro_sat_air_enthalpy_ip_f32_u', [$tDryBulb->toC('rm_measured_f32'), $pressure->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * sat_air_enthalpy: 2 inputs (t_dry_bulb, pressure); 1 outputs (sat_air_enthalpy).
     * Inputs in order: tDryBulb, pressure (2). Outputs: 1.
     *
     * C function: `rm_psychro_sat_air_enthalpy_ip_f32_propagate`
     */
    public static function satAirEnthalpyIpF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_sat_air_enthalpy_ip_f32_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_sat_air_enthalpy_ip_f32_propagate', 'float', $values, $stdDevs, $corr, ['satAirEnthalpy']);
    }

    /**
     * sat_hum_ratio: 2 inputs (t_dry_bulb, pressure); 1 outputs (sat_hum_ratio).
     *
     * C function: `rm_psychro_sat_hum_ratio_si_u`
     */
    public static function satHumRatioSiU(Measured $tDryBulb, Measured $pressure): MeasuredOut
    {
        return Native::call('rm_psychro_sat_hum_ratio_si_u', [$tDryBulb->toC('rm_measured'), $pressure->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * sat_hum_ratio: 2 inputs (t_dry_bulb, pressure); 1 outputs (sat_hum_ratio).
     * Inputs in order: tDryBulb, pressure (2). Outputs: 1.
     *
     * C function: `rm_psychro_sat_hum_ratio_si_propagate`
     */
    public static function satHumRatioSiPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_sat_hum_ratio_si_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_sat_hum_ratio_si_propagate', 'double', $values, $stdDevs, $corr, ['satHumRatio']);
    }

    /**
     * sat_hum_ratio: 2 inputs (t_dry_bulb, pressure); 1 outputs (sat_hum_ratio).
     *
     * C function: `rm_psychro_sat_hum_ratio_si_f32_u`
     */
    public static function satHumRatioSiF32U(Measured $tDryBulb, Measured $pressure): MeasuredOut
    {
        return Native::call('rm_psychro_sat_hum_ratio_si_f32_u', [$tDryBulb->toC('rm_measured_f32'), $pressure->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * sat_hum_ratio: 2 inputs (t_dry_bulb, pressure); 1 outputs (sat_hum_ratio).
     * Inputs in order: tDryBulb, pressure (2). Outputs: 1.
     *
     * C function: `rm_psychro_sat_hum_ratio_si_f32_propagate`
     */
    public static function satHumRatioSiF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_sat_hum_ratio_si_f32_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_sat_hum_ratio_si_f32_propagate', 'float', $values, $stdDevs, $corr, ['satHumRatio']);
    }

    /**
     * sat_hum_ratio: 2 inputs (t_dry_bulb, pressure); 1 outputs (sat_hum_ratio).
     *
     * C function: `rm_psychro_sat_hum_ratio_ip_u`
     */
    public static function satHumRatioIpU(Measured $tDryBulb, Measured $pressure): MeasuredOut
    {
        return Native::call('rm_psychro_sat_hum_ratio_ip_u', [$tDryBulb->toC('rm_measured'), $pressure->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * sat_hum_ratio: 2 inputs (t_dry_bulb, pressure); 1 outputs (sat_hum_ratio).
     * Inputs in order: tDryBulb, pressure (2). Outputs: 1.
     *
     * C function: `rm_psychro_sat_hum_ratio_ip_propagate`
     */
    public static function satHumRatioIpPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_sat_hum_ratio_ip_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_sat_hum_ratio_ip_propagate', 'double', $values, $stdDevs, $corr, ['satHumRatio']);
    }

    /**
     * sat_hum_ratio: 2 inputs (t_dry_bulb, pressure); 1 outputs (sat_hum_ratio).
     *
     * C function: `rm_psychro_sat_hum_ratio_ip_f32_u`
     */
    public static function satHumRatioIpF32U(Measured $tDryBulb, Measured $pressure): MeasuredOut
    {
        return Native::call('rm_psychro_sat_hum_ratio_ip_f32_u', [$tDryBulb->toC('rm_measured_f32'), $pressure->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * sat_hum_ratio: 2 inputs (t_dry_bulb, pressure); 1 outputs (sat_hum_ratio).
     * Inputs in order: tDryBulb, pressure (2). Outputs: 1.
     *
     * C function: `rm_psychro_sat_hum_ratio_ip_f32_propagate`
     */
    public static function satHumRatioIpF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_sat_hum_ratio_ip_f32_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_sat_hum_ratio_ip_f32_propagate', 'float', $values, $stdDevs, $corr, ['satHumRatio']);
    }

    /**
     * sat_vap_pres: 1 inputs (t_dry_bulb); 1 outputs (sat_vap_pres).
     *
     * C function: `rm_psychro_sat_vap_pres_si_u`
     */
    public static function satVapPresSiU(Measured $tDryBulb): MeasuredOut
    {
        return Native::call('rm_psychro_sat_vap_pres_si_u', [$tDryBulb->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * sat_vap_pres: 1 inputs (t_dry_bulb); 1 outputs (sat_vap_pres).
     * Inputs in order: tDryBulb (1). Outputs: 1.
     *
     * C function: `rm_psychro_sat_vap_pres_si_propagate`
     */
    public static function satVapPresSiPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 1) {
            throw PsychroException::badArgument('rm_psychro_sat_vap_pres_si_propagate', 'values needs 1 numbers');
        }
        return Native::propagate('rm_psychro_sat_vap_pres_si_propagate', 'double', $values, $stdDevs, $corr, ['satVapPres']);
    }

    /**
     * sat_vap_pres: 1 inputs (t_dry_bulb); 1 outputs (sat_vap_pres).
     *
     * C function: `rm_psychro_sat_vap_pres_si_f32_u`
     */
    public static function satVapPresSiF32U(Measured $tDryBulb): MeasuredOut
    {
        return Native::call('rm_psychro_sat_vap_pres_si_f32_u', [$tDryBulb->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * sat_vap_pres: 1 inputs (t_dry_bulb); 1 outputs (sat_vap_pres).
     * Inputs in order: tDryBulb (1). Outputs: 1.
     *
     * C function: `rm_psychro_sat_vap_pres_si_f32_propagate`
     */
    public static function satVapPresSiF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 1) {
            throw PsychroException::badArgument('rm_psychro_sat_vap_pres_si_f32_propagate', 'values needs 1 numbers');
        }
        return Native::propagate('rm_psychro_sat_vap_pres_si_f32_propagate', 'float', $values, $stdDevs, $corr, ['satVapPres']);
    }

    /**
     * sat_vap_pres: 1 inputs (t_dry_bulb); 1 outputs (sat_vap_pres).
     *
     * C function: `rm_psychro_sat_vap_pres_ip_u`
     */
    public static function satVapPresIpU(Measured $tDryBulb): MeasuredOut
    {
        return Native::call('rm_psychro_sat_vap_pres_ip_u', [$tDryBulb->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * sat_vap_pres: 1 inputs (t_dry_bulb); 1 outputs (sat_vap_pres).
     * Inputs in order: tDryBulb (1). Outputs: 1.
     *
     * C function: `rm_psychro_sat_vap_pres_ip_propagate`
     */
    public static function satVapPresIpPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 1) {
            throw PsychroException::badArgument('rm_psychro_sat_vap_pres_ip_propagate', 'values needs 1 numbers');
        }
        return Native::propagate('rm_psychro_sat_vap_pres_ip_propagate', 'double', $values, $stdDevs, $corr, ['satVapPres']);
    }

    /**
     * sat_vap_pres: 1 inputs (t_dry_bulb); 1 outputs (sat_vap_pres).
     *
     * C function: `rm_psychro_sat_vap_pres_ip_f32_u`
     */
    public static function satVapPresIpF32U(Measured $tDryBulb): MeasuredOut
    {
        return Native::call('rm_psychro_sat_vap_pres_ip_f32_u', [$tDryBulb->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * sat_vap_pres: 1 inputs (t_dry_bulb); 1 outputs (sat_vap_pres).
     * Inputs in order: tDryBulb (1). Outputs: 1.
     *
     * C function: `rm_psychro_sat_vap_pres_ip_f32_propagate`
     */
    public static function satVapPresIpF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 1) {
            throw PsychroException::badArgument('rm_psychro_sat_vap_pres_ip_f32_propagate', 'values needs 1 numbers');
        }
        return Native::propagate('rm_psychro_sat_vap_pres_ip_f32_propagate', 'float', $values, $stdDevs, $corr, ['satVapPres']);
    }

    /**
     * sea_level_pressure: 3 inputs (station_pressure, altitude, t_dry_bulb); 1 outputs (sea_level_pressure).
     *
     * C function: `rm_psychro_sea_level_pressure_si_u`
     */
    public static function seaLevelPressureSiU(
        Measured $stationPressure,
        Measured $altitude,
        Measured $tDryBulb,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_sea_level_pressure_si_u', [$stationPressure->toC('rm_measured'), $altitude->toC('rm_measured'), $tDryBulb->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * sea_level_pressure: 3 inputs (station_pressure, altitude, t_dry_bulb); 1 outputs (sea_level_pressure).
     * Inputs in order: stationPressure, altitude, tDryBulb (3). Outputs: 1.
     *
     * C function: `rm_psychro_sea_level_pressure_si_propagate`
     */
    public static function seaLevelPressureSiPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_sea_level_pressure_si_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_sea_level_pressure_si_propagate', 'double', $values, $stdDevs, $corr, ['seaLevelPressure']);
    }

    /**
     * sea_level_pressure: 3 inputs (station_pressure, altitude, t_dry_bulb); 1 outputs (sea_level_pressure).
     *
     * C function: `rm_psychro_sea_level_pressure_si_f32_u`
     */
    public static function seaLevelPressureSiF32U(
        Measured $stationPressure,
        Measured $altitude,
        Measured $tDryBulb,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_sea_level_pressure_si_f32_u', [$stationPressure->toC('rm_measured_f32'), $altitude->toC('rm_measured_f32'), $tDryBulb->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * sea_level_pressure: 3 inputs (station_pressure, altitude, t_dry_bulb); 1 outputs (sea_level_pressure).
     * Inputs in order: stationPressure, altitude, tDryBulb (3). Outputs: 1.
     *
     * C function: `rm_psychro_sea_level_pressure_si_f32_propagate`
     */
    public static function seaLevelPressureSiF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_sea_level_pressure_si_f32_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_sea_level_pressure_si_f32_propagate', 'float', $values, $stdDevs, $corr, ['seaLevelPressure']);
    }

    /**
     * sea_level_pressure: 3 inputs (station_pressure, altitude, t_dry_bulb); 1 outputs (sea_level_pressure).
     *
     * C function: `rm_psychro_sea_level_pressure_ip_u`
     */
    public static function seaLevelPressureIpU(
        Measured $stationPressure,
        Measured $altitude,
        Measured $tDryBulb,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_sea_level_pressure_ip_u', [$stationPressure->toC('rm_measured'), $altitude->toC('rm_measured'), $tDryBulb->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * sea_level_pressure: 3 inputs (station_pressure, altitude, t_dry_bulb); 1 outputs (sea_level_pressure).
     * Inputs in order: stationPressure, altitude, tDryBulb (3). Outputs: 1.
     *
     * C function: `rm_psychro_sea_level_pressure_ip_propagate`
     */
    public static function seaLevelPressureIpPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_sea_level_pressure_ip_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_sea_level_pressure_ip_propagate', 'double', $values, $stdDevs, $corr, ['seaLevelPressure']);
    }

    /**
     * sea_level_pressure: 3 inputs (station_pressure, altitude, t_dry_bulb); 1 outputs (sea_level_pressure).
     *
     * C function: `rm_psychro_sea_level_pressure_ip_f32_u`
     */
    public static function seaLevelPressureIpF32U(
        Measured $stationPressure,
        Measured $altitude,
        Measured $tDryBulb,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_sea_level_pressure_ip_f32_u', [$stationPressure->toC('rm_measured_f32'), $altitude->toC('rm_measured_f32'), $tDryBulb->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * sea_level_pressure: 3 inputs (station_pressure, altitude, t_dry_bulb); 1 outputs (sea_level_pressure).
     * Inputs in order: stationPressure, altitude, tDryBulb (3). Outputs: 1.
     *
     * C function: `rm_psychro_sea_level_pressure_ip_f32_propagate`
     */
    public static function seaLevelPressureIpF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_sea_level_pressure_ip_f32_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_sea_level_pressure_ip_f32_propagate', 'float', $values, $stdDevs, $corr, ['seaLevelPressure']);
    }

    /**
     * specific_hum_from_hum_ratio: 1 inputs (hum_ratio); 1 outputs (specific_hum).
     *
     * C function: `rm_psychro_specific_hum_from_hum_ratio_si_u`
     */
    public static function specificHumFromHumRatioSiU(Measured $humRatio): MeasuredOut
    {
        return Native::call('rm_psychro_specific_hum_from_hum_ratio_si_u', [$humRatio->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * specific_hum_from_hum_ratio: 1 inputs (hum_ratio); 1 outputs (specific_hum).
     * Inputs in order: humRatio (1). Outputs: 1.
     *
     * C function: `rm_psychro_specific_hum_from_hum_ratio_si_propagate`
     */
    public static function specificHumFromHumRatioSiPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 1) {
            throw PsychroException::badArgument('rm_psychro_specific_hum_from_hum_ratio_si_propagate', 'values needs 1 numbers');
        }
        return Native::propagate('rm_psychro_specific_hum_from_hum_ratio_si_propagate', 'double', $values, $stdDevs, $corr, ['specificHum']);
    }

    /**
     * specific_hum_from_hum_ratio: 1 inputs (hum_ratio); 1 outputs (specific_hum).
     *
     * C function: `rm_psychro_specific_hum_from_hum_ratio_si_f32_u`
     */
    public static function specificHumFromHumRatioSiF32U(Measured $humRatio): MeasuredOut
    {
        return Native::call('rm_psychro_specific_hum_from_hum_ratio_si_f32_u', [$humRatio->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * specific_hum_from_hum_ratio: 1 inputs (hum_ratio); 1 outputs (specific_hum).
     * Inputs in order: humRatio (1). Outputs: 1.
     *
     * C function: `rm_psychro_specific_hum_from_hum_ratio_si_f32_propagate`
     */
    public static function specificHumFromHumRatioSiF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 1) {
            throw PsychroException::badArgument('rm_psychro_specific_hum_from_hum_ratio_si_f32_propagate', 'values needs 1 numbers');
        }
        return Native::propagate('rm_psychro_specific_hum_from_hum_ratio_si_f32_propagate', 'float', $values, $stdDevs, $corr, ['specificHum']);
    }

    /**
     * specific_hum_from_hum_ratio: 1 inputs (hum_ratio); 1 outputs (specific_hum).
     *
     * C function: `rm_psychro_specific_hum_from_hum_ratio_ip_u`
     */
    public static function specificHumFromHumRatioIpU(Measured $humRatio): MeasuredOut
    {
        return Native::call('rm_psychro_specific_hum_from_hum_ratio_ip_u', [$humRatio->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * specific_hum_from_hum_ratio: 1 inputs (hum_ratio); 1 outputs (specific_hum).
     * Inputs in order: humRatio (1). Outputs: 1.
     *
     * C function: `rm_psychro_specific_hum_from_hum_ratio_ip_propagate`
     */
    public static function specificHumFromHumRatioIpPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 1) {
            throw PsychroException::badArgument('rm_psychro_specific_hum_from_hum_ratio_ip_propagate', 'values needs 1 numbers');
        }
        return Native::propagate('rm_psychro_specific_hum_from_hum_ratio_ip_propagate', 'double', $values, $stdDevs, $corr, ['specificHum']);
    }

    /**
     * specific_hum_from_hum_ratio: 1 inputs (hum_ratio); 1 outputs (specific_hum).
     *
     * C function: `rm_psychro_specific_hum_from_hum_ratio_ip_f32_u`
     */
    public static function specificHumFromHumRatioIpF32U(Measured $humRatio): MeasuredOut
    {
        return Native::call('rm_psychro_specific_hum_from_hum_ratio_ip_f32_u', [$humRatio->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * specific_hum_from_hum_ratio: 1 inputs (hum_ratio); 1 outputs (specific_hum).
     * Inputs in order: humRatio (1). Outputs: 1.
     *
     * C function: `rm_psychro_specific_hum_from_hum_ratio_ip_f32_propagate`
     */
    public static function specificHumFromHumRatioIpF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 1) {
            throw PsychroException::badArgument('rm_psychro_specific_hum_from_hum_ratio_ip_f32_propagate', 'values needs 1 numbers');
        }
        return Native::propagate('rm_psychro_specific_hum_from_hum_ratio_ip_f32_propagate', 'float', $values, $stdDevs, $corr, ['specificHum']);
    }

    /**
     * standard_atm_pressure: 1 inputs (altitude); 1 outputs (standard_atm_pressure).
     *
     * C function: `rm_psychro_standard_atm_pressure_si_u`
     */
    public static function standardAtmPressureSiU(Measured $altitude): MeasuredOut
    {
        return Native::call('rm_psychro_standard_atm_pressure_si_u', [$altitude->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * standard_atm_pressure: 1 inputs (altitude); 1 outputs (standard_atm_pressure).
     * Inputs in order: altitude (1). Outputs: 1.
     *
     * C function: `rm_psychro_standard_atm_pressure_si_propagate`
     */
    public static function standardAtmPressureSiPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 1) {
            throw PsychroException::badArgument('rm_psychro_standard_atm_pressure_si_propagate', 'values needs 1 numbers');
        }
        return Native::propagate('rm_psychro_standard_atm_pressure_si_propagate', 'double', $values, $stdDevs, $corr, ['standardAtmPressure']);
    }

    /**
     * standard_atm_pressure: 1 inputs (altitude); 1 outputs (standard_atm_pressure).
     *
     * C function: `rm_psychro_standard_atm_pressure_si_f32_u`
     */
    public static function standardAtmPressureSiF32U(Measured $altitude): MeasuredOut
    {
        return Native::call('rm_psychro_standard_atm_pressure_si_f32_u', [$altitude->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * standard_atm_pressure: 1 inputs (altitude); 1 outputs (standard_atm_pressure).
     * Inputs in order: altitude (1). Outputs: 1.
     *
     * C function: `rm_psychro_standard_atm_pressure_si_f32_propagate`
     */
    public static function standardAtmPressureSiF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 1) {
            throw PsychroException::badArgument('rm_psychro_standard_atm_pressure_si_f32_propagate', 'values needs 1 numbers');
        }
        return Native::propagate('rm_psychro_standard_atm_pressure_si_f32_propagate', 'float', $values, $stdDevs, $corr, ['standardAtmPressure']);
    }

    /**
     * standard_atm_pressure: 1 inputs (altitude); 1 outputs (standard_atm_pressure).
     *
     * C function: `rm_psychro_standard_atm_pressure_ip_u`
     */
    public static function standardAtmPressureIpU(Measured $altitude): MeasuredOut
    {
        return Native::call('rm_psychro_standard_atm_pressure_ip_u', [$altitude->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * standard_atm_pressure: 1 inputs (altitude); 1 outputs (standard_atm_pressure).
     * Inputs in order: altitude (1). Outputs: 1.
     *
     * C function: `rm_psychro_standard_atm_pressure_ip_propagate`
     */
    public static function standardAtmPressureIpPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 1) {
            throw PsychroException::badArgument('rm_psychro_standard_atm_pressure_ip_propagate', 'values needs 1 numbers');
        }
        return Native::propagate('rm_psychro_standard_atm_pressure_ip_propagate', 'double', $values, $stdDevs, $corr, ['standardAtmPressure']);
    }

    /**
     * standard_atm_pressure: 1 inputs (altitude); 1 outputs (standard_atm_pressure).
     *
     * C function: `rm_psychro_standard_atm_pressure_ip_f32_u`
     */
    public static function standardAtmPressureIpF32U(Measured $altitude): MeasuredOut
    {
        return Native::call('rm_psychro_standard_atm_pressure_ip_f32_u', [$altitude->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * standard_atm_pressure: 1 inputs (altitude); 1 outputs (standard_atm_pressure).
     * Inputs in order: altitude (1). Outputs: 1.
     *
     * C function: `rm_psychro_standard_atm_pressure_ip_f32_propagate`
     */
    public static function standardAtmPressureIpF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 1) {
            throw PsychroException::badArgument('rm_psychro_standard_atm_pressure_ip_f32_propagate', 'values needs 1 numbers');
        }
        return Native::propagate('rm_psychro_standard_atm_pressure_ip_f32_propagate', 'float', $values, $stdDevs, $corr, ['standardAtmPressure']);
    }

    /**
     * standard_atm_temperature: 1 inputs (altitude); 1 outputs (standard_atm_temperature).
     *
     * C function: `rm_psychro_standard_atm_temperature_si_u`
     */
    public static function standardAtmTemperatureSiU(Measured $altitude): MeasuredOut
    {
        return Native::call('rm_psychro_standard_atm_temperature_si_u', [$altitude->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * standard_atm_temperature: 1 inputs (altitude); 1 outputs (standard_atm_temperature).
     * Inputs in order: altitude (1). Outputs: 1.
     *
     * C function: `rm_psychro_standard_atm_temperature_si_propagate`
     */
    public static function standardAtmTemperatureSiPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 1) {
            throw PsychroException::badArgument('rm_psychro_standard_atm_temperature_si_propagate', 'values needs 1 numbers');
        }
        return Native::propagate('rm_psychro_standard_atm_temperature_si_propagate', 'double', $values, $stdDevs, $corr, ['standardAtmTemperature']);
    }

    /**
     * standard_atm_temperature: 1 inputs (altitude); 1 outputs (standard_atm_temperature).
     *
     * C function: `rm_psychro_standard_atm_temperature_si_f32_u`
     */
    public static function standardAtmTemperatureSiF32U(Measured $altitude): MeasuredOut
    {
        return Native::call('rm_psychro_standard_atm_temperature_si_f32_u', [$altitude->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * standard_atm_temperature: 1 inputs (altitude); 1 outputs (standard_atm_temperature).
     * Inputs in order: altitude (1). Outputs: 1.
     *
     * C function: `rm_psychro_standard_atm_temperature_si_f32_propagate`
     */
    public static function standardAtmTemperatureSiF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 1) {
            throw PsychroException::badArgument('rm_psychro_standard_atm_temperature_si_f32_propagate', 'values needs 1 numbers');
        }
        return Native::propagate('rm_psychro_standard_atm_temperature_si_f32_propagate', 'float', $values, $stdDevs, $corr, ['standardAtmTemperature']);
    }

    /**
     * standard_atm_temperature: 1 inputs (altitude); 1 outputs (standard_atm_temperature).
     *
     * C function: `rm_psychro_standard_atm_temperature_ip_u`
     */
    public static function standardAtmTemperatureIpU(Measured $altitude): MeasuredOut
    {
        return Native::call('rm_psychro_standard_atm_temperature_ip_u', [$altitude->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * standard_atm_temperature: 1 inputs (altitude); 1 outputs (standard_atm_temperature).
     * Inputs in order: altitude (1). Outputs: 1.
     *
     * C function: `rm_psychro_standard_atm_temperature_ip_propagate`
     */
    public static function standardAtmTemperatureIpPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 1) {
            throw PsychroException::badArgument('rm_psychro_standard_atm_temperature_ip_propagate', 'values needs 1 numbers');
        }
        return Native::propagate('rm_psychro_standard_atm_temperature_ip_propagate', 'double', $values, $stdDevs, $corr, ['standardAtmTemperature']);
    }

    /**
     * standard_atm_temperature: 1 inputs (altitude); 1 outputs (standard_atm_temperature).
     *
     * C function: `rm_psychro_standard_atm_temperature_ip_f32_u`
     */
    public static function standardAtmTemperatureIpF32U(Measured $altitude): MeasuredOut
    {
        return Native::call('rm_psychro_standard_atm_temperature_ip_f32_u', [$altitude->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * standard_atm_temperature: 1 inputs (altitude); 1 outputs (standard_atm_temperature).
     * Inputs in order: altitude (1). Outputs: 1.
     *
     * C function: `rm_psychro_standard_atm_temperature_ip_f32_propagate`
     */
    public static function standardAtmTemperatureIpF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 1) {
            throw PsychroException::badArgument('rm_psychro_standard_atm_temperature_ip_f32_propagate', 'values needs 1 numbers');
        }
        return Native::propagate('rm_psychro_standard_atm_temperature_ip_f32_propagate', 'float', $values, $stdDevs, $corr, ['standardAtmTemperature']);
    }

    /**
     * station_pressure: 3 inputs (sea_level_pressure, altitude, t_dry_bulb); 1 outputs (station_pressure).
     *
     * C function: `rm_psychro_station_pressure_si_u`
     */
    public static function stationPressureSiU(
        Measured $seaLevelPressure,
        Measured $altitude,
        Measured $tDryBulb,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_station_pressure_si_u', [$seaLevelPressure->toC('rm_measured'), $altitude->toC('rm_measured'), $tDryBulb->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * station_pressure: 3 inputs (sea_level_pressure, altitude, t_dry_bulb); 1 outputs (station_pressure).
     * Inputs in order: seaLevelPressure, altitude, tDryBulb (3). Outputs: 1.
     *
     * C function: `rm_psychro_station_pressure_si_propagate`
     */
    public static function stationPressureSiPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_station_pressure_si_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_station_pressure_si_propagate', 'double', $values, $stdDevs, $corr, ['stationPressure']);
    }

    /**
     * station_pressure: 3 inputs (sea_level_pressure, altitude, t_dry_bulb); 1 outputs (station_pressure).
     *
     * C function: `rm_psychro_station_pressure_si_f32_u`
     */
    public static function stationPressureSiF32U(
        Measured $seaLevelPressure,
        Measured $altitude,
        Measured $tDryBulb,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_station_pressure_si_f32_u', [$seaLevelPressure->toC('rm_measured_f32'), $altitude->toC('rm_measured_f32'), $tDryBulb->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * station_pressure: 3 inputs (sea_level_pressure, altitude, t_dry_bulb); 1 outputs (station_pressure).
     * Inputs in order: seaLevelPressure, altitude, tDryBulb (3). Outputs: 1.
     *
     * C function: `rm_psychro_station_pressure_si_f32_propagate`
     */
    public static function stationPressureSiF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_station_pressure_si_f32_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_station_pressure_si_f32_propagate', 'float', $values, $stdDevs, $corr, ['stationPressure']);
    }

    /**
     * station_pressure: 3 inputs (sea_level_pressure, altitude, t_dry_bulb); 1 outputs (station_pressure).
     *
     * C function: `rm_psychro_station_pressure_ip_u`
     */
    public static function stationPressureIpU(
        Measured $seaLevelPressure,
        Measured $altitude,
        Measured $tDryBulb,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_station_pressure_ip_u', [$seaLevelPressure->toC('rm_measured'), $altitude->toC('rm_measured'), $tDryBulb->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * station_pressure: 3 inputs (sea_level_pressure, altitude, t_dry_bulb); 1 outputs (station_pressure).
     * Inputs in order: seaLevelPressure, altitude, tDryBulb (3). Outputs: 1.
     *
     * C function: `rm_psychro_station_pressure_ip_propagate`
     */
    public static function stationPressureIpPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_station_pressure_ip_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_station_pressure_ip_propagate', 'double', $values, $stdDevs, $corr, ['stationPressure']);
    }

    /**
     * station_pressure: 3 inputs (sea_level_pressure, altitude, t_dry_bulb); 1 outputs (station_pressure).
     *
     * C function: `rm_psychro_station_pressure_ip_f32_u`
     */
    public static function stationPressureIpF32U(
        Measured $seaLevelPressure,
        Measured $altitude,
        Measured $tDryBulb,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_station_pressure_ip_f32_u', [$seaLevelPressure->toC('rm_measured_f32'), $altitude->toC('rm_measured_f32'), $tDryBulb->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * station_pressure: 3 inputs (sea_level_pressure, altitude, t_dry_bulb); 1 outputs (station_pressure).
     * Inputs in order: seaLevelPressure, altitude, tDryBulb (3). Outputs: 1.
     *
     * C function: `rm_psychro_station_pressure_ip_f32_propagate`
     */
    public static function stationPressureIpF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_station_pressure_ip_f32_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_station_pressure_ip_f32_propagate', 'float', $values, $stdDevs, $corr, ['stationPressure']);
    }

    /**
     * t_celsius_from_t_kelvin: 1 inputs (t_kelvin); 1 outputs (t_celsius).
     *
     * C function: `rm_psychro_t_celsius_from_t_kelvin_si_u`
     */
    public static function tCelsiusFromTKelvinSiU(Measured $tKelvin): MeasuredOut
    {
        return Native::call('rm_psychro_t_celsius_from_t_kelvin_si_u', [$tKelvin->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * t_celsius_from_t_kelvin: 1 inputs (t_kelvin); 1 outputs (t_celsius).
     * Inputs in order: tKelvin (1). Outputs: 1.
     *
     * C function: `rm_psychro_t_celsius_from_t_kelvin_si_propagate`
     */
    public static function tCelsiusFromTKelvinSiPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 1) {
            throw PsychroException::badArgument('rm_psychro_t_celsius_from_t_kelvin_si_propagate', 'values needs 1 numbers');
        }
        return Native::propagate('rm_psychro_t_celsius_from_t_kelvin_si_propagate', 'double', $values, $stdDevs, $corr, ['tCelsius']);
    }

    /**
     * t_celsius_from_t_kelvin: 1 inputs (t_kelvin); 1 outputs (t_celsius).
     *
     * C function: `rm_psychro_t_celsius_from_t_kelvin_si_f32_u`
     */
    public static function tCelsiusFromTKelvinSiF32U(Measured $tKelvin): MeasuredOut
    {
        return Native::call('rm_psychro_t_celsius_from_t_kelvin_si_f32_u', [$tKelvin->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * t_celsius_from_t_kelvin: 1 inputs (t_kelvin); 1 outputs (t_celsius).
     * Inputs in order: tKelvin (1). Outputs: 1.
     *
     * C function: `rm_psychro_t_celsius_from_t_kelvin_si_f32_propagate`
     */
    public static function tCelsiusFromTKelvinSiF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 1) {
            throw PsychroException::badArgument('rm_psychro_t_celsius_from_t_kelvin_si_f32_propagate', 'values needs 1 numbers');
        }
        return Native::propagate('rm_psychro_t_celsius_from_t_kelvin_si_f32_propagate', 'float', $values, $stdDevs, $corr, ['tCelsius']);
    }

    /**
     * t_dew_point_from_hum_ratio: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (t_dew_point).
     *
     * C function: `rm_psychro_t_dew_point_from_hum_ratio_si_u`
     */
    public static function tDewPointFromHumRatioSiU(
        Measured $tDryBulb,
        Measured $humRatio,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_t_dew_point_from_hum_ratio_si_u', [$tDryBulb->toC('rm_measured'), $humRatio->toC('rm_measured'), $pressure->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * t_dew_point_from_hum_ratio: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (t_dew_point).
     * Inputs in order: tDryBulb, humRatio, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_t_dew_point_from_hum_ratio_si_propagate`
     */
    public static function tDewPointFromHumRatioSiPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_t_dew_point_from_hum_ratio_si_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_t_dew_point_from_hum_ratio_si_propagate', 'double', $values, $stdDevs, $corr, ['tDewPoint']);
    }

    /**
     * t_dew_point_from_hum_ratio: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (t_dew_point).
     *
     * C function: `rm_psychro_t_dew_point_from_hum_ratio_si_f32_u`
     */
    public static function tDewPointFromHumRatioSiF32U(
        Measured $tDryBulb,
        Measured $humRatio,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_t_dew_point_from_hum_ratio_si_f32_u', [$tDryBulb->toC('rm_measured_f32'), $humRatio->toC('rm_measured_f32'), $pressure->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * t_dew_point_from_hum_ratio: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (t_dew_point).
     * Inputs in order: tDryBulb, humRatio, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_t_dew_point_from_hum_ratio_si_f32_propagate`
     */
    public static function tDewPointFromHumRatioSiF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_t_dew_point_from_hum_ratio_si_f32_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_t_dew_point_from_hum_ratio_si_f32_propagate', 'float', $values, $stdDevs, $corr, ['tDewPoint']);
    }

    /**
     * t_dew_point_from_hum_ratio: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (t_dew_point).
     *
     * C function: `rm_psychro_t_dew_point_from_hum_ratio_ip_u`
     */
    public static function tDewPointFromHumRatioIpU(
        Measured $tDryBulb,
        Measured $humRatio,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_t_dew_point_from_hum_ratio_ip_u', [$tDryBulb->toC('rm_measured'), $humRatio->toC('rm_measured'), $pressure->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * t_dew_point_from_hum_ratio: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (t_dew_point).
     * Inputs in order: tDryBulb, humRatio, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_t_dew_point_from_hum_ratio_ip_propagate`
     */
    public static function tDewPointFromHumRatioIpPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_t_dew_point_from_hum_ratio_ip_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_t_dew_point_from_hum_ratio_ip_propagate', 'double', $values, $stdDevs, $corr, ['tDewPoint']);
    }

    /**
     * t_dew_point_from_hum_ratio: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (t_dew_point).
     *
     * C function: `rm_psychro_t_dew_point_from_hum_ratio_ip_f32_u`
     */
    public static function tDewPointFromHumRatioIpF32U(
        Measured $tDryBulb,
        Measured $humRatio,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_t_dew_point_from_hum_ratio_ip_f32_u', [$tDryBulb->toC('rm_measured_f32'), $humRatio->toC('rm_measured_f32'), $pressure->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * t_dew_point_from_hum_ratio: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (t_dew_point).
     * Inputs in order: tDryBulb, humRatio, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_t_dew_point_from_hum_ratio_ip_f32_propagate`
     */
    public static function tDewPointFromHumRatioIpF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_t_dew_point_from_hum_ratio_ip_f32_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_t_dew_point_from_hum_ratio_ip_f32_propagate', 'float', $values, $stdDevs, $corr, ['tDewPoint']);
    }

    /**
     * t_dew_point_from_rel_hum: 2 inputs (t_dry_bulb, rel_hum); 1 outputs (t_dew_point).
     *
     * C function: `rm_psychro_t_dew_point_from_rel_hum_si_u`
     */
    public static function tDewPointFromRelHumSiU(Measured $tDryBulb, Measured $relHum): MeasuredOut
    {
        return Native::call('rm_psychro_t_dew_point_from_rel_hum_si_u', [$tDryBulb->toC('rm_measured'), $relHum->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * t_dew_point_from_rel_hum: 2 inputs (t_dry_bulb, rel_hum); 1 outputs (t_dew_point).
     * Inputs in order: tDryBulb, relHum (2). Outputs: 1.
     *
     * C function: `rm_psychro_t_dew_point_from_rel_hum_si_propagate`
     */
    public static function tDewPointFromRelHumSiPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_t_dew_point_from_rel_hum_si_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_t_dew_point_from_rel_hum_si_propagate', 'double', $values, $stdDevs, $corr, ['tDewPoint']);
    }

    /**
     * t_dew_point_from_rel_hum: 2 inputs (t_dry_bulb, rel_hum); 1 outputs (t_dew_point).
     *
     * C function: `rm_psychro_t_dew_point_from_rel_hum_si_f32_u`
     */
    public static function tDewPointFromRelHumSiF32U(
        Measured $tDryBulb,
        Measured $relHum,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_t_dew_point_from_rel_hum_si_f32_u', [$tDryBulb->toC('rm_measured_f32'), $relHum->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * t_dew_point_from_rel_hum: 2 inputs (t_dry_bulb, rel_hum); 1 outputs (t_dew_point).
     * Inputs in order: tDryBulb, relHum (2). Outputs: 1.
     *
     * C function: `rm_psychro_t_dew_point_from_rel_hum_si_f32_propagate`
     */
    public static function tDewPointFromRelHumSiF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_t_dew_point_from_rel_hum_si_f32_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_t_dew_point_from_rel_hum_si_f32_propagate', 'float', $values, $stdDevs, $corr, ['tDewPoint']);
    }

    /**
     * t_dew_point_from_rel_hum: 2 inputs (t_dry_bulb, rel_hum); 1 outputs (t_dew_point).
     *
     * C function: `rm_psychro_t_dew_point_from_rel_hum_ip_u`
     */
    public static function tDewPointFromRelHumIpU(Measured $tDryBulb, Measured $relHum): MeasuredOut
    {
        return Native::call('rm_psychro_t_dew_point_from_rel_hum_ip_u', [$tDryBulb->toC('rm_measured'), $relHum->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * t_dew_point_from_rel_hum: 2 inputs (t_dry_bulb, rel_hum); 1 outputs (t_dew_point).
     * Inputs in order: tDryBulb, relHum (2). Outputs: 1.
     *
     * C function: `rm_psychro_t_dew_point_from_rel_hum_ip_propagate`
     */
    public static function tDewPointFromRelHumIpPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_t_dew_point_from_rel_hum_ip_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_t_dew_point_from_rel_hum_ip_propagate', 'double', $values, $stdDevs, $corr, ['tDewPoint']);
    }

    /**
     * t_dew_point_from_rel_hum: 2 inputs (t_dry_bulb, rel_hum); 1 outputs (t_dew_point).
     *
     * C function: `rm_psychro_t_dew_point_from_rel_hum_ip_f32_u`
     */
    public static function tDewPointFromRelHumIpF32U(
        Measured $tDryBulb,
        Measured $relHum,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_t_dew_point_from_rel_hum_ip_f32_u', [$tDryBulb->toC('rm_measured_f32'), $relHum->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * t_dew_point_from_rel_hum: 2 inputs (t_dry_bulb, rel_hum); 1 outputs (t_dew_point).
     * Inputs in order: tDryBulb, relHum (2). Outputs: 1.
     *
     * C function: `rm_psychro_t_dew_point_from_rel_hum_ip_f32_propagate`
     */
    public static function tDewPointFromRelHumIpF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_t_dew_point_from_rel_hum_ip_f32_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_t_dew_point_from_rel_hum_ip_f32_propagate', 'float', $values, $stdDevs, $corr, ['tDewPoint']);
    }

    /**
     * t_dew_point_from_t_wet_bulb: 3 inputs (t_dry_bulb, t_wet_bulb, pressure); 1 outputs (t_dew_point).
     *
     * C function: `rm_psychro_t_dew_point_from_t_wet_bulb_si_u`
     */
    public static function tDewPointFromTWetBulbSiU(
        Measured $tDryBulb,
        Measured $tWetBulb,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_t_dew_point_from_t_wet_bulb_si_u', [$tDryBulb->toC('rm_measured'), $tWetBulb->toC('rm_measured'), $pressure->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * t_dew_point_from_t_wet_bulb: 3 inputs (t_dry_bulb, t_wet_bulb, pressure); 1 outputs (t_dew_point).
     * Inputs in order: tDryBulb, tWetBulb, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_t_dew_point_from_t_wet_bulb_si_propagate`
     */
    public static function tDewPointFromTWetBulbSiPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_t_dew_point_from_t_wet_bulb_si_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_t_dew_point_from_t_wet_bulb_si_propagate', 'double', $values, $stdDevs, $corr, ['tDewPoint']);
    }

    /**
     * t_dew_point_from_t_wet_bulb: 3 inputs (t_dry_bulb, t_wet_bulb, pressure); 1 outputs (t_dew_point).
     *
     * C function: `rm_psychro_t_dew_point_from_t_wet_bulb_si_f32_u`
     */
    public static function tDewPointFromTWetBulbSiF32U(
        Measured $tDryBulb,
        Measured $tWetBulb,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_t_dew_point_from_t_wet_bulb_si_f32_u', [$tDryBulb->toC('rm_measured_f32'), $tWetBulb->toC('rm_measured_f32'), $pressure->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * t_dew_point_from_t_wet_bulb: 3 inputs (t_dry_bulb, t_wet_bulb, pressure); 1 outputs (t_dew_point).
     * Inputs in order: tDryBulb, tWetBulb, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_t_dew_point_from_t_wet_bulb_si_f32_propagate`
     */
    public static function tDewPointFromTWetBulbSiF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_t_dew_point_from_t_wet_bulb_si_f32_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_t_dew_point_from_t_wet_bulb_si_f32_propagate', 'float', $values, $stdDevs, $corr, ['tDewPoint']);
    }

    /**
     * t_dew_point_from_t_wet_bulb: 3 inputs (t_dry_bulb, t_wet_bulb, pressure); 1 outputs (t_dew_point).
     *
     * C function: `rm_psychro_t_dew_point_from_t_wet_bulb_ip_u`
     */
    public static function tDewPointFromTWetBulbIpU(
        Measured $tDryBulb,
        Measured $tWetBulb,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_t_dew_point_from_t_wet_bulb_ip_u', [$tDryBulb->toC('rm_measured'), $tWetBulb->toC('rm_measured'), $pressure->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * t_dew_point_from_t_wet_bulb: 3 inputs (t_dry_bulb, t_wet_bulb, pressure); 1 outputs (t_dew_point).
     * Inputs in order: tDryBulb, tWetBulb, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_t_dew_point_from_t_wet_bulb_ip_propagate`
     */
    public static function tDewPointFromTWetBulbIpPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_t_dew_point_from_t_wet_bulb_ip_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_t_dew_point_from_t_wet_bulb_ip_propagate', 'double', $values, $stdDevs, $corr, ['tDewPoint']);
    }

    /**
     * t_dew_point_from_t_wet_bulb: 3 inputs (t_dry_bulb, t_wet_bulb, pressure); 1 outputs (t_dew_point).
     *
     * C function: `rm_psychro_t_dew_point_from_t_wet_bulb_ip_f32_u`
     */
    public static function tDewPointFromTWetBulbIpF32U(
        Measured $tDryBulb,
        Measured $tWetBulb,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_t_dew_point_from_t_wet_bulb_ip_f32_u', [$tDryBulb->toC('rm_measured_f32'), $tWetBulb->toC('rm_measured_f32'), $pressure->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * t_dew_point_from_t_wet_bulb: 3 inputs (t_dry_bulb, t_wet_bulb, pressure); 1 outputs (t_dew_point).
     * Inputs in order: tDryBulb, tWetBulb, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_t_dew_point_from_t_wet_bulb_ip_f32_propagate`
     */
    public static function tDewPointFromTWetBulbIpF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_t_dew_point_from_t_wet_bulb_ip_f32_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_t_dew_point_from_t_wet_bulb_ip_f32_propagate', 'float', $values, $stdDevs, $corr, ['tDewPoint']);
    }

    /**
     * t_dew_point_from_vap_pres: 2 inputs (t_dry_bulb, vap_pres); 1 outputs (t_dew_point).
     *
     * C function: `rm_psychro_t_dew_point_from_vap_pres_si_u`
     */
    public static function tDewPointFromVapPresSiU(
        Measured $tDryBulb,
        Measured $vapPres,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_t_dew_point_from_vap_pres_si_u', [$tDryBulb->toC('rm_measured'), $vapPres->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * t_dew_point_from_vap_pres: 2 inputs (t_dry_bulb, vap_pres); 1 outputs (t_dew_point).
     * Inputs in order: tDryBulb, vapPres (2). Outputs: 1.
     *
     * C function: `rm_psychro_t_dew_point_from_vap_pres_si_propagate`
     */
    public static function tDewPointFromVapPresSiPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_t_dew_point_from_vap_pres_si_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_t_dew_point_from_vap_pres_si_propagate', 'double', $values, $stdDevs, $corr, ['tDewPoint']);
    }

    /**
     * t_dew_point_from_vap_pres: 2 inputs (t_dry_bulb, vap_pres); 1 outputs (t_dew_point).
     *
     * C function: `rm_psychro_t_dew_point_from_vap_pres_si_f32_u`
     */
    public static function tDewPointFromVapPresSiF32U(
        Measured $tDryBulb,
        Measured $vapPres,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_t_dew_point_from_vap_pres_si_f32_u', [$tDryBulb->toC('rm_measured_f32'), $vapPres->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * t_dew_point_from_vap_pres: 2 inputs (t_dry_bulb, vap_pres); 1 outputs (t_dew_point).
     * Inputs in order: tDryBulb, vapPres (2). Outputs: 1.
     *
     * C function: `rm_psychro_t_dew_point_from_vap_pres_si_f32_propagate`
     */
    public static function tDewPointFromVapPresSiF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_t_dew_point_from_vap_pres_si_f32_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_t_dew_point_from_vap_pres_si_f32_propagate', 'float', $values, $stdDevs, $corr, ['tDewPoint']);
    }

    /**
     * t_dew_point_from_vap_pres: 2 inputs (t_dry_bulb, vap_pres); 1 outputs (t_dew_point).
     *
     * C function: `rm_psychro_t_dew_point_from_vap_pres_ip_u`
     */
    public static function tDewPointFromVapPresIpU(
        Measured $tDryBulb,
        Measured $vapPres,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_t_dew_point_from_vap_pres_ip_u', [$tDryBulb->toC('rm_measured'), $vapPres->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * t_dew_point_from_vap_pres: 2 inputs (t_dry_bulb, vap_pres); 1 outputs (t_dew_point).
     * Inputs in order: tDryBulb, vapPres (2). Outputs: 1.
     *
     * C function: `rm_psychro_t_dew_point_from_vap_pres_ip_propagate`
     */
    public static function tDewPointFromVapPresIpPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_t_dew_point_from_vap_pres_ip_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_t_dew_point_from_vap_pres_ip_propagate', 'double', $values, $stdDevs, $corr, ['tDewPoint']);
    }

    /**
     * t_dew_point_from_vap_pres: 2 inputs (t_dry_bulb, vap_pres); 1 outputs (t_dew_point).
     *
     * C function: `rm_psychro_t_dew_point_from_vap_pres_ip_f32_u`
     */
    public static function tDewPointFromVapPresIpF32U(
        Measured $tDryBulb,
        Measured $vapPres,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_t_dew_point_from_vap_pres_ip_f32_u', [$tDryBulb->toC('rm_measured_f32'), $vapPres->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * t_dew_point_from_vap_pres: 2 inputs (t_dry_bulb, vap_pres); 1 outputs (t_dew_point).
     * Inputs in order: tDryBulb, vapPres (2). Outputs: 1.
     *
     * C function: `rm_psychro_t_dew_point_from_vap_pres_ip_f32_propagate`
     */
    public static function tDewPointFromVapPresIpF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_t_dew_point_from_vap_pres_ip_f32_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_t_dew_point_from_vap_pres_ip_f32_propagate', 'float', $values, $stdDevs, $corr, ['tDewPoint']);
    }

    /**
     * t_dry_bulb_from_enthalpy_and_hum_ratio: 2 inputs (enthalpy, hum_ratio); 1 outputs (t_dry_bulb).
     *
     * C function: `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_u`
     */
    public static function tDryBulbFromEnthalpyAndHumRatioSiU(
        Measured $enthalpy,
        Measured $humRatio,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_u', [$enthalpy->toC('rm_measured'), $humRatio->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * t_dry_bulb_from_enthalpy_and_hum_ratio: 2 inputs (enthalpy, hum_ratio); 1 outputs (t_dry_bulb).
     * Inputs in order: enthalpy, humRatio (2). Outputs: 1.
     *
     * C function: `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_propagate`
     */
    public static function tDryBulbFromEnthalpyAndHumRatioSiPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_propagate', 'double', $values, $stdDevs, $corr, ['tDryBulb']);
    }

    /**
     * t_dry_bulb_from_enthalpy_and_hum_ratio: 2 inputs (enthalpy, hum_ratio); 1 outputs (t_dry_bulb).
     *
     * C function: `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_f32_u`
     */
    public static function tDryBulbFromEnthalpyAndHumRatioSiF32U(
        Measured $enthalpy,
        Measured $humRatio,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_f32_u', [$enthalpy->toC('rm_measured_f32'), $humRatio->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * t_dry_bulb_from_enthalpy_and_hum_ratio: 2 inputs (enthalpy, hum_ratio); 1 outputs (t_dry_bulb).
     * Inputs in order: enthalpy, humRatio (2). Outputs: 1.
     *
     * C function: `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_f32_propagate`
     */
    public static function tDryBulbFromEnthalpyAndHumRatioSiF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_f32_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_f32_propagate', 'float', $values, $stdDevs, $corr, ['tDryBulb']);
    }

    /**
     * t_dry_bulb_from_enthalpy_and_hum_ratio: 2 inputs (enthalpy, hum_ratio); 1 outputs (t_dry_bulb).
     *
     * C function: `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_u`
     */
    public static function tDryBulbFromEnthalpyAndHumRatioIpU(
        Measured $enthalpy,
        Measured $humRatio,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_u', [$enthalpy->toC('rm_measured'), $humRatio->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * t_dry_bulb_from_enthalpy_and_hum_ratio: 2 inputs (enthalpy, hum_ratio); 1 outputs (t_dry_bulb).
     * Inputs in order: enthalpy, humRatio (2). Outputs: 1.
     *
     * C function: `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_propagate`
     */
    public static function tDryBulbFromEnthalpyAndHumRatioIpPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_propagate', 'double', $values, $stdDevs, $corr, ['tDryBulb']);
    }

    /**
     * t_dry_bulb_from_enthalpy_and_hum_ratio: 2 inputs (enthalpy, hum_ratio); 1 outputs (t_dry_bulb).
     *
     * C function: `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_f32_u`
     */
    public static function tDryBulbFromEnthalpyAndHumRatioIpF32U(
        Measured $enthalpy,
        Measured $humRatio,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_f32_u', [$enthalpy->toC('rm_measured_f32'), $humRatio->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * t_dry_bulb_from_enthalpy_and_hum_ratio: 2 inputs (enthalpy, hum_ratio); 1 outputs (t_dry_bulb).
     * Inputs in order: enthalpy, humRatio (2). Outputs: 1.
     *
     * C function: `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_f32_propagate`
     */
    public static function tDryBulbFromEnthalpyAndHumRatioIpF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_f32_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_f32_propagate', 'float', $values, $stdDevs, $corr, ['tDryBulb']);
    }

    /**
     * t_dry_bulb_from_moist_air_volume_and_hum_ratio: 3 inputs (volume, hum_ratio, pressure); 1 outputs (t_dry_bulb).
     *
     * C function: `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_si_u`
     */
    public static function tDryBulbFromMoistAirVolumeAndHumRatioSiU(
        Measured $volume,
        Measured $humRatio,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_si_u', [$volume->toC('rm_measured'), $humRatio->toC('rm_measured'), $pressure->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * t_dry_bulb_from_moist_air_volume_and_hum_ratio: 3 inputs (volume, hum_ratio, pressure); 1 outputs (t_dry_bulb).
     * Inputs in order: volume, humRatio, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_si_propagate`
     */
    public static function tDryBulbFromMoistAirVolumeAndHumRatioSiPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_si_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_si_propagate', 'double', $values, $stdDevs, $corr, ['tDryBulb']);
    }

    /**
     * t_dry_bulb_from_moist_air_volume_and_hum_ratio: 3 inputs (volume, hum_ratio, pressure); 1 outputs (t_dry_bulb).
     *
     * C function: `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_si_f32_u`
     */
    public static function tDryBulbFromMoistAirVolumeAndHumRatioSiF32U(
        Measured $volume,
        Measured $humRatio,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_si_f32_u', [$volume->toC('rm_measured_f32'), $humRatio->toC('rm_measured_f32'), $pressure->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * t_dry_bulb_from_moist_air_volume_and_hum_ratio: 3 inputs (volume, hum_ratio, pressure); 1 outputs (t_dry_bulb).
     * Inputs in order: volume, humRatio, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_si_f32_propagate`
     */
    public static function tDryBulbFromMoistAirVolumeAndHumRatioSiF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_si_f32_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_si_f32_propagate', 'float', $values, $stdDevs, $corr, ['tDryBulb']);
    }

    /**
     * t_dry_bulb_from_moist_air_volume_and_hum_ratio: 3 inputs (volume, hum_ratio, pressure); 1 outputs (t_dry_bulb).
     *
     * C function: `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip_u`
     */
    public static function tDryBulbFromMoistAirVolumeAndHumRatioIpU(
        Measured $volume,
        Measured $humRatio,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip_u', [$volume->toC('rm_measured'), $humRatio->toC('rm_measured'), $pressure->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * t_dry_bulb_from_moist_air_volume_and_hum_ratio: 3 inputs (volume, hum_ratio, pressure); 1 outputs (t_dry_bulb).
     * Inputs in order: volume, humRatio, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip_propagate`
     */
    public static function tDryBulbFromMoistAirVolumeAndHumRatioIpPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip_propagate', 'double', $values, $stdDevs, $corr, ['tDryBulb']);
    }

    /**
     * t_dry_bulb_from_moist_air_volume_and_hum_ratio: 3 inputs (volume, hum_ratio, pressure); 1 outputs (t_dry_bulb).
     *
     * C function: `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip_f32_u`
     */
    public static function tDryBulbFromMoistAirVolumeAndHumRatioIpF32U(
        Measured $volume,
        Measured $humRatio,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip_f32_u', [$volume->toC('rm_measured_f32'), $humRatio->toC('rm_measured_f32'), $pressure->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * t_dry_bulb_from_moist_air_volume_and_hum_ratio: 3 inputs (volume, hum_ratio, pressure); 1 outputs (t_dry_bulb).
     * Inputs in order: volume, humRatio, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip_f32_propagate`
     */
    public static function tDryBulbFromMoistAirVolumeAndHumRatioIpF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip_f32_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip_f32_propagate', 'float', $values, $stdDevs, $corr, ['tDryBulb']);
    }

    /**
     * t_fahrenheit_from_t_rankine: 1 inputs (t_rankine); 1 outputs (t_fahrenheit).
     *
     * C function: `rm_psychro_t_fahrenheit_from_t_rankine_ip_u`
     */
    public static function tFahrenheitFromTRankineIpU(Measured $tRankine): MeasuredOut
    {
        return Native::call('rm_psychro_t_fahrenheit_from_t_rankine_ip_u', [$tRankine->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * t_fahrenheit_from_t_rankine: 1 inputs (t_rankine); 1 outputs (t_fahrenheit).
     * Inputs in order: tRankine (1). Outputs: 1.
     *
     * C function: `rm_psychro_t_fahrenheit_from_t_rankine_ip_propagate`
     */
    public static function tFahrenheitFromTRankineIpPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 1) {
            throw PsychroException::badArgument('rm_psychro_t_fahrenheit_from_t_rankine_ip_propagate', 'values needs 1 numbers');
        }
        return Native::propagate('rm_psychro_t_fahrenheit_from_t_rankine_ip_propagate', 'double', $values, $stdDevs, $corr, ['tFahrenheit']);
    }

    /**
     * t_fahrenheit_from_t_rankine: 1 inputs (t_rankine); 1 outputs (t_fahrenheit).
     *
     * C function: `rm_psychro_t_fahrenheit_from_t_rankine_ip_f32_u`
     */
    public static function tFahrenheitFromTRankineIpF32U(Measured $tRankine): MeasuredOut
    {
        return Native::call('rm_psychro_t_fahrenheit_from_t_rankine_ip_f32_u', [$tRankine->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * t_fahrenheit_from_t_rankine: 1 inputs (t_rankine); 1 outputs (t_fahrenheit).
     * Inputs in order: tRankine (1). Outputs: 1.
     *
     * C function: `rm_psychro_t_fahrenheit_from_t_rankine_ip_f32_propagate`
     */
    public static function tFahrenheitFromTRankineIpF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 1) {
            throw PsychroException::badArgument('rm_psychro_t_fahrenheit_from_t_rankine_ip_f32_propagate', 'values needs 1 numbers');
        }
        return Native::propagate('rm_psychro_t_fahrenheit_from_t_rankine_ip_f32_propagate', 'float', $values, $stdDevs, $corr, ['tFahrenheit']);
    }

    /**
     * t_kelvin_from_t_celsius: 1 inputs (t_celsius); 1 outputs (t_kelvin).
     *
     * C function: `rm_psychro_t_kelvin_from_t_celsius_si_u`
     */
    public static function tKelvinFromTCelsiusSiU(Measured $tCelsius): MeasuredOut
    {
        return Native::call('rm_psychro_t_kelvin_from_t_celsius_si_u', [$tCelsius->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * t_kelvin_from_t_celsius: 1 inputs (t_celsius); 1 outputs (t_kelvin).
     * Inputs in order: tCelsius (1). Outputs: 1.
     *
     * C function: `rm_psychro_t_kelvin_from_t_celsius_si_propagate`
     */
    public static function tKelvinFromTCelsiusSiPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 1) {
            throw PsychroException::badArgument('rm_psychro_t_kelvin_from_t_celsius_si_propagate', 'values needs 1 numbers');
        }
        return Native::propagate('rm_psychro_t_kelvin_from_t_celsius_si_propagate', 'double', $values, $stdDevs, $corr, ['tKelvin']);
    }

    /**
     * t_kelvin_from_t_celsius: 1 inputs (t_celsius); 1 outputs (t_kelvin).
     *
     * C function: `rm_psychro_t_kelvin_from_t_celsius_si_f32_u`
     */
    public static function tKelvinFromTCelsiusSiF32U(Measured $tCelsius): MeasuredOut
    {
        return Native::call('rm_psychro_t_kelvin_from_t_celsius_si_f32_u', [$tCelsius->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * t_kelvin_from_t_celsius: 1 inputs (t_celsius); 1 outputs (t_kelvin).
     * Inputs in order: tCelsius (1). Outputs: 1.
     *
     * C function: `rm_psychro_t_kelvin_from_t_celsius_si_f32_propagate`
     */
    public static function tKelvinFromTCelsiusSiF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 1) {
            throw PsychroException::badArgument('rm_psychro_t_kelvin_from_t_celsius_si_f32_propagate', 'values needs 1 numbers');
        }
        return Native::propagate('rm_psychro_t_kelvin_from_t_celsius_si_f32_propagate', 'float', $values, $stdDevs, $corr, ['tKelvin']);
    }

    /**
     * t_rankine_from_t_fahrenheit: 1 inputs (t_fahrenheit); 1 outputs (t_rankine).
     *
     * C function: `rm_psychro_t_rankine_from_t_fahrenheit_ip_u`
     */
    public static function tRankineFromTFahrenheitIpU(Measured $tFahrenheit): MeasuredOut
    {
        return Native::call('rm_psychro_t_rankine_from_t_fahrenheit_ip_u', [$tFahrenheit->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * t_rankine_from_t_fahrenheit: 1 inputs (t_fahrenheit); 1 outputs (t_rankine).
     * Inputs in order: tFahrenheit (1). Outputs: 1.
     *
     * C function: `rm_psychro_t_rankine_from_t_fahrenheit_ip_propagate`
     */
    public static function tRankineFromTFahrenheitIpPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 1) {
            throw PsychroException::badArgument('rm_psychro_t_rankine_from_t_fahrenheit_ip_propagate', 'values needs 1 numbers');
        }
        return Native::propagate('rm_psychro_t_rankine_from_t_fahrenheit_ip_propagate', 'double', $values, $stdDevs, $corr, ['tRankine']);
    }

    /**
     * t_rankine_from_t_fahrenheit: 1 inputs (t_fahrenheit); 1 outputs (t_rankine).
     *
     * C function: `rm_psychro_t_rankine_from_t_fahrenheit_ip_f32_u`
     */
    public static function tRankineFromTFahrenheitIpF32U(Measured $tFahrenheit): MeasuredOut
    {
        return Native::call('rm_psychro_t_rankine_from_t_fahrenheit_ip_f32_u', [$tFahrenheit->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * t_rankine_from_t_fahrenheit: 1 inputs (t_fahrenheit); 1 outputs (t_rankine).
     * Inputs in order: tFahrenheit (1). Outputs: 1.
     *
     * C function: `rm_psychro_t_rankine_from_t_fahrenheit_ip_f32_propagate`
     */
    public static function tRankineFromTFahrenheitIpF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 1) {
            throw PsychroException::badArgument('rm_psychro_t_rankine_from_t_fahrenheit_ip_f32_propagate', 'values needs 1 numbers');
        }
        return Native::propagate('rm_psychro_t_rankine_from_t_fahrenheit_ip_f32_propagate', 'float', $values, $stdDevs, $corr, ['tRankine']);
    }

    /**
     * t_wet_bulb_from_hum_ratio: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (t_wet_bulb).
     *
     * C function: `rm_psychro_t_wet_bulb_from_hum_ratio_si_u`
     */
    public static function tWetBulbFromHumRatioSiU(
        Measured $tDryBulb,
        Measured $humRatio,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_t_wet_bulb_from_hum_ratio_si_u', [$tDryBulb->toC('rm_measured'), $humRatio->toC('rm_measured'), $pressure->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * t_wet_bulb_from_hum_ratio: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (t_wet_bulb).
     * Inputs in order: tDryBulb, humRatio, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_t_wet_bulb_from_hum_ratio_si_propagate`
     */
    public static function tWetBulbFromHumRatioSiPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_t_wet_bulb_from_hum_ratio_si_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_t_wet_bulb_from_hum_ratio_si_propagate', 'double', $values, $stdDevs, $corr, ['tWetBulb']);
    }

    /**
     * t_wet_bulb_from_hum_ratio: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (t_wet_bulb).
     *
     * C function: `rm_psychro_t_wet_bulb_from_hum_ratio_si_f32_u`
     */
    public static function tWetBulbFromHumRatioSiF32U(
        Measured $tDryBulb,
        Measured $humRatio,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_t_wet_bulb_from_hum_ratio_si_f32_u', [$tDryBulb->toC('rm_measured_f32'), $humRatio->toC('rm_measured_f32'), $pressure->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * t_wet_bulb_from_hum_ratio: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (t_wet_bulb).
     * Inputs in order: tDryBulb, humRatio, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_t_wet_bulb_from_hum_ratio_si_f32_propagate`
     */
    public static function tWetBulbFromHumRatioSiF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_t_wet_bulb_from_hum_ratio_si_f32_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_t_wet_bulb_from_hum_ratio_si_f32_propagate', 'float', $values, $stdDevs, $corr, ['tWetBulb']);
    }

    /**
     * t_wet_bulb_from_hum_ratio: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (t_wet_bulb).
     *
     * C function: `rm_psychro_t_wet_bulb_from_hum_ratio_ip_u`
     */
    public static function tWetBulbFromHumRatioIpU(
        Measured $tDryBulb,
        Measured $humRatio,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_t_wet_bulb_from_hum_ratio_ip_u', [$tDryBulb->toC('rm_measured'), $humRatio->toC('rm_measured'), $pressure->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * t_wet_bulb_from_hum_ratio: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (t_wet_bulb).
     * Inputs in order: tDryBulb, humRatio, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_t_wet_bulb_from_hum_ratio_ip_propagate`
     */
    public static function tWetBulbFromHumRatioIpPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_t_wet_bulb_from_hum_ratio_ip_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_t_wet_bulb_from_hum_ratio_ip_propagate', 'double', $values, $stdDevs, $corr, ['tWetBulb']);
    }

    /**
     * t_wet_bulb_from_hum_ratio: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (t_wet_bulb).
     *
     * C function: `rm_psychro_t_wet_bulb_from_hum_ratio_ip_f32_u`
     */
    public static function tWetBulbFromHumRatioIpF32U(
        Measured $tDryBulb,
        Measured $humRatio,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_t_wet_bulb_from_hum_ratio_ip_f32_u', [$tDryBulb->toC('rm_measured_f32'), $humRatio->toC('rm_measured_f32'), $pressure->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * t_wet_bulb_from_hum_ratio: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (t_wet_bulb).
     * Inputs in order: tDryBulb, humRatio, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_t_wet_bulb_from_hum_ratio_ip_f32_propagate`
     */
    public static function tWetBulbFromHumRatioIpF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_t_wet_bulb_from_hum_ratio_ip_f32_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_t_wet_bulb_from_hum_ratio_ip_f32_propagate', 'float', $values, $stdDevs, $corr, ['tWetBulb']);
    }

    /**
     * t_wet_bulb_from_rel_hum: 3 inputs (t_dry_bulb, rel_hum, pressure); 1 outputs (t_wet_bulb).
     *
     * C function: `rm_psychro_t_wet_bulb_from_rel_hum_si_u`
     */
    public static function tWetBulbFromRelHumSiU(
        Measured $tDryBulb,
        Measured $relHum,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_t_wet_bulb_from_rel_hum_si_u', [$tDryBulb->toC('rm_measured'), $relHum->toC('rm_measured'), $pressure->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * t_wet_bulb_from_rel_hum: 3 inputs (t_dry_bulb, rel_hum, pressure); 1 outputs (t_wet_bulb).
     * Inputs in order: tDryBulb, relHum, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_t_wet_bulb_from_rel_hum_si_propagate`
     */
    public static function tWetBulbFromRelHumSiPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_t_wet_bulb_from_rel_hum_si_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_t_wet_bulb_from_rel_hum_si_propagate', 'double', $values, $stdDevs, $corr, ['tWetBulb']);
    }

    /**
     * t_wet_bulb_from_rel_hum: 3 inputs (t_dry_bulb, rel_hum, pressure); 1 outputs (t_wet_bulb).
     *
     * C function: `rm_psychro_t_wet_bulb_from_rel_hum_si_f32_u`
     */
    public static function tWetBulbFromRelHumSiF32U(
        Measured $tDryBulb,
        Measured $relHum,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_t_wet_bulb_from_rel_hum_si_f32_u', [$tDryBulb->toC('rm_measured_f32'), $relHum->toC('rm_measured_f32'), $pressure->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * t_wet_bulb_from_rel_hum: 3 inputs (t_dry_bulb, rel_hum, pressure); 1 outputs (t_wet_bulb).
     * Inputs in order: tDryBulb, relHum, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_t_wet_bulb_from_rel_hum_si_f32_propagate`
     */
    public static function tWetBulbFromRelHumSiF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_t_wet_bulb_from_rel_hum_si_f32_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_t_wet_bulb_from_rel_hum_si_f32_propagate', 'float', $values, $stdDevs, $corr, ['tWetBulb']);
    }

    /**
     * t_wet_bulb_from_rel_hum: 3 inputs (t_dry_bulb, rel_hum, pressure); 1 outputs (t_wet_bulb).
     *
     * C function: `rm_psychro_t_wet_bulb_from_rel_hum_ip_u`
     */
    public static function tWetBulbFromRelHumIpU(
        Measured $tDryBulb,
        Measured $relHum,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_t_wet_bulb_from_rel_hum_ip_u', [$tDryBulb->toC('rm_measured'), $relHum->toC('rm_measured'), $pressure->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * t_wet_bulb_from_rel_hum: 3 inputs (t_dry_bulb, rel_hum, pressure); 1 outputs (t_wet_bulb).
     * Inputs in order: tDryBulb, relHum, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_t_wet_bulb_from_rel_hum_ip_propagate`
     */
    public static function tWetBulbFromRelHumIpPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_t_wet_bulb_from_rel_hum_ip_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_t_wet_bulb_from_rel_hum_ip_propagate', 'double', $values, $stdDevs, $corr, ['tWetBulb']);
    }

    /**
     * t_wet_bulb_from_rel_hum: 3 inputs (t_dry_bulb, rel_hum, pressure); 1 outputs (t_wet_bulb).
     *
     * C function: `rm_psychro_t_wet_bulb_from_rel_hum_ip_f32_u`
     */
    public static function tWetBulbFromRelHumIpF32U(
        Measured $tDryBulb,
        Measured $relHum,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_t_wet_bulb_from_rel_hum_ip_f32_u', [$tDryBulb->toC('rm_measured_f32'), $relHum->toC('rm_measured_f32'), $pressure->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * t_wet_bulb_from_rel_hum: 3 inputs (t_dry_bulb, rel_hum, pressure); 1 outputs (t_wet_bulb).
     * Inputs in order: tDryBulb, relHum, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_t_wet_bulb_from_rel_hum_ip_f32_propagate`
     */
    public static function tWetBulbFromRelHumIpF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_t_wet_bulb_from_rel_hum_ip_f32_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_t_wet_bulb_from_rel_hum_ip_f32_propagate', 'float', $values, $stdDevs, $corr, ['tWetBulb']);
    }

    /**
     * t_wet_bulb_from_t_dew_point: 3 inputs (t_dry_bulb, t_dew_point, pressure); 1 outputs (t_wet_bulb).
     *
     * C function: `rm_psychro_t_wet_bulb_from_t_dew_point_si_u`
     */
    public static function tWetBulbFromTDewPointSiU(
        Measured $tDryBulb,
        Measured $tDewPoint,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_t_wet_bulb_from_t_dew_point_si_u', [$tDryBulb->toC('rm_measured'), $tDewPoint->toC('rm_measured'), $pressure->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * t_wet_bulb_from_t_dew_point: 3 inputs (t_dry_bulb, t_dew_point, pressure); 1 outputs (t_wet_bulb).
     * Inputs in order: tDryBulb, tDewPoint, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_t_wet_bulb_from_t_dew_point_si_propagate`
     */
    public static function tWetBulbFromTDewPointSiPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_t_wet_bulb_from_t_dew_point_si_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_t_wet_bulb_from_t_dew_point_si_propagate', 'double', $values, $stdDevs, $corr, ['tWetBulb']);
    }

    /**
     * t_wet_bulb_from_t_dew_point: 3 inputs (t_dry_bulb, t_dew_point, pressure); 1 outputs (t_wet_bulb).
     *
     * C function: `rm_psychro_t_wet_bulb_from_t_dew_point_si_f32_u`
     */
    public static function tWetBulbFromTDewPointSiF32U(
        Measured $tDryBulb,
        Measured $tDewPoint,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_t_wet_bulb_from_t_dew_point_si_f32_u', [$tDryBulb->toC('rm_measured_f32'), $tDewPoint->toC('rm_measured_f32'), $pressure->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * t_wet_bulb_from_t_dew_point: 3 inputs (t_dry_bulb, t_dew_point, pressure); 1 outputs (t_wet_bulb).
     * Inputs in order: tDryBulb, tDewPoint, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_t_wet_bulb_from_t_dew_point_si_f32_propagate`
     */
    public static function tWetBulbFromTDewPointSiF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_t_wet_bulb_from_t_dew_point_si_f32_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_t_wet_bulb_from_t_dew_point_si_f32_propagate', 'float', $values, $stdDevs, $corr, ['tWetBulb']);
    }

    /**
     * t_wet_bulb_from_t_dew_point: 3 inputs (t_dry_bulb, t_dew_point, pressure); 1 outputs (t_wet_bulb).
     *
     * C function: `rm_psychro_t_wet_bulb_from_t_dew_point_ip_u`
     */
    public static function tWetBulbFromTDewPointIpU(
        Measured $tDryBulb,
        Measured $tDewPoint,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_t_wet_bulb_from_t_dew_point_ip_u', [$tDryBulb->toC('rm_measured'), $tDewPoint->toC('rm_measured'), $pressure->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * t_wet_bulb_from_t_dew_point: 3 inputs (t_dry_bulb, t_dew_point, pressure); 1 outputs (t_wet_bulb).
     * Inputs in order: tDryBulb, tDewPoint, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_t_wet_bulb_from_t_dew_point_ip_propagate`
     */
    public static function tWetBulbFromTDewPointIpPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_t_wet_bulb_from_t_dew_point_ip_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_t_wet_bulb_from_t_dew_point_ip_propagate', 'double', $values, $stdDevs, $corr, ['tWetBulb']);
    }

    /**
     * t_wet_bulb_from_t_dew_point: 3 inputs (t_dry_bulb, t_dew_point, pressure); 1 outputs (t_wet_bulb).
     *
     * C function: `rm_psychro_t_wet_bulb_from_t_dew_point_ip_f32_u`
     */
    public static function tWetBulbFromTDewPointIpF32U(
        Measured $tDryBulb,
        Measured $tDewPoint,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_t_wet_bulb_from_t_dew_point_ip_f32_u', [$tDryBulb->toC('rm_measured_f32'), $tDewPoint->toC('rm_measured_f32'), $pressure->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * t_wet_bulb_from_t_dew_point: 3 inputs (t_dry_bulb, t_dew_point, pressure); 1 outputs (t_wet_bulb).
     * Inputs in order: tDryBulb, tDewPoint, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_t_wet_bulb_from_t_dew_point_ip_f32_propagate`
     */
    public static function tWetBulbFromTDewPointIpF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_t_wet_bulb_from_t_dew_point_ip_f32_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_t_wet_bulb_from_t_dew_point_ip_f32_propagate', 'float', $values, $stdDevs, $corr, ['tWetBulb']);
    }

    /**
     * vap_pres_from_hum_ratio: 2 inputs (hum_ratio, pressure); 1 outputs (vap_pres).
     *
     * C function: `rm_psychro_vap_pres_from_hum_ratio_si_u`
     */
    public static function vapPresFromHumRatioSiU(
        Measured $humRatio,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_vap_pres_from_hum_ratio_si_u', [$humRatio->toC('rm_measured'), $pressure->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * vap_pres_from_hum_ratio: 2 inputs (hum_ratio, pressure); 1 outputs (vap_pres).
     * Inputs in order: humRatio, pressure (2). Outputs: 1.
     *
     * C function: `rm_psychro_vap_pres_from_hum_ratio_si_propagate`
     */
    public static function vapPresFromHumRatioSiPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_vap_pres_from_hum_ratio_si_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_vap_pres_from_hum_ratio_si_propagate', 'double', $values, $stdDevs, $corr, ['vapPres']);
    }

    /**
     * vap_pres_from_hum_ratio: 2 inputs (hum_ratio, pressure); 1 outputs (vap_pres).
     *
     * C function: `rm_psychro_vap_pres_from_hum_ratio_si_f32_u`
     */
    public static function vapPresFromHumRatioSiF32U(
        Measured $humRatio,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_vap_pres_from_hum_ratio_si_f32_u', [$humRatio->toC('rm_measured_f32'), $pressure->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * vap_pres_from_hum_ratio: 2 inputs (hum_ratio, pressure); 1 outputs (vap_pres).
     * Inputs in order: humRatio, pressure (2). Outputs: 1.
     *
     * C function: `rm_psychro_vap_pres_from_hum_ratio_si_f32_propagate`
     */
    public static function vapPresFromHumRatioSiF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_vap_pres_from_hum_ratio_si_f32_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_vap_pres_from_hum_ratio_si_f32_propagate', 'float', $values, $stdDevs, $corr, ['vapPres']);
    }

    /**
     * vap_pres_from_hum_ratio: 2 inputs (hum_ratio, pressure); 1 outputs (vap_pres).
     *
     * C function: `rm_psychro_vap_pres_from_hum_ratio_ip_u`
     */
    public static function vapPresFromHumRatioIpU(
        Measured $humRatio,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_vap_pres_from_hum_ratio_ip_u', [$humRatio->toC('rm_measured'), $pressure->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * vap_pres_from_hum_ratio: 2 inputs (hum_ratio, pressure); 1 outputs (vap_pres).
     * Inputs in order: humRatio, pressure (2). Outputs: 1.
     *
     * C function: `rm_psychro_vap_pres_from_hum_ratio_ip_propagate`
     */
    public static function vapPresFromHumRatioIpPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_vap_pres_from_hum_ratio_ip_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_vap_pres_from_hum_ratio_ip_propagate', 'double', $values, $stdDevs, $corr, ['vapPres']);
    }

    /**
     * vap_pres_from_hum_ratio: 2 inputs (hum_ratio, pressure); 1 outputs (vap_pres).
     *
     * C function: `rm_psychro_vap_pres_from_hum_ratio_ip_f32_u`
     */
    public static function vapPresFromHumRatioIpF32U(
        Measured $humRatio,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_vap_pres_from_hum_ratio_ip_f32_u', [$humRatio->toC('rm_measured_f32'), $pressure->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * vap_pres_from_hum_ratio: 2 inputs (hum_ratio, pressure); 1 outputs (vap_pres).
     * Inputs in order: humRatio, pressure (2). Outputs: 1.
     *
     * C function: `rm_psychro_vap_pres_from_hum_ratio_ip_f32_propagate`
     */
    public static function vapPresFromHumRatioIpF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_vap_pres_from_hum_ratio_ip_f32_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_vap_pres_from_hum_ratio_ip_f32_propagate', 'float', $values, $stdDevs, $corr, ['vapPres']);
    }

    /**
     * vap_pres_from_rel_hum: 2 inputs (t_dry_bulb, rel_hum); 1 outputs (vap_pres).
     *
     * C function: `rm_psychro_vap_pres_from_rel_hum_si_u`
     */
    public static function vapPresFromRelHumSiU(Measured $tDryBulb, Measured $relHum): MeasuredOut
    {
        return Native::call('rm_psychro_vap_pres_from_rel_hum_si_u', [$tDryBulb->toC('rm_measured'), $relHum->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * vap_pres_from_rel_hum: 2 inputs (t_dry_bulb, rel_hum); 1 outputs (vap_pres).
     * Inputs in order: tDryBulb, relHum (2). Outputs: 1.
     *
     * C function: `rm_psychro_vap_pres_from_rel_hum_si_propagate`
     */
    public static function vapPresFromRelHumSiPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_vap_pres_from_rel_hum_si_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_vap_pres_from_rel_hum_si_propagate', 'double', $values, $stdDevs, $corr, ['vapPres']);
    }

    /**
     * vap_pres_from_rel_hum: 2 inputs (t_dry_bulb, rel_hum); 1 outputs (vap_pres).
     *
     * C function: `rm_psychro_vap_pres_from_rel_hum_si_f32_u`
     */
    public static function vapPresFromRelHumSiF32U(
        Measured $tDryBulb,
        Measured $relHum,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_vap_pres_from_rel_hum_si_f32_u', [$tDryBulb->toC('rm_measured_f32'), $relHum->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * vap_pres_from_rel_hum: 2 inputs (t_dry_bulb, rel_hum); 1 outputs (vap_pres).
     * Inputs in order: tDryBulb, relHum (2). Outputs: 1.
     *
     * C function: `rm_psychro_vap_pres_from_rel_hum_si_f32_propagate`
     */
    public static function vapPresFromRelHumSiF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_vap_pres_from_rel_hum_si_f32_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_vap_pres_from_rel_hum_si_f32_propagate', 'float', $values, $stdDevs, $corr, ['vapPres']);
    }

    /**
     * vap_pres_from_rel_hum: 2 inputs (t_dry_bulb, rel_hum); 1 outputs (vap_pres).
     *
     * C function: `rm_psychro_vap_pres_from_rel_hum_ip_u`
     */
    public static function vapPresFromRelHumIpU(Measured $tDryBulb, Measured $relHum): MeasuredOut
    {
        return Native::call('rm_psychro_vap_pres_from_rel_hum_ip_u', [$tDryBulb->toC('rm_measured'), $relHum->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * vap_pres_from_rel_hum: 2 inputs (t_dry_bulb, rel_hum); 1 outputs (vap_pres).
     * Inputs in order: tDryBulb, relHum (2). Outputs: 1.
     *
     * C function: `rm_psychro_vap_pres_from_rel_hum_ip_propagate`
     */
    public static function vapPresFromRelHumIpPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_vap_pres_from_rel_hum_ip_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_vap_pres_from_rel_hum_ip_propagate', 'double', $values, $stdDevs, $corr, ['vapPres']);
    }

    /**
     * vap_pres_from_rel_hum: 2 inputs (t_dry_bulb, rel_hum); 1 outputs (vap_pres).
     *
     * C function: `rm_psychro_vap_pres_from_rel_hum_ip_f32_u`
     */
    public static function vapPresFromRelHumIpF32U(
        Measured $tDryBulb,
        Measured $relHum,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_vap_pres_from_rel_hum_ip_f32_u', [$tDryBulb->toC('rm_measured_f32'), $relHum->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * vap_pres_from_rel_hum: 2 inputs (t_dry_bulb, rel_hum); 1 outputs (vap_pres).
     * Inputs in order: tDryBulb, relHum (2). Outputs: 1.
     *
     * C function: `rm_psychro_vap_pres_from_rel_hum_ip_f32_propagate`
     */
    public static function vapPresFromRelHumIpF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 2) {
            throw PsychroException::badArgument('rm_psychro_vap_pres_from_rel_hum_ip_f32_propagate', 'values needs 2 numbers');
        }
        return Native::propagate('rm_psychro_vap_pres_from_rel_hum_ip_f32_propagate', 'float', $values, $stdDevs, $corr, ['vapPres']);
    }

    /**
     * vap_pres_from_t_dew_point: 1 inputs (t_dew_point); 1 outputs (vap_pres).
     *
     * C function: `rm_psychro_vap_pres_from_t_dew_point_si_u`
     */
    public static function vapPresFromTDewPointSiU(Measured $tDewPoint): MeasuredOut
    {
        return Native::call('rm_psychro_vap_pres_from_t_dew_point_si_u', [$tDewPoint->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * vap_pres_from_t_dew_point: 1 inputs (t_dew_point); 1 outputs (vap_pres).
     * Inputs in order: tDewPoint (1). Outputs: 1.
     *
     * C function: `rm_psychro_vap_pres_from_t_dew_point_si_propagate`
     */
    public static function vapPresFromTDewPointSiPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 1) {
            throw PsychroException::badArgument('rm_psychro_vap_pres_from_t_dew_point_si_propagate', 'values needs 1 numbers');
        }
        return Native::propagate('rm_psychro_vap_pres_from_t_dew_point_si_propagate', 'double', $values, $stdDevs, $corr, ['vapPres']);
    }

    /**
     * vap_pres_from_t_dew_point: 1 inputs (t_dew_point); 1 outputs (vap_pres).
     *
     * C function: `rm_psychro_vap_pres_from_t_dew_point_si_f32_u`
     */
    public static function vapPresFromTDewPointSiF32U(Measured $tDewPoint): MeasuredOut
    {
        return Native::call('rm_psychro_vap_pres_from_t_dew_point_si_f32_u', [$tDewPoint->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * vap_pres_from_t_dew_point: 1 inputs (t_dew_point); 1 outputs (vap_pres).
     * Inputs in order: tDewPoint (1). Outputs: 1.
     *
     * C function: `rm_psychro_vap_pres_from_t_dew_point_si_f32_propagate`
     */
    public static function vapPresFromTDewPointSiF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 1) {
            throw PsychroException::badArgument('rm_psychro_vap_pres_from_t_dew_point_si_f32_propagate', 'values needs 1 numbers');
        }
        return Native::propagate('rm_psychro_vap_pres_from_t_dew_point_si_f32_propagate', 'float', $values, $stdDevs, $corr, ['vapPres']);
    }

    /**
     * vap_pres_from_t_dew_point: 1 inputs (t_dew_point); 1 outputs (vap_pres).
     *
     * C function: `rm_psychro_vap_pres_from_t_dew_point_ip_u`
     */
    public static function vapPresFromTDewPointIpU(Measured $tDewPoint): MeasuredOut
    {
        return Native::call('rm_psychro_vap_pres_from_t_dew_point_ip_u', [$tDewPoint->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * vap_pres_from_t_dew_point: 1 inputs (t_dew_point); 1 outputs (vap_pres).
     * Inputs in order: tDewPoint (1). Outputs: 1.
     *
     * C function: `rm_psychro_vap_pres_from_t_dew_point_ip_propagate`
     */
    public static function vapPresFromTDewPointIpPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 1) {
            throw PsychroException::badArgument('rm_psychro_vap_pres_from_t_dew_point_ip_propagate', 'values needs 1 numbers');
        }
        return Native::propagate('rm_psychro_vap_pres_from_t_dew_point_ip_propagate', 'double', $values, $stdDevs, $corr, ['vapPres']);
    }

    /**
     * vap_pres_from_t_dew_point: 1 inputs (t_dew_point); 1 outputs (vap_pres).
     *
     * C function: `rm_psychro_vap_pres_from_t_dew_point_ip_f32_u`
     */
    public static function vapPresFromTDewPointIpF32U(Measured $tDewPoint): MeasuredOut
    {
        return Native::call('rm_psychro_vap_pres_from_t_dew_point_ip_f32_u', [$tDewPoint->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * vap_pres_from_t_dew_point: 1 inputs (t_dew_point); 1 outputs (vap_pres).
     * Inputs in order: tDewPoint (1). Outputs: 1.
     *
     * C function: `rm_psychro_vap_pres_from_t_dew_point_ip_f32_propagate`
     */
    public static function vapPresFromTDewPointIpF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 1) {
            throw PsychroException::badArgument('rm_psychro_vap_pres_from_t_dew_point_ip_f32_propagate', 'values needs 1 numbers');
        }
        return Native::propagate('rm_psychro_vap_pres_from_t_dew_point_ip_f32_propagate', 'float', $values, $stdDevs, $corr, ['vapPres']);
    }

    /**
     * vapor_pressure_deficit: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (vapor_pressure_deficit).
     *
     * C function: `rm_psychro_vapor_pressure_deficit_si_u`
     */
    public static function vaporPressureDeficitSiU(
        Measured $tDryBulb,
        Measured $humRatio,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_vapor_pressure_deficit_si_u', [$tDryBulb->toC('rm_measured'), $humRatio->toC('rm_measured'), $pressure->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * vapor_pressure_deficit: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (vapor_pressure_deficit).
     * Inputs in order: tDryBulb, humRatio, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_vapor_pressure_deficit_si_propagate`
     */
    public static function vaporPressureDeficitSiPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_vapor_pressure_deficit_si_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_vapor_pressure_deficit_si_propagate', 'double', $values, $stdDevs, $corr, ['vaporPressureDeficit']);
    }

    /**
     * vapor_pressure_deficit: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (vapor_pressure_deficit).
     *
     * C function: `rm_psychro_vapor_pressure_deficit_si_f32_u`
     */
    public static function vaporPressureDeficitSiF32U(
        Measured $tDryBulb,
        Measured $humRatio,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_vapor_pressure_deficit_si_f32_u', [$tDryBulb->toC('rm_measured_f32'), $humRatio->toC('rm_measured_f32'), $pressure->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * vapor_pressure_deficit: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (vapor_pressure_deficit).
     * Inputs in order: tDryBulb, humRatio, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_vapor_pressure_deficit_si_f32_propagate`
     */
    public static function vaporPressureDeficitSiF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_vapor_pressure_deficit_si_f32_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_vapor_pressure_deficit_si_f32_propagate', 'float', $values, $stdDevs, $corr, ['vaporPressureDeficit']);
    }

    /**
     * vapor_pressure_deficit: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (vapor_pressure_deficit).
     *
     * C function: `rm_psychro_vapor_pressure_deficit_ip_u`
     */
    public static function vaporPressureDeficitIpU(
        Measured $tDryBulb,
        Measured $humRatio,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_vapor_pressure_deficit_ip_u', [$tDryBulb->toC('rm_measured'), $humRatio->toC('rm_measured'), $pressure->toC('rm_measured')], ['rm_measured_out'])[0];
    }

    /**
     * vapor_pressure_deficit: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (vapor_pressure_deficit).
     * Inputs in order: tDryBulb, humRatio, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_vapor_pressure_deficit_ip_propagate`
     */
    public static function vaporPressureDeficitIpPropagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_vapor_pressure_deficit_ip_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_vapor_pressure_deficit_ip_propagate', 'double', $values, $stdDevs, $corr, ['vaporPressureDeficit']);
    }

    /**
     * vapor_pressure_deficit: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (vapor_pressure_deficit).
     *
     * C function: `rm_psychro_vapor_pressure_deficit_ip_f32_u`
     */
    public static function vaporPressureDeficitIpF32U(
        Measured $tDryBulb,
        Measured $humRatio,
        Measured $pressure,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_vapor_pressure_deficit_ip_f32_u', [$tDryBulb->toC('rm_measured_f32'), $humRatio->toC('rm_measured_f32'), $pressure->toC('rm_measured_f32')], ['rm_measured_out_f32'])[0];
    }

    /**
     * vapor_pressure_deficit: 3 inputs (t_dry_bulb, hum_ratio, pressure); 1 outputs (vapor_pressure_deficit).
     * Inputs in order: tDryBulb, humRatio, pressure (3). Outputs: 1.
     *
     * C function: `rm_psychro_vapor_pressure_deficit_ip_f32_propagate`
     */
    public static function vaporPressureDeficitIpF32Propagate(
        array $values,
        array $stdDevs,
        ?array $corr = null,
    ): PropagateResult
    {
        if (count($values) !== 3) {
            throw PsychroException::badArgument('rm_psychro_vapor_pressure_deficit_ip_f32_propagate', 'values needs 3 numbers');
        }
        return Native::propagate('rm_psychro_vapor_pressure_deficit_ip_f32_propagate', 'float', $values, $stdDevs, $corr, ['vaporPressureDeficit']);
    }
}
