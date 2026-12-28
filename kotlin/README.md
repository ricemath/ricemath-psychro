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
XX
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
<!-- functions:end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-psychro/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-psychro/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
