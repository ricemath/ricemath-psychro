# psychro, for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-psychro/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-psychro/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-psychro/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-psychro/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-psychro/blob/main/docs/c-api.md) | [Ada](https://github.com/ricemath/ricemath-psychro/blob/main/docs/ada.md) | [Excel](https://github.com/ricemath/ricemath-psychro/blob/main/docs/excel.md) | [R](https://github.com/ricemath/ricemath-psychro/blob/main/r/README.md) | [COBOL](https://github.com/ricemath/ricemath-psychro/blob/main/cobol/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-psychro/blob/main/csharp/README.md) | [Perl](https://github.com/ricemath/ricemath-psychro/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-psychro/blob/main/java/README.md) | [Fortran](https://github.com/ricemath/ricemath-psychro/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-psychro/blob/main/docs/matlab.md) | [Kotlin](https://github.com/ricemath/ricemath-psychro/blob/main/kotlin/README.md) | [PHP](https://github.com/ricemath/ricemath-psychro/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-psychro/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-psychro/blob/main/vb/README.md)

## In plain words

Air always holds some water. This library does the sums about air and the water in it. These sums have the name psychrometrics. You give a few facts, such as the air temperature and the relative humidity. You get other facts, such as the dew point. The Kotlin package `com.ricemath.psychro.kotlin` is a thin layer over the Java package of this library. It gives you the functions of the library as Kotlin functions with named arguments. It calls the same C library that the other languages use, so the answers are the same. Kotlin does no sum by itself.

The package is for the desktop and server JVM, Java 22 or later. It does not run on Android.

## Install

Build the package from the source folder of the repository. You need `javac` and `kotlinc`, and the C library as a shared library (`libricemath_psychro_capi.so` on Linux).

```text
cargo build --release -p ricemath-psychro-capi
javac --release 22 -d build/java $(find java/src/main/java -name '*.java')
kotlinc -jvm-target 22 -cp build/java -d build/kotlin $(find kotlin/src/main/kotlin -name '*.kt')
```

Run a program with `java --enable-native-access=ALL-UNNAMED -Dricemath.psychro.lib=target/release/libricemath_psychro_capi.so`, and put `build/java`, `build/kotlin` and `kotlin-stdlib.jar` of your Kotlin install on the class path. The package is not on a package index: you build it yourself.

## Example

```kotlin
import com.ricemath.psychro.kotlin.calcFromRelHumSi
import com.ricemath.psychro.kotlin.tKelvinFromTCelsiusSi
import java.util.Locale

fun main() {
    val kelvin = tKelvinFromTCelsiusSi(25.0)
    println("%.2f K".format(Locale.ROOT, kelvin))
    val air = calcFromRelHumSi(tDryBulb = 25.0, relHum = 0.5, pressure = 101325.0)
    println("%.2f degC wet bulb".format(Locale.ROOT, air.tWetBulb))
}
```

Output:

```text
298.15 K
17.89 degC wet bulb
```

A function that gives many values returns a record, for example `calcFromRelHumSi` gives `CalcFromRelHum`. Read a value with its name, such as `air.tWetBulb`. A function with the same name and `Float` arguments gives a `Float` result. Write `25.0` and not `25`.

## How to read an error

When the C library rejects an input, the function throws `PsychroException`. The program does not stop by itself: catch the exception. It has `kind` (an `ErrorKind`), `function`, `inputIndex` and `inputName`.

```kotlin
import com.ricemath.psychro.kotlin.PsychroException
import com.ricemath.psychro.kotlin.humRatioFromRelHumSi

fun main() {
    try {
        humRatioFromRelHumSi(tDryBulb = 20.0, relHum = 2.0, pressure = 101325.0)
    } catch (e: PsychroException) {
        println(e.message)
    }
}
```

The message is `out_of_range in hum_ratio_from_rel_hum_si: input rel_hum (number 1)`. The relative humidity must be from 0 to 1, so 2.0 is out of range. The input number counts from 0.

## How to read a result with a standard deviation

A function that takes `Measured` inputs, for example `Measured(20.0, 0.5)` for a value and its standard deviation, gives a result with a standard deviation. Each output is a `MeasuredResult` with `value`, `stdDev`, `gradient` and `warnings`. When the library cannot give an output, `isAvailable` is false and `unavailableReason` says why; a read of `value` then throws `PsychroException`. The comfort functions with a name that ends in `U` give an `Out` with `value`, `stdDev` and `note`. The note is 0 for a normal result, 1 for an input near the end of the range of the formula, and 2 for a jump at a formula seam. The functions with `Propagate` in the name take arrays of values and standard deviations, and an optional correlation matrix.

