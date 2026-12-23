# Compute a complete moist-air state

Compute a complete psychrometric moist-air state from dry-bulb temperature (degC), pressure (Pa) and relative humidity with `si::calc_from_rel_hum`. The bundle follows the ideal-gas formulas in PsychroLib `CalcPsychrometricsFromRelHum` and uses bisection for temperature inversions.

## Compute and print the state

```rust
use ricemath_psychro::{ErrorKind, si};

let air = si::calc_from_rel_hum(25.0, 0.5, 101_325.0)?; // degC, fraction, Pa
println!("Humidity ratio: {} kg/kg dry air; vapour pressure: {} Pa", air.hum_ratio, air.vap_pres);
println!("Dew point: {} degC; wet bulb: {} degC", air.t_dew_point, air.t_wet_bulb);
println!("Enthalpy: {} J/kg dry air; volume: {} m3/kg dry air", air.moist_air_enthalpy, air.moist_air_volume);
println!("Relative humidity: {}; degree of saturation: {}", air.rel_hum, air.degree_of_saturation);
assert!(air.t_dew_point <= air.t_wet_bulb && air.t_wet_bulb <= 25.0);
let error = si::calc_from_t_dew_point(25.0, 50.0, 101_325.0).unwrap_err();
assert_eq!(error.kind(), ErrorKind::InconsistentInputs);
assert_eq!(error.input(), "t_dew_point");
Ok::<(), ricemath_psychro::Error>(())
```

## Choose one humidity measurement

| Input | SI unit | Valid range | Outside it |
|---|---|---|---|
| `t_dry_bulb` | degC | -100 to 200, inclusive | `OutOfRange` |
| `rel_hum` (`calc_from_rel_hum`) | fraction | 0 to 1, inclusive; coupled solver limits also apply | `OutOfRange` |
| `t_dew_point` (`calc_from_t_dew_point`) | degC | -100 to 200, and no higher than dry bulb | `OutOfRange` for range; `InconsistentInputs` above dry bulb |
| `t_wet_bulb` (`calc_from_t_wet_bulb`) | degC | -100 to 200, and no higher than dry bulb | `OutOfRange` for range; `InconsistentInputs` above dry bulb |
| `pressure` | Pa | Positive; no source upper bound; tested 1000 to 1000000 | `OutOfRange` at zero or below |

Use `calc_from_t_dew_point(t_dry_bulb, t_dew_point, pressure)` or `calc_from_t_wet_bulb(t_dry_bulb, t_wet_bulb, pressure)` for those measurements. All return `MoistAir`; density is a separate call to `moist_air_density`. Use `ip` for degF, psi, lb/lb, Btu/lb and ft³/lb, with temperature range -148 to 392 degF. See [relative-humidity spec](../../spec/psychro/calc_from_rel_hum.yaml), [dew-point spec](../../spec/psychro/calc_from_t_dew_point.yaml) and [wet-bulb spec](../../spec/psychro/calc_from_t_wet_bulb.yaml).

## Handle state errors and edge inputs

Use `?`, or inspect `kind()` and `input()` to correct the named input. Reject NaN and infinity (`NonFinite`). Correct range violations (`OutOfRange`) and incompatible temperatures or pressure (`InconsistentInputs`). Bundle saturation properties require saturation vapour pressure below total pressure, even if a scalar property can be computed. `NoConvergence` returns no state; report the solver failure. Humidity ratio is floored at 1e-7 kg/kg. At cold, dry limits the dew-point bracket can fail with `OutOfRange`. Wet-bulb and saturation equations switch at 0 and 0.01 degC respectively. Do not mix percent with fractions or Pa with psi. `si32`/`ip32` return `MoistAir32`; each output rounds once from f64 to f32. Do not assume f64 precision or finite results after f32 rounding.

## Assess each output's accuracy

The [validation report](../../validation-report.json), SI numerical `calc_from_rel_hum`, records 51 oracle values per computed output:

| Function / output | Maximum absolute difference | Values |
|---|---|---|
| `calc_from_rel_hum` / `degree_of_saturation` | 6.245004513516506e-16 fraction | 51 |
| `calc_from_rel_hum` / `hum_ratio` | 3.304023721284466e-13 kg/kg dry air | 51 |
| `calc_from_rel_hum` / `moist_air_enthalpy` | 8.791685104370117e-07 J/kg dry air | 51 |
| `calc_from_rel_hum` / `moist_air_volume` | 9.094947017729282e-13 m³/kg dry air | 51 |
| `calc_from_rel_hum` / `t_dew_point` | 8.526512829121202e-14 degC | 51 |
| `calc_from_rel_hum` / `t_wet_bulb` | 1.1368683772161603e-13 degC | 51 |
| `calc_from_rel_hum` / `vap_pres` | 4.3655745685100555e-11 Pa | 51 |

No model comparison is recorded for this bundle. Numerical agreement with the oracle does not measure physical model accuracy. The report has separate measurements for `calc_from_t_dew_point` and `calc_from_t_wet_bulb`; their errors need not match this bundle.

## Related

- [Compute dew point](dew-point-from-relative-humidity.md) or [wet bulb](wet-bulb-from-relative-humidity.md) alone.
- [Convert humidity](humidity-and-vapour-pressure.md) or [compute enthalpy, density and volume](moist-air-enthalpy-density-volume.md).

See also: ASHRAE Handbook, Fundamentals (2017), ch. 1. Further reading only.

## Add measurement uncertainty

Start with the plain calculation above. See [numbers with an uncertainty](numbers-with-an-uncertainty.md) when you also need a standard deviation.
