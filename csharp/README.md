# psychro, for C# and .NET

**Languages:** [Rust](https://github.com/ricemath/ricemath-psychro/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-psychro/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-psychro/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-psychro/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-psychro/blob/main/docs/c-api.md) | [Ada](https://github.com/ricemath/ricemath-psychro/blob/main/docs/ada.md) | [Excel](https://github.com/ricemath/ricemath-psychro/blob/main/docs/excel.md) | [R](https://github.com/ricemath/ricemath-psychro/blob/main/r/README.md) | [COBOL](https://github.com/ricemath/ricemath-psychro/blob/main/cobol/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-psychro/blob/main/csharp/README.md) | [Perl](https://github.com/ricemath/ricemath-psychro/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-psychro/blob/main/java/README.md) | [Fortran](https://github.com/ricemath/ricemath-psychro/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-psychro/blob/main/docs/matlab.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#kotlin) | [PHP (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#vb)

## In plain words

Air always holds some water. This library does the sums about air and the water in it. These sums have the name psychrometrics. You give a few facts, such as the air temperature and the relative humidity. You get other facts, such as the dew point. The .NET assembly `RiceMath.Psychro` gives you the 45 functions of the library as normal static C# methods, in the SI and the IP form. It calls the same C library that the other languages use, so the answers are the same. It works from C#, F# and Visual Basic.

## Install

The package is not on NuGet yet. Until then, build it from the source. Run these steps in a copy of this repository:

1. Build the C library: `cargo build --release -p ricemath-psychro-capi`
2. Build the assembly: `dotnet build csharp/src/RiceMath.Psychro.csproj`
3. In your own project, run `dotnet add reference csharp/src/RiceMath.Psychro.csproj` (use the path of the copy).
4. Set the environment variable `RICEMATH_PSYCHRO_LIB` to the full path of the C library that step 1 made, in the folder `target/release/`.

When the package is on NuGet, this command installs it:

```text
dotnet add package RiceMath.Psychro
```

The package targets .NET 10 and has no other package to install. It holds the C library `ricemath_psychro_capi` for each of these platforms, in `runtimes/<platform>/native/`: linux-x64, linux-arm64, osx-x64, osx-arm64, win-x64 and win-arm64. Every one of these six platforms is built on a real runner. On any other platform, set the variable named below to a C library that you built.

The library finds the C library in this order:

1. The file that the environment variable `RICEMATH_PSYCHRO_LIB` names (the full path).
2. The file of the package, in the folder `runtimes/<platform>/native/` next to the assembly.
3. The system search path.

The file is `libricemath_psychro_capi.so` on Linux, `libricemath_psychro_capi.dylib` on macOS and `ricemath_psychro_capi.dll` on Windows. When none works, the exception says so and names the variable and the file.

## Example

```csharp
using System;
using System.Globalization;
using RiceMath.Psychro;

double kelvin = Psychro.TKelvinFromTCelsiusSi(25.0);
Console.WriteLine(kelvin.ToString("F2", CultureInfo.InvariantCulture) + " K");
```

Output:

```text
298.15 K
```

Each method has the `double` form. Where the C library also has a single-precision form, a method with the same name takes `float` arguments and returns `float`. Write `25.0` and not `25`: a call with only `int` arguments picks the `float` form.

A function that gives many values returns a `readonly record struct`, for example `CalcFromRelHumResult`. Read a value with its name, such as `result.TWetBulb`.

The same call in F#:

```fsharp
open RiceMath.Psychro

let kelvin = Psychro.TKelvinFromTCelsiusSi(25.0)
printfn "%.2f K" kelvin
```

Output:

```text
298.15 K
```

The same call in Visual Basic:

```vb
Imports RiceMath.Psychro

Module Example
    Sub Main()
        Dim kelvin As Double = Psychro.TKelvinFromTCelsiusSi(25.0)
        Console.WriteLine(kelvin.ToString("F2", Globalization.CultureInfo.InvariantCulture) & " K")
    End Sub
End Module
```

Output:

```text
298.15 K
```

## How to read an error

When the C library rejects an input, the method throws `PsychroException`. The program does not stop. The exception has these members: `Kind` (a `PsychroErrorKind`: `OutOfRange`, `InconsistentInputs`, `NoConvergence`, `NonFinite`, `NullOutput` or `Unknown`), `KindName`, `Function`, `InputIndex` and `InputName`. A status code of the C library never goes back to you as a number.

```csharp
try
{
    Psychro.HumRatioFromRelHumSi(20.0, 2.0, 101325.0);
}
catch (PsychroException e)
{
    Console.WriteLine(e.Message);
}
```

Output:

```text
out_of_range in hum_ratio_from_rel_hum_si: input rel_hum (number 1)
```

The relative humidity must be from 0 to 1, so 2.0 is out of range. The input number counts from 0.

## Functions the C# assembly does not offer

These two functions of the plain C header have no C# method:

- `rm_psychro_error_kind`: it turns a status code into a kind. The assembly does this by itself and gives you a `PsychroErrorKind`.
- `rm_psychro_error_kind_name`: it gives the name of a kind. Use `PsychroException.KindName`.

The C function `rm_psychro_version` is the method `Psychro.Version()`. It takes no input and gives the version text of the C library.

The batch functions of the C header take arrays of numbers and give arrays of values and status codes. This assembly has no method for them yet, so no method takes a `ReadOnlySpan` or a delegate. These are the batch functions:

- `rm_psychro_dry_air_density_si_batch`
- `rm_psychro_dry_air_density_si_f32_batch`
- `rm_psychro_dry_air_density_ip_batch`
- `rm_psychro_dry_air_density_ip_f32_batch`
- `rm_psychro_hum_ratio_from_vap_pres_si_batch`
- `rm_psychro_hum_ratio_from_vap_pres_si_f32_batch`
- `rm_psychro_hum_ratio_from_vap_pres_ip_batch`
- `rm_psychro_hum_ratio_from_vap_pres_ip_f32_batch`
- `rm_psychro_moist_air_density_si_batch`
- `rm_psychro_moist_air_density_si_f32_batch`
- `rm_psychro_moist_air_density_ip_batch`
- `rm_psychro_moist_air_density_ip_f32_batch`
- `rm_psychro_moist_air_enthalpy_si_batch`
- `rm_psychro_moist_air_enthalpy_si_f32_batch`
- `rm_psychro_moist_air_enthalpy_ip_batch`
- `rm_psychro_moist_air_enthalpy_ip_f32_batch`
- `rm_psychro_moist_air_volume_si_batch`
- `rm_psychro_moist_air_volume_si_f32_batch`
- `rm_psychro_moist_air_volume_ip_batch`
- `rm_psychro_moist_air_volume_ip_f32_batch`
- `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_batch`
- `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_f32_batch`
- `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_batch`
- `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_f32_batch`

The C header has no function that takes a callback. The measured-input functions of the second header, `ricemath_psychro_uncertain.h`, are not in this assembly.

The methods are safe to call from many threads.

## Numbers with an uncertainty

Plain calls do not change. To add an uncertainty, give each input as a `Measured(value, stdDev)`, in the order of the plain method. The standard deviation has the unit of its input. For a temperature it is a difference. Use `Measured.Exact(x)` for an exact input.

| Plain call | Call with uncertainty |
| --- | --- |
| `Psychro.SatVapPresSi(25.0)` | `Psychro.SatVapPresSi(new Measured(25.0, 0.1))` |

```csharp
var t = new Measured(25.0, 0.1);
MeasuredResult p = Psychro.SatVapPresSi(t);
Console.WriteLine($"{p.Value:F3} +/- {p.StdDev:F3} Pa");
```

Output:

```text
3169.216 +/- 18.893 Pa
```

`Value` has the same bits as the plain result. `Gradient` holds the partial derivatives in input order. A method that gives many values returns a record, for example `CalcFromRelHumMeasured`, with one `MeasuredResult` for each value.

A `near_limit` warning means that the nominal value plus or minus two standard deviations leaves the range of an input. The result is complete, and the warning names the input. `ToString()` shows it.

```csharp
MeasuredResult w = Psychro.HumRatioFromRelHumSi(t, new Measured(0.995, 0.01), Measured.Exact(101325.0));
Console.WriteLine($"{w.Value:F6} +/- {w.StdDev:F6} kg/kg");
Console.WriteLine(w.Warnings[0]);
```

Output:

```text
0.019977 +/- 0.000241 kg/kg
near_limit in hum_ratio_from_rel_hum_si: input rel_hum, output hum_ratio
```

At a formula seam with a large jump an output is unavailable. Test `IsAvailable` first: to read `Value`, `StdDev` or `Gradient` of an unavailable output throws `PsychroException` (kind `Unavailable`) with the reason. A bad standard deviation (negative, infinite or NaN) throws `PsychroException` with kind `BadStdDev`. The method with the ending `Propagate` takes spans of values and standard deviations, and an optional row-major correlation matrix. It calls the C functions with `_propagate` at the end.

Plain calls do not change.

## Functions

Each function exists in the SI form (name ends with `Si`) and in the IP form (name ends with `Ip`), except the four temperature-scale functions. SI units are degrees Celsius, pascals, kilograms and metres. IP units are degrees Fahrenheit, psi, pounds and feet.

### `CalcFromRelHum`

**In plain words:** Gives you the whole moist-air state in one call, when you know the temperature, the relative humidity and the pressure. Use it when you need many properties at once.

**Methods:** `CalcFromRelHumIp` and `CalcFromRelHumSi`. Each has a `float` form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF (IP) or degC (SI).
- `relHum`: Relative humidity, fraction, in 1.
- `pressure`: Total (atmospheric) pressure, in psi (IP) or Pa (SI).

**Result:**

- `HumRatio`: Humidity ratio, mass of water per mass of dry air, in lb/lb (IP) or kg/kg (SI).
- `TWetBulb`: Wet-bulb temperature, in degF (IP) or degC (SI).
- `TDewPoint`: Dew-point temperature, in degF (IP) or degC (SI).
- `VapPres`: Partial pressure of water vapour in moist air, in psi (IP) or Pa (SI).
- `MoistAirEnthalpy`: Enthalpy of moist air per mass of dry air, in Btu/lb (IP) or J/kg (SI).
- `MoistAirVolume`: Specific volume of moist air per mass of dry air, in ft3/lb (IP) or m3/kg (SI).
- `DegreeOfSaturation`: Degree of saturation, humidity ratio over saturated humidity ratio, in 1.

### `CalcFromTDewPoint`

**In plain words:** Gives you the whole moist-air state in one call, when you know the temperature, the dew point and the pressure. Use it when you need many properties at once.

**Methods:** `CalcFromTDewPointIp` and `CalcFromTDewPointSi`. Each has a `float` form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF (IP) or degC (SI).
- `tDewPoint`: Dew-point temperature, in degF (IP) or degC (SI).
- `pressure`: Total (atmospheric) pressure, in psi (IP) or Pa (SI).

**Result:**

- `HumRatio`: Humidity ratio, mass of water per mass of dry air, in lb/lb (IP) or kg/kg (SI).
- `TWetBulb`: Wet-bulb temperature, in degF (IP) or degC (SI).
- `RelHum`: Relative humidity, fraction, in 1.
- `VapPres`: Partial pressure of water vapour in moist air, in psi (IP) or Pa (SI).
- `MoistAirEnthalpy`: Enthalpy of moist air per mass of dry air, in Btu/lb (IP) or J/kg (SI).
- `MoistAirVolume`: Specific volume of moist air per mass of dry air, in ft3/lb (IP) or m3/kg (SI).
- `DegreeOfSaturation`: Degree of saturation, humidity ratio over saturated humidity ratio, in 1.

### `CalcFromTWetBulb`

**In plain words:** Gives you the whole moist-air state in one call, when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you need many properties at once.

**Methods:** `CalcFromTWetBulbIp` and `CalcFromTWetBulbSi`. Each has a `float` form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF (IP) or degC (SI).
- `tWetBulb`: Wet-bulb temperature, in degF (IP) or degC (SI).
- `pressure`: Total (atmospheric) pressure, in psi (IP) or Pa (SI).

**Result:**

- `HumRatio`: Humidity ratio, mass of water per mass of dry air, in lb/lb (IP) or kg/kg (SI).
- `TDewPoint`: Dew-point temperature, in degF (IP) or degC (SI).
- `RelHum`: Relative humidity, fraction, in 1.
- `VapPres`: Partial pressure of water vapour in moist air, in psi (IP) or Pa (SI).
- `MoistAirEnthalpy`: Enthalpy of moist air per mass of dry air, in Btu/lb (IP) or J/kg (SI).
- `MoistAirVolume`: Specific volume of moist air per mass of dry air, in ft3/lb (IP) or m3/kg (SI).
- `DegreeOfSaturation`: Degree of saturation, humidity ratio over saturated humidity ratio, in 1.

### `DegreeOfSaturation`

**In plain words:** Tells you how full of water the air is, compared with full air at the same temperature and pressure. The answer is 0 for dry air and 1 for full air.

**Methods:** `DegreeOfSaturationIp` and `DegreeOfSaturationSi`. Each has a `float` form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF (IP) or degC (SI).
- `humRatio`: Humidity ratio, mass of water per mass of dry air, in lb/lb (IP) or kg/kg (SI).
- `pressure`: Total (atmospheric) pressure, in psi (IP) or Pa (SI).

**Result:**

- Degree of saturation, humidity ratio over saturated humidity ratio, in 1.

### `DryAirDensity`

**In plain words:** Tells you the mass of 1 m3 of dry air, at a temperature and a pressure. Use it to turn an air flow in volume into a flow in mass.

**Methods:** `DryAirDensityIp` and `DryAirDensitySi`. Each has a `float` form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF (IP) or degC (SI).
- `pressure`: Total (atmospheric) pressure, in psi (IP) or Pa (SI).

**Result:**

- Density of dry air, in lb/ft3 (IP) or kg/m3 (SI).

### `DryAirEnthalpy`

**In plain words:** Tells you the heat content of 1 kg of dry air at a temperature. Use it to size heating or cooling.

**Methods:** `DryAirEnthalpyIp` and `DryAirEnthalpySi`. Each has a `float` form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF (IP) or degC (SI).

**Result:**

- Enthalpy of dry air, in Btu/lb (IP) or J/kg (SI).

### `DryAirVolume`

**In plain words:** Tells you how much space 1 kg of dry air takes, at a temperature and a pressure. Use it to size fans and ducts.

**Methods:** `DryAirVolumeIp` and `DryAirVolumeSi`. Each has a `float` form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF (IP) or degC (SI).
- `pressure`: Total (atmospheric) pressure, in psi (IP) or Pa (SI).

**Result:**

- Specific volume of dry air, in ft3/lb (IP) or m3/kg (SI).

### `HumRatioFromEnthalpyAndTDryBulb`

**In plain words:** Tells you the humidity ratio when you know the heat content and the air temperature. Use it to undo a moist-air enthalpy calculation.

**Methods:** `HumRatioFromEnthalpyAndTDryBulbIp` and `HumRatioFromEnthalpyAndTDryBulbSi`. Each has a `float` form with the same name.

**Inputs:**

- `enthalpy`: Enthalpy of moist air per mass of dry air, in Btu/lb (IP) or J/kg (SI).
- `tDryBulb`: Dry-bulb temperature, in degF (IP) or degC (SI).

**Result:**

- Humidity ratio, mass of water per mass of dry air, in lb/lb (IP) or kg/kg (SI).

### `HumRatioFromRelHum`

**In plain words:** Tells you how many kg of water the air holds for each kg of dry air, when you know the temperature, the relative humidity and the pressure. Use it when a sensor gives relative humidity.

**Methods:** `HumRatioFromRelHumIp` and `HumRatioFromRelHumSi`. Each has a `float` form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF (IP) or degC (SI).
- `relHum`: Relative humidity, fraction, in 1.
- `pressure`: Total (atmospheric) pressure, in psi (IP) or Pa (SI).

**Result:**

- Humidity ratio, mass of water per mass of dry air, in lb/lb (IP) or kg/kg (SI).

### `HumRatioFromSpecificHum`

**In plain words:** Changes a specific humidity into a humidity ratio. Use it when your data counts water per kg of moist air.

**Methods:** `HumRatioFromSpecificHumIp` and `HumRatioFromSpecificHumSi`. Each has a `float` form with the same name.

**Inputs:**

- `specificHum`: Specific humidity, mass of water per mass of moist air, in lb/lb (IP) or kg/kg (SI).

**Result:**

- Humidity ratio, mass of water per mass of dry air, in lb/lb (IP) or kg/kg (SI).

### `HumRatioFromTDewPoint`

**In plain words:** Tells you the humidity ratio of the air when you know its dew point and the pressure. Use it when a dew-point sensor is your source.

**Methods:** `HumRatioFromTDewPointIp` and `HumRatioFromTDewPointSi`. Each has a `float` form with the same name.

**Inputs:**

- `tDewPoint`: Dew-point temperature, in degF (IP) or degC (SI).
- `pressure`: Total (atmospheric) pressure, in psi (IP) or Pa (SI).

**Result:**

- Humidity ratio, mass of water per mass of dry air, in lb/lb (IP) or kg/kg (SI).

### `HumRatioFromTWetBulb`

**In plain words:** Tells you the humidity ratio when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

**Methods:** `HumRatioFromTWetBulbIp` and `HumRatioFromTWetBulbSi`. Each has a `float` form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF (IP) or degC (SI).
- `tWetBulb`: Wet-bulb temperature, in degF (IP) or degC (SI).
- `pressure`: Total (atmospheric) pressure, in psi (IP) or Pa (SI).

**Result:**

- Humidity ratio, mass of water per mass of dry air, in lb/lb (IP) or kg/kg (SI).

### `HumRatioFromVapPres`

**In plain words:** Tells you how many kg of water the air holds for each kg of dry air, when you know the vapour pressure. Use it to move from a pressure view to a mass view.

**Methods:** `HumRatioFromVapPresIp` and `HumRatioFromVapPresSi`. Each has a `float` form with the same name.

**Inputs:**

- `vapPres`: Partial pressure of water vapour in moist air, in psi (IP) or Pa (SI).
- `pressure`: Total (atmospheric) pressure, in psi (IP) or Pa (SI).

**Result:**

- Humidity ratio, mass of water per mass of dry air, in lb/lb (IP) or kg/kg (SI).

### `MoistAirDensity`

**In plain words:** Tells you the mass of 1 m3 of moist air, water included. Use it to turn an air flow in volume into a flow in mass.

**Methods:** `MoistAirDensityIp` and `MoistAirDensitySi`. Each has a `float` form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF (IP) or degC (SI).
- `humRatio`: Humidity ratio, mass of water per mass of dry air, in lb/lb (IP) or kg/kg (SI).
- `pressure`: Total (atmospheric) pressure, in psi (IP) or Pa (SI).

**Result:**

- Density of moist air (mass of dry air plus water per volume), in lb/ft3 (IP) or kg/m3 (SI).

### `MoistAirEnthalpy`

**In plain words:** Tells you the heat content of moist air, for each kg of dry air in it. Use it to size heating, cooling and drying.

**Methods:** `MoistAirEnthalpyIp` and `MoistAirEnthalpySi`. Each has a `float` form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF (IP) or degC (SI).
- `humRatio`: Humidity ratio, mass of water per mass of dry air, in lb/lb (IP) or kg/kg (SI).

**Result:**

- Enthalpy of moist air per mass of dry air, in Btu/lb (IP) or J/kg (SI).

### `MoistAirVolume`

**In plain words:** Tells you how much space moist air takes, for each kg of dry air in it. Use it to size fans and ducts.

**Methods:** `MoistAirVolumeIp` and `MoistAirVolumeSi`. Each has a `float` form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF (IP) or degC (SI).
- `humRatio`: Humidity ratio, mass of water per mass of dry air, in lb/lb (IP) or kg/kg (SI).
- `pressure`: Total (atmospheric) pressure, in psi (IP) or Pa (SI).

**Result:**

- Specific volume of moist air per mass of dry air, in ft3/lb (IP) or m3/kg (SI).

### `RelHumFromHumRatio`

**In plain words:** Tells you the relative humidity when you know how much water the air holds by mass. Use it to show a humidity that people know.

**Methods:** `RelHumFromHumRatioIp` and `RelHumFromHumRatioSi`. Each has a `float` form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF (IP) or degC (SI).
- `humRatio`: Humidity ratio, mass of water per mass of dry air, in lb/lb (IP) or kg/kg (SI).
- `pressure`: Total (atmospheric) pressure, in psi (IP) or Pa (SI).

**Result:**

- Relative humidity, fraction, in 1.

### `RelHumFromTDewPoint`

**In plain words:** Tells you the relative humidity when you know the air temperature and the dew point. Use it to turn a dew-point reading into a humidity that people know.

**Methods:** `RelHumFromTDewPointIp` and `RelHumFromTDewPointSi`. Each has a `float` form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF (IP) or degC (SI).
- `tDewPoint`: Dew-point temperature, in degF (IP) or degC (SI).

**Result:**

- Relative humidity, fraction, in 1.

### `RelHumFromTWetBulb`

**In plain words:** Tells you the relative humidity when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it with a wet-bulb thermometer.

**Methods:** `RelHumFromTWetBulbIp` and `RelHumFromTWetBulbSi`. Each has a `float` form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF (IP) or degC (SI).
- `tWetBulb`: Wet-bulb temperature, in degF (IP) or degC (SI).
- `pressure`: Total (atmospheric) pressure, in psi (IP) or Pa (SI).

**Result:**

- Relative humidity, fraction, in 1.

### `RelHumFromVapPres`

**In plain words:** Tells you how full of water the air is, as a fraction, when you know the vapour pressure. Use it to show a humidity that people know.

**Methods:** `RelHumFromVapPresIp` and `RelHumFromVapPresSi`. Each has a `float` form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF (IP) or degC (SI).
- `vapPres`: Partial pressure of water vapour in moist air, in psi (IP) or Pa (SI).

**Result:**

- Relative humidity, fraction, in 1.

### `SatAirEnthalpy`

**In plain words:** Tells you the heat content of air that is full of water, at a given temperature and pressure. Use it for cooling-coil and drying work.

**Methods:** `SatAirEnthalpyIp` and `SatAirEnthalpySi`. Each has a `float` form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF (IP) or degC (SI).
- `pressure`: Total (atmospheric) pressure, in psi (IP) or Pa (SI).

**Result:**

- Enthalpy of saturated air per mass of dry air, in Btu/lb (IP) or J/kg (SI).

### `SatHumRatio`

**In plain words:** Tells you the most water that air can carry, in kg per kg of dry air, at a given temperature and pressure. Use it to know when air is full.

**Methods:** `SatHumRatioIp` and `SatHumRatioSi`. Each has a `float` form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF (IP) or degC (SI).
- `pressure`: Total (atmospheric) pressure, in psi (IP) or Pa (SI).

**Result:**

- Humidity ratio of saturated air, in lb/lb (IP) or kg/kg (SI).

### `SatVapPres`

**In plain words:** Tells you the most water vapour that air can hold at a given temperature, written as a pressure. Use it as the base of most humidity work.

**Methods:** `SatVapPresIp` and `SatVapPresSi`. Each has a `float` form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF (IP) or degC (SI).

**Result:**

- Saturation vapour pressure, in psi (IP) or Pa (SI).

### `SeaLevelPressure`

**In plain words:** Tells you what the pressure would be at sea level, when you know the pressure at your height. Use it to compare readings from places at different heights.

**Methods:** `SeaLevelPressureIp` and `SeaLevelPressureSi`. Each has a `float` form with the same name.

**Inputs:**

- `stationPressure`: Observed pressure at the station altitude, in psi (IP) or Pa (SI).
- `altitude`: Altitude above sea level, in ft (IP) or m (SI).
- `tDryBulb`: Dry-bulb temperature, in degF (IP) or degC (SI).

**Result:**

- Pressure reduced to sea level, in psi (IP) or Pa (SI).

### `SpecificHumFromHumRatio`

**In plain words:** Changes a humidity ratio into a specific humidity. The first counts water per kg of dry air. The second counts water per kg of moist air.

**Methods:** `SpecificHumFromHumRatioIp` and `SpecificHumFromHumRatioSi`. Each has a `float` form with the same name.

**Inputs:**

- `humRatio`: Humidity ratio, mass of water per mass of dry air, in lb/lb (IP) or kg/kg (SI).

**Result:**

- Specific humidity, mass of water per mass of moist air, in lb/lb (IP) or kg/kg (SI).

### `StandardAtmPressure`

**In plain words:** Tells you the air pressure of a standard atmosphere at a height above sea level. Use it when you have no barometer reading.

**Methods:** `StandardAtmPressureIp` and `StandardAtmPressureSi`. Each has a `float` form with the same name.

**Inputs:**

- `altitude`: Altitude above sea level, in ft (IP) or m (SI).

**Result:**

- Pressure of the standard atmosphere at the altitude, in psi (IP) or Pa (SI).

### `StandardAtmTemperature`

**In plain words:** Tells you the air temperature of a standard atmosphere at a height above sea level. Use it as a default when you have no measured temperature.

**Methods:** `StandardAtmTemperatureIp` and `StandardAtmTemperatureSi`. Each has a `float` form with the same name.

**Inputs:**

- `altitude`: Altitude above sea level, in ft (IP) or m (SI).

**Result:**

- Temperature of the standard atmosphere at the altitude, in degF (IP) or degC (SI).

### `StationPressure`

**In plain words:** Tells you the pressure that a barometer shows at your height, when you know the sea-level pressure of a weather report. It is the reverse of `sea_level_pressure`.

**Methods:** `StationPressureIp` and `StationPressureSi`. Each has a `float` form with the same name.

**Inputs:**

- `seaLevelPressure`: Pressure reduced to sea level, in psi (IP) or Pa (SI).
- `altitude`: Altitude above sea level, in ft (IP) or m (SI).
- `tDryBulb`: Dry-bulb temperature, in degF (IP) or degC (SI).

**Result:**

- Observed pressure at the station altitude, in psi (IP) or Pa (SI).

### `TCelsiusFromTKelvin`

**In plain words:** Changes a temperature from kelvin to degrees Celsius. Use it to show an absolute temperature in a common scale.

**Methods:** `TCelsiusFromTKelvinSi`. Each has a `float` form with the same name.

**Inputs:**

- `tKelvin`: Temperature in kelvin, in K.

**Result:**

- Temperature in degrees Celsius, in degC.

### `TDewPointFromHumRatio`

**In plain words:** Tells you the dew point when you know how much water the air holds by mass. Use it when your data is a humidity ratio.

**Methods:** `TDewPointFromHumRatioIp` and `TDewPointFromHumRatioSi`. Each has a `float` form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF (IP) or degC (SI).
- `humRatio`: Humidity ratio, mass of water per mass of dry air, in lb/lb (IP) or kg/kg (SI).
- `pressure`: Total (atmospheric) pressure, in psi (IP) or Pa (SI).

**Result:**

- Dew-point temperature, in degF (IP) or degC (SI).

### `TDewPointFromRelHum`

**In plain words:** Tells you the temperature at which the air starts to drop water, when you know the temperature and the relative humidity. Use it to check if a wall or a pipe will get wet.

**Methods:** `TDewPointFromRelHumIp` and `TDewPointFromRelHumSi`. Each has a `float` form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF (IP) or degC (SI).
- `relHum`: Relative humidity, fraction, in 1.

**Result:**

- Dew-point temperature, in degF (IP) or degC (SI).

### `TDewPointFromTWetBulb`

**In plain words:** Tells you the dew point when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

**Methods:** `TDewPointFromTWetBulbIp` and `TDewPointFromTWetBulbSi`. Each has a `float` form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF (IP) or degC (SI).
- `tWetBulb`: Wet-bulb temperature, in degF (IP) or degC (SI).
- `pressure`: Total (atmospheric) pressure, in psi (IP) or Pa (SI).

**Result:**

- Dew-point temperature, in degF (IP) or degC (SI).

### `TDewPointFromVapPres`

**In plain words:** Tells you the dew point when you know the vapour pressure. Use it when your data is a pressure of water vapour.

**Methods:** `TDewPointFromVapPresIp` and `TDewPointFromVapPresSi`. Each has a `float` form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF (IP) or degC (SI).
- `vapPres`: Partial pressure of water vapour in moist air, in psi (IP) or Pa (SI).

**Result:**

- Dew-point temperature, in degF (IP) or degC (SI).

### `TDryBulbFromEnthalpyAndHumRatio`

**In plain words:** Tells you the air temperature when you know the heat content and the humidity ratio. Use it to undo a moist-air enthalpy calculation.

**Methods:** `TDryBulbFromEnthalpyAndHumRatioIp` and `TDryBulbFromEnthalpyAndHumRatioSi`. Each has a `float` form with the same name.

**Inputs:**

- `enthalpy`: Enthalpy of moist air per mass of dry air, in Btu/lb (IP) or J/kg (SI).
- `humRatio`: Humidity ratio, mass of water per mass of dry air, in lb/lb (IP) or kg/kg (SI).

**Result:**

- Dry-bulb temperature, in degF (IP) or degC (SI).

### `TDryBulbFromMoistAirVolumeAndHumRatio`

**In plain words:** Tells you the air temperature when you know the volume of the air and the humidity ratio. Use it to undo a moist-air volume calculation.

**Methods:** `TDryBulbFromMoistAirVolumeAndHumRatioIp` and `TDryBulbFromMoistAirVolumeAndHumRatioSi`. Each has a `float` form with the same name.

**Inputs:**

- `volume`: Specific volume of moist air per mass of dry air, in ft3/lb (IP) or m3/kg (SI).
- `humRatio`: Humidity ratio, mass of water per mass of dry air, in lb/lb (IP) or kg/kg (SI).
- `pressure`: Total (atmospheric) pressure, in psi (IP) or Pa (SI).

**Result:**

- Dry-bulb temperature, in degF (IP) or degC (SI).

### `TFahrenheitFromTRankine`

**In plain words:** Changes a temperature from degrees Rankine to degrees Fahrenheit. Use it to show an absolute IP temperature in a common scale.

**Methods:** `TFahrenheitFromTRankineIp`. Each has a `float` form with the same name.

**Inputs:**

- `tRankine`: Temperature in degrees Rankine, in degR.

**Result:**

- Temperature in degrees Fahrenheit, in degF.

### `TKelvinFromTCelsius`

**In plain words:** Changes a temperature from degrees Celsius to kelvin. Use it when a formula needs absolute temperature.

**Methods:** `TKelvinFromTCelsiusSi`. Each has a `float` form with the same name.

**Inputs:**

- `tCelsius`: Temperature in degrees Celsius, in degC.

**Result:**

- Temperature in kelvin, in K.

### `TRankineFromTFahrenheit`

**In plain words:** Changes a temperature from degrees Fahrenheit to degrees Rankine. Use it for work in inch-pound (IP) units.

**Methods:** `TRankineFromTFahrenheitIp`. Each has a `float` form with the same name.

**Inputs:**

- `tFahrenheit`: Temperature in degrees Fahrenheit, in degF.

**Result:**

- Temperature in degrees Rankine, in degR.

### `TWetBulbFromHumRatio`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know how much water the air holds by mass. Use it when your data is a humidity ratio.

**Methods:** `TWetBulbFromHumRatioIp` and `TWetBulbFromHumRatioSi`. Each has a `float` form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF (IP) or degC (SI).
- `humRatio`: Humidity ratio, mass of water per mass of dry air, in lb/lb (IP) or kg/kg (SI).
- `pressure`: Total (atmospheric) pressure, in psi (IP) or Pa (SI).

**Result:**

- Wet-bulb temperature, in degF (IP) or degC (SI).

### `TWetBulbFromRelHum`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know the temperature, the relative humidity and the pressure. Use it for cooling and heat-stress work.

**Methods:** `TWetBulbFromRelHumIp` and `TWetBulbFromRelHumSi`. Each has a `float` form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF (IP) or degC (SI).
- `relHum`: Relative humidity, fraction, in 1.
- `pressure`: Total (atmospheric) pressure, in psi (IP) or Pa (SI).

**Result:**

- Wet-bulb temperature, in degF (IP) or degC (SI).

### `TWetBulbFromTDewPoint`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know the dew point. Use it when a dew-point sensor is your source.

**Methods:** `TWetBulbFromTDewPointIp` and `TWetBulbFromTDewPointSi`. Each has a `float` form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF (IP) or degC (SI).
- `tDewPoint`: Dew-point temperature, in degF (IP) or degC (SI).
- `pressure`: Total (atmospheric) pressure, in psi (IP) or Pa (SI).

**Result:**

- Wet-bulb temperature, in degF (IP) or degC (SI).

### `VapPresFromHumRatio`

**In plain words:** Tells you the vapour pressure of the air when you know the humidity ratio and the air pressure. Use it to move from a mass view to a pressure view of the water.

**Methods:** `VapPresFromHumRatioIp` and `VapPresFromHumRatioSi`. Each has a `float` form with the same name.

**Inputs:**

- `humRatio`: Humidity ratio, mass of water per mass of dry air, in lb/lb (IP) or kg/kg (SI).
- `pressure`: Total (atmospheric) pressure, in psi (IP) or Pa (SI).

**Result:**

- Partial pressure of water vapour in moist air, in psi (IP) or Pa (SI).

### `VapPresFromRelHum`

**In plain words:** Tells you how much water vapour the air holds, as a pressure, when you know the temperature and the relative humidity. Use it when a sensor gives relative humidity.

**Methods:** `VapPresFromRelHumIp` and `VapPresFromRelHumSi`. Each has a `float` form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF (IP) or degC (SI).
- `relHum`: Relative humidity, fraction, in 1.

**Result:**

- Partial pressure of water vapour in moist air, in psi (IP) or Pa (SI).

### `VapPresFromTDewPoint`

**In plain words:** Tells you how much water vapour the air holds when you know its dew point. Use it when a dew-point sensor is your source.

**Methods:** `VapPresFromTDewPointIp` and `VapPresFromTDewPointSi`. Each has a `float` form with the same name.

**Inputs:**

- `tDewPoint`: Dew-point temperature, in degF (IP) or degC (SI).

**Result:**

- Partial pressure of water vapour in moist air, in psi (IP) or Pa (SI).

### `VaporPressureDeficit`

**In plain words:** Tells you how much more water vapour the air could still take. Use it for plants, drying and other work where dryness of the air matters.

**Methods:** `VaporPressureDeficitIp` and `VaporPressureDeficitSi`. Each has a `float` form with the same name.

**Inputs:**

- `tDryBulb`: Dry-bulb temperature, in degF (IP) or degC (SI).
- `humRatio`: Humidity ratio, mass of water per mass of dry air, in lb/lb (IP) or kg/kg (SI).
- `pressure`: Total (atmospheric) pressure, in psi (IP) or Pa (SI).

**Result:**

- Vapour pressure deficit, in psi (IP) or Pa (SI).


## Release notes

- 0.1.2: First C# and .NET assembly. It has every function of the C library as a static method, with `double` and `float` forms, and one exception class for errors.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-psychro/issues). The C# files are at <https://github.com/ricemath/ricemath-psychro/tree/main/csharp>.

## Comfort and air process functions in detail

Each section below has the plain words, the call, the inputs, the result and the errors of one function. The order is the order of the functions page.

### `HeatIndexF`

**In plain words:** Tells you how hot the air feels when it is warm and humid. Use it for a weather station or a work-safety log.

**Call:**

```csharp
double Comfort.HeatIndexF(double tF, double relHum)
```

**Inputs:**

- `t_f`: air temperature, in degF. Allowed: 80 or more.
- `rel_hum`: relative humidity as a fraction. Allowed: 0.4 to 1.

**Result:** Heat index, in degF.

**Result in this language:** a number.

**Errors:**

- `t_f` is below 80 or `rel_hum` is below 0.4 (the fitted range). The error kind is `out_of_range`.
- `rel_hum` is above 1 or below 0. The error kind is `out_of_range`.

The method throws `PsychroException`.

### `HeatIndexC`

**In plain words:** The same 'feels like' heat value, with the temperature in degC.

**Call:**

```csharp
double Comfort.HeatIndexC(double tC, double relHum)
```

**Inputs:**

- `t_c`: air temperature, in degC. Allowed: 26.67 (80 degF) or more.
- `rel_hum`: relative humidity as a fraction. Allowed: 0.4 to 1.

**Result:** Heat index, in degC.

**Result in this language:** a number.

**Errors:**

- `t_c` is below 26.67 or `rel_hum` is below 0.4. The error kind is `out_of_range`.
- An input is NaN or infinite. The error kind is `non_finite`.

The method throws `PsychroException`.

### `HeatIndexFOrAir`

**In plain words:** Gives the heat index in degF, or the air temperature when the heat index does not apply.

**Call:**

```csharp
double Comfort.HeatIndexFOrAir(double tF, double relHum)
```

**Inputs:**

- `t_f`: air temperature, in degF.
- `rel_hum`: relative humidity as a fraction, 0 to 1.

**Result:** Heat index, or `t_f` outside the fitted range.

**Result in this language:** a number.

**Errors:**

- An input is NaN or infinite, or `rel_hum` is outside 0 to 1.

The method throws `PsychroException`.

### `HeatIndexCOrAir`

**In plain words:** Gives the heat index in degC, or the air temperature when the heat index does not apply.

**Call:**

```csharp
double Comfort.HeatIndexCOrAir(double tC, double relHum)
```

**Inputs:**

- `t_c`: air temperature, in degC.
- `rel_hum`: relative humidity as a fraction, 0 to 1.

**Result:** Heat index, or `t_c` outside the fitted range.

**Result in this language:** a number.

**Errors:**

- An input is NaN or infinite, or `rel_hum` is outside 0 to 1.

The method throws `PsychroException`.

### `HeatIndexInFittedRange`

**In plain words:** Tells you whether the heat index formula applies to a temperature and humidity.

**Call:**

```csharp
int Comfort.HeatIndexInFittedRange(double tF, double relHum)
```

**Inputs:**

- `t_f`: air temperature, in degF.
- `rel_hum`: relative humidity as a fraction.

**Result:** `true` when `t_f` is 80 or more and `rel_hum` is 0.4 or more.

**Result in this language:** an integer: 1 when inside, 0 when outside.

**Errors:**

- It does not fail. A NaN gives `false`.

### `WindChillF`

**In plain words:** Tells you how cold the air feels with the wind. Use it for cold-weather displays.

**Call:**

```csharp
double Comfort.WindChillF(double tF, double vMph)
```

**Inputs:**

- `t_f`: air temperature, in degF. Allowed: 50 or less.
- `v_mph`: wind speed, in miles per hour. Allowed: more than 3.

**Result:** Wind chill, in degF.

**Result in this language:** a number.

**Errors:**

- `t_f` is above 50 or `v_mph` is 3 or less. The error kind is `out_of_range`.
- An input is NaN or infinite. The error kind is `non_finite`.

The method throws `PsychroException`.

### `WindChillFOrAir`

**In plain words:** Gives the wind chill in degF, or the air temperature when the wind chill does not apply.

**Call:**

```csharp
double Comfort.WindChillFOrAir(double tF, double vMph)
```

**Inputs:**

- `t_f`: air temperature, in degF.
- `v_mph`: wind speed, in miles per hour.

**Result:** Wind chill, or `t_f` outside the valid range.

**Result in this language:** a number.

**Errors:**

- An input is NaN or infinite.

The method throws `PsychroException`.

### `WindChillC`

**In plain words:** The same wind chill, with the temperature in degC and the wind in km/h.

**Call:**

```csharp
double Comfort.WindChillC(double tC, double vKmh)
```

**Inputs:**

- `t_c`: air temperature, in degC. Allowed: 10 or less.
- `v_kmh`: wind speed, in km/h. Allowed: more than 4.828032.

**Result:** Wind chill, in degC.

**Result in this language:** a number.

**Errors:**

- `t_c` is above 10 or `v_kmh` is too low. The error kind is `out_of_range`.
- An input is NaN or infinite. The error kind is `non_finite`.

The method throws `PsychroException`.

### `WindChillCOrAir`

**In plain words:** Gives the wind chill in degC, or the air temperature when the wind chill does not apply.

**Call:**

```csharp
double Comfort.WindChillCOrAir(double tC, double vKmh)
```

**Inputs:**

- `t_c`: air temperature, in degC.
- `v_kmh`: wind speed, in km/h.

**Result:** Wind chill, or `t_c` outside the valid range.

**Result in this language:** a number.

**Errors:**

- An input is NaN or infinite.

The method throws `PsychroException`.

### `Humidex`

**In plain words:** Tells you how hot and humid the air feels in the Canadian humidex scale.

**Call:**

```csharp
double Comfort.Humidex(double tC, double dewPointC)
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

The method throws `PsychroException`.

### `HumidexFromRh`

**In plain words:** The humidex from a temperature and a relative humidity.

**Call:**

```csharp
double Comfort.HumidexFromRh(double tC, double relHum)
```

**Inputs:**

- `t_c`: air temperature, in degC.
- `rel_hum`: relative humidity as a fraction, 0 to 1.

**Result:** Humidex.

**Result in this language:** a number.

**Errors:**

- The errors of the dew-point function and of humidex. A relative humidity outside 0 to 1 is `out_of_range`.

The method throws `PsychroException`.

### `HumidexBand`

**In plain words:** Puts a humidex value into one of five ranges.

**Call:**

```csharp
int Comfort.HumidexBand(double h)
```

**Inputs:**

- `h`: a humidex value.

**Result:** One of `Under20`, `From20To29`, `From30To39`, `From40To45`, `Over45`.

**Result in this language:** an integer band code, 0 to 4.

**Errors:**

- It does not fail. A NaN gives `Under20`.

### `MixStreams`

**In plain words:** Mixes two air streams and gives the state of the mixture. Use it for return air and outside air.

**Call:**

```csharp
MixResult Comfort.MixStreamsSi(double m1, double t1, double w1, double m2, double t2, double w2, double pressure)
MixResult Comfort.MixStreamsIp(double m1, double t1, double w1, double m2, double t2, double w2, double pressure)
```

The name ends with `Si` or `_si` for SI units, and with `Ip` or `_ip` for IP units.

**Inputs:** `m1`, `m2` (dry-air flows, kg/s, above 0); `t1`, `t2` (degC); `w1`, `w2` (humidity ratios, kg/kg, 0 or more); `pressure` (Pa, above 0).

**Result:** A `MixResult` with the dry-air flow, the dry-bulb temperature, the humidity ratio, the enthalpy, the relative humidity and `fog`. When `fog` is true, liquid water forms; the state shown is the formal one and the true final state is not computed.

**Result in this language:** a record with the fields `dry_air_flow`, `t_dry_bulb`, `hum_ratio`, `enthalpy`, `rel_hum` and `fog`.

**Errors:** a flow is 0 or below, a humidity ratio is below 0, the pressure is 0 or below, or a number is not finite.

The method throws `PsychroException`.

### `MixFractionForTemperature`

**In plain words:** Finds the share of stream 1 in the mixture that gives a wanted temperature.

**Call:**

```csharp
double Comfort.MixFractionForTemperatureSi(double t1, double w1, double t2, double w2, double tTarget, double pressure)
double Comfort.MixFractionForTemperatureIp(double t1, double w1, double t2, double w2, double tTarget, double pressure)
```

The name ends with `Si` or `_si` for SI units, and with `Ip` or `_ip` for IP units.

**Inputs:** `t1`, `w1`, `t2`, `w2`, `t_target` (degC) and `pressure` (Pa).

**Result:** The dry-air mass fraction of stream 1, from 0 to 1.

**Result in this language:** a number.

**Errors:** `t_target` is outside the two stream temperatures, or `t1` equals `t2`.

The method throws `PsychroException`.

### `MixFractionForHumidity`

**In plain words:** Finds the share of stream 1 that gives a wanted humidity ratio: `(w_target - w2) / (w1 - w2)`.

**Call:**

```csharp
double Comfort.MixFractionForHumiditySi(double w1, double w2, double wTarget)
double Comfort.MixFractionForHumidityIp(double w1, double w2, double wTarget)
```

The name ends with `Si` or `_si` for SI units, and with `Ip` or `_ip` for IP units.

**Inputs:** `w1`, `w2`, `w_target` (kg/kg).

**Result:** The dry-air mass fraction of stream 1, from 0 to 1.

**Result in this language:** a number.

**Errors:** `w_target` is outside the two streams, or `w1` equals `w2`.

The method throws `PsychroException`.

### `SensibleHeat`

**In plain words:** The heat to warm or cool air when its humidity ratio does not change, in W for a flow in kg/s.

**Call:**

```csharp
double Comfort.SensibleHeatSi(double m, double tIn, double tOut, double w, double pressure)
double Comfort.SensibleHeatIp(double m, double tIn, double tOut, double w, double pressure)
```

The name ends with `Si` or `_si` for SI units, and with `Ip` or `_ip` for IP units.

**Inputs:** `m` (kg/s), `t_in`, `t_out` (degC), `w` (kg/kg), `pressure` (Pa).

**Result:** `m (h(t_out, w) - h(t_in, w))`; positive for heating.

**Result in this language:** a number.

**Errors:** `w` is below 0 or the pressure is 0 or below.

The method throws `PsychroException`.

### `CoilLoads`

**In plain words:** The condensate and the heat taken out by a cooling coil that also dries the air, split into a sensible and a latent part.

**Call:**

```csharp
CoilLoads Comfort.CoilLoadsSi(double m, double tIn, double wIn, double tOut, double wOut, double tCondensate)
CoilLoads Comfort.CoilLoadsIp(double m, double tIn, double wIn, double tOut, double wOut, double tCondensate)
```

The name ends with `Si` or `_si` for SI units, and with `Ip` or `_ip` for IP units.

**Inputs:** `m` (kg/s), `t_in`, `w_in`, `t_out`, `w_out`, `t_condensate` (degC).

**Result:** `CoilLoads`: condensate flow, total, sensible, latent and sensible heat ratio. The split is a convention: the sensible part is the cooling at the outlet humidity ratio. The condensate enthalpy uses 4186 J/(kg K), a round value that is not from a read source.

**Result in this language:** a record with the fields `condensate_flow`, `total`, `sensible`, `latent` and `sensible_heat_ratio`.

**Errors:** a flow is 0 or below, a humidity ratio is below 0, or `w_out` is above `w_in`.

The method throws `PsychroException`.

### `HumidifySteam`

**In plain words:** The state of the air after steam is added. You give the specific enthalpy of the steam in the reference state of the crate (liquid water at 0 degC is 0); the crate has no steam table.

**Call:**

```csharp
ProcessState Comfort.HumidifySteamSi(double m, double tIn, double wIn, double steamFlow, double steamEnthalpy, double pressure)
ProcessState Comfort.HumidifySteamIp(double m, double tIn, double wIn, double steamFlow, double steamEnthalpy, double pressure)
```

The name ends with `Si` or `_si` for SI units, and with `Ip` or `_ip` for IP units.

**Inputs:** `m`, `steam_flow` (kg/s), `t_in` (degC), `w_in` (kg/kg), `steam_enthalpy` (J/kg), `pressure` (Pa).

**Result:** A `ProcessState` with temperature, humidity ratio, enthalpy and relative humidity.

**Result in this language:** a record with the fields `t_dry_bulb`, `hum_ratio`, `enthalpy` and `rel_hum`.

**Errors:** `m` is 0 or below, the steam flow or humidity ratio is below 0, or a number is not finite.

The method throws `PsychroException`.

### `HumidifyAdiabatic`

**In plain words:** The state after a spray or pad humidifier or a direct evaporative cooler. The wet-bulb temperature stays constant.

**Call:**

```csharp
ProcessState Comfort.HumidifyAdiabaticSi(double tIn, double wIn, double effectiveness, double pressure)
ProcessState Comfort.HumidifyAdiabaticIp(double tIn, double wIn, double effectiveness, double pressure)
```

The name ends with `Si` or `_si` for SI units, and with `Ip` or `_ip` for IP units.

**Inputs:** `t_in` (degC), `w_in` (kg/kg), `effectiveness` (0 to 1), `pressure` (Pa).

**Result:** A `ProcessState`; `t_out = t_in - effectiveness (t_in - t_wb)`.

**Result in this language:** a record with the fields `t_dry_bulb`, `hum_ratio`, `enthalpy` and `rel_hum`.

**Errors:** the effectiveness is outside 0 to 1, or the humidity ratio is below 0.

The method throws `PsychroException`.

### `CoilBypass`

**In plain words:** The air state after a coil with a bypass factor: a share of the air passes the coil unchanged, the rest leaves saturated at the apparatus dew point. Textbooks often define the factor with temperatures, and then the values differ a little.

**Call:**

```csharp
ProcessState Comfort.CoilBypassSi(double tIn, double wIn, double tApparatusDewPoint, double bypassFactor, double pressure)
ProcessState Comfort.CoilBypassIp(double tIn, double wIn, double tApparatusDewPoint, double bypassFactor, double pressure)
```

The name ends with `Si` or `_si` for SI units, and with `Ip` or `_ip` for IP units.

**Inputs:** `t_in` (degC), `w_in` (kg/kg), `t_apparatus_dew_point` (degC), `bypass_factor` (0 to 1), `pressure` (Pa).

**Result:** A `ProcessState`. Factor 1 gives the inlet air; factor 0 gives the saturated air.

**Result in this language:** a record with the fields `t_dry_bulb`, `hum_ratio`, `enthalpy` and `rel_hum`.

**Errors:** the bypass factor is outside 0 to 1, or the humidity ratio is below 0.

The method throws `PsychroException`.

### `BypassFactorOf`

**In plain words:** The bypass factor from enthalpies: `(h_out - h_adp) / (h_in - h_adp)`.

**Call:**

```csharp
double Comfort.BypassFactorOfSi(double hIn, double hOut, double hAdp)
double Comfort.BypassFactorOfIp(double hIn, double hOut, double hAdp)
```

The name ends with `Si` or `_si` for SI units, and with `Ip` or `_ip` for IP units.

**Inputs:** `h_in`, `h_out`, `h_adp` (J/kg of dry air).

**Result:** The factor, without a unit.

**Result in this language:** a number.

**Errors:** `h_in` equals `h_adp`.

The method throws `PsychroException`.

### `DryAirMassFlow`

**In plain words:** Turns a volume flow of moist air into a flow of dry air: `volume_flow / v`.

**Call:**

```csharp
double Comfort.DryAirMassFlowSi(double volumeFlow, double t, double w, double pressure)
double Comfort.DryAirMassFlowIp(double volumeFlow, double t, double w, double pressure)
```

The name ends with `Si` or `_si` for SI units, and with `Ip` or `_ip` for IP units.

**Inputs:** `volume_flow` (m3/s, above 0), `t` (degC), `w` (kg/kg), `pressure` (Pa).

**Result:** The dry-air flow, in kg/s.

**Result in this language:** a number.

**Errors:** the volume flow is 0 or below, the humidity ratio is below 0, or the pressure is 0 or below.

The method throws `PsychroException`.


<!-- comfort-functions:begin (python3 -I tools/gen_comfort_pages.py) -->

## Comfort and air process functions

This language has the 44 comfort and air process functions of the C library. Each method takes numbers and returns the value, or a result record for a process. A name with `_f32` takes 32-bit numbers. A name with `_si` or `_ip` is a process in SI or IP units.

| Function | What it does |
|---|---|
| `Comfort.HeatIndexF` | t_f in degF, rel_hum a fraction; result degF. |
| `Comfort.HeatIndexC` | t_c in degC, rel_hum a fraction; result degC. |
| `Comfort.HeatIndexFOrAir` | as heat_index_f; the air temperature outside the fit. |
| `Comfort.HeatIndexCOrAir` | as heat_index_c; the air temperature outside the fit. |
| `Comfort.WindChillF` | t_f in degF, v_mph in mph; result degF. |
| `Comfort.WindChillC` | t_c in degC, v_kmh in km/h; result degC. |
| `Comfort.WindChillFOrAir` | as wind_chill_f; the air temperature outside the range. |
| `Comfort.WindChillCOrAir` | as wind_chill_c; the air temperature outside the range. |
| `Comfort.Humidex` | t_c and dew_point_c in degC; result humidex number. |
| `Comfort.HumidexFromRh` | t_c in degC, rel_hum a fraction; result humidex number. |
| `Comfort.HeatIndexInFittedRange` | 1 inside the fitted range (t_f degF), else 0; NaN gives 0. |
| `Comfort.HumidexBand` | Humidex band code 0 to 4. |
| `Comfort.HeatIndexFF32` | t_f in degF, rel_hum a fraction; result degF. |
| `Comfort.HeatIndexCF32` | t_c in degC, rel_hum a fraction; result degC. |
| `Comfort.HeatIndexFOrAirF32` | as heat_index_f; the air temperature outside the fit. |
| `Comfort.HeatIndexCOrAirF32` | as heat_index_c; the air temperature outside the fit. |
| `Comfort.WindChillFF32` | t_f in degF, v_mph in mph; result degF. |
| `Comfort.WindChillCF32` | t_c in degC, v_kmh in km/h; result degC. |
| `Comfort.WindChillFOrAirF32` | as wind_chill_f; the air temperature outside the range. |
| `Comfort.WindChillCOrAirF32` | as wind_chill_c; the air temperature outside the range. |
| `Comfort.HumidexF32` | t_c and dew_point_c in degC; result humidex number. |
| `Comfort.HumidexFromRhF32` | t_c in degC, rel_hum a fraction; result humidex number. |
| `Comfort.HeatIndexInFittedRangeF32` | 1 inside the fitted range (t_f degF), else 0; NaN gives 0. |
| `Comfort.HumidexBandF32` | Humidex band code 0 to 4. |
| `Comfort.MixStreamsSi` | Mix two streams; flows per dry air. |
| `Comfort.MixFractionForTemperatureSi` | Fraction of stream 1 for a target temperature. |
| `Comfort.MixFractionForHumiditySi` | Fraction of stream 1 for a target humidity ratio. |
| `Comfort.SensibleHeatSi` | Sensible heat of a stream with no condensate. |
| `Comfort.CoilLoadsSi` | Loads of a cooling and dehumidifying coil. |
| `Comfort.HumidifySteamSi` | Add steam to a stream. |
| `Comfort.HumidifyAdiabaticSi` | Spray or pad humidifier. |
| `Comfort.CoilBypassSi` | Coil with a bypass factor. |
| `Comfort.BypassFactorOfSi` | Bypass factor from enthalpies. |
| `Comfort.DryAirMassFlowSi` | Dry-air mass flow from a volume flow. |
| `Comfort.MixStreamsIp` | Mix two streams; flows per dry air. |
| `Comfort.MixFractionForTemperatureIp` | Fraction of stream 1 for a target temperature. |
| `Comfort.MixFractionForHumidityIp` | Fraction of stream 1 for a target humidity ratio. |
| `Comfort.SensibleHeatIp` | Sensible heat of a stream with no condensate. |
| `Comfort.CoilLoadsIp` | Loads of a cooling and dehumidifying coil. |
| `Comfort.HumidifySteamIp` | Add steam to a stream. |
| `Comfort.HumidifyAdiabaticIp` | Spray or pad humidifier. |
| `Comfort.CoilBypassIp` | Coil with a bypass factor. |
| `Comfort.BypassFactorOfIp` | Bypass factor from enthalpies. |
| `Comfort.DryAirMassFlowIp` | Dry-air mass flow from a volume flow. |

<!-- comfort-functions:end -->

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-psychro/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-psychro/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
