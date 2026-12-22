# psychro, for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-psychro/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-psychro/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-psychro/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-psychro/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-psychro/blob/main/docs/c-api.md) | [Ada](https://github.com/ricemath/ricemath-psychro/blob/main/docs/ada.md) | [Excel](https://github.com/ricemath/ricemath-psychro/blob/main/docs/excel.md) | [R](https://github.com/ricemath/ricemath-psychro/blob/main/r/README.md) | [COBOL](https://github.com/ricemath/ricemath-psychro/blob/main/cobol/README.md) | [Java](https://github.com/ricemath/ricemath-psychro/blob/main/java/README.md) | [Perl (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#perl) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#matlab) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#csharp) | [PHP (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#vb)

## In plain words

Air always holds some water. This library does the sums about air and the water in it. These sums have the name psychrometrics. You give a few facts, such as the air temperature and the relative humidity. You get other facts, such as the dew point. The Java package `com.ricemath.psychro` gives you 85 functions as normal static Java methods. It calls the same C library that the other languages use, so the answers are the same.

## Install

You need Java 22 or later and the C library `ricemath_psychro_capi` (the file `libricemath_psychro_capi.so` on Linux, `.dylib` on macOS, `ricemath_psychro_capi.dll` on Windows). The package uses the Foreign Function and Memory API of Java. It has no other dependency.

1. Put the compiled classes of `com.ricemath.psychro` on your class path.
2. Tell the package where the C library is. It looks in this order: the system property `ricemath.psychro.lib`, the environment variable `RICEMATH_PSYCHRO_LIB`, a copy packed in the jar, then the system library path.
3. Start Java with `--enable-native-access=ALL-UNNAMED`, so that Java does not warn about native access.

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

No function of the C library takes a callback or an array. These two functions of the C header have no Java method:

- `rm_psychro_error_kind`: it turns a status code into a kind. Java does this by itself and gives you an `ErrorKind`. A status code never goes back to you as a number.
- `rm_psychro_error_kind_name`: it gives the name of a kind. Use `ErrorKind.kindName()`.

The C function `rm_psychro_version` is the method `Psychro.version()`.

Each method uses its own memory for one call and frees it at the end. The methods are safe to call from many threads.

## Functions

Each function exists in the SI form (name ends with `Si`) and in the IP form (name ends with `Ip`), except the four temperature-scale functions. SI units are degrees Celsius, pascals, kilograms and metres. IP units are degrees Fahrenheit, psi, pounds and feet.

### `calcFromRelHumIp`

**In plain words:** Gives you the whole moist-air state in one call, when you know the temperature, the relative humidity and the pressure. Use it when you need many properties at once.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF.
- `relHum`: Relative humidity, fraction, in 1.
- `pressure`: Total (atmospheric) pressure, in psi.

**Result:**

- `humRatio`: Humidity ratio, mass of water per mass of dry air, in lb/lb.
- `tWetBulb`: Wet-bulb temperature, in degF.
- `tDewPoint`: Dew-point temperature, in degF.
- `vapPres`: Partial pressure of water vapour in moist air, in psi.
- `moistAirEnthalpy`: Enthalpy of moist air per mass of dry air, in Btu/lb.
- `moistAirVolume`: Specific volume of moist air per mass of dry air, in ft3/lb.
- `degreeOfSaturation`: Degree of saturation, humidity ratio over saturated humidity ratio, in 1.

### `calcFromRelHumSi`

**In plain words:** Gives you the whole moist-air state in one call, when you know the temperature, the relative humidity and the pressure. Use it when you need many properties at once.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC.
- `relHum`: Relative humidity, fraction, in 1.
- `pressure`: Total (atmospheric) pressure, in Pa.

**Result:**

- `humRatio`: Humidity ratio, mass of water per mass of dry air, in kg/kg.
- `tWetBulb`: Wet-bulb temperature, in degC.
- `tDewPoint`: Dew-point temperature, in degC.
- `vapPres`: Partial pressure of water vapour in moist air, in Pa.
- `moistAirEnthalpy`: Enthalpy of moist air per mass of dry air, in J/kg.
- `moistAirVolume`: Specific volume of moist air per mass of dry air, in m3/kg.
- `degreeOfSaturation`: Degree of saturation, humidity ratio over saturated humidity ratio, in 1.

### `calcFromTDewPointIp`

**In plain words:** Gives you the whole moist-air state in one call, when you know the temperature, the dew point and the pressure. Use it when you need many properties at once.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF.
- `tDewPoint`: Dew-point temperature, in degF.
- `pressure`: Total (atmospheric) pressure, in psi.

