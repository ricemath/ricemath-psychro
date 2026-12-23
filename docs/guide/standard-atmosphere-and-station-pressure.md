# Compute standard-atmosphere and station pressure

Compute standard-atmosphere pressure (Pa), temperature (degC), and station or sea-level pressure from altitude (m) with the SI API. Standard-atmosphere calls follow PsychroLib `GetStandardAtmPressure` and `GetStandardAtmTemperature`; pressure reduction follows `GetSeaLevelPressure` and `GetStationPressure`.

## Compute pressure at altitude and reduce an observation to sea level

```rust
use ricemath_psychro::{ErrorKind, si};

let altitude = -500.0; // m above sea level; negative below sea level
let t_dry_bulb = -60.0; // degC
let observed = 90_000.0; // Pa at the station
let standard = si::standard_atm_pressure(altitude)?;
let standard_temperature = si::standard_atm_temperature(altitude)?;
let reduced = si::sea_level_pressure(observed, altitude, t_dry_bulb)?;
let recovered = si::station_pressure(reduced, altitude, t_dry_bulb)?;
println!("Standard atmosphere: {standard} Pa, {standard_temperature} degC");
println!("Sea-level pressure: {reduced} Pa; station pressure: {recovered} Pa");
assert!(standard > si::standard_atm_pressure(0.0)?);
assert!(reduced < observed && recovered > reduced);
let error = si::sea_level_pressure(observed, 0.0, -273.15).unwrap_err();
assert_eq!(error.kind(), ErrorKind::OutOfRange);
assert_eq!(error.input(), "t_dry_bulb");
Ok::<(), ricemath_psychro::Error>(())
```

## Supply altitude, pressure and temperature

| Input | SI unit | Source range and tested range |
|---|---|---|
| `altitude` | m above sea level | No source range; tested -500 to 10000 |
| `station_pressure` or `sea_level_pressure` | Pa | No source range; tested 30000 to 110000 |
| `t_dry_bulb` for pressure reduction | degC | No source range; tested -100 to 200 |

Tested ranges describe fixture coverage, not validity bounds. Use `ip` for altitude in ft, pressure in psi and temperature in degF. Its tested ranges are -1000 to 30000 ft, 4.4 to 16 psi and -148 to 392 degF.

Use `standard_atm_pressure(altitude)` and `standard_atm_temperature(altitude)` for the reference atmosphere. Use `sea_level_pressure(station_pressure, altitude, t_dry_bulb)` to reduce an observation, or `station_pressure(sea_level_pressure, altitude, t_dry_bulb)` to reverse that reduction. The reference atmosphere does not replace a measured station pressure for a moist-air calculation.

See the specs for [standard pressure](../../spec/psychro/standard_atm_pressure.yaml), [standard temperature](../../spec/psychro/standard_atm_temperature.yaml), [sea-level reduction](../../spec/psychro/sea_level_pressure.yaml) and [station pressure](../../spec/psychro/station_pressure.yaml).

## Handle domain errors and edge inputs

Propagate `Error` with `?`, or inspect `kind()` and `input()`. NaN and infinity return `NonFinite`. Standard pressure returns zero where its power-law base is exactly zero; a negative base returns `OutOfRange` naming `altitude`. Pressure reduction requires a positive absolute mean air-column temperature; otherwise it returns `OutOfRange` naming `t_dry_bulb`. Finite inputs that produce non-finite results can also return `OutOfRange`.

No source pressure bound is imposed by these reduction calls. Check that observations make physical sense before passing their results to moist-air functions, which require positive total pressure.

## Assess numerical and model accuracy

The [validation report](../../validation-report.json) records these SI maximum absolute differences from the independent oracle:

| Function / output | Maximum absolute difference | Values |
|---|---|---|
| `standard_atm_pressure` | 2.9103830456733704e-11 Pa | 9 |
| `standard_atm_temperature` | 0.0 degC | 9 |
| `sea_level_pressure` | 5.820766091346741e-11 Pa | 48 |
| `station_pressure` | 1.4551915228366852e-11 Pa | 48 |

These measure agreement with the equations, not atmospheric variability or measurement accuracy. The report records table comparisons for the standard-atmosphere functions separately. It records no model comparison for sea-level or station pressure.

## Related

- [Compute a complete moist-air state](moist-air-state.md) using station pressure.
- [Convert temperature units](temperature-conversions.md) or [choose another task](index.md).

See also: ASHRAE Handbook, Fundamentals (2017), ch. 1. Further reading only.
See also: Hess, Introduction to Theoretical Meteorology (1959). Further reading only.
See also: Stull, Meteorology for Scientists and Engineers, 2nd edition (2000). Further reading only.

## Add measurement uncertainty

Start with the plain calculation above. See [numbers with an uncertainty](numbers-with-an-uncertainty.md) when you also need a standard deviation.
