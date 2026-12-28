<?php
// DO NOT EDIT. Written by tools/gen_php.py from the C headers.
declare(strict_types=1);

namespace RiceMath\Psychro;

/** The functions of the group Comfort. */
final class Comfort
{
    /**
     * t_f in degF, rel_hum a fraction; result degF
     *
     * C function: `rm_psychro_heat_index_f`
     */
    public static function heatIndexF(float $tF, float $relHum): float
    {
        return Native::call('rm_psychro_heat_index_f', [$tF, $relHum], ['double'])[0];
    }

    /**
     * t_c in degC, rel_hum a fraction; result degC
     *
     * C function: `rm_psychro_heat_index_c`
     */
    public static function heatIndexC(float $tC, float $relHum): float
    {
        return Native::call('rm_psychro_heat_index_c', [$tC, $relHum], ['double'])[0];
    }

    /**
     * as heat_index_f; the air temperature outside the fit
     *
     * C function: `rm_psychro_heat_index_f_or_air`
     */
    public static function heatIndexFOrAir(float $tF, float $relHum): float
    {
        return Native::call('rm_psychro_heat_index_f_or_air', [$tF, $relHum], ['double'])[0];
    }

    /**
     * as heat_index_c; the air temperature outside the fit
     *
     * C function: `rm_psychro_heat_index_c_or_air`
     */
    public static function heatIndexCOrAir(float $tC, float $relHum): float
    {
        return Native::call('rm_psychro_heat_index_c_or_air', [$tC, $relHum], ['double'])[0];
    }

    /**
     * t_f in degF, v_mph in mph; result degF
     *
     * C function: `rm_psychro_wind_chill_f`
     */
    public static function windChillF(float $tF, float $vMph): float
    {
        return Native::call('rm_psychro_wind_chill_f', [$tF, $vMph], ['double'])[0];
    }

    /**
     * t_c in degC, v_kmh in km/h; result degC
     *
     * C function: `rm_psychro_wind_chill_c`
     */
    public static function windChillC(float $tC, float $vKmh): float
    {
        return Native::call('rm_psychro_wind_chill_c', [$tC, $vKmh], ['double'])[0];
    }

    /**
     * as wind_chill_f; the air temperature outside the range
     *
     * C function: `rm_psychro_wind_chill_f_or_air`
     */
    public static function windChillFOrAir(float $tF, float $vMph): float
    {
        return Native::call('rm_psychro_wind_chill_f_or_air', [$tF, $vMph], ['double'])[0];
    }

    /**
     * as wind_chill_c; the air temperature outside the range
     *
     * C function: `rm_psychro_wind_chill_c_or_air`
     */
    public static function windChillCOrAir(float $tC, float $vKmh): float
    {
        return Native::call('rm_psychro_wind_chill_c_or_air', [$tC, $vKmh], ['double'])[0];
    }

    /**
     * t_c and dew_point_c in degC; result humidex number
     *
     * C function: `rm_psychro_humidex`
     */
    public static function humidex(float $tC, float $dewPointC): float
    {
        return Native::call('rm_psychro_humidex', [$tC, $dewPointC], ['double'])[0];
    }

    /**
     * t_c in degC, rel_hum a fraction; result humidex number
     *
     * C function: `rm_psychro_humidex_from_rh`
     */
    public static function humidexFromRh(float $tC, float $relHum): float
    {
        return Native::call('rm_psychro_humidex_from_rh', [$tC, $relHum], ['double'])[0];
    }

    /**
     * 1 inside the fitted range (t_f degF), else 0; NaN gives 0.
     *
     * C function: `rm_psychro_heat_index_in_fitted_range`
     */
    public static function heatIndexInFittedRange(float $tF, float $relHum): int
    {
        return Native::call('rm_psychro_heat_index_in_fitted_range', [$tF, $relHum], ['int32_t'])[0];
    }

    /**
     * Humidex band code 0 to 4.
     *
     * C function: `rm_psychro_humidex_band`
     */
    public static function humidexBand(float $h): int
    {
        return Native::call('rm_psychro_humidex_band', [$h], ['int32_t'])[0];
    }

    /**
     * t_f in degF, rel_hum a fraction; result degF
     *
     * C function: `rm_psychro_heat_index_f_f32`
     */
    public static function heatIndexFF32(float $tF, float $relHum): float
    {
        return Native::call('rm_psychro_heat_index_f_f32', [$tF, $relHum], ['float'])[0];
    }