**Result:**

- `humRatio`: Humidity ratio, mass of water per mass of dry air, in lb/lb.
- `tWetBulb`: Wet-bulb temperature, in degF.
- `relHum`: Relative humidity, fraction, in 1.
- `vapPres`: Partial pressure of water vapour in moist air, in psi.
- `moistAirEnthalpy`: Enthalpy of moist air per mass of dry air, in Btu/lb.
- `moistAirVolume`: Specific volume of moist air per mass of dry air, in ft3/lb.
- `degreeOfSaturation`: Degree of saturation, humidity ratio over saturated humidity ratio, in 1.

### `calcFromTDewPointSi`

**In plain words:** Gives you the whole moist-air state in one call, when you know the temperature, the dew point and the pressure. Use it when you need many properties at once.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC.
- `tDewPoint`: Dew-point temperature, in degC.
- `pressure`: Total (atmospheric) pressure, in Pa.

**Result:**

- `humRatio`: Humidity ratio, mass of water per mass of dry air, in kg/kg.
- `tWetBulb`: Wet-bulb temperature, in degC.
- `relHum`: Relative humidity, fraction, in 1.
- `vapPres`: Partial pressure of water vapour in moist air, in Pa.
- `moistAirEnthalpy`: Enthalpy of moist air per mass of dry air, in J/kg.
- `moistAirVolume`: Specific volume of moist air per mass of dry air, in m3/kg.
- `degreeOfSaturation`: Degree of saturation, humidity ratio over saturated humidity ratio, in 1.

### `calcFromTWetBulbIp`

**In plain words:** Gives you the whole moist-air state in one call, when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you need many properties at once.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF.
- `tWetBulb`: Wet-bulb temperature, in degF.
- `pressure`: Total (atmospheric) pressure, in psi.

**Result:**

- `humRatio`: Humidity ratio, mass of water per mass of dry air, in lb/lb.
- `tDewPoint`: Dew-point temperature, in degF.
- `relHum`: Relative humidity, fraction, in 1.
- `vapPres`: Partial pressure of water vapour in moist air, in psi.
- `moistAirEnthalpy`: Enthalpy of moist air per mass of dry air, in Btu/lb.
- `moistAirVolume`: Specific volume of moist air per mass of dry air, in ft3/lb.
- `degreeOfSaturation`: Degree of saturation, humidity ratio over saturated humidity ratio, in 1.

### `calcFromTWetBulbSi`

**In plain words:** Gives you the whole moist-air state in one call, when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you need many properties at once.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC.
- `tWetBulb`: Wet-bulb temperature, in degC.
- `pressure`: Total (atmospheric) pressure, in Pa.

**Result:**

- `humRatio`: Humidity ratio, mass of water per mass of dry air, in kg/kg.
- `tDewPoint`: Dew-point temperature, in degC.
- `relHum`: Relative humidity, fraction, in 1.
- `vapPres`: Partial pressure of water vapour in moist air, in Pa.
- `moistAirEnthalpy`: Enthalpy of moist air per mass of dry air, in J/kg.
- `moistAirVolume`: Specific volume of moist air per mass of dry air, in m3/kg.
- `degreeOfSaturation`: Degree of saturation, humidity ratio over saturated humidity ratio, in 1.

### `degreeOfSaturationIp`

**In plain words:** Tells you how full of water the air is, compared with full air at the same temperature and pressure. The answer is 0 for dry air and 1 for full air.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF.
- `humRatio`: Humidity ratio, mass of water per mass of dry air, in lb/lb.
- `pressure`: Total (atmospheric) pressure, in psi.

**Result:**

- Degree of saturation, humidity ratio over saturated humidity ratio, in 1.

### `degreeOfSaturationSi`

**In plain words:** Tells you how full of water the air is, compared with full air at the same temperature and pressure. The answer is 0 for dry air and 1 for full air.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC.
- `humRatio`: Humidity ratio, mass of water per mass of dry air, in kg/kg.
- `pressure`: Total (atmospheric) pressure, in Pa.

**Result:**

- Degree of saturation, humidity ratio over saturated humidity ratio, in 1.

### `dryAirDensityIp`

**In plain words:** Tells you the mass of 1 m3 of dry air, at a temperature and a pressure. Use it to turn an air flow in volume into a flow in mass.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF.
- `pressure`: Total (atmospheric) pressure, in psi.

**Result:**

- Density of dry air, in lb/ft3.

### `dryAirDensitySi`

