# psychro, for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-psychro/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-psychro/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-psychro/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-psychro/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-psychro/blob/main/docs/c-api.md) | [Ada](https://github.com/ricemath/ricemath-psychro/blob/main/docs/ada.md) | [Excel](https://github.com/ricemath/ricemath-psychro/blob/main/docs/excel.md) | [R](https://github.com/ricemath/ricemath-psychro/blob/main/r/README.md) | [COBOL](https://github.com/ricemath/ricemath-psychro/blob/main/cobol/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-psychro/blob/main/csharp/README.md) | [Perl](https://github.com/ricemath/ricemath-psychro/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-psychro/blob/main/java/README.md) | [Fortran](https://github.com/ricemath/ricemath-psychro/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-psychro/blob/main/docs/matlab.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#kotlin) | [PHP (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#vb)

## Bulk statistics

The six bulk functions have summary, limits, histogram and group statistics calculated in the
C library, plus native merge. See [bulk data](../docs/guide/bulk-data.md#c-go-and-java) for
call signatures, named fields, status codes, chunks and buffer lifetime.

## In plain words

Air always holds some water. This library does the sums about air and the water in it. These sums have the name psychrometrics. You give a few facts, such as the air temperature and the relative humidity. You get other facts, such as the dew point. The Java package `com.ricemath.psychro` gives you the 45 functions of the library as normal static Java methods, in the SI and the IP form. It calls the same C library that the other languages use, so the answers are the same.

## Install

The package is not on Maven Central yet. Until then, build it from the source. You need Java 22 or later, Rust, and a copy of this repository. The package uses the Foreign Function and Memory API of Java. It has no other dependency.

1. Build the C library: `cargo build --release -p ricemath-psychro-capi`. It makes the file `libricemath_psychro_capi.so` on Linux, `libricemath_psychro_capi.dylib` on macOS or `ricemath_psychro_capi.dll` on Windows, in the folder `target/release/`.
2. Compile the classes: `javac --release 22 -d build/classes $(find java/src/main/java -name '*.java')`
3. Make the jar: `jar --create --file ricemath-psychro.jar -C build/classes .`
4. Put `ricemath-psychro.jar` on your class path. Start Java with `-Dricemath.psychro.lib=<full path of the C library>` and `--enable-native-access=ALL-UNNAMED`, so that Java does not warn about native access.

The package looks for the C library in this order: the system property `ricemath.psychro.lib`, the environment variable `RICEMATH_PSYCHRO_LIB`, a copy packed in the jar, then the system library path.

When the package is on Maven Central, this command installs it:

Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-psychro</artifactId>
  <version>0.1.2</version>
</dependency>
```

Gradle:

```text
implementation("com.ricemath:ricemath-psychro:0.1.2")
```

The jar holds the C library for each platform, so you install no C library. Platforms in the jar (folder `native/<os>-<arch>/`): linux-x86_64, linux-aarch64, macos-x86_64, macos-aarch64, windows-x86_64. On another platform the loader stops with a message that names the platform and the property `ricemath.psychro.lib`.

If no library is found, the package stops with a message that names the property `ricemath.psychro.lib` and the file name it expects.

## Example

```java
import com.ricemath.psychro.Psychro;

public class Example {
    public static void main(String[] args) {
        double kelvin = Psychro.tKelvinFromTCelsiusSi(25.0);
        System.out.println(String.format("%.2f K", kelvin));
    }
}
```

Output:

```text
298.15 K
```

Each method has the double form. Where the C library also has a single-precision form, a method with the same name takes `float` arguments and returns `float`. Write `25.0` and not `25`: a call with only `int` arguments picks the `float` form.

A function that gives many values returns a `record`, for example `Psychro.CalcFromRelHum`. Read a value with its name, such as `result.tWetBulb()`.

## How to read an error

When the C library rejects an input, the method throws `PsychroException`. It is an unchecked exception. The program does not stop. The exception has these methods: `kind()` (an `ErrorKind`: `OUT_OF_RANGE`, `INCONSISTENT_INPUTS`, `NO_CONVERGENCE` or `NON_FINITE`), `function()`, `inputIndex()` and `inputName()`.

```java
try {
    Psychro.humRatioFromRelHumSi(20.0, 2.0, 101325.0);
} catch (PsychroException e) {
    System.out.println(e.getMessage());
}
```

Output:

```text
out_of_range in hum_ratio_from_rel_hum_si: input rel_hum (number 1)
```

The relative humidity must be from 0 to 1, so 2.0 is out of range. The input number counts from 0.

## Functions the Java package does not offer

These two functions of the plain C header have no Java method:

- `rm_psychro_error_kind`: it turns a status code into a kind. Java does this by itself and gives you an `ErrorKind`. A status code never goes back to you as a number.
- `rm_psychro_error_kind_name`: it gives the name of a kind. Use `ErrorKind.kindName()`.

The C function `rm_psychro_version` is the method `version`, called as `Psychro.version()`. It takes no input and gives the version text of the C library.

Each method uses its own memory for one call and frees it at the end. The methods are safe to call from many threads.

## Functions

Each function exists in the SI form (name ends with `Si`) and in the IP form (name ends with `Ip`), except the four temperature-scale functions. SI units are degrees Celsius, pascals, kilograms and metres. IP units are degrees Fahrenheit, psi, pounds and feet.

### `calcFromRelHum`

**In plain words:** Gives you the whole moist-air state in one call, when you know the temperature, the relative humidity and the pressure. Use it when you need many properties at once.

**Methods:** `calcFromRelHumIp` and `calcFromRelHumSi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).
- `relHum`: Relative humidity, fraction, in 1 (SI and IP forms).
- `pressure`: Total (atmospheric) pressure, in Pa (SI form) or psi (IP form).

**Result:**

- `humRatio`: Humidity ratio, mass of water per mass of dry air, in kg/kg (SI form) or lb/lb (IP form).
- `tWetBulb`: Wet-bulb temperature, in degC (SI form) or degF (IP form).
- `tDewPoint`: Dew-point temperature, in degC (SI form) or degF (IP form).
- `vapPres`: Partial pressure of water vapour in moist air, in Pa (SI form) or psi (IP form).
- `moistAirEnthalpy`: Enthalpy of moist air per mass of dry air, in J/kg (SI form) or Btu/lb (IP form).
- `moistAirVolume`: Specific volume of moist air per mass of dry air, in m3/kg (SI form) or ft3/lb (IP form).
- `degreeOfSaturation`: Degree of saturation, humidity ratio over saturated humidity ratio, in 1 (SI and IP forms).

### `calcFromTDewPoint`

**In plain words:** Gives you the whole moist-air state in one call, when you know the temperature, the dew point and the pressure. Use it when you need many properties at once.

