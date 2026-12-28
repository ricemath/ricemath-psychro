# psychro, for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-psychro/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-psychro/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-psychro/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-psychro/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-psychro/blob/main/docs/c-api.md) | [Ada](https://github.com/ricemath/ricemath-psychro/blob/main/docs/ada.md) | [Excel](https://github.com/ricemath/ricemath-psychro/blob/main/docs/excel.md) | [R](https://github.com/ricemath/ricemath-psychro/blob/main/r/README.md) | [COBOL](https://github.com/ricemath/ricemath-psychro/blob/main/cobol/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-psychro/blob/main/csharp/README.md) | [Perl](https://github.com/ricemath/ricemath-psychro/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-psychro/blob/main/java/README.md) | [Fortran](https://github.com/ricemath/ricemath-psychro/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-psychro/blob/main/docs/matlab.md) | [Kotlin](https://github.com/ricemath/ricemath-psychro/blob/main/kotlin/README.md) | [PHP](https://github.com/ricemath/ricemath-psychro/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-psychro/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-psychro/blob/main/vb/README.md)

## In plain words

Air always holds some water. This library does the sums about air and the water in it. These sums have the name psychrometrics. You give a few facts, such as the air temperature and the relative humidity. You get other facts, such as the dew point. The PHP package `ricemath/psychro` (namespace `RiceMath\Psychro`) calls the C library of this project with the FFI extension of PHP. It gives you the functions of the library as static methods.

The package needs PHP 8.2 or later and `ext-ffi`. It has no other package. It runs on PHP 8.2 to 8.5.

## Install

The package is not on a package index: you build it yourself. Copy the folder `php/` of the repository to your project, build the C library with cargo, and use a Composer path repository.

```text
cargo build --release -p ricemath-psychro-capi
mkdir -p php/lib
cp target/release/libricemath_psychro_capi.so php/lib/
```

In the `composer.json` of your project:

```text
{
  "repositories": [{ "type": "path", "url": "php" }],
  "require": { "ricemath/psychro": "*@dev" }
}
```

Without Composer, write `require 'php/src/autoload.php';` in your program.

The package looks for the C library in this order: the environment variable `RICEMATH_PSYCHRO_LIB` (the full path of the file), the folder `php/lib/`, then the search of the system. When it finds no library, it throws `PsychroException` and the message names each place that it tried.

### Switch on the FFI extension

PHP switches the FFI extension on for the command line, but not for a web server. The setting `ffi.enable` has three values: `true`, `false` and `preload`. The default is `preload`: FFI works only in a script that PHP loads once at start, and not in a request. For a web server (PHP-FPM or Apache) you have two ways:

1. Set `ffi.enable=1` in `php.ini` for the pool. This is the simple way. Use it only when you trust all the PHP code on the server.
2. Keep `ffi.enable=preload` and set `opcache.preload` to a script of yours that loads the package. A preload script makes the declarations one time at server start.

For a program on the command line, run `php -d ffi.enable=1 program.php`.

## Example

The example runs from the root of the repository.

```php
<?php

declare(strict_types=1);

require 'php/src/autoload.php';

use RiceMath\Psychro\Psychro;

$kelvin = Psychro::tKelvinFromTCelsiusSi(25.0);
printf("%.2f K\n", $kelvin);
$air = Psychro::calcFromRelHumSi(25.0, 0.5, 101325.0);
printf("%.2f degC wet bulb\n", $air->tWetBulb);
```

Output:

```text
298.15 K
17.89 degC wet bulb
```

A function that gives one value returns a `float` (or an `int`). A function that gives many values returns a readonly object, for example `calcFromRelHumSi` gives a `CalcFromRelHumSiResult`. Read a value with its name, such as `$air->tWetBulb`. A method with the ending `F32` does the sum in `float` and gives `float` values: the C library rounds each result to 32 bits. Write `25.0` and not `25` when you want a `float`; PHP with strict types accepts an `int` for a `float` argument.

## How to read an error

When the C library rejects an input, the method throws `PsychroException`. The program does not stop by itself: catch the exception. It has these fields:

- `kind`: an `ErrorKind` (`OutOfRange`, `InconsistentInputs`, `NoConvergence`, `NonFinite`, `NullPointer`, `BadStdDev`, `BadCorrelation`, `Unavailable`, `ExcessiveCount`, `BadStructSize`, `StatsMismatch`, `Unknown`, `LibraryNotFound` or `BadArgument`),
- `statusCode`: the status code of the C library (0 when the error did not come from the C library),
- `inputIndex`: the place of the input that caused the error (0 is the first input; -1 when no input is named),
- `function`: the name of the C function.

```php
<?php

declare(strict_types=1);

require 'php/src/autoload.php';

use RiceMath\Psychro\Psychro;
use RiceMath\Psychro\PsychroException;

try {
    Psychro::humRatioFromRelHumSi(20.0, 2.0, 101325.0);
} catch (PsychroException $e) {
    echo $e->getMessage(), "\n";
}
```

The message is `rm_psychro_hum_ratio_from_rel_hum_si: out_of_range (code 513, input 1)`. The relative humidity must be from 0 to 1, so 2.0 is out of range. The input number counts from 0.

## How to read a result with a standard deviation

A method with the ending `U` takes `Measured` inputs, for example `new Measured(20.0, 0.5)` for a value and its standard deviation. It gives a `MeasuredOut` with `value`, `stdDev`, `note` and `noteText`. The note is 0 for a normal result. A note that is not 0 is a warning, not an error: for example an input is near the end of the range of the formula, or the library cannot give the output (then the value is NaN). `noteText` says it in words. A method with the ending `Propagate` takes lists: `values`, `stdDevs` and, when the inputs are not independent, a square matrix `corr`. It gives a `PropagateResult` with `outputs` (a list of `MeasuredOut`), `names` and `gradient` (one list of derivatives for each output). The comfort and process methods with the ending `U` take `Measured` inputs and a `fitUncertainty` in the unit of the result.

## Calls for a whole column

A method with the ending `Batch` calculates one function for many rows. Each input is a list of numbers of the same length. The method gives a `BatchResult`: `values` (the list of results; `outputs` has one list for each output name), and `status` (one code for each row: 0 is success; a failed row holds NaN and the code of the error). A method with the ending `BatchStats` also gives `summary`: `count`, `failed`, `mean`, `stdDev`, `min`, `minRow`, `max` and `maxRow`. The argument `firstRow` is the number of the first row for `minRow` and `maxRow`.

## Functions

Each name below is a static method of `RiceMath\Psychro\Psychro` (the plain functions, the calls for a column and `airStateSi`), `PsychroUncertain` (the forms with a standard deviation), `Comfort` or `ComfortUncertain`. A name that has `Si` uses SI units (degC, Pa, kg/kg, J/kg, m3/kg). A name that has `Ip` uses IP units (degF, psi, lb/lb, Btu/lb, ft3/lb). The column `PHP methods` lists each method of the line: the `float` form (`F32`), the form with a standard deviation (`U`), the form with lists (`Propagate`) and the calls for a column (`Batch`, `BatchStats`). The C functions that this package does not offer are in the file `php/not-in-this-package.tsv`, each with its reason.

<!-- functions:begin (written by tools/gen_php.py) -->