**In plain words:** Tells you the mass of 1 m3 of dry air, at a temperature and a pressure. Use it to turn an air flow in volume into a flow in mass.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC.
- `pressure`: Total (atmospheric) pressure, in Pa.

**Result:**

- Density of dry air, in kg/m3.

### `dryAirEnthalpyIp`

**In plain words:** Tells you the heat content of 1 kg of dry air at a temperature. Use it to size heating or cooling.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF.

**Result:**

- Enthalpy of dry air, in Btu/lb.

### `dryAirEnthalpySi`

**In plain words:** Tells you the heat content of 1 kg of dry air at a temperature. Use it to size heating or cooling.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC.

**Result:**

- Enthalpy of dry air, in J/kg.

### `dryAirVolumeIp`

**In plain words:** Tells you how much space 1 kg of dry air takes, at a temperature and a pressure. Use it to size fans and ducts.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF.
- `pressure`: Total (atmospheric) pressure, in psi.

**Result:**

- Specific volume of dry air, in ft3/lb.

### `dryAirVolumeSi`

**In plain words:** Tells you how much space 1 kg of dry air takes, at a temperature and a pressure. Use it to size fans and ducts.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC.
- `pressure`: Total (atmospheric) pressure, in Pa.

**Result:**

- Specific volume of dry air, in m3/kg.

### `humRatioFromEnthalpyAndTDryBulbIp`

**In plain words:** Tells you the humidity ratio when you know the heat content and the air temperature. Use it to undo a moist-air enthalpy calculation.

**Inputs:**

- `enthalpy`: Enthalpy of moist air per mass of dry air, in Btu/lb.
- `tDryBulb`: Dry-bulb temperature, in degF.

**Result:**

- Humidity ratio, mass of water per mass of dry air, in lb/lb.

### `humRatioFromEnthalpyAndTDryBulbSi`

**In plain words:** Tells you the humidity ratio when you know the heat content and the air temperature. Use it to undo a moist-air enthalpy calculation.

**Inputs:**

- `enthalpy`: Enthalpy of moist air per mass of dry air, in J/kg.
- `tDryBulb`: Dry-bulb temperature, in degC.

**Result:**

- Humidity ratio, mass of water per mass of dry air, in kg/kg.

### `humRatioFromRelHumIp`

**In plain words:** Tells you how many kg of water the air holds for each kg of dry air, when you know the temperature, the relative humidity and the pressure. Use it when a sensor gives relative humidity.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF.
- `relHum`: Relative humidity, fraction, in 1.
- `pressure`: Total (atmospheric) pressure, in psi.

**Result:**

- Humidity ratio, mass of water per mass of dry air, in lb/lb.

### `humRatioFromRelHumSi`

**In plain words:** Tells you how many kg of water the air holds for each kg of dry air, when you know the temperature, the relative humidity and the pressure. Use it when a sensor gives relative humidity.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC.
- `relHum`: Relative humidity, fraction, in 1.
- `pressure`: Total (atmospheric) pressure, in Pa.

**Result:**

- Humidity ratio, mass of water per mass of dry air, in kg/kg.

### `humRatioFromSpecificHumIp`

**In plain words:** Changes a specific humidity into a humidity ratio. Use it when your data counts water per kg of moist air.

**Inputs:**

- `specificHum`: Specific humidity, mass of water per mass of moist air, in lb/lb.

**Result:**

- Humidity ratio, mass of water per mass of dry air, in lb/lb.

### `humRatioFromSpecificHumSi`

**In plain words:** Changes a specific humidity into a humidity ratio. Use it when your data counts water per kg of moist air.

**Inputs:**

- `specificHum`: Specific humidity, mass of water per mass of moist air, in kg/kg.

**Result:**

- Humidity ratio, mass of water per mass of dry air, in kg/kg.

### `humRatioFromTDewPointIp`

**In plain words:** Tells you the humidity ratio of the air when you know its dew point and the pressure. Use it when a dew-point sensor is your source.

**Inputs:**

- `tDewPoint`: Dew-point temperature, in degF.
- `pressure`: Total (atmospheric) pressure, in psi.

**Result:**

- Humidity ratio, mass of water per mass of dry air, in lb/lb.

### `humRatioFromTDewPointSi`

**In plain words:** Tells you the humidity ratio of the air when you know its dew point and the pressure. Use it when a dew-point sensor is your source.

**Inputs:**

- `tDewPoint`: Dew-point temperature, in degC.
- `pressure`: Total (atmospheric) pressure, in Pa.

**Result:**

- Humidity ratio, mass of water per mass of dry air, in kg/kg.