**Methods:** `calcFromTDewPointIp` and `calcFromTDewPointSi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).
- `tDewPoint`: Dew-point temperature, in degC (SI form) or degF (IP form).
- `pressure`: Total (atmospheric) pressure, in Pa (SI form) or psi (IP form).

**Result:**

- `humRatio`: Humidity ratio, mass of water per mass of dry air, in kg/kg (SI form) or lb/lb (IP form).
- `tWetBulb`: Wet-bulb temperature, in degC (SI form) or degF (IP form).
- `relHum`: Relative humidity, fraction, in 1 (SI and IP forms).
- `vapPres`: Partial pressure of water vapour in moist air, in Pa (SI form) or psi (IP form).
- `moistAirEnthalpy`: Enthalpy of moist air per mass of dry air, in J/kg (SI form) or Btu/lb (IP form).
- `moistAirVolume`: Specific volume of moist air per mass of dry air, in m3/kg (SI form) or ft3/lb (IP form).
- `degreeOfSaturation`: Degree of saturation, humidity ratio over saturated humidity ratio, in 1 (SI and IP forms).

### `calcFromTWetBulb`

**In plain words:** Gives you the whole moist-air state in one call, when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you need many properties at once.

**Methods:** `calcFromTWetBulbIp` and `calcFromTWetBulbSi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).
- `tWetBulb`: Wet-bulb temperature, in degC (SI form) or degF (IP form).
- `pressure`: Total (atmospheric) pressure, in Pa (SI form) or psi (IP form).

**Result:**

- `humRatio`: Humidity ratio, mass of water per mass of dry air, in kg/kg (SI form) or lb/lb (IP form).
- `tDewPoint`: Dew-point temperature, in degC (SI form) or degF (IP form).
- `relHum`: Relative humidity, fraction, in 1 (SI and IP forms).
- `vapPres`: Partial pressure of water vapour in moist air, in Pa (SI form) or psi (IP form).
- `moistAirEnthalpy`: Enthalpy of moist air per mass of dry air, in J/kg (SI form) or Btu/lb (IP form).
- `moistAirVolume`: Specific volume of moist air per mass of dry air, in m3/kg (SI form) or ft3/lb (IP form).
- `degreeOfSaturation`: Degree of saturation, humidity ratio over saturated humidity ratio, in 1 (SI and IP forms).

### `degreeOfSaturation`

**In plain words:** Tells you how full of water the air is, compared with full air at the same temperature and pressure. The answer is 0 for dry air and 1 for full air.

**Methods:** `degreeOfSaturationIp` and `degreeOfSaturationSi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).
- `humRatio`: Humidity ratio, mass of water per mass of dry air, in kg/kg (SI form) or lb/lb (IP form).
- `pressure`: Total (atmospheric) pressure, in Pa (SI form) or psi (IP form).

**Result:**

- Degree of saturation, humidity ratio over saturated humidity ratio, in 1 (SI and IP forms).

### `dryAirDensity`

**In plain words:** Tells you the mass of 1 m3 of dry air, at a temperature and a pressure. Use it to turn an air flow in volume into a flow in mass.

**Methods:** `dryAirDensityIp` and `dryAirDensitySi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).
- `pressure`: Total (atmospheric) pressure, in Pa (SI form) or psi (IP form).

**Result:**

- Density of dry air, in kg/m3 (SI form) or lb/ft3 (IP form).

### `dryAirEnthalpy`

**In plain words:** Tells you the heat content of 1 kg of dry air at a temperature. Use it to size heating or cooling.

**Methods:** `dryAirEnthalpyIp` and `dryAirEnthalpySi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).

**Result:**

- Enthalpy of dry air, in J/kg (SI form) or Btu/lb (IP form).

### `dryAirVolume`

**In plain words:** Tells you how much space 1 kg of dry air takes, at a temperature and a pressure. Use it to size fans and ducts.

**Methods:** `dryAirVolumeIp` and `dryAirVolumeSi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).
- `pressure`: Total (atmospheric) pressure, in Pa (SI form) or psi (IP form).

**Result:**

- Specific volume of dry air, in m3/kg (SI form) or ft3/lb (IP form).

### `humRatioFromEnthalpyAndTDryBulb`

**In plain words:** Tells you the humidity ratio when you know the heat content and the air temperature. Use it to undo a moist-air enthalpy calculation.

**Methods:** `humRatioFromEnthalpyAndTDryBulbIp` and `humRatioFromEnthalpyAndTDryBulbSi`. Each has a float form with the same name.

**Inputs:**

- `enthalpy`: Enthalpy of moist air per mass of dry air, in J/kg (SI form) or Btu/lb (IP form).
- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).

**Result:**

- Humidity ratio, mass of water per mass of dry air, in kg/kg (SI form) or lb/lb (IP form).

### `humRatioFromRelHum`

**In plain words:** Tells you how many kg of water the air holds for each kg of dry air, when you know the temperature, the relative humidity and the pressure. Use it when a sensor gives relative humidity.

**Methods:** `humRatioFromRelHumIp` and `humRatioFromRelHumSi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).
- `relHum`: Relative humidity, fraction, in 1 (SI and IP forms).
- `pressure`: Total (atmospheric) pressure, in Pa (SI form) or psi (IP form).

**Result:**

- Humidity ratio, mass of water per mass of dry air, in kg/kg (SI form) or lb/lb (IP form).

### `humRatioFromSpecificHum`

**In plain words:** Changes a specific humidity into a humidity ratio. Use it when your data counts water per kg of moist air.

**Methods:** `humRatioFromSpecificHumIp` and `humRatioFromSpecificHumSi`. Each has a float form with the same name.

**Inputs:**

- `specificHum`: Specific humidity, mass of water per mass of moist air, in kg/kg (SI form) or lb/lb (IP form).

**Result:**

- Humidity ratio, mass of water per mass of dry air, in kg/kg (SI form) or lb/lb (IP form).

### `humRatioFromTDewPoint`

**In plain words:** Tells you the humidity ratio of the air when you know its dew point and the pressure. Use it when a dew-point sensor is your source.

**Methods:** `humRatioFromTDewPointIp` and `humRatioFromTDewPointSi`. Each has a float form with the same name.

**Inputs:**

- `tDewPoint`: Dew-point temperature, in degC (SI form) or degF (IP form).
- `pressure`: Total (atmospheric) pressure, in Pa (SI form) or psi (IP form).

**Result:**

- Humidity ratio, mass of water per mass of dry air, in kg/kg (SI form) or lb/lb (IP form).

### `humRatioFromTWetBulb`

**In plain words:** Tells you the humidity ratio when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

**Methods:** `humRatioFromTWetBulbIp` and `humRatioFromTWetBulbSi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).
- `tWetBulb`: Wet-bulb temperature, in degC (SI form) or degF (IP form).
- `pressure`: Total (atmospheric) pressure, in Pa (SI form) or psi (IP form).

