# Compute dew point from relative humidity

Compute dew-point temperature in degC from dry-bulb temperature and relative humidity with `si::t_dew_point_from_rel_hum`. The crate uses bisection on the saturation-pressure formulas implemented by PsychroLib `GetSatVapPres`.

## Compute and print dew point

```rust
use ricemath_psychro::{ErrorKind, si};

let t_dry_bulb = 25.0; // degC
let rel_hum = 0.5; // fraction, not percent
let dew_point = si::t_dew_point_from_rel_hum(t_dry_bulb, rel_hum)?;
println!("Dew point: {dew_point} degC");
assert!(dew_point < t_dry_bulb);
let error = si::t_dew_point_from_rel_hum(t_dry_bulb, 0.0).unwrap_err();
assert_eq!(error.kind(), ErrorKind::OutOfRange);
assert_eq!(error.input(), "rel_hum");
Ok::<(), ricemath_psychro::Error>(())
```

## Supply temperature and humidity

| Input | SI unit | Valid range | Outside it |
|---|---|---|---|
| `t_dry_bulb` | degC | -100 to 200, inclusive | `OutOfRange` |
| `rel_hum` | fraction | 0 to 1, inclusive; dew point must also be representable | `OutOfRange` |

No total pressure is needed. Use `ip` for degF, with temperature range -148 to 392 degF. Ranges and edge cases: [function spec](../../spec/psychro/t_dew_point_from_rel_hum.yaml).

## Handle errors and dry air

Propagate `Error` with `?`, as above, or inspect `error.kind()` and `error.input()`. Correct invalid measurements for `OutOfRange`; reject NaN and infinity for `NonFinite`. Zero humidity, and humidity whose vapour pressure is below saturation at -100 degC, return `OutOfRange` naming `rel_hum`. Do not replace that error with a finite dew point. Report that the dew point is outside the supported range. For `NoConvergence`, report the solver failure instead of using a partial value.

## Assess accuracy and edge inputs

The [validation report](../../validation-report.json), SI numerical `t_dew_point_from_rel_hum`, records maximum absolute error 1.3500311979441904e-13 degC over 57 oracle values. This measures agreement with the formula, not measurement or model accuracy; no model comparison is recorded for this function. The [spec](../../spec/psychro/t_dew_point_from_rel_hum.yaml) sets solver tolerance at 1e-9 K. Saturation pressure switches between ice and water at 0.01 degC; the equations have a small discontinuity. At relative humidity 1, dew point equals dry bulb. Use a fraction, not a percentage. `si32` and `ip32` widen inputs to f64 and round outputs once to f32; input rounding and final rounding limit precision.

## Related

- [Compute wet bulb](wet-bulb-from-relative-humidity.md) or [a complete state](moist-air-state.md).
- For other moisture inputs, see [`t_dew_point_from_hum_ratio`](../../spec/psychro/t_dew_point_from_hum_ratio.yaml) and [`t_dew_point_from_vap_pres`](../../spec/psychro/t_dew_point_from_vap_pres.yaml).

See also: ASHRAE Handbook, Fundamentals (2017), ch. 1. Further reading only.

## Add measurement uncertainty

Start with the plain calculation above. See [numbers with an uncertainty](numbers-with-an-uncertainty.md) when you also need a standard deviation.
