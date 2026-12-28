<?php
// DO NOT EDIT. Written by tools/gen_php.py from the C headers.
declare(strict_types=1);

namespace RiceMath\Psychro;

/** The functions of the group ComfortUncertain. */
final class ComfortUncertain
{
    /**
     * heat_index_f with a standard deviation; fit_uncertainty in the result unit.
     *
     * C function: `rm_psychro_heat_index_f_u`
     */
    public static function heatIndexFU(
        Measured $tF,
        Measured $relHum,
        float $fitUncertainty,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_heat_index_f_u', [$tF->toC('rm_measured'), $relHum->toC('rm_measured'), $fitUncertainty], ['rm_measured_out'])[0];
    }

    /**
     * heat_index_c with a standard deviation; fit_uncertainty in the result unit.
     *
     * C function: `rm_psychro_heat_index_c_u`
     */
    public static function heatIndexCU(
        Measured $tC,
        Measured $relHum,
        float $fitUncertainty,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_heat_index_c_u', [$tC->toC('rm_measured'), $relHum->toC('rm_measured'), $fitUncertainty], ['rm_measured_out'])[0];
    }

    /**
     * wind_chill_f with a standard deviation; fit_uncertainty in the result unit.
     *
     * C function: `rm_psychro_wind_chill_f_u`
     */
    public static function windChillFU(
        Measured $tF,
        Measured $vMph,
        float $fitUncertainty,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_wind_chill_f_u', [$tF->toC('rm_measured'), $vMph->toC('rm_measured'), $fitUncertainty], ['rm_measured_out'])[0];
    }

    /**
     * wind_chill_c with a standard deviation; fit_uncertainty in the result unit.
     *
     * C function: `rm_psychro_wind_chill_c_u`
     */
    public static function windChillCU(
        Measured $tC,
        Measured $vKmh,
        float $fitUncertainty,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_wind_chill_c_u', [$tC->toC('rm_measured'), $vKmh->toC('rm_measured'), $fitUncertainty], ['rm_measured_out'])[0];
    }

    /**
     * humidex with a standard deviation; fit_uncertainty in the result unit.
     *
     * C function: `rm_psychro_humidex_u`
     */
    public static function humidexU(
        Measured $tC,
        Measured $dewPointC,
        float $fitUncertainty,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_humidex_u', [$tC->toC('rm_measured'), $dewPointC->toC('rm_measured'), $fitUncertainty], ['rm_measured_out'])[0];
    }

    /**
     * humidex_from_rh with a standard deviation; fit_uncertainty in the result unit.
     *
     * C function: `rm_psychro_humidex_from_rh_u`
     */
    public static function humidexFromRhU(
        Measured $tC,
        Measured $relHum,
        float $fitUncertainty,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_humidex_from_rh_u', [$tC->toC('rm_measured'), $relHum->toC('rm_measured'), $fitUncertainty], ['rm_measured_out'])[0];
    }

    /**
     * heat_index_f with a standard deviation; fit_uncertainty in the result unit.
     *
     * C function: `rm_psychro_heat_index_f_u_f32`
     */
    public static function heatIndexFUF32(
        Measured $tF,
        Measured $relHum,
        float $fitUncertainty,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_heat_index_f_u_f32', [$tF->toC('rm_measured_f32'), $relHum->toC('rm_measured_f32'), $fitUncertainty], ['rm_measured_out_f32'])[0];
    }

    /**
     * heat_index_c with a standard deviation; fit_uncertainty in the result unit.
     *
     * C function: `rm_psychro_heat_index_c_u_f32`
     */
    public static function heatIndexCUF32(
        Measured $tC,
        Measured $relHum,
        float $fitUncertainty,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_heat_index_c_u_f32', [$tC->toC('rm_measured_f32'), $relHum->toC('rm_measured_f32'), $fitUncertainty], ['rm_measured_out_f32'])[0];
    }

    /**
     * wind_chill_f with a standard deviation; fit_uncertainty in the result unit.
     *
     * C function: `rm_psychro_wind_chill_f_u_f32`
     */
    public static function windChillFUF32(
        Measured $tF,
        Measured $vMph,
        float $fitUncertainty,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_wind_chill_f_u_f32', [$tF->toC('rm_measured_f32'), $vMph->toC('rm_measured_f32'), $fitUncertainty], ['rm_measured_out_f32'])[0];
    }

    /**
     * wind_chill_c with a standard deviation; fit_uncertainty in the result unit.
     *
     * C function: `rm_psychro_wind_chill_c_u_f32`
     */
    public static function windChillCUF32(
        Measured $tC,
        Measured $vKmh,
        float $fitUncertainty,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_wind_chill_c_u_f32', [$tC->toC('rm_measured_f32'), $vKmh->toC('rm_measured_f32'), $fitUncertainty], ['rm_measured_out_f32'])[0];
    }

    /**
     * humidex with a standard deviation; fit_uncertainty in the result unit.
     *
     * C function: `rm_psychro_humidex_u_f32`
     */
    public static function humidexUF32(
        Measured $tC,
        Measured $dewPointC,
        float $fitUncertainty,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_humidex_u_f32', [$tC->toC('rm_measured_f32'), $dewPointC->toC('rm_measured_f32'), $fitUncertainty], ['rm_measured_out_f32'])[0];
    }

    /**
     * humidex_from_rh with a standard deviation; fit_uncertainty in the result unit.
     *
     * C function: `rm_psychro_humidex_from_rh_u_f32`
     */
    public static function humidexFromRhUF32(
        Measured $tC,
        Measured $relHum,
        float $fitUncertainty,
    ): MeasuredOut
    {
        return Native::call('rm_psychro_humidex_from_rh_u_f32', [$tC->toC('rm_measured_f32'), $relHum->toC('rm_measured_f32'), $fitUncertainty], ['rm_measured_out_f32'])[0];
    }

    /**
     * mix_streams with a standard deviation for each output (SI units).
     *
     * C function: `rm_psychro_mix_streams_si_u`
     */
    public static function mixStreamsSiU(
        Measured $m1,
        Measured $t1,
        Measured $w1,
        Measured $m2,
        Measured $t2,
        Measured $w2,
        float $pressure,
    ): MixResultU
    {
        return MixResultU::fromC(Native::call('rm_psychro_mix_streams_si_u', [$m1->toC('rm_measured'), $t1->toC('rm_measured'), $w1->toC('rm_measured'), $m2->toC('rm_measured'), $t2->toC('rm_measured'), $w2->toC('rm_measured'), $pressure], ['rm_psychro_mix_result_u'])[0]);
    }

    /**
     * coil_loads with a standard deviation for each output (SI units).
     *
     * C function: `rm_psychro_coil_loads_si_u`
     */
    public static function coilLoadsSiU(
        Measured $m,
        Measured $tIn,
        Measured $wIn,
        Measured $tOut,
        Measured $wOut,
        Measured $tCondensate,
    ): CoilLoadsU
    {
        return CoilLoadsU::fromC(Native::call('rm_psychro_coil_loads_si_u', [$m->toC('rm_measured'), $tIn->toC('rm_measured'), $wIn->toC('rm_measured'), $tOut->toC('rm_measured'), $wOut->toC('rm_measured'), $tCondensate->toC('rm_measured')], ['rm_psychro_coil_loads_u'])[0]);
    }
}
