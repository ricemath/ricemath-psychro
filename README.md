# ricemath-psychro

Compute moist-air properties for engineering and science in Rust: dew point, wet bulb, humidity, enthalpy and pressure in SI and IP units, using the ASHRAE Handbook ideal-gas equations as cited by PsychroLib and bisection for temperature inversions.

## What you can compute

Browse the [how-to guide index and function map](docs/guide/index.md), or choose a task below.

- [Compute dew point from relative humidity](docs/guide/dew-point-from-relative-humidity.md), humidity ratio or vapour pressure.
- [Compute wet bulb from relative humidity](docs/guide/wet-bulb-from-relative-humidity.md), humidity ratio or dew point.
- [Convert humidity and vapour pressure](docs/guide/humidity-and-vapour-pressure.md), including specific humidity, saturation and vapour pressure deficit (VPD).
- [Compute moist-air enthalpy, density and volume](docs/guide/moist-air-enthalpy-density-volume.md), or recover dry-bulb temperature.
- [Compute a complete moist-air state](docs/guide/moist-air-state.md) from dry bulb, pressure and one humidity measurement.
- [Compute standard-atmosphere and station pressure](docs/guide/standard-atmosphere-and-station-pressure.md), including sea-level reduction.
- [Convert Celsius, kelvin, Fahrenheit and Rankine](docs/guide/temperature-conversions.md).

<!-- factory-progress:start -->
## Factory progress

Updated: 2026-12-02 13:30:10 UTC
Development branch: `dev-001`
Commits main..dev-001: 83
Commits to the 500 close: 417

| Done | Ready | Blocked | In work |
| ---: | ---: | ---: | ---: |
| 60 | 2 | 1 | 1 |

Last 10 merged tasks:
- None recorded.

In work now:
- `PSYCHRO-PYO3-1-PACKAGE-LOCK-GATE-AND-CALL`

Last cycle close: none recorded.
<!-- factory-progress:end -->

## Install and compute dew point from relative humidity

The package version is `0.1.0`; it has not been published. For a local checkout, use:

```toml
[dependencies]
ricemath-psychro = { path = "../ricemath-psychro" }
```

Replace the path with your checkout location. After the owner publishes the crate, the registry dependency line will be `ricemath-psychro = "0.1"`.
Rust 1.85 or later is required (see [Cargo.toml](Cargo.toml)). This quick start uses air at 25 degC, relative humidity 0.5 and pressure 101,325 Pa, as in the [crate example](src/lib.rs):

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

Each Rust block is run by [tests/doc_examples.rs](tests/doc_examples.rs). Scalar calls return a `Result`; use `?` inside a function returning `Result`.

## Find a function and its units

The inventory follows the public modules in [src/lib.rs](src/lib.rs): `si`, `ip`, `si32`, `ip32` and `batch`. There are no free functions directly at the crate root. Choose a module explicitly; there is no global unit setting.
`si` and `ip` take and return `f64`; `si32` and `ip32` use `f32` with the same names and unit availability.

Units in each pair below are SI / IP. `1` means dimensionless; relative humidity is a fraction, not percent. Humidity ratio is water mass / dry-air mass; specific humidity is water mass / moist-air mass. Enthalpy and specific volume use dry-air mass as their denominator. Density uses total moist-air mass except for `dry_air_density`.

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

The bundle states `MoistAir` and `MoistAir32` contain `hum_ratio` (kg/kg / lb/lb), `t_wet_bulb` and `t_dew_point` (degC / degF), `rel_hum` (1), `vap_pres` (Pa / psi), `moist_air_enthalpy` (J/kg / Btu/lb), `moist_air_volume` (m³/kg / ft³/lb) and `degree_of_saturation` (1).

The allocation-free `batch` module accepts `Units::Si` or `Units::Ip`, input slices of `f64`, and a caller-owned output slice of `Result<f64, Error>`. It returns `Result<(), BatchError>` for slice shape; numerical results and errors are written per lane. Units follow the scalar functions above.