### `humRatioFromTWetBulbIp`

**In plain words:** Tells you the humidity ratio when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF.
- `tWetBulb`: Wet-bulb temperature, in degF.
- `pressure`: Total (atmospheric) pressure, in psi.

**Result:**

- Humidity ratio, mass of water per mass of dry air, in lb/lb.

### `humRatioFromTWetBulbSi`

**In plain words:** Tells you the humidity ratio when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC.
- `tWetBulb`: Wet-bulb temperature, in degC.
- `pressure`: Total (atmospheric) pressure, in Pa.

**Result:**

- Humidity ratio, mass of water per mass of dry air, in kg/kg.

### `humRatioFromVapPresIp`

**In plain words:** Tells you how many kg of water the air holds for each kg of dry air, when you know the vapour pressure. Use it to move from a pressure view to a mass view.

**Inputs:**

- `vapPres`: Partial pressure of water vapour in moist air, in psi.
- `pressure`: Total (atmospheric) pressure, in psi.

**Result:**

- Humidity ratio, mass of water per mass of dry air, in lb/lb.

### `humRatioFromVapPresSi`

**In plain words:** Tells you how many kg of water the air holds for each kg of dry air, when you know the vapour pressure. Use it to move from a pressure view to a mass view.

**Inputs:**

- `vapPres`: Partial pressure of water vapour in moist air, in Pa.
- `pressure`: Total (atmospheric) pressure, in Pa.

**Result:**

- Humidity ratio, mass of water per mass of dry air, in kg/kg.

### `moistAirDensityIp`

**In plain words:** Tells you the mass of 1 m3 of moist air, water included. Use it to turn an air flow in volume into a flow in mass.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF.
- `humRatio`: Humidity ratio, mass of water per mass of dry air, in lb/lb.
- `pressure`: Total (atmospheric) pressure, in psi.

**Result:**

- Density of moist air (mass of dry air plus water per volume), in lb/ft3.

### `moistAirDensitySi`

**In plain words:** Tells you the mass of 1 m3 of moist air, water included. Use it to turn an air flow in volume into a flow in mass.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC.
- `humRatio`: Humidity ratio, mass of water per mass of dry air, in kg/kg.
- `pressure`: Total (atmospheric) pressure, in Pa.

**Result:**

- Density of moist air (mass of dry air plus water per volume), in kg/m3.

### `moistAirEnthalpyIp`

**In plain words:** Tells you the heat content of moist air, for each kg of dry air in it. Use it to size heating, cooling and drying.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF.
- `humRatio`: Humidity ratio, mass of water per mass of dry air, in lb/lb.

**Result:**

- Enthalpy of moist air per mass of dry air, in Btu/lb.

### `moistAirEnthalpySi`

**In plain words:** Tells you the heat content of moist air, for each kg of dry air in it. Use it to size heating, cooling and drying.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC.
- `humRatio`: Humidity ratio, mass of water per mass of dry air, in kg/kg.

**Result:**

- Enthalpy of moist air per mass of dry air, in J/kg.

### `moistAirVolumeIp`

**In plain words:** Tells you how much space moist air takes, for each kg of dry air in it. Use it to size fans and ducts.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF.
- `humRatio`: Humidity ratio, mass of water per mass of dry air, in lb/lb.
- `pressure`: Total (atmospheric) pressure, in psi.

**Result:**

- Specific volume of moist air per mass of dry air, in ft3/lb.

### `moistAirVolumeSi`

**In plain words:** Tells you how much space moist air takes, for each kg of dry air in it. Use it to size fans and ducts.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC.
- `humRatio`: Humidity ratio, mass of water per mass of dry air, in kg/kg.
- `pressure`: Total (atmospheric) pressure, in Pa.

**Result:**

- Specific volume of moist air per mass of dry air, in m3/kg.

### `relHumFromHumRatioIp`

**In plain words:** Tells you the relative humidity when you know how much water the air holds by mass. Use it to show a humidity that people know.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF.
- `humRatio`: Humidity ratio, mass of water per mass of dry air, in lb/lb.
- `pressure`: Total (atmospheric) pressure, in psi.

**Result:**

- Relative humidity, fraction, in 1.

### `relHumFromHumRatioSi`

**In plain words:** Tells you the relative humidity when you know how much water the air holds by mass. Use it to show a humidity that people know.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC.
- `humRatio`: Humidity ratio, mass of water per mass of dry air, in kg/kg.
- `pressure`: Total (atmospheric) pressure, in Pa.

**Result:**

- Relative humidity, fraction, in 1.