**Result:**

- Humidity ratio, mass of water per mass of dry air, in kg/kg (SI form) or lb/lb (IP form).

### `humRatioFromVapPres`

**In plain words:** Tells you how many kg of water the air holds for each kg of dry air, when you know the vapour pressure. Use it to move from a pressure view to a mass view.

**Methods:** `humRatioFromVapPresIp` and `humRatioFromVapPresSi`. Each has a float form with the same name.

**Inputs:**

- `vapPres`: Partial pressure of water vapour in moist air, in Pa (SI form) or psi (IP form).
- `pressure`: Total (atmospheric) pressure, in Pa (SI form) or psi (IP form).

**Result:**

- Humidity ratio, mass of water per mass of dry air, in kg/kg (SI form) or lb/lb (IP form).

### `moistAirDensity`

**In plain words:** Tells you the mass of 1 m3 of moist air, water included. Use it to turn an air flow in volume into a flow in mass.

**Methods:** `moistAirDensityIp` and `moistAirDensitySi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).
- `humRatio`: Humidity ratio, mass of water per mass of dry air, in kg/kg (SI form) or lb/lb (IP form).
- `pressure`: Total (atmospheric) pressure, in Pa (SI form) or psi (IP form).

**Result:**

- Density of moist air (mass of dry air plus water per volume), in kg/m3 (SI form) or lb/ft3 (IP form).

### `moistAirEnthalpy`

**In plain words:** Tells you the heat content of moist air, for each kg of dry air in it. Use it to size heating, cooling and drying.

**Methods:** `moistAirEnthalpyIp` and `moistAirEnthalpySi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).
- `humRatio`: Humidity ratio, mass of water per mass of dry air, in kg/kg (SI form) or lb/lb (IP form).

**Result:**

- Enthalpy of moist air per mass of dry air, in J/kg (SI form) or Btu/lb (IP form).

### `moistAirVolume`

**In plain words:** Tells you how much space moist air takes, for each kg of dry air in it. Use it to size fans and ducts.

**Methods:** `moistAirVolumeIp` and `moistAirVolumeSi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).
- `humRatio`: Humidity ratio, mass of water per mass of dry air, in kg/kg (SI form) or lb/lb (IP form).
- `pressure`: Total (atmospheric) pressure, in Pa (SI form) or psi (IP form).

**Result:**

- Specific volume of moist air per mass of dry air, in m3/kg (SI form) or ft3/lb (IP form).

### `relHumFromHumRatio`

**In plain words:** Tells you the relative humidity when you know how much water the air holds by mass. Use it to show a humidity that people know.

**Methods:** `relHumFromHumRatioIp` and `relHumFromHumRatioSi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).
- `humRatio`: Humidity ratio, mass of water per mass of dry air, in kg/kg (SI form) or lb/lb (IP form).
- `pressure`: Total (atmospheric) pressure, in Pa (SI form) or psi (IP form).

**Result:**

- Relative humidity, fraction, in 1 (SI and IP forms).

### `relHumFromTDewPoint`

**In plain words:** Tells you the relative humidity when you know the air temperature and the dew point. Use it to turn a dew-point reading into a humidity that people know.

**Methods:** `relHumFromTDewPointIp` and `relHumFromTDewPointSi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).
- `tDewPoint`: Dew-point temperature, in degC (SI form) or degF (IP form).

**Result:**

- Relative humidity, fraction, in 1 (SI and IP forms).

### `relHumFromTWetBulb`

**In plain words:** Tells you the relative humidity when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it with a wet-bulb thermometer.

**Methods:** `relHumFromTWetBulbIp` and `relHumFromTWetBulbSi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).
- `tWetBulb`: Wet-bulb temperature, in degC (SI form) or degF (IP form).
- `pressure`: Total (atmospheric) pressure, in Pa (SI form) or psi (IP form).

**Result:**

- Relative humidity, fraction, in 1 (SI and IP forms).

### `relHumFromVapPres`

**In plain words:** Tells you how full of water the air is, as a fraction, when you know the vapour pressure. Use it to show a humidity that people know.

**Methods:** `relHumFromVapPresIp` and `relHumFromVapPresSi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).
- `vapPres`: Partial pressure of water vapour in moist air, in Pa (SI form) or psi (IP form).

**Result:**

- Relative humidity, fraction, in 1 (SI and IP forms).

### `satAirEnthalpy`

**In plain words:** Tells you the heat content of air that is full of water, at a given temperature and pressure. Use it for cooling-coil and drying work.

**Methods:** `satAirEnthalpyIp` and `satAirEnthalpySi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).
- `pressure`: Total (atmospheric) pressure, in Pa (SI form) or psi (IP form).

**Result:**

- Enthalpy of saturated air per mass of dry air, in J/kg (SI form) or Btu/lb (IP form).

### `satHumRatio`

**In plain words:** Tells you the most water that air can carry, in kg per kg of dry air, at a given temperature and pressure. Use it to know when air is full.

**Methods:** `satHumRatioIp` and `satHumRatioSi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).
- `pressure`: Total (atmospheric) pressure, in Pa (SI form) or psi (IP form).

**Result:**

- Humidity ratio of saturated air, in kg/kg (SI form) or lb/lb (IP form).

### `satVapPres`

**In plain words:** Tells you the most water vapour that air can hold at a given temperature, written as a pressure. Use it as the base of most humidity work.

**Methods:** `satVapPresIp` and `satVapPresSi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).

**Result:**

- Saturation vapour pressure, in Pa (SI form) or psi (IP form).

### `seaLevelPressure`

**In plain words:** Tells you what the pressure would be at sea level, when you know the pressure at your height. Use it to compare readings from places at different heights.

**Methods:** `seaLevelPressureIp` and `seaLevelPressureSi`. Each has a float form with the same name.

**Inputs:**

- `stationPressure`: Observed pressure at the station altitude, in Pa (SI form) or psi (IP form).
- `altitude`: Altitude above sea level, in m (SI form) or ft (IP form).
- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).

**Result:**

- Pressure reduced to sea level, in Pa (SI form) or psi (IP form).

### `specificHumFromHumRatio`

**In plain words:** Changes a humidity ratio into a specific humidity. The first counts water per kg of dry air. The second counts water per kg of moist air.

**Methods:** `specificHumFromHumRatioIp` and `specificHumFromHumRatioSi`. Each has a float form with the same name.

**Inputs:**

- `humRatio`: Humidity ratio, mass of water per mass of dry air, in kg/kg (SI form) or lb/lb (IP form).

**Result:**

- Specific humidity, mass of water per mass of moist air, in kg/kg (SI form) or lb/lb (IP form).

### `standardAtmPressure`