| Batch function | Returns or writes (units) | Main inputs (units) | Note |
|---|---|---|---|
| `batch::batch_kernel` | Kernel name (`&'static str`, no units) | None | Reports the active lane kernel. |
| `batch::moist_air_enthalpy` | Enthalpy lanes (J/kg / Btu/lb) | Units, dry bulb (degC / degF), humidity ratio (kg/kg / lb/lb), output | Same scalar input rules. |
| `batch::t_dry_bulb_from_enthalpy_and_hum_ratio` | Dry-bulb lanes (degC / degF) | Units, enthalpy (J/kg / Btu/lb), humidity ratio (kg/kg / lb/lb), output | Inverts enthalpy per lane. |
| `batch::moist_air_volume` | Volume lanes (m³/kg / ft³/lb) | Units, dry bulb (degC / degF), humidity ratio (kg/kg / lb/lb), pressure (Pa / psi), output | Specific volume per dry-air mass. |
| `batch::moist_air_density` | Density lanes (kg/m³ / lb/ft³) | Units, dry bulb (degC / degF), humidity ratio (kg/kg / lb/lb), pressure (Pa / psi), output | Total moist-air mass per volume. |
| `batch::dry_air_density` | Density lanes (kg/m³ / lb/ft³) | Units, dry bulb (degC / degF), pressure (Pa / psi), output | Dry-air mass per volume. |
| `batch::hum_ratio_from_vap_pres` | Humidity-ratio lanes (kg/kg / lb/lb) | Units, vapour pressure (Pa / psi), total pressure (Pa / psi), output | Converts partial pressure per lane. |

## Handle errors and choose precision or no_std

Scalar functions return `Result<f64, Error>` or `Result<f32, Error>`; bundles return `Result<MoistAir, Error>` or `Result<MoistAir32, Error>`. `Error::kind()` identifies the failure and `Error::input()` names the responsible parameter. Match the non-exhaustive `ErrorKind` with a wildcard arm.

| Error kind | Trigger |
|---|---|
| `NonFinite` | A supplied input is NaN or infinite. |
| `OutOfRange` | An input violates its function's domain: for example relative humidity outside 0–1, negative humidity ratio or vapour pressure, or total pressure at or below zero. |
| `InconsistentInputs` | Individually valid inputs cannot form the required state, such as wet bulb above dry bulb or vapour pressure at or above total pressure. |
| `NoConvergence` | A capped temperature solver cannot meet its stopping condition. |

Read the individual [specifications](spec/psychro/) and module rustdoc for exact domains. Saturation pressure and its dependent calls require temperatures from −100 to 200 degC (−148 to 392 degF); other temperature functions have their own rules. A dew-point inversion can reject zero or very low humidity even inside the humidity input's stated range, because the dew point lies below the supported saturation-pressure range. Negative humidity ratios are rejected; applicable calculations raise nonnegative values below `1e-7` to that floor. Specific humidity must be below 1. These rules and the individual exceptions are recorded in the specs.

```rust
use ricemath_psychro::{ErrorKind, si};

let Err(error) = si::t_dew_point_from_rel_hum(25.0, 1.5) else {
    panic!("relative humidity above one must fail");
};
assert_eq!(error.kind(), ErrorKind::OutOfRange);
assert_eq!(error.input(), "rel_hum");
```

The `f32` modules widen inputs to `f64`, compute in `f64`, then round each successful output once to `f32`, unless a specification states an exception. Final rounding can produce infinity, subnormals or signed zero. The f64 computation still runs in software on controllers with only single-precision hardware.

```rust
use ricemath_psychro::si32;

let air = si32::calc_from_rel_hum(25.0_f32, 0.5, 101_325.0)?;
assert!(air.t_dew_point <= air.t_wet_bulb);
Ok::<(), ricemath_psychro::Error>(())
```

For allocation-free `no_std`, set `default-features = false` on the dependency. All numerical APIs remain available through `core` and the pinned `libm` backend. `Error` implements `Display` in both modes and `std::error::Error` with the default `std` feature. Firmware supplies its entry point and panic handler; [tools/no-std-check](tools/no-std-check/) demonstrates use without an allocator.

Batch slice lengths must agree. `BatchError::LengthMismatch` reports a shape error before any output is written; individual lane failures use the scalar `Error` type.

## Python

The `ricemath_psychro` package in `python/` binds the C library with ctypes using only
the Python standard library. Every function is available in its supported SI and IP
variants, with f64 and f32 results replayed bit for bit against the fixtures. This
package is not published; the user wheel remains `ricemath-thermo`. See the
[Python guide and checked example](docs/python.md).

## Assess accuracy and validation