### `relHumFromTDewPointIp`

**In plain words:** Tells you the relative humidity when you know the air temperature and the dew point. Use it to turn a dew-point reading into a humidity that people know.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF.
- `tDewPoint`: Dew-point temperature, in degF.

**Result:**

- Relative humidity, fraction, in 1.

### `relHumFromTDewPointSi`

**In plain words:** Tells you the relative humidity when you know the air temperature and the dew point. Use it to turn a dew-point reading into a humidity that people know.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC.
- `tDewPoint`: Dew-point temperature, in degC.

**Result:**

- Relative humidity, fraction, in 1.

### `relHumFromTWetBulbIp`

**In plain words:** Tells you the relative humidity when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it with a wet-bulb thermometer.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF.
- `tWetBulb`: Wet-bulb temperature, in degF.
- `pressure`: Total (atmospheric) pressure, in psi.

**Result:**

- Relative humidity, fraction, in 1.

### `relHumFromTWetBulbSi`

**In plain words:** Tells you the relative humidity when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it with a wet-bulb thermometer.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC.
- `tWetBulb`: Wet-bulb temperature, in degC.
- `pressure`: Total (atmospheric) pressure, in Pa.

**Result:**

- Relative humidity, fraction, in 1.

### `relHumFromVapPresIp`

**In plain words:** Tells you how full of water the air is, as a fraction, when you know the vapour pressure. Use it to show a humidity that people know.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF.
- `vapPres`: Partial pressure of water vapour in moist air, in psi.

**Result:**

- Relative humidity, fraction, in 1.

### `relHumFromVapPresSi`

**In plain words:** Tells you how full of water the air is, as a fraction, when you know the vapour pressure. Use it to show a humidity that people know.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC.
- `vapPres`: Partial pressure of water vapour in moist air, in Pa.

**Result:**

- Relative humidity, fraction, in 1.

### `satAirEnthalpyIp`

**In plain words:** Tells you the heat content of air that is full of water, at a given temperature and pressure. Use it for cooling-coil and drying work.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF.
- `pressure`: Total (atmospheric) pressure, in psi.

**Result:**

- Enthalpy of saturated air per mass of dry air, in Btu/lb.

### `satAirEnthalpySi`

**In plain words:** Tells you the heat content of air that is full of water, at a given temperature and pressure. Use it for cooling-coil and drying work.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC.
- `pressure`: Total (atmospheric) pressure, in Pa.

**Result:**

- Enthalpy of saturated air per mass of dry air, in J/kg.

### `satHumRatioIp`

**In plain words:** Tells you the most water that air can carry, in kg per kg of dry air, at a given temperature and pressure. Use it to know when air is full.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF.
- `pressure`: Total (atmospheric) pressure, in psi.

**Result:**

- Humidity ratio of saturated air, in lb/lb.

### `satHumRatioSi`

**In plain words:** Tells you the most water that air can carry, in kg per kg of dry air, at a given temperature and pressure. Use it to know when air is full.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC.
- `pressure`: Total (atmospheric) pressure, in Pa.

**Result:**

- Humidity ratio of saturated air, in kg/kg.

### `satVapPresIp`

**In plain words:** Tells you the most water vapour that air can hold at a given temperature, written as a pressure. Use it as the base of most humidity work.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF.

**Result:**

- Saturation vapour pressure, in psi.

### `satVapPresSi`

**In plain words:** Tells you the most water vapour that air can hold at a given temperature, written as a pressure. Use it as the base of most humidity work.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC.

**Result:**

- Saturation vapour pressure, in Pa.

### `seaLevelPressureIp`

**In plain words:** Tells you what the pressure would be at sea level, when you know the pressure at your height. Use it to compare readings from places at different heights.

**Inputs:**

- `stationPressure`: Observed pressure at the station altitude, in psi.
- `altitude`: Altitude above sea level, in ft.
- `tDryBulb`: Dry-bulb temperature, in degF.

**Result:**

- Pressure reduced to sea level, in psi.

### `seaLevelPressureSi`

**In plain words:** Tells you what the pressure would be at sea level, when you know the pressure at your height. Use it to compare readings from places at different heights.

**Inputs:**

- `stationPressure`: Observed pressure at the station altitude, in Pa.
- `altitude`: Altitude above sea level, in m.
- `tDryBulb`: Dry-bulb temperature, in degC.

**Result:**

- Pressure reduced to sea level, in Pa.

### `specificHumFromHumRatioIp`

**In plain words:** Changes a humidity ratio into a specific humidity. The first counts water per kg of dry air. The second counts water per kg of moist air.