**In plain words:** Tells you the air pressure of a standard atmosphere at a height above sea level. Use it when you have no barometer reading.

**Methods:** `standardAtmPressureIp` and `standardAtmPressureSi`. Each has a float form with the same name.

**Inputs:**

- `altitude`: Altitude above sea level, in m (SI form) or ft (IP form).

**Result:**

- Pressure of the standard atmosphere at the altitude, in Pa (SI form) or psi (IP form).

### `standardAtmTemperature`

**In plain words:** Tells you the air temperature of a standard atmosphere at a height above sea level. Use it as a default when you have no measured temperature.

**Methods:** `standardAtmTemperatureIp` and `standardAtmTemperatureSi`. Each has a float form with the same name.

**Inputs:**

- `altitude`: Altitude above sea level, in m (SI form) or ft (IP form).

**Result:**

- Temperature of the standard atmosphere at the altitude, in degC (SI form) or degF (IP form).

### `stationPressure`

**In plain words:** Tells you the pressure that a barometer shows at your height, when you know the sea-level pressure of a weather report. It is the reverse of `sea_level_pressure`.

**Methods:** `stationPressureIp` and `stationPressureSi`. Each has a float form with the same name.

**Inputs:**

- `seaLevelPressure`: Pressure reduced to sea level, in Pa (SI form) or psi (IP form).
- `altitude`: Altitude above sea level, in m (SI form) or ft (IP form).
- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).

**Result:**

- Observed pressure at the station altitude, in Pa (SI form) or psi (IP form).

### `tCelsiusFromTKelvin`

**In plain words:** Changes a temperature from kelvin to degrees Celsius. Use it to show an absolute temperature in a common scale.

**Methods:** `tCelsiusFromTKelvinSi`. Each has a float form with the same name.

**Inputs:**

- `tKelvin`: Temperature in kelvin, in K.

**Result:**

- Temperature in degrees Celsius, in degC.

### `tDewPointFromHumRatio`

**In plain words:** Tells you the dew point when you know how much water the air holds by mass. Use it when your data is a humidity ratio.

**Methods:** `tDewPointFromHumRatioIp` and `tDewPointFromHumRatioSi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).
- `humRatio`: Humidity ratio, mass of water per mass of dry air, in kg/kg (SI form) or lb/lb (IP form).
- `pressure`: Total (atmospheric) pressure, in Pa (SI form) or psi (IP form).

**Result:**

- Dew-point temperature, in degC (SI form) or degF (IP form).

### `tDewPointFromRelHum`

**In plain words:** Tells you the temperature at which the air starts to drop water, when you know the temperature and the relative humidity. Use it to check if a wall or a pipe will get wet.

**Methods:** `tDewPointFromRelHumIp` and `tDewPointFromRelHumSi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).
- `relHum`: Relative humidity, fraction, in 1 (SI and IP forms).

**Result:**

- Dew-point temperature, in degC (SI form) or degF (IP form).

### `tDewPointFromTWetBulb`

**In plain words:** Tells you the dew point when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

**Methods:** `tDewPointFromTWetBulbIp` and `tDewPointFromTWetBulbSi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).
- `tWetBulb`: Wet-bulb temperature, in degC (SI form) or degF (IP form).
- `pressure`: Total (atmospheric) pressure, in Pa (SI form) or psi (IP form).

**Result:**

- Dew-point temperature, in degC (SI form) or degF (IP form).

### `tDewPointFromVapPres`

**In plain words:** Tells you the dew point when you know the vapour pressure. Use it when your data is a pressure of water vapour.

**Methods:** `tDewPointFromVapPresIp` and `tDewPointFromVapPresSi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).
- `vapPres`: Partial pressure of water vapour in moist air, in Pa (SI form) or psi (IP form).

**Result:**

- Dew-point temperature, in degC (SI form) or degF (IP form).

### `tDryBulbFromEnthalpyAndHumRatio`

**In plain words:** Tells you the air temperature when you know the heat content and the humidity ratio. Use it to undo a moist-air enthalpy calculation.

**Methods:** `tDryBulbFromEnthalpyAndHumRatioIp` and `tDryBulbFromEnthalpyAndHumRatioSi`. Each has a float form with the same name.

**Inputs:**

- `enthalpy`: Enthalpy of moist air per mass of dry air, in J/kg (SI form) or Btu/lb (IP form).
- `humRatio`: Humidity ratio, mass of water per mass of dry air, in kg/kg (SI form) or lb/lb (IP form).

**Result:**

- Dry-bulb temperature, in degC (SI form) or degF (IP form).

### `tDryBulbFromMoistAirVolumeAndHumRatio`

**In plain words:** Tells you the air temperature when you know the volume of the air and the humidity ratio. Use it to undo a moist-air volume calculation.

**Methods:** `tDryBulbFromMoistAirVolumeAndHumRatioIp` and `tDryBulbFromMoistAirVolumeAndHumRatioSi`. Each has a float form with the same name.

**Inputs:**

- `volume`: Specific volume of moist air per mass of dry air, in m3/kg (SI form) or ft3/lb (IP form).
- `humRatio`: Humidity ratio, mass of water per mass of dry air, in kg/kg (SI form) or lb/lb (IP form).
- `pressure`: Total (atmospheric) pressure, in Pa (SI form) or psi (IP form).

**Result:**

- Dry-bulb temperature, in degC (SI form) or degF (IP form).

### `tFahrenheitFromTRankine`

**In plain words:** Changes a temperature from degrees Rankine to degrees Fahrenheit. Use it to show an absolute IP temperature in a common scale.

**Methods:** `tFahrenheitFromTRankineIp`. Each has a float form with the same name.

**Inputs:**

- `tRankine`: Temperature in degrees Rankine, in degR.

**Result:**

- Temperature in degrees Fahrenheit, in degF.

### `tKelvinFromTCelsius`

**In plain words:** Changes a temperature from degrees Celsius to kelvin. Use it when a formula needs absolute temperature.

**Methods:** `tKelvinFromTCelsiusSi`. Each has a float form with the same name.

**Inputs:**

- `tCelsius`: Temperature in degrees Celsius, in degC.

**Result:**

- Temperature in kelvin, in K.

### `tRankineFromTFahrenheit`

**In plain words:** Changes a temperature from degrees Fahrenheit to degrees Rankine. Use it for work in inch-pound (IP) units.

**Methods:** `tRankineFromTFahrenheitIp`. Each has a float form with the same name.

**Inputs:**

- `tFahrenheit`: Temperature in degrees Fahrenheit, in degF.

**Result:**

- Temperature in degrees Rankine, in degR.

### `tWetBulbFromHumRatio`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know how much water the air holds by mass. Use it when your data is a humidity ratio.