## Functions

Each name below is a Kotlin function in the package `com.ricemath.psychro.kotlin`. A name that ends in `Si` uses SI units (degC, Pa, kg/kg, J/kg, m3/kg). A name that ends in `Ip` uses IP units (degF, psi, lb/lb, Btu/lb, ft3/lb). The functions `bulk` and `bulkWithStatistics` calculate one function for a whole column of inputs: the batch calls of the C library. The C functions that this package does not offer are in the file `kotlin/not-in-this-package.tsv`, each with its reason.

<!-- functions:begin (written by tools/gen_kotlin.py) -->

| Function | Inputs, with units | Result, with unit | Forms |
|---|---|---|---|
| `version` | none | String (String) | `Double` |
| `calcFromRelHumIp` | `tDryBulb` (degF), `relHum` (1), `pressure` (psi) | `humRatio` (lb/lb); `tWetBulb` (degF); `tDewPoint` (degF); `vapPres` (psi); `moistAirEnthalpy` (Btu/lb); `moistAirVolume` (ft3/lb); `degreeOfSaturation` (1) (CalcFromRelHum) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `calcFromRelHumSi` | `tDryBulb` (degC), `relHum` (1), `pressure` (Pa) | `humRatio` (kg/kg); `tWetBulb` (degC); `tDewPoint` (degC); `vapPres` (Pa); `moistAirEnthalpy` (J/kg); `moistAirVolume` (m3/kg); `degreeOfSaturation` (1) (CalcFromRelHum) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `calcFromTDewPointIp` | `tDryBulb` (degF), `tDewPoint` (degF), `pressure` (psi) | `humRatio` (lb/lb); `tWetBulb` (degF); `relHum` (1); `vapPres` (psi); `moistAirEnthalpy` (Btu/lb); `moistAirVolume` (ft3/lb); `degreeOfSaturation` (1) (CalcFromTDewPoint) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `calcFromTDewPointSi` | `tDryBulb` (degC), `tDewPoint` (degC), `pressure` (Pa) | `humRatio` (kg/kg); `tWetBulb` (degC); `relHum` (1); `vapPres` (Pa); `moistAirEnthalpy` (J/kg); `moistAirVolume` (m3/kg); `degreeOfSaturation` (1) (CalcFromTDewPoint) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `calcFromTWetBulbIp` | `tDryBulb` (degF), `tWetBulb` (degF), `pressure` (psi) | `humRatio` (lb/lb); `tDewPoint` (degF); `relHum` (1); `vapPres` (psi); `moistAirEnthalpy` (Btu/lb); `moistAirVolume` (ft3/lb); `degreeOfSaturation` (1) (CalcFromTWetBulb) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `calcFromTWetBulbSi` | `tDryBulb` (degC), `tWetBulb` (degC), `pressure` (Pa) | `humRatio` (kg/kg); `tDewPoint` (degC); `relHum` (1); `vapPres` (Pa); `moistAirEnthalpy` (J/kg); `moistAirVolume` (m3/kg); `degreeOfSaturation` (1) (CalcFromTWetBulb) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `degreeOfSaturationIp` | `tDryBulb` (degF), `humRatio` (lb/lb), `pressure` (psi) | `degreeOfSaturation` (1) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `degreeOfSaturationSi` | `tDryBulb` (degC), `humRatio` (kg/kg), `pressure` (Pa) | `degreeOfSaturation` (1) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `dryAirDensityIp` | `tDryBulb` (degF), `pressure` (psi) | `dryAirDensity` (lb/ft3) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `dryAirDensitySi` | `tDryBulb` (degC), `pressure` (Pa) | `dryAirDensity` (kg/m3) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `dryAirEnthalpyIp` | `tDryBulb` (degF) | `dryAirEnthalpy` (Btu/lb) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `dryAirEnthalpySi` | `tDryBulb` (degC) | `dryAirEnthalpy` (J/kg) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `dryAirVolumeIp` | `tDryBulb` (degF), `pressure` (psi) | `dryAirVolume` (ft3/lb) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `dryAirVolumeSi` | `tDryBulb` (degC), `pressure` (Pa) | `dryAirVolume` (m3/kg) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `humRatioFromEnthalpyAndTDryBulbIp` | `enthalpy` (Btu/lb), `tDryBulb` (degF) | `humRatio` (lb/lb) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `humRatioFromEnthalpyAndTDryBulbSi` | `enthalpy` (J/kg), `tDryBulb` (degC) | `humRatio` (kg/kg) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `humRatioFromRelHumIp` | `tDryBulb` (degF), `relHum` (1), `pressure` (psi) | `humRatio` (lb/lb) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `humRatioFromRelHumSi` | `tDryBulb` (degC), `relHum` (1), `pressure` (Pa) | `humRatio` (kg/kg) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `humRatioFromSpecificHumIp` | `specificHum` (lb/lb) | `humRatio` (lb/lb) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `humRatioFromSpecificHumSi` | `specificHum` (kg/kg) | `humRatio` (kg/kg) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `humRatioFromTDewPointIp` | `tDewPoint` (degF), `pressure` (psi) | `humRatio` (lb/lb) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `humRatioFromTDewPointSi` | `tDewPoint` (degC), `pressure` (Pa) | `humRatio` (kg/kg) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `humRatioFromTWetBulbIp` | `tDryBulb` (degF), `tWetBulb` (degF), `pressure` (psi) | `humRatio` (lb/lb) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `humRatioFromTWetBulbSi` | `tDryBulb` (degC), `tWetBulb` (degC), `pressure` (Pa) | `humRatio` (kg/kg) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `humRatioFromVapPresIp` | `vapPres` (psi), `pressure` (psi) | `humRatio` (lb/lb) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `humRatioFromVapPresSi` | `vapPres` (Pa), `pressure` (Pa) | `humRatio` (kg/kg) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `moistAirDensityIp` | `tDryBulb` (degF), `humRatio` (lb/lb), `pressure` (psi) | `moistAirDensity` (lb/ft3) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `moistAirDensitySi` | `tDryBulb` (degC), `humRatio` (kg/kg), `pressure` (Pa) | `moistAirDensity` (kg/m3) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `moistAirEnthalpyIp` | `tDryBulb` (degF), `humRatio` (lb/lb) | `moistAirEnthalpy` (Btu/lb) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `moistAirEnthalpySi` | `tDryBulb` (degC), `humRatio` (kg/kg) | `moistAirEnthalpy` (J/kg) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `moistAirVolumeIp` | `tDryBulb` (degF), `humRatio` (lb/lb), `pressure` (psi) | `moistAirVolume` (ft3/lb) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `moistAirVolumeSi` | `tDryBulb` (degC), `humRatio` (kg/kg), `pressure` (Pa) | `moistAirVolume` (m3/kg) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `relHumFromHumRatioIp` | `tDryBulb` (degF), `humRatio` (lb/lb), `pressure` (psi) | `relHum` (1) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `relHumFromHumRatioSi` | `tDryBulb` (degC), `humRatio` (kg/kg), `pressure` (Pa) | `relHum` (1) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `relHumFromTDewPointIp` | `tDryBulb` (degF), `tDewPoint` (degF) | `relHum` (1) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `relHumFromTDewPointSi` | `tDryBulb` (degC), `tDewPoint` (degC) | `relHum` (1) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `relHumFromTWetBulbIp` | `tDryBulb` (degF), `tWetBulb` (degF), `pressure` (psi) | `relHum` (1) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `relHumFromTWetBulbSi` | `tDryBulb` (degC), `tWetBulb` (degC), `pressure` (Pa) | `relHum` (1) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `relHumFromVapPresIp` | `tDryBulb` (degF), `vapPres` (psi) | `relHum` (1) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `relHumFromVapPresSi` | `tDryBulb` (degC), `vapPres` (Pa) | `relHum` (1) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `satAirEnthalpyIp` | `tDryBulb` (degF), `pressure` (psi) | `satAirEnthalpy` (Btu/lb) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `satAirEnthalpySi` | `tDryBulb` (degC), `pressure` (Pa) | `satAirEnthalpy` (J/kg) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `satHumRatioIp` | `tDryBulb` (degF), `pressure` (psi) | `satHumRatio` (lb/lb) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `satHumRatioSi` | `tDryBulb` (degC), `pressure` (Pa) | `satHumRatio` (kg/kg) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `satVapPresIp` | `tDryBulb` (degF) | `satVapPres` (psi) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `satVapPresSi` | `tDryBulb` (degC) | `satVapPres` (Pa) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `seaLevelPressureIp` | `stationPressure` (psi), `altitude` (ft), `tDryBulb` (degF) | `seaLevelPressure` (psi) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `seaLevelPressureSi` | `stationPressure` (Pa), `altitude` (m), `tDryBulb` (degC) | `seaLevelPressure` (Pa) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `specificHumFromHumRatioIp` | `humRatio` (lb/lb) | `specificHum` (lb/lb) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `specificHumFromHumRatioSi` | `humRatio` (kg/kg) | `specificHum` (kg/kg) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `standardAtmPressureIp` | `altitude` (ft) | `standardAtmPressure` (psi) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `standardAtmPressureSi` | `altitude` (m) | `standardAtmPressure` (Pa) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `standardAtmTemperatureIp` | `altitude` (ft) | `standardAtmTemperature` (degF) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `standardAtmTemperatureSi` | `altitude` (m) | `standardAtmTemperature` (degC) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `stationPressureIp` | `seaLevelPressure` (psi), `altitude` (ft), `tDryBulb` (degF) | `stationPressure` (psi) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `stationPressureSi` | `seaLevelPressure` (Pa), `altitude` (m), `tDryBulb` (degC) | `stationPressure` (Pa) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `tCelsiusFromTKelvinSi` | `tKelvin` (K) | `tCelsius` (degC) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `tDewPointFromHumRatioIp` | `tDryBulb` (degF), `humRatio` (lb/lb), `pressure` (psi) | `tDewPoint` (degF) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `tDewPointFromHumRatioSi` | `tDryBulb` (degC), `humRatio` (kg/kg), `pressure` (Pa) | `tDewPoint` (degC) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `tDewPointFromRelHumIp` | `tDryBulb` (degF), `relHum` (1) | `tDewPoint` (degF) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `tDewPointFromRelHumSi` | `tDryBulb` (degC), `relHum` (1) | `tDewPoint` (degC) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `tDewPointFromTWetBulbIp` | `tDryBulb` (degF), `tWetBulb` (degF), `pressure` (psi) | `tDewPoint` (degF) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `tDewPointFromTWetBulbSi` | `tDryBulb` (degC), `tWetBulb` (degC), `pressure` (Pa) | `tDewPoint` (degC) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `tDewPointFromVapPresIp` | `tDryBulb` (degF), `vapPres` (psi) | `tDewPoint` (degF) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `tDewPointFromVapPresSi` | `tDryBulb` (degC), `vapPres` (Pa) | `tDewPoint` (degC) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `tDryBulbFromEnthalpyAndHumRatioIp` | `enthalpy` (Btu/lb), `humRatio` (lb/lb) | `tDryBulb` (degF) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `tDryBulbFromEnthalpyAndHumRatioSi` | `enthalpy` (J/kg), `humRatio` (kg/kg) | `tDryBulb` (degC) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `tDryBulbFromMoistAirVolumeAndHumRatioIp` | `volume` (ft3/lb), `humRatio` (lb/lb), `pressure` (psi) | `tDryBulb` (degF) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `tDryBulbFromMoistAirVolumeAndHumRatioSi` | `volume` (m3/kg), `humRatio` (kg/kg), `pressure` (Pa) | `tDryBulb` (degC) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `tFahrenheitFromTRankineIp` | `tRankine` (degR) | `tFahrenheit` (degF) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `tKelvinFromTCelsiusSi` | `tCelsius` (degC) | `tKelvin` (K) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `tRankineFromTFahrenheitIp` | `tFahrenheit` (degF) | `tRankine` (degR) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `tWetBulbFromHumRatioIp` | `tDryBulb` (degF), `humRatio` (lb/lb), `pressure` (psi) | `tWetBulb` (degF) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `tWetBulbFromHumRatioSi` | `tDryBulb` (degC), `humRatio` (kg/kg), `pressure` (Pa) | `tWetBulb` (degC) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `tWetBulbFromRelHumIp` | `tDryBulb` (degF), `relHum` (1), `pressure` (psi) | `tWetBulb` (degF) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `tWetBulbFromRelHumSi` | `tDryBulb` (degC), `relHum` (1), `pressure` (Pa) | `tWetBulb` (degC) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `tWetBulbFromTDewPointIp` | `tDryBulb` (degF), `tDewPoint` (degF), `pressure` (psi) | `tWetBulb` (degF) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `tWetBulbFromTDewPointSi` | `tDryBulb` (degC), `tDewPoint` (degC), `pressure` (Pa) | `tWetBulb` (degC) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `vapPresFromHumRatioIp` | `humRatio` (lb/lb), `pressure` (psi) | `vapPres` (psi) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `vapPresFromHumRatioSi` | `humRatio` (kg/kg), `pressure` (Pa) | `vapPres` (Pa) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `vapPresFromRelHumIp` | `tDryBulb` (degF), `relHum` (1) | `vapPres` (psi) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `vapPresFromRelHumSi` | `tDryBulb` (degC), `relHum` (1) | `vapPres` (Pa) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `vapPresFromTDewPointIp` | `tDewPoint` (degF) | `vapPres` (psi) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `vapPresFromTDewPointSi` | `tDewPoint` (degC) | `vapPres` (Pa) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `vaporPressureDeficitIp` | `tDryBulb` (degF), `humRatio` (lb/lb), `pressure` (psi) | `vaporPressureDeficit` (psi) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `vaporPressureDeficitSi` | `tDryBulb` (degC), `humRatio` (kg/kg), `pressure` (Pa) | `vaporPressureDeficit` (Pa) | `Double`, `Float`, `Measured` with a standard deviation, arrays with `Propagate` |
| `heatIndexF` | `tF`, `relHum` | t_f in degF, rel_hum a fraction; result degF | `Double` |
| `heatIndexC` | `tC`, `relHum` | t_c in degC, rel_hum a fraction; result degC | `Double` |
| `heatIndexFOrAir` | `tF`, `relHum` | as heat_index_f; the air temperature outside the fit | `Double` |
| `heatIndexCOrAir` | `tC`, `relHum` | as heat_index_c; the air temperature outside the fit | `Double` |
| `windChillF` | `tF`, `vMph` | t_f in degF, v_mph in mph; result degF | `Double` |
| `windChillC` | `tC`, `vKmh` | t_c in degC, v_kmh in km/h; result degC | `Double` |
| `windChillFOrAir` | `tF`, `vMph` | as wind_chill_f; the air temperature outside the range | `Double` |
| `windChillCOrAir` | `tC`, `vKmh` | as wind_chill_c; the air temperature outside the range | `Double` |
| `humidex` | `tC`, `dewPointC` | t_c and dew_point_c in degC; result humidex number | `Double` |
| `humidexFromRh` | `tC`, `relHum` | t_c in degC, rel_hum a fraction; result humidex number | `Double` |
| `heatIndexInFittedRange` | `tF`, `relHum` | 1 inside the fitted range (t_f degF), else 0; NaN gives 0. | `Double` |
| `humidexBand` | `h` | Humidex band code 0 to 4. | `Double` |
| `heatIndexFF32` | `tF`, `relHum` | t_f in degF, rel_hum a fraction; result degF | `Double`, `Float` |
| `heatIndexCF32` | `tC`, `relHum` | t_c in degC, rel_hum a fraction; result degC | `Double`, `Float` |
| `heatIndexFOrAirF32` | `tF`, `relHum` | as heat_index_f; the air temperature outside the fit | `Double`, `Float` |
| `heatIndexCOrAirF32` | `tC`, `relHum` | as heat_index_c; the air temperature outside the fit | `Double`, `Float` |
| `windChillFF32` | `tF`, `vMph` | t_f in degF, v_mph in mph; result degF | `Double`, `Float` |
| `windChillCF32` | `tC`, `vKmh` | t_c in degC, v_kmh in km/h; result degC | `Double`, `Float` |
| `windChillFOrAirF32` | `tF`, `vMph` | as wind_chill_f; the air temperature outside the range | `Double`, `Float` |
| `windChillCOrAirF32` | `tC`, `vKmh` | as wind_chill_c; the air temperature outside the range | `Double`, `Float` |
| `humidexF32` | `tC`, `dewPointC` | t_c and dew_point_c in degC; result humidex number | `Double`, `Float` |
| `humidexFromRhF32` | `tC`, `relHum` | t_c in degC, rel_hum a fraction; result humidex number | `Double`, `Float` |
| `heatIndexInFittedRangeF32` | `tF`, `relHum` | 1 inside the fitted range (t_f degF), else 0; NaN gives 0. | `Double`, `Float` |
| `humidexBandF32` | `h` | Humidex band code 0 to 4. | `Double`, `Float` |
| `mixStreamsSi` | `m1`, `t1`, `w1`, `m2`, `t2`, `w2`, `pressure` | Mix two streams; flows per dry air. (MixResult) | `Double` |
| `mixFractionForTemperatureSi` | `t1`, `w1`, `t2`, `w2`, `tTarget`, `pressure` | Fraction of stream 1 for a target temperature. | `Double` |
| `mixFractionForHumiditySi` | `w1`, `w2`, `wTarget` | Fraction of stream 1 for a target humidity ratio. | `Double` |
| `sensibleHeatSi` | `m`, `tIn`, `tOut`, `w`, `pressure` | Sensible heat of a stream with no condensate. | `Double` |
| `coilLoadsSi` | `m`, `tIn`, `wIn`, `tOut`, `wOut`, `tCondensate` | Loads of a cooling and dehumidifying coil. (CoilLoads) | `Double` |
| `humidifySteamSi` | `m`, `tIn`, `wIn`, `steamFlow`, `steamEnthalpy`, `pressure` | Add steam to a stream. (ProcessState) | `Double` |
| `humidifyAdiabaticSi` | `tIn`, `wIn`, `effectiveness`, `pressure` | Spray or pad humidifier. (ProcessState) | `Double` |
| `coilBypassSi` | `tIn`, `wIn`, `tApparatusDewPoint`, `bypassFactor`, `pressure` | Coil with a bypass factor. (ProcessState) | `Double` |
| `bypassFactorOfSi` | `hIn`, `hOut`, `hAdp` | Bypass factor from enthalpies. | `Double` |
| `dryAirMassFlowSi` | `volumeFlow`, `t`, `w`, `pressure` | Dry-air mass flow from a volume flow. | `Double` |
| `mixStreamsIp` | `m1`, `t1`, `w1`, `m2`, `t2`, `w2`, `pressure` | Mix two streams; flows per dry air. (MixResult) | `Double` |
| `mixFractionForTemperatureIp` | `t1`, `w1`, `t2`, `w2`, `tTarget`, `pressure` | Fraction of stream 1 for a target temperature. | `Double` |
| `mixFractionForHumidityIp` | `w1`, `w2`, `wTarget` | Fraction of stream 1 for a target humidity ratio. | `Double` |
| `sensibleHeatIp` | `m`, `tIn`, `tOut`, `w`, `pressure` | Sensible heat of a stream with no condensate. | `Double` |
| `coilLoadsIp` | `m`, `tIn`, `wIn`, `tOut`, `wOut`, `tCondensate` | Loads of a cooling and dehumidifying coil. (CoilLoads) | `Double` |
| `humidifySteamIp` | `m`, `tIn`, `wIn`, `steamFlow`, `steamEnthalpy`, `pressure` | Add steam to a stream. (ProcessState) | `Double` |
| `humidifyAdiabaticIp` | `tIn`, `wIn`, `effectiveness`, `pressure` | Spray or pad humidifier. (ProcessState) | `Double` |
| `coilBypassIp` | `tIn`, `wIn`, `tApparatusDewPoint`, `bypassFactor`, `pressure` | Coil with a bypass factor. (ProcessState) | `Double` |
| `bypassFactorOfIp` | `hIn`, `hOut`, `hAdp` | Bypass factor from enthalpies. | `Double` |
| `dryAirMassFlowIp` | `volumeFlow`, `t`, `w`, `pressure` | Dry-air mass flow from a volume flow. | `Double` |
| `heatIndexFU` | `tF`, `relHum`, `fitUncertainty` | heat_index_f with a standard deviation; fit_uncertainty in the result unit. (Out) | `Double`, `Measured` with a standard deviation |
| `heatIndexFUF32` | `tF`, `relHum`, `fitUncertainty` | heat_index_f with a standard deviation; fit_uncertainty in the result unit. (Out) | `Double`, `Float` |
| `heatIndexCU` | `tC`, `relHum`, `fitUncertainty` | heat_index_c with a standard deviation; fit_uncertainty in the result unit. (Out) | `Double`, `Measured` with a standard deviation |
| `heatIndexCUF32` | `tC`, `relHum`, `fitUncertainty` | heat_index_c with a standard deviation; fit_uncertainty in the result unit. (Out) | `Double`, `Float` |
| `windChillFU` | `tF`, `vMph`, `fitUncertainty` | wind_chill_f with a standard deviation; fit_uncertainty in the result unit. (Out) | `Double`, `Measured` with a standard deviation |
| `windChillFUF32` | `tF`, `vMph`, `fitUncertainty` | wind_chill_f with a standard deviation; fit_uncertainty in the result unit. (Out) | `Double`, `Float` |
| `windChillCU` | `tC`, `vKmh`, `fitUncertainty` | wind_chill_c with a standard deviation; fit_uncertainty in the result unit. (Out) | `Double`, `Measured` with a standard deviation |
| `windChillCUF32` | `tC`, `vKmh`, `fitUncertainty` | wind_chill_c with a standard deviation; fit_uncertainty in the result unit. (Out) | `Double`, `Float` |
| `humidexU` | `tC`, `dewPointC`, `fitUncertainty` | humidex with a standard deviation; fit_uncertainty in the result unit. (Out) | `Double`, `Measured` with a standard deviation |
| `humidexUF32` | `tC`, `dewPointC`, `fitUncertainty` | humidex with a standard deviation; fit_uncertainty in the result unit. (Out) | `Double`, `Float` |
| `humidexFromRhU` | `tC`, `relHum`, `fitUncertainty` | humidex_from_rh with a standard deviation; fit_uncertainty in the result unit. (Out) | `Double`, `Measured` with a standard deviation |
| `humidexFromRhUF32` | `tC`, `relHum`, `fitUncertainty` | humidex_from_rh with a standard deviation; fit_uncertainty in the result unit. (Out) | `Double`, `Float` |
| `mixStreamsU` | `m1`, `t1`, `w1`, `m2`, `t2`, `w2`, `pressure` | mix_streams with a standard deviation for each output (SI units). (MixResultU) | `Double`, `Measured` with a standard deviation |
| `coilLoadsU` | `m`, `tIn`, `wIn`, `tOut`, `wOut`, `tCondensate` | coil_loads with a standard deviation for each output (SI units). (CoilLoadsU) | `Double`, `Measured` with a standard deviation |
| `bulk` | `name`, `unit`, `inputs` | Result (Result) | `Double` |
| `bulkWithStatistics` | `name`, `unit`, `inputs`, `stats`, `firstRow`, `values` | Result (Result) | `Double` |

