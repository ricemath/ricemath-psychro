# Convert Celsius, kelvin, Fahrenheit and Rankine

Convert Celsius temperature (degC) to kelvin (K), or Fahrenheit (degF) to Rankine (degR), and reverse either conversion with the public SI and IP functions. These additive temperature-scale conversions use the offsets recorded in the PsychroLib temperature-conversion functions.

## Convert an absolute temperature and reverse the conversion

```rust
use ricemath_psychro::{ErrorKind, ip, si};

let celsius = -40.0; // degC
let kelvin = si::t_kelvin_from_t_celsius(celsius)?;
let recovered_celsius = si::t_celsius_from_t_kelvin(kelvin)?;
let fahrenheit = -40.0; // degF
let rankine = ip::t_rankine_from_t_fahrenheit(fahrenheit)?;
let recovered_fahrenheit = ip::t_fahrenheit_from_t_rankine(rankine)?;
println!("{celsius} degC = {kelvin} K; inverse: {recovered_celsius} degC");
println!("{fahrenheit} degF = {rankine} degR; inverse: {recovered_fahrenheit} degF");
assert!(kelvin > celsius && rankine > fahrenheit);
assert!(recovered_celsius.is_finite() && recovered_fahrenheit.is_finite());
let error = si::t_kelvin_from_t_celsius(f64::NAN).unwrap_err();
assert_eq!(error.kind(), ErrorKind::NonFinite);
assert_eq!(error.input(), "t_celsius");
Ok::<(), ricemath_psychro::Error>(())
```

## Choose the conversion and its units

| Function | Input | Output | Tested input range |
|---|---|---|---|
| [`si::t_kelvin_from_t_celsius`](../../spec/psychro/t_kelvin_from_t_celsius.yaml) | degC | K | -100 to 200 |
| [`si::t_celsius_from_t_kelvin`](../../spec/psychro/t_celsius_from_t_kelvin.yaml) | K | degC | 173.15 to 473.15 |
| [`ip::t_rankine_from_t_fahrenheit`](../../spec/psychro/t_rankine_from_t_fahrenheit.yaml) | degF | degR | -148 to 392 |
| [`ip::t_fahrenheit_from_t_rankine`](../../spec/psychro/t_fahrenheit_from_t_rankine.yaml) | degR | degF | 311.67 to 851.67 |

The source states no range for these conversions, and none is checked. Tested ranges describe fixture coverage. Celsius and kelvin differ by 273.15; Fahrenheit and Rankine differ by 459.67. These functions convert temperatures, not temperature differences. There is no Celsius-to-Fahrenheit function in this API. `si32` and `ip32` offer the corresponding conversions for `f32`.

## Handle non-finite inputs and downstream limits

Propagate `Error` with `?`, or inspect `kind()` and `input()`. NaN and infinity return `NonFinite` naming the input. The conversions do not reject temperatures below absolute zero. A successful conversion therefore does not establish validity for a subsequent psychrometric function. Check that function's domain and units before using the result.

## Assess numerical accuracy

The [validation report](../../validation-report.json) records these maximum absolute differences from the independent oracle:

| Function / output | Maximum absolute difference | Values |
|---|---|---|
| `t_kelvin_from_t_celsius` / `t_kelvin` | 2.842170943040401e-14 K | 7 |
| `t_celsius_from_t_kelvin` / `t_celsius` | 2.842170943040401e-14 degC | 6 |
| `t_rankine_from_t_fahrenheit` / `t_rankine` | 1.1368683772161603e-13 degR | 8 |
| `t_fahrenheit_from_t_rankine` / `t_fahrenheit` | 2.842170943040401e-14 degF | 7 |

The specs classify these conversions as exact formulas; floating-point evaluation can still round. No model comparison is recorded for these functions. Numerical differences do not describe sensor accuracy.

## Related

- [Compute dew point](dew-point-from-relative-humidity.md) with Celsius or Fahrenheit input.
- [Compute standard-atmosphere temperature](standard-atmosphere-and-station-pressure.md) or [choose another task](index.md).

## Add measurement uncertainty

Start with the plain calculation above. See [numbers with an uncertainty](numbers-with-an-uncertainty.md) when you also need a standard deviation.