**Methods:** `tWetBulbFromHumRatioIp` and `tWetBulbFromHumRatioSi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).
- `humRatio`: Humidity ratio, mass of water per mass of dry air, in kg/kg (SI form) or lb/lb (IP form).
- `pressure`: Total (atmospheric) pressure, in Pa (SI form) or psi (IP form).

**Result:**

- Wet-bulb temperature, in degC (SI form) or degF (IP form).

### `tWetBulbFromRelHum`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know the temperature, the relative humidity and the pressure. Use it for cooling and heat-stress work.

**Methods:** `tWetBulbFromRelHumIp` and `tWetBulbFromRelHumSi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).
- `relHum`: Relative humidity, fraction, in 1 (SI and IP forms).
- `pressure`: Total (atmospheric) pressure, in Pa (SI form) or psi (IP form).

**Result:**

- Wet-bulb temperature, in degC (SI form) or degF (IP form).

### `tWetBulbFromTDewPoint`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know the dew point. Use it when a dew-point sensor is your source.

**Methods:** `tWetBulbFromTDewPointIp` and `tWetBulbFromTDewPointSi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).
- `tDewPoint`: Dew-point temperature, in degC (SI form) or degF (IP form).
- `pressure`: Total (atmospheric) pressure, in Pa (SI form) or psi (IP form).

**Result:**

- Wet-bulb temperature, in degC (SI form) or degF (IP form).

### `vapPresFromHumRatio`

**In plain words:** Tells you the vapour pressure of the air when you know the humidity ratio and the air pressure. Use it to move from a mass view to a pressure view of the water.

**Methods:** `vapPresFromHumRatioIp` and `vapPresFromHumRatioSi`. Each has a float form with the same name.

**Inputs:**

- `humRatio`: Humidity ratio, mass of water per mass of dry air, in kg/kg (SI form) or lb/lb (IP form).
- `pressure`: Total (atmospheric) pressure, in Pa (SI form) or psi (IP form).

**Result:**

- Partial pressure of water vapour in moist air, in Pa (SI form) or psi (IP form).

### `vapPresFromRelHum`

**In plain words:** Tells you how much water vapour the air holds, as a pressure, when you know the temperature and the relative humidity. Use it when a sensor gives relative humidity.

**Methods:** `vapPresFromRelHumIp` and `vapPresFromRelHumSi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).
- `relHum`: Relative humidity, fraction, in 1 (SI and IP forms).

**Result:**

- Partial pressure of water vapour in moist air, in Pa (SI form) or psi (IP form).

### `vapPresFromTDewPoint`

**In plain words:** Tells you how much water vapour the air holds when you know its dew point. Use it when a dew-point sensor is your source.

**Methods:** `vapPresFromTDewPointIp` and `vapPresFromTDewPointSi`. Each has a float form with the same name.

**Inputs:**

- `tDewPoint`: Dew-point temperature, in degC (SI form) or degF (IP form).

**Result:**

- Partial pressure of water vapour in moist air, in Pa (SI form) or psi (IP form).

### `vaporPressureDeficit`

**In plain words:** Tells you how much more water vapour the air could still take. Use it for plants, drying and other work where dryness of the air matters.

**Methods:** `vaporPressureDeficitIp` and `vaporPressureDeficitSi`. Each has a float form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC (SI form) or degF (IP form).
- `humRatio`: Humidity ratio, mass of water per mass of dry air, in kg/kg (SI form) or lb/lb (IP form).
- `pressure`: Total (atmospheric) pressure, in Pa (SI form) or psi (IP form).

**Result:**

- Vapour pressure deficit, in Pa (SI form) or psi (IP form).

## Numbers with an uncertainty

Plain calls do not change. To include uncertainty, replace each input with a
`Measured(value, stdDev)`. Use `Measured.exact(value)` for an exact input. All inputs
of a measured overload use `Measured`, in the same order as the plain call.

| Plain call | Call with uncertainty |
| --- | --- |
| `Psychro.tKelvinFromTCelsiusSi(25.0)` | `Psychro.tKelvinFromTCelsiusSi(new Measured(25.0, 0.2))` |

```java
import com.ricemath.psychro.Measured;
import com.ricemath.psychro.MeasuredResult;
import com.ricemath.psychro.Psychro;

MeasuredResult kelvin = Psychro.tKelvinFromTCelsiusSi(new Measured(25.0, 0.2));
System.out.println(kelvin.value());   // 298.15, with the same bits as the plain call
System.out.println(kelvin.stdDev());  // 0.2 K
System.out.println(kelvin.gradient()[0]); // 1.0
```

A standard deviation uses the unit of its input. For a temperature it is a
temperature difference. It must be finite and nonnegative. Zero means exact;
all exact inputs give zero output standard deviation. A gradient component for
an exact input is zero. The result keeps its own copy of the gradient.

Every measured method also has a lower-level `Propagate` method. It takes arrays
of nominal values and standard deviations, followed by a correlation matrix.
Use `null` for independent inputs. The arrays follow the plain input order:

```java
MeasuredResult vapour = Psychro.vapPresFromRelHumSiPropagate(
    new double[] {25.0, 0.5},
    new double[] {0.1, 0.01},
    new double[][] {{1.0, 0.8}, {0.8, 1.0}});
```

The output variance is the sum of `g[i] * g[j] * stdDev[i] * stdDev[j] * correlation[i][j]`
over all input pairs. With no matrix, correlations are one on the diagonal and
zero elsewhere. The C library checks the matrix and performs the propagation.

Read `warnings()` on a result. A `near_limit` warning means that the nominal
input plus or minus two standard deviations crosses an input limit or a formula
seam. The call returns the full result; `toString()` shows the warnings, and one
`System.Logger` WARNING reports them for the call. Input-limit warnings name the
input. A nominal input outside its range still throws `PsychroException`.

At a corner, the C library compares complete gradients from the nearby sides,
adds the formula step to the largest standard deviation and scales the selected
gradient to match. A larger jump makes that output unavailable. A bundle such as
`Psychro.CalcFromRelHumMeasured` holds a `MeasuredResult` for each output and has
its own `warnings()` method. Test `result.tWetBulb().isAvailable()` before reading
an output that may be unavailable. Reading its `value()`, `stdDev()` or
`gradient()` throws `PsychroException`, with the output name and reason. Other
outputs stay available. A jump in a single-output call throws immediately.

The additional error kinds are `BAD_STD_DEV`, `BAD_CORRELATION` and `UNAVAILABLE`.
A bad standard deviation names `std_dev`; a bad nominal input keeps the plain
error kind and input name. No extra package is needed.

The method is first order. Near a corner, the larger +/- is given with a `near_limit` warning.
See [numbers with an uncertainty](https://github.com/ricemath/ricemath-psychro/blob/main/docs/guide/numbers-with-an-uncertainty.md) for the same terms and worked examples in each language.

## Release notes

- 0.1.2: First Java package. It has every function of the C library as a static method, with double and float forms, and one exception class for errors.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-psychro/issues). The Java files are at <https://github.com/ricemath/ricemath-psychro/tree/main/java>.

