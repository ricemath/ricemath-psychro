# psychro, for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-psychro/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-psychro/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-psychro/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-psychro/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-psychro/blob/main/docs/c-api.md) | [Ada](https://github.com/ricemath/ricemath-psychro/blob/main/docs/ada.md) | [Excel](https://github.com/ricemath/ricemath-psychro/blob/main/docs/excel.md) | [R](https://github.com/ricemath/ricemath-psychro/blob/main/r/README.md) | [COBOL](https://github.com/ricemath/ricemath-psychro/blob/main/cobol/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-psychro/blob/main/csharp/README.md) | [Perl](https://github.com/ricemath/ricemath-psychro/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-psychro/blob/main/java/README.md) | [Fortran](https://github.com/ricemath/ricemath-psychro/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-psychro/blob/main/docs/matlab.md) | [Kotlin](https://github.com/ricemath/ricemath-psychro/blob/main/kotlin/README.md) | [PHP](https://github.com/ricemath/ricemath-psychro/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-psychro/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-psychro/blob/main/vb/README.md)

## In plain words

Air always holds some water. This library does the sums about air and the water in it. These sums have the name psychrometrics. You give a few facts, such as the air temperature and the relative humidity. You get other facts, such as the dew point. The Swift package `RiceMathPsychro` gives you the functions of the library as Swift functions with named arguments. It calls the same C library that the other languages use, so the answers are the same. Swift does no sum by itself.

The package is for Swift 6 on Linux. The parts for iPhone and Mac are not in this release.

## Install

Build the C library with cargo. Then use the `swift/` folder of the repository as a path dependency. You need `cargo` and a Swift 6 tool chain.

```text
cargo build --release -p ricemath-psychro-capi
```

In the `Package.swift` of your program, add the dependency and the product:

```text
dependencies: [.package(path: "../ricemath-psychro/swift")],
targets: [.executableTarget(name: "MyProgram", dependencies: [
    .product(name: "RiceMathPsychro", package: "swift")])]
```

The package finds the C library by its name `ricemath_psychro_capi`. Tell the linker where the library is, and where the program can find it when it runs. For example, from the folder of your program:

```text
swift run -Xlinker -L../ricemath-psychro/target/release -Xlinker -rpath -Xlinker ../ricemath-psychro/target/release
```

The package is not on a package index: you build it yourself.

## Example

```swift
import Foundation
import RiceMathPsychro

do {
    let kelvin = try tKelvinFromTCelsiusSi(tCelsius: 25.0)
    print(String(format: "%.2f K", kelvin))
    let air = try calcFromRelHumSi(tDryBulb: 25.0, relHum: 0.5, pressure: 101_325.0)
    print(String(format: "%.2f degC wet bulb", air.tWetBulb))
} catch {
    print("error: \(error)")
}
```

Output:

```text
298.15 K
17.89 degC wet bulb
```

A function that gives many values returns a struct, for example `calcFromRelHumSi` gives `CalcFromRelHumSiResult`. Read a value with its name, such as `air.tWetBulb`. A function with the same name and `Float` arguments gives a `Float` result. Write `25.0` and not `25`.

## How to read an error

When the C library rejects an input, the function throws `PsychroError`. The program does not stop by itself: catch the error. It has `kind` (an `ErrorKind`), `code`, `function` and `inputIndex`. The input number counts from 0 and is `nil` when no input is named.

```swift
import RiceMathPsychro

do {
    _ = try humRatioFromRelHumSi(tDryBulb: 20.0, relHum: 2.0, pressure: 101_325.0)
} catch let error as PsychroError {
    print(error)
}
```

The text is `outOfRange in hum_ratio_from_rel_hum_si: input number 1`. The relative humidity must be from 0 to 1, so 2.0 is out of range. The kinds are `outOfRange`, `inconsistentInputs`, `noConvergence`, `nonFinite`, `nullPointer`, `badStdDev`, `badCorrelation`, `unavailable`, `tooManyRows`, `badStatsSize` and `badOptions`. The kind `invalidArgument` means that the Swift package refused the arguments (for example, arrays of different lengths) before it called the C library.

## How to read a result with a standard deviation

A function that takes `Measured` inputs, for example `Measured(20.0, 0.5)` for a value and its standard deviation, gives a result with a standard deviation. Each output is a `MeasuredResult` with `value`, `stdDev` and `note`. Use `MeasuredFloat` and `MeasuredResultFloat` for `Float`. Read the note even when the call succeeds: a note is a warning, not an error. The note is 0 for a normal result, 1 for an input near the end of the range of the formula, and 2 when the library cannot give the output (the value is then NaN). A number above 255 also names the input: the input number plus 1, times 256. `noteText` gives the words of the library for the note.

A function with a name that ends in `Propagate` takes arrays: `value`, `stdDev` and, if the inputs are not independent, `correlation` (one row after the other, as many rows as inputs). It gives `PropagateResult` with `values`, `stdDevs`, `notes` and `gradient` (one row for each output, one column for each input).

## How to read a result for a whole column

A function with a name that ends in `Batch` takes arrays and calculates the same function for each row. It gives `BatchResult` with `values` and `status`. A row that fails has NaN as value and the status code of the plain call; the other rows are good. A function with a name that ends in `BatchStatistics` also gives `BatchStatistics` for the good rows: the summary (count, failed, mean, standard deviation, minimum, maximum and their rows), the count of rows below and at or above each limit that you give in `BatchOptions.limits`, and a histogram (`histogramBins`, `histogramLow`, `histogramHigh`).

