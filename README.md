# ricemath-psychro

**Languages:** [Rust](https://github.com/ricemath/ricemath-psychro/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-psychro/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-psychro/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-psychro/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-psychro/blob/main/docs/c-api.md) | [Ada](https://github.com/ricemath/ricemath-psychro/blob/main/docs/ada.md) | [Excel](https://github.com/ricemath/ricemath-psychro/blob/main/docs/excel.md) | [R](https://github.com/ricemath/ricemath-psychro/blob/main/r/README.md) | [COBOL](https://github.com/ricemath/ricemath-psychro/blob/main/cobol/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-psychro/blob/main/csharp/README.md) | [Perl](https://github.com/ricemath/ricemath-psychro/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-psychro/blob/main/java/README.md) | [Fortran](https://github.com/ricemath/ricemath-psychro/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-psychro/blob/main/docs/matlab.md) | [Kotlin](https://github.com/ricemath/ricemath-psychro/blob/main/kotlin/README.md) | [PHP](https://github.com/ricemath/ricemath-psychro/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-psychro/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-psychro/blob/main/vb/README.md)

Air always holds some water. `ricemath-psychro` is a library that does the sums about air and the water in it. These sums have the name psychrometrics. You give the library a few facts, such as the air temperature and the relative humidity. It gives you other facts, such as the temperature at which water starts to drop out of the air. People who design heating and cooling systems use it, and so do people who work on weather, greenhouses and drying rooms. For example, a room is at 25 degrees Celsius with 50 % relative humidity. Water starts to drop on any surface in that room that is colder than 13.9 degrees Celsius, so you know if a cold pipe will get wet. The page for Rust is [ricemath.com/psychro/rust.html](https://ricemath.com/psychro/rust.html).

This Rust crate has these main features:

- SI and IP units, with no global unit setting.
- `f64` and `f32` modules.
- `no_std` operation with no allocation.
- No unsafe code in the default build.
- Bit-identical results on every IEEE 754 platform for the same input bits (see [the conditions](https://github.com/ricemath/ricemath-psychro/blob/main/docs/spec-format.md#reproducible-output-bits)).
- Two dependencies: pinned `libm` for elementary math functions, and `ricemath-core` for
  measured values, uncertainty calculations, and batch statistics.

## Words to know

- **Dry-bulb temperature**: the air temperature that an ordinary thermometer shows.
- **Wet-bulb temperature**: the temperature that a thermometer shows when a wet cloth covers its tip. Water that dries off the cloth cools it. Dry air gives a lower wet-bulb temperature.
- **Dew point**: the temperature at which air is full of water. Below this temperature, water drops out of the air as dew or fog.
- **Relative humidity**: how much water the air holds, compared with the most it can hold at that temperature. The library gives it as a fraction: 0.5 means 50 %.
- **Humidity ratio**: the mass of water in the air, for each unit of mass of dry air. The unit is kg of water per kg of dry air.
- **Specific humidity**: the mass of water in the air, for each unit of mass of moist air (dry air and water together).
- **Vapour pressure**: the part of the air pressure that the water vapour makes.
- **Saturation**: the state of air that holds all the water it can hold. Relative humidity is then 1.
- **Enthalpy**: the heat content of the air. The library gives it for each kg of dry air.
- **Degree of saturation**: the humidity ratio of the air, divided by the humidity ratio of full air at the same temperature and pressure.
- **Station pressure**: the pressure that a barometer shows at its own height.
- **Sea-level pressure**: the station pressure, changed to what it would be at sea level. Weather reports use it.
- **Standard atmosphere**: a fixed model of air pressure and temperature at each height above sea level.
- **SI and IP units**: SI units are degrees Celsius, pascals, kilograms and metres. IP units are degrees Fahrenheit, pounds per square inch, pounds and feet. Each function exists in both unit systems.
- **Moist-air state**: all the main properties of one sample of air. The library collects them in a `MoistAir` value.
- **Error**: the answer of a function when it cannot give a result. It has a kind and the name of the bad input. No function stops the program.
- **NaN**: "not a number". It is a value that a computer gives for a sum that has no answer.
- **Bisection**: a search method. It halves an interval again and again until it finds the answer.

## Install

Worked examples from daily psychrometric work: [Worked examples](docs/pages/examples.md).

Run this command in your project:

```sh
cargo add ricemath-psychro
```

As an alternative, add this line below `[dependencies]` in your `Cargo.toml`:

```toml
ricemath-psychro = "0.1"
```

- Rust versions: the crate needs Rust 1.85 or later.
- Platforms: the crate runs on every Rust target that has `std`. [The platforms page](https://github.com/ricemath/ricemath-psychro/blob/main/docs/platforms.md) lists the nine targets that the project tests.
- `no_std`: set `default-features = false` on the dependency.
- Releases: `0.1.0`, `0.1.1` and `0.1.2` are on crates.io. The first two are from 2026-12-08.

Import the module for your units in your code:

```rust
use ricemath_psychro::si;
```

The public modules are `si`, `ip`, `si32`, `ip32` and `batch`. The crate root has no free functions.

Other languages use the same library:

- Python: `pip install pyrmathpsychro`. See [the Python page](https://github.com/ricemath/ricemath-psychro/blob/main/python/README.md).
- JavaScript and TypeScript: `npm install @ricemath/psychro`. See [the JavaScript page](https://github.com/ricemath/ricemath-psychro/blob/main/wasm/js/README.md).
- Go: `go get ricemath.com/psychro@v0.1.2`. To build from a checkout, run `go test -race ./...` in the `go/` folder. See [the Go page](https://github.com/ricemath/ricemath-psychro/blob/main/docs/go.md).
- Ada: not in the Alire index yet. To build from a checkout, run `gprbuild -P ada/ricemath_psychro.gpr` in the repository. See [the Ada page](https://github.com/ricemath/ricemath-psychro/blob/main/docs/ada.md).
- C: in this repository only, in no package registry. To build from a checkout, run `cargo build --release -p ricemath-psychro-capi`. See [the C page](https://github.com/ricemath/ricemath-psychro/blob/main/docs/c-api.md).
- Excel: [Excel add-in](docs/excel.md). It is in this repository only, and nothing is published.
- [Excel XLL](docs/excel-xll.md)
- MATLAB and Octave: read [docs/matlab.md](docs/matlab.md) to build the functions and the Octave package from this repository.
- Perl: `cpanm Math::RiceMath::Psychro@0.1.2`. If the registry does not have this version, build it from the source: read [docs/perl.md](docs/perl.md).

## Quick start

This program gets a result. It uses air at 25 degC and relative humidity 0.5 (a fraction, not a percentage).

```rust
fn main() -> Result<(), ricemath_psychro::Error> {
    use ricemath_psychro::si;

    let dew_point = si::t_dew_point_from_rel_hum(25.0, 0.5)?;
    println!("dew point: {dew_point} degC");
    Ok(())
}
```

Printed result:

```text
dew point: 13.86397326950961 degC
```

This program shows an error. Relative humidity 1.5 is above the limit of 1.

```rust
fn main() {
    use ricemath_psychro::si;

    let Err(error) = si::t_dew_point_from_rel_hum(25.0, 1.5) else {
        panic!("relative humidity above one must fail");
    };
    println!("{:?} {}", error.kind(), error.input());
}
```

Printed result:

```text
OutOfRange rel_hum
```

Scalar calls return a `Result`. Use `?` inside a function that returns `Result`.
[tests/doc_examples.rs](https://github.com/ricemath/ricemath-psychro/blob/main/tests/doc_examples.rs) runs each Rust example on this page.

## Functions

Select the module for your units.
The `si` and `ip` modules take and return `f64`.
The `si32` and `ip32` modules use `f32`, with the same function names and units.
Each section below documents the `f64` and the `f32` form together.
Limits are written in SI units. The IP limits are the same range in IP units (for example the saturation limit is -148 to 392 degF).

Each pair of units in the index is SI / IP.
`1` means dimensionless.
Relative humidity is a fraction, not a percentage.
Humidity ratio is water mass / dry-air mass.
Specific humidity is water mass / moist-air mass.
Enthalpy and specific volume are per dry-air mass.
Density uses the total moist-air mass, but `dry_air_density` uses dry air.

For tasks, see [the how-to guide index and function map](https://github.com/ricemath/ricemath-psychro/blob/main/docs/guide/index.md):

- [Calculate dew point from relative humidity](https://github.com/ricemath/ricemath-psychro/blob/main/docs/guide/dew-point-from-relative-humidity.md), humidity ratio or vapour pressure.
- [Calculate wet bulb from relative humidity](https://github.com/ricemath/ricemath-psychro/blob/main/docs/guide/wet-bulb-from-relative-humidity.md), humidity ratio or dew point.
- [Convert humidity and vapour pressure](https://github.com/ricemath/ricemath-psychro/blob/main/docs/guide/humidity-and-vapour-pressure.md), including specific humidity, saturation and vapour pressure deficit (VPD).
- [Calculate moist-air enthalpy, density and volume](https://github.com/ricemath/ricemath-psychro/blob/main/docs/guide/moist-air-enthalpy-density-volume.md), or calculate dry-bulb temperature.
- [Calculate a complete moist-air state](https://github.com/ricemath/ricemath-psychro/blob/main/docs/guide/moist-air-state.md) from dry bulb, pressure and one humidity measurement.
- [Calculate standard-atmosphere and station pressure](https://github.com/ricemath/ricemath-psychro/blob/main/docs/guide/standard-atmosphere-and-station-pressure.md), including sea-level reduction.
- [Convert Celsius, kelvin, Fahrenheit and Rankine](https://github.com/ricemath/ricemath-psychro/blob/main/docs/guide/temperature-conversions.md).

### Index

- [`calc_from_rel_hum`](#calc_from_rel_hum): returns `MoistAir` / `MoistAir32` (fields below); inputs `t_dry_bulb` (degC / degF), `rel_hum` (1), `pressure` (Pa / psi). All main properties from dry-bulb temperature, relative humidity and pressure. Available in all scalar modules.
- [`calc_from_t_dew_point`](#calc_from_t_dew_point): returns `MoistAir` / `MoistAir32` (fields below); inputs `t_dry_bulb` (degC / degF), `t_dew_point` (degC / degF), `pressure` (Pa / psi). All main properties from dry-bulb temperature, dew-point temperature and pressure. Available in all scalar modules.
- [`calc_from_t_wet_bulb`](#calc_from_t_wet_bulb): returns `MoistAir` / `MoistAir32` (fields below); inputs `t_dry_bulb` (degC / degF), `t_wet_bulb` (degC / degF), `pressure` (Pa / psi). All main properties from dry-bulb temperature, wet-bulb temperature and pressure. Available in all scalar modules.
- [`degree_of_saturation`](#degree_of_saturation): returns degree of saturation (1); inputs `t_dry_bulb` (degC / degF), `hum_ratio` (kg/kg / lb/lb), `pressure` (Pa / psi). Degree of saturation: humidity ratio over the humidity ratio of saturated air at the same temperature and pressure. Available in all scalar modules.
- [`dry_air_density`](#dry_air_density): returns dry air density (kg/m³ / lb/ft³); inputs `t_dry_bulb` (degC / degF), `pressure` (Pa / psi). Density of dry air from dry-bulb temperature and pressure. Available in all scalar modules.
- [`dry_air_enthalpy`](#dry_air_enthalpy): returns dry air enthalpy (J/kg / Btu/lb); inputs `t_dry_bulb` (degC / degF). Enthalpy of dry air from dry-bulb temperature. Available in all scalar modules.
- [`dry_air_volume`](#dry_air_volume): returns dry air volume (m³/kg / ft³/lb); inputs `t_dry_bulb` (degC / degF), `pressure` (Pa / psi). Specific volume of dry air from dry-bulb temperature and pressure. Available in all scalar modules.
- [`hum_ratio_from_enthalpy_and_t_dry_bulb`](#hum_ratio_from_enthalpy_and_t_dry_bulb): returns humidity ratio (kg/kg / lb/lb); inputs `enthalpy` (J/kg / Btu/lb), `t_dry_bulb` (degC / degF). Humidity ratio from moist-air enthalpy and dry-bulb temperature. Available in all scalar modules.
- [`hum_ratio_from_rel_hum`](#hum_ratio_from_rel_hum): returns humidity ratio (kg/kg / lb/lb); inputs `t_dry_bulb` (degC / degF), `rel_hum` (1), `pressure` (Pa / psi). Humidity ratio from dry-bulb temperature, relative humidity and pressure. Available in all scalar modules.
- [`hum_ratio_from_specific_hum`](#hum_ratio_from_specific_hum): returns humidity ratio (kg/kg / lb/lb); inputs `specific_hum` (kg/kg / lb/lb). Humidity ratio from specific humidity. Available in all scalar modules.
- [`hum_ratio_from_t_dew_point`](#hum_ratio_from_t_dew_point): returns humidity ratio (kg/kg / lb/lb); inputs `t_dew_point` (degC / degF), `pressure` (Pa / psi). Humidity ratio from dew-point temperature and pressure. Available in all scalar modules.
- [`hum_ratio_from_t_wet_bulb`](#hum_ratio_from_t_wet_bulb): returns humidity ratio (kg/kg / lb/lb); inputs `t_dry_bulb` (degC / degF), `t_wet_bulb` (degC / degF), `pressure` (Pa / psi). Humidity ratio from dry-bulb and wet-bulb temperatures and pressure. Available in all scalar modules.
- [`hum_ratio_from_vap_pres`](#hum_ratio_from_vap_pres): returns humidity ratio (kg/kg / lb/lb); inputs `vap_pres` (Pa / psi), `pressure` (Pa / psi). Humidity ratio from vapour pressure and total pressure. Available in all scalar modules.
- [`moist_air_density`](#moist_air_density): returns moist air density (kg/m³ / lb/ft³); inputs `t_dry_bulb` (degC / degF), `hum_ratio` (kg/kg / lb/lb), `pressure` (Pa / psi). Density of moist air: mass of dry air plus water per volume. Available in all scalar modules.
- [`moist_air_enthalpy`](#moist_air_enthalpy): returns moist air enthalpy (J/kg / Btu/lb); inputs `t_dry_bulb` (degC / degF), `hum_ratio` (kg/kg / lb/lb). Enthalpy of moist air per mass of dry air. Available in all scalar modules.
- [`moist_air_volume`](#moist_air_volume): returns moist air volume (m³/kg / ft³/lb); inputs `t_dry_bulb` (degC / degF), `hum_ratio` (kg/kg / lb/lb), `pressure` (Pa / psi). Specific volume of moist air per mass of dry air. Available in all scalar modules.
- [`rel_hum_from_hum_ratio`](#rel_hum_from_hum_ratio): returns relative humidity (1); inputs `t_dry_bulb` (degC / degF), `hum_ratio` (kg/kg / lb/lb), `pressure` (Pa / psi). Relative humidity from dry-bulb temperature, humidity ratio and pressure. Available in all scalar modules.
- [`rel_hum_from_t_dew_point`](#rel_hum_from_t_dew_point): returns relative humidity (1); inputs `t_dry_bulb` (degC / degF), `t_dew_point` (degC / degF). Relative humidity from dry-bulb and dew-point temperatures. Available in all scalar modules.
- [`rel_hum_from_t_wet_bulb`](#rel_hum_from_t_wet_bulb): returns relative humidity (1); inputs `t_dry_bulb` (degC / degF), `t_wet_bulb` (degC / degF), `pressure` (Pa / psi). Relative humidity from dry-bulb and wet-bulb temperatures and pressure. Available in all scalar modules.
- [`rel_hum_from_vap_pres`](#rel_hum_from_vap_pres): returns relative humidity (1); inputs `t_dry_bulb` (degC / degF), `vap_pres` (Pa / psi). Relative humidity from dry-bulb temperature and vapour pressure. Available in all scalar modules.
- [`sat_air_enthalpy`](#sat_air_enthalpy): returns saturated-air enthalpy (J/kg / Btu/lb); inputs `t_dry_bulb` (degC / degF), `pressure` (Pa / psi). Enthalpy of saturated air from dry-bulb temperature and pressure. Available in all scalar modules.
- [`sat_hum_ratio`](#sat_hum_ratio): returns saturated humidity ratio (kg/kg / lb/lb); inputs `t_dry_bulb` (degC / degF), `pressure` (Pa / psi). Humidity ratio of saturated air from dry-bulb temperature and pressure. Available in all scalar modules.
- [`sat_vap_pres`](#sat_vap_pres): returns saturation vapour pressure (Pa / psi); inputs `t_dry_bulb` (degC / degF). Saturation vapour pressure of water over ice or liquid water, from dry-bulb temperature. Available in all scalar modules.
- [`sea_level_pressure`](#sea_level_pressure): returns sea level pressure (Pa / psi); inputs `station_pressure` (Pa / psi), `altitude` (m / ft), `t_dry_bulb` (degC / degF). Sea-level pressure from station pressure, altitude and dry-bulb temperature. Available in all scalar modules.
- [`specific_hum_from_hum_ratio`](#specific_hum_from_hum_ratio): returns specific humidity (kg/kg / lb/lb); inputs `hum_ratio` (kg/kg / lb/lb). Specific humidity (water per mass of moist air) from humidity ratio. Available in all scalar modules.
- [`standard_atm_pressure`](#standard_atm_pressure): returns standard-atmosphere pressure (Pa / psi); inputs `altitude` (m / ft). Pressure of the standard atmosphere at an altitude. Available in all scalar modules.
- [`standard_atm_temperature`](#standard_atm_temperature): returns standard-atmosphere temperature (degC / degF); inputs `altitude` (m / ft). Temperature of the standard atmosphere at an altitude. Available in all scalar modules.
- [`station_pressure`](#station_pressure): returns station pressure (Pa / psi); inputs `sea_level_pressure` (Pa / psi), `altitude` (m / ft), `t_dry_bulb` (degC / degF). Station pressure from sea-level pressure, altitude and dry-bulb temperature (inverse of `sea_level_pressure`). Available in all scalar modules.
- [`t_celsius_from_t_kelvin`](#t_celsius_from_t_kelvin): returns Celsius temperature (degC); inputs `t_kelvin` (K). Convert a temperature from kelvin to degrees Celsius. Available in `si` / `si32`.
- [`t_dew_point_from_hum_ratio`](#t_dew_point_from_hum_ratio): returns dew-point temperature (degC / degF); inputs `t_dry_bulb` (degC / degF), `hum_ratio` (kg/kg / lb/lb), `pressure` (Pa / psi). Dew-point temperature from dry-bulb temperature, humidity ratio and pressure. Available in all scalar modules.
- [`t_dew_point_from_rel_hum`](#t_dew_point_from_rel_hum): returns dew-point temperature (degC / degF); inputs `t_dry_bulb` (degC / degF), `rel_hum` (1). Dew-point temperature from dry-bulb temperature and relative humidity. Available in all scalar modules.
- [`t_dew_point_from_t_wet_bulb`](#t_dew_point_from_t_wet_bulb): returns dew-point temperature (degC / degF); inputs `t_dry_bulb` (degC / degF), `t_wet_bulb` (degC / degF), `pressure` (Pa / psi). Dew-point temperature from dry-bulb and wet-bulb temperatures and pressure. Available in all scalar modules.
- [`t_dew_point_from_vap_pres`](#t_dew_point_from_vap_pres): returns dew-point temperature (degC / degF); inputs `t_dry_bulb` (degC / degF), `vap_pres` (Pa / psi). Dew-point temperature from vapour pressure, by bisection. Available in all scalar modules.
- [`t_dry_bulb_from_enthalpy_and_hum_ratio`](#t_dry_bulb_from_enthalpy_and_hum_ratio): returns dry-bulb temperature (degC / degF); inputs `enthalpy` (J/kg / Btu/lb), `hum_ratio` (kg/kg / lb/lb). Dry-bulb temperature from moist-air enthalpy and humidity ratio. Available in all scalar modules.
- [`t_dry_bulb_from_moist_air_volume_and_hum_ratio`](#t_dry_bulb_from_moist_air_volume_and_hum_ratio): returns dry-bulb temperature (degC / degF); inputs `volume` (m³/kg / ft³/lb), `hum_ratio` (kg/kg / lb/lb), `pressure` (Pa / psi). Dry-bulb temperature from moist-air specific volume, humidity ratio and pressure. Available in all scalar modules.
- [`t_fahrenheit_from_t_rankine`](#t_fahrenheit_from_t_rankine): returns Fahrenheit temperature (degF); inputs `t_rankine` (degR). Convert a temperature from degrees Rankine to degrees Fahrenheit. Available in `ip` / `ip32`.
- [`t_kelvin_from_t_celsius`](#t_kelvin_from_t_celsius): returns kelvin temperature (K); inputs `t_celsius` (degC). Convert a temperature from degrees Celsius to kelvin. Available in `si` / `si32`.
- [`t_rankine_from_t_fahrenheit`](#t_rankine_from_t_fahrenheit): returns Rankine temperature (degR); inputs `t_fahrenheit` (degF). Convert a temperature from degrees Fahrenheit to degrees Rankine. Available in `ip` / `ip32`.
- [`t_wet_bulb_from_hum_ratio`](#t_wet_bulb_from_hum_ratio): returns wet-bulb temperature (degC / degF); inputs `t_dry_bulb` (degC / degF), `hum_ratio` (kg/kg / lb/lb), `pressure` (Pa / psi). Wet-bulb temperature from dry bulb, humidity ratio and pressure, by bisection. Available in all scalar modules.
- [`t_wet_bulb_from_rel_hum`](#t_wet_bulb_from_rel_hum): returns wet-bulb temperature (degC / degF); inputs `t_dry_bulb` (degC / degF), `rel_hum` (1), `pressure` (Pa / psi). Wet-bulb temperature from dry-bulb temperature, relative humidity and pressure. Available in all scalar modules.
- [`t_wet_bulb_from_t_dew_point`](#t_wet_bulb_from_t_dew_point): returns wet-bulb temperature (degC / degF); inputs `t_dry_bulb` (degC / degF), `t_dew_point` (degC / degF), `pressure` (Pa / psi). Wet-bulb temperature from dry-bulb and dew-point temperatures and pressure. Available in all scalar modules.
- [`vap_pres_from_hum_ratio`](#vap_pres_from_hum_ratio): returns vapour pressure (Pa / psi); inputs `hum_ratio` (kg/kg / lb/lb), `pressure` (Pa / psi). Vapour pressure from humidity ratio and total pressure. Available in all scalar modules.
- [`vap_pres_from_rel_hum`](#vap_pres_from_rel_hum): returns vapour pressure (Pa / psi); inputs `t_dry_bulb` (degC / degF), `rel_hum` (1). Partial pressure of water vapour from dry-bulb temperature and relative humidity. Available in all scalar modules.
- [`vap_pres_from_t_dew_point`](#vap_pres_from_t_dew_point): returns vapour pressure (Pa / psi); inputs `t_dew_point` (degC / degF). Vapour pressure from dew-point temperature (the saturation pressure at the dew point). Available in all scalar modules.
- [`vapor_pressure_deficit`](#vapor_pressure_deficit): returns vapor pressure deficit (Pa / psi); inputs `t_dry_bulb` (degC / degF), `hum_ratio` (kg/kg / lb/lb), `pressure` (Pa / psi). Vapour pressure deficit: saturation pressure minus actual vapour pressure. Available in all scalar modules.

### `t_kelvin_from_t_celsius`

**In plain words:** Changes a temperature from degrees Celsius to kelvin. Use it when a formula needs absolute temperature.

- **Call:**

  ```rust
  // Module `si`, `f64`. The `si32` module has `f32` types
  // (and `MoistAir32`).
  pub fn t_kelvin_from_t_celsius(t_celsius: f64) -> Result<f64, Error>
  ```

  Modules: `si` (`f64`) and `si32` (`f32`).

- **Inputs:**

  - `t_celsius` (`f64` (`f32` in `si32`), unit degC): temperature in degrees Celsius. Limits: no limit in the code; the tests cover -100 to 200.

- **Result:** `Result<f64, Error>`. Temperature in kelvin, in K.

- **Errors:**

  - `ErrorKind::NonFinite`: An input is NaN (not a number) or infinite. **Correct:** Give a finite number.

- **Example:**

  ```rust
  use ricemath_psychro::si;

  let value = si::t_kelvin_from_t_celsius(25.0)?;
  println!("{value}");
  ```

  Printed result:

  ```text
  298.15
  ```

- **Method:** It adds 273.15 to the input.

### `t_celsius_from_t_kelvin`

**In plain words:** Changes a temperature from kelvin to degrees Celsius. Use it to show an absolute temperature in a common scale.

- **Call:**

  ```rust
  // Module `si`, `f64`. The `si32` module has `f32` types
  // (and `MoistAir32`).
  pub fn t_celsius_from_t_kelvin(t_kelvin: f64) -> Result<f64, Error>
  ```

  Modules: `si` (`f64`) and `si32` (`f32`).

- **Inputs:**

  - `t_kelvin` (`f64` (`f32` in `si32`), unit K): temperature in kelvin. Limits: no limit in the code; the tests cover 173.15 to 473.15.

- **Result:** `Result<f64, Error>`. Temperature in degrees Celsius, in degC.

- **Errors:**

  - `ErrorKind::NonFinite`: An input is NaN (not a number) or infinite. **Correct:** Give a finite number.

- **Example:**

  ```rust
  use ricemath_psychro::si;

  let value = si::t_celsius_from_t_kelvin(298.15)?;
  println!("{value}");
  ```

  Printed result:

  ```text
  25
  ```

- **Method:** It subtracts 273.15 from the input.

### `t_rankine_from_t_fahrenheit`

**In plain words:** Changes a temperature from degrees Fahrenheit to degrees Rankine. Use it for work in inch-pound (IP) units.

- **Call:**

  ```rust
  // Module `ip`, `f64`. The `ip32` module has `f32` types
  // (and `MoistAir32`).
  pub fn t_rankine_from_t_fahrenheit(
      t_fahrenheit: f64,
  ) -> Result<f64, Error>
  ```

  Modules: `ip` (`f64`) and `ip32` (`f32`).

- **Inputs:**

  - `t_fahrenheit` (`f64` (`f32` in `ip32`), unit degF): temperature in degrees Fahrenheit. Limits: no limit in the code; the tests cover -148 to 392.

- **Result:** `Result<f64, Error>`. Temperature in degrees Rankine, in degR.

- **Errors:**

  - `ErrorKind::NonFinite`: An input is NaN (not a number) or infinite. **Correct:** Give a finite number.
  - `ErrorKind::OutOfRange`: The shift gives a result that is not finite. **Correct:** Give a value inside the limits in the Inputs table.

- **Example:**

  ```rust
  use ricemath_psychro::ip;

  let value = ip::t_rankine_from_t_fahrenheit(77.0)?;
  println!("{value}");
  ```

  Printed result:

  ```text
  536.6700000000001
  ```

- **Method:** It adds 459.67 to the input.

### `t_fahrenheit_from_t_rankine`

**In plain words:** Changes a temperature from degrees Rankine to degrees Fahrenheit. Use it to show an absolute IP temperature in a common scale.

- **Call:**

  ```rust
  // Module `ip`, `f64`. The `ip32` module has `f32` types
  // (and `MoistAir32`).
  pub fn t_fahrenheit_from_t_rankine(
      t_rankine: f64,
  ) -> Result<f64, Error>
  ```

  Modules: `ip` (`f64`) and `ip32` (`f32`).

- **Inputs:**

  - `t_rankine` (`f64` (`f32` in `ip32`), unit degR): temperature in degrees Rankine. Limits: no limit in the code; the tests cover 311.67 to 851.67.

- **Result:** `Result<f64, Error>`. Temperature in degrees Fahrenheit, in degF.

- **Errors:**

  - `ErrorKind::NonFinite`: An input is NaN (not a number) or infinite. **Correct:** Give a finite number.
  - `ErrorKind::OutOfRange`: The shift gives a result that is not finite. **Correct:** Give a value inside the limits in the Inputs table.

- **Example:**

  ```rust
  use ricemath_psychro::ip;

  let value = ip::t_fahrenheit_from_t_rankine(536.67)?;
  println!("{value}");
  ```

  Printed result:

  ```text
  76.99999999999994
  ```

- **Method:** It subtracts 459.67 from the input.

### `sat_vap_pres`

**In plain words:** Tells you the most water vapour that air can hold at a given temperature, written as a pressure. Use it as the base of most humidity work.

- **Call:**

  ```rust
  // Module `si`, `f64`. The `si32` module has `f32` types
  // (and `MoistAir32`).
  pub fn sat_vap_pres(t_dry_bulb: f64) -> Result<f64, Error>
  ```

  Modules: `si` and `ip` (`f64`), `si32` and `ip32` (`f32`).

- **Inputs:**

  - `t_dry_bulb` (`f64` (`f32` in `si32`), unit degC (SI); degF (IP)): dry-bulb temperature (the air temperature that an ordinary thermometer shows). Limits: -100 to 200.

- **Result:** `Result<f64, Error>`. Saturation vapour pressure, in Pa.

- **Errors:**

  - `ErrorKind::NonFinite`: An input is NaN (not a number) or infinite. **Correct:** Give a finite number.
  - `ErrorKind::OutOfRange`: `t_dry_bulb` is outside -100 to 200. **Correct:** Give a value inside the limits in the Inputs table.

- **Example:**

  ```rust
  use ricemath_psychro::si;

  let value = si::sat_vap_pres(25.0)?;
  println!("{value}");
  ```

  Printed result:

  ```text
  3169.2164701436163
  ```

- **Method:** It evaluates the published saturation-pressure formulas, one for ice and one for liquid water.

### `vap_pres_from_rel_hum`

**In plain words:** Tells you how much water vapour the air holds, as a pressure, when you know the temperature and the relative humidity. Use it when a sensor gives relative humidity.

- **Call:**

  ```rust
  // Module `si`, `f64`. The `si32` module has `f32` types
  // (and `MoistAir32`).
  pub fn vap_pres_from_rel_hum(
      t_dry_bulb: f64,
      rel_hum: f64,
  ) -> Result<f64, Error>
  ```

  Modules: `si` and `ip` (`f64`), `si32` and `ip32` (`f32`).

- **Inputs:**

  - `t_dry_bulb` (`f64` (`f32` in `si32`), unit degC (SI); degF (IP)): dry-bulb temperature (the air temperature that an ordinary thermometer shows). Limits: -100 to 200.
  - `rel_hum` (`f64` (`f32` in `si32`), unit 1): relative humidity, as a fraction (0.5 means 50 %). Limits: 0 to 1.

- **Result:** `Result<f64, Error>`. Vapour pressure, in Pa.

- **Errors:**

  - `ErrorKind::NonFinite`: An input is NaN (not a number) or infinite. **Correct:** Give a finite number.
  - `ErrorKind::OutOfRange`: `t_dry_bulb` or `rel_hum` is outside its range. A common cause is 50 for 50 %. Pass 0.5. **Correct:** Give a value inside the limits in the Inputs table.

- **Example:**

  ```rust
  use ricemath_psychro::si;

  let value = si::vap_pres_from_rel_hum(25.0, 0.5)?;
  println!("{value}");
  ```

  Printed result:

  ```text
  1584.6082350718082
  ```

- **Method:** It multiplies the saturation pressure by the relative humidity.

### `rel_hum_from_vap_pres`

**In plain words:** Tells you how full of water the air is, as a fraction, when you know the vapour pressure. Use it to show a humidity that people know.

- **Call:**

  ```rust
  // Module `si`, `f64`. The `si32` module has `f32` types
  // (and `MoistAir32`).
  pub fn rel_hum_from_vap_pres(
      t_dry_bulb: f64,
      vap_pres: f64,
  ) -> Result<f64, Error>
  ```

  Modules: `si` and `ip` (`f64`), `si32` and `ip32` (`f32`).

- **Inputs:**

  - `t_dry_bulb` (`f64` (`f32` in `si32`), unit degC (SI); degF (IP)): dry-bulb temperature (the air temperature that an ordinary thermometer shows). Limits: -100 to 200.
  - `vap_pres` (`f64` (`f32` in `si32`), unit Pa (SI); psi (IP)): partial pressure of the water vapour in the air. Limits: 0 or more.

- **Result:** `Result<f64, Error>`. Relative humidity, as a fraction, in 1.

- **Errors:**

  - `ErrorKind::NonFinite`: An input is NaN (not a number) or infinite. **Correct:** Give a finite number.
  - `ErrorKind::OutOfRange`: `vap_pres` is negative, `t_dry_bulb` is outside -100 to 200, or the result overflows. **Correct:** Give a value inside the limits in the Inputs table.

- **Example:**

  ```rust
  use ricemath_psychro::si;

  let value = si::rel_hum_from_vap_pres(25.0, 2_000.0)?;
  println!("{value}");
  ```

  Printed result:

  ```text
  0.6310708084605429
  ```

- **Method:** It divides the vapour pressure by the saturation pressure.

### `vap_pres_from_t_dew_point`

**In plain words:** Tells you how much water vapour the air holds when you know its dew point. Use it when a dew-point sensor is your source.

- **Call:**

  ```rust
  // Module `si`, `f64`. The `si32` module has `f32` types
  // (and `MoistAir32`).
  pub fn vap_pres_from_t_dew_point(
      t_dew_point: f64,
  ) -> Result<f64, Error>
  ```

  Modules: `si` and `ip` (`f64`), `si32` and `ip32` (`f32`).

- **Inputs:**

  - `t_dew_point` (`f64` (`f32` in `si32`), unit degC (SI); degF (IP)): dew-point temperature (the temperature at which the air starts to drop water). Limits: -100 to 200.

- **Result:** `Result<f64, Error>`. Vapour pressure, in Pa.

- **Errors:**

  - `ErrorKind::NonFinite`: An input is NaN (not a number) or infinite. **Correct:** Give a finite number.
  - `ErrorKind::OutOfRange`: `t_dew_point` is outside -100 to 200. **Correct:** Give a value inside the limits in the Inputs table.

- **Example:**

  ```rust
  use ricemath_psychro::si;

  let value = si::vap_pres_from_t_dew_point(15.0)?;
  println!("{value}");
  ```

  Printed result:

  ```text
  1705.4477944415294
  ```

- **Method:** It takes the saturation pressure at the dew point.

### `vap_pres_from_hum_ratio`

**In plain words:** Tells you the vapour pressure of the air when you know the humidity ratio and the air pressure. Use it to move from a mass view to a pressure view of the water.

- **Call:**

  ```rust
  // Module `si`, `f64`. The `si32` module has `f32` types
  // (and `MoistAir32`).
  pub fn vap_pres_from_hum_ratio(
      hum_ratio: f64,
      pressure: f64,
  ) -> Result<f64, Error>
  ```

  Modules: `si` and `ip` (`f64`), `si32` and `ip32` (`f32`).

- **Inputs:**

  - `hum_ratio` (`f64` (`f32` in `si32`), unit kg/kg (SI); lb/lb (IP)): humidity ratio (kg of water per kg of dry air). Limits: 0 or more.
  - `pressure` (`f64` (`f32` in `si32`), unit Pa (SI); psi (IP)): total air pressure. Limits: above 0; the tests cover 1000 to 1000000.

- **Result:** `Result<f64, Error>`. Vapour pressure, in Pa.

- **Errors:**

  - `ErrorKind::NonFinite`: An input is NaN (not a number) or infinite. **Correct:** Give a finite number.
  - `ErrorKind::OutOfRange`: `hum_ratio` is negative or `pressure` is 0 or below. **Correct:** Give a value inside the limits in the Inputs table.

- **Example:**

  ```rust
  use ricemath_psychro::si;

  let value = si::vap_pres_from_hum_ratio(0.01, 101_325.0)?;
  println!("{value}");
  ```

  Printed result:

  ```text
  1603.383205816962
  ```

- **Method:** It splits the total pressure in proportion to the amounts of water and dry air.

### `vapor_pressure_deficit`

**In plain words:** Tells you how much more water vapour the air could still take. Use it for plants, drying and other work where dryness of the air matters.

- **Call:**

  ```rust
  // Module `si`, `f64`. The `si32` module has `f32` types
  // (and `MoistAir32`).
  pub fn vapor_pressure_deficit(
      t_dry_bulb: f64,
      hum_ratio: f64,
      pressure: f64,
  ) -> Result<f64, Error>
  ```

  Modules: `si` and `ip` (`f64`), `si32` and `ip32` (`f32`).

- **Inputs:**

  - `t_dry_bulb` (`f64` (`f32` in `si32`), unit degC (SI); degF (IP)): dry-bulb temperature (the air temperature that an ordinary thermometer shows). Limits: -100 to 200.
  - `hum_ratio` (`f64` (`f32` in `si32`), unit kg/kg (SI); lb/lb (IP)): humidity ratio (kg of water per kg of dry air). Limits: 0 or more.
  - `pressure` (`f64` (`f32` in `si32`), unit Pa (SI); psi (IP)): total air pressure. Limits: above 0; the tests cover 1000 to 1000000.

- **Result:** `Result<f64, Error>`. Vapour pressure deficit, in Pa.

- **Errors:**

  - `ErrorKind::NonFinite`: An input is NaN (not a number) or infinite. **Correct:** Give a finite number.
  - `ErrorKind::OutOfRange`: `t_dry_bulb` is outside its range, `hum_ratio` is negative, or `pressure` is 0 or below. **Correct:** Give a value inside the limits in the Inputs table.

- **Example:**

  ```rust
  use ricemath_psychro::si;

  let value = si::vapor_pressure_deficit(25.0, 0.01, 101_325.0)?;
  println!("{value}");
  ```

  Printed result:

  ```text
  1565.8332643266544
  ```

- **Method:** It subtracts the actual vapour pressure from the saturation pressure.

### `hum_ratio_from_vap_pres`

**In plain words:** Tells you how many kg of water the air holds for each kg of dry air, when you know the vapour pressure. Use it to move from a pressure view to a mass view.

- **Call:**

  ```rust
  // Module `si`, `f64`. The `si32` module has `f32` types
  // (and `MoistAir32`).
  pub fn hum_ratio_from_vap_pres(
      vap_pres: f64,
      pressure: f64,
  ) -> Result<f64, Error>
  ```

  Modules: `si` and `ip` (`f64`), `si32` and `ip32` (`f32`).

- **Inputs:**

  - `vap_pres` (`f64` (`f32` in `si32`), unit Pa (SI); psi (IP)): partial pressure of the water vapour in the air. Limits: 0 or more.
  - `pressure` (`f64` (`f32` in `si32`), unit Pa (SI); psi (IP)): total air pressure. Limits: above 0; the tests cover 1000 to 1000000.

- **Result:** `Result<f64, Error>`. Humidity ratio, in kg/kg.

- **Errors:**

  - `ErrorKind::NonFinite`: An input is NaN (not a number) or infinite. **Correct:** Give a finite number.
  - `ErrorKind::OutOfRange`: `vap_pres` is negative, `pressure` is 0 or below, or the result overflows. **Correct:** Give a value inside the limits in the Inputs table.
  - `ErrorKind::InconsistentInputs`: `vap_pres` is not below `pressure`. **Correct:** Change the inputs so that they describe a state that can exist.

- **Example:**

  ```rust
  use ricemath_psychro::si;

  let value = si::hum_ratio_from_vap_pres(2_000.0, 101_325.0)?;
  println!("{value}");
  ```

  Printed result:

  ```text
  0.012523433173923985
  ```

- **Method:** It uses the ratio of the molar masses of water and dry air.

### `hum_ratio_from_rel_hum`

**In plain words:** Tells you how many kg of water the air holds for each kg of dry air, when you know the temperature, the relative humidity and the pressure. Use it when a sensor gives relative humidity.

- **Call:**

  ```rust
  // Module `si`, `f64`. The `si32` module has `f32` types
  // (and `MoistAir32`).
  pub fn hum_ratio_from_rel_hum(
      t_dry_bulb: f64,
      rel_hum: f64,
      pressure: f64,
  ) -> Result<f64, Error>
  ```

  Modules: `si` and `ip` (`f64`), `si32` and `ip32` (`f32`).

- **Inputs:**

  - `t_dry_bulb` (`f64` (`f32` in `si32`), unit degC (SI); degF (IP)): dry-bulb temperature (the air temperature that an ordinary thermometer shows). Limits: -100 to 200.
  - `rel_hum` (`f64` (`f32` in `si32`), unit 1): relative humidity, as a fraction (0.5 means 50 %). Limits: 0 to 1.
  - `pressure` (`f64` (`f32` in `si32`), unit Pa (SI); psi (IP)): total air pressure. Limits: above 0; the tests cover 1000 to 1000000.

- **Result:** `Result<f64, Error>`. Humidity ratio, in kg/kg.

- **Errors:**

  - `ErrorKind::NonFinite`: An input is NaN (not a number) or infinite. **Correct:** Give a finite number.
  - `ErrorKind::OutOfRange`: An input is outside its allowed range. **Correct:** Give a value inside the limits in the Inputs table.
  - `ErrorKind::InconsistentInputs`: The vapour pressure is not below `pressure`. **Correct:** Change the inputs so that they describe a state that can exist.

- **Example:**

  ```rust
  use ricemath_psychro::si;

  let value = si::hum_ratio_from_rel_hum(25.0, 0.5, 101_325.0)?;
  println!("{value}");
  ```

  Printed result:

  ```text
  0.009881043690749587
  ```

- **Method:** It finds the vapour pressure from the relative humidity, then converts it to a humidity ratio.

### `rel_hum_from_hum_ratio`

**In plain words:** Tells you the relative humidity when you know how much water the air holds by mass. Use it to show a humidity that people know.

- **Call:**

  ```rust
  // Module `si`, `f64`. The `si32` module has `f32` types
  // (and `MoistAir32`).
  pub fn rel_hum_from_hum_ratio(
      t_dry_bulb: f64,
      hum_ratio: f64,
      pressure: f64,
  ) -> Result<f64, Error>
  ```

  Modules: `si` and `ip` (`f64`), `si32` and `ip32` (`f32`).

- **Inputs:**

  - `t_dry_bulb` (`f64` (`f32` in `si32`), unit degC (SI); degF (IP)): dry-bulb temperature (the air temperature that an ordinary thermometer shows). Limits: -100 to 200.
  - `hum_ratio` (`f64` (`f32` in `si32`), unit kg/kg (SI); lb/lb (IP)): humidity ratio (kg of water per kg of dry air). Limits: 0 or more.
  - `pressure` (`f64` (`f32` in `si32`), unit Pa (SI); psi (IP)): total air pressure. Limits: above 0; the tests cover 1000 to 1000000.

- **Result:** `Result<f64, Error>`. Relative humidity, as a fraction, in 1.

- **Errors:**

  - `ErrorKind::NonFinite`: An input is NaN (not a number) or infinite. **Correct:** Give a finite number.
  - `ErrorKind::OutOfRange`: `hum_ratio` is negative, `pressure` is 0 or below, `t_dry_bulb` is outside -100 to 200, or the result overflows. **Correct:** Give a value inside the limits in the Inputs table.

- **Example:**

  ```rust
  use ricemath_psychro::si;

  let value = si::rel_hum_from_hum_ratio(25.0, 0.01, 101_325.0)?;
  println!("{value}");
  ```

  Printed result:

  ```text
  0.5059241679834836
  ```

- **Method:** It converts the humidity ratio to a vapour pressure, then divides by the saturation pressure.

### `hum_ratio_from_t_dew_point`

**In plain words:** Tells you the humidity ratio of the air when you know its dew point and the pressure. Use it when a dew-point sensor is your source.

- **Call:**

  ```rust
  // Module `si`, `f64`. The `si32` module has `f32` types
  // (and `MoistAir32`).
  pub fn hum_ratio_from_t_dew_point(
      t_dew_point: f64,
      pressure: f64,
  ) -> Result<f64, Error>
  ```

  Modules: `si` and `ip` (`f64`), `si32` and `ip32` (`f32`).

- **Inputs:**

  - `t_dew_point` (`f64` (`f32` in `si32`), unit degC (SI); degF (IP)): dew-point temperature (the temperature at which the air starts to drop water). Limits: -100 to 200.
  - `pressure` (`f64` (`f32` in `si32`), unit Pa (SI); psi (IP)): total air pressure. Limits: above 0; the tests cover 1000 to 1000000.

- **Result:** `Result<f64, Error>`. Humidity ratio, in kg/kg.

- **Errors:**

  - `ErrorKind::NonFinite`: An input is NaN (not a number) or infinite. **Correct:** Give a finite number.
  - `ErrorKind::OutOfRange`: `t_dew_point` is outside -100 to 200 or `pressure` is 0 or below. **Correct:** Give a value inside the limits in the Inputs table.
  - `ErrorKind::InconsistentInputs`: The saturation pressure at the dew point is not below `pressure`. **Correct:** Change the inputs so that they describe a state that can exist.

- **Example:**

  ```rust
  use ricemath_psychro::si;

  let value = si::hum_ratio_from_t_dew_point(15.0, 101_325.0)?;
  println!("{value}");
  ```

  Printed result:

  ```text
  0.010647455293969424
  ```

- **Method:** It takes the saturation pressure at the dew point, then converts it to a humidity ratio.

### `hum_ratio_from_t_wet_bulb`

**In plain words:** Tells you the humidity ratio when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

- **Call:**

  ```rust
  // Module `si`, `f64`. The `si32` module has `f32` types
  // (and `MoistAir32`).
  pub fn hum_ratio_from_t_wet_bulb(
      t_dry_bulb: f64,
      t_wet_bulb: f64,
      pressure: f64,
  ) -> Result<f64, Error>
  ```

  Modules: `si` and `ip` (`f64`), `si32` and `ip32` (`f32`).

- **Inputs:**

  - `t_dry_bulb` (`f64` (`f32` in `si32`), unit degC (SI); degF (IP)): dry-bulb temperature (the air temperature that an ordinary thermometer shows). Limits: no limit in the code; the tests cover -100 to 200.
  - `t_wet_bulb` (`f64` (`f32` in `si32`), unit degC (SI); degF (IP)): wet-bulb temperature (what a thermometer with a wet cloth on its tip shows). Limits: -100 to 200, and not above the dry-bulb temperature.
  - `pressure` (`f64` (`f32` in `si32`), unit Pa (SI); psi (IP)): total air pressure. Limits: above 0; the tests cover 1000 to 1000000.

- **Result:** `Result<f64, Error>`. Humidity ratio, in kg/kg.

- **Errors:**

  - `ErrorKind::NonFinite`: An input is NaN (not a number) or infinite. **Correct:** Give a finite number.
  - `ErrorKind::OutOfRange`: `t_wet_bulb` is outside -100 to 200, `pressure` is 0 or below, or an extreme `t_dry_bulb` makes the equation undefined. **Correct:** Give a value inside the limits in the Inputs table.
  - `ErrorKind::InconsistentInputs`: `t_wet_bulb` is above `t_dry_bulb`, or the saturation pressure at the wet bulb is not below `pressure`. **Correct:** Change the inputs so that they describe a state that can exist.

- **Example:**

  ```rust
  use ricemath_psychro::si;

  let value = si::hum_ratio_from_t_wet_bulb(25.0, 18.0, 101_325.0)?;
  println!("{value}");
  ```

  Printed result:

  ```text
  0.010017730012246363
  ```

- **Method:** It applies the published wet-bulb equation to the saturated humidity ratio at the wet bulb.

### `specific_hum_from_hum_ratio`

**In plain words:** Changes a humidity ratio into a specific humidity. The first counts water per kg of dry air. The second counts water per kg of moist air.

- **Call:**

  ```rust
  // Module `si`, `f64`. The `si32` module has `f32` types
  // (and `MoistAir32`).
  pub fn specific_hum_from_hum_ratio(
      hum_ratio: f64,
  ) -> Result<f64, Error>
  ```

  Modules: `si` and `ip` (`f64`), `si32` and `ip32` (`f32`).

- **Inputs:**

  - `hum_ratio` (`f64` (`f32` in `si32`), unit kg/kg (SI); lb/lb (IP)): humidity ratio (kg of water per kg of dry air). Limits: 0 or more.

- **Result:** `Result<f64, Error>`. Specific humidity, in kg/kg.

- **Errors:**

  - `ErrorKind::NonFinite`: An input is NaN (not a number) or infinite. **Correct:** Give a finite number.
  - `ErrorKind::OutOfRange`: `hum_ratio` is negative. **Correct:** Give a value inside the limits in the Inputs table.

- **Example:**

  ```rust
  use ricemath_psychro::si;

  let value = si::specific_hum_from_hum_ratio(0.01)?;
  println!("{value}");
  ```

  Printed result:

  ```text
  0.009900990099009901
  ```

- **Method:** It divides the humidity ratio by one plus the humidity ratio.

### `hum_ratio_from_specific_hum`

**In plain words:** Changes a specific humidity into a humidity ratio. Use it when your data counts water per kg of moist air.

- **Call:**

  ```rust
  // Module `si`, `f64`. The `si32` module has `f32` types
  // (and `MoistAir32`).
  pub fn hum_ratio_from_specific_hum(
      specific_hum: f64,
  ) -> Result<f64, Error>
  ```

  Modules: `si` and `ip` (`f64`), `si32` and `ip32` (`f32`).

- **Inputs:**

  - `specific_hum` (`f64` (`f32` in `si32`), unit kg/kg (SI); lb/lb (IP)): specific humidity (kg of water per kg of moist air). Limits: 0 or more and below 1.

- **Result:** `Result<f64, Error>`. Humidity ratio, in kg/kg.

- **Errors:**

  - `ErrorKind::NonFinite`: An input is NaN (not a number) or infinite. **Correct:** Give a finite number.
  - `ErrorKind::OutOfRange`: `specific_hum` is below 0, or is 1 or above. **Correct:** Give a value inside the limits in the Inputs table.

- **Example:**

  ```rust
  use ricemath_psychro::si;

  let value = si::hum_ratio_from_specific_hum(0.01)?;
  println!("{value}");
  ```

  Printed result:

  ```text
  0.010101010101010102
  ```

- **Method:** It divides the specific humidity by one minus the specific humidity.

### `sat_hum_ratio`

**In plain words:** Tells you the most water that air can carry, in kg per kg of dry air, at a given temperature and pressure. Use it to know when air is full.

- **Call:**

  ```rust
  // Module `si`, `f64`. The `si32` module has `f32` types
  // (and `MoistAir32`).
  pub fn sat_hum_ratio(
      t_dry_bulb: f64,
      pressure: f64,
  ) -> Result<f64, Error>
  ```

  Modules: `si` and `ip` (`f64`), `si32` and `ip32` (`f32`).

- **Inputs:**

  - `t_dry_bulb` (`f64` (`f32` in `si32`), unit degC (SI); degF (IP)): dry-bulb temperature (the air temperature that an ordinary thermometer shows). Limits: -100 to 200.
  - `pressure` (`f64` (`f32` in `si32`), unit Pa (SI); psi (IP)): total air pressure. Limits: above 0; the tests cover 1000 to 1000000.

- **Result:** `Result<f64, Error>`. Humidity ratio of saturated air, in kg/kg.

- **Errors:**

  - `ErrorKind::NonFinite`: An input is NaN (not a number) or infinite. **Correct:** Give a finite number.
  - `ErrorKind::OutOfRange`: An input is outside its allowed range. **Correct:** Give a value inside the limits in the Inputs table.
  - `ErrorKind::InconsistentInputs`: The saturation pressure is not below `pressure`. **Correct:** Change the inputs so that they describe a state that can exist.

- **Example:**

  ```rust
  use ricemath_psychro::si;

  let value = si::sat_hum_ratio(25.0, 101_325.0)?;
  println!("{value}");
  ```

  Printed result:

  ```text
  0.02008112274834953
  ```

- **Method:** It converts the saturation vapour pressure to a humidity ratio.

### `degree_of_saturation`

**In plain words:** Tells you how full of water the air is, compared with full air at the same temperature and pressure. The answer is 0 for dry air and 1 for full air.

- **Call:**

  ```rust
  // Module `si`, `f64`. The `si32` module has `f32` types
  // (and `MoistAir32`).
  pub fn degree_of_saturation(
      t_dry_bulb: f64,
      hum_ratio: f64,
      pressure: f64,
  ) -> Result<f64, Error>
  ```

  Modules: `si` and `ip` (`f64`), `si32` and `ip32` (`f32`).

- **Inputs:**

  - `t_dry_bulb` (`f64` (`f32` in `si32`), unit degC (SI); degF (IP)): dry-bulb temperature (the air temperature that an ordinary thermometer shows). Limits: -100 to 200.
  - `hum_ratio` (`f64` (`f32` in `si32`), unit kg/kg (SI); lb/lb (IP)): humidity ratio (kg of water per kg of dry air). Limits: 0 or more.
  - `pressure` (`f64` (`f32` in `si32`), unit Pa (SI); psi (IP)): total air pressure. Limits: above 0; the tests cover 1000 to 1000000.

- **Result:** `Result<f64, Error>`. Degree of saturation, in 1.

- **Errors:**

  - `ErrorKind::NonFinite`: An input is NaN (not a number) or infinite. **Correct:** Give a finite number.
  - `ErrorKind::OutOfRange`: `t_dry_bulb` is outside -100 to 200, `hum_ratio` is negative, `pressure` is 0 or below, or the result overflows. **Correct:** Give a value inside the limits in the Inputs table.
  - `ErrorKind::InconsistentInputs`: The saturation pressure at `t_dry_bulb` is not below `pressure`. **Correct:** Change the inputs so that they describe a state that can exist.

- **Example:**

  ```rust
  use ricemath_psychro::si;

  let value = si::degree_of_saturation(25.0, 0.01, 101_325.0)?;
  println!("{value}");
  ```

  Printed result:

  ```text
  0.49798012418513304
  ```

- **Method:** It divides the humidity ratio by the saturated humidity ratio.

### `t_dew_point_from_rel_hum`

**In plain words:** Tells you the temperature at which the air starts to drop water, when you know the temperature and the relative humidity. Use it to check if a wall or a pipe will get wet.

- **Call:**

  ```rust
  // Module `si`, `f64`. The `si32` module has `f32` types
  // (and `MoistAir32`).
  pub fn t_dew_point_from_rel_hum(
      t_dry_bulb: f64,
      rel_hum: f64,
  ) -> Result<f64, Error>
  ```

  Modules: `si` and `ip` (`f64`), `si32` and `ip32` (`f32`).

- **Inputs:**

  - `t_dry_bulb` (`f64` (`f32` in `si32`), unit degC (SI); degF (IP)): dry-bulb temperature (the air temperature that an ordinary thermometer shows). Limits: -100 to 200.
  - `rel_hum` (`f64` (`f32` in `si32`), unit 1): relative humidity, as a fraction (0.5 means 50 %). Limits: 0 to 1.

- **Result:** `Result<f64, Error>`. Dew-point temperature, in degC.

- **Errors:**

  - `ErrorKind::NonFinite`: An input is NaN (not a number) or infinite. **Correct:** Give a finite number.
  - `ErrorKind::OutOfRange`: `t_dry_bulb` or `rel_hum` is outside its range, or `rel_hum` gives a vapour pressure below saturation at -100 degC. **Correct:** Give a value inside the limits in the Inputs table.
  - `ErrorKind::NoConvergence`: The search for the answer does not reach its aim. **Correct:** Change the inputs a little and call again. If the error stays, report the case on the issues page.

- **Example:**

  ```rust
  use ricemath_psychro::si;

  let value = si::t_dew_point_from_rel_hum(25.0, 0.5)?;
  println!("{value}");
  ```

  Printed result:

  ```text
  13.86397326950961
  ```

- **Method:** It finds the vapour pressure, then searches by bisection for the temperature where that pressure is the saturation pressure.

### `t_dew_point_from_vap_pres`

**In plain words:** Tells you the dew point when you know the vapour pressure. Use it when your data is a pressure of water vapour.

- **Call:**

  ```rust
  // Module `si`, `f64`. The `si32` module has `f32` types
  // (and `MoistAir32`).
  pub fn t_dew_point_from_vap_pres(
      t_dry_bulb: f64,
      vap_pres: f64,
  ) -> Result<f64, Error>
  ```

  Modules: `si` and `ip` (`f64`), `si32` and `ip32` (`f32`).

- **Inputs:**

  - `t_dry_bulb` (`f64` (`f32` in `si32`), unit degC (SI); degF (IP)): dry-bulb temperature (the air temperature that an ordinary thermometer shows). Limits: -100 to 200.
  - `vap_pres` (`f64` (`f32` in `si32`), unit Pa (SI); psi (IP)): partial pressure of the water vapour in the air. Limits: 0.0014051 to 1555074.

- **Result:** `Result<f64, Error>`. Dew-point temperature, in degC.

- **Errors:**

  - `ErrorKind::NonFinite`: An input is NaN (not a number) or infinite. **Correct:** Give a finite number.
  - `ErrorKind::OutOfRange`: `vap_pres` or `t_dry_bulb` is outside its range. **Correct:** Give a value inside the limits in the Inputs table.
  - `ErrorKind::NoConvergence`: The search for the answer does not reach its aim. **Correct:** Change the inputs a little and call again. If the error stays, report the case on the issues page.

- **Example:**

  ```rust
  use ricemath_psychro::si;

  let value = si::t_dew_point_from_vap_pres(25.0, 2_000.0)?;
  println!("{value}");
  ```

  Printed result:

  ```text
  17.498054307762313
  ```

- **Method:** It searches by bisection for the temperature where the saturation pressure equals the vapour pressure.

### `t_dew_point_from_hum_ratio`

**In plain words:** Tells you the dew point when you know how much water the air holds by mass. Use it when your data is a humidity ratio.

- **Call:**

  ```rust
  // Module `si`, `f64`. The `si32` module has `f32` types
  // (and `MoistAir32`).
  pub fn t_dew_point_from_hum_ratio(
      t_dry_bulb: f64,
      hum_ratio: f64,
      pressure: f64,
  ) -> Result<f64, Error>
  ```

  Modules: `si` and `ip` (`f64`), `si32` and `ip32` (`f32`).

- **Inputs:**

  - `t_dry_bulb` (`f64` (`f32` in `si32`), unit degC (SI); degF (IP)): dry-bulb temperature (the air temperature that an ordinary thermometer shows). Limits: -100 to 200.
  - `hum_ratio` (`f64` (`f32` in `si32`), unit kg/kg (SI); lb/lb (IP)): humidity ratio (kg of water per kg of dry air). Limits: 0 or more.
  - `pressure` (`f64` (`f32` in `si32`), unit Pa (SI); psi (IP)): total air pressure. Limits: above 0; the tests cover 1000 to 1000000.

- **Result:** `Result<f64, Error>`. Dew-point temperature, in degC.

- **Errors:**

  - `ErrorKind::NonFinite`: An input is NaN (not a number) or infinite. **Correct:** Give a finite number.
  - `ErrorKind::OutOfRange`: `hum_ratio` is negative, `pressure` is 0 or below, `t_dry_bulb` is outside -100 to 200, or the vapour pressure has no dew point in -100 to 200. **Correct:** Give a value inside the limits in the Inputs table.
  - `ErrorKind::NoConvergence`: The search for the answer does not reach its aim. **Correct:** Change the inputs a little and call again. If the error stays, report the case on the issues page.

- **Example:**

  ```rust
  use ricemath_psychro::si;

  let value = si::t_dew_point_from_hum_ratio(25.0, 0.01, 101_325.0)?;
  println!("{value}");
  ```

  Printed result:

  ```text
  14.04536872887272
  ```

- **Method:** It converts the humidity ratio to a vapour pressure, then searches by bisection for the dew point.

### `t_dew_point_from_t_wet_bulb`

**In plain words:** Tells you the dew point when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

- **Call:**

  ```rust
  // Module `si`, `f64`. The `si32` module has `f32` types
  // (and `MoistAir32`).
  pub fn t_dew_point_from_t_wet_bulb(
      t_dry_bulb: f64,
      t_wet_bulb: f64,
      pressure: f64,
  ) -> Result<f64, Error>
  ```

  Modules: `si` and `ip` (`f64`), `si32` and `ip32` (`f32`).

- **Inputs:**

  - `t_dry_bulb` (`f64` (`f32` in `si32`), unit degC (SI); degF (IP)): dry-bulb temperature (the air temperature that an ordinary thermometer shows). Limits: -100 to 200.
  - `t_wet_bulb` (`f64` (`f32` in `si32`), unit degC (SI); degF (IP)): wet-bulb temperature (what a thermometer with a wet cloth on its tip shows). Limits: -100 to 200, and not above the dry-bulb temperature.
  - `pressure` (`f64` (`f32` in `si32`), unit Pa (SI); psi (IP)): total air pressure. Limits: above 0; the tests cover 1000 to 1000000.

- **Result:** `Result<f64, Error>`. Dew-point temperature, in degC.

- **Errors:**

  - `ErrorKind::NonFinite`: An input is NaN (not a number) or infinite. **Correct:** Give a finite number.
  - `ErrorKind::OutOfRange`: A temperature that the calculation needs is outside -100 to 200 degC, or `pressure` is 0 or below. **Correct:** Give a value inside the limits in the Inputs table.
  - `ErrorKind::InconsistentInputs`: `t_wet_bulb` is above `t_dry_bulb`, or `pressure` is not above the saturation pressure that the calculation needs. **Correct:** Change the inputs so that they describe a state that can exist.
  - `ErrorKind::NoConvergence`: The search for the answer does not reach its aim. **Correct:** Change the inputs a little and call again. If the error stays, report the case on the issues page.

- **Example:**

  ```rust
  use ricemath_psychro::si;

  let value = si::t_dew_point_from_t_wet_bulb(25.0, 18.0, 101_325.0)?;
  println!("{value}");
  ```

  Printed result:

  ```text
  14.072239248051606
  ```

- **Method:** It finds the humidity ratio from the wet bulb, then the dew point from that ratio.

### `t_wet_bulb_from_rel_hum`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know the temperature, the relative humidity and the pressure. Use it for cooling and heat-stress work.

- **Call:**

  ```rust
  // Module `si`, `f64`. The `si32` module has `f32` types
  // (and `MoistAir32`).
  pub fn t_wet_bulb_from_rel_hum(
      t_dry_bulb: f64,
      rel_hum: f64,
      pressure: f64,
  ) -> Result<f64, Error>
  ```

  Modules: `si` and `ip` (`f64`), `si32` and `ip32` (`f32`).

- **Inputs:**

  - `t_dry_bulb` (`f64` (`f32` in `si32`), unit degC (SI); degF (IP)): dry-bulb temperature (the air temperature that an ordinary thermometer shows). Limits: -100 to 200.
  - `rel_hum` (`f64` (`f32` in `si32`), unit 1): relative humidity, as a fraction (0.5 means 50 %). Limits: 0 to 1.
  - `pressure` (`f64` (`f32` in `si32`), unit Pa (SI); psi (IP)): total air pressure. Limits: above 0; the tests cover 1000 to 1000000.

- **Result:** `Result<f64, Error>`. Wet-bulb temperature, in degC.

- **Errors:**

  - `ErrorKind::NonFinite`: An input is NaN (not a number) or infinite. **Correct:** Give a finite number.
  - `ErrorKind::OutOfRange`: `t_dry_bulb` or `rel_hum` is outside its range, `pressure` is 0 or below, or the solver needs a temperature outside -100 to 200 degC. **Correct:** Give a value inside the limits in the Inputs table.
  - `ErrorKind::InconsistentInputs`: The vapour pressure is not below `pressure`. **Correct:** Change the inputs so that they describe a state that can exist.
  - `ErrorKind::NoConvergence`: The search for the answer does not reach its aim. **Correct:** Change the inputs a little and call again. If the error stays, report the case on the issues page.

- **Example:**

  ```rust
  use ricemath_psychro::si;

  let value = si::t_wet_bulb_from_rel_hum(25.0, 0.5, 101_325.0)?;
  println!("{value}");
  ```

  Printed result:

  ```text
  17.889342251605253
  ```

- **Method:** It finds the humidity ratio, then searches by bisection for the wet bulb that gives that ratio.

### `t_wet_bulb_from_hum_ratio`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know how much water the air holds by mass. Use it when your data is a humidity ratio.

- **Call:**

  ```rust
  // Module `si`, `f64`. The `si32` module has `f32` types
  // (and `MoistAir32`).
  pub fn t_wet_bulb_from_hum_ratio(
      t_dry_bulb: f64,
      hum_ratio: f64,
      pressure: f64,
  ) -> Result<f64, Error>
  ```

  Modules: `si` and `ip` (`f64`), `si32` and `ip32` (`f32`).

- **Inputs:**

  - `t_dry_bulb` (`f64` (`f32` in `si32`), unit degC (SI); degF (IP)): dry-bulb temperature (the air temperature that an ordinary thermometer shows). Limits: -100 to 200.
  - `hum_ratio` (`f64` (`f32` in `si32`), unit kg/kg (SI); lb/lb (IP)): humidity ratio (kg of water per kg of dry air). Limits: 0 or more.
  - `pressure` (`f64` (`f32` in `si32`), unit Pa (SI); psi (IP)): total air pressure. Limits: above 0; the tests cover 1000 to 1000000.

- **Result:** `Result<f64, Error>`. Wet-bulb temperature, in degC.

- **Errors:**

  - `ErrorKind::NonFinite`: An input is NaN (not a number) or infinite. **Correct:** Give a finite number.
  - `ErrorKind::OutOfRange`: `hum_ratio` is negative, `pressure` is 0 or below, a temperature that the solver needs is outside -100 to 200 degC, or the vapour pressure has no dew point in that range. **Correct:** Give a value inside the limits in the Inputs table.
  - `ErrorKind::NoConvergence`: The search for the answer does not reach its aim. **Correct:** Change the inputs a little and call again. If the error stays, report the case on the issues page.

- **Example:**

  ```rust
  use ricemath_psychro::si;

  let value = si::t_wet_bulb_from_hum_ratio(25.0, 0.01, 101_325.0)?;
  println!("{value}");
  ```

  Printed result:

  ```text
  17.98567430224702
  ```

- **Method:** It searches by bisection for the wet bulb whose humidity ratio equals the input.

### `t_wet_bulb_from_t_dew_point`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know the dew point. Use it when a dew-point sensor is your source.

- **Call:**

  ```rust
  // Module `si`, `f64`. The `si32` module has `f32` types
  // (and `MoistAir32`).
  pub fn t_wet_bulb_from_t_dew_point(
      t_dry_bulb: f64,
      t_dew_point: f64,
      pressure: f64,
  ) -> Result<f64, Error>
  ```

  Modules: `si` and `ip` (`f64`), `si32` and `ip32` (`f32`).

- **Inputs:**

  - `t_dry_bulb` (`f64` (`f32` in `si32`), unit degC (SI); degF (IP)): dry-bulb temperature (the air temperature that an ordinary thermometer shows). Limits: -100 to 200.
  - `t_dew_point` (`f64` (`f32` in `si32`), unit degC (SI); degF (IP)): dew-point temperature (the temperature at which the air starts to drop water). Limits: -100 to 200, and not above the dry-bulb temperature.
  - `pressure` (`f64` (`f32` in `si32`), unit Pa (SI); psi (IP)): total air pressure. Limits: above 0; the tests cover 1000 to 1000000.

- **Result:** `Result<f64, Error>`. Wet-bulb temperature, in degC.

- **Errors:**

  - `ErrorKind::NonFinite`: An input is NaN (not a number) or infinite. **Correct:** Give a finite number.
  - `ErrorKind::OutOfRange`: A temperature that the calculation needs is outside -100 to 200 degC, or `pressure` is 0 or below. **Correct:** Give a value inside the limits in the Inputs table.
  - `ErrorKind::InconsistentInputs`: `t_dew_point` is above `t_dry_bulb`, or `pressure` is not above the saturation pressure that the calculation needs. **Correct:** Change the inputs so that they describe a state that can exist.
  - `ErrorKind::NoConvergence`: The search for the answer does not reach its aim. **Correct:** Change the inputs a little and call again. If the error stays, report the case on the issues page.

- **Example:**

  ```rust
  use ricemath_psychro::si;

  let value = si::t_wet_bulb_from_t_dew_point(25.0, 15.0, 101_325.0)?;
  println!("{value}");
  ```

  Printed result:

  ```text
  18.503464548374325
  ```

- **Method:** It finds the humidity ratio from the dew point, then the wet bulb from that ratio.

### `rel_hum_from_t_dew_point`

**In plain words:** Tells you the relative humidity when you know the air temperature and the dew point. Use it to turn a dew-point reading into a humidity that people know.

- **Call:**

  ```rust
  // Module `si`, `f64`. The `si32` module has `f32` types
  // (and `MoistAir32`).
  pub fn rel_hum_from_t_dew_point(
      t_dry_bulb: f64,
      t_dew_point: f64,
  ) -> Result<f64, Error>
  ```

  Modules: `si` and `ip` (`f64`), `si32` and `ip32` (`f32`).

- **Inputs:**

  - `t_dry_bulb` (`f64` (`f32` in `si32`), unit degC (SI); degF (IP)): dry-bulb temperature (the air temperature that an ordinary thermometer shows). Limits: -100 to 200.
  - `t_dew_point` (`f64` (`f32` in `si32`), unit degC (SI); degF (IP)): dew-point temperature (the temperature at which the air starts to drop water). Limits: -100 to 200, and not above the dry-bulb temperature.

- **Result:** `Result<f64, Error>`. Relative humidity, as a fraction, in 1.

- **Errors:**

  - `ErrorKind::NonFinite`: An input is NaN (not a number) or infinite. **Correct:** Give a finite number.
  - `ErrorKind::OutOfRange`: A temperature is outside -100 to 200. **Correct:** Give a value inside the limits in the Inputs table.
  - `ErrorKind::InconsistentInputs`: `t_dew_point` is above `t_dry_bulb`. **Correct:** Change the inputs so that they describe a state that can exist.

- **Example:**

  ```rust
  use ricemath_psychro::si;

  let value = si::rel_hum_from_t_dew_point(25.0, 15.0)?;
  println!("{value}");
  ```

  Printed result:

  ```text
  0.5381291592127329
  ```

- **Method:** It divides the saturation pressure at the dew point by the saturation pressure at the dry bulb.

### `rel_hum_from_t_wet_bulb`

**In plain words:** Tells you the relative humidity when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it with a wet-bulb thermometer.

- **Call:**

  ```rust
  // Module `si`, `f64`. The `si32` module has `f32` types
  // (and `MoistAir32`).
  pub fn rel_hum_from_t_wet_bulb(
      t_dry_bulb: f64,
      t_wet_bulb: f64,
      pressure: f64,
  ) -> Result<f64, Error>
  ```

  Modules: `si` and `ip` (`f64`), `si32` and `ip32` (`f32`).

- **Inputs:**

  - `t_dry_bulb` (`f64` (`f32` in `si32`), unit degC (SI); degF (IP)): dry-bulb temperature (the air temperature that an ordinary thermometer shows). Limits: -100 to 200.
  - `t_wet_bulb` (`f64` (`f32` in `si32`), unit degC (SI); degF (IP)): wet-bulb temperature (what a thermometer with a wet cloth on its tip shows). Limits: -100 to 200, and not above the dry-bulb temperature.
  - `pressure` (`f64` (`f32` in `si32`), unit Pa (SI); psi (IP)): total air pressure. Limits: above 0; the tests cover 1000 to 1000000.

- **Result:** `Result<f64, Error>`. Relative humidity, as a fraction, in 1.

- **Errors:**

  - `ErrorKind::NonFinite`: An input is NaN (not a number) or infinite. **Correct:** Give a finite number.
  - `ErrorKind::OutOfRange`: A temperature is outside -100 to 200 or `pressure` is 0 or below. **Correct:** Give a value inside the limits in the Inputs table.
  - `ErrorKind::InconsistentInputs`: `t_wet_bulb` is above `t_dry_bulb`, or the saturation pressure at the wet bulb is not below `pressure`. **Correct:** Change the inputs so that they describe a state that can exist.

- **Example:**

  ```rust
  use ricemath_psychro::si;

  let value = si::rel_hum_from_t_wet_bulb(25.0, 18.0, 101_325.0)?;
  println!("{value}");
  ```

  Printed result:

  ```text
  0.5068069530460323
  ```

- **Method:** It finds the humidity ratio from the wet bulb, then the relative humidity from that ratio.

### `dry_air_enthalpy`

**In plain words:** Tells you the heat content of 1 kg of dry air at a temperature. Use it to size heating or cooling.

- **Call:**

  ```rust
  // Module `si`, `f64`. The `si32` module has `f32` types
  // (and `MoistAir32`).
  pub fn dry_air_enthalpy(t_dry_bulb: f64) -> Result<f64, Error>
  ```

  Modules: `si` and `ip` (`f64`), `si32` and `ip32` (`f32`).

- **Inputs:**

  - `t_dry_bulb` (`f64` (`f32` in `si32`), unit degC (SI); degF (IP)): dry-bulb temperature (the air temperature that an ordinary thermometer shows). Limits: no limit in the code; the tests cover -100 to 200.

- **Result:** `Result<f64, Error>`. Enthalpy of dry air, in J/kg.

- **Errors:**

  - `ErrorKind::NonFinite`: An input is NaN (not a number) or infinite. **Correct:** Give a finite number.
  - `ErrorKind::OutOfRange`: The result overflows. **Correct:** Give a value inside the limits in the Inputs table.

- **Example:**

  ```rust
  use ricemath_psychro::si;

  let value = si::dry_air_enthalpy(25.0)?;
  println!("{value}");
  ```

  Printed result:

  ```text
  25150
  ```

- **Method:** It multiplies the specific heat of dry air by the temperature.

### `dry_air_volume`

**In plain words:** Tells you how much space 1 kg of dry air takes, at a temperature and a pressure. Use it to size fans and ducts.

- **Call:**

  ```rust
  // Module `si`, `f64`. The `si32` module has `f32` types
  // (and `MoistAir32`).
  pub fn dry_air_volume(
      t_dry_bulb: f64,
      pressure: f64,
  ) -> Result<f64, Error>
  ```

  Modules: `si` and `ip` (`f64`), `si32` and `ip32` (`f32`).

- **Inputs:**

  - `t_dry_bulb` (`f64` (`f32` in `si32`), unit degC (SI); degF (IP)): dry-bulb temperature (the air temperature that an ordinary thermometer shows). Limits: no limit in the code; the tests cover -100 to 200.
  - `pressure` (`f64` (`f32` in `si32`), unit Pa (SI); psi (IP)): total air pressure. Limits: above 0; the tests cover 1000 to 1000000.

- **Result:** `Result<f64, Error>`. Volume of dry air, in m3/kg.

- **Errors:**

  - `ErrorKind::NonFinite`: An input is NaN (not a number) or infinite. **Correct:** Give a finite number.
  - `ErrorKind::OutOfRange`: `pressure` is 0 or below, `t_dry_bulb` is at or below -273.15, or the result overflows. **Correct:** Give a value inside the limits in the Inputs table.

- **Example:**

  ```rust
  use ricemath_psychro::si;

  let value = si::dry_air_volume(25.0, 101_325.0)?;
  println!("{value}");
  ```

  Printed result:

  ```text
  0.8446244490500862
  ```

- **Method:** It applies the ideal gas law to dry air.

### `dry_air_density`

**In plain words:** Tells you the mass of 1 m3 of dry air, at a temperature and a pressure. Use it to turn an air flow in volume into a flow in mass.

- **Call:**

  ```rust
  // Module `si`, `f64`. The `si32` module has `f32` types
  // (and `MoistAir32`).
  pub fn dry_air_density(
      t_dry_bulb: f64,
      pressure: f64,
  ) -> Result<f64, Error>
  ```

  Modules: `si` and `ip` (`f64`), `si32` and `ip32` (`f32`).

- **Inputs:**

  - `t_dry_bulb` (`f64` (`f32` in `si32`), unit degC (SI); degF (IP)): dry-bulb temperature (the air temperature that an ordinary thermometer shows). Limits: no limit in the code; the tests cover -100 to 200.
  - `pressure` (`f64` (`f32` in `si32`), unit Pa (SI); psi (IP)): total air pressure. Limits: above 0; the tests cover 1000 to 1000000.

- **Result:** `Result<f64, Error>`. Density of dry air, in kg/m3.

- **Errors:**

  - `ErrorKind::NonFinite`: An input is NaN (not a number) or infinite. **Correct:** Give a finite number.
  - `ErrorKind::OutOfRange`: `pressure` is 0 or below, `t_dry_bulb` is at or below -273.15, or the result overflows. **Correct:** Give a value inside the limits in the Inputs table.

- **Example:**

  ```rust
  use ricemath_psychro::si;

  let value = si::dry_air_density(25.0, 101_325.0)?;
  println!("{value}");
  ```

  Printed result:

  ```text
  1.1839581498317484
  ```

- **Method:** It applies the ideal gas law to dry air.

### `moist_air_enthalpy`

**In plain words:** Tells you the heat content of moist air, for each kg of dry air in it. Use it to size heating, cooling and drying.

- **Call:**

  ```rust
  // Module `si`, `f64`. The `si32` module has `f32` types
  // (and `MoistAir32`).
  pub fn moist_air_enthalpy(
      t_dry_bulb: f64,
      hum_ratio: f64,
  ) -> Result<f64, Error>
  ```

  Modules: `si` and `ip` (`f64`), `si32` and `ip32` (`f32`).

- **Inputs:**

  - `t_dry_bulb` (`f64` (`f32` in `si32`), unit degC (SI); degF (IP)): dry-bulb temperature (the air temperature that an ordinary thermometer shows). Limits: no limit in the code; the tests cover -100 to 200.
  - `hum_ratio` (`f64` (`f32` in `si32`), unit kg/kg (SI); lb/lb (IP)): humidity ratio (kg of water per kg of dry air). Limits: 0 or more.

- **Result:** `Result<f64, Error>`. Enthalpy of moist air per kg of dry air, in J/kg.

- **Errors:**

  - `ErrorKind::NonFinite`: An input is NaN (not a number) or infinite. **Correct:** Give a finite number.
  - `ErrorKind::OutOfRange`: `hum_ratio` is negative or the result overflows. **Correct:** Give a value inside the limits in the Inputs table.

- **Example:**

  ```rust
  use ricemath_psychro::si;

  let value = si::moist_air_enthalpy(25.0, 0.01)?;
  println!("{value}");
  ```

  Printed result:

  ```text
  50625
  ```

- **Method:** It adds the heat of the dry air and the heat of the water vapour.

### `t_dry_bulb_from_enthalpy_and_hum_ratio`

**In plain words:** Tells you the air temperature when you know the heat content and the humidity ratio. Use it to undo a moist-air enthalpy calculation.

- **Call:**

  ```rust
  // Module `si`, `f64`. The `si32` module has `f32` types
  // (and `MoistAir32`).
  pub fn t_dry_bulb_from_enthalpy_and_hum_ratio(
      enthalpy: f64,
      hum_ratio: f64,
  ) -> Result<f64, Error>
  ```

  Modules: `si` and `ip` (`f64`), `si32` and `ip32` (`f32`).

- **Inputs:**

  - `enthalpy` (`f64` (`f32` in `si32`), unit J/kg (SI); Btu/lb (IP)): enthalpy of the moist air (heat content) per kg of dry air. Limits: no limit in the code; the tests cover -60000 to 2400000.
  - `hum_ratio` (`f64` (`f32` in `si32`), unit kg/kg (SI); lb/lb (IP)): humidity ratio (kg of water per kg of dry air). Limits: 0 or more.

- **Result:** `Result<f64, Error>`. Dry-bulb temperature, in degC.

- **Errors:**

  - `ErrorKind::NonFinite`: An input is NaN (not a number) or infinite. **Correct:** Give a finite number.
  - `ErrorKind::OutOfRange`: `hum_ratio` is negative or the result is not finite. **Correct:** Give a value inside the limits in the Inputs table.

- **Example:**

  ```rust
  use ricemath_psychro::si;

  let value =
      si::t_dry_bulb_from_enthalpy_and_hum_ratio(50_000.0, 0.01)?;
  println!("{value}");
  ```

  Printed result:

  ```text
  24.390005855943784
  ```

- **Method:** It solves the enthalpy equation for the temperature.

### `hum_ratio_from_enthalpy_and_t_dry_bulb`

**In plain words:** Tells you the humidity ratio when you know the heat content and the air temperature. Use it to undo a moist-air enthalpy calculation.

- **Call:**

  ```rust
  // Module `si`, `f64`. The `si32` module has `f32` types
  // (and `MoistAir32`).
  pub fn hum_ratio_from_enthalpy_and_t_dry_bulb(
      enthalpy: f64,
      t_dry_bulb: f64,
  ) -> Result<f64, Error>
  ```

  Modules: `si` and `ip` (`f64`), `si32` and `ip32` (`f32`).

- **Inputs:**

  - `enthalpy` (`f64` (`f32` in `si32`), unit J/kg (SI); Btu/lb (IP)): enthalpy of the moist air (heat content) per kg of dry air. Limits: no limit in the code; the tests cover -60000 to 2400000.
  - `t_dry_bulb` (`f64` (`f32` in `si32`), unit degC (SI); degF (IP)): dry-bulb temperature (the air temperature that an ordinary thermometer shows). Limits: no limit in the code; the tests cover -100 to 200.

- **Result:** `Result<f64, Error>`. Humidity ratio, in kg/kg.

- **Errors:**

  - `ErrorKind::NonFinite`: An input is NaN (not a number) or infinite. **Correct:** Give a finite number.
  - `ErrorKind::OutOfRange`: `t_dry_bulb` is so low (below about -1344) that the latent term is not positive, or the result overflows. **Correct:** Give a value inside the limits in the Inputs table.

- **Example:**

  ```rust
  use ricemath_psychro::si;

  let value =
      si::hum_ratio_from_enthalpy_and_t_dry_bulb(50_000.0, 25.0)?;
  println!("{value}");
  ```

  Printed result:

  ```text
  0.009754661432777234
  ```

- **Method:** It solves the enthalpy equation for the humidity ratio.

### `moist_air_volume`

**In plain words:** Tells you how much space moist air takes, for each kg of dry air in it. Use it to size fans and ducts.

- **Call:**

  ```rust
  // Module `si`, `f64`. The `si32` module has `f32` types
  // (and `MoistAir32`).
  pub fn moist_air_volume(
      t_dry_bulb: f64,
      hum_ratio: f64,
      pressure: f64,
  ) -> Result<f64, Error>
  ```

  Modules: `si` and `ip` (`f64`), `si32` and `ip32` (`f32`).

- **Inputs:**

  - `t_dry_bulb` (`f64` (`f32` in `si32`), unit degC (SI); degF (IP)): dry-bulb temperature (the air temperature that an ordinary thermometer shows). Limits: no limit in the code; the tests cover -100 to 200.
  - `hum_ratio` (`f64` (`f32` in `si32`), unit kg/kg (SI); lb/lb (IP)): humidity ratio (kg of water per kg of dry air). Limits: 0 or more.
  - `pressure` (`f64` (`f32` in `si32`), unit Pa (SI); psi (IP)): total air pressure. Limits: above 0; the tests cover 1000 to 1000000.

- **Result:** `Result<f64, Error>`. Volume of moist air per kg of dry air, in m3/kg.

- **Errors:**

  - `ErrorKind::NonFinite`: An input is NaN (not a number) or infinite. **Correct:** Give a finite number.
  - `ErrorKind::OutOfRange`: `hum_ratio` is negative, `pressure` is 0 or below, `t_dry_bulb` is at or below absolute zero, or the result overflows. **Correct:** Give a value inside the limits in the Inputs table.

- **Example:**

  ```rust
  use ricemath_psychro::si;

  let value = si::moist_air_volume(25.0, 0.01, 101_325.0)?;
  println!("{value}");
  ```

  Printed result:

  ```text
  0.8582048108240939
  ```

- **Method:** It applies the ideal gas law to the mix of dry air and water vapour.

### `t_dry_bulb_from_moist_air_volume_and_hum_ratio`

**In plain words:** Tells you the air temperature when you know the volume of the air and the humidity ratio. Use it to undo a moist-air volume calculation.

- **Call:**

  ```rust
  // Module `si`, `f64`. The `si32` module has `f32` types
  // (and `MoistAir32`).
  pub fn t_dry_bulb_from_moist_air_volume_and_hum_ratio(
      volume: f64,
      hum_ratio: f64,
      pressure: f64,
  ) -> Result<f64, Error>
  ```

  Modules: `si` and `ip` (`f64`), `si32` and `ip32` (`f32`).

- **Inputs:**

  - `volume` (`f64` (`f32` in `si32`), unit m3/kg (SI); ft3/lb (IP)): volume of the moist air per kg of dry air. Limits: no limit in the code; the tests cover 0.5 to 1.5.
  - `hum_ratio` (`f64` (`f32` in `si32`), unit kg/kg (SI); lb/lb (IP)): humidity ratio (kg of water per kg of dry air). Limits: 0 or more.
  - `pressure` (`f64` (`f32` in `si32`), unit Pa (SI); psi (IP)): total air pressure. Limits: above 0; the tests cover 1000 to 1000000.

- **Result:** `Result<f64, Error>`. Dry-bulb temperature, in degC.

- **Errors:**

  - `ErrorKind::NonFinite`: An input is NaN (not a number) or infinite. **Correct:** Give a finite number.
  - `ErrorKind::OutOfRange`: `hum_ratio` is negative, `pressure` is 0 or below, or the result is not finite. **Correct:** Give a value inside the limits in the Inputs table.

- **Example:**

  ```rust
  use ricemath_psychro::si;

  let value = si::t_dry_bulb_from_moist_air_volume_and_hum_ratio(
      0.86,
      0.01,
      101_325.0,
  )?;
  println!("{value}");
  ```

  Printed result:

  ```text
  25.62366890286063
  ```

- **Method:** It solves the ideal gas law for the temperature.

### `moist_air_density`

**In plain words:** Tells you the mass of 1 m3 of moist air, water included. Use it to turn an air flow in volume into a flow in mass.

- **Call:**

  ```rust
  // Module `si`, `f64`. The `si32` module has `f32` types
  // (and `MoistAir32`).
  pub fn moist_air_density(
      t_dry_bulb: f64,
      hum_ratio: f64,
      pressure: f64,
  ) -> Result<f64, Error>
  ```

  Modules: `si` and `ip` (`f64`), `si32` and `ip32` (`f32`).

- **Inputs:**

  - `t_dry_bulb` (`f64` (`f32` in `si32`), unit degC (SI); degF (IP)): dry-bulb temperature (the air temperature that an ordinary thermometer shows). Limits: no limit in the code; the tests cover -100 to 200.
  - `hum_ratio` (`f64` (`f32` in `si32`), unit kg/kg (SI); lb/lb (IP)): humidity ratio (kg of water per kg of dry air). Limits: 0 or more.
  - `pressure` (`f64` (`f32` in `si32`), unit Pa (SI); psi (IP)): total air pressure. Limits: above 0; the tests cover 1000 to 1000000.

- **Result:** `Result<f64, Error>`. Density of moist air, in kg/m3.

- **Errors:**

  - `ErrorKind::NonFinite`: An input is NaN (not a number) or infinite. **Correct:** Give a finite number.
  - `ErrorKind::OutOfRange`: `hum_ratio` is negative, `pressure` is 0 or below, `t_dry_bulb` is at or below -273.15, or the result overflows. **Correct:** Give a value inside the limits in the Inputs table.

- **Example:**

  ```rust
  use ricemath_psychro::si;

  let value = si::moist_air_density(25.0, 0.01, 101_325.0)?;
  println!("{value}");
  ```

  Printed result:

  ```text
  1.1768752484970857
  ```

- **Method:** It divides the mass of dry air plus water by the volume of the moist air.

### `sat_air_enthalpy`

**In plain words:** Tells you the heat content of air that is full of water, at a given temperature and pressure. Use it for cooling-coil and drying work.

- **Call:**

  ```rust
  // Module `si`, `f64`. The `si32` module has `f32` types
  // (and `MoistAir32`).
  pub fn sat_air_enthalpy(
      t_dry_bulb: f64,
      pressure: f64,
  ) -> Result<f64, Error>
  ```

  Modules: `si` and `ip` (`f64`), `si32` and `ip32` (`f32`).

- **Inputs:**

  - `t_dry_bulb` (`f64` (`f32` in `si32`), unit degC (SI); degF (IP)): dry-bulb temperature (the air temperature that an ordinary thermometer shows). Limits: -100 to 200.
  - `pressure` (`f64` (`f32` in `si32`), unit Pa (SI); psi (IP)): total air pressure. Limits: above 0; the tests cover 1000 to 1000000.

- **Result:** `Result<f64, Error>`. Enthalpy of saturated air per kg of dry air, in J/kg.

- **Errors:**

  - `ErrorKind::NonFinite`: An input is NaN (not a number) or infinite. **Correct:** Give a finite number.
  - `ErrorKind::OutOfRange`: An input is outside its allowed range. **Correct:** Give a value inside the limits in the Inputs table.
  - `ErrorKind::InconsistentInputs`: The saturation pressure is not below `pressure`. **Correct:** Change the inputs so that they describe a state that can exist.

- **Example:**

  ```rust
  use ricemath_psychro::si;

  let value = si::sat_air_enthalpy(25.0, 101_325.0)?;
  println!("{value}");
  ```

  Printed result:

  ```text
  76306.66020142043
  ```

- **Method:** It finds the saturated humidity ratio, then the moist-air enthalpy at that ratio.

### `standard_atm_pressure`

**In plain words:** Tells you the air pressure of a standard atmosphere at a height above sea level. Use it when you have no barometer reading.

- **Call:**

  ```rust
  // Module `si`, `f64`. The `si32` module has `f32` types
  // (and `MoistAir32`).
  pub fn standard_atm_pressure(altitude: f64) -> Result<f64, Error>
  ```

  Modules: `si` and `ip` (`f64`), `si32` and `ip32` (`f32`).

- **Inputs:**

  - `altitude` (`f64` (`f32` in `si32`), unit m (SI); ft (IP)): height above sea level. Limits: no limit in the code; the tests cover -500 to 10000.

- **Result:** `Result<f64, Error>`. Pressure of the standard atmosphere, in Pa.

- **Errors:**

  - `ErrorKind::NonFinite`: An input is NaN (not a number) or infinite. **Correct:** Give a finite number.
  - `ErrorKind::OutOfRange`: `altitude` is so high that the base of the formula is negative, or the result overflows. **Correct:** Give a value inside the limits in the Inputs table.

- **Example:**

  ```rust
  use ricemath_psychro::si;

  let value = si::standard_atm_pressure(1_000.0)?;
  println!("{value}");
  ```

  Printed result:

  ```text
  89874.51941577366
  ```

- **Method:** It applies the published standard-atmosphere formula for pressure.

### `standard_atm_temperature`

**In plain words:** Tells you the air temperature of a standard atmosphere at a height above sea level. Use it as a default when you have no measured temperature.

- **Call:**

  ```rust
  // Module `si`, `f64`. The `si32` module has `f32` types
  // (and `MoistAir32`).
  pub fn standard_atm_temperature(altitude: f64) -> Result<f64, Error>
  ```

  Modules: `si` and `ip` (`f64`), `si32` and `ip32` (`f32`).

- **Inputs:**

  - `altitude` (`f64` (`f32` in `si32`), unit m (SI); ft (IP)): height above sea level. Limits: no limit in the code; the tests cover -500 to 10000.

- **Result:** `Result<f64, Error>`. Temperature of the standard atmosphere, in degC.

- **Errors:**

  - `ErrorKind::NonFinite`: An input is NaN (not a number) or infinite. **Correct:** Give a finite number.

- **Example:**

  ```rust
  use ricemath_psychro::si;

  let value = si::standard_atm_temperature(1_000.0)?;
  println!("{value}");
  ```

  Printed result:

  ```text
  8.5
  ```

- **Method:** It applies the published standard-atmosphere formula for temperature.

### `station_pressure`

**In plain words:** Tells you the pressure that a barometer shows at your height, when you know the sea-level pressure of a weather report. It is the reverse of `sea_level_pressure`.

- **Call:**

  ```rust
  // Module `si`, `f64`. The `si32` module has `f32` types
  // (and `MoistAir32`).
  pub fn station_pressure(
      sea_level_pressure: f64,
      altitude: f64,
      t_dry_bulb: f64,
  ) -> Result<f64, Error>
  ```

  Modules: `si` and `ip` (`f64`), `si32` and `ip32` (`f32`).

- **Inputs:**

  - `sea_level_pressure` (`f64` (`f32` in `si32`), unit Pa (SI); psi (IP)): pressure reduced to sea level. Limits: no limit in the code; the tests cover 30000 to 110000.
  - `altitude` (`f64` (`f32` in `si32`), unit m (SI); ft (IP)): height above sea level. Limits: no limit in the code; the tests cover -500 to 10000.
  - `t_dry_bulb` (`f64` (`f32` in `si32`), unit degC (SI); degF (IP)): dry-bulb temperature (the air temperature that an ordinary thermometer shows). Limits: no limit in the code; the tests cover -100 to 200.

- **Result:** `Result<f64, Error>`. Pressure at the station, in Pa.

- **Errors:**

  - `ErrorKind::NonFinite`: An input is NaN (not a number) or infinite. **Correct:** Give a finite number.
  - `ErrorKind::OutOfRange`: The mean temperature of the air column, found from `t_dry_bulb` and `altitude`, is at or below absolute zero, or the result overflows. **Correct:** Give a value inside the limits in the Inputs table.

- **Example:**

  ```rust
  use ricemath_psychro::si;

  let value = si::station_pressure(101_325.0, 1_000.0, 25.0)?;
  println!("{value}");
  ```

  Printed result:

  ```text
  90466.67326103094
  ```

- **Method:** It applies the hypsometric formula with the mean temperature of the air column.

### `sea_level_pressure`

**In plain words:** Tells you what the pressure would be at sea level, when you know the pressure at your height. Use it to compare readings from places at different heights.

- **Call:**

  ```rust
  // Module `si`, `f64`. The `si32` module has `f32` types
  // (and `MoistAir32`).
  pub fn sea_level_pressure(
      station_pressure: f64,
      altitude: f64,
      t_dry_bulb: f64,
  ) -> Result<f64, Error>
  ```

  Modules: `si` and `ip` (`f64`), `si32` and `ip32` (`f32`).

- **Inputs:**

  - `station_pressure` (`f64` (`f32` in `si32`), unit Pa (SI); psi (IP)): pressure that a barometer shows at the station. Limits: no limit in the code; the tests cover 30000 to 110000.
  - `altitude` (`f64` (`f32` in `si32`), unit m (SI); ft (IP)): height above sea level. Limits: no limit in the code; the tests cover -500 to 10000.
  - `t_dry_bulb` (`f64` (`f32` in `si32`), unit degC (SI); degF (IP)): dry-bulb temperature (the air temperature that an ordinary thermometer shows). Limits: no limit in the code; the tests cover -100 to 200.

- **Result:** `Result<f64, Error>`. Pressure reduced to sea level, in Pa.

- **Errors:**

  - `ErrorKind::NonFinite`: An input is NaN (not a number) or infinite. **Correct:** Give a finite number.
  - `ErrorKind::OutOfRange`: The mean temperature of the air column, found from `t_dry_bulb` and `altitude`, is at or below absolute zero, or the result overflows. **Correct:** Give a value inside the limits in the Inputs table.

- **Example:**

  ```rust
  use ricemath_psychro::si;

  let value = si::sea_level_pressure(90_000.0, 1_000.0, 25.0)?;
  println!("{value}");
  ```

  Printed result:

  ```text
  100802.31394922058
  ```

- **Method:** It applies the hypsometric formula with the mean temperature of the air column.

### `calc_from_rel_hum`

**In plain words:** Gives you the whole moist-air state in one call, when you know the temperature, the relative humidity and the pressure. Use it when you need many properties at once.

- **Call:**

  ```rust
  // Module `si`, `f64`. The `si32` module has `f32` types
  // (and `MoistAir32`).
  pub fn calc_from_rel_hum(
      t_dry_bulb: f64,
      rel_hum: f64,
      pressure: f64,
  ) -> Result<MoistAir, Error>
  ```

  Modules: `si` and `ip` (`f64`), `si32` and `ip32` (`f32`).

- **Inputs:**

  - `t_dry_bulb` (`f64` (`f32` in `si32`), unit degC (SI); degF (IP)): dry-bulb temperature (the air temperature that an ordinary thermometer shows). Limits: -100 to 200.
  - `rel_hum` (`f64` (`f32` in `si32`), unit 1): relative humidity, as a fraction (0.5 means 50 %). Limits: 0 to 1.
  - `pressure` (`f64` (`f32` in `si32`), unit Pa (SI); psi (IP)): total air pressure. Limits: above 0; the tests cover 1000 to 1000000.

- **Result:** `Result<MoistAir, Error>`. A `MoistAir` state with `hum_ratio`, `t_wet_bulb`, `t_dew_point`, `vap_pres`, `moist_air_enthalpy`, `moist_air_volume` and `degree_of_saturation`. The field `rel_hum` holds your input.

  `MoistAir` (and `MoistAir32` with `f32` fields) is a public struct. It is `#[non_exhaustive]`, so read its fields by name. Its fields are:

  | Field | Unit | Meaning |
  |---|---|---|
  | `hum_ratio` | kg/kg (SI); lb/lb (IP) | Humidity ratio: water mass per dry-air mass. |
  | `t_wet_bulb` | degC (SI); degF (IP) | Wet-bulb temperature. |
  | `t_dew_point` | degC (SI); degF (IP) | Dew-point temperature. |
  | `rel_hum` | 1 | Relative humidity, as a fraction. |
  | `vap_pres` | Pa (SI); psi (IP) | Vapour pressure. |
  | `moist_air_enthalpy` | J/kg (SI); Btu/lb (IP) | Enthalpy of the moist air, per dry-air mass. |
  | `moist_air_volume` | m3/kg (SI); ft3/lb (IP) | Specific volume of the moist air, per dry-air mass. |
  | `degree_of_saturation` | 1 | Humidity ratio over the humidity ratio of saturated air. |

- **Errors:**

  - `ErrorKind::NonFinite`: An input is NaN (not a number) or infinite. **Correct:** Give a finite number.
  - `ErrorKind::OutOfRange`: An input is outside its range, or the dew point of the state is below -100. **Correct:** Give a value inside the limits in the Inputs table.
  - `ErrorKind::InconsistentInputs`: The vapour pressure is not below `pressure`. **Correct:** Change the inputs so that they describe a state that can exist.
  - `ErrorKind::NoConvergence`: The search for the answer does not reach its aim. **Correct:** Change the inputs a little and call again. If the error stays, report the case on the issues page.

- **Example:**

  ```rust
  use ricemath_psychro::si;

  let air = si::calc_from_rel_hum(25.0, 0.5, 101_325.0)?;
  println!("{air:#?}");
  ```

  Printed result:

  ```text
  MoistAir {
      hum_ratio: 0.009881043690749587,
      t_wet_bulb: 17.889342251605253,
      t_dew_point: 13.86397326950961,
      rel_hum: 0.5,
      vap_pres: 1584.6082350718082,
      moist_air_enthalpy: 50321.95880218457,
      moist_air_volume: 0.8580432638526019,
      degree_of_saturation: 0.49205633641982044,
  }
  ```

- **Method:** It calls the single functions in order and collects the results in one state.

### `calc_from_t_dew_point`

**In plain words:** Gives you the whole moist-air state in one call, when you know the temperature, the dew point and the pressure. Use it when you need many properties at once.

- **Call:**

  ```rust
  // Module `si`, `f64`. The `si32` module has `f32` types
  // (and `MoistAir32`).
  pub fn calc_from_t_dew_point(
      t_dry_bulb: f64,
      t_dew_point: f64,
      pressure: f64,
  ) -> Result<MoistAir, Error>
  ```

  Modules: `si` and `ip` (`f64`), `si32` and `ip32` (`f32`).

- **Inputs:**

  - `t_dry_bulb` (`f64` (`f32` in `si32`), unit degC (SI); degF (IP)): dry-bulb temperature (the air temperature that an ordinary thermometer shows). Limits: -100 to 200.
  - `t_dew_point` (`f64` (`f32` in `si32`), unit degC (SI); degF (IP)): dew-point temperature (the temperature at which the air starts to drop water). Limits: -100 to 200, and not above the dry-bulb temperature.
  - `pressure` (`f64` (`f32` in `si32`), unit Pa (SI); psi (IP)): total air pressure. Limits: above 0; the tests cover 1000 to 1000000.

- **Result:** `Result<MoistAir, Error>`. A `MoistAir` state with `hum_ratio`, `t_wet_bulb`, `rel_hum`, `vap_pres`, `moist_air_enthalpy`, `moist_air_volume` and `degree_of_saturation`. The field `t_dew_point` holds your input.

- **Errors:**

  - `ErrorKind::NonFinite`: An input is NaN (not a number) or infinite. **Correct:** Give a finite number.
  - `ErrorKind::OutOfRange`: A temperature is outside -100 to 200, or `pressure` is 0 or below. **Correct:** Give a value inside the limits in the Inputs table.
  - `ErrorKind::InconsistentInputs`: `t_dew_point` is above `t_dry_bulb`, or the saturation pressure at the dew point is not below `pressure`. **Correct:** Change the inputs so that they describe a state that can exist.
  - `ErrorKind::NoConvergence`: The search for the answer does not reach its aim. **Correct:** Change the inputs a little and call again. If the error stays, report the case on the issues page.

- **Example:**

  ```rust
  use ricemath_psychro::si;

  let air = si::calc_from_t_dew_point(25.0, 15.0, 101_325.0)?;
  println!("{air:#?}");
  ```

  Printed result:

  ```text
  MoistAir {
      hum_ratio: 0.010647455293969424,
      t_wet_bulb: 18.503464548374325,
      t_dew_point: 15.0,
      rel_hum: 0.538129159212733,
      vap_pres: 1705.4477944415296,
      moist_air_enthalpy: 52274.3923613871,
      moist_air_volume: 0.8590840785365541,
      degree_of_saturation: 0.5302221109546545,
  }
  ```

- **Method:** It calls the single functions in order and collects the results in one state.

### `calc_from_t_wet_bulb`

**In plain words:** Gives you the whole moist-air state in one call, when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you need many properties at once.

- **Call:**

  ```rust
  // Module `si`, `f64`. The `si32` module has `f32` types
  // (and `MoistAir32`).
  pub fn calc_from_t_wet_bulb(
      t_dry_bulb: f64,
      t_wet_bulb: f64,
      pressure: f64,
  ) -> Result<MoistAir, Error>
  ```

  Modules: `si` and `ip` (`f64`), `si32` and `ip32` (`f32`).

- **Inputs:**

  - `t_dry_bulb` (`f64` (`f32` in `si32`), unit degC (SI); degF (IP)): dry-bulb temperature (the air temperature that an ordinary thermometer shows). Limits: -100 to 200.
  - `t_wet_bulb` (`f64` (`f32` in `si32`), unit degC (SI); degF (IP)): wet-bulb temperature (what a thermometer with a wet cloth on its tip shows). Limits: -100 to 200, and not above the dry-bulb temperature.
  - `pressure` (`f64` (`f32` in `si32`), unit Pa (SI); psi (IP)): total air pressure. Limits: above 0; the tests cover 1000 to 1000000.

- **Result:** `Result<MoistAir, Error>`. A `MoistAir` state with `hum_ratio`, `t_dew_point`, `rel_hum`, `vap_pres`, `moist_air_enthalpy`, `moist_air_volume` and `degree_of_saturation`. The field `t_wet_bulb` holds your input.

- **Errors:**

  - `ErrorKind::NonFinite`: An input is NaN (not a number) or infinite. **Correct:** Give a finite number.
  - `ErrorKind::OutOfRange`: A temperature is outside -100 to 200, `pressure` is 0 or below, or the dew point of the state is below -100. **Correct:** Give a value inside the limits in the Inputs table.
  - `ErrorKind::InconsistentInputs`: `t_wet_bulb` is above `t_dry_bulb`, or a saturation or vapour pressure is not below `pressure`. **Correct:** Change the inputs so that they describe a state that can exist.
  - `ErrorKind::NoConvergence`: The search for the answer does not reach its aim. **Correct:** Change the inputs a little and call again. If the error stays, report the case on the issues page.

- **Example:**

  ```rust
  use ricemath_psychro::si;

  let air = si::calc_from_t_wet_bulb(25.0, 18.0, 101_325.0)?;
  println!("{air:#?}");
  ```

  Printed result:

  ```text
  MoistAir {
      hum_ratio: 0.010017730012246363,
      t_wet_bulb: 18.0,
      t_dew_point: 14.072239248051606,
      rel_hum: 0.5068069530460323,
      vap_pres: 1606.180942776788,
      moist_air_enthalpy: 50670.167206197606,
      moist_air_volume: 0.8582288888221503,
      degree_of_saturation: 0.4988630435551578,
  }
  ```

- **Method:** It calls the single functions in order and collects the results in one state.

---

### Batch functions and SIMD

The `batch` module calculates six functions over slices, with no allocation.
Select the units with `Units::Si` or `Units::Ip`.
Give input slices of `f64` and your own output slice of `Result<f64, Error>`.
The units are the same as for the scalar functions.
The results have the same bits as the scalar results.

Statistics in the same pass: each `_values` function has a `_values_stats` form, for example `batch::moist_air_enthalpy_values_stats`. It takes a `Store` (the optional result column and the optional status column), a first row number and a `batch::bulk::BulkStatistics` with any of: a summary (count, failed rows, mean, standard deviation, smallest and largest with their row), counts below and above limits, a histogram, and a summary for each group. With `Store::default()` the result column is not stored and the call allocates nothing. The first row number lets a file read in chunks keep correct row numbers; use the same statistics over the chunks. Statistics from threads can be merged with the `merge` methods of `bulk`. See the [bulk data guide](docs/guide/bulk-data.md). The statistics describe the results of the formula, not the uncertainty of the inputs. A failed row is counted and left out. A percentile from a histogram is a range between two bin edges. Without statistics the `_values` functions are unchanged. R (`psychro_bulk`), MATLAB and Octave (`ricemath_psychro_bulk`) and Fortran (`psychro_bulk_moist_air_enthalpy_si` and five more) give the same statistics as optional arguments and have a merge function; C#, Go (the C bridge) and Java also offer the six functions in SI and IP, with named statistics and native merge; see the guide for `BulkStatistics.Bulk`, `BulkWithStatistics` and `BulkStatistics.bulkWithStatistics`. JavaScript (wasm) offers `psy.bulk` with optional statistics and `psy.statistics` with native merge; see the guide. Ada, Perl, COBOL and Excel do not have them yet.

- `batch::batch_kernel`: returns Kernel name (`&'static str`, no units); inputs None. Reports the active lane kernel.
- `batch::moist_air_enthalpy`: returns Enthalpy lanes (J/kg / Btu/lb); inputs Units, dry bulb (degC / degF), humidity ratio (kg/kg / lb/lb), output. Same scalar input rules.
- `batch::t_dry_bulb_from_enthalpy_and_hum_ratio`: returns Dry-bulb lanes (degC / degF); inputs Units, enthalpy (J/kg / Btu/lb), humidity ratio (kg/kg / lb/lb), output. Inverts enthalpy per lane.
- `batch::moist_air_volume`: returns Volume lanes (m³/kg / ft³/lb); inputs Units, dry bulb (degC / degF), humidity ratio (kg/kg / lb/lb), pressure (Pa / psi), output. Specific volume per dry-air mass.
- `batch::moist_air_density`: returns Density lanes (kg/m³ / lb/ft³); inputs Units, dry bulb (degC / degF), humidity ratio (kg/kg / lb/lb), pressure (Pa / psi), output. Total moist-air mass per volume.
- `batch::dry_air_density`: returns Density lanes (kg/m³ / lb/ft³); inputs Units, dry bulb (degC / degF), pressure (Pa / psi), output. Dry-air mass per volume.
- `batch::hum_ratio_from_vap_pres`: returns Humidity-ratio lanes (kg/kg / lb/lb); inputs Units, vapour pressure (Pa / psi), total pressure (Pa / psi), output. Converts partial pressure per lane.

Each batch function returns `Result<(), BatchError>` for the shape of the slices.
All slice lengths must be equal.
If they are not equal, the function returns `BatchError::LengthMismatch` and writes no output.
Each output element receives its own result or scalar `Error`.

Each of the six names also has a `_values` form, such as
`batch::moist_air_enthalpy_values`. Pass the same inputs, then `&mut [f64]`
for values and `&mut [i32]` for statuses. All slices must have equal lengths.
The input and result units are those listed above. A good lane has status 0.
A failed lane has NaN and the kind code (1 range, 2 inconsistent inputs,
3 no convergence, 4 nonfinite) plus 256 times the one-based input position.
A shape error writes neither output. Empty slices succeed.

```rust
use ricemath_psychro::batch::{self, Units};
let (mut out, mut status) = ([0.0; 2], [-1; 2]);
let dry_bulb_temperatures = [20.0, f64::NAN];
let humidity_ratios = [0.01, 0.01];
batch::moist_air_enthalpy_values(
    Units::Si,
    &dry_bulb_temperatures,
    &humidity_ratios,
    &mut out,
    &mut status,
).unwrap();
println!("{:.2} {}", out[0], status[0]);
println!("{} {}", out[1].is_nan(), status[1]);
```

```text
45502.00 0
true 260
```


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
See [the batch benchmarks and the steps to run them](https://github.com/ricemath/ricemath-psychro/blob/main/docs/benchmarks.md).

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

Read the [specifications](https://github.com/ricemath/ricemath-psychro/blob/main/spec/psychro/) and the module rustdoc for the exact domains.
Saturation pressure needs a temperature from −100 to 200 degC (−148 to 392 degF).
The calls that depend on saturation pressure have the same limit.
Other temperature functions have their own rules.
A dew-point calculation can reject zero or very low humidity, although the humidity is in its range.
The cause is a dew point below the supported saturation-pressure range.
The crate rejects negative humidity ratios.
Applicable calculations raise nonnegative humidity ratios below `1e-7` to `1e-7`.
Specific humidity must be below 1.
The specs record these rules and the exceptions.

## Number types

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

All numerical functions are available in `no_std` through `core`, `libm` and `ricemath-core`.
`Error` implements `Display` with and without `std`.
It implements `std::error::Error` only with the default `std` feature.
Your firmware must supply the entry point and the panic handler.
[tools/no-std-check](https://github.com/ricemath/ricemath-psychro/blob/main/tools/no-std-check/) shows use without an allocator.

### Function forms

Each function `name` takes `f64` numbers. The form `name_f32` takes `f32` numbers and rounds its result one time. The form `name_u` takes measured numbers, each with a standard deviation. The form `name_ratio` takes integers and exact ratios.

The `_ratio` result is exact only when the inputs are exact. It is an `f64`, so it is rounded one time when it is returned. An integer that `f64` cannot hold, such as a 64-bit integer above 2^53, is an error and is not rounded. The list in [docs/number-forms.tsv](docs/number-forms.tsv) shows which forms each function has.

```rust
use ricemath_psychro::si;

// f64 form: 1.1839581498317484
let f64_form = si::dry_air_density(25.0, 101_325.0)?;
// f32 form: 1.1839582
let f32_form = si::dry_air_density_f32(25.0_f32, 101_325.0_f32)?;
// ratio form: 1.1839581498317484
let ratio_form = si::dry_air_density_ratio(25_i64, 101_325_i64)?;
assert!(f64_form > 0.0 && f32_form > 0.0 && ratio_form > 0.0);
Ok::<(), ricemath_psychro::Error>(())
```

```rust
use ricemath_psychro::si;
use ricemath_psychro::uncertain::Measured;

// measured form: value 3169.2164701436163
let p = si::sat_vap_pres_u(Measured::new(25.0, 0.1).unwrap()).unwrap();
assert!(p.value > 0.0);

```

## Numbers with an uncertainty

Without uncertainty nothing changes: the plain call keeps its type, result bits and speed, with no new argument and nothing more to install.

| Plain call | Call with an uncertainty |
|---|---|
| `si::sat_vap_pres(25.0)?` | `si::sat_vap_pres_u(Measured::new(25.0, 0.1)?)?` |

Use `ricemath_psychro::Measured` for a value and standard deviation. See [numbers with an uncertainty](docs/guide/numbers-with-an-uncertainty.md) for examples, warnings and correlated inputs.

## Accuracy

The project compares the results of each function with reference results.
The reference results come from a calculation with 50 digits, from PsychroLib (another implementation of the same formulas), from published tables and, for five functions, from CoolProp (another model).
All 10,404 comparisons pass.
The largest relative error against the 50-digit calculation is 1.00e+00. [The measured errors](https://github.com/ricemath/ricemath-psychro/blob/main/docs/accuracy-measured.md) list each function and each output.
This measures how well the code follows the formulas (numerical accuracy).
It does not measure how well the formulas follow the real air (model accuracy).
The 50-digit calculation uses the same published coefficients, so it does not check them.
The comparisons with tables and CoolProp are a few rows each. They do not show general coverage of the model.
See [the specs](https://github.com/ricemath/ricemath-psychro/blob/main/spec/psychro/) for the limits of each function. The technical notes at the end of this page give the counts.

## Sources

The formulas and the coefficients follow PsychroLib (MIT licence).
The project read PsychroLib (the Python file) and its paper by Meyer and Thevenard (2019, JOSS 4(33), 1137).
The dew point and the wet bulb are found by bisection (the search method in the list above).
The project read no GPL or LGPL source.
[PROVENANCE.md](https://github.com/ricemath/ricemath-psychro/blob/main/PROVENANCE.d/_frame.md) has the sources, the commit, the licences and what was read, in a table.
Each [spec](https://github.com/ricemath/ricemath-psychro/blob/main/spec/psychro/) has the locator and the read state of each source.

See also: ASHRAE Handbook, Fundamentals (2017), ch. 1. Further reading only. Nobody on this project has read the handbook. Its equation numbers come from PsychroLib and are written "as cited by PsychroLib".
See also: ASHRAE Handbook, Fundamentals (2009), ch. 1. Further reading only.
See also: Oke, T. R., Boundary Layer Climates (1987). Further reading only.
See also: Hess, Introduction to Theoretical Meteorology (1959); Stull, Meteorology for Scientists and Engineers, 2nd edition (2000). Further reading only.

## Release notes

Newest first. [CHANGELOG.md](https://github.com/ricemath/ricemath-psychro/blob/main/CHANGELOG.d/_frame.md) has the full list.

### Unreleased

- The fast batch calculations can use SIMD (several numbers in one CPU step). This is an opt-in feature named `simd`. The default build does not use it, and the crate still has no unsafe code in the default build.

### 0.1.1 - 2026-12-08

- A README written for users of the crate.

### 0.1.0 - 2026-12-08

First release of the crate on crates.io.

- 45 psychrometric functions. Each one exists in SI units (module `si`) and, where it makes sense, in IP units (module `ip`). The modules `si32` and `ip32` do the same with `f32` numbers.
- No unsafe code in the default build, no global state, and no function panics on any input.
- An error tells you its kind (`out_of_range`, `inconsistent_inputs`, `no_convergence` or `non_finite`) and the name of the input that caused it.
- 10,404 test cases over the 45 functions all pass. The measured accuracy is in [docs/accuracy-measured.md](https://github.com/ricemath/ricemath-psychro/blob/main/docs/accuracy-measured.md).
- Known limit: the formulas and coefficients follow PsychroLib (MIT licence). The Sources section explains what the project read.
- Known limit: for a state whose wet bulb would be above the boiling point of the pressure (for example dry bulb 200 degC, humidity ratio 0.2, 101325 Pa), `t_wet_bulb_from_hum_ratio` and the functions that use it give the same result as PsychroLib 2.5.0 (199.99974 degC in that example). The result is not physical there. There is no cap on purpose.
- This is an alpha release. A qualified person must check the result.
- See also: ASHRAE Handbook, Fundamentals (2017), ch. 1. Further reading only. ASHRAE does not certify, approve or endorse this release.

## Help

Ask a question or report a fault on [the issues page](https://github.com/ricemath/ricemath-psychro/issues).

## Technical notes

The [validation report](https://github.com/ricemath/ricemath-psychro/blob/main/validation-report.json) is dated 2026-11-29. It records these results for the `f64` fixtures:

- 10,404 fixture rows, all passing, zero failures, 103 fixture files and 45 scalar functions.
- Route O: 4,492 rows from an independent 50-digit oracle of the same formulas.
- Route X: 4,486 rows from PsychroLib, a separate implementation.
- Routes I (884 inverse rows), L (38 limit rows) and U (354 SI/IP rows) check relationships with oracle expected values.
- Routes T (74 table rows) and M (76 CoolProp rows) compare reference data or another model, where available.

The counts for routes T and M are report rows. They do not show general coverage of the model.

The [bibliography](https://github.com/ricemath/ricemath-psychro/blob/main/docs/bibliography/README.md) names the source of each function.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-psychro/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-psychro/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