## Comfort and air process functions in detail

Each section below has the plain words, the call, the inputs, the result and the errors of one function. The order is the order of the functions page.

### `heatIndexF`

**In plain words:** Tells you how hot the air feels when it is warm and humid. Use it for a weather station or a work-safety log.

**Call:**
```java
Comfort.heatIndexF(double tF, double relHum) returns double
```
**Inputs:**
- `t_f`: air temperature, in degF. Allowed: 80 or more.
- `rel_hum`: relative humidity as a fraction. Allowed: 0.4 to 1.

**Result:** Heat index, in degF.

**Errors:**
- `t_f` is below 80 or `rel_hum` is below 0.4 (the fitted range). The error kind is `out_of_range`.
- `rel_hum` is above 1 or below 0. The error kind is `out_of_range`.

### `heatIndexC`

**In plain words:** The same 'feels like' heat value, with the temperature in degC.

**Call:**
```java
Comfort.heatIndexC(double tC, double relHum) returns double
```
**Inputs:**
- `t_c`: air temperature, in degC. Allowed: 26.67 (80 degF) or more.
- `rel_hum`: relative humidity as a fraction. Allowed: 0.4 to 1.

**Result:** Heat index, in degC.

**Errors:**
- `t_c` is below 26.67 or `rel_hum` is below 0.4. The error kind is `out_of_range`.
- An input is NaN or infinite. The error kind is `non_finite`.

### `heatIndexFOrAir`

**In plain words:** Gives the heat index in degF, or the air temperature when the heat index does not apply.

**Call:**
```java
Comfort.heatIndexFOrAir(double tF, double relHum) returns double
```
**Inputs:**
- `t_f`: air temperature, in degF.
- `rel_hum`: relative humidity as a fraction, 0 to 1.

**Result:** Heat index, or `t_f` outside the fitted range.

**Errors:**
- An input is NaN or infinite, or `rel_hum` is outside 0 to 1.

### `heatIndexCOrAir`

**In plain words:** Gives the heat index in degC, or the air temperature when the heat index does not apply.

**Call:**
```java
Comfort.heatIndexCOrAir(double tC, double relHum) returns double
```
**Inputs:**
- `t_c`: air temperature, in degC.
- `rel_hum`: relative humidity as a fraction, 0 to 1.

**Result:** Heat index, or `t_c` outside the fitted range.

**Errors:**
- An input is NaN or infinite, or `rel_hum` is outside 0 to 1.

### `heatIndexInFittedRange`

**In plain words:** Tells you whether the heat index formula applies to a temperature and humidity.

**Call:**
```java
Comfort.heatIndexInFittedRange(double tF, double relHum) returns int
```
**Inputs:**
- `t_f`: air temperature, in degF.
- `rel_hum`: relative humidity as a fraction.

**Result:** `true` when `t_f` is 80 or more and `rel_hum` is 0.4 or more.

**Errors:**
- It does not fail. A NaN gives `false`.

### `windChillF`

**In plain words:** Tells you how cold the air feels with the wind. Use it for cold-weather displays.

**Call:**
```java
Comfort.windChillF(double tF, double vMph) returns double
```
**Inputs:**
- `t_f`: air temperature, in degF. Allowed: 50 or less.
- `v_mph`: wind speed, in miles per hour. Allowed: more than 3.

**Result:** Wind chill, in degF.

**Errors:**
- `t_f` is above 50 or `v_mph` is 3 or less. The error kind is `out_of_range`.
- An input is NaN or infinite. The error kind is `non_finite`.

### `windChillFOrAir`

**In plain words:** Gives the wind chill in degF, or the air temperature when the wind chill does not apply.

**Call:**
```java
Comfort.windChillFOrAir(double tF, double vMph) returns double
```
**Inputs:**
- `t_f`: air temperature, in degF.
- `v_mph`: wind speed, in miles per hour.

**Result:** Wind chill, or `t_f` outside the valid range.

**Errors:**
- An input is NaN or infinite.

### `windChillC`

**In plain words:** The same wind chill, with the temperature in degC and the wind in km/h.

**Call:**
```java
Comfort.windChillC(double tC, double vKmh) returns double
```
**Inputs:**
- `t_c`: air temperature, in degC. Allowed: 10 or less.
- `v_kmh`: wind speed, in km/h. Allowed: more than 4.828032.

**Result:** Wind chill, in degC.

**Errors:**
- `t_c` is above 10 or `v_kmh` is too low. The error kind is `out_of_range`.
- An input is NaN or infinite. The error kind is `non_finite`.

### `windChillCOrAir`

**In plain words:** Gives the wind chill in degC, or the air temperature when the wind chill does not apply.

**Call:**
```java
Comfort.windChillCOrAir(double tC, double vKmh) returns double
```
**Inputs:**
- `t_c`: air temperature, in degC.
- `v_kmh`: wind speed, in km/h.

**Result:** Wind chill, or `t_c` outside the valid range.

**Errors:**
- An input is NaN or infinite.

### `humidex`

**In plain words:** Tells you how hot and humid the air feels in the Canadian humidex scale.

**Call:**
```java
Comfort.humidex(double tC, double dewPointC) returns double
```
**Inputs:**
- `t_c`: air temperature, in degC.
- `dew_point_c`: dew point, in degC. Allowed: above -273.15 and not above `t_c`.

**Result:** Humidex (a number on a degC-like scale).

**Errors:**
- `dew_point_c` is above `t_c`. The error kind is `inconsistent_inputs`.
- `dew_point_c` is at or below -273.15. The error kind is `out_of_range`.
- An input is NaN or infinite. The error kind is `non_finite`.

### `humidexFromRh`

**In plain words:** The humidex from a temperature and a relative humidity.

**Call:**
```java
Comfort.humidexFromRh(double tC, double relHum) returns double
```
**Inputs:**
- `t_c`: air temperature, in degC.
- `rel_hum`: relative humidity as a fraction, 0 to 1.

**Result:** Humidex.

**Errors:**
- The errors of the dew-point function and of humidex. A relative humidity outside 0 to 1 is `out_of_range`.

### `humidexBand`

**In plain words:** Puts a humidex value into one of five ranges.

**Call:**
```java
Comfort.humidexBand(double h) returns int
```
**Inputs:**
- `h`: a humidex value.

**Result:** One of `Under20`, `From20To29`, `From30To39`, `From40To45`, `Over45`.

**Errors:**
- It does not fail. A NaN gives `Under20`.

### `mixStreams`

**In plain words:** Mixes two air streams and gives the state of the mixture. Use it for return air and outside air.