    /**
     * t_c in degC, rel_hum a fraction; result degC
     *
     * C function: `rm_psychro_heat_index_c_f32`
     */
    public static function heatIndexCF32(float $tC, float $relHum): float
    {
        return Native::call('rm_psychro_heat_index_c_f32', [$tC, $relHum], ['float'])[0];
    }

    /**
     * as heat_index_f; the air temperature outside the fit
     *
     * C function: `rm_psychro_heat_index_f_or_air_f32`
     */
    public static function heatIndexFOrAirF32(float $tF, float $relHum): float
    {
        return Native::call('rm_psychro_heat_index_f_or_air_f32', [$tF, $relHum], ['float'])[0];
    }

    /**
     * as heat_index_c; the air temperature outside the fit
     *
     * C function: `rm_psychro_heat_index_c_or_air_f32`
     */
    public static function heatIndexCOrAirF32(float $tC, float $relHum): float
    {
        return Native::call('rm_psychro_heat_index_c_or_air_f32', [$tC, $relHum], ['float'])[0];
    }

    /**
     * t_f in degF, v_mph in mph; result degF
     *
     * C function: `rm_psychro_wind_chill_f_f32`
     */
    public static function windChillFF32(float $tF, float $vMph): float
    {
        return Native::call('rm_psychro_wind_chill_f_f32', [$tF, $vMph], ['float'])[0];
    }

    /**
     * t_c in degC, v_kmh in km/h; result degC
     *
     * C function: `rm_psychro_wind_chill_c_f32`
     */
    public static function windChillCF32(float $tC, float $vKmh): float
    {
        return Native::call('rm_psychro_wind_chill_c_f32', [$tC, $vKmh], ['float'])[0];
    }

    /**
     * as wind_chill_f; the air temperature outside the range
     *
     * C function: `rm_psychro_wind_chill_f_or_air_f32`
     */
    public static function windChillFOrAirF32(float $tF, float $vMph): float
    {
        return Native::call('rm_psychro_wind_chill_f_or_air_f32', [$tF, $vMph], ['float'])[0];
    }

    /**
     * as wind_chill_c; the air temperature outside the range
     *
     * C function: `rm_psychro_wind_chill_c_or_air_f32`
     */
    public static function windChillCOrAirF32(float $tC, float $vKmh): float
    {
        return Native::call('rm_psychro_wind_chill_c_or_air_f32', [$tC, $vKmh], ['float'])[0];
    }

    /**
     * t_c and dew_point_c in degC; result humidex number
     *
     * C function: `rm_psychro_humidex_f32`
     */
    public static function humidexF32(float $tC, float $dewPointC): float
    {
        return Native::call('rm_psychro_humidex_f32', [$tC, $dewPointC], ['float'])[0];
    }

    /**
     * t_c in degC, rel_hum a fraction; result humidex number
     *
     * C function: `rm_psychro_humidex_from_rh_f32`
     */
    public static function humidexFromRhF32(float $tC, float $relHum): float
    {
        return Native::call('rm_psychro_humidex_from_rh_f32', [$tC, $relHum], ['float'])[0];
    }

    /**
     * 1 inside the fitted range (t_f degF), else 0; NaN gives 0.
     *
     * C function: `rm_psychro_heat_index_in_fitted_range_f32`
     */
    public static function heatIndexInFittedRangeF32(float $tF, float $relHum): int
    {
        return Native::call('rm_psychro_heat_index_in_fitted_range_f32', [$tF, $relHum], ['int32_t'])[0];
    }

    /**
     * Humidex band code 0 to 4.
     *
     * C function: `rm_psychro_humidex_band_f32`
     */
    public static function humidexBandF32(float $h): int
    {
        return Native::call('rm_psychro_humidex_band_f32', [$h], ['int32_t'])[0];
    }

    /**
     * Mix two streams; flows per dry air.
     *
     * C function: `rm_psychro_mix_streams_si`
     */
    public static function mixStreamsSi(
        float $m1,
        float $t1,
        float $w1,
        float $m2,
        float $t2,
        float $w2,
        float $pressure,
    ): MixResult
    {
        return MixResult::fromC(Native::call('rm_psychro_mix_streams_si', [$m1, $t1, $w1, $m2, $t2, $w2, $pressure], ['rm_psychro_mix_result'])[0]);
    }

