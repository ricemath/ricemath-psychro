# Go package psychro

## Status

The pure Go port is ready for its first tag `go/v0.1.2`. The install command below works after the owner makes that tag.

| Part | Content | Status |
|---|---|---|
| 1 | Module, states, errors and fixture reader | done |
| 2 | Fixture replay | done |
| 3 | Rust-compatible elementary math | done |
| 4 | Temperature, vapour pressure and dew point | done |
| 5 | Humidity ratio and specific humidity | done |
| 6 | Wet bulb and saturation | done |
| 7 | Air, atmosphere and state bundles | done |
| 8 | Single precision and this document | done |
| 9 | cgo package and Rust bit comparison on every fixture row | done |

## Use

The module path is `ricemath.com/psychro`; the package name is `psychro`. It requires Go 1.24 or newer and uses only the standard library. It has no third-party module dependencies, unsafe code or cgo requirement.

Install it from the module proxy:

```sh
go get ricemath.com/psychro@latest
```

See [go/README.md](../go/README.md) and [go/INSTALL.md](../go/INSTALL.md) for more.

Import the package as:

```go
import "ricemath.com/psychro"
```

## API

Rust `si::x` becomes Go `psychro.SI.X`; `ip::x` becomes `psychro.IP.X`. Rust `si32` and `ip32` become `psychro.SI32` and `psychro.IP32`. The four temperature conversions are package functions, with a `32` suffix for float32. Other functions are methods with the same names on both precisions. Each call returns a value and an `error`; check the error before using the value.