| Function | Inputs, with units | Result, with unit | PHP methods |
|---|---|---|---|
| `calcFromRelHumSi` | `tDryBulb` (degC), `relHum` (1), `pressure` (Pa) | `humRatio` (kg/kg); `tWetBulb` (degC); `tDewPoint` (degC); `vapPres` (Pa); `moistAirEnthalpy` (J/kg); `moistAirVolume` (m3/kg); `degreeOfSaturation` (1) | `calcFromRelHumSi`, `calcFromRelHumSiF32`, `calcFromRelHumSiU`, `calcFromRelHumSiPropagate`, `calcFromRelHumSiF32U`, `calcFromRelHumSiF32Propagate` |
| `calcFromRelHumIp` | `tDryBulb` (degF), `relHum` (1), `pressure` (psi) | `humRatio` (lb/lb); `tWetBulb` (degF); `tDewPoint` (degF); `vapPres` (psi); `moistAirEnthalpy` (Btu/lb); `moistAirVolume` (ft3/lb); `degreeOfSaturation` (1) | `calcFromRelHumIp`, `calcFromRelHumIpF32`, `calcFromRelHumIpU`, `calcFromRelHumIpPropagate`, `calcFromRelHumIpF32U`, `calcFromRelHumIpF32Propagate` |
| `calcFromTDewPointSi` | `tDryBulb` (degC), `tDewPoint` (degC), `pressure` (Pa) | `humRatio` (kg/kg); `tWetBulb` (degC); `relHum` (1); `vapPres` (Pa); `moistAirEnthalpy` (J/kg); `moistAirVolume` (m3/kg); `degreeOfSaturation` (1) | `calcFromTDewPointSi`, `calcFromTDewPointSiF32`, `calcFromTDewPointSiU`, `calcFromTDewPointSiPropagate`, `calcFromTDewPointSiF32U`, `calcFromTDewPointSiF32Propagate` |
| `calcFromTDewPointIp` | `tDryBulb` (degF), `tDewPoint` (degF), `pressure` (psi) | `humRatio` (lb/lb); `tWetBulb` (degF); `relHum` (1); `vapPres` (psi); `moistAirEnthalpy` (Btu/lb); `moistAirVolume` (ft3/lb); `degreeOfSaturation` (1) | `calcFromTDewPointIp`, `calcFromTDewPointIpF32`, `calcFromTDewPointIpU`, `calcFromTDewPointIpPropagate`, `calcFromTDewPointIpF32U`, `calcFromTDewPointIpF32Propagate` |
| `calcFromTWetBulbSi` | `tDryBulb` (degC), `tWetBulb` (degC), `pressure` (Pa) | `humRatio` (kg/kg); `tDewPoint` (degC); `relHum` (1); `vapPres` (Pa); `moistAirEnthalpy` (J/kg); `moistAirVolume` (m3/kg); `degreeOfSaturation` (1) | `calcFromTWetBulbSi`, `calcFromTWetBulbSiF32`, `calcFromTWetBulbSiU`, `calcFromTWetBulbSiPropagate`, `calcFromTWetBulbSiF32U`, `calcFromTWetBulbSiF32Propagate` |
| `calcFromTWetBulbIp` | `tDryBulb` (degF), `tWetBulb` (degF), `pressure` (psi) | `humRatio` (lb/lb); `tDewPoint` (degF); `relHum` (1); `vapPres` (psi); `moistAirEnthalpy` (Btu/lb); `moistAirVolume` (ft3/lb); `degreeOfSaturation` (1) | `calcFromTWetBulbIp`, `calcFromTWetBulbIpF32`, `calcFromTWetBulbIpU`, `calcFromTWetBulbIpPropagate`, `calcFromTWetBulbIpF32U`, `calcFromTWetBulbIpF32Propagate` |
| `degreeOfSaturationSi` | `tDryBulb` (degC), `humRatio` (kg/kg), `pressure` (Pa) | `degreeOfSaturation` (1) | `degreeOfSaturationSi`, `degreeOfSaturationSiF32`, `degreeOfSaturationSiU`, `degreeOfSaturationSiPropagate`, `degreeOfSaturationSiF32U`, `degreeOfSaturationSiF32Propagate` |
| `degreeOfSaturationIp` | `tDryBulb` (degF), `humRatio` (lb/lb), `pressure` (psi) | `degreeOfSaturation` (1) | `degreeOfSaturationIp`, `degreeOfSaturationIpF32`, `degreeOfSaturationIpU`, `degreeOfSaturationIpPropagate`, `degreeOfSaturationIpF32U`, `degreeOfSaturationIpF32Propagate` |
| `dryAirDensitySi` | `tDryBulb` (degC), `pressure` (Pa) | `dryAirDensity` (kg/m3) | `dryAirDensitySi`, `dryAirDensitySiF32`, `dryAirDensitySiU`, `dryAirDensitySiPropagate`, `dryAirDensitySiF32U`, `dryAirDensitySiF32Propagate` |
| `dryAirDensitySiBatch` | `tDryBulb` (degC) (list), `pressure` (Pa) (list) | `dryAirDensity` (kg/m3) | `dryAirDensitySiBatch`, `dryAirDensitySiF32Batch` |
| `dryAirDensitySiBatchStats` | `tDryBulb` (degC) (list), `pressure` (Pa) (list), `firstRow` (list) | `dryAirDensity` (kg/m3) | `dryAirDensitySiBatchStats` |
| `dryAirDensityIp` | `tDryBulb` (degF), `pressure` (psi) | `dryAirDensity` (lb/ft3) | `dryAirDensityIp`, `dryAirDensityIpF32`, `dryAirDensityIpU`, `dryAirDensityIpPropagate`, `dryAirDensityIpF32U`, `dryAirDensityIpF32Propagate` |
| `dryAirDensityIpBatch` | `tDryBulb` (degF) (list), `pressure` (psi) (list) | `dryAirDensity` (lb/ft3) | `dryAirDensityIpBatch`, `dryAirDensityIpF32Batch` |
| `dryAirDensityIpBatchStats` | `tDryBulb` (degF) (list), `pressure` (psi) (list), `firstRow` (list) | `dryAirDensity` (lb/ft3) | `dryAirDensityIpBatchStats` |
| `dryAirEnthalpySi` | `tDryBulb` (degC) | `dryAirEnthalpy` (J/kg) | `dryAirEnthalpySi`, `dryAirEnthalpySiF32`, `dryAirEnthalpySiU`, `dryAirEnthalpySiPropagate`, `dryAirEnthalpySiF32U`, `dryAirEnthalpySiF32Propagate` |
| `dryAirEnthalpyIp` | `tDryBulb` (degF) | `dryAirEnthalpy` (Btu/lb) | `dryAirEnthalpyIp`, `dryAirEnthalpyIpF32`, `dryAirEnthalpyIpU`, `dryAirEnthalpyIpPropagate`, `dryAirEnthalpyIpF32U`, `dryAirEnthalpyIpF32Propagate` |
| `dryAirVolumeSi` | `tDryBulb` (degC), `pressure` (Pa) | `dryAirVolume` (m3/kg) | `dryAirVolumeSi`, `dryAirVolumeSiF32`, `dryAirVolumeSiU`, `dryAirVolumeSiPropagate`, `dryAirVolumeSiF32U`, `dryAirVolumeSiF32Propagate` |
| `dryAirVolumeIp` | `tDryBulb` (degF), `pressure` (psi) | `dryAirVolume` (ft3/lb) | `dryAirVolumeIp`, `dryAirVolumeIpF32`, `dryAirVolumeIpU`, `dryAirVolumeIpPropagate`, `dryAirVolumeIpF32U`, `dryAirVolumeIpF32Propagate` |
| `humRatioFromEnthalpyAndTDryBulbSi` | `enthalpy` (J/kg), `tDryBulb` (degC) | `humRatio` (kg/kg) | `humRatioFromEnthalpyAndTDryBulbSi`, `humRatioFromEnthalpyAndTDryBulbSiF32`, `humRatioFromEnthalpyAndTDryBulbSiU`, `humRatioFromEnthalpyAndTDryBulbSiPropagate`, `humRatioFromEnthalpyAndTDryBulbSiF32U`, `humRatioFromEnthalpyAndTDryBulbSiF32Propagate` |
| `humRatioFromEnthalpyAndTDryBulbIp` | `enthalpy` (Btu/lb), `tDryBulb` (degF) | `humRatio` (lb/lb) | `humRatioFromEnthalpyAndTDryBulbIp`, `humRatioFromEnthalpyAndTDryBulbIpF32`, `humRatioFromEnthalpyAndTDryBulbIpU`, `humRatioFromEnthalpyAndTDryBulbIpPropagate`, `humRatioFromEnthalpyAndTDryBulbIpF32U`, `humRatioFromEnthalpyAndTDryBulbIpF32Propagate` |
| `humRatioFromRelHumSi` | `tDryBulb` (degC), `relHum` (1), `pressure` (Pa) | `humRatio` (kg/kg) | `humRatioFromRelHumSi`, `humRatioFromRelHumSiF32`, `humRatioFromRelHumSiU`, `humRatioFromRelHumSiPropagate`, `humRatioFromRelHumSiF32U`, `humRatioFromRelHumSiF32Propagate` |
| `humRatioFromRelHumIp` | `tDryBulb` (degF), `relHum` (1), `pressure` (psi) | `humRatio` (lb/lb) | `humRatioFromRelHumIp`, `humRatioFromRelHumIpF32`, `humRatioFromRelHumIpU`, `humRatioFromRelHumIpPropagate`, `humRatioFromRelHumIpF32U`, `humRatioFromRelHumIpF32Propagate` |
| `humRatioFromSpecificHumSi` | `specificHum` (kg/kg) | `humRatio` (kg/kg) | `humRatioFromSpecificHumSi`, `humRatioFromSpecificHumSiF32`, `humRatioFromSpecificHumSiU`, `humRatioFromSpecificHumSiPropagate`, `humRatioFromSpecificHumSiF32U`, `humRatioFromSpecificHumSiF32Propagate` |
| `humRatioFromSpecificHumIp` | `specificHum` (lb/lb) | `humRatio` (lb/lb) | `humRatioFromSpecificHumIp`, `humRatioFromSpecificHumIpF32`, `humRatioFromSpecificHumIpU`, `humRatioFromSpecificHumIpPropagate`, `humRatioFromSpecificHumIpF32U`, `humRatioFromSpecificHumIpF32Propagate` |
| `humRatioFromTDewPointSi` | `tDewPoint` (degC), `pressure` (Pa) | `humRatio` (kg/kg) | `humRatioFromTDewPointSi`, `humRatioFromTDewPointSiF32`, `humRatioFromTDewPointSiU`, `humRatioFromTDewPointSiPropagate`, `humRatioFromTDewPointSiF32U`, `humRatioFromTDewPointSiF32Propagate` |
| `humRatioFromTDewPointIp` | `tDewPoint` (degF), `pressure` (psi) | `humRatio` (lb/lb) | `humRatioFromTDewPointIp`, `humRatioFromTDewPointIpF32`, `humRatioFromTDewPointIpU`, `humRatioFromTDewPointIpPropagate`, `humRatioFromTDewPointIpF32U`, `humRatioFromTDewPointIpF32Propagate` |
| `humRatioFromTWetBulbSi` | `tDryBulb` (degC), `tWetBulb` (degC), `pressure` (Pa) | `humRatio` (kg/kg) | `humRatioFromTWetBulbSi`, `humRatioFromTWetBulbSiF32`, `humRatioFromTWetBulbSiU`, `humRatioFromTWetBulbSiPropagate`, `humRatioFromTWetBulbSiF32U`, `humRatioFromTWetBulbSiF32Propagate` |
| `humRatioFromTWetBulbIp` | `tDryBulb` (degF), `tWetBulb` (degF), `pressure` (psi) | `humRatio` (lb/lb) | `humRatioFromTWetBulbIp`, `humRatioFromTWetBulbIpF32`, `humRatioFromTWetBulbIpU`, `humRatioFromTWetBulbIpPropagate`, `humRatioFromTWetBulbIpF32U`, `humRatioFromTWetBulbIpF32Propagate` |
| `humRatioFromVapPresSi` | `vapPres` (Pa), `pressure` (Pa) | `humRatio` (kg/kg) | `humRatioFromVapPresSi`, `humRatioFromVapPresSiF32`, `humRatioFromVapPresSiU`, `humRatioFromVapPresSiPropagate`, `humRatioFromVapPresSiF32U`, `humRatioFromVapPresSiF32Propagate` |
| `humRatioFromVapPresSiBatch` | `vapPres` (Pa) (list), `pressure` (Pa) (list) | `humRatio` (kg/kg) | `humRatioFromVapPresSiBatch`, `humRatioFromVapPresSiF32Batch` |
| `humRatioFromVapPresSiBatchStats` | `vapPres` (Pa) (list), `pressure` (Pa) (list), `firstRow` (list) | `humRatio` (kg/kg) | `humRatioFromVapPresSiBatchStats` |
| `humRatioFromVapPresIp` | `vapPres` (psi), `pressure` (psi) | `humRatio` (lb/lb) | `humRatioFromVapPresIp`, `humRatioFromVapPresIpF32`, `humRatioFromVapPresIpU`, `humRatioFromVapPresIpPropagate`, `humRatioFromVapPresIpF32U`, `humRatioFromVapPresIpF32Propagate` |
| `humRatioFromVapPresIpBatch` | `vapPres` (psi) (list), `pressure` (psi) (list) | `humRatio` (lb/lb) | `humRatioFromVapPresIpBatch`, `humRatioFromVapPresIpF32Batch` |
| `humRatioFromVapPresIpBatchStats` | `vapPres` (psi) (list), `pressure` (psi) (list), `firstRow` (list) | `humRatio` (lb/lb) | `humRatioFromVapPresIpBatchStats` |
| `moistAirDensitySi` | `tDryBulb` (degC), `humRatio` (kg/kg), `pressure` (Pa) | `moistAirDensity` (kg/m3) | `moistAirDensitySi`, `moistAirDensitySiF32`, `moistAirDensitySiU`, `moistAirDensitySiPropagate`, `moistAirDensitySiF32U`, `moistAirDensitySiF32Propagate` |
| `moistAirDensitySiBatch` | `tDryBulb` (degC) (list), `humRatio` (kg/kg) (list), `pressure` (Pa) (list) | `moistAirDensity` (kg/m3) | `moistAirDensitySiBatch`, `moistAirDensitySiF32Batch` |
| `moistAirDensitySiBatchStats` | `tDryBulb` (degC) (list), `humRatio` (kg/kg) (list), `pressure` (Pa) (list), `firstRow` (list) | `moistAirDensity` (kg/m3) | `moistAirDensitySiBatchStats` |
| `moistAirDensityIp` | `tDryBulb` (degF), `humRatio` (lb/lb), `pressure` (psi) | `moistAirDensity` (lb/ft3) | `moistAirDensityIp`, `moistAirDensityIpF32`, `moistAirDensityIpU`, `moistAirDensityIpPropagate`, `moistAirDensityIpF32U`, `moistAirDensityIpF32Propagate` |
| `moistAirDensityIpBatch` | `tDryBulb` (degF) (list), `humRatio` (lb/lb) (list), `pressure` (psi) (list) | `moistAirDensity` (lb/ft3) | `moistAirDensityIpBatch`, `moistAirDensityIpF32Batch` |
| `moistAirDensityIpBatchStats` | `tDryBulb` (degF) (list), `humRatio` (lb/lb) (list), `pressure` (psi) (list), `firstRow` (list) | `moistAirDensity` (lb/ft3) | `moistAirDensityIpBatchStats` |
| `moistAirEnthalpySi` | `tDryBulb` (degC), `humRatio` (kg/kg) | `moistAirEnthalpy` (J/kg) | `moistAirEnthalpySi`, `moistAirEnthalpySiF32`, `moistAirEnthalpySiU`, `moistAirEnthalpySiPropagate`, `moistAirEnthalpySiF32U`, `moistAirEnthalpySiF32Propagate` |
| `moistAirEnthalpySiBatch` | `tDryBulb` (degC) (list), `humRatio` (kg/kg) (list) | `moistAirEnthalpy` (J/kg) | `moistAirEnthalpySiBatch`, `moistAirEnthalpySiF32Batch` |
| `moistAirEnthalpySiBatchStats` | `tDryBulb` (degC) (list), `humRatio` (kg/kg) (list), `firstRow` (list) | `moistAirEnthalpy` (J/kg) | `moistAirEnthalpySiBatchStats` |
| `moistAirEnthalpyIp` | `tDryBulb` (degF), `humRatio` (lb/lb) | `moistAirEnthalpy` (Btu/lb) | `moistAirEnthalpyIp`, `moistAirEnthalpyIpF32`, `moistAirEnthalpyIpU`, `moistAirEnthalpyIpPropagate`, `moistAirEnthalpyIpF32U`, `moistAirEnthalpyIpF32Propagate` |
| `moistAirEnthalpyIpBatch` | `tDryBulb` (degF) (list), `humRatio` (lb/lb) (list) | `moistAirEnthalpy` (Btu/lb) | `moistAirEnthalpyIpBatch`, `moistAirEnthalpyIpF32Batch` |
| `moistAirEnthalpyIpBatchStats` | `tDryBulb` (degF) (list), `humRatio` (lb/lb) (list), `firstRow` (list) | `moistAirEnthalpy` (Btu/lb) | `moistAirEnthalpyIpBatchStats` |
| `moistAirVolumeSi` | `tDryBulb` (degC), `humRatio` (kg/kg), `pressure` (Pa) | `moistAirVolume` (m3/kg) | `moistAirVolumeSi`, `moistAirVolumeSiF32`, `moistAirVolumeSiU`, `moistAirVolumeSiPropagate`, `moistAirVolumeSiF32U`, `moistAirVolumeSiF32Propagate` |
| `moistAirVolumeSiBatch` | `tDryBulb` (degC) (list), `humRatio` (kg/kg) (list), `pressure` (Pa) (list) | `moistAirVolume` (m3/kg) | `moistAirVolumeSiBatch`, `moistAirVolumeSiF32Batch` |
| `moistAirVolumeSiBatchStats` | `tDryBulb` (degC) (list), `humRatio` (kg/kg) (list), `pressure` (Pa) (list), `firstRow` (list) | `moistAirVolume` (m3/kg) | `moistAirVolumeSiBatchStats` |
| `moistAirVolumeIp` | `tDryBulb` (degF), `humRatio` (lb/lb), `pressure` (psi) | `moistAirVolume` (ft3/lb) | `moistAirVolumeIp`, `moistAirVolumeIpF32`, `moistAirVolumeIpU`, `moistAirVolumeIpPropagate`, `moistAirVolumeIpF32U`, `moistAirVolumeIpF32Propagate` |
| `moistAirVolumeIpBatch` | `tDryBulb` (degF) (list), `humRatio` (lb/lb) (list), `pressure` (psi) (list) | `moistAirVolume` (ft3/lb) | `moistAirVolumeIpBatch`, `moistAirVolumeIpF32Batch` |
| `moistAirVolumeIpBatchStats` | `tDryBulb` (degF) (list), `humRatio` (lb/lb) (list), `pressure` (psi) (list), `firstRow` (list) | `moistAirVolume` (ft3/lb) | `moistAirVolumeIpBatchStats` |
| `relHumFromHumRatioSi` | `tDryBulb` (degC), `humRatio` (kg/kg), `pressure` (Pa) | `relHum` (1) | `relHumFromHumRatioSi`, `relHumFromHumRatioSiF32`, `relHumFromHumRatioSiU`, `relHumFromHumRatioSiPropagate`, `relHumFromHumRatioSiF32U`, `relHumFromHumRatioSiF32Propagate` |
| `relHumFromHumRatioIp` | `tDryBulb` (degF), `humRatio` (lb/lb), `pressure` (psi) | `relHum` (1) | `relHumFromHumRatioIp`, `relHumFromHumRatioIpF32`, `relHumFromHumRatioIpU`, `relHumFromHumRatioIpPropagate`, `relHumFromHumRatioIpF32U`, `relHumFromHumRatioIpF32Propagate` |
| `relHumFromTDewPointSi` | `tDryBulb` (degC), `tDewPoint` (degC) | `relHum` (1) | `relHumFromTDewPointSi`, `relHumFromTDewPointSiF32`, `relHumFromTDewPointSiU`, `relHumFromTDewPointSiPropagate`, `relHumFromTDewPointSiF32U`, `relHumFromTDewPointSiF32Propagate` |
| `relHumFromTDewPointIp` | `tDryBulb` (degF), `tDewPoint` (degF) | `relHum` (1) | `relHumFromTDewPointIp`, `relHumFromTDewPointIpF32`, `relHumFromTDewPointIpU`, `relHumFromTDewPointIpPropagate`, `relHumFromTDewPointIpF32U`, `relHumFromTDewPointIpF32Propagate` |
| `relHumFromTWetBulbSi` | `tDryBulb` (degC), `tWetBulb` (degC), `pressure` (Pa) | `relHum` (1) | `relHumFromTWetBulbSi`, `relHumFromTWetBulbSiF32`, `relHumFromTWetBulbSiU`, `relHumFromTWetBulbSiPropagate`, `relHumFromTWetBulbSiF32U`, `relHumFromTWetBulbSiF32Propagate` |
| `relHumFromTWetBulbIp` | `tDryBulb` (degF), `tWetBulb` (degF), `pressure` (psi) | `relHum` (1) | `relHumFromTWetBulbIp`, `relHumFromTWetBulbIpF32`, `relHumFromTWetBulbIpU`, `relHumFromTWetBulbIpPropagate`, `relHumFromTWetBulbIpF32U`, `relHumFromTWetBulbIpF32Propagate` |
| `relHumFromVapPresSi` | `tDryBulb` (degC), `vapPres` (Pa) | `relHum` (1) | `relHumFromVapPresSi`, `relHumFromVapPresSiF32`, `relHumFromVapPresSiU`, `relHumFromVapPresSiPropagate`, `relHumFromVapPresSiF32U`, `relHumFromVapPresSiF32Propagate` |
| `relHumFromVapPresIp` | `tDryBulb` (degF), `vapPres` (psi) | `relHum` (1) | `relHumFromVapPresIp`, `relHumFromVapPresIpF32`, `relHumFromVapPresIpU`, `relHumFromVapPresIpPropagate`, `relHumFromVapPresIpF32U`, `relHumFromVapPresIpF32Propagate` |
| `satAirEnthalpySi` | `tDryBulb` (degC), `pressure` (Pa) | `satAirEnthalpy` (J/kg) | `satAirEnthalpySi`, `satAirEnthalpySiF32`, `satAirEnthalpySiU`, `satAirEnthalpySiPropagate`, `satAirEnthalpySiF32U`, `satAirEnthalpySiF32Propagate` |
| `satAirEnthalpyIp` | `tDryBulb` (degF), `pressure` (psi) | `satAirEnthalpy` (Btu/lb) | `satAirEnthalpyIp`, `satAirEnthalpyIpF32`, `satAirEnthalpyIpU`, `satAirEnthalpyIpPropagate`, `satAirEnthalpyIpF32U`, `satAirEnthalpyIpF32Propagate` |
| `satHumRatioSi` | `tDryBulb` (degC), `pressure` (Pa) | `satHumRatio` (kg/kg) | `satHumRatioSi`, `satHumRatioSiF32`, `satHumRatioSiU`, `satHumRatioSiPropagate`, `satHumRatioSiF32U`, `satHumRatioSiF32Propagate` |
| `satHumRatioIp` | `tDryBulb` (degF), `pressure` (psi) | `satHumRatio` (lb/lb) | `satHumRatioIp`, `satHumRatioIpF32`, `satHumRatioIpU`, `satHumRatioIpPropagate`, `satHumRatioIpF32U`, `satHumRatioIpF32Propagate` |
| `satVapPresSi` | `tDryBulb` (degC) | `satVapPres` (Pa) | `satVapPresSi`, `satVapPresSiF32`, `satVapPresSiU`, `satVapPresSiPropagate`, `satVapPresSiF32U`, `satVapPresSiF32Propagate` |
| `satVapPresIp` | `tDryBulb` (degF) | `satVapPres` (psi) | `satVapPresIp`, `satVapPresIpF32`, `satVapPresIpU`, `satVapPresIpPropagate`, `satVapPresIpF32U`, `satVapPresIpF32Propagate` |
| `seaLevelPressureSi` | `stationPressure` (Pa), `altitude` (m), `tDryBulb` (degC) | `seaLevelPressure` (Pa) | `seaLevelPressureSi`, `seaLevelPressureSiF32`, `seaLevelPressureSiU`, `seaLevelPressureSiPropagate`, `seaLevelPressureSiF32U`, `seaLevelPressureSiF32Propagate` |
| `seaLevelPressureIp` | `stationPressure` (psi), `altitude` (ft), `tDryBulb` (degF) | `seaLevelPressure` (psi) | `seaLevelPressureIp`, `seaLevelPressureIpF32`, `seaLevelPressureIpU`, `seaLevelPressureIpPropagate`, `seaLevelPressureIpF32U`, `seaLevelPressureIpF32Propagate` |
| `specificHumFromHumRatioSi` | `humRatio` (kg/kg) | `specificHum` (kg/kg) | `specificHumFromHumRatioSi`, `specificHumFromHumRatioSiF32`, `specificHumFromHumRatioSiU`, `specificHumFromHumRatioSiPropagate`, `specificHumFromHumRatioSiF32U`, `specificHumFromHumRatioSiF32Propagate` |
| `specificHumFromHumRatioIp` | `humRatio` (lb/lb) | `specificHum` (lb/lb) | `specificHumFromHumRatioIp`, `specificHumFromHumRatioIpF32`, `specificHumFromHumRatioIpU`, `specificHumFromHumRatioIpPropagate`, `specificHumFromHumRatioIpF32U`, `specificHumFromHumRatioIpF32Propagate` |
| `standardAtmPressureSi` | `altitude` (m) | `standardAtmPressure` (Pa) | `standardAtmPressureSi`, `standardAtmPressureSiF32`, `standardAtmPressureSiU`, `standardAtmPressureSiPropagate`, `standardAtmPressureSiF32U`, `standardAtmPressureSiF32Propagate` |
| `standardAtmPressureIp` | `altitude` (ft) | `standardAtmPressure` (psi) | `standardAtmPressureIp`, `standardAtmPressureIpF32`, `standardAtmPressureIpU`, `standardAtmPressureIpPropagate`, `standardAtmPressureIpF32U`, `standardAtmPressureIpF32Propagate` |
| `standardAtmTemperatureSi` | `altitude` (m) | `standardAtmTemperature` (degC) | `standardAtmTemperatureSi`, `standardAtmTemperatureSiF32`, `standardAtmTemperatureSiU`, `standardAtmTemperatureSiPropagate`, `standardAtmTemperatureSiF32U`, `standardAtmTemperatureSiF32Propagate` |
| `standardAtmTemperatureIp` | `altitude` (ft) | `standardAtmTemperature` (degF) | `standardAtmTemperatureIp`, `standardAtmTemperatureIpF32`, `standardAtmTemperatureIpU`, `standardAtmTemperatureIpPropagate`, `standardAtmTemperatureIpF32U`, `standardAtmTemperatureIpF32Propagate` |
| `stationPressureSi` | `seaLevelPressure` (Pa), `altitude` (m), `tDryBulb` (degC) | `stationPressure` (Pa) | `stationPressureSi`, `stationPressureSiF32`, `stationPressureSiU`, `stationPressureSiPropagate`, `stationPressureSiF32U`, `stationPressureSiF32Propagate` |
| `stationPressureIp` | `seaLevelPressure` (psi), `altitude` (ft), `tDryBulb` (degF) | `stationPressure` (psi) | `stationPressureIp`, `stationPressureIpF32`, `stationPressureIpU`, `stationPressureIpPropagate`, `stationPressureIpF32U`, `stationPressureIpF32Propagate` |
| `tCelsiusFromTKelvinSi` | `tKelvin` (K) | `tCelsius` (degC) | `tCelsiusFromTKelvinSi`, `tCelsiusFromTKelvinSiF32`, `tCelsiusFromTKelvinSiU`, `tCelsiusFromTKelvinSiPropagate`, `tCelsiusFromTKelvinSiF32U`, `tCelsiusFromTKelvinSiF32Propagate` |
| `tDewPointFromHumRatioSi` | `tDryBulb` (degC), `humRatio` (kg/kg), `pressure` (Pa) | `tDewPoint` (degC) | `tDewPointFromHumRatioSi`, `tDewPointFromHumRatioSiF32`, `tDewPointFromHumRatioSiU`, `tDewPointFromHumRatioSiPropagate`, `tDewPointFromHumRatioSiF32U`, `tDewPointFromHumRatioSiF32Propagate` |
| `tDewPointFromHumRatioIp` | `tDryBulb` (degF), `humRatio` (lb/lb), `pressure` (psi) | `tDewPoint` (degF) | `tDewPointFromHumRatioIp`, `tDewPointFromHumRatioIpF32`, `tDewPointFromHumRatioIpU`, `tDewPointFromHumRatioIpPropagate`, `tDewPointFromHumRatioIpF32U`, `tDewPointFromHumRatioIpF32Propagate` |
| `tDewPointFromRelHumSi` | `tDryBulb` (degC), `relHum` (1) | `tDewPoint` (degC) | `tDewPointFromRelHumSi`, `tDewPointFromRelHumSiF32`, `tDewPointFromRelHumSiU`, `tDewPointFromRelHumSiPropagate`, `tDewPointFromRelHumSiF32U`, `tDewPointFromRelHumSiF32Propagate` |
| `tDewPointFromRelHumIp` | `tDryBulb` (degF), `relHum` (1) | `tDewPoint` (degF) | `tDewPointFromRelHumIp`, `tDewPointFromRelHumIpF32`, `tDewPointFromRelHumIpU`, `tDewPointFromRelHumIpPropagate`, `tDewPointFromRelHumIpF32U`, `tDewPointFromRelHumIpF32Propagate` |
| `tDewPointFromTWetBulbSi` | `tDryBulb` (degC), `tWetBulb` (degC), `pressure` (Pa) | `tDewPoint` (degC) | `tDewPointFromTWetBulbSi`, `tDewPointFromTWetBulbSiF32`, `tDewPointFromTWetBulbSiU`, `tDewPointFromTWetBulbSiPropagate`, `tDewPointFromTWetBulbSiF32U`, `tDewPointFromTWetBulbSiF32Propagate` |
| `tDewPointFromTWetBulbIp` | `tDryBulb` (degF), `tWetBulb` (degF), `pressure` (psi) | `tDewPoint` (degF) | `tDewPointFromTWetBulbIp`, `tDewPointFromTWetBulbIpF32`, `tDewPointFromTWetBulbIpU`, `tDewPointFromTWetBulbIpPropagate`, `tDewPointFromTWetBulbIpF32U`, `tDewPointFromTWetBulbIpF32Propagate` |
| `tDewPointFromVapPresSi` | `tDryBulb` (degC), `vapPres` (Pa) | `tDewPoint` (degC) | `tDewPointFromVapPresSi`, `tDewPointFromVapPresSiF32`, `tDewPointFromVapPresSiU`, `tDewPointFromVapPresSiPropagate`, `tDewPointFromVapPresSiF32U`, `tDewPointFromVapPresSiF32Propagate` |
| `tDewPointFromVapPresIp` | `tDryBulb` (degF), `vapPres` (psi) | `tDewPoint` (degF) | `tDewPointFromVapPresIp`, `tDewPointFromVapPresIpF32`, `tDewPointFromVapPresIpU`, `tDewPointFromVapPresIpPropagate`, `tDewPointFromVapPresIpF32U`, `tDewPointFromVapPresIpF32Propagate` |
| `tDryBulbFromEnthalpyAndHumRatioSi` | `enthalpy` (J/kg), `humRatio` (kg/kg) | `tDryBulb` (degC) | `tDryBulbFromEnthalpyAndHumRatioSi`, `tDryBulbFromEnthalpyAndHumRatioSiF32`, `tDryBulbFromEnthalpyAndHumRatioSiU`, `tDryBulbFromEnthalpyAndHumRatioSiPropagate`, `tDryBulbFromEnthalpyAndHumRatioSiF32U`, `tDryBulbFromEnthalpyAndHumRatioSiF32Propagate` |
| `tDryBulbFromEnthalpyAndHumRatioSiBatch` | `enthalpy` (J/kg) (list), `humRatio` (kg/kg) (list) | `tDryBulb` (degC) | `tDryBulbFromEnthalpyAndHumRatioSiBatch`, `tDryBulbFromEnthalpyAndHumRatioSiF32Batch` |
| `tDryBulbFromEnthalpyAndHumRatioSiBatchStats` | `enthalpy` (J/kg) (list), `humRatio` (kg/kg) (list), `firstRow` (list) | `tDryBulb` (degC) | `tDryBulbFromEnthalpyAndHumRatioSiBatchStats` |
| `tDryBulbFromEnthalpyAndHumRatioIp` | `enthalpy` (Btu/lb), `humRatio` (lb/lb) | `tDryBulb` (degF) | `tDryBulbFromEnthalpyAndHumRatioIp`, `tDryBulbFromEnthalpyAndHumRatioIpF32`, `tDryBulbFromEnthalpyAndHumRatioIpU`, `tDryBulbFromEnthalpyAndHumRatioIpPropagate`, `tDryBulbFromEnthalpyAndHumRatioIpF32U`, `tDryBulbFromEnthalpyAndHumRatioIpF32Propagate` |
| `tDryBulbFromEnthalpyAndHumRatioIpBatch` | `enthalpy` (Btu/lb) (list), `humRatio` (lb/lb) (list) | `tDryBulb` (degF) | `tDryBulbFromEnthalpyAndHumRatioIpBatch`, `tDryBulbFromEnthalpyAndHumRatioIpF32Batch` |
| `tDryBulbFromEnthalpyAndHumRatioIpBatchStats` | `enthalpy` (Btu/lb) (list), `humRatio` (lb/lb) (list), `firstRow` (list) | `tDryBulb` (degF) | `tDryBulbFromEnthalpyAndHumRatioIpBatchStats` |
| `tDryBulbFromMoistAirVolumeAndHumRatioSi` | `volume` (m3/kg), `humRatio` (kg/kg), `pressure` (Pa) | `tDryBulb` (degC) | `tDryBulbFromMoistAirVolumeAndHumRatioSi`, `tDryBulbFromMoistAirVolumeAndHumRatioSiF32`, `tDryBulbFromMoistAirVolumeAndHumRatioSiU`, `tDryBulbFromMoistAirVolumeAndHumRatioSiPropagate`, `tDryBulbFromMoistAirVolumeAndHumRatioSiF32U`, `tDryBulbFromMoistAirVolumeAndHumRatioSiF32Propagate` |
| `tDryBulbFromMoistAirVolumeAndHumRatioIp` | `volume` (ft3/lb), `humRatio` (lb/lb), `pressure` (psi) | `tDryBulb` (degF) | `tDryBulbFromMoistAirVolumeAndHumRatioIp`, `tDryBulbFromMoistAirVolumeAndHumRatioIpF32`, `tDryBulbFromMoistAirVolumeAndHumRatioIpU`, `tDryBulbFromMoistAirVolumeAndHumRatioIpPropagate`, `tDryBulbFromMoistAirVolumeAndHumRatioIpF32U`, `tDryBulbFromMoistAirVolumeAndHumRatioIpF32Propagate` |
| `tFahrenheitFromTRankineIp` | `tRankine` (degR) | `tFahrenheit` (degF) | `tFahrenheitFromTRankineIp`, `tFahrenheitFromTRankineIpF32`, `tFahrenheitFromTRankineIpU`, `tFahrenheitFromTRankineIpPropagate`, `tFahrenheitFromTRankineIpF32U`, `tFahrenheitFromTRankineIpF32Propagate` |
| `tKelvinFromTCelsiusSi` | `tCelsius` (degC) | `tKelvin` (K) | `tKelvinFromTCelsiusSi`, `tKelvinFromTCelsiusSiF32`, `tKelvinFromTCelsiusSiU`, `tKelvinFromTCelsiusSiPropagate`, `tKelvinFromTCelsiusSiF32U`, `tKelvinFromTCelsiusSiF32Propagate` |
| `tRankineFromTFahrenheitIp` | `tFahrenheit` (degF) | `tRankine` (degR) | `tRankineFromTFahrenheitIp`, `tRankineFromTFahrenheitIpF32`, `tRankineFromTFahrenheitIpU`, `tRankineFromTFahrenheitIpPropagate`, `tRankineFromTFahrenheitIpF32U`, `tRankineFromTFahrenheitIpF32Propagate` |
| `tWetBulbFromHumRatioSi` | `tDryBulb` (degC), `humRatio` (kg/kg), `pressure` (Pa) | `tWetBulb` (degC) | `tWetBulbFromHumRatioSi`, `tWetBulbFromHumRatioSiF32`, `tWetBulbFromHumRatioSiU`, `tWetBulbFromHumRatioSiPropagate`, `tWetBulbFromHumRatioSiF32U`, `tWetBulbFromHumRatioSiF32Propagate` |
| `tWetBulbFromHumRatioIp` | `tDryBulb` (degF), `humRatio` (lb/lb), `pressure` (psi) | `tWetBulb` (degF) | `tWetBulbFromHumRatioIp`, `tWetBulbFromHumRatioIpF32`, `tWetBulbFromHumRatioIpU`, `tWetBulbFromHumRatioIpPropagate`, `tWetBulbFromHumRatioIpF32U`, `tWetBulbFromHumRatioIpF32Propagate` |
| `tWetBulbFromRelHumSi` | `tDryBulb` (degC), `relHum` (1), `pressure` (Pa) | `tWetBulb` (degC) | `tWetBulbFromRelHumSi`, `tWetBulbFromRelHumSiF32`, `tWetBulbFromRelHumSiU`, `tWetBulbFromRelHumSiPropagate`, `tWetBulbFromRelHumSiF32U`, `tWetBulbFromRelHumSiF32Propagate` |
| `tWetBulbFromRelHumIp` | `tDryBulb` (degF), `relHum` (1), `pressure` (psi) | `tWetBulb` (degF) | `tWetBulbFromRelHumIp`, `tWetBulbFromRelHumIpF32`, `tWetBulbFromRelHumIpU`, `tWetBulbFromRelHumIpPropagate`, `tWetBulbFromRelHumIpF32U`, `tWetBulbFromRelHumIpF32Propagate` |
| `tWetBulbFromTDewPointSi` | `tDryBulb` (degC), `tDewPoint` (degC), `pressure` (Pa) | `tWetBulb` (degC) | `tWetBulbFromTDewPointSi`, `tWetBulbFromTDewPointSiF32`, `tWetBulbFromTDewPointSiU`, `tWetBulbFromTDewPointSiPropagate`, `tWetBulbFromTDewPointSiF32U`, `tWetBulbFromTDewPointSiF32Propagate` |
| `tWetBulbFromTDewPointIp` | `tDryBulb` (degF), `tDewPoint` (degF), `pressure` (psi) | `tWetBulb` (degF) | `tWetBulbFromTDewPointIp`, `tWetBulbFromTDewPointIpF32`, `tWetBulbFromTDewPointIpU`, `tWetBulbFromTDewPointIpPropagate`, `tWetBulbFromTDewPointIpF32U`, `tWetBulbFromTDewPointIpF32Propagate` |
| `vapPresFromHumRatioSi` | `humRatio` (kg/kg), `pressure` (Pa) | `vapPres` (Pa) | `vapPresFromHumRatioSi`, `vapPresFromHumRatioSiF32`, `vapPresFromHumRatioSiU`, `vapPresFromHumRatioSiPropagate`, `vapPresFromHumRatioSiF32U`, `vapPresFromHumRatioSiF32Propagate` |
| `vapPresFromHumRatioIp` | `humRatio` (lb/lb), `pressure` (psi) | `vapPres` (psi) | `vapPresFromHumRatioIp`, `vapPresFromHumRatioIpF32`, `vapPresFromHumRatioIpU`, `vapPresFromHumRatioIpPropagate`, `vapPresFromHumRatioIpF32U`, `vapPresFromHumRatioIpF32Propagate` |
| `vapPresFromRelHumSi` | `tDryBulb` (degC), `relHum` (1) | `vapPres` (Pa) | `vapPresFromRelHumSi`, `vapPresFromRelHumSiF32`, `vapPresFromRelHumSiU`, `vapPresFromRelHumSiPropagate`, `vapPresFromRelHumSiF32U`, `vapPresFromRelHumSiF32Propagate` |
| `vapPresFromRelHumIp` | `tDryBulb` (degF), `relHum` (1) | `vapPres` (psi) | `vapPresFromRelHumIp`, `vapPresFromRelHumIpF32`, `vapPresFromRelHumIpU`, `vapPresFromRelHumIpPropagate`, `vapPresFromRelHumIpF32U`, `vapPresFromRelHumIpF32Propagate` |
| `vapPresFromTDewPointSi` | `tDewPoint` (degC) | `vapPres` (Pa) | `vapPresFromTDewPointSi`, `vapPresFromTDewPointSiF32`, `vapPresFromTDewPointSiU`, `vapPresFromTDewPointSiPropagate`, `vapPresFromTDewPointSiF32U`, `vapPresFromTDewPointSiF32Propagate` |
| `vapPresFromTDewPointIp` | `tDewPoint` (degF) | `vapPres` (psi) | `vapPresFromTDewPointIp`, `vapPresFromTDewPointIpF32`, `vapPresFromTDewPointIpU`, `vapPresFromTDewPointIpPropagate`, `vapPresFromTDewPointIpF32U`, `vapPresFromTDewPointIpF32Propagate` |
| `vaporPressureDeficitSi` | `tDryBulb` (degC), `humRatio` (kg/kg), `pressure` (Pa) | `vaporPressureDeficit` (Pa) | `vaporPressureDeficitSi`, `vaporPressureDeficitSiF32`, `vaporPressureDeficitSiU`, `vaporPressureDeficitSiPropagate`, `vaporPressureDeficitSiF32U`, `vaporPressureDeficitSiF32Propagate` |
| `vaporPressureDeficitIp` | `tDryBulb` (degF), `humRatio` (lb/lb), `pressure` (psi) | `vaporPressureDeficit` (psi) | `vaporPressureDeficitIp`, `vaporPressureDeficitIpF32`, `vaporPressureDeficitIpU`, `vaporPressureDeficitIpPropagate`, `vaporPressureDeficitIpF32U`, `vaporPressureDeficitIpF32Propagate` |
| `heatIndexF` | `tF`, `relHum` | t_f in degF, rel_hum a fraction; result degF | `heatIndexF`, `heatIndexFF32`, `heatIndexFU`, `heatIndexFUF32` |
| `heatIndexC` | `tC`, `relHum` | t_c in degC, rel_hum a fraction; result degC | `heatIndexC`, `heatIndexCF32`, `heatIndexCU`, `heatIndexCUF32` |
| `heatIndexFOrAir` | `tF`, `relHum` | as heat_index_f; the air temperature outside the fit | `heatIndexFOrAir`, `heatIndexFOrAirF32` |
| `heatIndexCOrAir` | `tC`, `relHum` | as heat_index_c; the air temperature outside the fit | `heatIndexCOrAir`, `heatIndexCOrAirF32` |
| `windChillF` | `tF`, `vMph` | t_f in degF, v_mph in mph; result degF | `windChillF`, `windChillFF32`, `windChillFU`, `windChillFUF32` |
| `windChillC` | `tC`, `vKmh` | t_c in degC, v_kmh in km/h; result degC | `windChillC`, `windChillCF32`, `windChillCU`, `windChillCUF32` |
| `windChillFOrAir` | `tF`, `vMph` | as wind_chill_f; the air temperature outside the range | `windChillFOrAir`, `windChillFOrAirF32` |
| `windChillCOrAir` | `tC`, `vKmh` | as wind_chill_c; the air temperature outside the range | `windChillCOrAir`, `windChillCOrAirF32` |
| `humidex` | `tC`, `dewPointC` | t_c and dew_point_c in degC; result humidex number | `humidex`, `humidexF32`, `humidexU`, `humidexUF32` |
| `humidexFromRh` | `tC`, `relHum` | t_c in degC, rel_hum a fraction; result humidex number | `humidexFromRh`, `humidexFromRhF32`, `humidexFromRhU`, `humidexFromRhUF32` |
| `heatIndexInFittedRange` | `tF`, `relHum` | 1 inside the fitted range (t_f degF), else 0; NaN gives 0 | `heatIndexInFittedRange`, `heatIndexInFittedRangeF32` |
| `humidexBand` | `h` | Humidex band code 0 to 4 | `humidexBand`, `humidexBandF32` |
| `mixStreamsSi` | `m1`, `t1`, `w1`, `m2`, `t2`, `w2`, `pressure` | `dryAirFlow`; `tDryBulb`; `humRatio`; `enthalpy`; `relHum`; `fog` | `mixStreamsSi`, `mixStreamsSiU` |
| `mixFractionForTemperatureSi` | `t1`, `w1`, `t2`, `w2`, `tTarget`, `pressure` | Fraction of stream 1 for a target temperature | `mixFractionForTemperatureSi` |
| `mixFractionForHumiditySi` | `w1`, `w2`, `wTarget` | Fraction of stream 1 for a target humidity ratio | `mixFractionForHumiditySi` |
| `sensibleHeatSi` | `m`, `tIn`, `tOut`, `w`, `pressure` | Sensible heat of a stream with no condensate | `sensibleHeatSi` |
| `coilLoadsSi` | `m`, `tIn`, `wIn`, `tOut`, `wOut`, `tCondensate` | `condensateFlow`; `total`; `sensible`; `latent`; `sensibleHeatRatio` | `coilLoadsSi`, `coilLoadsSiU` |
| `humidifySteamSi` | `m`, `tIn`, `wIn`, `steamFlow`, `steamEnthalpy`, `pressure` | `tDryBulb`; `humRatio`; `enthalpy`; `relHum` | `humidifySteamSi` |
| `humidifyAdiabaticSi` | `tIn`, `wIn`, `effectiveness`, `pressure` | `tDryBulb`; `humRatio`; `enthalpy`; `relHum` | `humidifyAdiabaticSi` |
| `coilBypassSi` | `tIn`, `wIn`, `tApparatusDewPoint`, `bypassFactor`, `pressure` | `tDryBulb`; `humRatio`; `enthalpy`; `relHum` | `coilBypassSi` |
| `bypassFactorOfSi` | `hIn`, `hOut`, `hAdp` | Bypass factor from enthalpies | `bypassFactorOfSi` |
| `dryAirMassFlowSi` | `volumeFlow`, `t`, `w`, `pressure` | Dry-air mass flow from a volume flow | `dryAirMassFlowSi` |
| `mixStreamsIp` | `m1`, `t1`, `w1`, `m2`, `t2`, `w2`, `pressure` | `dryAirFlow`; `tDryBulb`; `humRatio`; `enthalpy`; `relHum`; `fog` | `mixStreamsIp` |
| `mixFractionForTemperatureIp` | `t1`, `w1`, `t2`, `w2`, `tTarget`, `pressure` | Fraction of stream 1 for a target temperature | `mixFractionForTemperatureIp` |
| `mixFractionForHumidityIp` | `w1`, `w2`, `wTarget` | Fraction of stream 1 for a target humidity ratio | `mixFractionForHumidityIp` |
| `sensibleHeatIp` | `m`, `tIn`, `tOut`, `w`, `pressure` | Sensible heat of a stream with no condensate | `sensibleHeatIp` |
| `coilLoadsIp` | `m`, `tIn`, `wIn`, `tOut`, `wOut`, `tCondensate` | `condensateFlow`; `total`; `sensible`; `latent`; `sensibleHeatRatio` | `coilLoadsIp` |
| `humidifySteamIp` | `m`, `tIn`, `wIn`, `steamFlow`, `steamEnthalpy`, `pressure` | `tDryBulb`; `humRatio`; `enthalpy`; `relHum` | `humidifySteamIp` |
| `humidifyAdiabaticIp` | `tIn`, `wIn`, `effectiveness`, `pressure` | `tDryBulb`; `humRatio`; `enthalpy`; `relHum` | `humidifyAdiabaticIp` |
| `coilBypassIp` | `tIn`, `wIn`, `tApparatusDewPoint`, `bypassFactor`, `pressure` | `tDryBulb`; `humRatio`; `enthalpy`; `relHum` | `coilBypassIp` |
| `bypassFactorOfIp` | `hIn`, `hOut`, `hAdp` | Bypass factor from enthalpies | `bypassFactorOfIp` |
| `dryAirMassFlowIp` | `volumeFlow`, `t`, `w`, `pressure` | Dry-air mass flow from a volume flow | `dryAirMassFlowIp` |
| `airStateSi` | `tDryBulb`, `kind`, `second`, `pressure` | `tDryBulb`; `pressure`; `relHum`; `humRatio`; `specificHum`; `tWetBulb`; `tDewPoint`; `vapPres`; `vaporPressureDeficit`; `enthalpy`; `volume`; `density`; `degreeOfSaturation` | `airStateSi` |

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

No release yet. The package is not on a package index.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-psychro/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-psychro/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
