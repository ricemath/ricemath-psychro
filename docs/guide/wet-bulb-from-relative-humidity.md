# Compute wet bulb from relative humidity

Compute wet-bulb temperature in degC from dry-bulb temperature, relative humidity and total pressure with `si::t_wet_bulb_from_rel_hum`. The crate uses bisection on the wet-bulb formulas implemented by PsychroLib `GetHumRatioFromTWetBulb`.

## Compute and print wet bulb

```rust
use ricemath_psychro::{ErrorKind, si};

let t_dry_bulb = 25.0; // degC
let rel_hum = 0.5; // fraction
let pressure = 101_325.0; // Pa, total pressure
let wet_bulb = si::t_wet_bulb_from_rel_hum(t_dry_bulb, rel_hum, pressure)?;
let dew_point = si::t_dew_point_from_rel_hum(t_dry_bulb, rel_hum)?;
println!("Wet bulb: {wet_bulb} degC");
assert!(dew_point <= wet_bulb && wet_bulb <= t_dry_bulb);
let error = si::t_wet_bulb_from_rel_hum(t_dry_bulb, rel_hum, 0.0).unwrap_err();
assert_eq!(error.kind(), ErrorKind::OutOfRange);
assert_eq!(error.input(), "pressure");
Ok::<(), ricemath_psychro::Error>(())
```

## Supply temperature, humidity and pressure

| Input | SI unit | Valid range | Outside it |
|---|---|---|---|
| `t_dry_bulb` | degC | -100 to 200, inclusive | `OutOfRange` |
| `rel_hum` | fraction | 0 to 1, inclusive | `OutOfRange` |
| `pressure` | Pa | Positive; source states no upper bound; tested 1000 to 1000000 | `OutOfRange` at zero or below |

Use `ip` for degF and psi; temperature range is -148 to 392 degF. Ranges and coupled restrictions: [function spec](../../spec/psychro/t_wet_bulb_from_rel_hum.yaml).

## Handle incompatible inputs

Use `?` to propagate errors, or inspect `Error::kind()` and `Error::input()`. Correct `OutOfRange` measurements and reject NaN or infinity (`NonFinite`). `InconsistentInputs` identifies incompatible moisture and pressure; check both measurements and their units. `NoConvergence` means no converged result is available; report it instead of substituting dry bulb. The internal humidity ratio is floored at 1e-7 kg/kg, so zero relative humidity does not mean an exact zero-water calculation. At cold, dry limits, the dew-point bracket can be outside the supported range and return `OutOfRange`.

## Assess accuracy near freezing

The [validation report](../../validation-report.json), SI numerical `t_wet_bulb_from_rel_hum`, records maximum absolute error 1.1368683772161603e-13 degC over 62 oracle values. No model comparison is recorded for this function. Numerical agreement does not establish physical model accuracy. The [spec](../../spec/psychro/t_wet_bulb_from_rel_hum.yaml) sets solver tolerance at 1e-9 K. Wet-bulb equations switch at 0 degC; saturation-pressure equations switch at 0.01 degC. Do not mix Pa with psi or relative-humidity fractions with percent. `si32` and `ip32` compute in f64 and round once to f32; f32 inputs and outputs have less precision.

## Known limits

Near freezing, `t_wet_bulb_from_hum_ratio` can have both ice-side and liquid-side answers (W1): the fixed grid in [`tests/w1_two_answer_band.rs`](../../tests/w1_two_answer_band.rs) retains 1361 band states, of which 27 differ between SI and IP by more than 0.04 K, with a largest difference of 0.861701220142986 K at 70000 Pa, dry bulb 14.5 degC and W = 1e-6 kg/kg.

## Related

- [Compute dew point](dew-point-from-relative-humidity.md) or [a complete state](moist-air-state.md).
- Use [`t_wet_bulb_from_hum_ratio`](../../spec/psychro/t_wet_bulb_from_hum_ratio.yaml) or [`t_wet_bulb_from_t_dew_point`](../../spec/psychro/t_wet_bulb_from_t_dew_point.yaml) for other measurements.

See also: ASHRAE Handbook, Fundamentals (2017), ch. 1. Further reading only.

## Add measurement uncertainty

Start with the plain calculation above. See [numbers with an uncertainty](numbers-with-an-uncertainty.md) when you also need a standard deviation.