**Inputs:**

- `humRatio`: Humidity ratio, mass of water per mass of dry air, in lb/lb.

**Result:**

- Specific humidity, mass of water per mass of moist air, in lb/lb.

### `specificHumFromHumRatioSi`

**In plain words:** Changes a humidity ratio into a specific humidity. The first counts water per kg of dry air. The second counts water per kg of moist air.

**Inputs:**

- `humRatio`: Humidity ratio, mass of water per mass of dry air, in kg/kg.

**Result:**

- Specific humidity, mass of water per mass of moist air, in kg/kg.

### `standardAtmPressureIp`

**In plain words:** Tells you the air pressure of a standard atmosphere at a height above sea level. Use it when you have no barometer reading.

**Inputs:**

- `altitude`: Altitude above sea level, in ft.

**Result:**

- Pressure of the standard atmosphere at the altitude, in psi.

### `standardAtmPressureSi`

**In plain words:** Tells you the air pressure of a standard atmosphere at a height above sea level. Use it when you have no barometer reading.

**Inputs:**

- `altitude`: Altitude above sea level, in m.

**Result:**

- Pressure of the standard atmosphere at the altitude, in Pa.

### `standardAtmTemperatureIp`

**In plain words:** Tells you the air temperature of a standard atmosphere at a height above sea level. Use it as a default when you have no measured temperature.

**Inputs:**

- `altitude`: Altitude above sea level, in ft.

**Result:**

- Temperature of the standard atmosphere at the altitude, in degF.

### `standardAtmTemperatureSi`

**In plain words:** Tells you the air temperature of a standard atmosphere at a height above sea level. Use it as a default when you have no measured temperature.

**Inputs:**

- `altitude`: Altitude above sea level, in m.

**Result:**

- Temperature of the standard atmosphere at the altitude, in degC.

### `stationPressureIp`

**In plain words:** Tells you the pressure that a barometer shows at your height, when you know the sea-level pressure of a weather report. It is the reverse of `sea_level_pressure`.

**Inputs:**

- `seaLevelPressure`: Pressure reduced to sea level, in psi.
- `altitude`: Altitude above sea level, in ft.
- `tDryBulb`: Dry-bulb temperature, in degF.

**Result:**

- Observed pressure at the station altitude, in psi.

### `stationPressureSi`

**In plain words:** Tells you the pressure that a barometer shows at your height, when you know the sea-level pressure of a weather report. It is the reverse of `sea_level_pressure`.

**Inputs:**

- `seaLevelPressure`: Pressure reduced to sea level, in Pa.
- `altitude`: Altitude above sea level, in m.
- `tDryBulb`: Dry-bulb temperature, in degC.

**Result:**

- Observed pressure at the station altitude, in Pa.

### `tCelsiusFromTKelvinSi`

**In plain words:** Changes a temperature from kelvin to degrees Celsius. Use it to show an absolute temperature in a common scale.

**Inputs:**

- `tKelvin`: Temperature in kelvin, in K.

**Result:**

- Temperature in degrees Celsius, in degC.

### `tDewPointFromHumRatioIp`

**In plain words:** Tells you the dew point when you know how much water the air holds by mass. Use it when your data is a humidity ratio.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF.
- `humRatio`: Humidity ratio, mass of water per mass of dry air, in lb/lb.
- `pressure`: Total (atmospheric) pressure, in psi.

**Result:**

- Dew-point temperature, in degF.

### `tDewPointFromHumRatioSi`

**In plain words:** Tells you the dew point when you know how much water the air holds by mass. Use it when your data is a humidity ratio.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC.
- `humRatio`: Humidity ratio, mass of water per mass of dry air, in kg/kg.
- `pressure`: Total (atmospheric) pressure, in Pa.

**Result:**

- Dew-point temperature, in degC.

### `tDewPointFromRelHumIp`

**In plain words:** Tells you the temperature at which the air starts to drop water, when you know the temperature and the relative humidity. Use it to check if a wall or a pipe will get wet.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF.
- `relHum`: Relative humidity, fraction, in 1.

**Result:**

- Dew-point temperature, in degF.

### `tDewPointFromRelHumSi`

**In plain words:** Tells you the temperature at which the air starts to drop water, when you know the temperature and the relative humidity. Use it to check if a wall or a pipe will get wet.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC.
- `relHum`: Relative humidity, fraction, in 1.

**Result:**

- Dew-point temperature, in degC.

### `tDewPointFromTWetBulbIp`