- 10,404 fixture rows, all passing, zero failures, 103 fixture files and 45 scalar functions are recorded in the committed [validation report](validation-report.json), dated 2026-11-29.
- Route O has 4,492 rows from an independent 50-digit oracle of the same formulas; X has 4,486 rows from PsychroLib, a separate implementation.
- Routes I (884 inverse), L (38 limit) and U (354 SI/IP) check relationships; these rows use oracle expected values.
- Routes T (74 table) and M (76 CoolProp) compare reference data or another model where available; these counts describe the report's replayed rows, not general model coverage.
- Numerical accuracy measures agreement with formulas, while model accuracy measures agreement with reference data; the oracle shares the published coefficients and does not validate them.
- See [measured numerical errors](docs/accuracy-measured.md) and the [specs](spec/psychro/) for per-function bounds and exceptions; this report describes the f64 fixture replay.

## Batch API and SIMD

The `batch` module computes six functions over slices in SI or IP units, selected
with `Units`: `moist_air_enthalpy`, `t_dry_bulb_from_enthalpy_and_hum_ratio`,
`moist_air_volume`, `moist_air_density`, `dry_air_density` and
`hum_ratio_from_vap_pres`. Unequal slice lengths return `BatchError::LengthMismatch`.
Results have the same bits as the scalar functions.

The default build uses scalar kernels and forbids unsafe code. Enable SIMD with
`cargo add ricemath-psychro --features simd`; only this opt-in feature compiles the
unsafe SIMD code (x86-64-v3 AVX2 chosen at run time, aarch64 NEON, or scalar fallback).
`RICEMATH_PSYCHRO_BATCH_KERNEL=scalar` forces the scalar kernel with `std`.
See [measured batch benchmarks and rerun instructions](docs/benchmarks.md).

## Use other languages

- C: [capi/](capi/) provides static and shared libraries and a generated header; see [the C API guide](docs/c-api.md).
- JavaScript and TypeScript: [wasm/](wasm/) provides WebAssembly and an ES module with declarations; see [the WebAssembly guide](docs/wasm.md).

A pure Go port of all 45 functions is in `go/` (package `psychro`, standard library only, SI and IP, float64 and float32); see [docs/go.md](docs/go.md).

- Go: [go/](go/) contains the Go module and its public API.

## Check citations and licence

[PROVENANCE.md](PROVENANCE.md) records source access, and each [spec](spec/psychro/) records its locators and read state. The following states are the recorded states of the original spec author, not claims of new source access:

- PsychroLib 2.5.0 (MIT), `src/python/psychrolib/__init__.py`, the corresponding function and docstring at commit `3066345dc8cf91bf59134147cf917f982c1fce13`: `read: direct`, by the Claude agent session (PSY-1 author), 2026-11-28. The provenance file lists the test files used for table checks.
- Meyer, D. and Thevenard, D. (2019), *PsychroLib: a library of psychrometric functions to calculate thermodynamic properties of air*, JOSS 4(33), 1137, Summary, DOI `10.21105/joss.01137`: `read: direct`, by the same author on 2026-11-28, as `paper/paper.md` at that commit.
- ASHRAE Handbook, Fundamentals (2017), ch. 1: `read: via` PsychroLib at the file and commit above. Nobody here has read the handbook. For example, saturation pressure uses eqns 5 and 6, as cited by PsychroLib; see [the saturation-pressure spec](spec/psychro/sat_vap_pres.yaml).
- ASHRAE Handbook, Fundamentals (2009), ch. 1, eqn 12: `read: via` PsychroLib's `GetDegreeOfSaturation` docstring at the file and commit above; see [the degree-of-saturation spec](spec/psychro/degree_of_saturation.yaml).
- Oke (1987), eqn 2.13a: `read: via` PsychroLib's `GetVaporPressureDeficit` docstring at the file and commit above; see [the VPD spec](spec/psychro/vapor_pressure_deficit.yaml).
- Hess (1959), ch. 6.5, and Stull, *Meteorology for Scientists and Engineers*, 2nd edition, ch. 1: `read: via` PsychroLib's `GetSeaLevelPressure` docstring at the file and commit above; see [the sea-level-pressure spec](spec/psychro/sea_level_pressure.yaml).

Licence: `MIT OR Apache-2.0`, as declared in [Cargo.toml](Cargo.toml); see [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