**Call:**
```java
Comfort.mixStreamsSi(double m1, double t1, double w1, double m2, double t2, double w2, double pressure) returns MixResult
Comfort.mixStreamsIp(double m1, double t1, double w1, double m2, double t2, double w2, double pressure) returns MixResult
```

The name ends with `Si` or `_si` for SI units, and with `Ip` or `_ip` for IP units.

**Inputs:** `m1`, `m2` (dry-air flows, kg/s, above 0); `t1`, `t2` (degC); `w1`, `w2` (humidity ratios, kg/kg, 0 or more); `pressure` (Pa, above 0).

**Result:** A `MixResult` with the dry-air flow, the dry-bulb temperature, the humidity ratio, the enthalpy, the relative humidity and `fog`. When `fog` is true, liquid water forms; the state shown is the formal one and the true final state is not computed.

**Errors:** a flow is 0 or below, a humidity ratio is below 0, the pressure is 0 or below, or a number is not finite.

### `mixFractionForTemperature`

**In plain words:** Finds the share of stream 1 in the mixture that gives a wanted temperature.

**Call:**
```java
Comfort.mixFractionForTemperatureSi(double t1, double w1, double t2, double w2, double tTarget, double pressure) returns double
Comfort.mixFractionForTemperatureIp(double t1, double w1, double t2, double w2, double tTarget, double pressure) returns double
```

The name ends with `Si` or `_si` for SI units, and with `Ip` or `_ip` for IP units.

**Inputs:** `t1`, `w1`, `t2`, `w2`, `t_target` (degC) and `pressure` (Pa).

**Result:** The dry-air mass fraction of stream 1, from 0 to 1.

**Errors:** `t_target` is outside the two stream temperatures, or `t1` equals `t2`.

### `mixFractionForHumidity`

**In plain words:** Finds the share of stream 1 that gives a wanted humidity ratio: `(w_target - w2) / (w1 - w2)`.

**Call:**
```java
Comfort.mixFractionForHumiditySi(double w1, double w2, double wTarget) returns double
Comfort.mixFractionForHumidityIp(double w1, double w2, double wTarget) returns double
```

The name ends with `Si` or `_si` for SI units, and with `Ip` or `_ip` for IP units.

**Inputs:** `w1`, `w2`, `w_target` (kg/kg).

**Result:** The dry-air mass fraction of stream 1, from 0 to 1.

**Errors:** `w_target` is outside the two streams, or `w1` equals `w2`.

### `sensibleHeat`

**In plain words:** The heat to warm or cool air when its humidity ratio does not change, in W for a flow in kg/s.

**Call:**
```java
Comfort.sensibleHeatSi(double m, double tIn, double tOut, double w, double pressure) returns double
Comfort.sensibleHeatIp(double m, double tIn, double tOut, double w, double pressure) returns double
```

The name ends with `Si` or `_si` for SI units, and with `Ip` or `_ip` for IP units.

**Inputs:** `m` (kg/s), `t_in`, `t_out` (degC), `w` (kg/kg), `pressure` (Pa).

**Result:** `m (h(t_out, w) - h(t_in, w))`; positive for heating.

**Errors:** `w` is below 0 or the pressure is 0 or below.

### `coilLoads`

**In plain words:** The condensate and the heat taken out by a cooling coil that also dries the air, split into a sensible and a latent part.

**Call:**
```java
Comfort.coilLoadsSi(double m, double tIn, double wIn, double tOut, double wOut, double tCondensate) returns CoilLoads
Comfort.coilLoadsIp(double m, double tIn, double wIn, double tOut, double wOut, double tCondensate) returns CoilLoads
```

The name ends with `Si` or `_si` for SI units, and with `Ip` or `_ip` for IP units.

**Inputs:** `m` (kg/s), `t_in`, `w_in`, `t_out`, `w_out`, `t_condensate` (degC).

**Result:** `CoilLoads`: condensate flow, total, sensible, latent and sensible heat ratio. The split is a convention: the sensible part is the cooling at the outlet humidity ratio. The condensate enthalpy uses 4186 J/(kg K), a round value that is not from a read source.

**Errors:** a flow is 0 or below, a humidity ratio is below 0, or `w_out` is above `w_in`.

### `humidifySteam`

**In plain words:** The state of the air after steam is added. You give the specific enthalpy of the steam in the reference state of the crate (liquid water at 0 degC is 0); the crate has no steam table.

**Call:**
```java
Comfort.humidifySteamSi(double m, double tIn, double wIn, double steamFlow, double steamEnthalpy, double pressure) returns ProcessState
Comfort.humidifySteamIp(double m, double tIn, double wIn, double steamFlow, double steamEnthalpy, double pressure) returns ProcessState
```

The name ends with `Si` or `_si` for SI units, and with `Ip` or `_ip` for IP units.

**Inputs:** `m`, `steam_flow` (kg/s), `t_in` (degC), `w_in` (kg/kg), `steam_enthalpy` (J/kg), `pressure` (Pa).

**Result:** A `ProcessState` with temperature, humidity ratio, enthalpy and relative humidity.

**Errors:** `m` is 0 or below, the steam flow or humidity ratio is below 0, or a number is not finite.

### `humidifyAdiabatic`

**In plain words:** The state after a spray or pad humidifier or a direct evaporative cooler. The wet-bulb temperature stays constant.

**Call:**
```java
Comfort.humidifyAdiabaticSi(double tIn, double wIn, double effectiveness, double pressure) returns ProcessState
Comfort.humidifyAdiabaticIp(double tIn, double wIn, double effectiveness, double pressure) returns ProcessState
```

The name ends with `Si` or `_si` for SI units, and with `Ip` or `_ip` for IP units.

**Inputs:** `t_in` (degC), `w_in` (kg/kg), `effectiveness` (0 to 1), `pressure` (Pa).

**Result:** A `ProcessState`; `t_out = t_in - effectiveness (t_in - t_wb)`.

**Errors:** the effectiveness is outside 0 to 1, or the humidity ratio is below 0.

### `coilBypass`

**In plain words:** The air state after a coil with a bypass factor: a share of the air passes the coil unchanged, the rest leaves saturated at the apparatus dew point. Textbooks often define the factor with temperatures, and then the values differ a little.

**Call:**
```java
Comfort.coilBypassSi(double tIn, double wIn, double tApparatusDewPoint, double bypassFactor, double pressure) returns ProcessState
Comfort.coilBypassIp(double tIn, double wIn, double tApparatusDewPoint, double bypassFactor, double pressure) returns ProcessState
```

The name ends with `Si` or `_si` for SI units, and with `Ip` or `_ip` for IP units.

**Inputs:** `t_in` (degC), `w_in` (kg/kg), `t_apparatus_dew_point` (degC), `bypass_factor` (0 to 1), `pressure` (Pa).