**In plain words:** Tells you the dew point when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF.
- `tWetBulb`: Wet-bulb temperature, in degF.
- `pressure`: Total (atmospheric) pressure, in psi.

**Result:**

- Dew-point temperature, in degF.

### `tDewPointFromTWetBulbSi`

**In plain words:** Tells you the dew point when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC.
- `tWetBulb`: Wet-bulb temperature, in degC.
- `pressure`: Total (atmospheric) pressure, in Pa.

**Result:**

- Dew-point temperature, in degC.

### `tDewPointFromVapPresIp`

**In plain words:** Tells you the dew point when you know the vapour pressure. Use it when your data is a pressure of water vapour.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF.
- `vapPres`: Partial pressure of water vapour in moist air, in psi.

**Result:**

- Dew-point temperature, in degF.

### `tDewPointFromVapPresSi`

**In plain words:** Tells you the dew point when you know the vapour pressure. Use it when your data is a pressure of water vapour.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC.
- `vapPres`: Partial pressure of water vapour in moist air, in Pa.

**Result:**

- Dew-point temperature, in degC.

### `tDryBulbFromEnthalpyAndHumRatioIp`

**In plain words:** Tells you the air temperature when you know the heat content and the humidity ratio. Use it to undo a moist-air enthalpy calculation.

**Inputs:**

- `enthalpy`: Enthalpy of moist air per mass of dry air, in Btu/lb.
- `humRatio`: Humidity ratio, mass of water per mass of dry air, in lb/lb.

**Result:**

- Dry-bulb temperature, in degF.

### `tDryBulbFromEnthalpyAndHumRatioSi`

**In plain words:** Tells you the air temperature when you know the heat content and the humidity ratio. Use it to undo a moist-air enthalpy calculation.

**Inputs:**

- `enthalpy`: Enthalpy of moist air per mass of dry air, in J/kg.
- `humRatio`: Humidity ratio, mass of water per mass of dry air, in kg/kg.

**Result:**

- Dry-bulb temperature, in degC.

### `tDryBulbFromMoistAirVolumeAndHumRatioIp`

**In plain words:** Tells you the air temperature when you know the volume of the air and the humidity ratio. Use it to undo a moist-air volume calculation.

**Inputs:**

- `volume`: Specific volume of moist air per mass of dry air, in ft3/lb.
- `humRatio`: Humidity ratio, mass of water per mass of dry air, in lb/lb.
- `pressure`: Total (atmospheric) pressure, in psi.

**Result:**

- Dry-bulb temperature, in degF.

### `tDryBulbFromMoistAirVolumeAndHumRatioSi`

**In plain words:** Tells you the air temperature when you know the volume of the air and the humidity ratio. Use it to undo a moist-air volume calculation.

**Inputs:**

- `volume`: Specific volume of moist air per mass of dry air, in m3/kg.
- `humRatio`: Humidity ratio, mass of water per mass of dry air, in kg/kg.
- `pressure`: Total (atmospheric) pressure, in Pa.

**Result:**

- Dry-bulb temperature, in degC.

### `tFahrenheitFromTRankineIp`

**In plain words:** Changes a temperature from degrees Rankine to degrees Fahrenheit. Use it to show an absolute IP temperature in a common scale.

**Inputs:**

- `tRankine`: Temperature in degrees Rankine, in degR.

**Result:**

- Temperature in degrees Fahrenheit, in degF.

### `tKelvinFromTCelsiusSi`

**In plain words:** Changes a temperature from degrees Celsius to kelvin. Use it when a formula needs absolute temperature.

**Inputs:**

- `tCelsius`: Temperature in degrees Celsius, in degC.

**Result:**

- Temperature in kelvin, in K.

### `tRankineFromTFahrenheitIp`

**In plain words:** Changes a temperature from degrees Fahrenheit to degrees Rankine. Use it for work in inch-pound (IP) units.

**Inputs:**

- `tFahrenheit`: Temperature in degrees Fahrenheit, in degF.

**Result:**

- Temperature in degrees Rankine, in degR.

### `tWetBulbFromHumRatioIp`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know how much water the air holds by mass. Use it when your data is a humidity ratio.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF.
- `humRatio`: Humidity ratio, mass of water per mass of dry air, in lb/lb.
- `pressure`: Total (atmospheric) pressure, in psi.

**Result:**

- Wet-bulb temperature, in degF.

### `tWetBulbFromHumRatioSi`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know how much water the air holds by mass. Use it when your data is a humidity ratio.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC.
- `humRatio`: Humidity ratio, mass of water per mass of dry air, in kg/kg.
- `pressure`: Total (atmospheric) pressure, in Pa.