    /**
     * Fraction of stream 1 for a target temperature.
     *
     * C function: `rm_psychro_mix_fraction_for_temperature_si`
     */
    public static function mixFractionForTemperatureSi(
        float $t1,
        float $w1,
        float $t2,
        float $w2,
        float $tTarget,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_mix_fraction_for_temperature_si', [$t1, $w1, $t2, $w2, $tTarget, $pressure], ['double'])[0];
    }

    /**
     * Fraction of stream 1 for a target humidity ratio.
     *
     * C function: `rm_psychro_mix_fraction_for_humidity_si`
     */
    public static function mixFractionForHumiditySi(float $w1, float $w2, float $wTarget): float
    {
        return Native::call('rm_psychro_mix_fraction_for_humidity_si', [$w1, $w2, $wTarget], ['double'])[0];
    }

    /**
     * Sensible heat of a stream with no condensate.
     *
     * C function: `rm_psychro_sensible_heat_si`
     */
    public static function sensibleHeatSi(
        float $m,
        float $tIn,
        float $tOut,
        float $w,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_sensible_heat_si', [$m, $tIn, $tOut, $w, $pressure], ['double'])[0];
    }

    /**
     * Loads of a cooling and dehumidifying coil.
     *
     * C function: `rm_psychro_coil_loads_si`
     */
    public static function coilLoadsSi(
        float $m,
        float $tIn,
        float $wIn,
        float $tOut,
        float $wOut,
        float $tCondensate,
    ): CoilLoads
    {
        return CoilLoads::fromC(Native::call('rm_psychro_coil_loads_si', [$m, $tIn, $wIn, $tOut, $wOut, $tCondensate], ['rm_psychro_coil_loads'])[0]);
    }

    /**
     * Add steam to a stream.
     *
     * C function: `rm_psychro_humidify_steam_si`
     */
    public static function humidifySteamSi(
        float $m,
        float $tIn,
        float $wIn,
        float $steamFlow,
        float $steamEnthalpy,
        float $pressure,
    ): ProcessState
    {
        return ProcessState::fromC(Native::call('rm_psychro_humidify_steam_si', [$m, $tIn, $wIn, $steamFlow, $steamEnthalpy, $pressure], ['rm_psychro_process_state'])[0]);
    }

    /**
     * Spray or pad humidifier.
     *
     * C function: `rm_psychro_humidify_adiabatic_si`
     */
    public static function humidifyAdiabaticSi(
        float $tIn,
        float $wIn,
        float $effectiveness,
        float $pressure,
    ): ProcessState
    {
        return ProcessState::fromC(Native::call('rm_psychro_humidify_adiabatic_si', [$tIn, $wIn, $effectiveness, $pressure], ['rm_psychro_process_state'])[0]);
    }

    /**
     * Coil with a bypass factor.
     *
     * C function: `rm_psychro_coil_bypass_si`
     */
    public static function coilBypassSi(
        float $tIn,
        float $wIn,
        float $tApparatusDewPoint,
        float $bypassFactor,
        float $pressure,
    ): ProcessState
    {
        return ProcessState::fromC(Native::call('rm_psychro_coil_bypass_si', [$tIn, $wIn, $tApparatusDewPoint, $bypassFactor, $pressure], ['rm_psychro_process_state'])[0]);
    }

    /**
     * Bypass factor from enthalpies.
     *
     * C function: `rm_psychro_bypass_factor_of_si`
     */
    public static function bypassFactorOfSi(float $hIn, float $hOut, float $hAdp): float
    {
        return Native::call('rm_psychro_bypass_factor_of_si', [$hIn, $hOut, $hAdp], ['double'])[0];
    }

    /**
     * Dry-air mass flow from a volume flow.
     *
     * C function: `rm_psychro_dry_air_mass_flow_si`
     */
    public static function dryAirMassFlowSi(
        float $volumeFlow,
        float $t,
        float $w,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_dry_air_mass_flow_si', [$volumeFlow, $t, $w, $pressure], ['double'])[0];
    }

    /**
     * Mix two streams; flows per dry air.
     *
     * C function: `rm_psychro_mix_streams_ip`
     */
    public static function mixStreamsIp(
        float $m1,
        float $t1,
        float $w1,
        float $m2,
        float $t2,
        float $w2,
        float $pressure,
    ): MixResult
    {
        return MixResult::fromC(Native::call('rm_psychro_mix_streams_ip', [$m1, $t1, $w1, $m2, $t2, $w2, $pressure], ['rm_psychro_mix_result'])[0]);
    }