SI units are degC, Pa, kg, m and J. IP units are degF, psi, lb, ft and Btu. Humidity ratio is water mass per dry-air mass; specific humidity is water mass per moist-air mass. Relative humidity is a fraction, not a percentage. Enthalpy and specific volume use dry-air mass. Temperature conversions use K and degR where named. Parameter units and domains are in the [Rust API inventory](../README.md#find-a-function-and-its-units) and the [specs](../spec/psychro/).

| Rust name | Go name | Rust name | Go name |
|---|---|---|---|
| `calc_from_rel_hum` | `CalcFromRelHum` | `calc_from_t_dew_point` | `CalcFromTDewPoint` |
| `calc_from_t_wet_bulb` | `CalcFromTWetBulb` | `degree_of_saturation` | `DegreeOfSaturation` |
| `dry_air_density` | `DryAirDensity` | `dry_air_enthalpy` | `DryAirEnthalpy` |
| `dry_air_volume` | `DryAirVolume` | `hum_ratio_from_enthalpy_and_t_dry_bulb` | `HumRatioFromEnthalpyAndTDryBulb` |
| `hum_ratio_from_rel_hum` | `HumRatioFromRelHum` | `hum_ratio_from_specific_hum` | `HumRatioFromSpecificHum` |
| `hum_ratio_from_t_dew_point` | `HumRatioFromTDewPoint` | `hum_ratio_from_t_wet_bulb` | `HumRatioFromTWetBulb` |
| `hum_ratio_from_vap_pres` | `HumRatioFromVapPres` | `moist_air_density` | `MoistAirDensity` |
| `moist_air_enthalpy` | `MoistAirEnthalpy` | `moist_air_volume` | `MoistAirVolume` |
| `rel_hum_from_hum_ratio` | `RelHumFromHumRatio` | `rel_hum_from_t_dew_point` | `RelHumFromTDewPoint` |
| `rel_hum_from_t_wet_bulb` | `RelHumFromTWetBulb` | `rel_hum_from_vap_pres` | `RelHumFromVapPres` |
| `sat_air_enthalpy` | `SatAirEnthalpy` | `sat_hum_ratio` | `SatHumRatio` |
| `sat_vap_pres` | `SatVapPres` | `sea_level_pressure` | `SeaLevelPressure` |
| `specific_hum_from_hum_ratio` | `SpecificHumFromHumRatio` | `standard_atm_pressure` | `StandardAtmPressure` |
| `standard_atm_temperature` | `StandardAtmTemperature` | `station_pressure` | `StationPressure` |
| `t_celsius_from_t_kelvin` | `TCelsiusFromTKelvin` / `TCelsiusFromTKelvin32` (package functions) | `t_dew_point_from_hum_ratio` | `TDewPointFromHumRatio` |
| `t_dew_point_from_rel_hum` | `TDewPointFromRelHum` | `t_dew_point_from_t_wet_bulb` | `TDewPointFromTWetBulb` |
| `t_dew_point_from_vap_pres` | `TDewPointFromVapPres` | `t_dry_bulb_from_enthalpy_and_hum_ratio` | `TDryBulbFromEnthalpyAndHumRatio` |
| `t_dry_bulb_from_moist_air_volume_and_hum_ratio` | `TDryBulbFromMoistAirVolumeAndHumRatio` | `t_fahrenheit_from_t_rankine` | `TFahrenheitFromTRankine` / `TFahrenheitFromTRankine32` (package functions) |
| `t_kelvin_from_t_celsius` | `TKelvinFromTCelsius` / `TKelvinFromTCelsius32` (package functions) | `t_rankine_from_t_fahrenheit` | `TRankineFromTFahrenheit` / `TRankineFromTFahrenheit32` (package functions) |
| `t_wet_bulb_from_hum_ratio` | `TWetBulbFromHumRatio` | `t_wet_bulb_from_rel_hum` | `TWetBulbFromRelHum` |
| `t_wet_bulb_from_t_dew_point` | `TWetBulbFromTDewPoint` | `vap_pres_from_hum_ratio` | `VapPresFromHumRatio` |
| `vap_pres_from_rel_hum` | `VapPresFromRelHum` | `vap_pres_from_t_dew_point` | `VapPresFromTDewPoint` |
| `vapor_pressure_deficit` | `VaporPressureDeficit` |  |  |

`MoistAir` holds eight float64 fields: `HumRatio`, `TWetBulb`, `TDewPoint`, `RelHum`, `VapPres`, `MoistAirEnthalpy`, `MoistAirVolume` and `DegreeOfSaturation`. `MoistAir32` holds the same fields as float32. The three `CalcFrom` methods return these state types. `MoistAir.To32` rounds every field once. A supplied humidity measurement is preserved in its matching state field.

`Error` has `Kind ErrorKind` and `Input string`. The kinds `OutOfRange`, `InconsistentInputs`, `NoConvergence` and `NonFinite` have matching sentinels `ErrOutOfRange`, `ErrInconsistentInputs`, `ErrNoConvergence` and `ErrNonFinite`. Use `errors.Is` to test a sentinel, including through wrapped errors, and `errors.As` to read the `*psychro.Error` details. The example below shows both.

## Results and bits

The Go code takes the same steps as the Rust code. `exp`, `log` and `pow` are ports of libm 0.2.16 in `go/internal/libm`, because Go's `math` functions differ in their last bits. Products that feed a sum are written `float64(x*y) + z`, so no architecture fuses them into an FMA. These choices preserve the Rust results' bits on every platform by design; part 9 will prove bit equality on every fixture row through the cgo package. Cross builds check compilation, not execution on those platforms.

SI32 and IP32 widen each float32 input to float64, compute with the float64 API, then round each successful output once to float32. Errors pass through unchanged. A float32 input such as 0.1 widens to its exact binary32 value, which differs from the binary64 value 0.1. Final rounding can overflow to infinity or underflow to zero.

## Tests

Run `go test -race ./...` from `go/`. The replay checks every route of every fixture using `wasm/replay-config.json` and the tolerances specified there or in each row. `TestSingleIsWidenedAndRoundedOnce` checks every fixture row against the float64 API at widened float32 inputs, compares all result bits and errors, and covers non-finite inputs, signed zero, overflow and underflow.

The Go steps of `tools/gate.sh` build and vet, check standard-library-only dependencies, check gofumpt and goimports formatting, run staticcheck and golangci-lint when installed, and run race tests and benchmarks once. Cross builds cover linux/arm64, darwin/arm64, windows/amd64, js/wasm and big-endian linux/s390x, with vet on s390x.

## cgo package

The optional package `ricemath.com/psychro/cgo` (package name `psychrocgo`) calls the Rust code through the C library of `capi/`. It needs cgo and a C compiler. Build the static library first:

```sh
cargo build --release -p ricemath-psychro-capi
```

`Call` and `Call32` call any function of the C replay table by name and unit; `*CallError` carries the error kind and the index of the input at fault, and matches the `psychro` sentinels with `errors.Is`. With `CGO_ENABLED=0` only the package comment is built.

`TestPureGoHasTheRustBits` in `go/cgo` reads every fixture row and checks that the pure Go result has exactly the bits of the C library result, for both units and both precisions, or that both give an error of the same kind and input. A second test calls `Call` from 8 goroutines.

Benchmarks (`cd go && go test -run '^$' -bench . ./cgo/`) at 25 degC, 0.5 and 101325 Pa. One run on an Intel Xeon E5-2650 v4 CPU gave:

| Benchmark | ns/op |
|---|---|
| `BenchmarkSatVapPresGo` | 80.16 |
| `BenchmarkSatVapPresCgo` | 239.6 |
| `BenchmarkTWetBulbFromRelHumGo` | 14454 |
| `BenchmarkTWetBulbFromRelHumCgo` | 11712 |

Choose the pure Go package `psychro` by default: it needs no C compiler or Rust build, cross-compiles, and has the same bits. A cgo call has a fixed cost for the Go to C switch, so use `psychrocgo` only when you want the Rust code itself.

## Example

These snippets run inside functions with imports of `errors`, `fmt` and `ricemath.com/psychro` (package `psychro`). `go/example_test.go` executes them; `TestDocsGoHoldsTheExample` checks the marked code and output against this document.

```go
air, err := psychro.SI.CalcFromRelHum(25, 0.5, 101325)
if err != nil {
	panic(err)
}
fmt.Printf("humidity ratio %.10g kg/kg, wet bulb %.10g degC, dew point %.10g degC\n", air.HumRatio, air.TWetBulb, air.TDewPoint)
fmt.Printf("enthalpy %.10g J/kg, volume %.10g m3/kg\n", air.MoistAirEnthalpy, air.MoistAirVolume)
```

```go
_, err := psychro.SI.TDewPointFromRelHum(25, 1.5)
fmt.Printf("out of range: %t\n", errors.Is(err, psychro.ErrOutOfRange))
var detail *psychro.Error
if errors.As(err, &detail) {
	fmt.Printf("kind %s, input %s\n", detail.Kind, detail.Input)
}
```

<!-- expected output of go/example_test.go -->
```text
humidity ratio 0.009881043691 kg/kg, wet bulb 17.88934225 degC, dew point 13.86397327 degC
enthalpy 50321.9588 J/kg, volume 0.8580432639 m3/kg
out of range: true
kind out_of_range, input rel_hum
```

## Numbers with an uncertainty

Plain calls do not change: same signature, same result bits, no new argument. A caller who does not want uncertainty needs nothing from this section.

For a measured input, use the function with `U` at the end of its name. Each input is one `Measured` (value and standard deviation), in the order of the plain function. The result holds the value (the same bits as the plain call), the standard deviation and the gradient.

```go
plain, _ := psychro.SI.VapPresFromRelHum(25, 0.5)
measured, err := psychro.SI.VapPresFromRelHumU(
	psychro.Measured{Value: 25, StdDev: 0.2},
	psychro.Measured{Value: 0.5, StdDev: 0.02},
)
if err != nil {
	panic(err)
}
fmt.Println(plain, measured.Value, measured.StdDev)
```

The ending `Propagate` takes slices of values and standard deviations and a correlation matrix (nil means no link between inputs). The variance of a result is the sum over i and j of g[i] g[j] u[i] u[j] r[i][j]. A standard deviation of 0 is an exact input. A negative, infinite or NaN standard deviation gives a `*StdDevError`, and a bad matrix gives a `*CorrelationError`.

When nominal +/- 2 standard deviations of an input leaves its range, or the point is near a place where the formula changes, `err` is nil and the `Warning` field names the input; `String` shows it. An output that is not available (a jump, for example the wet bulb near freezing in `CalcFromRelHumU`) has NaN and an `Err` field (`*UnavailableError`). A function with one output returns that error.

The method is first order. Near a corner, the larger +/- is given with a `near_limit` warning.
See [numbers with an uncertainty](https://github.com/ricemath/ricemath-psychro/blob/main/docs/guide/numbers-with-an-uncertainty.md) for the same terms and worked examples in each language.

## Comfort indices and air processes

The files `go/comfort.go` and `go/process.go` translate the Rust modules `comfort` and `process`. Each function takes plain numbers and returns the value and an error. Errors match `ErrOutOfRange`, `ErrNonFinite` and `ErrInconsistentInputs` with `errors.Is`. A result with several values is a struct. Relative humidity is a fraction from 0 to 1.

The plain call comes first:

```go
v, err := psychro.HeatIndexF(90.0, 0.85) // 117.47 degF
```

The comfort functions do not allocate. These functions have a 32-bit form with the suffix `32`: all comfort functions. `go/comfort_process_test.go` replays `tests/fixtures/comfort/comfort.tsv` and `tests/fixtures/process/si_process.jsonl` with the tolerance of the Rust tests, and tests invalid inputs. The `_u` forms are `HeatIndexFU`, `HeatIndexCU`, `WindChillFU`, `WindChillCU`, `HumidexU`, `HumidexFromRHU`, `System.MixStreamsU` and `System.CoilLoadsU`. The inputs are `Measured` and are independent. `fitUncertainty` is a plain number, 0 for none. An invalid input gives the usual error, and a bad standard deviation gives a `*StdDevError`. `go/comfort_uncertain_test.go` replays the `_u` rows of the same file.
