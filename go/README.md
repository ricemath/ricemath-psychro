# psychro

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/psychro.svg)](https://pkg.go.dev/ricemath.com/psychro)

Package `psychro` calculates the properties of moist air: humidity ratio, wet bulb, dew point, vapour pressure, enthalpy and volume. It is a port of the Rust crate of this repository.

## Install

```sh
go get ricemath.com/psychro@latest
```

The module needs Go 1.24 or newer. It needs no cgo and no other module.

## Example

```go
package main

import (
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	air, err := psychro.SI.CalcFromRelHum(25, 0.5, 101325)
	if err != nil {
		panic(err)
	}
	fmt.Printf("humidity ratio %.10g kg/kg, wet bulb %.10g degC, dew point %.10g degC\n", air.HumRatio, air.TWetBulb, air.TDewPoint)
	fmt.Printf("enthalpy %.10g J/kg, volume %.10g m3/kg\n", air.MoistAirEnthalpy, air.MoistAirVolume)
}
```

Output:

```text
humidity ratio 0.009881043691 kg/kg, wet bulb 17.88934225 degC, dew point 13.86397327 degC
enthalpy 50321.9588 J/kg, volume 0.8580432639 m3/kg
```

## Functions

Rust `si::x` becomes `psychro.SI.X`. Rust `ip::x` becomes `psychro.IP.X`. `psychro.SI32` and `psychro.IP32` are the single-precision systems.

| Name | Use |
|---|---|
| `SI`, `IP` | The unit systems. Other functions are methods of these values. |
| `SI32`, `IP32` | The same systems in single precision. |
| `CalcFromRelHum`, `CalcFromTDewPoint`, `CalcFromTWetBulb` | Return a full `MoistAir` state from one humidity measurement. |
| `SatVapPres`, `SatHumRatio`, `SatAirEnthalpy` | Saturation values at a dry-bulb temperature. |
| `HumRatioFromRelHum`, `HumRatioFromTDewPoint`, `HumRatioFromTWetBulb`, `HumRatioFromVapPres`, `HumRatioFromSpecificHum`, `HumRatioFromEnthalpyAndTDryBulb` | Humidity ratio. |
| `RelHumFromHumRatio`, `RelHumFromTDewPoint`, `RelHumFromTWetBulb`, `RelHumFromVapPres` | Relative humidity. |
| `TDewPointFromHumRatio`, `TDewPointFromRelHum`, `TDewPointFromTWetBulb`, `TDewPointFromVapPres` | Dew-point temperature. |
| `TWetBulbFromHumRatio`, `TWetBulbFromRelHum`, `TWetBulbFromTDewPoint` | Wet-bulb temperature. |
| `TDryBulbFromEnthalpyAndHumRatio`, `TDryBulbFromMoistAirVolumeAndHumRatio` | Dry-bulb temperature. |
| `VapPresFromHumRatio`, `VapPresFromRelHum`, `VapPresFromTDewPoint` | Vapour pressure. |
| `DryAirDensity`, `DryAirEnthalpy`, `DryAirVolume`, `MoistAirDensity`, `MoistAirEnthalpy`, `MoistAirVolume` | Density, enthalpy and volume. |
| `DegreeOfSaturation`, `SpecificHumFromHumRatio`, `VaporPressureDeficit` | Other humidity measures. |
| `StandardAtmPressure`, `StandardAtmTemperature`, `SeaLevelPressure`, `StationPressure` | Atmosphere and pressure. |
| `TCelsiusFromTKelvin`, `TKelvinFromTCelsius`, `TFahrenheitFromTRankine`, `TRankineFromTFahrenheit` | Temperature conversions. These are package functions. Add the suffix `32` for float32. |
| `MoistAir`, `MoistAir32` | Types for a full state. |
| `Error`, `ErrorKind` | Types of the error. |

## Errors

Each call returns a value and an `error`. Check the error before you use the value. The kinds are `OutOfRange`, `InconsistentInputs`, `NoConvergence` and `NonFinite`. They match the sentinels `ErrOutOfRange`, `ErrInconsistentInputs`, `ErrNoConvergence` and `ErrNonFinite`. Use `errors.Is` to test a sentinel. Use `errors.As` to read the `*psychro.Error` with its `Kind` and `Input`.

## Accuracy

The Go code takes the same steps as the Rust code. The functions `exp`, `log` and `pow` are ports of libm 0.2.16 in `go/internal/libm`, because the `math` functions of Go differ in their last bits. A product that feeds a sum is written `float64(x*y) + z`, so no architecture makes an FMA. These choices keep the bits of the Rust results on every platform by design. The tests replay every route of every fixture row.

`SI32` and `IP32` widen each float32 input to float64. They compute with the float64 functions. They round each result once to float32.

## Versions

Each release is the git tag `go/vX.Y.Z`, for example `go/v0.1.0`. The version is the version of the Rust crate. Version v0 makes no stability promise. See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/psychro
- https://github.com/ricemath/ricemath-psychro/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
