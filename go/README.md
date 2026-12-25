# psychro, for Go

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/psychro.svg)](https://pkg.go.dev/ricemath.com/psychro)

**Languages:** [Rust](https://github.com/ricemath/ricemath-psychro/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-psychro/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-psychro/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-psychro/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-psychro/blob/main/docs/c-api.md) | [Ada](https://github.com/ricemath/ricemath-psychro/blob/main/docs/ada.md) | [Excel](https://github.com/ricemath/ricemath-psychro/blob/main/docs/excel.md) | [R](https://github.com/ricemath/ricemath-psychro/blob/main/r/README.md) | [COBOL](https://github.com/ricemath/ricemath-psychro/blob/main/cobol/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-psychro/blob/main/csharp/README.md) | [Perl](https://github.com/ricemath/ricemath-psychro/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-psychro/blob/main/java/README.md) | [Fortran](https://github.com/ricemath/ricemath-psychro/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-psychro/blob/main/docs/matlab.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#kotlin) | [PHP (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#vb)

Air always holds some water. `ricemath-psychro` is a library that does the sums about air and the water in it. These sums have the name psychrometrics. You give the library a few facts, such as the air temperature and the relative humidity. It gives you other facts, such as the temperature at which water starts to drop out of the air. People who design heating and cooling systems use it, and so do people who work on weather, greenhouses and drying rooms. For example, a room is at 25 degrees Celsius with 50 % relative humidity. Water starts to drop on any surface in that room that is colder than 13.9 degrees Celsius, so you know if a cold pipe will get wet.

Package `psychro` is the Go form of `ricemath-psychro`. It has 45 functions for moist air, in SI and IP units, in double and single precision. It uses the Go standard library only. It needs no cgo and no other module.

## Install

Install the module with `go get ricemath.com/psychro@v0.1.2`. To build it from a checkout instead:

```sh
git clone https://github.com/ricemath/ricemath-psychro
cd ricemath-psychro/go
go test ./...
```

To use the checkout in your own program, run these commands in the folder of your module. Change the path to your checkout:

```sh
go mod edit -require=ricemath.com/psychro@v0.0.0
go mod edit -replace=ricemath.com/psychro=../ricemath-psychro/go
```

- Go version: 1.24 or newer.
- Platforms: the code is pure Go, so it builds on any platform that Go supports. The checks build it for linux/amd64, linux/arm64, darwin/arm64, windows/amd64, js/wasm and linux/s390x (big-endian). The tests run on linux/amd64.
- Import line: `import psychro "ricemath.com/psychro"`

## Quick start

This program gets a result. It finds the humidity ratio, wet-bulb temperature, dew point, enthalpy and volume of air at 25 degC, 50 % relative humidity and 101325 Pa:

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

This program shows an error. A relative humidity of 1.5 is not allowed, because relative humidity is a fraction from 0 to 1:

```go
package main

import (
	"errors"
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	_, err := psychro.SI.TDewPointFromRelHum(25, 1.5)
	fmt.Printf("out of range: %t\n", errors.Is(err, psychro.ErrOutOfRange))
	var detail *psychro.Error
	if errors.As(err, &detail) {
		fmt.Printf("kind %s, input %s\n", detail.Kind, detail.Input)
	}
}
```

Output:

```text
out of range: true
kind out_of_range, input rel_hum
```

## Functions

`psychro.SI` and `psychro.IP` are the two unit systems. Each function below is a method of these values, except the four temperature conversions. Those are package functions. `psychro.SI32` and `psychro.IP32` are the same systems in single precision.

- SI units are degC, Pa, kg, m and J.
- IP units are degF, psi, lb, ft and Btu.
- Relative humidity is a fraction, not a percentage. 0.5 means 50 %.
- The tables below give SI units. The IP form of a function takes degF, psi, lb and ft in the same places.

Words to know:

- **Dry-bulb temperature**: the air temperature that an ordinary thermometer shows.
- **Wet-bulb temperature**: the temperature that a thermometer shows when a wet cloth covers its tip.
- **Dew point**: the temperature at which air is full of water. Below it, water drops out of the air.
- **Humidity ratio**: the mass of water in the air, for each unit of mass of dry air.
- **Specific humidity**: the mass of water in the air, for each unit of mass of moist air.
- **Vapour pressure**: the part of the air pressure that the water vapour makes.
- **Enthalpy**: the heat content of the air, for each kg of dry air.
- **Saturation**: the state of air that holds all the water it can hold.

| Function | Use |
|---|---|
| [`TKelvinFromTCelsius`](#tkelvinfromtcelsius) | Changes a temperature from degrees Celsius to kelvin. |
| [`TCelsiusFromTKelvin`](#tcelsiusfromtkelvin) | Changes a temperature from kelvin to degrees Celsius. |
| [`TRankineFromTFahrenheit`](#trankinefromtfahrenheit) | Changes a temperature from degrees Fahrenheit to degrees Rankine. |
| [`TFahrenheitFromTRankine`](#tfahrenheitfromtrankine) | Changes a temperature from degrees Rankine to degrees Fahrenheit. |
| [`SatVapPres`](#satvappres) | Tells you the most water vapour that air can hold at a given temperature, written as a pressure. |
| [`VapPresFromRelHum`](#vappresfromrelhum) | Tells you how much water vapour the air holds, as a pressure, when you know the temperature and the relative humidity. |
| [`RelHumFromVapPres`](#relhumfromvappres) | Tells you how full of water the air is, as a fraction, when you know the vapour pressure. |
| [`VapPresFromTDewPoint`](#vappresfromtdewpoint) | Tells you how much water vapour the air holds when you know its dew point. |
| [`VapPresFromHumRatio`](#vappresfromhumratio) | Tells you the vapour pressure of the air when you know the humidity ratio and the air pressure. |
| [`VaporPressureDeficit`](#vaporpressuredeficit) | Tells you how much more water vapour the air could still take. |
| [`HumRatioFromVapPres`](#humratiofromvappres) | Tells you how many kg of water the air holds for each kg of dry air, when you know the vapour pressure. |
| [`HumRatioFromRelHum`](#humratiofromrelhum) | Tells you how many kg of water the air holds for each kg of dry air, when you know the temperature, the relative humidity and the pressure. |
| [`RelHumFromHumRatio`](#relhumfromhumratio) | Tells you the relative humidity when you know how much water the air holds by mass. |
| [`HumRatioFromTDewPoint`](#humratiofromtdewpoint) | Tells you the humidity ratio of the air when you know its dew point and the pressure. |
| [`HumRatioFromTWetBulb`](#humratiofromtwetbulb) | Tells you the humidity ratio when you know the dry-bulb and wet-bulb temperatures and the pressure. |
| [`SpecificHumFromHumRatio`](#specifichumfromhumratio) | Changes a humidity ratio into a specific humidity. |
| [`HumRatioFromSpecificHum`](#humratiofromspecifichum) | Changes a specific humidity into a humidity ratio. |
| [`SatHumRatio`](#sathumratio) | Tells you the most water that air can carry, in kg per kg of dry air, at a given temperature and pressure. |
| [`DegreeOfSaturation`](#degreeofsaturation) | Tells you how full of water the air is, compared with full air at the same temperature and pressure. |
| [`TDewPointFromRelHum`](#tdewpointfromrelhum) | Tells you the temperature at which the air starts to drop water, when you know the temperature and the relative humidity. |
| [`TDewPointFromVapPres`](#tdewpointfromvappres) | Tells you the dew point when you know the vapour pressure. |
| [`TDewPointFromHumRatio`](#tdewpointfromhumratio) | Tells you the dew point when you know how much water the air holds by mass. |
| [`TDewPointFromTWetBulb`](#tdewpointfromtwetbulb) | Tells you the dew point when you know the dry-bulb and wet-bulb temperatures and the pressure. |
| [`TWetBulbFromRelHum`](#twetbulbfromrelhum) | Tells you what a wet-bulb thermometer would show, when you know the temperature, the relative humidity and the pressure. |
| [`TWetBulbFromHumRatio`](#twetbulbfromhumratio) | Tells you what a wet-bulb thermometer would show, when you know how much water the air holds by mass. |
| [`TWetBulbFromTDewPoint`](#twetbulbfromtdewpoint) | Tells you what a wet-bulb thermometer would show, when you know the dew point. |
| [`RelHumFromTDewPoint`](#relhumfromtdewpoint) | Tells you the relative humidity when you know the air temperature and the dew point. |
| [`RelHumFromTWetBulb`](#relhumfromtwetbulb) | Tells you the relative humidity when you know the dry-bulb and wet-bulb temperatures and the pressure. |
| [`DryAirEnthalpy`](#dryairenthalpy) | Tells you the heat content of 1 kg of dry air at a temperature. |
| [`DryAirVolume`](#dryairvolume) | Tells you how much space 1 kg of dry air takes, at a temperature and a pressure. |
| [`DryAirDensity`](#dryairdensity) | Tells you the mass of 1 m3 of dry air, at a temperature and a pressure. |
| [`MoistAirEnthalpy`](#moistairenthalpy) | Tells you the heat content of moist air, for each kg of dry air in it. |
| [`TDryBulbFromEnthalpyAndHumRatio`](#tdrybulbfromenthalpyandhumratio) | Tells you the air temperature when you know the heat content and the humidity ratio. |
| [`HumRatioFromEnthalpyAndTDryBulb`](#humratiofromenthalpyandtdrybulb) | Tells you the humidity ratio when you know the heat content and the air temperature. |
| [`MoistAirVolume`](#moistairvolume) | Tells you how much space moist air takes, for each kg of dry air in it. |
| [`TDryBulbFromMoistAirVolumeAndHumRatio`](#tdrybulbfrommoistairvolumeandhumratio) | Tells you the air temperature when you know the volume of the air and the humidity ratio. |
| [`MoistAirDensity`](#moistairdensity) | Tells you the mass of 1 m3 of moist air, water included. |
| [`SatAirEnthalpy`](#satairenthalpy) | Tells you the heat content of air that is full of water, at a given temperature and pressure. |
| [`StandardAtmPressure`](#standardatmpressure) | Tells you the air pressure of a standard atmosphere at a height above sea level. |
| [`StandardAtmTemperature`](#standardatmtemperature) | Tells you the air temperature of a standard atmosphere at a height above sea level. |
| [`StationPressure`](#stationpressure) | Tells you the pressure that a barometer shows at your height, when you know the sea-level pressure of a weather report. |
| [`SeaLevelPressure`](#sealevelpressure) | Tells you what the pressure would be at sea level, when you know the pressure at your height. |
| [`CalcFromRelHum`](#calcfromrelhum) | Gives you the whole moist-air state in one call, when you know the temperature, the relative humidity and the pressure. |
| [`CalcFromTDewPoint`](#calcfromtdewpoint) | Gives you the whole moist-air state in one call, when you know the temperature, the dew point and the pressure. |
| [`CalcFromTWetBulb`](#calcfromtwetbulb) | Gives you the whole moist-air state in one call, when you know the dry-bulb and wet-bulb temperatures and the pressure. |

### `TKelvinFromTCelsius`

**In plain words:** Changes a temperature from degrees Celsius to kelvin. Use it when a formula needs absolute temperature.

**Call:** `psychro.TKelvinFromTCelsius(t float64) (float64, error)`. This is a package function. It has no SI or IP form. Single precision is `psychro.TKelvinFromTCelsius32`, with `float32` inputs and a `float32` result.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `float64` | degC | temperature in degrees Celsius | no limit in the code; the tests cover -100 to 200 |

**Result:** `float64`, in K. Temperature in kelvin.

**Errors:** The call gives the zero value and a `*psychro.Error` when:

- An input is NaN (not a number) or infinite. Go error: `psychro.ErrNonFinite`. To correct it: give a finite number.

**Example:**

```go
result, err := psychro.TKelvinFromTCelsius(25)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g K\n", result)
```

Output:

```text
298.15 K
```

**Method:** It adds 273.15 to the input.

### `TCelsiusFromTKelvin`

**In plain words:** Changes a temperature from kelvin to degrees Celsius. Use it to show an absolute temperature in a common scale.

**Call:** `psychro.TCelsiusFromTKelvin(t float64) (float64, error)`. This is a package function. It has no SI or IP form. Single precision is `psychro.TCelsiusFromTKelvin32`, with `float32` inputs and a `float32` result.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `float64` | K | temperature in kelvin | no limit in the code; the tests cover 173.15 to 473.15 |

**Result:** `float64`, in degC. Temperature in degrees Celsius.

**Errors:** The call gives the zero value and a `*psychro.Error` when:

- An input is NaN (not a number) or infinite. Go error: `psychro.ErrNonFinite`. To correct it: give a finite number.

**Example:**

```go
result, err := psychro.TCelsiusFromTKelvin(298.15)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g degC\n", result)
```

Output:

```text
25 degC
```

**Method:** It subtracts 273.15 from the input.

### `TRankineFromTFahrenheit`

**In plain words:** Changes a temperature from degrees Fahrenheit to degrees Rankine. Use it for work in inch-pound (IP) units.

**Call:** `psychro.TRankineFromTFahrenheit(t float64) (float64, error)`. This is a package function. It has no SI or IP form. Single precision is `psychro.TRankineFromTFahrenheit32`, with `float32` inputs and a `float32` result.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `float64` | degF | temperature in degrees Fahrenheit | no limit in the code; the tests cover -148 to 392 |

**Result:** `float64`, in degR. Temperature in degrees Rankine.

**Errors:** The call gives the zero value and a `*psychro.Error` when:

- An input is NaN (not a number) or infinite. Go error: `psychro.ErrNonFinite`. To correct it: give a finite number.
- The shift gives a result that is not finite. Go error: `psychro.ErrOutOfRange`. To correct it: give the input a value inside its allowed range.

**Example:**

```go
result, err := psychro.TRankineFromTFahrenheit(77)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g degR\n", result)
```

Output:

```text
536.67 degR
```

**Method:** It adds 459.67 to the input.

### `TFahrenheitFromTRankine`

**In plain words:** Changes a temperature from degrees Rankine to degrees Fahrenheit. Use it to show an absolute IP temperature in a common scale.

**Call:** `psychro.TFahrenheitFromTRankine(t float64) (float64, error)`. This is a package function. It has no SI or IP form. Single precision is `psychro.TFahrenheitFromTRankine32`, with `float32` inputs and a `float32` result.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `float64` | degR | temperature in degrees Rankine | no limit in the code; the tests cover 311.67 to 851.67 |

**Result:** `float64`, in degF. Temperature in degrees Fahrenheit.

**Errors:** The call gives the zero value and a `*psychro.Error` when:

- An input is NaN (not a number) or infinite. Go error: `psychro.ErrNonFinite`. To correct it: give a finite number.
- The shift gives a result that is not finite. Go error: `psychro.ErrOutOfRange`. To correct it: give the input a value inside its allowed range.

**Example:**

```go
result, err := psychro.TFahrenheitFromTRankine(536.67)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g degF\n", result)
```

Output:

```text
77 degF
```

**Method:** It subtracts 459.67 from the input.

### `SatVapPres`

**In plain words:** Tells you the most water vapour that air can hold at a given temperature, written as a pressure. Use it as the base of most humidity work.

**Call:** `psychro.SI.SatVapPres(tDryBulb float64) (float64, error)`. The IP form is `psychro.IP.SatVapPres(tDryBulb float64) (float64, error)`. Single precision is `psychro.SI32.SatVapPres`, with `float32` inputs and a `float32` result.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tDryBulb` | `float64` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |

**Result:** `float64`, in Pa. Saturation vapour pressure.

**Errors:** The call gives the zero value and a `*psychro.Error` when:

- An input is NaN (not a number) or infinite. Go error: `psychro.ErrNonFinite`. To correct it: give a finite number.
- `tDryBulb` is outside -100 to 200. Go error: `psychro.ErrOutOfRange`. To correct it: give the input a value inside its allowed range.

**Example:**

```go
result, err := psychro.SI.SatVapPres(25)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g Pa\n", result)
```

Output:

```text
3169.21647 Pa
```

**Method:** It evaluates the published saturation-pressure formulas, one for ice and one for liquid water.

### `VapPresFromRelHum`

**In plain words:** Tells you how much water vapour the air holds, as a pressure, when you know the temperature and the relative humidity. Use it when a sensor gives relative humidity.

**Call:** `psychro.SI.VapPresFromRelHum(tDryBulb, relHum float64) (float64, error)`. The IP form is `psychro.IP.VapPresFromRelHum(tDryBulb, relHum float64) (float64, error)`. Single precision is `psychro.SI32.VapPresFromRelHum`, with `float32` inputs and a `float32` result.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tDryBulb` | `float64` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `relHum` | `float64` | 1 | relative humidity, as a fraction (0.5 means 50 %) | 0 to 1 |

**Result:** `float64`, in Pa. Vapour pressure.

**Errors:** The call gives the zero value and a `*psychro.Error` when:

- An input is NaN (not a number) or infinite. Go error: `psychro.ErrNonFinite`. To correct it: give a finite number.
- `tDryBulb` or `relHum` is outside its range. A common cause is 50 for 50 %. Pass 0.5. Go error: `psychro.ErrOutOfRange`. To correct it: give the input a value inside its allowed range.

**Example:**

```go
result, err := psychro.SI.VapPresFromRelHum(25, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g Pa\n", result)
```

Output:

```text
1584.608235 Pa
```

**Method:** It multiplies the saturation pressure by the relative humidity.

### `RelHumFromVapPres`

**In plain words:** Tells you how full of water the air is, as a fraction, when you know the vapour pressure. Use it to show a humidity that people know.

**Call:** `psychro.SI.RelHumFromVapPres(tDryBulb, vapPres float64) (float64, error)`. The IP form is `psychro.IP.RelHumFromVapPres(tDryBulb, vapPres float64) (float64, error)`. Single precision is `psychro.SI32.RelHumFromVapPres`, with `float32` inputs and a `float32` result.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tDryBulb` | `float64` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `vapPres` | `float64` | Pa | partial pressure of the water vapour in the air | 0 or more |

**Result:** `float64`, in 1. Relative humidity, as a fraction.

**Errors:** The call gives the zero value and a `*psychro.Error` when:

- An input is NaN (not a number) or infinite. Go error: `psychro.ErrNonFinite`. To correct it: give a finite number.
- `vapPres` is negative, `tDryBulb` is outside -100 to 200, or the result overflows. Go error: `psychro.ErrOutOfRange`. To correct it: give the input a value inside its allowed range.

**Example:**

```go
result, err := psychro.SI.RelHumFromVapPres(25, 1500)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g 1\n", result)
```

Output:

```text
0.4733031063 1
```

**Method:** It divides the vapour pressure by the saturation pressure.

### `VapPresFromTDewPoint`

**In plain words:** Tells you how much water vapour the air holds when you know its dew point. Use it when a dew-point sensor is your source.

**Call:** `psychro.SI.VapPresFromTDewPoint(tDewPoint float64) (float64, error)`. The IP form is `psychro.IP.VapPresFromTDewPoint(tDewPoint float64) (float64, error)`. Single precision is `psychro.SI32.VapPresFromTDewPoint`, with `float32` inputs and a `float32` result.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tDewPoint` | `float64` | degC | dew-point temperature (the temperature at which the air starts to drop water) | -100 to 200 |

**Result:** `float64`, in Pa. Vapour pressure.

**Errors:** The call gives the zero value and a `*psychro.Error` when:

- An input is NaN (not a number) or infinite. Go error: `psychro.ErrNonFinite`. To correct it: give a finite number.
- `tDewPoint` is outside -100 to 200. Go error: `psychro.ErrOutOfRange`. To correct it: give the input a value inside its allowed range.

**Example:**

```go
result, err := psychro.SI.VapPresFromTDewPoint(14)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g Pa\n", result)
```

Output:

```text
1598.669169 Pa
```

**Method:** It takes the saturation pressure at the dew point.

### `VapPresFromHumRatio`

**In plain words:** Tells you the vapour pressure of the air when you know the humidity ratio and the air pressure. Use it to move from a mass view to a pressure view of the water.

**Call:** `psychro.SI.VapPresFromHumRatio(humRatio, pressure float64) (float64, error)`. The IP form is `psychro.IP.VapPresFromHumRatio(humRatio, pressure float64) (float64, error)`. Single precision is `psychro.SI32.VapPresFromHumRatio`, with `float32` inputs and a `float32` result.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `humRatio` | `float64` | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more |
| `pressure` | `float64` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

**Result:** `float64`, in Pa. Vapour pressure.

**Errors:** The call gives the zero value and a `*psychro.Error` when:

- An input is NaN (not a number) or infinite. Go error: `psychro.ErrNonFinite`. To correct it: give a finite number.
- `humRatio` is negative or `pressure` is 0 or below. Go error: `psychro.ErrOutOfRange`. To correct it: give the input a value inside its allowed range.

**Example:**

```go
result, err := psychro.SI.VapPresFromHumRatio(0.01, 101325)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g Pa\n", result)
```

Output:

```text
1603.383206 Pa
```

**Method:** It splits the total pressure in proportion to the amounts of water and dry air.

### `VaporPressureDeficit`

**In plain words:** Tells you how much more water vapour the air could still take. Use it for plants, drying and other work where dryness of the air matters.

**Call:** `psychro.SI.VaporPressureDeficit(tDryBulb, humRatio, pressure float64) (float64, error)`. The IP form is `psychro.IP.VaporPressureDeficit(tDryBulb, humRatio, pressure float64) (float64, error)`. Single precision is `psychro.SI32.VaporPressureDeficit`, with `float32` inputs and a `float32` result.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tDryBulb` | `float64` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `humRatio` | `float64` | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more |
| `pressure` | `float64` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

**Result:** `float64`, in Pa. Vapour pressure deficit.

**Errors:** The call gives the zero value and a `*psychro.Error` when:

- An input is NaN (not a number) or infinite. Go error: `psychro.ErrNonFinite`. To correct it: give a finite number.
- `tDryBulb` is outside its range, `humRatio` is negative, or `pressure` is 0 or below. Go error: `psychro.ErrOutOfRange`. To correct it: give the input a value inside its allowed range.

**Example:**

```go
result, err := psychro.SI.VaporPressureDeficit(25, 0.01, 101325)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g Pa\n", result)
```

Output:

```text
1565.833264 Pa
```

**Method:** It subtracts the actual vapour pressure from the saturation pressure.

### `HumRatioFromVapPres`

**In plain words:** Tells you how many kg of water the air holds for each kg of dry air, when you know the vapour pressure. Use it to move from a pressure view to a mass view.

**Call:** `psychro.SI.HumRatioFromVapPres(vapPres, pressure float64) (float64, error)`. The IP form is `psychro.IP.HumRatioFromVapPres(vapPres, pressure float64) (float64, error)`. Single precision is `psychro.SI32.HumRatioFromVapPres`, with `float32` inputs and a `float32` result.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vapPres` | `float64` | Pa | partial pressure of the water vapour in the air | 0 or more |
| `pressure` | `float64` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

**Result:** `float64`, in kg/kg. Humidity ratio.

**Errors:** The call gives the zero value and a `*psychro.Error` when:

- An input is NaN (not a number) or infinite. Go error: `psychro.ErrNonFinite`. To correct it: give a finite number.
- `vapPres` is negative, `pressure` is 0 or below, or the result overflows. Go error: `psychro.ErrOutOfRange`. To correct it: give the input a value inside its allowed range.
- `vapPres` is not below `pressure`. Go error: `psychro.ErrInconsistentInputs`. To correct it: give inputs that agree with each other.

**Example:**

```go
result, err := psychro.SI.HumRatioFromVapPres(1500, 101325)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g kg/kg\n", result)
```

Output:

```text
0.009345529677 kg/kg
```

**Method:** It uses the ratio of the molar masses of water and dry air.

### `HumRatioFromRelHum`

**In plain words:** Tells you how many kg of water the air holds for each kg of dry air, when you know the temperature, the relative humidity and the pressure. Use it when a sensor gives relative humidity.

**Call:** `psychro.SI.HumRatioFromRelHum(tDryBulb, relHum, pressure float64) (float64, error)`. The IP form is `psychro.IP.HumRatioFromRelHum(tDryBulb, relHum, pressure float64) (float64, error)`. Single precision is `psychro.SI32.HumRatioFromRelHum`, with `float32` inputs and a `float32` result.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tDryBulb` | `float64` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `relHum` | `float64` | 1 | relative humidity, as a fraction (0.5 means 50 %) | 0 to 1 |
| `pressure` | `float64` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

**Result:** `float64`, in kg/kg. Humidity ratio.

**Errors:** The call gives the zero value and a `*psychro.Error` when:

- An input is NaN (not a number) or infinite. Go error: `psychro.ErrNonFinite`. To correct it: give a finite number.
- An input is outside its allowed range. Go error: `psychro.ErrOutOfRange`. To correct it: give the input a value inside its allowed range.
- The vapour pressure is not below `pressure`. Go error: `psychro.ErrInconsistentInputs`. To correct it: give inputs that agree with each other.

**Example:**

```go
result, err := psychro.SI.HumRatioFromRelHum(25, 0.5, 101325)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g kg/kg\n", result)
```

Output:

```text
0.009881043691 kg/kg
```

**Method:** It finds the vapour pressure from the relative humidity, then converts it to a humidity ratio.

### `RelHumFromHumRatio`

**In plain words:** Tells you the relative humidity when you know how much water the air holds by mass. Use it to show a humidity that people know.

**Call:** `psychro.SI.RelHumFromHumRatio(tDryBulb, humRatio, pressure float64) (float64, error)`. The IP form is `psychro.IP.RelHumFromHumRatio(tDryBulb, humRatio, pressure float64) (float64, error)`. Single precision is `psychro.SI32.RelHumFromHumRatio`, with `float32` inputs and a `float32` result.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tDryBulb` | `float64` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `humRatio` | `float64` | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more |
| `pressure` | `float64` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

**Result:** `float64`, in 1. Relative humidity, as a fraction.

**Errors:** The call gives the zero value and a `*psychro.Error` when:

- An input is NaN (not a number) or infinite. Go error: `psychro.ErrNonFinite`. To correct it: give a finite number.
- `humRatio` is negative, `pressure` is 0 or below, `tDryBulb` is outside -100 to 200, or the result overflows. Go error: `psychro.ErrOutOfRange`. To correct it: give the input a value inside its allowed range.

**Example:**

```go
result, err := psychro.SI.RelHumFromHumRatio(25, 0.01, 101325)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g 1\n", result)
```

Output:

```text
0.505924168 1
```

**Method:** It converts the humidity ratio to a vapour pressure, then divides by the saturation pressure.

### `HumRatioFromTDewPoint`

**In plain words:** Tells you the humidity ratio of the air when you know its dew point and the pressure. Use it when a dew-point sensor is your source.

**Call:** `psychro.SI.HumRatioFromTDewPoint(tDewPoint, pressure float64) (float64, error)`. The IP form is `psychro.IP.HumRatioFromTDewPoint(tDewPoint, pressure float64) (float64, error)`. Single precision is `psychro.SI32.HumRatioFromTDewPoint`, with `float32` inputs and a `float32` result.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tDewPoint` | `float64` | degC | dew-point temperature (the temperature at which the air starts to drop water) | -100 to 200 |
| `pressure` | `float64` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

**Result:** `float64`, in kg/kg. Humidity ratio.

**Errors:** The call gives the zero value and a `*psychro.Error` when:

- An input is NaN (not a number) or infinite. Go error: `psychro.ErrNonFinite`. To correct it: give a finite number.
- `tDewPoint` is outside -100 to 200 or `pressure` is 0 or below. Go error: `psychro.ErrOutOfRange`. To correct it: give the input a value inside its allowed range.
- The saturation pressure at the dew point is not below `pressure`. Go error: `psychro.ErrInconsistentInputs`. To correct it: give inputs that agree with each other.

**Example:**

```go
result, err := psychro.SI.HumRatioFromTDewPoint(14, 101325)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g kg/kg\n", result)
```

Output:

```text
0.009970128127 kg/kg
```

**Method:** It takes the saturation pressure at the dew point, then converts it to a humidity ratio.

### `HumRatioFromTWetBulb`

**In plain words:** Tells you the humidity ratio when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

**Call:** `psychro.SI.HumRatioFromTWetBulb(tDryBulb, tWetBulb, pressure float64) (float64, error)`. The IP form is `psychro.IP.HumRatioFromTWetBulb(tDryBulb, tWetBulb, pressure float64) (float64, error)`. Single precision is `psychro.SI32.HumRatioFromTWetBulb`, with `float32` inputs and a `float32` result.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tDryBulb` | `float64` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200 |
| `tWetBulb` | `float64` | degC | wet-bulb temperature (what a thermometer with a wet cloth on its tip shows) | -100 to 200, and not above the dry-bulb temperature |
| `pressure` | `float64` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

**Result:** `float64`, in kg/kg. Humidity ratio.

**Errors:** The call gives the zero value and a `*psychro.Error` when:

- An input is NaN (not a number) or infinite. Go error: `psychro.ErrNonFinite`. To correct it: give a finite number.
- `tWetBulb` is outside -100 to 200, `pressure` is 0 or below, or an extreme `tDryBulb` makes the equation undefined. Go error: `psychro.ErrOutOfRange`. To correct it: give the input a value inside its allowed range.
- `tWetBulb` is above `tDryBulb`, or the saturation pressure at the wet bulb is not below `pressure`. Go error: `psychro.ErrInconsistentInputs`. To correct it: give inputs that agree with each other.

**Example:**

```go
result, err := psychro.SI.HumRatioFromTWetBulb(25, 18, 101325)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g kg/kg\n", result)
```

Output:

```text
0.01001773001 kg/kg
```

**Method:** It applies the published wet-bulb equation to the saturated humidity ratio at the wet bulb.

### `SpecificHumFromHumRatio`

**In plain words:** Changes a humidity ratio into a specific humidity. The first counts water per kg of dry air. The second counts water per kg of moist air.

**Call:** `psychro.SI.SpecificHumFromHumRatio(humRatio float64) (float64, error)`. The IP form is `psychro.IP.SpecificHumFromHumRatio(humRatio float64) (float64, error)`. Single precision is `psychro.SI32.SpecificHumFromHumRatio`, with `float32` inputs and a `float32` result.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `humRatio` | `float64` | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more |

**Result:** `float64`, in kg/kg. Specific humidity.

**Errors:** The call gives the zero value and a `*psychro.Error` when:

- An input is NaN (not a number) or infinite. Go error: `psychro.ErrNonFinite`. To correct it: give a finite number.
- `humRatio` is negative. Go error: `psychro.ErrOutOfRange`. To correct it: give the input a value inside its allowed range.

**Example:**

```go
result, err := psychro.SI.SpecificHumFromHumRatio(0.01)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g kg/kg\n", result)
```

Output:

```text
0.009900990099 kg/kg
```

**Method:** It divides the humidity ratio by one plus the humidity ratio.

### `HumRatioFromSpecificHum`

**In plain words:** Changes a specific humidity into a humidity ratio. Use it when your data counts water per kg of moist air.

**Call:** `psychro.SI.HumRatioFromSpecificHum(specificHum float64) (float64, error)`. The IP form is `psychro.IP.HumRatioFromSpecificHum(specificHum float64) (float64, error)`. Single precision is `psychro.SI32.HumRatioFromSpecificHum`, with `float32` inputs and a `float32` result.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `specificHum` | `float64` | kg/kg | specific humidity (kg of water per kg of moist air) | 0 or more and below 1 |

**Result:** `float64`, in kg/kg. Humidity ratio.

**Errors:** The call gives the zero value and a `*psychro.Error` when:

- An input is NaN (not a number) or infinite. Go error: `psychro.ErrNonFinite`. To correct it: give a finite number.
- `specificHum` is below 0, or is 1 or above. Go error: `psychro.ErrOutOfRange`. To correct it: give the input a value inside its allowed range.

**Example:**

```go
result, err := psychro.SI.HumRatioFromSpecificHum(0.01)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g kg/kg\n", result)
```

Output:

```text
0.0101010101 kg/kg
```

**Method:** It divides the specific humidity by one minus the specific humidity.

### `SatHumRatio`

**In plain words:** Tells you the most water that air can carry, in kg per kg of dry air, at a given temperature and pressure. Use it to know when air is full.

**Call:** `psychro.SI.SatHumRatio(tDryBulb, pressure float64) (float64, error)`. The IP form is `psychro.IP.SatHumRatio(tDryBulb, pressure float64) (float64, error)`. Single precision is `psychro.SI32.SatHumRatio`, with `float32` inputs and a `float32` result.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tDryBulb` | `float64` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `pressure` | `float64` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

**Result:** `float64`, in kg/kg. Humidity ratio of saturated air.

**Errors:** The call gives the zero value and a `*psychro.Error` when:

- An input is NaN (not a number) or infinite. Go error: `psychro.ErrNonFinite`. To correct it: give a finite number.
- An input is outside its allowed range. Go error: `psychro.ErrOutOfRange`. To correct it: give the input a value inside its allowed range.
- The saturation pressure is not below `pressure`. Go error: `psychro.ErrInconsistentInputs`. To correct it: give inputs that agree with each other.

**Example:**

```go
result, err := psychro.SI.SatHumRatio(25, 101325)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g kg/kg\n", result)
```

Output:

```text
0.02008112275 kg/kg
```

**Method:** It converts the saturation vapour pressure to a humidity ratio.

### `DegreeOfSaturation`

**In plain words:** Tells you how full of water the air is, compared with full air at the same temperature and pressure. The answer is 0 for dry air and 1 for full air.

**Call:** `psychro.SI.DegreeOfSaturation(tDryBulb, humRatio, pressure float64) (float64, error)`. The IP form is `psychro.IP.DegreeOfSaturation(tDryBulb, humRatio, pressure float64) (float64, error)`. Single precision is `psychro.SI32.DegreeOfSaturation`, with `float32` inputs and a `float32` result.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tDryBulb` | `float64` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `humRatio` | `float64` | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more |
| `pressure` | `float64` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

**Result:** `float64`, in 1. Degree of saturation.

**Errors:** The call gives the zero value and a `*psychro.Error` when:

- An input is NaN (not a number) or infinite. Go error: `psychro.ErrNonFinite`. To correct it: give a finite number.
- `tDryBulb` is outside -100 to 200, `humRatio` is negative, `pressure` is 0 or below, or the result overflows. Go error: `psychro.ErrOutOfRange`. To correct it: give the input a value inside its allowed range.
- The saturation pressure at `tDryBulb` is not below `pressure`. Go error: `psychro.ErrInconsistentInputs`. To correct it: give inputs that agree with each other.

**Example:**

```go
result, err := psychro.SI.DegreeOfSaturation(25, 0.01, 101325)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g 1\n", result)
```

Output:

```text
0.4979801242 1
```

**Method:** It divides the humidity ratio by the saturated humidity ratio.

### `TDewPointFromRelHum`

**In plain words:** Tells you the temperature at which the air starts to drop water, when you know the temperature and the relative humidity. Use it to check if a wall or a pipe will get wet.

**Call:** `psychro.SI.TDewPointFromRelHum(tDryBulb, relHum float64) (float64, error)`. The IP form is `psychro.IP.TDewPointFromRelHum(tDryBulb, relHum float64) (float64, error)`. Single precision is `psychro.SI32.TDewPointFromRelHum`, with `float32` inputs and a `float32` result.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tDryBulb` | `float64` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `relHum` | `float64` | 1 | relative humidity, as a fraction (0.5 means 50 %) | 0 to 1 |

**Result:** `float64`, in degC. Dew-point temperature.

**Errors:** The call gives the zero value and a `*psychro.Error` when:

- An input is NaN (not a number) or infinite. Go error: `psychro.ErrNonFinite`. To correct it: give a finite number.
- `tDryBulb` or `relHum` is outside its range, or `relHum` gives a vapour pressure below saturation at -100 degC. Go error: `psychro.ErrOutOfRange`. To correct it: give the input a value inside its allowed range.
- The search for the answer does not reach its aim. The search always ends, so this error is very rare. Go error: `psychro.ErrNoConvergence`. To correct it: check the inputs. The search did not reach its aim.

**Example:**

```go
result, err := psychro.SI.TDewPointFromRelHum(25, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g degC\n", result)
```

Output:

```text
13.86397327 degC
```

**Method:** It finds the vapour pressure, then searches by bisection for the temperature where that pressure is the saturation pressure.

### `TDewPointFromVapPres`

**In plain words:** Tells you the dew point when you know the vapour pressure. Use it when your data is a pressure of water vapour.

**Call:** `psychro.SI.TDewPointFromVapPres(tDryBulb, vapPres float64) (float64, error)`. The IP form is `psychro.IP.TDewPointFromVapPres(tDryBulb, vapPres float64) (float64, error)`. Single precision is `psychro.SI32.TDewPointFromVapPres`, with `float32` inputs and a `float32` result.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tDryBulb` | `float64` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `vapPres` | `float64` | Pa | partial pressure of the water vapour in the air | 0.0014051 to 1555074 |

**Result:** `float64`, in degC. Dew-point temperature.

**Errors:** The call gives the zero value and a `*psychro.Error` when:

- An input is NaN (not a number) or infinite. Go error: `psychro.ErrNonFinite`. To correct it: give a finite number.
- `vapPres` or `tDryBulb` is outside its range. Go error: `psychro.ErrOutOfRange`. To correct it: give the input a value inside its allowed range.
- The search for the answer does not reach its aim. The search always ends, so this error is very rare. Go error: `psychro.ErrNoConvergence`. To correct it: check the inputs. The search did not reach its aim.

**Example:**

```go
result, err := psychro.SI.TDewPointFromVapPres(25, 1500)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g degC\n", result)
```

Output:

```text
13.02232559 degC
```

**Method:** It searches by bisection for the temperature where the saturation pressure equals the vapour pressure.

### `TDewPointFromHumRatio`

**In plain words:** Tells you the dew point when you know how much water the air holds by mass. Use it when your data is a humidity ratio.

**Call:** `psychro.SI.TDewPointFromHumRatio(tDryBulb, humRatio, pressure float64) (float64, error)`. The IP form is `psychro.IP.TDewPointFromHumRatio(tDryBulb, humRatio, pressure float64) (float64, error)`. Single precision is `psychro.SI32.TDewPointFromHumRatio`, with `float32` inputs and a `float32` result.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tDryBulb` | `float64` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `humRatio` | `float64` | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more |
| `pressure` | `float64` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

**Result:** `float64`, in degC. Dew-point temperature.

**Errors:** The call gives the zero value and a `*psychro.Error` when:

- An input is NaN (not a number) or infinite. Go error: `psychro.ErrNonFinite`. To correct it: give a finite number.
- `humRatio` is negative, `pressure` is 0 or below, `tDryBulb` is outside -100 to 200, or the vapour pressure has no dew point in -100 to 200. Go error: `psychro.ErrOutOfRange`. To correct it: give the input a value inside its allowed range.
- The search for the answer does not reach its aim. The search always ends, so this error is very rare. Go error: `psychro.ErrNoConvergence`. To correct it: check the inputs. The search did not reach its aim.

**Example:**

```go
result, err := psychro.SI.TDewPointFromHumRatio(25, 0.01, 101325)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g degC\n", result)
```

Output:

```text
14.04536873 degC
```

**Method:** It converts the humidity ratio to a vapour pressure, then searches by bisection for the dew point.

### `TDewPointFromTWetBulb`

**In plain words:** Tells you the dew point when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

**Call:** `psychro.SI.TDewPointFromTWetBulb(tDryBulb, tWetBulb, pressure float64) (float64, error)`. The IP form is `psychro.IP.TDewPointFromTWetBulb(tDryBulb, tWetBulb, pressure float64) (float64, error)`. Single precision is `psychro.SI32.TDewPointFromTWetBulb`, with `float32` inputs and a `float32` result.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tDryBulb` | `float64` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `tWetBulb` | `float64` | degC | wet-bulb temperature (what a thermometer with a wet cloth on its tip shows) | -100 to 200, and not above the dry-bulb temperature |
| `pressure` | `float64` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

**Result:** `float64`, in degC. Dew-point temperature.

**Errors:** The call gives the zero value and a `*psychro.Error` when:

- An input is NaN (not a number) or infinite. Go error: `psychro.ErrNonFinite`. To correct it: give a finite number.
- A temperature that the calculation needs is outside -100 to 200 degC, or `pressure` is 0 or below. Go error: `psychro.ErrOutOfRange`. To correct it: give the input a value inside its allowed range.
- `tWetBulb` is above `tDryBulb`, or `pressure` is not above the saturation pressure that the calculation needs. Go error: `psychro.ErrInconsistentInputs`. To correct it: give inputs that agree with each other.
- The search for the answer does not reach its aim. The search always ends, so this error is very rare. Go error: `psychro.ErrNoConvergence`. To correct it: check the inputs. The search did not reach its aim.

**Example:**

```go
result, err := psychro.SI.TDewPointFromTWetBulb(25, 18, 101325)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g degC\n", result)
```

Output:

```text
14.07223925 degC
```

**Method:** It finds the humidity ratio from the wet bulb, then the dew point from that ratio.

### `TWetBulbFromRelHum`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know the temperature, the relative humidity and the pressure. Use it for cooling and heat-stress work.

**Call:** `psychro.SI.TWetBulbFromRelHum(tDryBulb, relHum, pressure float64) (float64, error)`. The IP form is `psychro.IP.TWetBulbFromRelHum(tDryBulb, relHum, pressure float64) (float64, error)`. Single precision is `psychro.SI32.TWetBulbFromRelHum`, with `float32` inputs and a `float32` result.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tDryBulb` | `float64` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `relHum` | `float64` | 1 | relative humidity, as a fraction (0.5 means 50 %) | 0 to 1 |
| `pressure` | `float64` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

**Result:** `float64`, in degC. Wet-bulb temperature.

**Errors:** The call gives the zero value and a `*psychro.Error` when:

- An input is NaN (not a number) or infinite. Go error: `psychro.ErrNonFinite`. To correct it: give a finite number.
- `tDryBulb` or `relHum` is outside its range, `pressure` is 0 or below, or the solver needs a temperature outside -100 to 200 degC. Go error: `psychro.ErrOutOfRange`. To correct it: give the input a value inside its allowed range.
- The vapour pressure is not below `pressure`. Go error: `psychro.ErrInconsistentInputs`. To correct it: give inputs that agree with each other.
- The search for the answer does not reach its aim. The search always ends, so this error is very rare. Go error: `psychro.ErrNoConvergence`. To correct it: check the inputs. The search did not reach its aim.

**Example:**

```go
result, err := psychro.SI.TWetBulbFromRelHum(25, 0.5, 101325)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g degC\n", result)
```

Output:

```text
17.88934225 degC
```

**Method:** It finds the humidity ratio, then searches by bisection for the wet bulb that gives that ratio.

### `TWetBulbFromHumRatio`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know how much water the air holds by mass. Use it when your data is a humidity ratio.

**Call:** `psychro.SI.TWetBulbFromHumRatio(tDryBulb, humRatio, pressure float64) (float64, error)`. The IP form is `psychro.IP.TWetBulbFromHumRatio(tDryBulb, humRatio, pressure float64) (float64, error)`. Single precision is `psychro.SI32.TWetBulbFromHumRatio`, with `float32` inputs and a `float32` result.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tDryBulb` | `float64` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `humRatio` | `float64` | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more |
| `pressure` | `float64` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

**Result:** `float64`, in degC. Wet-bulb temperature.

**Errors:** The call gives the zero value and a `*psychro.Error` when:

- An input is NaN (not a number) or infinite. Go error: `psychro.ErrNonFinite`. To correct it: give a finite number.
- `humRatio` is negative, `pressure` is 0 or below, a temperature that the solver needs is outside -100 to 200 degC, or the vapour pressure has no dew point in that range. Go error: `psychro.ErrOutOfRange`. To correct it: give the input a value inside its allowed range.
- The search for the answer does not reach its aim. The search always ends, so this error is very rare. Go error: `psychro.ErrNoConvergence`. To correct it: check the inputs. The search did not reach its aim.

**Example:**

```go
result, err := psychro.SI.TWetBulbFromHumRatio(25, 0.01, 101325)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g degC\n", result)
```

Output:

```text
17.9856743 degC
```

**Method:** It searches by bisection for the wet bulb whose humidity ratio equals the input.

### `TWetBulbFromTDewPoint`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know the dew point. Use it when a dew-point sensor is your source.

**Call:** `psychro.SI.TWetBulbFromTDewPoint(tDryBulb, tDewPoint, pressure float64) (float64, error)`. The IP form is `psychro.IP.TWetBulbFromTDewPoint(tDryBulb, tDewPoint, pressure float64) (float64, error)`. Single precision is `psychro.SI32.TWetBulbFromTDewPoint`, with `float32` inputs and a `float32` result.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tDryBulb` | `float64` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `tDewPoint` | `float64` | degC | dew-point temperature (the temperature at which the air starts to drop water) | -100 to 200, and not above the dry-bulb temperature |
| `pressure` | `float64` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

**Result:** `float64`, in degC. Wet-bulb temperature.

**Errors:** The call gives the zero value and a `*psychro.Error` when:

- An input is NaN (not a number) or infinite. Go error: `psychro.ErrNonFinite`. To correct it: give a finite number.
- A temperature that the calculation needs is outside -100 to 200 degC, or `pressure` is 0 or below. Go error: `psychro.ErrOutOfRange`. To correct it: give the input a value inside its allowed range.
- `tDewPoint` is above `tDryBulb`, or `pressure` is not above the saturation pressure that the calculation needs. Go error: `psychro.ErrInconsistentInputs`. To correct it: give inputs that agree with each other.
- The search for the answer does not reach its aim. The search always ends, so this error is very rare. Go error: `psychro.ErrNoConvergence`. To correct it: check the inputs. The search did not reach its aim.

**Example:**

```go
result, err := psychro.SI.TWetBulbFromTDewPoint(25, 14, 101325)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g degC\n", result)
```

Output:

```text
17.96151919 degC
```

**Method:** It finds the humidity ratio from the dew point, then the wet bulb from that ratio.

### `RelHumFromTDewPoint`

**In plain words:** Tells you the relative humidity when you know the air temperature and the dew point. Use it to turn a dew-point reading into a humidity that people know.

**Call:** `psychro.SI.RelHumFromTDewPoint(tDryBulb, tDewPoint float64) (float64, error)`. The IP form is `psychro.IP.RelHumFromTDewPoint(tDryBulb, tDewPoint float64) (float64, error)`. Single precision is `psychro.SI32.RelHumFromTDewPoint`, with `float32` inputs and a `float32` result.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tDryBulb` | `float64` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `tDewPoint` | `float64` | degC | dew-point temperature (the temperature at which the air starts to drop water) | -100 to 200, and not above the dry-bulb temperature |

**Result:** `float64`, in 1. Relative humidity, as a fraction.

**Errors:** The call gives the zero value and a `*psychro.Error` when:

- An input is NaN (not a number) or infinite. Go error: `psychro.ErrNonFinite`. To correct it: give a finite number.
- A temperature is outside -100 to 200. Go error: `psychro.ErrOutOfRange`. To correct it: give the input a value inside its allowed range.
- `tDewPoint` is above `tDryBulb`. Go error: `psychro.ErrInconsistentInputs`. To correct it: give inputs that agree with each other.

**Example:**

```go
result, err := psychro.SI.RelHumFromTDewPoint(25, 14)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g 1\n", result)
```

Output:

```text
0.5044367223 1
```

**Method:** It divides the saturation pressure at the dew point by the saturation pressure at the dry bulb.

### `RelHumFromTWetBulb`

**In plain words:** Tells you the relative humidity when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it with a wet-bulb thermometer.

**Call:** `psychro.SI.RelHumFromTWetBulb(tDryBulb, tWetBulb, pressure float64) (float64, error)`. The IP form is `psychro.IP.RelHumFromTWetBulb(tDryBulb, tWetBulb, pressure float64) (float64, error)`. Single precision is `psychro.SI32.RelHumFromTWetBulb`, with `float32` inputs and a `float32` result.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tDryBulb` | `float64` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `tWetBulb` | `float64` | degC | wet-bulb temperature (what a thermometer with a wet cloth on its tip shows) | -100 to 200, and not above the dry-bulb temperature |
| `pressure` | `float64` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

**Result:** `float64`, in 1. Relative humidity, as a fraction.

**Errors:** The call gives the zero value and a `*psychro.Error` when:

- An input is NaN (not a number) or infinite. Go error: `psychro.ErrNonFinite`. To correct it: give a finite number.
- A temperature is outside -100 to 200 or `pressure` is 0 or below. Go error: `psychro.ErrOutOfRange`. To correct it: give the input a value inside its allowed range.
- `tWetBulb` is above `tDryBulb`, or the saturation pressure at the wet bulb is not below `pressure`. Go error: `psychro.ErrInconsistentInputs`. To correct it: give inputs that agree with each other.

**Example:**

```go
result, err := psychro.SI.RelHumFromTWetBulb(25, 18, 101325)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g 1\n", result)
```

Output:

```text
0.506806953 1
```

**Method:** It finds the humidity ratio from the wet bulb, then the relative humidity from that ratio.

### `DryAirEnthalpy`

**In plain words:** Tells you the heat content of 1 kg of dry air at a temperature. Use it to size heating or cooling.

**Call:** `psychro.SI.DryAirEnthalpy(dry float64) (float64, error)`. The IP form is `psychro.IP.DryAirEnthalpy(dry float64) (float64, error)`. Single precision is `psychro.SI32.DryAirEnthalpy`, with `float32` inputs and a `float32` result.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dry` | `float64` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200 |

**Result:** `float64`, in J/kg. Enthalpy of dry air.

**Errors:** The call gives the zero value and a `*psychro.Error` when:

- An input is NaN (not a number) or infinite. Go error: `psychro.ErrNonFinite`. To correct it: give a finite number.
- The result overflows. Go error: `psychro.ErrOutOfRange`. To correct it: give the input a value inside its allowed range.

**Example:**

```go
result, err := psychro.SI.DryAirEnthalpy(25)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g J/kg\n", result)
```

Output:

```text
25150 J/kg
```

**Method:** It multiplies the specific heat of dry air by the temperature.

### `DryAirVolume`

**In plain words:** Tells you how much space 1 kg of dry air takes, at a temperature and a pressure. Use it to size fans and ducts.

**Call:** `psychro.SI.DryAirVolume(dry, pressure float64) (float64, error)`. The IP form is `psychro.IP.DryAirVolume(dry, pressure float64) (float64, error)`. Single precision is `psychro.SI32.DryAirVolume`, with `float32` inputs and a `float32` result.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dry` | `float64` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200 |
| `pressure` | `float64` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

**Result:** `float64`, in m3/kg. Volume of dry air.

**Errors:** The call gives the zero value and a `*psychro.Error` when:

- An input is NaN (not a number) or infinite. Go error: `psychro.ErrNonFinite`. To correct it: give a finite number.
- `pressure` is 0 or below, `dry` is at or below -273.15, or the result overflows. Go error: `psychro.ErrOutOfRange`. To correct it: give the input a value inside its allowed range.

**Example:**

```go
result, err := psychro.SI.DryAirVolume(25, 101325)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g m3/kg\n", result)
```

Output:

```text
0.8446244491 m3/kg
```

**Method:** It applies the ideal gas law to dry air.

### `DryAirDensity`

**In plain words:** Tells you the mass of 1 m3 of dry air, at a temperature and a pressure. Use it to turn an air flow in volume into a flow in mass.

**Call:** `psychro.SI.DryAirDensity(dry, pressure float64) (float64, error)`. The IP form is `psychro.IP.DryAirDensity(dry, pressure float64) (float64, error)`. Single precision is `psychro.SI32.DryAirDensity`, with `float32` inputs and a `float32` result.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dry` | `float64` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200 |
| `pressure` | `float64` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

**Result:** `float64`, in kg/m3. Density of dry air.

**Errors:** The call gives the zero value and a `*psychro.Error` when:

- An input is NaN (not a number) or infinite. Go error: `psychro.ErrNonFinite`. To correct it: give a finite number.
- `pressure` is 0 or below, `dry` is at or below -273.15, or the result overflows. Go error: `psychro.ErrOutOfRange`. To correct it: give the input a value inside its allowed range.

**Example:**

```go
result, err := psychro.SI.DryAirDensity(25, 101325)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g kg/m3\n", result)
```

Output:

```text
1.18395815 kg/m3
```

**Method:** It applies the ideal gas law to dry air.

### `MoistAirEnthalpy`

**In plain words:** Tells you the heat content of moist air, for each kg of dry air in it. Use it to size heating, cooling and drying.

**Call:** `psychro.SI.MoistAirEnthalpy(dry, humRatio float64) (float64, error)`. The IP form is `psychro.IP.MoistAirEnthalpy(dry, humRatio float64) (float64, error)`. Single precision is `psychro.SI32.MoistAirEnthalpy`, with `float32` inputs and a `float32` result.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dry` | `float64` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200 |
| `humRatio` | `float64` | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more |

**Result:** `float64`, in J/kg. Enthalpy of moist air per kg of dry air.

**Errors:** The call gives the zero value and a `*psychro.Error` when:

- An input is NaN (not a number) or infinite. Go error: `psychro.ErrNonFinite`. To correct it: give a finite number.
- `humRatio` is negative or the result overflows. Go error: `psychro.ErrOutOfRange`. To correct it: give the input a value inside its allowed range.

**Example:**

```go
result, err := psychro.SI.MoistAirEnthalpy(25, 0.01)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g J/kg\n", result)
```

Output:

```text
50625 J/kg
```

**Method:** It adds the heat of the dry air and the heat of the water vapour.

### `TDryBulbFromEnthalpyAndHumRatio`

**In plain words:** Tells you the air temperature when you know the heat content and the humidity ratio. Use it to undo a moist-air enthalpy calculation.

**Call:** `psychro.SI.TDryBulbFromEnthalpyAndHumRatio(enthalpy, humRatio float64) (float64, error)`. The IP form is `psychro.IP.TDryBulbFromEnthalpyAndHumRatio(enthalpy, humRatio float64) (float64, error)`. Single precision is `psychro.SI32.TDryBulbFromEnthalpyAndHumRatio`, with `float32` inputs and a `float32` result.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `enthalpy` | `float64` | J/kg | enthalpy of the moist air (heat content) per kg of dry air | no limit in the code; the tests cover -60000 to 2400000 |
| `humRatio` | `float64` | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more |

**Result:** `float64`, in degC. Dry-bulb temperature.

**Errors:** The call gives the zero value and a `*psychro.Error` when:

- An input is NaN (not a number) or infinite. Go error: `psychro.ErrNonFinite`. To correct it: give a finite number.
- `humRatio` is negative or the result is not finite. Go error: `psychro.ErrOutOfRange`. To correct it: give the input a value inside its allowed range.

**Example:**

```go
result, err := psychro.SI.TDryBulbFromEnthalpyAndHumRatio(50000, 0.01)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g degC\n", result)
```

Output:

```text
24.39000586 degC
```

**Method:** It solves the enthalpy equation for the temperature.

### `HumRatioFromEnthalpyAndTDryBulb`

**In plain words:** Tells you the humidity ratio when you know the heat content and the air temperature. Use it to undo a moist-air enthalpy calculation.

**Call:** `psychro.SI.HumRatioFromEnthalpyAndTDryBulb(enthalpy, dry float64) (float64, error)`. The IP form is `psychro.IP.HumRatioFromEnthalpyAndTDryBulb(enthalpy, dry float64) (float64, error)`. Single precision is `psychro.SI32.HumRatioFromEnthalpyAndTDryBulb`, with `float32` inputs and a `float32` result.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `enthalpy` | `float64` | J/kg | enthalpy of the moist air (heat content) per kg of dry air | no limit in the code; the tests cover -60000 to 2400000 |
| `dry` | `float64` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200 |

**Result:** `float64`, in kg/kg. Humidity ratio.

**Errors:** The call gives the zero value and a `*psychro.Error` when:

- An input is NaN (not a number) or infinite. Go error: `psychro.ErrNonFinite`. To correct it: give a finite number.
- `dry` is so low (below about -1344) that the latent term is not positive, or the result overflows. Go error: `psychro.ErrOutOfRange`. To correct it: give the input a value inside its allowed range.

**Example:**

```go
result, err := psychro.SI.HumRatioFromEnthalpyAndTDryBulb(50000, 25)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g kg/kg\n", result)
```

Output:

```text
0.009754661433 kg/kg
```

**Method:** It solves the enthalpy equation for the humidity ratio.

### `MoistAirVolume`

**In plain words:** Tells you how much space moist air takes, for each kg of dry air in it. Use it to size fans and ducts.

**Call:** `psychro.SI.MoistAirVolume(dry, humRatio, pressure float64) (float64, error)`. The IP form is `psychro.IP.MoistAirVolume(dry, humRatio, pressure float64) (float64, error)`. Single precision is `psychro.SI32.MoistAirVolume`, with `float32` inputs and a `float32` result.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dry` | `float64` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200 |
| `humRatio` | `float64` | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more |
| `pressure` | `float64` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

**Result:** `float64`, in m3/kg. Volume of moist air per kg of dry air.

**Errors:** The call gives the zero value and a `*psychro.Error` when:

- An input is NaN (not a number) or infinite. Go error: `psychro.ErrNonFinite`. To correct it: give a finite number.
- `humRatio` is negative, `pressure` is 0 or below, `dry` is at or below absolute zero, or the result overflows. Go error: `psychro.ErrOutOfRange`. To correct it: give the input a value inside its allowed range.

**Example:**

```go
result, err := psychro.SI.MoistAirVolume(25, 0.01, 101325)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g m3/kg\n", result)
```

Output:

```text
0.8582048108 m3/kg
```

**Method:** It applies the ideal gas law to the mix of dry air and water vapour.

### `TDryBulbFromMoistAirVolumeAndHumRatio`

**In plain words:** Tells you the air temperature when you know the volume of the air and the humidity ratio. Use it to undo a moist-air volume calculation.

**Call:** `psychro.SI.TDryBulbFromMoistAirVolumeAndHumRatio(volume, humRatio, pressure float64) (float64, error)`. The IP form is `psychro.IP.TDryBulbFromMoistAirVolumeAndHumRatio(volume, humRatio, pressure float64) (float64, error)`. Single precision is `psychro.SI32.TDryBulbFromMoistAirVolumeAndHumRatio`, with `float32` inputs and a `float32` result.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `volume` | `float64` | m3/kg | volume of the moist air per kg of dry air | no limit in the code; the tests cover 0.5 to 1.5 |
| `humRatio` | `float64` | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more |
| `pressure` | `float64` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

**Result:** `float64`, in degC. Dry-bulb temperature.

**Errors:** The call gives the zero value and a `*psychro.Error` when:

- An input is NaN (not a number) or infinite. Go error: `psychro.ErrNonFinite`. To correct it: give a finite number.
- `humRatio` is negative, `pressure` is 0 or below, or the result is not finite. Go error: `psychro.ErrOutOfRange`. To correct it: give the input a value inside its allowed range.

**Example:**

```go
result, err := psychro.SI.TDryBulbFromMoistAirVolumeAndHumRatio(0.85, 0.01, 101325)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g degC\n", result)
```

Output:

```text
22.14955647 degC
```

**Method:** It solves the ideal gas law for the temperature.

### `MoistAirDensity`

**In plain words:** Tells you the mass of 1 m3 of moist air, water included. Use it to turn an air flow in volume into a flow in mass.

**Call:** `psychro.SI.MoistAirDensity(dry, humRatio, pressure float64) (float64, error)`. The IP form is `psychro.IP.MoistAirDensity(dry, humRatio, pressure float64) (float64, error)`. Single precision is `psychro.SI32.MoistAirDensity`, with `float32` inputs and a `float32` result.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dry` | `float64` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200 |
| `humRatio` | `float64` | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more |
| `pressure` | `float64` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

**Result:** `float64`, in kg/m3. Density of moist air.

**Errors:** The call gives the zero value and a `*psychro.Error` when:

- An input is NaN (not a number) or infinite. Go error: `psychro.ErrNonFinite`. To correct it: give a finite number.
- `humRatio` is negative, `pressure` is 0 or below, `dry` is at or below -273.15, or the result overflows. Go error: `psychro.ErrOutOfRange`. To correct it: give the input a value inside its allowed range.

**Example:**

```go
result, err := psychro.SI.MoistAirDensity(25, 0.01, 101325)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g kg/m3\n", result)
```

Output:

```text
1.176875248 kg/m3
```

**Method:** It divides the mass of dry air plus water by the volume of the moist air.

### `SatAirEnthalpy`

**In plain words:** Tells you the heat content of air that is full of water, at a given temperature and pressure. Use it for cooling-coil and drying work.

**Call:** `psychro.SI.SatAirEnthalpy(tDryBulb, pressure float64) (float64, error)`. The IP form is `psychro.IP.SatAirEnthalpy(tDryBulb, pressure float64) (float64, error)`. Single precision is `psychro.SI32.SatAirEnthalpy`, with `float32` inputs and a `float32` result.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tDryBulb` | `float64` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `pressure` | `float64` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

**Result:** `float64`, in J/kg. Enthalpy of saturated air per kg of dry air.

**Errors:** The call gives the zero value and a `*psychro.Error` when:

- An input is NaN (not a number) or infinite. Go error: `psychro.ErrNonFinite`. To correct it: give a finite number.
- An input is outside its allowed range. Go error: `psychro.ErrOutOfRange`. To correct it: give the input a value inside its allowed range.
- The saturation pressure is not below `pressure`. Go error: `psychro.ErrInconsistentInputs`. To correct it: give inputs that agree with each other.

**Example:**

```go
result, err := psychro.SI.SatAirEnthalpy(25, 101325)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g J/kg\n", result)
```

Output:

```text
76306.6602 J/kg
```

**Method:** It finds the saturated humidity ratio, then the moist-air enthalpy at that ratio.

### `StandardAtmPressure`

**In plain words:** Tells you the air pressure of a standard atmosphere at a height above sea level. Use it when you have no barometer reading.

**Call:** `psychro.SI.StandardAtmPressure(altitude float64) (float64, error)`. The IP form is `psychro.IP.StandardAtmPressure(altitude float64) (float64, error)`. Single precision is `psychro.SI32.StandardAtmPressure`, with `float32` inputs and a `float32` result.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `altitude` | `float64` | m | height above sea level | no limit in the code; the tests cover -500 to 10000 |

**Result:** `float64`, in Pa. Pressure of the standard atmosphere.

**Errors:** The call gives the zero value and a `*psychro.Error` when:

- An input is NaN (not a number) or infinite. Go error: `psychro.ErrNonFinite`. To correct it: give a finite number.
- `altitude` is so high that the base of the formula is negative, or the result overflows. Go error: `psychro.ErrOutOfRange`. To correct it: give the input a value inside its allowed range.

**Example:**

```go
result, err := psychro.SI.StandardAtmPressure(1000)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g Pa\n", result)
```

Output:

```text
89874.51942 Pa
```

**Method:** It applies the published standard-atmosphere formula for pressure.

### `StandardAtmTemperature`

**In plain words:** Tells you the air temperature of a standard atmosphere at a height above sea level. Use it as a default when you have no measured temperature.

**Call:** `psychro.SI.StandardAtmTemperature(altitude float64) (float64, error)`. The IP form is `psychro.IP.StandardAtmTemperature(altitude float64) (float64, error)`. Single precision is `psychro.SI32.StandardAtmTemperature`, with `float32` inputs and a `float32` result.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `altitude` | `float64` | m | height above sea level | no limit in the code; the tests cover -500 to 10000 |

**Result:** `float64`, in degC. Temperature of the standard atmosphere.

**Errors:** The call gives the zero value and a `*psychro.Error` when:

- An input is NaN (not a number) or infinite. Go error: `psychro.ErrNonFinite`. To correct it: give a finite number.

**Example:**

```go
result, err := psychro.SI.StandardAtmTemperature(1000)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g degC\n", result)
```

Output:

```text
8.5 degC
```

**Method:** It applies the published standard-atmosphere formula for temperature.

### `StationPressure`

**In plain words:** Tells you the pressure that a barometer shows at your height, when you know the sea-level pressure of a weather report. It is the reverse of `sea_level_pressure`.

**Call:** `psychro.SI.StationPressure(seaLevelPressure, altitude, dry float64) (float64, error)`. The IP form is `psychro.IP.StationPressure(seaLevelPressure, altitude, dry float64) (float64, error)`. Single precision is `psychro.SI32.StationPressure`, with `float32` inputs and a `float32` result.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `seaLevelPressure` | `float64` | Pa | pressure reduced to sea level | no limit in the code; the tests cover 30000 to 110000 |
| `altitude` | `float64` | m | height above sea level | no limit in the code; the tests cover -500 to 10000 |
| `dry` | `float64` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200 |

**Result:** `float64`, in Pa. Pressure at the station.

**Errors:** The call gives the zero value and a `*psychro.Error` when:

- An input is NaN (not a number) or infinite. Go error: `psychro.ErrNonFinite`. To correct it: give a finite number.
- The mean temperature of the air column, found from `dry` and `altitude`, is at or below absolute zero, or the result overflows. Go error: `psychro.ErrOutOfRange`. To correct it: give the input a value inside its allowed range.

**Example:**

```go
result, err := psychro.SI.StationPressure(101325, 1000, 25)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g Pa\n", result)
```

Output:

```text
90466.67326 Pa
```

**Method:** It applies the hypsometric formula with the mean temperature of the air column.

### `SeaLevelPressure`

**In plain words:** Tells you what the pressure would be at sea level, when you know the pressure at your height. Use it to compare readings from places at different heights.

**Call:** `psychro.SI.SeaLevelPressure(stationPressure, altitude, dry float64) (float64, error)`. The IP form is `psychro.IP.SeaLevelPressure(stationPressure, altitude, dry float64) (float64, error)`. Single precision is `psychro.SI32.SeaLevelPressure`, with `float32` inputs and a `float32` result.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `stationPressure` | `float64` | Pa | pressure that a barometer shows at the station | no limit in the code; the tests cover 30000 to 110000 |
| `altitude` | `float64` | m | height above sea level | no limit in the code; the tests cover -500 to 10000 |
| `dry` | `float64` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200 |

**Result:** `float64`, in Pa. Pressure reduced to sea level.

**Errors:** The call gives the zero value and a `*psychro.Error` when:

- An input is NaN (not a number) or infinite. Go error: `psychro.ErrNonFinite`. To correct it: give a finite number.
- The mean temperature of the air column, found from `dry` and `altitude`, is at or below absolute zero, or the result overflows. Go error: `psychro.ErrOutOfRange`. To correct it: give the input a value inside its allowed range.

**Example:**

```go
result, err := psychro.SI.SeaLevelPressure(90000, 1000, 25)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g Pa\n", result)
```

Output:

```text
100802.3139 Pa
```

**Method:** It applies the hypsometric formula with the mean temperature of the air column.

### `CalcFromRelHum`

**In plain words:** Gives you the whole moist-air state in one call, when you know the temperature, the relative humidity and the pressure. Use it when you need many properties at once.

**Call:** `psychro.SI.CalcFromRelHum(dry, rh, pressure float64) (MoistAir, error)`. The IP form is `psychro.IP.CalcFromRelHum(dry, rh, pressure float64) (MoistAir, error)`. Single precision is `psychro.SI32.CalcFromRelHum`, with `float32` inputs and a `float32` result.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dry` | `float64` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `rh` | `float64` | 1 | relative humidity, as a fraction (0.5 means 50 %) | 0 to 1 |
| `pressure` | `float64` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

**Result:** `psychro.MoistAir`, a struct with eight `float64` fields. Fields set by this call: `HumRatio`, `TWetBulb`, `TDewPoint`, `VapPres`, `MoistAirEnthalpy`, `MoistAirVolume` and `DegreeOfSaturation`. The field `RelHum` holds your input. Units (SI): `HumRatio` kg/kg, `TWetBulb` degC, `TDewPoint` degC, `RelHum` fraction, `VapPres` Pa, `MoistAirEnthalpy` J/kg, `MoistAirVolume` m3/kg, `DegreeOfSaturation` fraction.

**Errors:** The call gives the zero value and a `*psychro.Error` when:

- An input is NaN (not a number) or infinite. Go error: `psychro.ErrNonFinite`. To correct it: give a finite number.
- An input is outside its range, or the dew point of the state is below -100. Go error: `psychro.ErrOutOfRange`. To correct it: give the input a value inside its allowed range.
- The vapour pressure is not below `pressure`. Go error: `psychro.ErrInconsistentInputs`. To correct it: give inputs that agree with each other.
- The search for the answer does not reach its aim. The search always ends, so this error is very rare. Go error: `psychro.ErrNoConvergence`. To correct it: check the inputs. The search did not reach its aim.

**Example:**

```go
result, err := psychro.SI.CalcFromRelHum(25, 0.5, 101325)
if err != nil {
	panic(err)
}
fmt.Printf("humidity ratio %.10g kg/kg, wet bulb %.10g degC, dew point %.10g degC\n", result.HumRatio, result.TWetBulb, result.TDewPoint)
fmt.Printf("relative humidity %.10g, vapour pressure %.10g Pa\n", result.RelHum, result.VapPres)
fmt.Printf("enthalpy %.10g J/kg, volume %.10g m3/kg, degree of saturation %.10g\n", result.MoistAirEnthalpy, result.MoistAirVolume, result.DegreeOfSaturation)
```

Output:

```text
humidity ratio 0.009881043691 kg/kg, wet bulb 17.88934225 degC, dew point 13.86397327 degC
relative humidity 0.5, vapour pressure 1584.608235 Pa
enthalpy 50321.9588 J/kg, volume 0.8580432639 m3/kg, degree of saturation 0.4920563364
```

**Method:** It calls the single functions in order and collects the results in one state.

### `CalcFromTDewPoint`

**In plain words:** Gives you the whole moist-air state in one call, when you know the temperature, the dew point and the pressure. Use it when you need many properties at once.

**Call:** `psychro.SI.CalcFromTDewPoint(dry, dew, pressure float64) (MoistAir, error)`. The IP form is `psychro.IP.CalcFromTDewPoint(dry, dew, pressure float64) (MoistAir, error)`. Single precision is `psychro.SI32.CalcFromTDewPoint`, with `float32` inputs and a `float32` result.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dry` | `float64` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `dew` | `float64` | degC | dew-point temperature (the temperature at which the air starts to drop water) | -100 to 200, and not above the dry-bulb temperature |
| `pressure` | `float64` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

**Result:** `psychro.MoistAir`, a struct with eight `float64` fields. Fields set by this call: `HumRatio`, `TWetBulb`, `RelHum`, `VapPres`, `MoistAirEnthalpy`, `MoistAirVolume` and `DegreeOfSaturation`. The field `TDewPoint` holds your input. Units (SI): `HumRatio` kg/kg, `TWetBulb` degC, `TDewPoint` degC, `RelHum` fraction, `VapPres` Pa, `MoistAirEnthalpy` J/kg, `MoistAirVolume` m3/kg, `DegreeOfSaturation` fraction.

**Errors:** The call gives the zero value and a `*psychro.Error` when:

- An input is NaN (not a number) or infinite. Go error: `psychro.ErrNonFinite`. To correct it: give a finite number.
- A temperature is outside -100 to 200, or `pressure` is 0 or below. Go error: `psychro.ErrOutOfRange`. To correct it: give the input a value inside its allowed range.
- `dew` is above `dry`, or the saturation pressure at the dew point is not below `pressure`. Go error: `psychro.ErrInconsistentInputs`. To correct it: give inputs that agree with each other.
- The search for the answer does not reach its aim. The search always ends, so this error is very rare. Go error: `psychro.ErrNoConvergence`. To correct it: check the inputs. The search did not reach its aim.

**Example:**

```go
result, err := psychro.SI.CalcFromTDewPoint(25, 14, 101325)
if err != nil {
	panic(err)
}
fmt.Printf("humidity ratio %.10g kg/kg, wet bulb %.10g degC, dew point %.10g degC\n", result.HumRatio, result.TWetBulb, result.TDewPoint)
fmt.Printf("relative humidity %.10g, vapour pressure %.10g Pa\n", result.RelHum, result.VapPres)
fmt.Printf("enthalpy %.10g J/kg, volume %.10g m3/kg, degree of saturation %.10g\n", result.MoistAirEnthalpy, result.MoistAirVolume, result.DegreeOfSaturation)
```

Output:

```text
humidity ratio 0.009970128127 kg/kg, wet bulb 17.96151919 degC, dew point 14 degC
relative humidity 0.5044367223, vapour pressure 1598.669169 Pa
enthalpy 50548.9014 J/kg, volume 0.8581642437 m3/kg, degree of saturation 0.4964925643
```

**Method:** It calls the single functions in order and collects the results in one state.

### `CalcFromTWetBulb`

**In plain words:** Gives you the whole moist-air state in one call, when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you need many properties at once.

**Call:** `psychro.SI.CalcFromTWetBulb(dry, wet, pressure float64) (MoistAir, error)`. The IP form is `psychro.IP.CalcFromTWetBulb(dry, wet, pressure float64) (MoistAir, error)`. Single precision is `psychro.SI32.CalcFromTWetBulb`, with `float32` inputs and a `float32` result.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dry` | `float64` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200 |
| `wet` | `float64` | degC | wet-bulb temperature (what a thermometer with a wet cloth on its tip shows) | -100 to 200, and not above the dry-bulb temperature |
| `pressure` | `float64` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000 |

**Result:** `psychro.MoistAir`, a struct with eight `float64` fields. Fields set by this call: `HumRatio`, `TDewPoint`, `RelHum`, `VapPres`, `MoistAirEnthalpy`, `MoistAirVolume` and `DegreeOfSaturation`. The field `TWetBulb` holds your input. Units (SI): `HumRatio` kg/kg, `TWetBulb` degC, `TDewPoint` degC, `RelHum` fraction, `VapPres` Pa, `MoistAirEnthalpy` J/kg, `MoistAirVolume` m3/kg, `DegreeOfSaturation` fraction.

**Errors:** The call gives the zero value and a `*psychro.Error` when:

- An input is NaN (not a number) or infinite. Go error: `psychro.ErrNonFinite`. To correct it: give a finite number.
- A temperature is outside -100 to 200, `pressure` is 0 or below, or the dew point of the state is below -100. Go error: `psychro.ErrOutOfRange`. To correct it: give the input a value inside its allowed range.
- `wet` is above `dry`, or a saturation or vapour pressure is not below `pressure`. Go error: `psychro.ErrInconsistentInputs`. To correct it: give inputs that agree with each other.
- The search for the answer does not reach its aim. The search always ends, so this error is very rare. Go error: `psychro.ErrNoConvergence`. To correct it: check the inputs. The search did not reach its aim.

**Example:**

```go
result, err := psychro.SI.CalcFromTWetBulb(25, 18, 101325)
if err != nil {
	panic(err)
}
fmt.Printf("humidity ratio %.10g kg/kg, wet bulb %.10g degC, dew point %.10g degC\n", result.HumRatio, result.TWetBulb, result.TDewPoint)
fmt.Printf("relative humidity %.10g, vapour pressure %.10g Pa\n", result.RelHum, result.VapPres)
fmt.Printf("enthalpy %.10g J/kg, volume %.10g m3/kg, degree of saturation %.10g\n", result.MoistAirEnthalpy, result.MoistAirVolume, result.DegreeOfSaturation)
```

Output:

```text
humidity ratio 0.01001773001 kg/kg, wet bulb 18 degC, dew point 14.07223925 degC
relative humidity 0.506806953, vapour pressure 1606.180943 Pa
enthalpy 50670.16721 J/kg, volume 0.8582288888 m3/kg, degree of saturation 0.4988630436
```

**Method:** It calls the single functions in order and collects the results in one state.

## Errors

Each call returns a value and an `error`. Check the error before you use the value. When the call fails, the value is the zero value.

The error is a `*psychro.Error`. It has two fields: `Kind` (type `psychro.ErrorKind`) and `Input` (the name of the input that caused the error).

| Kind | Sentinel | Cause |
|---|---|---|
| `OutOfRange` | `psychro.ErrOutOfRange` | An input is outside its allowed range. |
| `InconsistentInputs` | `psychro.ErrInconsistentInputs` | Each input is valid, but they do not fit together. |
| `NoConvergence` | `psychro.ErrNoConvergence` | A search did not reach its aim. This is very rare. |
| `NonFinite` | `psychro.ErrNonFinite` | An input is NaN (not a number) or infinite. |

Use `errors.Is(err, psychro.ErrOutOfRange)` to test a kind. Use `errors.As(err, &detail)` with `var detail *psychro.Error` to read `Kind` and `Input`. The quick start shows both. No function panics on any input.

## Number types

- `float64` is the main type. `psychro.SI` and `psychro.IP` take and return `float64`.
- `float32` is the single-precision type. `psychro.SI32` and `psychro.IP32` take and return `float32`. They widen each input to `float64`, compute with the `float64` functions, and round each result once to `float32`. A result can overflow to infinity or underflow to zero in this last step.
- `psychro.MoistAir` is a struct with eight `float64` fields: `HumRatio`, `TWetBulb`, `TDewPoint`, `RelHum`, `VapPres`, `MoistAirEnthalpy`, `MoistAirVolume` and `DegreeOfSaturation`. `psychro.MoistAir32` has the same fields as `float32`. `MoistAir.To32` rounds each field once.
- `psychro.ErrorKind` is an `int` type. Its `String` method gives `out_of_range`, `inconsistent_inputs`, `no_convergence` or `non_finite`.

## Accuracy

The Go code gives the same bits as the Rust code for the same inputs. The tests compare the Go result with the reference values for every row of the test data, for both unit systems and both precisions. The Rust crate itself was compared with a 50-digit calculation, with PsychroLib, with published table values and, for five functions, with CoolProp. All 122 outputs (45 functions, SI and IP) stay inside their bounds. The largest relative error is 5.19e-10, for the dew point in `TDewPointFromHumRatio` (SI). Two temperature conversions give a result near 0, where a relative error has no meaning. Their largest absolute error is 2.84e-14. The largest absolute error of all is 8.79e-7 J/kg, for the enthalpy of `CalcFromRelHum` (SI), on a value of about 5e4 J/kg. The table of every output is in [docs/accuracy-measured.md](https://github.com/ricemath/ricemath-psychro/blob/main/docs/accuracy-measured.md).

### Numbers with an uncertainty

Plain calls keep their signature, type, result bits and speed. Nothing more is required.
See [numbers with an uncertainty](https://github.com/ricemath/ricemath-psychro/blob/main/docs/guide/numbers-with-an-uncertainty.md) for measured inputs, warnings and unavailable outputs.

## Comfort and air process functions in detail

Each section below has the plain words, the call, the inputs, the result and the errors of one function. The order is the order of the functions page.

### `HeatIndexF`

**In plain words:** Tells you how hot the air feels when it is warm and humid. Use it for a weather station or a work-safety log.

**Call:**

```go
func HeatIndexF(tF, relHum float64) (float64, error)
```

**Inputs:**

- `t_f`: air temperature, in degF. Allowed: 80 or more.
- `rel_hum`: relative humidity as a fraction. Allowed: 0.4 to 1.

**Result:** Heat index, in degF.

**Result in this language:** a number.

**Errors:**

- `t_f` is below 80 or `rel_hum` is below 0.4 (the fitted range). The error kind is `out_of_range`.
- `rel_hum` is above 1 or below 0. The error kind is `out_of_range`.

The function returns a non-nil `error`.

### `HeatIndexC`

**In plain words:** The same 'feels like' heat value, with the temperature in degC.

**Call:**

```go
func HeatIndexC(tC, relHum float64) (float64, error)
```

**Inputs:**

- `t_c`: air temperature, in degC. Allowed: 26.67 (80 degF) or more.
- `rel_hum`: relative humidity as a fraction. Allowed: 0.4 to 1.

**Result:** Heat index, in degC.

**Result in this language:** a number.

**Errors:**

- `t_c` is below 26.67 or `rel_hum` is below 0.4. The error kind is `out_of_range`.
- An input is NaN or infinite. The error kind is `non_finite`.

The function returns a non-nil `error`.

### `HeatIndexFOrAir`

**In plain words:** Gives the heat index in degF, or the air temperature when the heat index does not apply.

**Call:**

```go
func HeatIndexFOrAir(tF, relHum float64) (float64, error)
```

**Inputs:**

- `t_f`: air temperature, in degF.
- `rel_hum`: relative humidity as a fraction, 0 to 1.

**Result:** Heat index, or `t_f` outside the fitted range.

**Result in this language:** a number.

**Errors:**

- An input is NaN or infinite, or `rel_hum` is outside 0 to 1.

The function returns a non-nil `error`.

### `HeatIndexCOrAir`

**In plain words:** Gives the heat index in degC, or the air temperature when the heat index does not apply.

**Call:**

```go
func HeatIndexCOrAir(tC, relHum float64) (float64, error)
```

**Inputs:**

- `t_c`: air temperature, in degC.
- `rel_hum`: relative humidity as a fraction, 0 to 1.

**Result:** Heat index, or `t_c` outside the fitted range.

**Result in this language:** a number.

**Errors:**

- An input is NaN or infinite, or `rel_hum` is outside 0 to 1.

The function returns a non-nil `error`.

### `HeatIndexInFittedRange`

**In plain words:** Tells you whether the heat index formula applies to a temperature and humidity.

**Call:**

```go
func HeatIndexInFittedRange(tF, relHum float64) bool
```

**Inputs:**

- `t_f`: air temperature, in degF.
- `rel_hum`: relative humidity as a fraction.

**Result:** `true` when `t_f` is 80 or more and `rel_hum` is 0.4 or more.

**Result in this language:** true when inside, false when outside.

**Errors:**

- It does not fail. A NaN gives `false`.

### `WindChillF`

**In plain words:** Tells you how cold the air feels with the wind. Use it for cold-weather displays.

**Call:**

```go
func WindChillF(tF, vMph float64) (float64, error)
```

**Inputs:**

- `t_f`: air temperature, in degF. Allowed: 50 or less.
- `v_mph`: wind speed, in miles per hour. Allowed: more than 3.

**Result:** Wind chill, in degF.

**Result in this language:** a number.

**Errors:**

- `t_f` is above 50 or `v_mph` is 3 or less. The error kind is `out_of_range`.
- An input is NaN or infinite. The error kind is `non_finite`.

The function returns a non-nil `error`.

### `WindChillFOrAir`

**In plain words:** Gives the wind chill in degF, or the air temperature when the wind chill does not apply.

**Call:**

```go
func WindChillFOrAir(tF, vMph float64) (float64, error)
```

**Inputs:**

- `t_f`: air temperature, in degF.
- `v_mph`: wind speed, in miles per hour.

**Result:** Wind chill, or `t_f` outside the valid range.

**Result in this language:** a number.

**Errors:**

- An input is NaN or infinite.

The function returns a non-nil `error`.

### `WindChillC`

**In plain words:** The same wind chill, with the temperature in degC and the wind in km/h.

**Call:**

```go
func WindChillC(tC, vKmh float64) (float64, error)
```

**Inputs:**

- `t_c`: air temperature, in degC. Allowed: 10 or less.
- `v_kmh`: wind speed, in km/h. Allowed: more than 4.828032.

**Result:** Wind chill, in degC.

**Result in this language:** a number.

**Errors:**

- `t_c` is above 10 or `v_kmh` is too low. The error kind is `out_of_range`.
- An input is NaN or infinite. The error kind is `non_finite`.

The function returns a non-nil `error`.

### `WindChillCOrAir`

**In plain words:** Gives the wind chill in degC, or the air temperature when the wind chill does not apply.

**Call:**

```go
func WindChillCOrAir(tC, vKmh float64) (float64, error)
```

**Inputs:**

- `t_c`: air temperature, in degC.
- `v_kmh`: wind speed, in km/h.

**Result:** Wind chill, or `t_c` outside the valid range.

**Result in this language:** a number.

**Errors:**

- An input is NaN or infinite.

The function returns a non-nil `error`.

### `Humidex`

**In plain words:** Tells you how hot and humid the air feels in the Canadian humidex scale.

**Call:**

```go
func Humidex(tC, dewPointC float64) (float64, error)
```

**Inputs:**

- `t_c`: air temperature, in degC.
- `dew_point_c`: dew point, in degC. Allowed: above -273.15 and not above `t_c`.

**Result:** Humidex (a number on a degC-like scale).

**Result in this language:** a number.

**Errors:**

- `dew_point_c` is above `t_c`. The error kind is `inconsistent_inputs`.
- `dew_point_c` is at or below -273.15. The error kind is `out_of_range`.
- An input is NaN or infinite. The error kind is `non_finite`.

The function returns a non-nil `error`.

### `HumidexFromRH`

**In plain words:** The humidex from a temperature and a relative humidity.

**Call:**

```go
func HumidexFromRH(tC, relHum float64) (float64, error)
```

**Inputs:**

- `t_c`: air temperature, in degC.
- `rel_hum`: relative humidity as a fraction, 0 to 1.

**Result:** Humidex.

**Result in this language:** a number.

**Errors:**

- The errors of the dew-point function and of humidex. A relative humidity outside 0 to 1 is `out_of_range`.

The function returns a non-nil `error`.

### `HumidexBand` (the function is `HumidexBandOf`

**In plain words:** Puts a humidex value into one of five ranges.

**Call:**

```go
func HumidexBandOf(h float64) HumidexBand
```

**Inputs:**

- `h`: a humidex value.

**Result:** One of `Under20`, `From20To29`, `From30To39`, `From40To45`, `Over45`.

**Result in this language:** a `HumidexBand` value.

**Errors:**

- It does not fail. A NaN gives `Under20`.

### `MixStreams`

**In plain words:** Mixes two air streams and gives the state of the mixture. Use it for return air and outside air.

**Call:**

```go
func (s *System) MixStreams(m1, t1, w1, m2, t2, w2, pressure float64) (MixResult, error)
```

The method is on `System`; the system holds the unit choice.

**Inputs:** `m1`, `m2` (dry-air flows, kg/s, above 0); `t1`, `t2` (degC); `w1`, `w2` (humidity ratios, kg/kg, 0 or more); `pressure` (Pa, above 0).

**Result:** A `MixResult` with the dry-air flow, the dry-bulb temperature, the humidity ratio, the enthalpy, the relative humidity and `fog`. When `fog` is true, liquid water forms; the state shown is the formal one and the true final state is not computed.

**Result in this language:** a record with the fields `dry_air_flow`, `t_dry_bulb`, `hum_ratio`, `enthalpy`, `rel_hum` and `fog`.

**Errors:** a flow is 0 or below, a humidity ratio is below 0, the pressure is 0 or below, or a number is not finite.

The function returns a non-nil `error`.

### `MixFractionForTemperature`

**In plain words:** Finds the share of stream 1 in the mixture that gives a wanted temperature.

**Call:**

```go
func (s *System) MixFractionForTemperature(t1, w1, t2, w2, tTarget, pressure float64) (float64, error)
```

The method is on `System`; the system holds the unit choice.

**Inputs:** `t1`, `w1`, `t2`, `w2`, `t_target` (degC) and `pressure` (Pa).

**Result:** The dry-air mass fraction of stream 1, from 0 to 1.

**Result in this language:** a number.

**Errors:** `t_target` is outside the two stream temperatures, or `t1` equals `t2`.

The function returns a non-nil `error`.

### `MixFractionForHumidity`

**In plain words:** Finds the share of stream 1 that gives a wanted humidity ratio: `(w_target - w2) / (w1 - w2)`.

**Call:**

```go
func MixFractionForHumidity(w1, w2, wTarget float64) (float64, error)
```

**Inputs:** `w1`, `w2`, `w_target` (kg/kg).

**Result:** The dry-air mass fraction of stream 1, from 0 to 1.

**Result in this language:** a number.

**Errors:** `w_target` is outside the two streams, or `w1` equals `w2`.

The function returns a non-nil `error`.

### `SensibleHeat`

**In plain words:** The heat to warm or cool air when its humidity ratio does not change, in W for a flow in kg/s.

**Call:**

```go
func (s *System) SensibleHeat(m, tIn, tOut, w, pressure float64) (float64, error)
```

The method is on `System`; the system holds the unit choice.

**Inputs:** `m` (kg/s), `t_in`, `t_out` (degC), `w` (kg/kg), `pressure` (Pa).

**Result:** `m (h(t_out, w) - h(t_in, w))`; positive for heating.

**Result in this language:** a number.

**Errors:** `w` is below 0 or the pressure is 0 or below.

The function returns a non-nil `error`.

### `CoilLoads`

**In plain words:** The condensate and the heat taken out by a cooling coil that also dries the air, split into a sensible and a latent part.

**Call:**

```go
func (s *System) CoilLoads(m, tIn, wIn, tOut, wOut, tCondensate float64) (CoilLoads, error)
```

The method is on `System`; the system holds the unit choice.

**Inputs:** `m` (kg/s), `t_in`, `w_in`, `t_out`, `w_out`, `t_condensate` (degC).

**Result:** `CoilLoads`: condensate flow, total, sensible, latent and sensible heat ratio. The split is a convention: the sensible part is the cooling at the outlet humidity ratio. The condensate enthalpy uses 4186 J/(kg K), a round value that is not from a read source.

**Result in this language:** a record with the fields `condensate_flow`, `total`, `sensible`, `latent` and `sensible_heat_ratio`.

**Errors:** a flow is 0 or below, a humidity ratio is below 0, or `w_out` is above `w_in`.

The function returns a non-nil `error`.

### `HumidifySteam`

**In plain words:** The state of the air after steam is added. You give the specific enthalpy of the steam in the reference state of the crate (liquid water at 0 degC is 0); the crate has no steam table.

**Call:**

```go
func (s *System) HumidifySteam(m, tIn, wIn, steamFlow, steamEnthalpy, pressure float64) (ProcessState, error)
```

The method is on `System`; the system holds the unit choice.

**Inputs:** `m`, `steam_flow` (kg/s), `t_in` (degC), `w_in` (kg/kg), `steam_enthalpy` (J/kg), `pressure` (Pa).

**Result:** A `ProcessState` with temperature, humidity ratio, enthalpy and relative humidity.

**Result in this language:** a record with the fields `t_dry_bulb`, `hum_ratio`, `enthalpy` and `rel_hum`.

**Errors:** `m` is 0 or below, the steam flow or humidity ratio is below 0, or a number is not finite.

The function returns a non-nil `error`.

### `HumidifyAdiabatic`

**In plain words:** The state after a spray or pad humidifier or a direct evaporative cooler. The wet-bulb temperature stays constant.

**Call:**

```go
func (s *System) HumidifyAdiabatic(tIn, wIn, effectiveness, pressure float64) (ProcessState, error)
```

The method is on `System`; the system holds the unit choice.

**Inputs:** `t_in` (degC), `w_in` (kg/kg), `effectiveness` (0 to 1), `pressure` (Pa).

**Result:** A `ProcessState`; `t_out = t_in - effectiveness (t_in - t_wb)`.

**Result in this language:** a record with the fields `t_dry_bulb`, `hum_ratio`, `enthalpy` and `rel_hum`.

**Errors:** the effectiveness is outside 0 to 1, or the humidity ratio is below 0.

The function returns a non-nil `error`.

### `CoilBypass`

**In plain words:** The air state after a coil with a bypass factor: a share of the air passes the coil unchanged, the rest leaves saturated at the apparatus dew point. Textbooks often define the factor with temperatures, and then the values differ a little.

**Call:**

```go
func (s *System) CoilBypass(tIn, wIn, tApparatusDewPoint, bypassFactor, pressure float64) (ProcessState, error)
```

The method is on `System`; the system holds the unit choice.

**Inputs:** `t_in` (degC), `w_in` (kg/kg), `t_apparatus_dew_point` (degC), `bypass_factor` (0 to 1), `pressure` (Pa).

**Result:** A `ProcessState`. Factor 1 gives the inlet air; factor 0 gives the saturated air.

**Result in this language:** a record with the fields `t_dry_bulb`, `hum_ratio`, `enthalpy` and `rel_hum`.

**Errors:** the bypass factor is outside 0 to 1, or the humidity ratio is below 0.

The function returns a non-nil `error`.

### `BypassFactorOf`

**In plain words:** The bypass factor from enthalpies: `(h_out - h_adp) / (h_in - h_adp)`.

**Call:**

```go
func BypassFactorOf(hIn, hOut, hAdp float64) (float64, error)
```

**Inputs:** `h_in`, `h_out`, `h_adp` (J/kg of dry air).

**Result:** The factor, without a unit.

**Result in this language:** a number.

**Errors:** `h_in` equals `h_adp`.

The function returns a non-nil `error`.

### `DryAirMassFlow`

**In plain words:** Turns a volume flow of moist air into a flow of dry air: `volume_flow / v`.

**Call:**

```go
func (s *System) DryAirMassFlow(volumeFlow, t, w, pressure float64) (float64, error)
```

The method is on `System`; the system holds the unit choice.

**Inputs:** `volume_flow` (m3/s, above 0), `t` (degC), `w` (kg/kg), `pressure` (Pa).

**Result:** The dry-air flow, in kg/s.

**Result in this language:** a number.

**Errors:** the volume flow is 0 or below, the humidity ratio is below 0, or the pressure is 0 or below.

The function returns a non-nil `error`.


## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-psychro/blob/main/CHANGELOG.md).

### Go module 0.1.1 (no tag yet)

First Go release. Install it with `go get ricemath.com/psychro@v0.1.2`, or build from a checkout.

- Functions for temperature, vapour pressure, dew point, humidity ratio, specific humidity, wet bulb, saturation, enthalpy, volume, density and atmosphere, for SI and IP units.
- Single-precision systems `SI32` and `IP32`.
- The state types `MoistAir` and `MoistAir32`.
- The `Error` type with the sentinels `ErrOutOfRange`, `ErrInconsistentInputs`, `ErrNoConvergence` and `ErrNonFinite`.

Limits that you must know:

- For a state with a wet bulb above the boiling point of the pressure (for example dry bulb 200 degC, humidity ratio 0.2, 101325 Pa), `TWetBulbFromHumRatio` and the functions that use it give the same result as PsychroLib 2.5.0 (199.99974 degC in that example). The result is not physical there. There is no cap on purpose.
- This is an alpha release. ASHRAE does not certify, approve or endorse it. It does not replace a check of the result by a qualified person.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-psychro/issues).

## Technical notes

For maintainers.

- The module path is `ricemath.com/psychro`. The package name is `psychro`. Go 1.24 is the minimum. The module has no `require` line and no `go.sum`.
- Each release will be the git tag `go/vX.Y.Z`, for example `go/v0.1.2`. The version is the version of the Rust crate. Version v0 makes no stability promise.
- The functions `exp`, `log` and `pow` are ports of libm 0.2.16 in `go/internal/libm`, because the `math` functions of Go differ in their last bits. A product that feeds a sum is written `float64(x*y) + z`, so no architecture makes an FMA. These choices keep the bits of the Rust results on every platform by design. The tests replay every route of every fixture row.
- Rust `si::x` becomes `psychro.SI.X`. Rust `ip::x` becomes `psychro.IP.X`. Rust `si32` and `ip32` become `psychro.SI32` and `psychro.IP32`.
- Run `go test -race ./...` from `go/`. The tests include this page: `TestReadmeExamplesRun` in `go/docs_test.go` runs each example block of this page and compares its output with the block after it.
- The optional package `ricemath.com/psychro/cgo` (package `psychrocgo`) calls the Rust code through the C library. It needs cgo and a C compiler. `TestPureGoHasTheRustBits` checks that the pure Go result has the bits of the C library result on every fixture row.
- More text for maintainers: https://github.com/ricemath/ricemath-psychro/blob/main/docs/go.md
- Reference documentation: https://pkg.go.dev/ricemath.com/psychro

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-psychro/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-psychro/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