    /**
     * Fraction of stream 1 for a target temperature.
     *
     * C function: `rm_psychro_mix_fraction_for_temperature_ip`
     */
    public static function mixFractionForTemperatureIp(
        float $t1,
        float $w1,
        float $t2,
        float $w2,
        float $tTarget,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_mix_fraction_for_temperature_ip', [$t1, $w1, $t2, $w2, $tTarget, $pressure], ['double'])[0];
    }

    /**
     * Fraction of stream 1 for a target humidity ratio.
     *
     * C function: `rm_psychro_mix_fraction_for_humidity_ip`
     */
    public static function mixFractionForHumidityIp(float $w1, float $w2, float $wTarget): float
    {
        return Native::call('rm_psychro_mix_fraction_for_humidity_ip', [$w1, $w2, $wTarget], ['double'])[0];
    }

    /**
     * Sensible heat of a stream with no condensate.
     *
     * C function: `rm_psychro_sensible_heat_ip`
     */
    public static function sensibleHeatIp(
        float $m,
        float $tIn,
        float $tOut,
        float $w,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_sensible_heat_ip', [$m, $tIn, $tOut, $w, $pressure], ['double'])[0];
    }

    /**
     * Loads of a cooling and dehumidifying coil.
     *
     * C function: `rm_psychro_coil_loads_ip`
     */
    public static function coilLoadsIp(
        float $m,
        float $tIn,
        float $wIn,
        float $tOut,
        float $wOut,
        float $tCondensate,
    ): CoilLoads
    {
        return CoilLoads::fromC(Native::call('rm_psychro_coil_loads_ip', [$m, $tIn, $wIn, $tOut, $wOut, $tCondensate], ['rm_psychro_coil_loads'])[0]);
    }

    /**
     * Add steam to a stream.
     *
     * C function: `rm_psychro_humidify_steam_ip`
     */
    public static function humidifySteamIp(
        float $m,
        float $tIn,
        float $wIn,
        float $steamFlow,
        float $steamEnthalpy,
        float $pressure,
    ): ProcessState
    {
        return ProcessState::fromC(Native::call('rm_psychro_humidify_steam_ip', [$m, $tIn, $wIn, $steamFlow, $steamEnthalpy, $pressure], ['rm_psychro_process_state'])[0]);
    }

    /**
     * Spray or pad humidifier.
     *
     * C function: `rm_psychro_humidify_adiabatic_ip`
     */
    public static function humidifyAdiabaticIp(
        float $tIn,
        float $wIn,
        float $effectiveness,
        float $pressure,
    ): ProcessState
    {
        return ProcessState::fromC(Native::call('rm_psychro_humidify_adiabatic_ip', [$tIn, $wIn, $effectiveness, $pressure], ['rm_psychro_process_state'])[0]);
    }

    /**
     * Coil with a bypass factor.
     *
     * C function: `rm_psychro_coil_bypass_ip`
     */
    public static function coilBypassIp(
        float $tIn,
        float $wIn,
        float $tApparatusDewPoint,
        float $bypassFactor,
        float $pressure,
    ): ProcessState
    {
        return ProcessState::fromC(Native::call('rm_psychro_coil_bypass_ip', [$tIn, $wIn, $tApparatusDewPoint, $bypassFactor, $pressure], ['rm_psychro_process_state'])[0]);
    }

    /**
     * Bypass factor from enthalpies.
     *
     * C function: `rm_psychro_bypass_factor_of_ip`
     */
    public static function bypassFactorOfIp(float $hIn, float $hOut, float $hAdp): float
    {
        return Native::call('rm_psychro_bypass_factor_of_ip', [$hIn, $hOut, $hAdp], ['double'])[0];
    }

    /**
     * Dry-air mass flow from a volume flow.
     *
     * C function: `rm_psychro_dry_air_mass_flow_ip`
     */
    public static function dryAirMassFlowIp(
        float $volumeFlow,
        float $t,
        float $w,
        float $pressure,
    ): float
    {
        return Native::call('rm_psychro_dry_air_mass_flow_ip', [$volumeFlow, $t, $w, $pressure], ['double'])[0];
    }
}