### `calcFromRelHum`

**In plain words:** Gives you the whole moist-air state in one call, when you know the temperature, the relative humidity and the pressure. Use it when you need many properties at once.

### `calcFromTDewPoint`

**In plain words:** Gives you the whole moist-air state in one call, when you know the temperature, the dew point and the pressure. Use it when you need many properties at once.

### `calcFromTWetBulb`

**In plain words:** Gives you the whole moist-air state in one call, when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you need many properties at once.

### `degreeOfSaturation`

**In plain words:** Tells you how full of water the air is, compared with full air at the same temperature and pressure. The answer is 0 for dry air and 1 for full air.

### `dryAirDensity`

**In plain words:** Tells you the mass of 1 m3 of dry air, at a temperature and a pressure. Use it to turn an air flow in volume into a flow in mass.

### `dryAirEnthalpy`

**In plain words:** Tells you the heat content of 1 kg of dry air at a temperature. Use it to size heating or cooling.

### `dryAirVolume`

**In plain words:** Tells you how much space 1 kg of dry air takes, at a temperature and a pressure. Use it to size fans and ducts.

### `humRatioFromEnthalpyAndTDryBulb`

**In plain words:** Tells you the humidity ratio when you know the heat content and the air temperature. Use it to undo a moist-air enthalpy calculation.

