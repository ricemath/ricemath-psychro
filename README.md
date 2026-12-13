# ricemath-psychro

This Rust crate calculates the properties of moist air: dew point, wet bulb, humidity, enthalpy and pressure.
It is for engineers and scientists who work with HVAC or the atmosphere.
It uses the ideal-gas equations that PsychroLib implements.
It uses bisection to find temperatures from other properties.

- SI and IP units, with no global unit setting.
- `f64` and `f32` modules.
- `no_std` operation with no allocation.
- No unsafe code in the default build.
- Bit-identical results on every IEEE 754 platform for the same input bits (see [the conditions](docs/spec-format.md#reproducible-output-bits)).
- One dependency: a pinned version of `libm`.

## Install

Run this command in your project:

```sh
cargo add ricemath-psychro
```

As an alternative, add this line below `[dependencies]` in your `Cargo.toml`:

```toml
ricemath-psychro = "0.1"
```

The crate needs Rust 1.85 or later.
For `no_std`, set `default-features = false` on the dependency.

## Example

This example uses air at 25 degC, relative humidity 0.5 and pressure 101,325 Pa.

```rust
use ricemath_psychro::si;

// Dry-bulb temperature in degC; relative humidity as a fraction.
let dew_point = si::t_dew_point_from_rel_hum(25.0, 0.5)?;
let air = si::calc_from_rel_hum(25.0, 0.5, 101_325.0)?;
assert!(dew_point < 25.0);
assert!(air.t_dew_point <= air.t_wet_bulb);
assert!(air.t_wet_bulb <= 25.0);
assert!(air.hum_ratio > 0.0); // kg water / kg dry air
Ok::<(), ricemath_psychro::Error>(())
```

Scalar calls return a `Result`. Use `?` inside a function that returns `Result`.
[tests/doc_examples.rs](tests/doc_examples.rs) runs each Rust example on this page.

<a id="what-you-can-compute"></a>

## What you can calculate

See the [how-to guide index and function map](docs/guide/index.md), or select a task below.

- [Calculate dew point from relative humidity](docs/guide/dew-point-from-relative-humidity.md), humidity ratio or vapour pressure.
- [Calculate wet bulb from relative humidity](docs/guide/wet-bulb-from-relative-humidity.md), humidity ratio or dew point.
- [Convert humidity and vapour pressure](docs/guide/humidity-and-vapour-pressure.md), including specific humidity, saturation and vapour pressure deficit (VPD).
- [Calculate moist-air enthalpy, density and volume](docs/guide/moist-air-enthalpy-density-volume.md), or calculate dry-bulb temperature.
- [Calculate a complete moist-air state](docs/guide/moist-air-state.md) from dry bulb, pressure and one humidity measurement.
- [Calculate standard-atmosphere and station pressure](docs/guide/standard-atmosphere-and-station-pressure.md), including sea-level reduction.
- [Convert Celsius, kelvin, Fahrenheit and Rankine](docs/guide/temperature-conversions.md).

## Functions and units

The public modules are `si`, `ip`, `si32`, `ip32` and `batch` (see [src/lib.rs](src/lib.rs)).
The crate root has no free functions.
Select a module for your units.
The `si` and `ip` modules take and return `f64`.
The `si32` and `ip32` modules use `f32`, with the same function names and units.

Each pair of units below is SI / IP.
`1` means dimensionless.
Relative humidity is a fraction, not a percentage.
Humidity ratio is water mass / dry-air mass.
Specific humidity is water mass / moist-air mass.
Enthalpy and specific volume are per dry-air mass.
Density uses the total moist-air mass, but `dry_air_density` uses dry air.

| Function | Returns (units) | Main inputs in parameter order (units) | Note and availability |
|---|---|---|---|
| `calc_from_rel_hum` | `MoistAir` / `MoistAir32` (fields below) | `t_dry_bulb` (degC / degF), `rel_hum` (1), `pressure` (Pa / psi) | All main properties from dry-bulb temperature, relative humidity and pressure. Available in all scalar modules. |
| `calc_from_t_dew_point` | `MoistAir` / `MoistAir32` (fields below) | `t_dry_bulb` (degC / degF), `t_dew_point` (degC / degF), `pressure` (Pa / psi) | All main properties from dry-bulb temperature, dew-point temperature and pressure. Available in all scalar modules. |
| `calc_from_t_wet_bulb` | `MoistAir` / `MoistAir32` (fields below) | `t_dry_bulb` (degC / degF), `t_wet_bulb` (degC / degF), `pressure` (Pa / psi) | All main properties from dry-bulb temperature, wet-bulb temperature and pressure. Available in all scalar modules. |
| `degree_of_saturation` | degree of saturation (1) | `t_dry_bulb` (degC / degF), `hum_ratio` (kg/kg / lb/lb), `pressure` (Pa / psi) | Degree of saturation: humidity ratio over the humidity ratio of saturated air at the same temperature and pressure. Available in all scalar modules. |
| `dry_air_density` | dry air density (kg/m³ / lb/ft³) | `t_dry_bulb` (degC / degF), `pressure` (Pa / psi) | Density of dry air from dry-bulb temperature and pressure. Available in all scalar modules. |
| `dry_air_enthalpy` | dry air enthalpy (J/kg / Btu/lb) | `t_dry_bulb` (degC / degF) | Enthalpy of dry air from dry-bulb temperature. Available in all scalar modules. |
| `dry_air_volume` | dry air volume (m³/kg / ft³/lb) | `t_dry_bulb` (degC / degF), `pressure` (Pa / psi) | Specific volume of dry air from dry-bulb temperature and pressure. Available in all scalar modules. |
| `hum_ratio_from_enthalpy_and_t_dry_bulb` | humidity ratio (kg/kg / lb/lb) | `enthalpy` (J/kg / Btu/lb), `t_dry_bulb` (degC / degF) | Humidity ratio from moist-air enthalpy and dry-bulb temperature. Available in all scalar modules. |
| `hum_ratio_from_rel_hum` | humidity ratio (kg/kg / lb/lb) | `t_dry_bulb` (degC / degF), `rel_hum` (1), `pressure` (Pa / psi) | Humidity ratio from dry-bulb temperature, relative humidity and pressure. Available in all scalar modules. |
| `hum_ratio_from_specific_hum` | humidity ratio (kg/kg / lb/lb) | `specific_hum` (kg/kg / lb/lb) | Humidity ratio from specific humidity. Available in all scalar modules. |
| `hum_ratio_from_t_dew_point` | humidity ratio (kg/kg / lb/lb) | `t_dew_point` (degC / degF), `pressure` (Pa / psi) | Humidity ratio from dew-point temperature and pressure. Available in all scalar modules. |
| `hum_ratio_from_t_wet_bulb` | humidity ratio (kg/kg / lb/lb) | `t_dry_bulb` (degC / degF), `t_wet_bulb` (degC / degF), `pressure` (Pa / psi) | Humidity ratio from dry-bulb and wet-bulb temperatures and pressure. Available in all scalar modules. |
| `hum_ratio_from_vap_pres` | humidity ratio (kg/kg / lb/lb) | `vap_pres` (Pa / psi), `pressure` (Pa / psi) | Humidity ratio from vapour pressure and total pressure. Available in all scalar modules. |
| `moist_air_density` | moist air density (kg/m³ / lb/ft³) | `t_dry_bulb` (degC / degF), `hum_ratio` (kg/kg / lb/lb), `pressure` (Pa / psi) | Density of moist air: mass of dry air plus water per volume. Available in all scalar modules. |
| `moist_air_enthalpy` | moist air enthalpy (J/kg / Btu/lb) | `t_dry_bulb` (degC / degF), `hum_ratio` (kg/kg / lb/lb) | Enthalpy of moist air per mass of dry air. Available in all scalar modules. |
| `moist_air_volume` | moist air volume (m³/kg / ft³/lb) | `t_dry_bulb` (degC / degF), `hum_ratio` (kg/kg / lb/lb), `pressure` (Pa / psi) | Specific volume of moist air per mass of dry air. Available in all scalar modules. |
| `rel_hum_from_hum_ratio` | relative humidity (1) | `t_dry_bulb` (degC / degF), `hum_ratio` (kg/kg / lb/lb), `pressure` (Pa / psi) | Relative humidity from dry-bulb temperature, humidity ratio and pressure. Available in all scalar modules. |
| `rel_hum_from_t_dew_point` | relative humidity (1) | `t_dry_bulb` (degC / degF), `t_dew_point` (degC / degF) | Relative humidity from dry-bulb and dew-point temperatures. Available in all scalar modules. |
| `rel_hum_from_t_wet_bulb` | relative humidity (1) | `t_dry_bulb` (degC / degF), `t_wet_bulb` (degC / degF), `pressure` (Pa / psi) | Relative humidity from dry-bulb and wet-bulb temperatures and pressure. Available in all scalar modules. |
| `rel_hum_from_vap_pres` | relative humidity (1) | `t_dry_bulb` (degC / degF), `vap_pres` (Pa / psi) | Relative humidity from dry-bulb temperature and vapour pressure. Available in all scalar modules. |
| `sat_air_enthalpy` | saturated-air enthalpy (J/kg / Btu/lb) | `t_dry_bulb` (degC / degF), `pressure` (Pa / psi) | Enthalpy of saturated air from dry-bulb temperature and pressure. Available in all scalar modules. |
| `sat_hum_ratio` | saturated humidity ratio (kg/kg / lb/lb) | `t_dry_bulb` (degC / degF), `pressure` (Pa / psi) | Humidity ratio of saturated air from dry-bulb temperature and pressure. Available in all scalar modules. |
| `sat_vap_pres` | saturation vapour pressure (Pa / psi) | `t_dry_bulb` (degC / degF) | Saturation vapour pressure of water over ice or liquid water, from dry-bulb temperature. Available in all scalar modules. |
| `sea_level_pressure` | sea level pressure (Pa / psi) | `station_pressure` (Pa / psi), `altitude` (m / ft), `t_dry_bulb` (degC / degF) | Sea-level pressure from station pressure, altitude and dry-bulb temperature. Available in all scalar modules. |
| `specific_hum_from_hum_ratio` | specific humidity (kg/kg / lb/lb) | `hum_ratio` (kg/kg / lb/lb) | Specific humidity (water per mass of moist air) from humidity ratio. Available in all scalar modules. |
| `standard_atm_pressure` | standard-atmosphere pressure (Pa / psi) | `altitude` (m / ft) | Pressure of the standard atmosphere at an altitude. Available in all scalar modules. |
| `standard_atm_temperature` | standard-atmosphere temperature (degC / degF) | `altitude` (m / ft) | Temperature of the standard atmosphere at an altitude. Available in all scalar modules. |
| `station_pressure` | station pressure (Pa / psi) | `sea_level_pressure` (Pa / psi), `altitude` (m / ft), `t_dry_bulb` (degC / degF) | Station pressure from sea-level pressure, altitude and dry-bulb temperature (inverse of `sea_level_pressure`). Available in all scalar modules. |
| `t_celsius_from_t_kelvin` | Celsius temperature (degC) | `t_kelvin` (K) | Convert a temperature from kelvin to degrees Celsius. Available in `si` / `si32`. |
| `t_dew_point_from_hum_ratio` | dew-point temperature (degC / degF) | `t_dry_bulb` (degC / degF), `hum_ratio` (kg/kg / lb/lb), `pressure` (Pa / psi) | Dew-point temperature from dry-bulb temperature, humidity ratio and pressure. Available in all scalar modules. |
| `t_dew_point_from_rel_hum` | dew-point temperature (degC / degF) | `t_dry_bulb` (degC / degF), `rel_hum` (1) | Dew-point temperature from dry-bulb temperature and relative humidity. Available in all scalar modules. |
| `t_dew_point_from_t_wet_bulb` | dew-point temperature (degC / degF) | `t_dry_bulb` (degC / degF), `t_wet_bulb` (degC / degF), `pressure` (Pa / psi) | Dew-point temperature from dry-bulb and wet-bulb temperatures and pressure. Available in all scalar modules. |
| `t_dew_point_from_vap_pres` | dew-point temperature (degC / degF) | `t_dry_bulb` (degC / degF), `vap_pres` (Pa / psi) | Dew-point temperature from vapour pressure, by bisection. Available in all scalar modules. |
| `t_dry_bulb_from_enthalpy_and_hum_ratio` | dry-bulb temperature (degC / degF) | `enthalpy` (J/kg / Btu/lb), `hum_ratio` (kg/kg / lb/lb) | Dry-bulb temperature from moist-air enthalpy and humidity ratio. Available in all scalar modules. |
| `t_dry_bulb_from_moist_air_volume_and_hum_ratio` | dry-bulb temperature (degC / degF) | `volume` (m³/kg / ft³/lb), `hum_ratio` (kg/kg / lb/lb), `pressure` (Pa / psi) | Dry-bulb temperature from moist-air specific volume, humidity ratio and pressure. Available in all scalar modules. |
| `t_fahrenheit_from_t_rankine` | Fahrenheit temperature (degF) | `t_rankine` (degR) | Convert a temperature from degrees Rankine to degrees Fahrenheit. Available in `ip` / `ip32`. |
| `t_kelvin_from_t_celsius` | kelvin temperature (K) | `t_celsius` (degC) | Convert a temperature from degrees Celsius to kelvin. Available in `si` / `si32`. |
| `t_rankine_from_t_fahrenheit` | Rankine temperature (degR) | `t_fahrenheit` (degF) | Convert a temperature from degrees Fahrenheit to degrees Rankine. Available in `ip` / `ip32`. |
| `t_wet_bulb_from_hum_ratio` | wet-bulb temperature (degC / degF) | `t_dry_bulb` (degC / degF), `hum_ratio` (kg/kg / lb/lb), `pressure` (Pa / psi) | Wet-bulb temperature from dry bulb, humidity ratio and pressure, by bisection. Available in all scalar modules. |
| `t_wet_bulb_from_rel_hum` | wet-bulb temperature (degC / degF) | `t_dry_bulb` (degC / degF), `rel_hum` (1), `pressure` (Pa / psi) | Wet-bulb temperature from dry-bulb temperature, relative humidity and pressure. Available in all scalar modules. |
| `t_wet_bulb_from_t_dew_point` | wet-bulb temperature (degC / degF) | `t_dry_bulb` (degC / degF), `t_dew_point` (degC / degF), `pressure` (Pa / psi) | Wet-bulb temperature from dry-bulb and dew-point temperatures and pressure. Available in all scalar modules. |
| `vap_pres_from_hum_ratio` | vapour pressure (Pa / psi) | `hum_ratio` (kg/kg / lb/lb), `pressure` (Pa / psi) | Vapour pressure from humidity ratio and total pressure. Available in all scalar modules. |
| `vap_pres_from_rel_hum` | vapour pressure (Pa / psi) | `t_dry_bulb` (degC / degF), `rel_hum` (1) | Partial pressure of water vapour from dry-bulb temperature and relative humidity. Available in all scalar modules. |
| `vap_pres_from_t_dew_point` | vapour pressure (Pa / psi) | `t_dew_point` (degC / degF) | Vapour pressure from dew-point temperature (the saturation pressure at the dew point). Available in all scalar modules. |
| `vapor_pressure_deficit` | vapor pressure deficit (Pa / psi) | `t_dry_bulb` (degC / degF), `hum_ratio` (kg/kg / lb/lb), `pressure` (Pa / psi) | Vapour pressure deficit: saturation pressure minus actual vapour pressure. Available in all scalar modules. |

`MoistAir` and `MoistAir32` contain these fields:

- `hum_ratio` (kg/kg / lb/lb)
- `t_wet_bulb` and `t_dew_point` (degC / degF)
- `rel_hum` (1)
- `vap_pres` (Pa / psi)
- `moist_air_enthalpy` (J/kg / Btu/lb)
- `moist_air_volume` (m³/kg / ft³/lb)
- `degree_of_saturation` (1)

## Batch functions and SIMD

The `batch` module calculates six functions over slices, with no allocation.
Select the units with `Units::Si` or `Units::Ip`.
Give input slices of `f64` and your own output slice of `Result<f64, Error>`.
The units are the same as for the scalar functions.
The results have the same bits as the scalar results.

| Batch function | Returns or writes (units) | Main inputs (units) | Note |
|---|---|---|---|
| `batch::batch_kernel` | Kernel name (`&'static str`, no units) | None | Reports the active lane kernel. |
| `batch::moist_air_enthalpy` | Enthalpy lanes (J/kg / Btu/lb) | Units, dry bulb (degC / degF), humidity ratio (kg/kg / lb/lb), output | Same scalar input rules. |
| `batch::t_dry_bulb_from_enthalpy_and_hum_ratio` | Dry-bulb lanes (degC / degF) | Units, enthalpy (J/kg / Btu/lb), humidity ratio (kg/kg / lb/lb), output | Inverts enthalpy per lane. |
| `batch::moist_air_volume` | Volume lanes (m³/kg / ft³/lb) | Units, dry bulb (degC / degF), humidity ratio (kg/kg / lb/lb), pressure (Pa / psi), output | Specific volume per dry-air mass. |
| `batch::moist_air_density` | Density lanes (kg/m³ / lb/ft³) | Units, dry bulb (degC / degF), humidity ratio (kg/kg / lb/lb), pressure (Pa / psi), output | Total moist-air mass per volume. |
| `batch::dry_air_density` | Density lanes (kg/m³ / lb/ft³) | Units, dry bulb (degC / degF), pressure (Pa / psi), output | Dry-air mass per volume. |
| `batch::hum_ratio_from_vap_pres` | Humidity-ratio lanes (kg/kg / lb/lb) | Units, vapour pressure (Pa / psi), total pressure (Pa / psi), output | Converts partial pressure per lane. |

Each batch function returns `Result<(), BatchError>` for the shape of the slices.
All slice lengths must be equal.
If they are not equal, the function returns `BatchError::LengthMismatch` and writes no output.
Each output element receives its own result or scalar `Error`.

The default build uses scalar kernels and forbids unsafe code.
To enable SIMD, run this command:

```sh
cargo add ricemath-psychro --features simd
```

Only the `simd` feature compiles the unsafe SIMD code.
At run time, x86-64 selects the x86-64-v3 AVX2 kernel when the processor supports it.
The aarch64 target uses NEON.
Other cases use the scalar kernel.
With `std`, `RICEMATH_PSYCHRO_BATCH_KERNEL=scalar` forces the scalar kernel.
See [the batch benchmarks and the steps to run them](docs/benchmarks.md).

## Errors

Scalar functions return `Result<f64, Error>` or `Result<f32, Error>`.
The state functions return `Result<MoistAir, Error>` or `Result<MoistAir32, Error>`.
`Error::kind()` identifies the failure.
`Error::input()` gives the name of the incorrect parameter.
`ErrorKind` is non-exhaustive, so add a wildcard arm to each `match`.

| Error kind | Trigger |
|---|---|
| `NonFinite` | A supplied input is NaN or infinite. |
| `OutOfRange` | An input violates its function's domain: for example relative humidity outside 0–1, negative humidity ratio or vapour pressure, or total pressure at or below zero. |
| `InconsistentInputs` | Individually valid inputs cannot form the required state, such as wet bulb above dry bulb or vapour pressure at or above total pressure. |
| `NoConvergence` | A capped temperature solver cannot meet its stopping condition. |

```rust
use ricemath_psychro::{ErrorKind, si};

let Err(error) = si::t_dew_point_from_rel_hum(25.0, 1.5) else {
    panic!("relative humidity above one must fail");
};
assert_eq!(error.kind(), ErrorKind::OutOfRange);
assert_eq!(error.input(), "rel_hum");
```

Read the [specifications](spec/psychro/) and the module rustdoc for the exact domains.
Saturation pressure needs a temperature from −100 to 200 degC (−148 to 392 degF).
The calls that depend on saturation pressure have the same limit.
Other temperature functions have their own rules.
A dew-point calculation can reject zero or very low humidity, although the humidity is in its range.
The cause is a dew point below the supported saturation-pressure range.
The crate rejects negative humidity ratios.
Applicable calculations raise nonnegative humidity ratios below `1e-7` to `1e-7`.
Specific humidity must be below 1.
The specs record these rules and the exceptions.

## Number types and `no_std`

The `f32` modules widen the inputs to `f64` and calculate in `f64`.
Then they round each successful output once to `f32`, unless a specification states an exception.
This last rounding can give infinity, subnormals or signed zero.
On a controller with only single-precision hardware, the `f64` calculation runs in software.

```rust
use ricemath_psychro::si32;

let air = si32::calc_from_rel_hum(25.0_f32, 0.5, 101_325.0)?;
assert!(air.t_dew_point <= air.t_wet_bulb);
Ok::<(), ricemath_psychro::Error>(())
```

All numerical functions are available in `no_std` through `core` and the pinned `libm`.
`Error` implements `Display` with and without `std`.
It implements `std::error::Error` only with the default `std` feature.
Your firmware must supply the entry point and the panic handler.
[tools/no-std-check](tools/no-std-check/) shows use without an allocator.

## Accuracy and validation

The [validation report](validation-report.json), dated 2026-11-29, records these results for the `f64` fixtures:

- 10,404 fixture rows, all passing, zero failures, 103 fixture files and 45 scalar functions.
- Route O: 4,492 rows from an independent 50-digit oracle of the same formulas.
- Route X: 4,486 rows from PsychroLib, a separate implementation.
- Routes I (884 inverse rows), L (38 limit rows) and U (354 SI/IP rows) check relationships with oracle expected values.
- Routes T (74 table rows) and M (76 CoolProp rows) compare reference data or another model, where available.

The counts for routes T and M are report rows. They do not show general coverage of the model.

Numerical accuracy is the agreement with the formulas.
Model accuracy is the agreement with reference data.
The oracle uses the same published coefficients, so it does not validate them.
See the [measured numerical errors](docs/accuracy-measured.md) and the [specs](spec/psychro/) for the limits of each function.

## Other languages

### Python

The repository of this crate also contains the Python package `pyrmathpsychro` over this crate.
Status: complete, not yet published.
See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains a binding over this crate for C.
Status: complete, not yet published.
See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a binding over this crate for WebAssembly and JavaScript.
Status: complete, published on npm.
Install it from npm with `npm install @ricemath/psychro`.
See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port for Go.
Status: complete, not yet published.
Install it with `go get ricemath.com/psychro@latest`.
The package page is https://pkg.go.dev/ricemath.com/psychro.

See [docs/go.md](docs/go.md).

## Citations and licence

[PROVENANCE.md](PROVENANCE.md) records the access to the sources.
Each [spec](spec/psychro/) records its locators and read state.
The states below are those that the author of the specs recorded. They do not claim new access to a source.

- PsychroLib 2.5.0 (MIT), `src/python/psychrolib/__init__.py`, the corresponding function and docstring at commit `3066345dc8cf91bf59134147cf917f982c1fce13`: `read: direct`, by the Claude agent session that wrote the specs, 2026-11-28. The provenance file lists the test files for the table checks.
- Meyer, D. and Thevenard, D. (2019), *PsychroLib: a library of psychrometric functions to calculate thermodynamic properties of air*, JOSS 4(33), 1137, Summary, DOI `10.21105/joss.01137`: `read: direct`, by the same session on 2026-11-28, as `paper/paper.md` at that commit.
See also: ASHRAE Handbook, Fundamentals (2017), ch. 1. Further reading only.
See also: ASHRAE Handbook, Fundamentals (2009), ch. 1. Further reading only.
See also: Oke, T. R., Boundary Layer Climates (1987). Further reading only.
See also: Hess, Introduction to Theoretical Meteorology (1959); Stull, Meteorology for Scientists and Engineers, 2nd edition (2000). Further reading only.

Licence: `MIT OR Apache-2.0`. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
