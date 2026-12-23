# Convert humidity and vapour pressure

Convert relative humidity to humidity ratio (kg water/kg dry air), specific humidity (kg water/kg moist air) and vapour pressure (Pa) with the SI API. These follow PsychroLib `GetHumRatioFromRelHum`, `GetSpecificHumFromHumRatio` and `GetVapPresFromRelHum`.

## Compute humidity ratio, specific humidity and VPD

```rust
use ricemath_psychro::{ErrorKind, si};

let t_dry_bulb = 25.0; // degC
let rel_hum = 0.5; // fraction
let pressure = 101_325.0; // Pa
let w = si::hum_ratio_from_rel_hum(t_dry_bulb, rel_hum, pressure)?;
let q = si::specific_hum_from_hum_ratio(w)?;
let vap_pres = si::vap_pres_from_rel_hum(t_dry_bulb, rel_hum)?;
let vpd = si::vapor_pressure_deficit(t_dry_bulb, w, pressure)?;
let saturated = si::sat_hum_ratio(t_dry_bulb, pressure)?;
println!("Humidity ratio: {w} kg/kg dry air; specific humidity: {q} kg/kg moist air");
println!("Vapour pressure: {vap_pres} Pa; VPD: {vpd} Pa; saturated ratio: {saturated} kg/kg");
assert!(q < w && w < saturated && vpd > 0.0);
let error = si::hum_ratio_from_vap_pres(pressure, pressure).unwrap_err();
assert_eq!(error.kind(), ErrorKind::InconsistentInputs);
Ok::<(), ricemath_psychro::Error>(())
```

## Supply moisture inputs in the correct units

| Input | SI unit | Valid range | Outside it |
|---|---|---|---|
| `t_dry_bulb` | degC | -100 to 200 for saturation-based calls | `OutOfRange` |
| `rel_hum` | fraction | 0 to 1, inclusive | `OutOfRange` |
| `pressure` | Pa | Positive; no stated upper bound; tested 1000 to 1000000 | `OutOfRange` at zero or below |
| `hum_ratio` | kg/kg dry air | Nonnegative; values below 1e-7 are floored | `OutOfRange` if negative |
| `vap_pres` | Pa | Nonnegative and below total pressure for conversion to humidity ratio | `OutOfRange` if negative; `InconsistentInputs` if at or above total pressure |
| `specific_hum` | kg/kg moist air | 0 inclusive to 1 exclusive for inverse conversion | `OutOfRange` |

Use `ip` for degF and psi, with saturation temperatures -148 to 392 degF and mass ratios in lb/lb. See [humidity-ratio spec](../../spec/psychro/hum_ratio_from_rel_hum.yaml), [pressure conversion](../../spec/psychro/hum_ratio_from_vap_pres.yaml) and [specific-humidity inverse](../../spec/psychro/hum_ratio_from_specific_hum.yaml).

## Handle errors and near-zero moisture

Propagate errors with `?`, or inspect `kind()` and `input()` to identify the measurement to correct. NaN and infinity return `NonFinite`. Check units and pressure for `InconsistentInputs`. Saturated humidity ratio requires saturation vapour pressure below total pressure. The 1e-7 humidity-ratio floor prevents exact round trips at zero moisture. Relative humidity and degree of saturation are different quantities. VPD is saturation pressure minus actual vapour pressure; the API spells it `vapor_pressure_deficit`. Ice and water saturation equations switch at 0.01 degC. `si32`/`ip32` round f64 computations once to f32; this limits precision near edges.

## Assess numerical and model accuracy

The [validation report](../../validation-report.json) gives these SI maximum absolute differences from the oracle, over successful fixture values:

| Function / output | Maximum absolute difference | Values |
|---|---|---|
| `hum_ratio_from_rel_hum` / `hum_ratio` | 1.4139800441625994e-12 kg/kg dry air | 54 |
| `specific_hum_from_hum_ratio` / `specific_hum` | 1.3234889800848443e-23 kg/kg moist air | 8 |
| `vap_pres_from_rel_hum` / `vap_pres` | 2.0954757928848267e-09 Pa | 51 |
| `vapor_pressure_deficit` / `vapor_pressure_deficit` | 4.190951585769653e-09 Pa | 56 |
| `sat_hum_ratio` / `sat_hum_ratio` | 3.304023721284466e-13 kg/kg dry air | 35 |

For `hum_ratio_from_rel_hum`, the CoolProp model comparison has maximum relative difference 0.012296891864317804 over 17 values. The `sat_hum_ratio` table comparison has maximum relative difference 0.011967171316905856 over 7 values; other example functions have no model comparison. Numerical error describes formula evaluation; it does not describe measurement error or model accuracy.
## Related

- [Compute dew point](dew-point-from-relative-humidity.md) or [moist-air properties](moist-air-enthalpy-density-volume.md).
- Invert with [`vap_pres_from_hum_ratio`](../../spec/psychro/vap_pres_from_hum_ratio.yaml) and [`hum_ratio_from_specific_hum`](../../spec/psychro/hum_ratio_from_specific_hum.yaml).

See also: ASHRAE Handbook, Fundamentals (2017), ch. 1. Further reading only.

## Add measurement uncertainty

Start with the plain calculation above. See [numbers with an uncertainty](numbers-with-an-uncertainty.md) when you also need a standard deviation.
