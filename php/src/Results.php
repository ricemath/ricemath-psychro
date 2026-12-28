<?php
// DO NOT EDIT. Written by tools/gen_php.py from the C headers.
declare(strict_types=1);

namespace RiceMath\Psychro;

/** The result structure rm_psychro_mix_result of the C library. */
final readonly class MixResult
{
    public function __construct(
        public float $dryAirFlow,
        public float $tDryBulb,
        public float $humRatio,
        public float $enthalpy,
        public float $relHum,
        public int $fog,
    ) {
    }

    /** Read the C structure. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            (float) $c->dry_air_flow,
            (float) $c->t_dry_bulb,
            (float) $c->hum_ratio,
            (float) $c->enthalpy,
            (float) $c->rel_hum,
            (int) $c->fog,
        );
    }
}

/** The result structure rm_psychro_process_state of the C library. */
final readonly class ProcessState
{
    public function __construct(
        public float $tDryBulb,
        public float $humRatio,
        public float $enthalpy,
        public float $relHum,
    ) {
    }

    /** Read the C structure. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            (float) $c->t_dry_bulb,
            (float) $c->hum_ratio,
            (float) $c->enthalpy,
            (float) $c->rel_hum,
        );
    }
}

/** The result structure rm_psychro_coil_loads of the C library. */
final readonly class CoilLoads
{
    public function __construct(
        public float $condensateFlow,
        public float $total,
        public float $sensible,
        public float $latent,
        public float $sensibleHeatRatio,
    ) {
    }

    /** Read the C structure. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            (float) $c->condensate_flow,
            (float) $c->total,
            (float) $c->sensible,
            (float) $c->latent,
            (float) $c->sensible_heat_ratio,
        );
    }
}

/** The result structure rm_psychro_mix_result_u of the C library. */
final readonly class MixResultU
{
    public function __construct(
        public MeasuredOut $dryAirFlow,
        public MeasuredOut $tDryBulb,
        public MeasuredOut $humRatio,
        public MeasuredOut $enthalpy,
        public MeasuredOut $relHum,
        public int $fog,
    ) {
    }

    /** Read the C structure. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            MeasuredOut::fromC($c->dry_air_flow),
            MeasuredOut::fromC($c->t_dry_bulb),
            MeasuredOut::fromC($c->hum_ratio),
            MeasuredOut::fromC($c->enthalpy),
            MeasuredOut::fromC($c->rel_hum),
            (int) $c->fog,
        );
    }
}

/** The result structure rm_psychro_coil_loads_u of the C library. */
final readonly class CoilLoadsU
{
    public function __construct(
        public MeasuredOut $condensateFlow,
        public MeasuredOut $total,
        public MeasuredOut $sensible,
        public MeasuredOut $latent,
        public MeasuredOut $sensibleHeatRatio,
    ) {
    }

    /** Read the C structure. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            MeasuredOut::fromC($c->condensate_flow),
            MeasuredOut::fromC($c->total),
            MeasuredOut::fromC($c->sensible),
            MeasuredOut::fromC($c->latent),
            MeasuredOut::fromC($c->sensible_heat_ratio),
        );
    }
}

/** The result structure rm_psychro_air_state of the C library. */
final readonly class AirState
{
    public function __construct(
        public float $tDryBulb,
        public float $pressure,
        public float $relHum,
        public float $humRatio,
        public float $specificHum,
        public float $tWetBulb,
        public float $tDewPoint,
        public float $vapPres,
        public float $vaporPressureDeficit,
        public float $enthalpy,
        public float $volume,
        public float $density,
        public float $degreeOfSaturation,
    ) {
    }

    /** Read the C structure. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            (float) $c->t_dry_bulb,
            (float) $c->pressure,
            (float) $c->rel_hum,
            (float) $c->hum_ratio,
            (float) $c->specific_hum,
            (float) $c->t_wet_bulb,
            (float) $c->t_dew_point,
            (float) $c->vap_pres,
            (float) $c->vapor_pressure_deficit,
            (float) $c->enthalpy,
            (float) $c->volume,
            (float) $c->density,
            (float) $c->degree_of_saturation,
        );
    }
}

/** The outputs of `rm_psychro_calc_from_rel_hum_si`. */
final readonly class CalcFromRelHumSiResult
{
    public function __construct(
        public float $humRatio,
        public float $tWetBulb,
        public float $tDewPoint,
        public float $vapPres,
        public float $moistAirEnthalpy,
        public float $moistAirVolume,
        public float $degreeOfSaturation,
    ) {
    }
}

/** The outputs of `rm_psychro_calc_from_rel_hum_si_f32`. */
final readonly class CalcFromRelHumSiF32Result
{
    public function __construct(
        public float $humRatio,
        public float $tWetBulb,
        public float $tDewPoint,
        public float $vapPres,
        public float $moistAirEnthalpy,
        public float $moistAirVolume,
        public float $degreeOfSaturation,
    ) {
    }
}

/** The outputs of `rm_psychro_calc_from_rel_hum_ip`. */
final readonly class CalcFromRelHumIpResult
{
    public function __construct(
        public float $humRatio,
        public float $tWetBulb,
        public float $tDewPoint,
        public float $vapPres,
        public float $moistAirEnthalpy,
        public float $moistAirVolume,
        public float $degreeOfSaturation,
    ) {
    }
}

/** The outputs of `rm_psychro_calc_from_rel_hum_ip_f32`. */
final readonly class CalcFromRelHumIpF32Result
{
    public function __construct(
        public float $humRatio,
        public float $tWetBulb,
        public float $tDewPoint,
        public float $vapPres,
        public float $moistAirEnthalpy,
        public float $moistAirVolume,
        public float $degreeOfSaturation,
    ) {
    }
}

/** The outputs of `rm_psychro_calc_from_t_dew_point_si`. */
final readonly class CalcFromTDewPointSiResult
{
    public function __construct(
        public float $humRatio,
        public float $tWetBulb,
        public float $relHum,
        public float $vapPres,
        public float $moistAirEnthalpy,
        public float $moistAirVolume,
        public float $degreeOfSaturation,
    ) {
    }
}

/** The outputs of `rm_psychro_calc_from_t_dew_point_si_f32`. */
final readonly class CalcFromTDewPointSiF32Result
{
    public function __construct(
        public float $humRatio,
        public float $tWetBulb,
        public float $relHum,
        public float $vapPres,
        public float $moistAirEnthalpy,
        public float $moistAirVolume,
        public float $degreeOfSaturation,
    ) {
    }
}

/** The outputs of `rm_psychro_calc_from_t_dew_point_ip`. */
final readonly class CalcFromTDewPointIpResult
{
    public function __construct(
        public float $humRatio,
        public float $tWetBulb,
        public float $relHum,
        public float $vapPres,
        public float $moistAirEnthalpy,
        public float $moistAirVolume,
        public float $degreeOfSaturation,
    ) {
    }
}

/** The outputs of `rm_psychro_calc_from_t_dew_point_ip_f32`. */
final readonly class CalcFromTDewPointIpF32Result
{
    public function __construct(
        public float $humRatio,
        public float $tWetBulb,
        public float $relHum,
        public float $vapPres,
        public float $moistAirEnthalpy,
        public float $moistAirVolume,
        public float $degreeOfSaturation,
    ) {
    }
}

/** The outputs of `rm_psychro_calc_from_t_wet_bulb_si`. */
final readonly class CalcFromTWetBulbSiResult
{
    public function __construct(
        public float $humRatio,
        public float $tDewPoint,
        public float $relHum,
        public float $vapPres,
        public float $moistAirEnthalpy,
        public float $moistAirVolume,
        public float $degreeOfSaturation,
    ) {
    }
}

/** The outputs of `rm_psychro_calc_from_t_wet_bulb_si_f32`. */
final readonly class CalcFromTWetBulbSiF32Result
{
    public function __construct(
        public float $humRatio,
        public float $tDewPoint,
        public float $relHum,
        public float $vapPres,
        public float $moistAirEnthalpy,
        public float $moistAirVolume,
        public float $degreeOfSaturation,
    ) {
    }
}

/** The outputs of `rm_psychro_calc_from_t_wet_bulb_ip`. */
final readonly class CalcFromTWetBulbIpResult
{
    public function __construct(
        public float $humRatio,
        public float $tDewPoint,
        public float $relHum,
        public float $vapPres,
        public float $moistAirEnthalpy,
        public float $moistAirVolume,
        public float $degreeOfSaturation,
    ) {
    }
}

/** The outputs of `rm_psychro_calc_from_t_wet_bulb_ip_f32`. */
final readonly class CalcFromTWetBulbIpF32Result
{
    public function __construct(
        public float $humRatio,
        public float $tDewPoint,
        public float $relHum,
        public float $vapPres,
        public float $moistAirEnthalpy,
        public float $moistAirVolume,
        public float $degreeOfSaturation,
    ) {
    }
}

/** The outputs of `rm_psychro_calc_from_rel_hum_si_u`. */
final readonly class CalcFromRelHumSiUResult
{
    public function __construct(
        public MeasuredOut $humRatio,
        public MeasuredOut $tWetBulb,
        public MeasuredOut $tDewPoint,
        public MeasuredOut $vapPres,
        public MeasuredOut $moistAirEnthalpy,
        public MeasuredOut $moistAirVolume,
        public MeasuredOut $degreeOfSaturation,
    ) {
    }
}

/** The outputs of `rm_psychro_calc_from_rel_hum_si_f32_u`. */
final readonly class CalcFromRelHumSiF32UResult
{
    public function __construct(
        public MeasuredOut $humRatio,
        public MeasuredOut $tWetBulb,
        public MeasuredOut $tDewPoint,
        public MeasuredOut $vapPres,
        public MeasuredOut $moistAirEnthalpy,
        public MeasuredOut $moistAirVolume,
        public MeasuredOut $degreeOfSaturation,
    ) {
    }
}

/** The outputs of `rm_psychro_calc_from_rel_hum_ip_u`. */
final readonly class CalcFromRelHumIpUResult
{
    public function __construct(
        public MeasuredOut $humRatio,
        public MeasuredOut $tWetBulb,
        public MeasuredOut $tDewPoint,
        public MeasuredOut $vapPres,
        public MeasuredOut $moistAirEnthalpy,
        public MeasuredOut $moistAirVolume,
        public MeasuredOut $degreeOfSaturation,
    ) {
    }
}

/** The outputs of `rm_psychro_calc_from_rel_hum_ip_f32_u`. */
final readonly class CalcFromRelHumIpF32UResult
{
    public function __construct(
        public MeasuredOut $humRatio,
        public MeasuredOut $tWetBulb,
        public MeasuredOut $tDewPoint,
        public MeasuredOut $vapPres,
        public MeasuredOut $moistAirEnthalpy,
        public MeasuredOut $moistAirVolume,
        public MeasuredOut $degreeOfSaturation,
    ) {
    }
}

/** The outputs of `rm_psychro_calc_from_t_dew_point_si_u`. */
final readonly class CalcFromTDewPointSiUResult
{
    public function __construct(
        public MeasuredOut $humRatio,
        public MeasuredOut $tWetBulb,
        public MeasuredOut $relHum,
        public MeasuredOut $vapPres,
        public MeasuredOut $moistAirEnthalpy,
        public MeasuredOut $moistAirVolume,
        public MeasuredOut $degreeOfSaturation,
    ) {
    }
}

/** The outputs of `rm_psychro_calc_from_t_dew_point_si_f32_u`. */
final readonly class CalcFromTDewPointSiF32UResult
{
    public function __construct(
        public MeasuredOut $humRatio,
        public MeasuredOut $tWetBulb,
        public MeasuredOut $relHum,
        public MeasuredOut $vapPres,
        public MeasuredOut $moistAirEnthalpy,
        public MeasuredOut $moistAirVolume,
        public MeasuredOut $degreeOfSaturation,
    ) {
    }
}

/** The outputs of `rm_psychro_calc_from_t_dew_point_ip_u`. */
final readonly class CalcFromTDewPointIpUResult
{
    public function __construct(
        public MeasuredOut $humRatio,
        public MeasuredOut $tWetBulb,
        public MeasuredOut $relHum,
        public MeasuredOut $vapPres,
        public MeasuredOut $moistAirEnthalpy,
        public MeasuredOut $moistAirVolume,
        public MeasuredOut $degreeOfSaturation,
    ) {
    }
}

/** The outputs of `rm_psychro_calc_from_t_dew_point_ip_f32_u`. */
final readonly class CalcFromTDewPointIpF32UResult
{
    public function __construct(
        public MeasuredOut $humRatio,
        public MeasuredOut $tWetBulb,
        public MeasuredOut $relHum,
        public MeasuredOut $vapPres,
        public MeasuredOut $moistAirEnthalpy,
        public MeasuredOut $moistAirVolume,
        public MeasuredOut $degreeOfSaturation,
    ) {
    }
}

/** The outputs of `rm_psychro_calc_from_t_wet_bulb_si_u`. */
final readonly class CalcFromTWetBulbSiUResult
{
    public function __construct(
        public MeasuredOut $humRatio,
        public MeasuredOut $tDewPoint,
        public MeasuredOut $relHum,
        public MeasuredOut $vapPres,
        public MeasuredOut $moistAirEnthalpy,
        public MeasuredOut $moistAirVolume,
        public MeasuredOut $degreeOfSaturation,
    ) {
    }
}

/** The outputs of `rm_psychro_calc_from_t_wet_bulb_si_f32_u`. */
final readonly class CalcFromTWetBulbSiF32UResult
{
    public function __construct(
        public MeasuredOut $humRatio,
        public MeasuredOut $tDewPoint,
        public MeasuredOut $relHum,
        public MeasuredOut $vapPres,
        public MeasuredOut $moistAirEnthalpy,
        public MeasuredOut $moistAirVolume,
        public MeasuredOut $degreeOfSaturation,
    ) {
    }
}

/** The outputs of `rm_psychro_calc_from_t_wet_bulb_ip_u`. */
final readonly class CalcFromTWetBulbIpUResult
{
    public function __construct(
        public MeasuredOut $humRatio,
        public MeasuredOut $tDewPoint,
        public MeasuredOut $relHum,
        public MeasuredOut $vapPres,
        public MeasuredOut $moistAirEnthalpy,
        public MeasuredOut $moistAirVolume,
        public MeasuredOut $degreeOfSaturation,
    ) {
    }
}

/** The outputs of `rm_psychro_calc_from_t_wet_bulb_ip_f32_u`. */
final readonly class CalcFromTWetBulbIpF32UResult
{
    public function __construct(
        public MeasuredOut $humRatio,
        public MeasuredOut $tDewPoint,
        public MeasuredOut $relHum,
        public MeasuredOut $vapPres,
        public MeasuredOut $moistAirEnthalpy,
        public MeasuredOut $moistAirVolume,
        public MeasuredOut $degreeOfSaturation,
    ) {
    }
}