### `humRatioFromRelHum`

**In plain words:** Tells you how many kg of water the air holds for each kg of dry air, when you know the temperature, the relative humidity and the pressure. Use it when a sensor gives relative humidity.

### `humRatioFromSpecificHum`

**In plain words:** Changes a specific humidity into a humidity ratio. Use it when your data counts water per kg of moist air.

### `humRatioFromTDewPoint`

**In plain words:** Tells you the humidity ratio of the air when you know its dew point and the pressure. Use it when a dew-point sensor is your source.

### `humRatioFromTWetBulb`

**In plain words:** Tells you the humidity ratio when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

### `humRatioFromVapPres`

**In plain words:** Tells you how many kg of water the air holds for each kg of dry air, when you know the vapour pressure. Use it to move from a pressure view to a mass view.

### `moistAirDensity`

**In plain words:** Tells you the mass of 1 m3 of moist air, water included. Use it to turn an air flow in volume into a flow in mass.

### `moistAirEnthalpy`

**In plain words:** Tells you the heat content of moist air, for each kg of dry air in it. Use it to size heating, cooling and drying.

### `moistAirVolume`

**In plain words:** Tells you how much space moist air takes, for each kg of dry air in it. Use it to size fans and ducts.

### `relHumFromHumRatio`

**In plain words:** Tells you the relative humidity when you know how much water the air holds by mass. Use it to show a humidity that people know.