**Result:**

- Wet-bulb temperature, in degC.

### `tWetBulbFromRelHumIp`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know the temperature, the relative humidity and the pressure. Use it for cooling and heat-stress work.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF.
- `relHum`: Relative humidity, fraction, in 1.
- `pressure`: Total (atmospheric) pressure, in psi.

**Result:**

- Wet-bulb temperature, in degF.

### `tWetBulbFromRelHumSi`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know the temperature, the relative humidity and the pressure. Use it for cooling and heat-stress work.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC.
- `relHum`: Relative humidity, fraction, in 1.
- `pressure`: Total (atmospheric) pressure, in Pa.

**Result:**

- Wet-bulb temperature, in degC.

### `tWetBulbFromTDewPointIp`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know the dew point. Use it when a dew-point sensor is your source.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF.
- `tDewPoint`: Dew-point temperature, in degF.
- `pressure`: Total (atmospheric) pressure, in psi.

**Result:**

- Wet-bulb temperature, in degF.

### `tWetBulbFromTDewPointSi`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know the dew point. Use it when a dew-point sensor is your source.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC.
- `tDewPoint`: Dew-point temperature, in degC.
- `pressure`: Total (atmospheric) pressure, in Pa.

**Result:**

- Wet-bulb temperature, in degC.

### `vapPresFromHumRatioIp`

**In plain words:** Tells you the vapour pressure of the air when you know the humidity ratio and the air pressure. Use it to move from a mass view to a pressure view of the water.

**Inputs:**

- `humRatio`: Humidity ratio, mass of water per mass of dry air, in lb/lb.
- `pressure`: Total (atmospheric) pressure, in psi.

**Result:**

- Partial pressure of water vapour in moist air, in psi.

### `vapPresFromHumRatioSi`

**In plain words:** Tells you the vapour pressure of the air when you know the humidity ratio and the air pressure. Use it to move from a mass view to a pressure view of the water.

**Inputs:**

- `humRatio`: Humidity ratio, mass of water per mass of dry air, in kg/kg.
- `pressure`: Total (atmospheric) pressure, in Pa.

**Result:**

- Partial pressure of water vapour in moist air, in Pa.

### `vapPresFromRelHumIp`

**In plain words:** Tells you how much water vapour the air holds, as a pressure, when you know the temperature and the relative humidity. Use it when a sensor gives relative humidity.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF.
- `relHum`: Relative humidity, fraction, in 1.

**Result:**

- Partial pressure of water vapour in moist air, in psi.

### `vapPresFromRelHumSi`

**In plain words:** Tells you how much water vapour the air holds, as a pressure, when you know the temperature and the relative humidity. Use it when a sensor gives relative humidity.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC.
- `relHum`: Relative humidity, fraction, in 1.

**Result:**

- Partial pressure of water vapour in moist air, in Pa.

### `vapPresFromTDewPointIp`

**In plain words:** Tells you how much water vapour the air holds when you know its dew point. Use it when a dew-point sensor is your source.

**Inputs:**

- `tDewPoint`: Dew-point temperature, in degF.

**Result:**

- Partial pressure of water vapour in moist air, in psi.

### `vapPresFromTDewPointSi`

**In plain words:** Tells you how much water vapour the air holds when you know its dew point. Use it when a dew-point sensor is your source.

**Inputs:**

- `tDewPoint`: Dew-point temperature, in degC.

**Result:**

- Partial pressure of water vapour in moist air, in Pa.

### `vaporPressureDeficitIp`

**In plain words:** Tells you how much more water vapour the air could still take. Use it for plants, drying and other work where dryness of the air matters.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF.
- `humRatio`: Humidity ratio, mass of water per mass of dry air, in lb/lb.
- `pressure`: Total (atmospheric) pressure, in psi.

**Result:**

- Vapour pressure deficit, in psi.

### `vaporPressureDeficitSi`

**In plain words:** Tells you how much more water vapour the air could still take. Use it for plants, drying and other work where dryness of the air matters.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degC.
- `humRatio`: Humidity ratio, mass of water per mass of dry air, in kg/kg.
- `pressure`: Total (atmospheric) pressure, in Pa.

**Result:**

- Vapour pressure deficit, in Pa.

## Release notes

- 0.1.2: First Java package. It has every function of the C library as a static method, with double and float forms, and one exception class for errors.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-psychro/issues). The Java files are at <https://github.com/ricemath/ricemath-psychro/tree/main/java>.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-psychro/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-psychro/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