**Result:** A `ProcessState`. Factor 1 gives the inlet air; factor 0 gives the saturated air.

**Errors:** the bypass factor is outside 0 to 1, or the humidity ratio is below 0.

### `bypassFactorOf`

**In plain words:** The bypass factor from enthalpies: `(h_out - h_adp) / (h_in - h_adp)`.

**Call:**
```java
Comfort.bypassFactorOfSi(double hIn, double hOut, double hAdp) returns double
Comfort.bypassFactorOfIp(double hIn, double hOut, double hAdp) returns double
```

The name ends with `Si` or `_si` for SI units, and with `Ip` or `_ip` for IP units.

**Inputs:** `h_in`, `h_out`, `h_adp` (J/kg of dry air).

**Result:** The factor, without a unit.

**Errors:** `h_in` equals `h_adp`.

### `dryAirMassFlow`

**In plain words:** Turns a volume flow of moist air into a flow of dry air: `volume_flow / v`.

**Call:**
```java
Comfort.dryAirMassFlowSi(double volumeFlow, double t, double w, double pressure) returns double
Comfort.dryAirMassFlowIp(double volumeFlow, double t, double w, double pressure) returns double
```

The name ends with `Si` or `_si` for SI units, and with `Ip` or `_ip` for IP units.

**Inputs:** `volume_flow` (m3/s, above 0), `t` (degC), `w` (kg/kg), `pressure` (Pa).

**Result:** The dry-air flow, in kg/s.

**Errors:** the volume flow is 0 or below, the humidity ratio is below 0, or the pressure is 0 or below.


<!-- comfort-functions:begin (python3 -I tools/gen_comfort_pages.py) -->

## Comfort and air process functions

This language has the 44 comfort and air process functions of the C library. Each method takes numbers and returns the value, or a result record for a process. A name with `_f32` takes 32-bit numbers. A name with `_si` or `_ip` is a process in SI or IP units.

| Function | What it does |
|---|---|
| `Comfort.heatIndexF` | t_f in degF, rel_hum a fraction; result degF. |
| `Comfort.heatIndexC` | t_c in degC, rel_hum a fraction; result degC. |
| `Comfort.heatIndexFOrAir` | as heat_index_f; the air temperature outside the fit. |
| `Comfort.heatIndexCOrAir` | as heat_index_c; the air temperature outside the fit. |
| `Comfort.windChillF` | t_f in degF, v_mph in mph; result degF. |
| `Comfort.windChillC` | t_c in degC, v_kmh in km/h; result degC. |
| `Comfort.windChillFOrAir` | as wind_chill_f; the air temperature outside the range. |
| `Comfort.windChillCOrAir` | as wind_chill_c; the air temperature outside the range. |
| `Comfort.humidex` | t_c and dew_point_c in degC; result humidex number. |
| `Comfort.humidexFromRh` | t_c in degC, rel_hum a fraction; result humidex number. |
| `Comfort.heatIndexInFittedRange` | 1 inside the fitted range (t_f degF), else 0; NaN gives 0. |
| `Comfort.humidexBand` | Humidex band code 0 to 4. |
| `Comfort.heatIndexFF32` | t_f in degF, rel_hum a fraction; result degF. |
| `Comfort.heatIndexCF32` | t_c in degC, rel_hum a fraction; result degC. |
| `Comfort.heatIndexFOrAirF32` | as heat_index_f; the air temperature outside the fit. |
| `Comfort.heatIndexCOrAirF32` | as heat_index_c; the air temperature outside the fit. |
| `Comfort.windChillFF32` | t_f in degF, v_mph in mph; result degF. |
| `Comfort.windChillCF32` | t_c in degC, v_kmh in km/h; result degC. |
| `Comfort.windChillFOrAirF32` | as wind_chill_f; the air temperature outside the range. |
| `Comfort.windChillCOrAirF32` | as wind_chill_c; the air temperature outside the range. |
| `Comfort.humidexF32` | t_c and dew_point_c in degC; result humidex number. |
| `Comfort.humidexFromRhF32` | t_c in degC, rel_hum a fraction; result humidex number. |
| `Comfort.heatIndexInFittedRangeF32` | 1 inside the fitted range (t_f degF), else 0; NaN gives 0. |
| `Comfort.humidexBandF32` | Humidex band code 0 to 4. |
| `Comfort.mixStreamsSi` | Mix two streams; flows per dry air. |
| `Comfort.mixFractionForTemperatureSi` | Fraction of stream 1 for a target temperature. |
| `Comfort.mixFractionForHumiditySi` | Fraction of stream 1 for a target humidity ratio. |
| `Comfort.sensibleHeatSi` | Sensible heat of a stream with no condensate. |
| `Comfort.coilLoadsSi` | Loads of a cooling and dehumidifying coil. |
| `Comfort.humidifySteamSi` | Add steam to a stream. |
| `Comfort.humidifyAdiabaticSi` | Spray or pad humidifier. |
| `Comfort.coilBypassSi` | Coil with a bypass factor. |
| `Comfort.bypassFactorOfSi` | Bypass factor from enthalpies. |
| `Comfort.dryAirMassFlowSi` | Dry-air mass flow from a volume flow. |
| `Comfort.mixStreamsIp` | Mix two streams; flows per dry air. |
| `Comfort.mixFractionForTemperatureIp` | Fraction of stream 1 for a target temperature. |
| `Comfort.mixFractionForHumidityIp` | Fraction of stream 1 for a target humidity ratio. |
| `Comfort.sensibleHeatIp` | Sensible heat of a stream with no condensate. |
| `Comfort.coilLoadsIp` | Loads of a cooling and dehumidifying coil. |
| `Comfort.humidifySteamIp` | Add steam to a stream. |
| `Comfort.humidifyAdiabaticIp` | Spray or pad humidifier. |
| `Comfort.coilBypassIp` | Coil with a bypass factor. |
| `Comfort.bypassFactorOfIp` | Bypass factor from enthalpies. |
| `Comfort.dryAirMassFlowIp` | Dry-air mass flow from a volume flow. |

<!-- comfort-functions:end -->

## Comfort and air process functions with an uncertainty

The class `ComfortUncertain` has `heatIndexFU`, `heatIndexCU`, `windChillFU`, `windChillCU`, `humidexU`, `humidexFromRhU`, `mixStreamsU` and `coilLoadsU`. The first six also have a `UF32` form that takes `float[] {value, stdDev}` pairs. Each input is a `Measured`. The inputs are independent. `fitUncertainty` is in the unit of the result. A comfort function returns an `Out` (`value`, `stdDev`, `note`). `mixStreamsU` and `coilLoadsU` return a record of `Out`. The C library rejects an input or a standard deviation with a `PsychroException`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-psychro/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-psychro/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