### `relHumFromTDewPoint`

**In plain words:** Tells you the relative humidity when you know the air temperature and the dew point. Use it to turn a dew-point reading into a humidity that people know.

### `relHumFromTWetBulb`

**In plain words:** Tells you the relative humidity when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it with a wet-bulb thermometer.

### `relHumFromVapPres`

**In plain words:** Tells you how full of water the air is, as a fraction, when you know the vapour pressure. Use it to show a humidity that people know.

### `satAirEnthalpy`

**In plain words:** Tells you the heat content of air that is full of water, at a given temperature and pressure. Use it for cooling-coil and drying work.

### `satHumRatio`

**In plain words:** Tells you the most water that air can carry, in kg per kg of dry air, at a given temperature and pressure. Use it to know when air is full.

### `satVapPres`

**In plain words:** Tells you the most water vapour that air can hold at a given temperature, written as a pressure. Use it as the base of most humidity work.

### `seaLevelPressure`

**In plain words:** Tells you what the pressure would be at sea level, when you know the pressure at your height. Use it to compare readings from places at different heights.

### `specificHumFromHumRatio`

**In plain words:** Changes a humidity ratio into a specific humidity. The first counts water per kg of dry air. The second counts water per kg of moist air.

### `standardAtmPressure`

**In plain words:** Tells you the air pressure of a standard atmosphere at a height above sea level. Use it when you have no barometer reading.