## Functions

Each name below is a Swift function of the library `RiceMathPsychro`. A name that ends in `Si` uses SI units (degC, Pa, kg/kg, J/kg, m3/kg). A name that ends in `Ip` uses IP units (degF, psi, lb/lb, Btu/lb, ft3/lb). The `Float` and `Measured` forms share the line of the `Double` form. The `Propagate`, `Batch` and `BatchStatistics` calls have their own lines. The C functions that this package does not offer are in the file `swift/not-in-this-package.tsv`, each with its reason.

<!-- functions:begin (written by tools/gen_swift.py) -->

| Function | Inputs, with units | Result, with unit | Forms |
|---|---|---|---|
| `calcFromRelHumSi` | `tDryBulb` (degC), `relHum` (1), `pressure` (Pa) | `humRatio` (kg/kg), `tWetBulb` (degC), `tDewPoint` (degC), `vapPres` (Pa), `moistAirEnthalpy` (J/kg), `moistAirVolume` (m3/kg), `degreeOfSaturation` (1) | `Double`, `Float`, `Measured` with a standard deviation |
| `calcFromRelHumIp` | `tDryBulb` (degF), `relHum` (1), `pressure` (psi) | `humRatio` (lb/lb), `tWetBulb` (degF), `tDewPoint` (degF), `vapPres` (psi), `moistAirEnthalpy` (Btu/lb), `moistAirVolume` (ft3/lb), `degreeOfSaturation` (1) | `Double`, `Float`, `Measured` with a standard deviation |
| `calcFromTDewPointSi` | `tDryBulb` (degC), `tDewPoint` (degC), `pressure` (Pa) | `humRatio` (kg/kg), `tWetBulb` (degC), `relHum` (1), `vapPres` (Pa), `moistAirEnthalpy` (J/kg), `moistAirVolume` (m3/kg), `degreeOfSaturation` (1) | `Double`, `Float`, `Measured` with a standard deviation |
| `calcFromTDewPointIp` | `tDryBulb` (degF), `tDewPoint` (degF), `pressure` (psi) | `humRatio` (lb/lb), `tWetBulb` (degF), `relHum` (1), `vapPres` (psi), `moistAirEnthalpy` (Btu/lb), `moistAirVolume` (ft3/lb), `degreeOfSaturation` (1) | `Double`, `Float`, `Measured` with a standard deviation |
| `calcFromTWetBulbSi` | `tDryBulb` (degC), `tWetBulb` (degC), `pressure` (Pa) | `humRatio` (kg/kg), `tDewPoint` (degC), `relHum` (1), `vapPres` (Pa), `moistAirEnthalpy` (J/kg), `moistAirVolume` (m3/kg), `degreeOfSaturation` (1) | `Double`, `Float`, `Measured` with a standard deviation |
| `calcFromTWetBulbIp` | `tDryBulb` (degF), `tWetBulb` (degF), `pressure` (psi) | `humRatio` (lb/lb), `tDewPoint` (degF), `relHum` (1), `vapPres` (psi), `moistAirEnthalpy` (Btu/lb), `moistAirVolume` (ft3/lb), `degreeOfSaturation` (1) | `Double`, `Float`, `Measured` with a standard deviation |
| `degreeOfSaturationSi` | `tDryBulb` (degC), `humRatio` (kg/kg), `pressure` (Pa) | `degreeOfSaturation` (1) | `Double`, `Float`, `Measured` with a standard deviation |
| `degreeOfSaturationIp` | `tDryBulb` (degF), `humRatio` (lb/lb), `pressure` (psi) | `degreeOfSaturation` (1) | `Double`, `Float`, `Measured` with a standard deviation |
| `dryAirDensitySi` | `tDryBulb` (degC), `pressure` (Pa) | `dryAirDensity` (kg/m3) | `Double`, `Float`, `Measured` with a standard deviation |
| `dryAirDensitySiBatch` | `tDryBulb`, `pressure` (arrays; units as `dryAirDensitySi`) | `values` and `status` for each row | `Float` arrays and `Double` arrays, a whole column |
| `dryAirDensitySiBatchStatistics` | `tDryBulb`, `pressure` (arrays; units as `dryAirDensitySi`) | `values` and `status` for each row; `statistics` of the good rows | `Double` arrays, a whole column, with statistics |
| `dryAirDensityIp` | `tDryBulb` (degF), `pressure` (psi) | `dryAirDensity` (lb/ft3) | `Double`, `Float`, `Measured` with a standard deviation |
| `dryAirDensityIpBatch` | `tDryBulb`, `pressure` (arrays; units as `dryAirDensityIp`) | `values` and `status` for each row | `Float` arrays and `Double` arrays, a whole column |
| `dryAirDensityIpBatchStatistics` | `tDryBulb`, `pressure` (arrays; units as `dryAirDensityIp`) | `values` and `status` for each row; `statistics` of the good rows | `Double` arrays, a whole column, with statistics |
| `dryAirEnthalpySi` | `tDryBulb` (degC) | `dryAirEnthalpy` (J/kg) | `Double`, `Float`, `Measured` with a standard deviation |
| `dryAirEnthalpyIp` | `tDryBulb` (degF) | `dryAirEnthalpy` (Btu/lb) | `Double`, `Float`, `Measured` with a standard deviation |
| `dryAirVolumeSi` | `tDryBulb` (degC), `pressure` (Pa) | `dryAirVolume` (m3/kg) | `Double`, `Float`, `Measured` with a standard deviation |
| `dryAirVolumeIp` | `tDryBulb` (degF), `pressure` (psi) | `dryAirVolume` (ft3/lb) | `Double`, `Float`, `Measured` with a standard deviation |
| `humRatioFromEnthalpyAndTDryBulbSi` | `enthalpy` (J/kg), `tDryBulb` (degC) | `humRatio` (kg/kg) | `Double`, `Float`, `Measured` with a standard deviation |
| `humRatioFromEnthalpyAndTDryBulbIp` | `enthalpy` (Btu/lb), `tDryBulb` (degF) | `humRatio` (lb/lb) | `Double`, `Float`, `Measured` with a standard deviation |
| `humRatioFromRelHumSi` | `tDryBulb` (degC), `relHum` (1), `pressure` (Pa) | `humRatio` (kg/kg) | `Double`, `Float`, `Measured` with a standard deviation |
| `humRatioFromRelHumIp` | `tDryBulb` (degF), `relHum` (1), `pressure` (psi) | `humRatio` (lb/lb) | `Double`, `Float`, `Measured` with a standard deviation |
| `humRatioFromSpecificHumSi` | `specificHum` (kg/kg) | `humRatio` (kg/kg) | `Double`, `Float`, `Measured` with a standard deviation |
| `humRatioFromSpecificHumIp` | `specificHum` (lb/lb) | `humRatio` (lb/lb) | `Double`, `Float`, `Measured` with a standard deviation |
| `humRatioFromTDewPointSi` | `tDewPoint` (degC), `pressure` (Pa) | `humRatio` (kg/kg) | `Double`, `Float`, `Measured` with a standard deviation |
| `humRatioFromTDewPointIp` | `tDewPoint` (degF), `pressure` (psi) | `humRatio` (lb/lb) | `Double`, `Float`, `Measured` with a standard deviation |
| `humRatioFromTWetBulbSi` | `tDryBulb` (degC), `tWetBulb` (degC), `pressure` (Pa) | `humRatio` (kg/kg) | `Double`, `Float`, `Measured` with a standard deviation |
| `humRatioFromTWetBulbIp` | `tDryBulb` (degF), `tWetBulb` (degF), `pressure` (psi) | `humRatio` (lb/lb) | `Double`, `Float`, `Measured` with a standard deviation |
| `humRatioFromVapPresSi` | `vapPres` (Pa), `pressure` (Pa) | `humRatio` (kg/kg) | `Double`, `Float`, `Measured` with a standard deviation |
| `humRatioFromVapPresSiBatch` | `vapPres`, `pressure` (arrays; units as `humRatioFromVapPresSi`) | `values` and `status` for each row | `Float` arrays and `Double` arrays, a whole column |
| `humRatioFromVapPresSiBatchStatistics` | `vapPres`, `pressure` (arrays; units as `humRatioFromVapPresSi`) | `values` and `status` for each row; `statistics` of the good rows | `Double` arrays, a whole column, with statistics |
| `humRatioFromVapPresIp` | `vapPres` (psi), `pressure` (psi) | `humRatio` (lb/lb) | `Double`, `Float`, `Measured` with a standard deviation |
| `humRatioFromVapPresIpBatch` | `vapPres`, `pressure` (arrays; units as `humRatioFromVapPresIp`) | `values` and `status` for each row | `Float` arrays and `Double` arrays, a whole column |
| `humRatioFromVapPresIpBatchStatistics` | `vapPres`, `pressure` (arrays; units as `humRatioFromVapPresIp`) | `values` and `status` for each row; `statistics` of the good rows | `Double` arrays, a whole column, with statistics |
| `moistAirDensitySi` | `tDryBulb` (degC), `humRatio` (kg/kg), `pressure` (Pa) | `moistAirDensity` (kg/m3) | `Double`, `Float`, `Measured` with a standard deviation |
| `moistAirDensitySiBatch` | `tDryBulb`, `humRatio`, `pressure` (arrays; units as `moistAirDensitySi`) | `values` and `status` for each row | `Float` arrays and `Double` arrays, a whole column |
| `moistAirDensitySiBatchStatistics` | `tDryBulb`, `humRatio`, `pressure` (arrays; units as `moistAirDensitySi`) | `values` and `status` for each row; `statistics` of the good rows | `Double` arrays, a whole column, with statistics |
| `moistAirDensityIp` | `tDryBulb` (degF), `humRatio` (lb/lb), `pressure` (psi) | `moistAirDensity` (lb/ft3) | `Double`, `Float`, `Measured` with a standard deviation |
| `moistAirDensityIpBatch` | `tDryBulb`, `humRatio`, `pressure` (arrays; units as `moistAirDensityIp`) | `values` and `status` for each row | `Float` arrays and `Double` arrays, a whole column |
| `moistAirDensityIpBatchStatistics` | `tDryBulb`, `humRatio`, `pressure` (arrays; units as `moistAirDensityIp`) | `values` and `status` for each row; `statistics` of the good rows | `Double` arrays, a whole column, with statistics |
| `moistAirEnthalpySi` | `tDryBulb` (degC), `humRatio` (kg/kg) | `moistAirEnthalpy` (J/kg) | `Double`, `Float`, `Measured` with a standard deviation |
| `moistAirEnthalpySiBatch` | `tDryBulb`, `humRatio` (arrays; units as `moistAirEnthalpySi`) | `values` and `status` for each row | `Float` arrays and `Double` arrays, a whole column |
| `moistAirEnthalpySiBatchStatistics` | `tDryBulb`, `humRatio` (arrays; units as `moistAirEnthalpySi`) | `values` and `status` for each row; `statistics` of the good rows | `Double` arrays, a whole column, with statistics |
| `moistAirEnthalpyIp` | `tDryBulb` (degF), `humRatio` (lb/lb) | `moistAirEnthalpy` (Btu/lb) | `Double`, `Float`, `Measured` with a standard deviation |
| `moistAirEnthalpyIpBatch` | `tDryBulb`, `humRatio` (arrays; units as `moistAirEnthalpyIp`) | `values` and `status` for each row | `Float` arrays and `Double` arrays, a whole column |
| `moistAirEnthalpyIpBatchStatistics` | `tDryBulb`, `humRatio` (arrays; units as `moistAirEnthalpyIp`) | `values` and `status` for each row; `statistics` of the good rows | `Double` arrays, a whole column, with statistics |
| `moistAirVolumeSi` | `tDryBulb` (degC), `humRatio` (kg/kg), `pressure` (Pa) | `moistAirVolume` (m3/kg) | `Double`, `Float`, `Measured` with a standard deviation |
| `moistAirVolumeSiBatch` | `tDryBulb`, `humRatio`, `pressure` (arrays; units as `moistAirVolumeSi`) | `values` and `status` for each row | `Float` arrays and `Double` arrays, a whole column |
| `moistAirVolumeSiBatchStatistics` | `tDryBulb`, `humRatio`, `pressure` (arrays; units as `moistAirVolumeSi`) | `values` and `status` for each row; `statistics` of the good rows | `Double` arrays, a whole column, with statistics |
| `moistAirVolumeIp` | `tDryBulb` (degF), `humRatio` (lb/lb), `pressure` (psi) | `moistAirVolume` (ft3/lb) | `Double`, `Float`, `Measured` with a standard deviation |
| `moistAirVolumeIpBatch` | `tDryBulb`, `humRatio`, `pressure` (arrays; units as `moistAirVolumeIp`) | `values` and `status` for each row | `Float` arrays and `Double` arrays, a whole column |
| `moistAirVolumeIpBatchStatistics` | `tDryBulb`, `humRatio`, `pressure` (arrays; units as `moistAirVolumeIp`) | `values` and `status` for each row; `statistics` of the good rows | `Double` arrays, a whole column, with statistics |
| `relHumFromHumRatioSi` | `tDryBulb` (degC), `humRatio` (kg/kg), `pressure` (Pa) | `relHum` (1) | `Double`, `Float`, `Measured` with a standard deviation |
| `relHumFromHumRatioIp` | `tDryBulb` (degF), `humRatio` (lb/lb), `pressure` (psi) | `relHum` (1) | `Double`, `Float`, `Measured` with a standard deviation |
| `relHumFromTDewPointSi` | `tDryBulb` (degC), `tDewPoint` (degC) | `relHum` (1) | `Double`, `Float`, `Measured` with a standard deviation |
| `relHumFromTDewPointIp` | `tDryBulb` (degF), `tDewPoint` (degF) | `relHum` (1) | `Double`, `Float`, `Measured` with a standard deviation |
| `relHumFromTWetBulbSi` | `tDryBulb` (degC), `tWetBulb` (degC), `pressure` (Pa) | `relHum` (1) | `Double`, `Float`, `Measured` with a standard deviation |
| `relHumFromTWetBulbIp` | `tDryBulb` (degF), `tWetBulb` (degF), `pressure` (psi) | `relHum` (1) | `Double`, `Float`, `Measured` with a standard deviation |
| `relHumFromVapPresSi` | `tDryBulb` (degC), `vapPres` (Pa) | `relHum` (1) | `Double`, `Float`, `Measured` with a standard deviation |
| `relHumFromVapPresIp` | `tDryBulb` (degF), `vapPres` (psi) | `relHum` (1) | `Double`, `Float`, `Measured` with a standard deviation |
| `satAirEnthalpySi` | `tDryBulb` (degC), `pressure` (Pa) | `satAirEnthalpy` (J/kg) | `Double`, `Float`, `Measured` with a standard deviation |
| `satAirEnthalpyIp` | `tDryBulb` (degF), `pressure` (psi) | `satAirEnthalpy` (Btu/lb) | `Double`, `Float`, `Measured` with a standard deviation |
| `satHumRatioSi` | `tDryBulb` (degC), `pressure` (Pa) | `satHumRatio` (kg/kg) | `Double`, `Float`, `Measured` with a standard deviation |
| `satHumRatioIp` | `tDryBulb` (degF), `pressure` (psi) | `satHumRatio` (lb/lb) | `Double`, `Float`, `Measured` with a standard deviation |
| `satVapPresSi` | `tDryBulb` (degC) | `satVapPres` (Pa) | `Double`, `Float`, `Measured` with a standard deviation |
| `satVapPresIp` | `tDryBulb` (degF) | `satVapPres` (psi) | `Double`, `Float`, `Measured` with a standard deviation |
| `seaLevelPressureSi` | `stationPressure` (Pa), `altitude` (m), `tDryBulb` (degC) | `seaLevelPressure` (Pa) | `Double`, `Float`, `Measured` with a standard deviation |
| `seaLevelPressureIp` | `stationPressure` (psi), `altitude` (ft), `tDryBulb` (degF) | `seaLevelPressure` (psi) | `Double`, `Float`, `Measured` with a standard deviation |
| `specificHumFromHumRatioSi` | `humRatio` (kg/kg) | `specificHum` (kg/kg) | `Double`, `Float`, `Measured` with a standard deviation |
| `specificHumFromHumRatioIp` | `humRatio` (lb/lb) | `specificHum` (lb/lb) | `Double`, `Float`, `Measured` with a standard deviation |
| `standardAtmPressureSi` | `altitude` (m) | `standardAtmPressure` (Pa) | `Double`, `Float`, `Measured` with a standard deviation |
| `standardAtmPressureIp` | `altitude` (ft) | `standardAtmPressure` (psi) | `Double`, `Float`, `Measured` with a standard deviation |
| `standardAtmTemperatureSi` | `altitude` (m) | `standardAtmTemperature` (degC) | `Double`, `Float`, `Measured` with a standard deviation |
| `standardAtmTemperatureIp` | `altitude` (ft) | `standardAtmTemperature` (degF) | `Double`, `Float`, `Measured` with a standard deviation |
| `stationPressureSi` | `seaLevelPressure` (Pa), `altitude` (m), `tDryBulb` (degC) | `stationPressure` (Pa) | `Double`, `Float`, `Measured` with a standard deviation |
| `stationPressureIp` | `seaLevelPressure` (psi), `altitude` (ft), `tDryBulb` (degF) | `stationPressure` (psi) | `Double`, `Float`, `Measured` with a standard deviation |
| `tCelsiusFromTKelvinSi` | `tKelvin` (K) | `tCelsius` (degC) | `Double`, `Float`, `Measured` with a standard deviation |
| `tDewPointFromHumRatioSi` | `tDryBulb` (degC), `humRatio` (kg/kg), `pressure` (Pa) | `tDewPoint` (degC) | `Double`, `Float`, `Measured` with a standard deviation |
| `tDewPointFromHumRatioIp` | `tDryBulb` (degF), `humRatio` (lb/lb), `pressure` (psi) | `tDewPoint` (degF) | `Double`, `Float`, `Measured` with a standard deviation |
| `tDewPointFromRelHumSi` | `tDryBulb` (degC), `relHum` (1) | `tDewPoint` (degC) | `Double`, `Float`, `Measured` with a standard deviation |
| `tDewPointFromRelHumIp` | `tDryBulb` (degF), `relHum` (1) | `tDewPoint` (degF) | `Double`, `Float`, `Measured` with a standard deviation |
| `tDewPointFromTWetBulbSi` | `tDryBulb` (degC), `tWetBulb` (degC), `pressure` (Pa) | `tDewPoint` (degC) | `Double`, `Float`, `Measured` with a standard deviation |
| `tDewPointFromTWetBulbIp` | `tDryBulb` (degF), `tWetBulb` (degF), `pressure` (psi) | `tDewPoint` (degF) | `Double`, `Float`, `Measured` with a standard deviation |
| `tDewPointFromVapPresSi` | `tDryBulb` (degC), `vapPres` (Pa) | `tDewPoint` (degC) | `Double`, `Float`, `Measured` with a standard deviation |
| `tDewPointFromVapPresIp` | `tDryBulb` (degF), `vapPres` (psi) | `tDewPoint` (degF) | `Double`, `Float`, `Measured` with a standard deviation |
| `tDryBulbFromEnthalpyAndHumRatioSi` | `enthalpy` (J/kg), `humRatio` (kg/kg) | `tDryBulb` (degC) | `Double`, `Float`, `Measured` with a standard deviation |
| `tDryBulbFromEnthalpyAndHumRatioSiBatch` | `enthalpy`, `humRatio` (arrays; units as `tDryBulbFromEnthalpyAndHumRatioSi`) | `values` and `status` for each row | `Float` arrays and `Double` arrays, a whole column |
| `tDryBulbFromEnthalpyAndHumRatioSiBatchStatistics` | `enthalpy`, `humRatio` (arrays; units as `tDryBulbFromEnthalpyAndHumRatioSi`) | `values` and `status` for each row; `statistics` of the good rows | `Double` arrays, a whole column, with statistics |
| `tDryBulbFromEnthalpyAndHumRatioIp` | `enthalpy` (Btu/lb), `humRatio` (lb/lb) | `tDryBulb` (degF) | `Double`, `Float`, `Measured` with a standard deviation |
| `tDryBulbFromEnthalpyAndHumRatioIpBatch` | `enthalpy`, `humRatio` (arrays; units as `tDryBulbFromEnthalpyAndHumRatioIp`) | `values` and `status` for each row | `Float` arrays and `Double` arrays, a whole column |
| `tDryBulbFromEnthalpyAndHumRatioIpBatchStatistics` | `enthalpy`, `humRatio` (arrays; units as `tDryBulbFromEnthalpyAndHumRatioIp`) | `values` and `status` for each row; `statistics` of the good rows | `Double` arrays, a whole column, with statistics |
| `tDryBulbFromMoistAirVolumeAndHumRatioSi` | `volume` (m3/kg), `humRatio` (kg/kg), `pressure` (Pa) | `tDryBulb` (degC) | `Double`, `Float`, `Measured` with a standard deviation |
| `tDryBulbFromMoistAirVolumeAndHumRatioIp` | `volume` (ft3/lb), `humRatio` (lb/lb), `pressure` (psi) | `tDryBulb` (degF) | `Double`, `Float`, `Measured` with a standard deviation |
| `tFahrenheitFromTRankineIp` | `tRankine` (degR) | `tFahrenheit` (degF) | `Double`, `Float`, `Measured` with a standard deviation |
| `tKelvinFromTCelsiusSi` | `tCelsius` (degC) | `tKelvin` (K) | `Double`, `Float`, `Measured` with a standard deviation |
| `tRankineFromTFahrenheitIp` | `tFahrenheit` (degF) | `tRankine` (degR) | `Double`, `Float`, `Measured` with a standard deviation |
| `tWetBulbFromHumRatioSi` | `tDryBulb` (degC), `humRatio` (kg/kg), `pressure` (Pa) | `tWetBulb` (degC) | `Double`, `Float`, `Measured` with a standard deviation |
| `tWetBulbFromHumRatioIp` | `tDryBulb` (degF), `humRatio` (lb/lb), `pressure` (psi) | `tWetBulb` (degF) | `Double`, `Float`, `Measured` with a standard deviation |
| `tWetBulbFromRelHumSi` | `tDryBulb` (degC), `relHum` (1), `pressure` (Pa) | `tWetBulb` (degC) | `Double`, `Float`, `Measured` with a standard deviation |
| `tWetBulbFromRelHumIp` | `tDryBulb` (degF), `relHum` (1), `pressure` (psi) | `tWetBulb` (degF) | `Double`, `Float`, `Measured` with a standard deviation |
| `tWetBulbFromTDewPointSi` | `tDryBulb` (degC), `tDewPoint` (degC), `pressure` (Pa) | `tWetBulb` (degC) | `Double`, `Float`, `Measured` with a standard deviation |
| `tWetBulbFromTDewPointIp` | `tDryBulb` (degF), `tDewPoint` (degF), `pressure` (psi) | `tWetBulb` (degF) | `Double`, `Float`, `Measured` with a standard deviation |
| `vapPresFromHumRatioSi` | `humRatio` (kg/kg), `pressure` (Pa) | `vapPres` (Pa) | `Double`, `Float`, `Measured` with a standard deviation |
| `vapPresFromHumRatioIp` | `humRatio` (lb/lb), `pressure` (psi) | `vapPres` (psi) | `Double`, `Float`, `Measured` with a standard deviation |
| `vapPresFromRelHumSi` | `tDryBulb` (degC), `relHum` (1) | `vapPres` (Pa) | `Double`, `Float`, `Measured` with a standard deviation |
| `vapPresFromRelHumIp` | `tDryBulb` (degF), `relHum` (1) | `vapPres` (psi) | `Double`, `Float`, `Measured` with a standard deviation |
| `vapPresFromTDewPointSi` | `tDewPoint` (degC) | `vapPres` (Pa) | `Double`, `Float`, `Measured` with a standard deviation |
| `vapPresFromTDewPointIp` | `tDewPoint` (degF) | `vapPres` (psi) | `Double`, `Float`, `Measured` with a standard deviation |
| `vaporPressureDeficitSi` | `tDryBulb` (degC), `humRatio` (kg/kg), `pressure` (Pa) | `vaporPressureDeficit` (Pa) | `Double`, `Float`, `Measured` with a standard deviation |
| `vaporPressureDeficitIp` | `tDryBulb` (degF), `humRatio` (lb/lb), `pressure` (psi) | `vaporPressureDeficit` (psi) | `Double`, `Float`, `Measured` with a standard deviation |
| `calcFromRelHumSiPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `calcFromRelHumSi`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `calcFromRelHumIpPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `calcFromRelHumIp`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `calcFromTDewPointSiPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `calcFromTDewPointSi`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `calcFromTDewPointIpPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `calcFromTDewPointIp`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `calcFromTWetBulbSiPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `calcFromTWetBulbSi`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `calcFromTWetBulbIpPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `calcFromTWetBulbIp`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `degreeOfSaturationSiPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `degreeOfSaturationSi`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `degreeOfSaturationIpPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `degreeOfSaturationIp`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `dryAirDensitySiPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `dryAirDensitySi`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `dryAirDensityIpPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `dryAirDensityIp`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `dryAirEnthalpySiPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `dryAirEnthalpySi`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `dryAirEnthalpyIpPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `dryAirEnthalpyIp`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `dryAirVolumeSiPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `dryAirVolumeSi`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `dryAirVolumeIpPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `dryAirVolumeIp`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `humRatioFromEnthalpyAndTDryBulbSiPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `humRatioFromEnthalpyAndTDryBulbSi`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `humRatioFromEnthalpyAndTDryBulbIpPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `humRatioFromEnthalpyAndTDryBulbIp`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `humRatioFromRelHumSiPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `humRatioFromRelHumSi`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `humRatioFromRelHumIpPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `humRatioFromRelHumIp`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `humRatioFromSpecificHumSiPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `humRatioFromSpecificHumSi`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `humRatioFromSpecificHumIpPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `humRatioFromSpecificHumIp`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `humRatioFromTDewPointSiPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `humRatioFromTDewPointSi`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `humRatioFromTDewPointIpPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `humRatioFromTDewPointIp`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `humRatioFromTWetBulbSiPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `humRatioFromTWetBulbSi`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `humRatioFromTWetBulbIpPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `humRatioFromTWetBulbIp`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `humRatioFromVapPresSiPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `humRatioFromVapPresSi`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `humRatioFromVapPresIpPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `humRatioFromVapPresIp`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `moistAirDensitySiPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `moistAirDensitySi`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `moistAirDensityIpPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `moistAirDensityIp`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `moistAirEnthalpySiPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `moistAirEnthalpySi`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `moistAirEnthalpyIpPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `moistAirEnthalpyIp`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `moistAirVolumeSiPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `moistAirVolumeSi`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `moistAirVolumeIpPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `moistAirVolumeIp`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `relHumFromHumRatioSiPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `relHumFromHumRatioSi`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `relHumFromHumRatioIpPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `relHumFromHumRatioIp`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `relHumFromTDewPointSiPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `relHumFromTDewPointSi`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `relHumFromTDewPointIpPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `relHumFromTDewPointIp`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `relHumFromTWetBulbSiPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `relHumFromTWetBulbSi`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `relHumFromTWetBulbIpPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `relHumFromTWetBulbIp`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `relHumFromVapPresSiPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `relHumFromVapPresSi`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `relHumFromVapPresIpPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `relHumFromVapPresIp`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `satAirEnthalpySiPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `satAirEnthalpySi`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `satAirEnthalpyIpPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `satAirEnthalpyIp`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `satHumRatioSiPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `satHumRatioSi`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `satHumRatioIpPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `satHumRatioIp`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `satVapPresSiPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `satVapPresSi`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `satVapPresIpPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `satVapPresIp`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `seaLevelPressureSiPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `seaLevelPressureSi`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `seaLevelPressureIpPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `seaLevelPressureIp`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `specificHumFromHumRatioSiPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `specificHumFromHumRatioSi`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `specificHumFromHumRatioIpPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `specificHumFromHumRatioIp`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `standardAtmPressureSiPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `standardAtmPressureSi`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `standardAtmPressureIpPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `standardAtmPressureIp`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `standardAtmTemperatureSiPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `standardAtmTemperatureSi`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `standardAtmTemperatureIpPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `standardAtmTemperatureIp`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `stationPressureSiPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `stationPressureSi`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `stationPressureIpPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `stationPressureIp`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `tCelsiusFromTKelvinSiPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `tCelsiusFromTKelvinSi`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `tDewPointFromHumRatioSiPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `tDewPointFromHumRatioSi`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `tDewPointFromHumRatioIpPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `tDewPointFromHumRatioIp`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `tDewPointFromRelHumSiPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `tDewPointFromRelHumSi`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `tDewPointFromRelHumIpPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `tDewPointFromRelHumIp`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `tDewPointFromTWetBulbSiPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `tDewPointFromTWetBulbSi`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `tDewPointFromTWetBulbIpPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `tDewPointFromTWetBulbIp`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `tDewPointFromVapPresSiPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `tDewPointFromVapPresSi`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `tDewPointFromVapPresIpPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `tDewPointFromVapPresIp`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `tDryBulbFromEnthalpyAndHumRatioSiPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `tDryBulbFromEnthalpyAndHumRatioSi`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `tDryBulbFromEnthalpyAndHumRatioIpPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `tDryBulbFromEnthalpyAndHumRatioIp`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `tDryBulbFromMoistAirVolumeAndHumRatioSiPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `tDryBulbFromMoistAirVolumeAndHumRatioSi`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `tDryBulbFromMoistAirVolumeAndHumRatioIpPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `tDryBulbFromMoistAirVolumeAndHumRatioIp`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `tFahrenheitFromTRankineIpPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `tFahrenheitFromTRankineIp`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `tKelvinFromTCelsiusSiPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `tKelvinFromTCelsiusSi`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `tRankineFromTFahrenheitIpPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `tRankineFromTFahrenheitIp`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `tWetBulbFromHumRatioSiPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `tWetBulbFromHumRatioSi`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `tWetBulbFromHumRatioIpPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `tWetBulbFromHumRatioIp`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `tWetBulbFromRelHumSiPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `tWetBulbFromRelHumSi`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `tWetBulbFromRelHumIpPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `tWetBulbFromRelHumIp`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `tWetBulbFromTDewPointSiPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `tWetBulbFromTDewPointSi`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `tWetBulbFromTDewPointIpPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `tWetBulbFromTDewPointIp`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `vapPresFromHumRatioSiPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `vapPresFromHumRatioSi`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `vapPresFromHumRatioIpPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `vapPresFromHumRatioIp`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `vapPresFromRelHumSiPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `vapPresFromRelHumSi`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `vapPresFromRelHumIpPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `vapPresFromRelHumIp`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `vapPresFromTDewPointSiPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `vapPresFromTDewPointSi`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `vapPresFromTDewPointIpPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `vapPresFromTDewPointIp`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `vaporPressureDeficitSiPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `vaporPressureDeficitSi`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `vaporPressureDeficitIpPropagate` | `value`, `stdDev`, `correlation` (arrays; units as `vaporPressureDeficitIp`) | `values`, `stdDevs`, `notes`, `gradient` | `Float` arrays and `Double` arrays, arrays with standard deviations |
| `heatIndexF` | `tF` (degF), `relHum` | `` (t_f in degF, rel_hum a fraction; result degF) | `Double`, `Float`, `Measured` with a standard deviation |
| `heatIndexC` | `tC` (degC), `relHum` | `` (t_c in degC, rel_hum a fraction; result degC) | `Double`, `Float`, `Measured` with a standard deviation |
| `heatIndexFOrAir` | `tF`, `relHum` | `` (as heat_index_f; the air temperature outside the fit) | `Double`, `Float` |
| `heatIndexCOrAir` | `tC`, `relHum` | `` (as heat_index_c; the air temperature outside the fit) | `Double`, `Float` |
| `windChillF` | `tF` (degF), `vMph` (mph) | `` (t_f in degF, v_mph in mph; result degF) | `Double`, `Float`, `Measured` with a standard deviation |
| `windChillC` | `tC` (degC), `vKmh` (km/h) | `` (t_c in degC, v_kmh in km/h; result degC) | `Double`, `Float`, `Measured` with a standard deviation |
| `windChillFOrAir` | `tF`, `vMph` | `` (as wind_chill_f; the air temperature outside the range) | `Double`, `Float` |
| `windChillCOrAir` | `tC`, `vKmh` | `` (as wind_chill_c; the air temperature outside the range) | `Double`, `Float` |
| `humidex` | `tC`, `dewPointC` (degC) | `` (t_c and dew_point_c in degC; result humidex number) | `Double`, `Float`, `Measured` with a standard deviation |
| `humidexFromRh` | `tC` (degC), `relHum` | `` (t_c in degC, rel_hum a fraction; result humidex number) | `Double`, `Float`, `Measured` with a standard deviation |
| `heatIndexInFittedRange` | `tF`, `relHum` | `` (1 inside the fitted range (t_f degF), else 0; NaN gives 0.) | `Double`, `Float` |
| `humidexBand` | `h` | `` (Humidex band code 0 to 4.) | `Double`, `Float` |
| `mixStreamsSi` | `m1`, `t1`, `w1`, `m2`, `t2`, `w2`, `pressure` | `` (Mix two streams; flows per dry air.) | `Double`, `Measured` with a standard deviation |
| `mixFractionForTemperatureSi` | `t1`, `w1`, `t2`, `w2`, `tTarget`, `pressure` | `` (Fraction of stream 1 for a target temperature.) | `Double` |
| `mixFractionForHumiditySi` | `w1`, `w2`, `wTarget` | `` (Fraction of stream 1 for a target humidity ratio.) | `Double` |
| `sensibleHeatSi` | `m`, `tIn`, `tOut`, `w`, `pressure` | `` (Sensible heat of a stream with no condensate.) | `Double` |
| `coilLoadsSi` | `m`, `tIn`, `wIn`, `tOut`, `wOut`, `tCondensate` | `` (Loads of a cooling and dehumidifying coil.) | `Double`, `Measured` with a standard deviation |
| `humidifySteamSi` | `m`, `tIn`, `wIn`, `steamFlow`, `steamEnthalpy`, `pressure` | `` (Add steam to a stream.) | `Double` |
| `humidifyAdiabaticSi` | `tIn`, `wIn`, `effectiveness`, `pressure` | `` (Spray or pad humidifier.) | `Double` |
| `coilBypassSi` | `tIn`, `wIn`, `tApparatusDewPoint`, `bypassFactor`, `pressure` | `` (Coil with a bypass factor.) | `Double` |
| `bypassFactorOfSi` | `hIn`, `hOut`, `hAdp` | `` (Bypass factor from enthalpies.) | `Double` |
| `dryAirMassFlowSi` | `volumeFlow`, `t`, `w`, `pressure` | `` (Dry-air mass flow from a volume flow.) | `Double` |
| `mixStreamsIp` | `m1`, `t1`, `w1`, `m2`, `t2`, `w2`, `pressure` | `` (Mix two streams; flows per dry air.) | `Double` |
| `mixFractionForTemperatureIp` | `t1`, `w1`, `t2`, `w2`, `tTarget`, `pressure` | `` (Fraction of stream 1 for a target temperature.) | `Double` |
| `mixFractionForHumidityIp` | `w1`, `w2`, `wTarget` | `` (Fraction of stream 1 for a target humidity ratio.) | `Double` |
| `sensibleHeatIp` | `m`, `tIn`, `tOut`, `w`, `pressure` | `` (Sensible heat of a stream with no condensate.) | `Double` |
| `coilLoadsIp` | `m`, `tIn`, `wIn`, `tOut`, `wOut`, `tCondensate` | `` (Loads of a cooling and dehumidifying coil.) | `Double` |
| `humidifySteamIp` | `m`, `tIn`, `wIn`, `steamFlow`, `steamEnthalpy`, `pressure` | `` (Add steam to a stream.) | `Double` |
| `humidifyAdiabaticIp` | `tIn`, `wIn`, `effectiveness`, `pressure` | `` (Spray or pad humidifier.) | `Double` |
| `coilBypassIp` | `tIn`, `wIn`, `tApparatusDewPoint`, `bypassFactor`, `pressure` | `` (Coil with a bypass factor.) | `Double` |
| `bypassFactorOfIp` | `hIn`, `hOut`, `hAdp` | `` (Bypass factor from enthalpies.) | `Double` |
| `dryAirMassFlowIp` | `volumeFlow`, `t`, `w`, `pressure` | `` (Dry-air mass flow from a volume flow.) | `Double` |
| `airStateSi` | `tDryBulb`, `kind`, `second`, `pressure` (Pa) | `` (Whole state of moist air; kind is RM_PSYCHRO_AIR_INPUT_*, second is a fraction) | `Double` |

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
