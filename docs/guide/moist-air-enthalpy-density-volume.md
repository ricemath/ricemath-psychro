# Compute moist-air enthalpy, density and volume

Compute moist-air enthalpy (J/kg dry air), density (kg moist air/m³) and specific volume (m³/kg dry air) from temperature, humidity ratio and pressure. The SI functions follow PsychroLib `GetMoistAirEnthalpy`, `GetMoistAirDensity` and `GetMoistAirVolume`.

## Compute properties and recover dry-bulb temperature

```rust
use ricemath_psychro::{ErrorKind, si};

let t_dry_bulb = 25.0; // degC
let pressure = 101_325.0; // Pa
let w = si::hum_ratio_from_rel_hum(t_dry_bulb, 0.5, pressure)?; // kg/kg dry air
let enthalpy = si::moist_air_enthalpy(t_dry_bulb, w)?;
let density = si::moist_air_density(t_dry_bulb, w, pressure)?;
let volume = si::moist_air_volume(t_dry_bulb, w, pressure)?;
let recovered = si::t_dry_bulb_from_enthalpy_and_hum_ratio(enthalpy, w)?;
println!("Enthalpy: {enthalpy} J/kg dry air; density: {density} kg/m3");
println!("Specific volume: {volume} m3/kg dry air; recovered dry bulb: {recovered} degC");
assert!(enthalpy > 0.0 && density > 0.0 && volume > 0.0);
let error = si::moist_air_volume(t_dry_bulb, w, 0.0).unwrap_err();
assert_eq!(error.kind(), ErrorKind::OutOfRange);
Ok::<(), ricemath_psychro::Error>(())
```

## Supply mass-based properties

| Input | SI unit | Valid range | Outside it |
|---|---|---|---|
| `t_dry_bulb` | degC | No source range; tested -100 to 200; volume/density require positive absolute temperature | `OutOfRange` at nonpositive absolute temperature for volume/density |
| `hum_ratio` | kg/kg dry air | Nonnegative; floored at 1e-7 | `OutOfRange` if negative |
| `pressure` | Pa | Positive; no source upper bound; tested 1000 to 1000000 | `OutOfRange` at zero or below |
| `enthalpy` (inverse) | J/kg dry air | No source range; tested -60000 to 2400000 | No stated-range rejection; non-finite values fail |

The example's humidity conversion additionally requires -100 to 200 degC and relative humidity from 0 to 1. See [enthalpy](../../spec/psychro/moist_air_enthalpy.yaml), [density](../../spec/psychro/moist_air_density.yaml), [volume](../../spec/psychro/moist_air_volume.yaml) and [temperature inverse](../../spec/psychro/t_dry_bulb_from_enthalpy_and_hum_ratio.yaml) specs.

## Handle errors and unit pitfalls

Propagate errors with `?`. Inspect `kind()` and `input()` to correct `OutOfRange`; reject NaN and infinity (`NonFinite`). Finite inputs that overflow a calculation can also produce `OutOfRange`; do not use an error as a property value. Enthalpy uses J/kg, not kJ/kg. Density includes water mass; specific volume uses dry-air mass, so they are not reciprocals. For IP, use `ip`: degF, psi, Btu/lb, lb/ft³ and ft³/lb. SI and IP enthalpy have different zero points. Use [humidity conversion](humidity-and-vapour-pressure.md) before passing relative humidity to a function that expects humidity ratio. The humidity-ratio floor affects nominally dry air. `si32`/`ip32` round outputs once to f32 after f64 computation; rounding can overflow to infinity.

## Assess numerical and model accuracy

The [validation report](../../validation-report.json) gives these SI maximum absolute differences from the oracle:

| Function / output | Maximum absolute difference | Values |
|---|---|---|
| `moist_air_enthalpy` / `moist_air_enthalpy` | 2.9103830456733704e-11 J/kg dry air | 46 |
| `moist_air_density` / `moist_air_density` | 1.7763568394002505e-15 kg/m³ | 53 |
| `moist_air_volume` / `moist_air_volume` | 1.4210854715202004e-14 m³/kg dry air | 53 |
| `t_dry_bulb_from_enthalpy_and_hum_ratio` / `t_dry_bulb` | 1.4210854715202004e-14 degC | 31 |

CoolProp model comparisons give maximum relative differences 0.0012580802672249396 for enthalpy (20 values) and 0.0005112716922925718 for volume (18 values). No model comparison is recorded for density or the temperature inverse. These sampled differences are not universal error bounds. The humidity conversion's accuracy is covered in [its guide](humidity-and-vapour-pressure.md).

## Related

- [Compute a complete state](moist-air-state.md) or [wet bulb](wet-bulb-from-relative-humidity.md).
- Recover temperature from volume with [`t_dry_bulb_from_moist_air_volume_and_hum_ratio`](../../spec/psychro/t_dry_bulb_from_moist_air_volume_and_hum_ratio.yaml).

See also: ASHRAE Handbook, Fundamentals (2017), ch. 1. Further reading only.

## Add measurement uncertainty

Start with the plain calculation above. See [numbers with an uncertainty](numbers-with-an-uncertainty.md) when you also need a standard deviation.