### `standardAtmTemperature`

**In plain words:** Tells you the air temperature of a standard atmosphere at a height above sea level. Use it as a default when you have no measured temperature.

### `stationPressure`

**In plain words:** Tells you the pressure that a barometer shows at your height, when you know the sea-level pressure of a weather report. It is the reverse of `sea_level_pressure`.

### `tCelsiusFromTKelvin`

**In plain words:** Changes a temperature from kelvin to degrees Celsius. Use it to show an absolute temperature in a common scale.

### `tDewPointFromHumRatio`

**In plain words:** Tells you the dew point when you know how much water the air holds by mass. Use it when your data is a humidity ratio.

### `tDewPointFromRelHum`

**In plain words:** Tells you the temperature at which the air starts to drop water, when you know the temperature and the relative humidity. Use it to check if a wall or a pipe will get wet.

### `tDewPointFromTWetBulb`

**In plain words:** Tells you the dew point when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

### `tDewPointFromVapPres`

**In plain words:** Tells you the dew point when you know the vapour pressure. Use it when your data is a pressure of water vapour.

### `tDryBulbFromEnthalpyAndHumRatio`

**In plain words:** Tells you the air temperature when you know the heat content and the humidity ratio. Use it to undo a moist-air enthalpy calculation.

### `tDryBulbFromMoistAirVolumeAndHumRatio`

**In plain words:** Tells you the air temperature when you know the volume of the air and the humidity ratio. Use it to undo a moist-air volume calculation.

### `tFahrenheitFromTRankine`

**In plain words:** Changes a temperature from degrees Rankine to degrees Fahrenheit. Use it to show an absolute IP temperature in a common scale.

### `tKelvinFromTCelsius`

**In plain words:** Changes a temperature from degrees Celsius to kelvin. Use it when a formula needs absolute temperature.

### `tRankineFromTFahrenheit`

**In plain words:** Changes a temperature from degrees Fahrenheit to degrees Rankine. Use it for work in inch-pound (IP) units.

### `tWetBulbFromHumRatio`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know how much water the air holds by mass. Use it when your data is a humidity ratio.

### `tWetBulbFromRelHum`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know the temperature, the relative humidity and the pressure. Use it for cooling and heat-stress work.

### `tWetBulbFromTDewPoint`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know the dew point. Use it when a dew-point sensor is your source.

### `vapPresFromHumRatio`

**In plain words:** Tells you the vapour pressure of the air when you know the humidity ratio and the air pressure. Use it to move from a mass view to a pressure view of the water.

### `vapPresFromRelHum`

**In plain words:** Tells you how much water vapour the air holds, as a pressure, when you know the temperature and the relative humidity. Use it when a sensor gives relative humidity.

### `vapPresFromTDewPoint`

**In plain words:** Tells you how much water vapour the air holds when you know its dew point. Use it when a dew-point sensor is your source.

### `vaporPressureDeficit`

**In plain words:** Tells you how much more water vapour the air could still take. Use it for plants, drying and other work where dryness of the air matters.

<!-- functions:end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-psychro/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-psychro/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
