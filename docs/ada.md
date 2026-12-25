# Ada package ricemath_psychro

**Languages:** [Rust](https://github.com/ricemath/ricemath-psychro/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-psychro/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-psychro/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-psychro/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-psychro/blob/main/docs/c-api.md) | [Ada](https://github.com/ricemath/ricemath-psychro/blob/main/docs/ada.md) | [Excel](https://github.com/ricemath/ricemath-psychro/blob/main/docs/excel.md) | [R](https://github.com/ricemath/ricemath-psychro/blob/main/r/README.md) | [COBOL](https://github.com/ricemath/ricemath-psychro/blob/main/cobol/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-psychro/blob/main/csharp/README.md) | [Perl](https://github.com/ricemath/ricemath-psychro/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-psychro/blob/main/java/README.md) | [Fortran](https://github.com/ricemath/ricemath-psychro/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-psychro/blob/main/docs/matlab.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#kotlin) | [PHP (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#vb)

## In plain words

Air always holds some water. `ricemath_psychro` is an Ada 2022 library that does the sums about air and the water in it. You give it a few facts, such as the air temperature and the relative humidity. It gives you other facts, such as the temperature at which water drops out of the air. Each function returns a value or an error. No function raises an exception.

## Install

The crate is not in the Alire index yet, so `alr with ricemath_psychro` does not work today. Use a copy of this repository. Two ways work today.

With Alire, make a copy of this repository, then run this command in your own crate. Use the path of your copy:

```sh
alr with ricemath_psychro --use=<path of the copy>/ada
```

Or use the project file without Alire:

From a clone, build with `gprbuild -P ada/ricemath_psychro.gpr`, or add `with "ricemath_psychro.gpr";` to your project file. To run the tests and the example, use `gprbuild -P ada/tests/ricemath_psychro_tests.gpr` and start `psychro_example`.

## Use

Each package is generic over `Real` (`Float` or `Long_Float`). `Ricemath_Psychro.Si_Units` holds the 9 SI functions (degC, Pa, kg, m, J). `Ricemath_Psychro.Inch_Pound` holds all 45 functions (degF, psi, lb, ft, Btu). The `_32` packages (`Si_Units_32`, `Inch_Pound_32`) give the same calls and round each result once to single precision. This page names the instances `Si`, `Si32`, `Ip` and `Ip32`.

| SI unit | IP unit |
|---|---|
| degC | degF |
| Pa | psi |
| kg | lb |
| m | ft |
| J | Btu |

Relative humidity is a fraction, not a percentage. A call returns `Value`: `Ok` is true and `Data` holds the number, or `Ok` is false and `Failure` holds an `Error`. `Ricemath_Psychro.Kind_Name (Failure.Kind)` gives `out_of_range`, `inconsistent_inputs`, `no_convergence` or `non_finite`. `Ricemath_Psychro.Text (Failure)` gives a sentence.

## Example

`ada/examples/example_run.adb` holds this code. `ada/examples/psychro_example.adb` prints the output. The AUnit test `Doc_Checks` runs the code and compares the output with this page, line by line.

<!-- example code -->
```ada
with Ada.Long_Float_Text_IO;
with Ada.Strings.Fixed;
with Ricemath_Psychro;
with Ricemath_Psychro.Si_Units;

package body Example_Run is

   package Si is new Ricemath_Psychro.Si_Units (Long_Float);

   function Show (V : Si.Value; Aft : Natural) return String is
      Text : String (1 .. 24);
   begin
      if not V.Ok then
         return "error: " & Ricemath_Psychro.Text (V.Failure);
      end if;
      Ada.Long_Float_Text_IO.Put (Text, V.Data, Aft => Aft, Exp => 0);
      return Ada.Strings.Fixed.Trim (Text, Ada.Strings.Both);
   end Show;

   function Output return String is
      LF  : constant Character := ASCII.LF;
      Pws : constant Si.Value := Si.Sat_Vap_Pres (25.0);
      W   : constant Si.Value :=
        Si.Hum_Ratio_From_Rel_Hum (25.0, 0.5, 101_325.0);
      Bad : constant Si.Value := Si.Vap_Pres_From_Rel_Hum (25.0, 1.5);
   begin
      return
        "saturation pressure " & Show (Pws, 2) & " Pa" & LF
        & "humidity ratio " & Show (W, 6) & " kg/kg" & LF
        & Show (Bad, 0) & LF;
   end Output;

end Example_Run;
```

<!-- example output -->
```text
saturation pressure 3169.22 Pa
humidity ratio 0.009881 kg/kg
error: input `rel_hum` is out of range
```

## Numbers with uncertainty

Plain calls do not change. Plain numeric literals still work without a qualified
expression. The same name also accepts a `Measured` record for each input:

```ada
Plain : constant Si.Value := Si.Sat_Vap_Pres (25.0);
Measured_Pressure : constant Si.Measured_Result :=
  Si.Sat_Vap_Pres (Si.Measured'(25.0, 0.1));
--  Read the note even when the result is available.
--  Si.Image (Measured_Pressure) gives its text.
--  When Available is True, Value and Std_Dev hold the result.
```

`Measured` has `Value` and `Std_Dev` components. `Gradient` gives partial
derivatives in input order; exact inputs have zero deviation and zero gradient.
Temperature deviations are temperature differences. An optional `Links` matrix
specifies input correlations; without it the inputs are independent.

Read `Image (Output)` and `Output.Note` after each call. A `near_limit` warning
names the input and gives the full result with status zero. An unavailable
output has `Available = False` and a reason in `Image`. Reading its `Value`
raises `Constraint_Error`; check `Available` first. Other outputs of a
`Measured_State` remain available. A jump in a single-output call is an error.
Errors are returned as values: `Status` is nonzero and `Image` names the reason,
including `std_dev` for a negative or nonfinite deviation.

Measured calls link the C library. When linking its static archive, include it
between `-Wl,--whole-archive` and `-Wl,--no-whole-archive`. Plain-only programs
keep their existing link command. The generic packages retain their existing
numeric types; the `_32` packages use the single-precision C interface.

The method is first order. Near a corner, the larger +/- is given with a `near_limit` warning.
See [numbers with an uncertainty](https://github.com/ricemath/ricemath-psychro/blob/main/docs/guide/numbers-with-an-uncertainty.md) for the same terms and worked examples in each language.

## Functions

Each section holds the plain words, the Ada call, the inputs with units and limits, the result, the errors and an example. The example call uses IP numbers.

### Calc_From_Rel_Hum
**In plain words:** Gives you the whole moist-air state in one call, when you know the temperature, the relative humidity and the pressure. Use it when you need many properties at once.

Call: `Ip.Calc_From_Rel_Hum (Dry, Rh, P)` returns `State_Result`; it is in `Ip` and `Ip32`. Inputs (type `Real`; units of `Si`, see the unit table for `Ip`): `t_dry_bulb` degC, -100 to 200; `rel_hum` 1, 0 to 1; `pressure` Pa, above 0; the tests cover 1000 to 1000000. Result: A `MoistAir` state with `hum_ratio`, `t_wet_bulb`, `t_dew_point`, `vap_pres`, `moist_air_enthalpy`, `moist_air_volume` and `degree_of_saturation`. The field `rel_hum` holds your input. Errors: `inconsistent_inputs`, `no_convergence`, `non_finite`, `out_of_range`. Example: `Ip.Calc_From_Rel_Hum (77.0, 0.5, 14.696)`.
### Calc_From_T_Dew_Point
**In plain words:** Gives you the whole moist-air state in one call, when you know the temperature, the dew point and the pressure. Use it when you need many properties at once.

Call: `Ip.Calc_From_T_Dew_Point (Dry, Dew, P)` returns `State_Result`; it is in `Ip` and `Ip32`. Inputs (type `Real`; units of `Si`, see the unit table for `Ip`): `t_dry_bulb` degC, -100 to 200; `t_dew_point` degC, -100 to 200, and not above the dry-bulb temperature; `pressure` Pa, above 0; the tests cover 1000 to 1000000. Result: A `MoistAir` state with `hum_ratio`, `t_wet_bulb`, `rel_hum`, `vap_pres`, `moist_air_enthalpy`, `moist_air_volume` and `degree_of_saturation`. The field `t_dew_point` holds your input. Errors: `inconsistent_inputs`, `no_convergence`, `non_finite`, `out_of_range`. Example: `Ip.Calc_From_T_Dew_Point (77.0, 55.0, 14.696)`.
### Calc_From_T_Wet_Bulb
**In plain words:** Gives you the whole moist-air state in one call, when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you need many properties at once.

Call: `Ip.Calc_From_T_Wet_Bulb (Dry, Wet, P)` returns `State_Result`; it is in `Ip` and `Ip32`. Inputs (type `Real`; units of `Si`, see the unit table for `Ip`): `t_dry_bulb` degC, -100 to 200; `t_wet_bulb` degC, -100 to 200, and not above the dry-bulb temperature; `pressure` Pa, above 0; the tests cover 1000 to 1000000. Result: A `MoistAir` state with `hum_ratio`, `t_dew_point`, `rel_hum`, `vap_pres`, `moist_air_enthalpy`, `moist_air_volume` and `degree_of_saturation`. The field `t_wet_bulb` holds your input. Errors: `inconsistent_inputs`, `no_convergence`, `non_finite`, `out_of_range`. Example: `Ip.Calc_From_T_Wet_Bulb (77.0, 65.0, 14.696)`.
### Degree_Of_Saturation
**In plain words:** Tells you how full of water the air is, compared with full air at the same temperature and pressure. The answer is 0 for dry air and 1 for full air.

Call: `Ip.Degree_Of_Saturation (T_Dry_Bulb, Hum_Ratio, Pressure)` returns `Value`; it is in `Ip` and `Ip32`. Inputs (type `Real`; units of `Si`, see the unit table for `Ip`): `t_dry_bulb` degC, -100 to 200; `hum_ratio` kg/kg, 0 or more; `pressure` Pa, above 0; the tests cover 1000 to 1000000. Result: Degree of saturation, in 1. Errors: `inconsistent_inputs`, `non_finite`, `out_of_range`. Example: `Ip.Degree_Of_Saturation (77.0, 0.01, 14.696)`.
### Dry_Air_Density
**In plain words:** Tells you the mass of 1 m3 of dry air, at a temperature and a pressure. Use it to turn an air flow in volume into a flow in mass.

Call: `Ip.Dry_Air_Density (T_Dry_Bulb, Pressure)` returns `Value`; it is in `Ip` and `Ip32`. Inputs (type `Real`; units of `Si`, see the unit table for `Ip`): `t_dry_bulb` degC, no limit in the code; the tests cover -100 to 200; `pressure` Pa, above 0; the tests cover 1000 to 1000000. Result: Density of dry air, in kg/m3. Errors: `non_finite`, `out_of_range`. Example: `Ip.Dry_Air_Density (77.0, 14.696)`.
### Dry_Air_Enthalpy
**In plain words:** Tells you the heat content of 1 kg of dry air at a temperature. Use it to size heating or cooling.

Call: `Ip.Dry_Air_Enthalpy (T_Dry_Bulb)` returns `Value`; it is in `Ip` and `Ip32`. Inputs (type `Real`; units of `Si`, see the unit table for `Ip`): `t_dry_bulb` degC, no limit in the code; the tests cover -100 to 200. Result: Enthalpy of dry air, in J/kg. Errors: `non_finite`, `out_of_range`. Example: `Ip.Dry_Air_Enthalpy (77.0)`.
### Dry_Air_Volume
**In plain words:** Tells you how much space 1 kg of dry air takes, at a temperature and a pressure. Use it to size fans and ducts.

Call: `Ip.Dry_Air_Volume (T_Dry_Bulb, Pressure)` returns `Value`; it is in `Ip` and `Ip32`. Inputs (type `Real`; units of `Si`, see the unit table for `Ip`): `t_dry_bulb` degC, no limit in the code; the tests cover -100 to 200; `pressure` Pa, above 0; the tests cover 1000 to 1000000. Result: Volume of dry air, in m3/kg. Errors: `non_finite`, `out_of_range`. Example: `Ip.Dry_Air_Volume (77.0, 14.696)`.
### Hum_Ratio_From_Enthalpy_And_T_Dry_Bulb
**In plain words:** Tells you the humidity ratio when you know the heat content and the air temperature. Use it to undo a moist-air enthalpy calculation.

Call: `Ip.Hum_Ratio_From_Enthalpy_And_T_Dry_Bulb (Enthalpy, T_Dry_Bulb)` returns `Value`; it is in `Ip` and `Ip32`. Inputs (type `Real`; units of `Si`, see the unit table for `Ip`): `enthalpy` J/kg, no limit in the code; the tests cover -60000 to 2400000; `t_dry_bulb` degC, no limit in the code; the tests cover -100 to 200. Result: Humidity ratio, in kg/kg. Errors: `non_finite`, `out_of_range`. Example: `Ip.Hum_Ratio_From_Enthalpy_And_T_Dry_Bulb (30.0, 77.0)`.
### Hum_Ratio_From_Rel_Hum
**In plain words:** Tells you how many kg of water the air holds for each kg of dry air, when you know the temperature, the relative humidity and the pressure. Use it when a sensor gives relative humidity.

Call: `Ip.Hum_Ratio_From_Rel_Hum (T_Dry_Bulb, Rel_Hum, Pressure)` returns `Value`; it is in `Si`, `Si32`, `Ip` and `Ip32`. Inputs (type `Real`; units of `Si`, see the unit table for `Ip`): `t_dry_bulb` degC, -100 to 200; `rel_hum` 1, 0 to 1; `pressure` Pa, above 0; the tests cover 1000 to 1000000. Result: Humidity ratio, in kg/kg. Errors: `inconsistent_inputs`, `non_finite`, `out_of_range`. Example: `Ip.Hum_Ratio_From_Rel_Hum (77.0, 0.5, 14.696)`.
### Hum_Ratio_From_Specific_Hum
**In plain words:** Changes a specific humidity into a humidity ratio. Use it when your data counts water per kg of moist air.

Call: `Ip.Hum_Ratio_From_Specific_Hum (Specific_Hum)` returns `Value`; it is in `Ip` and `Ip32`. Inputs (type `Real`; units of `Si`, see the unit table for `Ip`): `specific_hum` kg/kg, 0 or more and below 1. Result: Humidity ratio, in kg/kg. Errors: `non_finite`, `out_of_range`. Example: `Ip.Hum_Ratio_From_Specific_Hum (0.01)`.
### Hum_Ratio_From_T_Dew_Point
**In plain words:** Tells you the humidity ratio of the air when you know its dew point and the pressure. Use it when a dew-point sensor is your source.

Call: `Ip.Hum_Ratio_From_T_Dew_Point (Dew, P)` returns `Value`; it is in `Si`, `Si32`, `Ip` and `Ip32`. Inputs (type `Real`; units of `Si`, see the unit table for `Ip`): `t_dew_point` degC, -100 to 200; `pressure` Pa, above 0; the tests cover 1000 to 1000000. Result: Humidity ratio, in kg/kg. Errors: `inconsistent_inputs`, `non_finite`, `out_of_range`. Example: `Ip.Hum_Ratio_From_T_Dew_Point (55.0, 14.696)`.
### Hum_Ratio_From_T_Wet_Bulb
**In plain words:** Tells you the humidity ratio when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

Call: `Ip.Hum_Ratio_From_T_Wet_Bulb (Dry, Wet, P)` returns `Value`; it is in `Ip` and `Ip32`. Inputs (type `Real`; units of `Si`, see the unit table for `Ip`): `t_dry_bulb` degC, no limit in the code; the tests cover -100 to 200; `t_wet_bulb` degC, -100 to 200, and not above the dry-bulb temperature; `pressure` Pa, above 0; the tests cover 1000 to 1000000. Result: Humidity ratio, in kg/kg. Errors: `inconsistent_inputs`, `non_finite`, `out_of_range`. Example: `Ip.Hum_Ratio_From_T_Wet_Bulb (77.0, 65.0, 14.696)`.
### Hum_Ratio_From_Vap_Pres
**In plain words:** Tells you how many kg of water the air holds for each kg of dry air, when you know the vapour pressure. Use it to move from a pressure view to a mass view.

Call: `Ip.Hum_Ratio_From_Vap_Pres (Vap_Pres, Pressure)` returns `Value`; it is in `Si`, `Si32`, `Ip` and `Ip32`. Inputs (type `Real`; units of `Si`, see the unit table for `Ip`): `vap_pres` Pa, 0 or more; `pressure` Pa, above 0; the tests cover 1000 to 1000000. Result: Humidity ratio, in kg/kg. Errors: `inconsistent_inputs`, `non_finite`, `out_of_range`. Example: `Ip.Hum_Ratio_From_Vap_Pres (0.2, 14.696)`.
### Moist_Air_Density
**In plain words:** Tells you the mass of 1 m3 of moist air, water included. Use it to turn an air flow in volume into a flow in mass.

Call: `Ip.Moist_Air_Density (T_Dry_Bulb, Hum_Ratio, Pressure)` returns `Value`; it is in `Ip` and `Ip32`. Inputs (type `Real`; units of `Si`, see the unit table for `Ip`): `t_dry_bulb` degC, no limit in the code; the tests cover -100 to 200; `hum_ratio` kg/kg, 0 or more; `pressure` Pa, above 0; the tests cover 1000 to 1000000. Result: Density of moist air, in kg/m3. Errors: `non_finite`, `out_of_range`. Example: `Ip.Moist_Air_Density (77.0, 0.01, 14.696)`.
### Moist_Air_Enthalpy
**In plain words:** Tells you the heat content of moist air, for each kg of dry air in it. Use it to size heating, cooling and drying.

Call: `Ip.Moist_Air_Enthalpy (T_Dry_Bulb, Hum_Ratio)` returns `Value`; it is in `Ip` and `Ip32`. Inputs (type `Real`; units of `Si`, see the unit table for `Ip`): `t_dry_bulb` degC, no limit in the code; the tests cover -100 to 200; `hum_ratio` kg/kg, 0 or more. Result: Enthalpy of moist air per kg of dry air, in J/kg. Errors: `non_finite`, `out_of_range`. Example: `Ip.Moist_Air_Enthalpy (77.0, 0.01)`.
### Moist_Air_Volume
**In plain words:** Tells you how much space moist air takes, for each kg of dry air in it. Use it to size fans and ducts.

Call: `Ip.Moist_Air_Volume (T_Dry_Bulb, Hum_Ratio, Pressure)` returns `Value`; it is in `Ip` and `Ip32`. Inputs (type `Real`; units of `Si`, see the unit table for `Ip`): `t_dry_bulb` degC, no limit in the code; the tests cover -100 to 200; `hum_ratio` kg/kg, 0 or more; `pressure` Pa, above 0; the tests cover 1000 to 1000000. Result: Volume of moist air per kg of dry air, in m3/kg. Errors: `non_finite`, `out_of_range`. Example: `Ip.Moist_Air_Volume (77.0, 0.01, 14.696)`.
### Rel_Hum_From_Hum_Ratio
**In plain words:** Tells you the relative humidity when you know how much water the air holds by mass. Use it to show a humidity that people know.

Call: `Ip.Rel_Hum_From_Hum_Ratio (T_Dry_Bulb, Hum_Ratio, Pressure)` returns `Value`; it is in `Si`, `Si32`, `Ip` and `Ip32`. Inputs (type `Real`; units of `Si`, see the unit table for `Ip`): `t_dry_bulb` degC, -100 to 200; `hum_ratio` kg/kg, 0 or more; `pressure` Pa, above 0; the tests cover 1000 to 1000000. Result: Relative humidity, as a fraction, in 1. Errors: `non_finite`, `out_of_range`. Example: `Ip.Rel_Hum_From_Hum_Ratio (77.0, 0.01, 14.696)`.
### Rel_Hum_From_T_Dew_Point
**In plain words:** Tells you the relative humidity when you know the air temperature and the dew point. Use it to turn a dew-point reading into a humidity that people know.

Call: `Ip.Rel_Hum_From_T_Dew_Point (Dry, Dew)` returns `Value`; it is in `Ip` and `Ip32`. Inputs (type `Real`; units of `Si`, see the unit table for `Ip`): `t_dry_bulb` degC, -100 to 200; `t_dew_point` degC, -100 to 200, and not above the dry-bulb temperature. Result: Relative humidity, as a fraction, in 1. Errors: `inconsistent_inputs`, `non_finite`, `out_of_range`. Example: `Ip.Rel_Hum_From_T_Dew_Point (77.0, 55.0)`.
### Rel_Hum_From_T_Wet_Bulb
**In plain words:** Tells you the relative humidity when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it with a wet-bulb thermometer.

Call: `Ip.Rel_Hum_From_T_Wet_Bulb (Dry, Wet, P)` returns `Value`; it is in `Ip` and `Ip32`. Inputs (type `Real`; units of `Si`, see the unit table for `Ip`): `t_dry_bulb` degC, -100 to 200; `t_wet_bulb` degC, -100 to 200, and not above the dry-bulb temperature; `pressure` Pa, above 0; the tests cover 1000 to 1000000. Result: Relative humidity, as a fraction, in 1. Errors: `inconsistent_inputs`, `non_finite`, `out_of_range`. Example: `Ip.Rel_Hum_From_T_Wet_Bulb (77.0, 65.0, 14.696)`.
### Rel_Hum_From_Vap_Pres
**In plain words:** Tells you how full of water the air is, as a fraction, when you know the vapour pressure. Use it to show a humidity that people know.

Call: `Ip.Rel_Hum_From_Vap_Pres (T_Dry_Bulb, Vap_Pres)` returns `Value`; it is in `Si`, `Si32`, `Ip` and `Ip32`. Inputs (type `Real`; units of `Si`, see the unit table for `Ip`): `t_dry_bulb` degC, -100 to 200; `vap_pres` Pa, 0 or more. Result: Relative humidity, as a fraction, in 1. Errors: `non_finite`, `out_of_range`. Example: `Ip.Rel_Hum_From_Vap_Pres (77.0, 0.2)`.
### Sat_Air_Enthalpy
**In plain words:** Tells you the heat content of air that is full of water, at a given temperature and pressure. Use it for cooling-coil and drying work.

Call: `Ip.Sat_Air_Enthalpy (T_Dry_Bulb, Pressure)` returns `Value`; it is in `Ip` and `Ip32`. Inputs (type `Real`; units of `Si`, see the unit table for `Ip`): `t_dry_bulb` degC, -100 to 200; `pressure` Pa, above 0; the tests cover 1000 to 1000000. Result: Enthalpy of saturated air per kg of dry air, in J/kg. Errors: `inconsistent_inputs`, `non_finite`, `out_of_range`. Example: `Ip.Sat_Air_Enthalpy (77.0, 14.696)`.
### Sat_Hum_Ratio
**In plain words:** Tells you the most water that air can carry, in kg per kg of dry air, at a given temperature and pressure. Use it to know when air is full.

Call: `Ip.Sat_Hum_Ratio (T_Dry_Bulb, Pressure)` returns `Value`; it is in `Ip` and `Ip32`. Inputs (type `Real`; units of `Si`, see the unit table for `Ip`): `t_dry_bulb` degC, -100 to 200; `pressure` Pa, above 0; the tests cover 1000 to 1000000. Result: Humidity ratio of saturated air, in kg/kg. Errors: `inconsistent_inputs`, `non_finite`, `out_of_range`. Example: `Ip.Sat_Hum_Ratio (77.0, 14.696)`.
### Sat_Vap_Pres
**In plain words:** Tells you the most water vapour that air can hold at a given temperature, written as a pressure. Use it as the base of most humidity work.

Call: `Ip.Sat_Vap_Pres (T_Dry_Bulb)` returns `Value`; it is in `Si`, `Si32`, `Ip` and `Ip32`. Inputs (type `Real`; units of `Si`, see the unit table for `Ip`): `t_dry_bulb` degC, -100 to 200. Result: Saturation vapour pressure, in Pa. Errors: `non_finite`, `out_of_range`. Example: `Ip.Sat_Vap_Pres (77.0)`.
### Sea_Level_Pressure
**In plain words:** Tells you what the pressure would be at sea level, when you know the pressure at your height. Use it to compare readings from places at different heights.

Call: `Ip.Sea_Level_Pressure (Station_Pressure, Altitude, T_Dry_Bulb)` returns `Value`; it is in `Ip` and `Ip32`. Inputs (type `Real`; units of `Si`, see the unit table for `Ip`): `station_pressure` Pa, no limit in the code; the tests cover 30000 to 110000; `altitude` m, no limit in the code; the tests cover -500 to 10000; `t_dry_bulb` degC, no limit in the code; the tests cover -100 to 200. Result: Pressure reduced to sea level, in Pa. Errors: `non_finite`, `out_of_range`. Example: `Ip.Sea_Level_Pressure (14.0, 328.0, 77.0)`.
### Specific_Hum_From_Hum_Ratio
**In plain words:** Changes a humidity ratio into a specific humidity. The first counts water per kg of dry air. The second counts water per kg of moist air.

Call: `Ip.Specific_Hum_From_Hum_Ratio (Hum_Ratio)` returns `Value`; it is in `Ip` and `Ip32`. Inputs (type `Real`; units of `Si`, see the unit table for `Ip`): `hum_ratio` kg/kg, 0 or more. Result: Specific humidity, in kg/kg. Errors: `non_finite`, `out_of_range`. Example: `Ip.Specific_Hum_From_Hum_Ratio (0.01)`.
### Standard_Atm_Pressure
**In plain words:** Tells you the air pressure of a standard atmosphere at a height above sea level. Use it when you have no barometer reading.

Call: `Ip.Standard_Atm_Pressure (Altitude)` returns `Value`; it is in `Ip` and `Ip32`. Inputs (type `Real`; units of `Si`, see the unit table for `Ip`): `altitude` m, no limit in the code; the tests cover -500 to 10000. Result: Pressure of the standard atmosphere, in Pa. Errors: `non_finite`, `out_of_range`. Example: `Ip.Standard_Atm_Pressure (328.0)`.
### Standard_Atm_Temperature
**In plain words:** Tells you the air temperature of a standard atmosphere at a height above sea level. Use it as a default when you have no measured temperature.

Call: `Ip.Standard_Atm_Temperature (Altitude)` returns `Value`; it is in `Ip` and `Ip32`. Inputs (type `Real`; units of `Si`, see the unit table for `Ip`): `altitude` m, no limit in the code; the tests cover -500 to 10000. Result: Temperature of the standard atmosphere, in degC. Errors: `non_finite`. Example: `Ip.Standard_Atm_Temperature (328.0)`.
### Station_Pressure
**In plain words:** Tells you the pressure that a barometer shows at your height, when you know the sea-level pressure of a weather report. It is the reverse of `sea_level_pressure`.

Call: `Ip.Station_Pressure (Sea_Level_Pressure, Altitude, T_Dry_Bulb)` returns `Value`; it is in `Ip` and `Ip32`. Inputs (type `Real`; units of `Si`, see the unit table for `Ip`): `sea_level_pressure` Pa, no limit in the code; the tests cover 30000 to 110000; `altitude` m, no limit in the code; the tests cover -500 to 10000; `t_dry_bulb` degC, no limit in the code; the tests cover -100 to 200. Result: Pressure at the station, in Pa. Errors: `non_finite`, `out_of_range`. Example: `Ip.Station_Pressure (14.696, 328.0, 77.0)`.
### T_Dew_Point_From_Hum_Ratio
**In plain words:** Tells you the dew point when you know how much water the air holds by mass. Use it when your data is a humidity ratio.

Call: `Ip.T_Dew_Point_From_Hum_Ratio (Dry, Hum, P)` returns `Value`; it is in `Ip` and `Ip32`. Inputs (type `Real`; units of `Si`, see the unit table for `Ip`): `t_dry_bulb` degC, -100 to 200; `hum_ratio` kg/kg, 0 or more; `pressure` Pa, above 0; the tests cover 1000 to 1000000. Result: Dew-point temperature, in degC. Errors: `no_convergence`, `non_finite`, `out_of_range`. Example: `Ip.T_Dew_Point_From_Hum_Ratio (77.0, 0.01, 14.696)`.
### T_Dew_Point_From_Rel_Hum
**In plain words:** Tells you the temperature at which the air starts to drop water, when you know the temperature and the relative humidity. Use it to check if a wall or a pipe will get wet.

Call: `Ip.T_Dew_Point_From_Rel_Hum (Dry, Rh)` returns `Value`; it is in `Ip` and `Ip32`. Inputs (type `Real`; units of `Si`, see the unit table for `Ip`): `t_dry_bulb` degC, -100 to 200; `rel_hum` 1, 0 to 1. Result: Dew-point temperature, in degC. Errors: `no_convergence`, `non_finite`, `out_of_range`. Example: `Ip.T_Dew_Point_From_Rel_Hum (77.0, 0.5)`.
### T_Dew_Point_From_T_Wet_Bulb
**In plain words:** Tells you the dew point when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

Call: `Ip.T_Dew_Point_From_T_Wet_Bulb (Dry, Wet, P)` returns `Value`; it is in `Ip` and `Ip32`. Inputs (type `Real`; units of `Si`, see the unit table for `Ip`): `t_dry_bulb` degC, -100 to 200; `t_wet_bulb` degC, -100 to 200, and not above the dry-bulb temperature; `pressure` Pa, above 0; the tests cover 1000 to 1000000. Result: Dew-point temperature, in degC. Errors: `inconsistent_inputs`, `no_convergence`, `non_finite`, `out_of_range`. Example: `Ip.T_Dew_Point_From_T_Wet_Bulb (77.0, 65.0, 14.696)`.
### T_Dew_Point_From_Vap_Pres
**In plain words:** Tells you the dew point when you know the vapour pressure. Use it when your data is a pressure of water vapour.

Call: `Ip.T_Dew_Point_From_Vap_Pres (Dry, Pw)` returns `Value`; it is in `Ip` and `Ip32`. Inputs (type `Real`; units of `Si`, see the unit table for `Ip`): `t_dry_bulb` degC, -100 to 200; `vap_pres` Pa, 0.0014051 to 1555074. Result: Dew-point temperature, in degC. Errors: `no_convergence`, `non_finite`, `out_of_range`. Example: `Ip.T_Dew_Point_From_Vap_Pres (77.0, 0.2)`.
### T_Dry_Bulb_From_Enthalpy_And_Hum_Ratio
**In plain words:** Tells you the air temperature when you know the heat content and the humidity ratio. Use it to undo a moist-air enthalpy calculation.

Call: `Ip.T_Dry_Bulb_From_Enthalpy_And_Hum_Ratio (Enthalpy, Hum_Ratio)` returns `Value`; it is in `Ip` and `Ip32`. Inputs (type `Real`; units of `Si`, see the unit table for `Ip`): `enthalpy` J/kg, no limit in the code; the tests cover -60000 to 2400000; `hum_ratio` kg/kg, 0 or more. Result: Dry-bulb temperature, in degC. Errors: `non_finite`, `out_of_range`. Example: `Ip.T_Dry_Bulb_From_Enthalpy_And_Hum_Ratio (30.0, 0.01)`.
### T_Dry_Bulb_From_Moist_Air_Volume_And_Hum_Ratio
**In plain words:** Tells you the air temperature when you know the volume of the air and the humidity ratio. Use it to undo a moist-air volume calculation.

Call: `Ip.T_Dry_Bulb_From_Moist_Air_Volume_And_Hum_Ratio (V, Hum, P)` returns `Value`; it is in `Ip` and `Ip32`. Inputs (type `Real`; units of `Si`, see the unit table for `Ip`): `volume` m3/kg, no limit in the code; the tests cover 0.5 to 1.5; `hum_ratio` kg/kg, 0 or more; `pressure` Pa, above 0; the tests cover 1000 to 1000000. Result: Dry-bulb temperature, in degC. Errors: `non_finite`, `out_of_range`. Example: `Ip.T_Dry_Bulb_From_Moist_Air_Volume_And_Hum_Ratio (14.0, 0.01, 14.696)`.
### T_Fahrenheit_From_T_Rankine
**In plain words:** Changes a temperature from degrees Rankine to degrees Fahrenheit. Use it to show an absolute IP temperature in a common scale.

Call: `Ip.T_Fahrenheit_From_T_Rankine (T_Rankine)` returns `Value`; it is in `Ip` and `Ip32`. Inputs (type `Real`; units of `Si`, see the unit table for `Ip`): `t_rankine` degR, no limit in the code; the tests cover 311.67 to 851.67. Result: Temperature in degrees Fahrenheit, in degF. Errors: `non_finite`, `out_of_range`. Example: `Ip.T_Fahrenheit_From_T_Rankine (537.0)`.
### T_Rankine_From_T_Fahrenheit
**In plain words:** Changes a temperature from degrees Fahrenheit to degrees Rankine. Use it for work in inch-pound (IP) units.

Call: `Ip.T_Rankine_From_T_Fahrenheit (T_Fahrenheit)` returns `Value`; it is in `Ip` and `Ip32`. Inputs (type `Real`; units of `Si`, see the unit table for `Ip`): `t_fahrenheit` degF, no limit in the code; the tests cover -148 to 392. Result: Temperature in degrees Rankine, in degR. Errors: `non_finite`, `out_of_range`. Example: `Ip.T_Rankine_From_T_Fahrenheit (77.0)`.
### T_Wet_Bulb_From_Hum_Ratio
**In plain words:** Tells you what a wet-bulb thermometer would show, when you know how much water the air holds by mass. Use it when your data is a humidity ratio.

Call: `Ip.T_Wet_Bulb_From_Hum_Ratio (Dry, Hum, P)` returns `Value`; it is in `Ip` and `Ip32`. Inputs (type `Real`; units of `Si`, see the unit table for `Ip`): `t_dry_bulb` degC, -100 to 200; `hum_ratio` kg/kg, 0 or more; `pressure` Pa, above 0; the tests cover 1000 to 1000000. Result: Wet-bulb temperature, in degC. Errors: `no_convergence`, `non_finite`, `out_of_range`. Example: `Ip.T_Wet_Bulb_From_Hum_Ratio (77.0, 0.01, 14.696)`.
### T_Wet_Bulb_From_Rel_Hum
**In plain words:** Tells you what a wet-bulb thermometer would show, when you know the temperature, the relative humidity and the pressure. Use it for cooling and heat-stress work.

Call: `Ip.T_Wet_Bulb_From_Rel_Hum (Dry, Rh, P)` returns `Value`; it is in `Ip` and `Ip32`. Inputs (type `Real`; units of `Si`, see the unit table for `Ip`): `t_dry_bulb` degC, -100 to 200; `rel_hum` 1, 0 to 1; `pressure` Pa, above 0; the tests cover 1000 to 1000000. Result: Wet-bulb temperature, in degC. Errors: `inconsistent_inputs`, `no_convergence`, `non_finite`, `out_of_range`. Example: `Ip.T_Wet_Bulb_From_Rel_Hum (77.0, 0.5, 14.696)`.
### T_Wet_Bulb_From_T_Dew_Point
**In plain words:** Tells you what a wet-bulb thermometer would show, when you know the dew point. Use it when a dew-point sensor is your source.

Call: `Ip.T_Wet_Bulb_From_T_Dew_Point (Dry, Dew, P)` returns `Value`; it is in `Ip` and `Ip32`. Inputs (type `Real`; units of `Si`, see the unit table for `Ip`): `t_dry_bulb` degC, -100 to 200; `t_dew_point` degC, -100 to 200, and not above the dry-bulb temperature; `pressure` Pa, above 0; the tests cover 1000 to 1000000. Result: Wet-bulb temperature, in degC. Errors: `inconsistent_inputs`, `no_convergence`, `non_finite`, `out_of_range`. Example: `Ip.T_Wet_Bulb_From_T_Dew_Point (77.0, 55.0, 14.696)`.
### Vap_Pres_From_Hum_Ratio
**In plain words:** Tells you the vapour pressure of the air when you know the humidity ratio and the air pressure. Use it to move from a mass view to a pressure view of the water.

Call: `Ip.Vap_Pres_From_Hum_Ratio (Hum_Ratio, Pressure)` returns `Value`; it is in `Si`, `Si32`, `Ip` and `Ip32`. Inputs (type `Real`; units of `Si`, see the unit table for `Ip`): `hum_ratio` kg/kg, 0 or more; `pressure` Pa, above 0; the tests cover 1000 to 1000000. Result: Vapour pressure, in Pa. Errors: `non_finite`, `out_of_range`. Example: `Ip.Vap_Pres_From_Hum_Ratio (0.01, 14.696)`.
### Vap_Pres_From_Rel_Hum
**In plain words:** Tells you how much water vapour the air holds, as a pressure, when you know the temperature and the relative humidity. Use it when a sensor gives relative humidity.

Call: `Ip.Vap_Pres_From_Rel_Hum (T_Dry_Bulb, Rel_Hum)` returns `Value`; it is in `Si`, `Si32`, `Ip` and `Ip32`. Inputs (type `Real`; units of `Si`, see the unit table for `Ip`): `t_dry_bulb` degC, -100 to 200; `rel_hum` 1, 0 to 1. Result: Vapour pressure, in Pa. Errors: `non_finite`. Example: `Ip.Vap_Pres_From_Rel_Hum (77.0, 0.5)`.
### Vap_Pres_From_T_Dew_Point
**In plain words:** Tells you how much water vapour the air holds when you know its dew point. Use it when a dew-point sensor is your source.

Call: `Ip.Vap_Pres_From_T_Dew_Point (T_Dew_Point)` returns `Value`; it is in `Si`, `Si32`, `Ip` and `Ip32`. Inputs (type `Real`; units of `Si`, see the unit table for `Ip`): `t_dew_point` degC, -100 to 200. Result: Vapour pressure, in Pa. Errors: `non_finite`, `out_of_range`. Example: `Ip.Vap_Pres_From_T_Dew_Point (55.0)`.
### Vapor_Pressure_Deficit
**In plain words:** Tells you how much more water vapour the air could still take. Use it for plants, drying and other work where dryness of the air matters.

Call: `Ip.Vapor_Pressure_Deficit (T_Dry_Bulb, Hum_Ratio, Pressure)` returns `Value`; it is in `Ip` and `Ip32`. Inputs (type `Real`; units of `Si`, see the unit table for `Ip`): `t_dry_bulb` degC, -100 to 200; `hum_ratio` kg/kg, 0 or more; `pressure` Pa, above 0; the tests cover 1000 to 1000000. Result: Vapour pressure deficit, in Pa. Errors: `non_finite`, `out_of_range`. Example: `Ip.Vapor_Pressure_Deficit (77.0, 0.01, 14.696)`.

Not in this language: t_celsius_from_t_kelvin, t_kelvin_from_t_celsius. Use the other temperature conversions of this page, or add 273.15 yourself.

## Comfort and air process functions in detail

Each section below has the plain words, the call, the inputs, the result and the errors of one function. The order is the order of the functions page.

### Heat_Index_F

**In plain words:** Tells you how hot the air feels when it is warm and humid. Use it for a weather station or a work-safety log.

**Call:** `Ricemath_Psychro.Comfort.Heat_Index_F (T_F, Rel_Hum)` returns `Value`. The generic package is made with `Real` (`Float` or `Long_Float`).

**Inputs:**

- `t_f`: air temperature, in degF. Allowed: 80 or more.
- `rel_hum`: relative humidity as a fraction. Allowed: 0.4 to 1.

**Result:** Heat index, in degF.

**Result in this language:** a number.

**Errors:**

- `t_f` is below 80 or `rel_hum` is below 0.4 (the fitted range). The error kind is `out_of_range`.
- `rel_hum` is above 1 or below 0. The error kind is `out_of_range`.

The function returns a `Value` with `Ok` false and an error kind. It does not raise an exception.

### Heat_Index_C

**In plain words:** The same 'feels like' heat value, with the temperature in degC.

**Call:** `Ricemath_Psychro.Comfort.Heat_Index_C (T_C, Rel_Hum)` returns `Value`. The generic package is made with `Real` (`Float` or `Long_Float`).

**Inputs:**

- `t_c`: air temperature, in degC. Allowed: 26.67 (80 degF) or more.
- `rel_hum`: relative humidity as a fraction. Allowed: 0.4 to 1.

**Result:** Heat index, in degC.

**Result in this language:** a number.

**Errors:**

- `t_c` is below 26.67 or `rel_hum` is below 0.4. The error kind is `out_of_range`.
- An input is NaN or infinite. The error kind is `non_finite`.

The function returns a `Value` with `Ok` false and an error kind. It does not raise an exception.

### Heat_Index_F_Or_Air

**In plain words:** Gives the heat index in degF, or the air temperature when the heat index does not apply.

**Call:** `Ricemath_Psychro.Comfort.Heat_Index_F_Or_Air (T_F, Rel_Hum)` returns `Value`. The generic package is made with `Real` (`Float` or `Long_Float`).

**Inputs:**

- `t_f`: air temperature, in degF.
- `rel_hum`: relative humidity as a fraction, 0 to 1.

**Result:** Heat index, or `t_f` outside the fitted range.

**Result in this language:** a number.

**Errors:**

- An input is NaN or infinite, or `rel_hum` is outside 0 to 1.

The function returns a `Value` with `Ok` false and an error kind. It does not raise an exception.

### Heat_Index_C_Or_Air

**In plain words:** Gives the heat index in degC, or the air temperature when the heat index does not apply.

**Call:** `Ricemath_Psychro.Comfort.Heat_Index_C_Or_Air (T_C, Rel_Hum)` returns `Value`. The generic package is made with `Real` (`Float` or `Long_Float`).

**Inputs:**

- `t_c`: air temperature, in degC.
- `rel_hum`: relative humidity as a fraction, 0 to 1.

**Result:** Heat index, or `t_c` outside the fitted range.

**Result in this language:** a number.

**Errors:**

- An input is NaN or infinite, or `rel_hum` is outside 0 to 1.

The function returns a `Value` with `Ok` false and an error kind. It does not raise an exception.

### Heat_Index_In_Fitted_Range

**In plain words:** Tells you whether the heat index formula applies to a temperature and humidity.

**Call:** `Ricemath_Psychro.Comfort.Heat_Index_In_Fitted_Range (T_F, Rel_Hum)` returns `Boolean`. The generic package is made with `Real` (`Float` or `Long_Float`).

**Inputs:**

- `t_f`: air temperature, in degF.
- `rel_hum`: relative humidity as a fraction.

**Result:** `true` when `t_f` is 80 or more and `rel_hum` is 0.4 or more.

**Result in this language:** true when inside, false when outside.

**Errors:**

- It does not fail. A NaN gives `false`.

### Wind_Chill_F

**In plain words:** Tells you how cold the air feels with the wind. Use it for cold-weather displays.

**Call:** `Ricemath_Psychro.Comfort.Wind_Chill_F (T_F, V_Mph)` returns `Value`. The generic package is made with `Real` (`Float` or `Long_Float`).

**Inputs:**

- `t_f`: air temperature, in degF. Allowed: 50 or less.
- `v_mph`: wind speed, in miles per hour. Allowed: more than 3.

**Result:** Wind chill, in degF.

**Result in this language:** a number.

**Errors:**

- `t_f` is above 50 or `v_mph` is 3 or less. The error kind is `out_of_range`.
- An input is NaN or infinite. The error kind is `non_finite`.

The function returns a `Value` with `Ok` false and an error kind. It does not raise an exception.

### Wind_Chill_F_Or_Air

**In plain words:** Gives the wind chill in degF, or the air temperature when the wind chill does not apply.

**Call:** `Ricemath_Psychro.Comfort.Wind_Chill_F_Or_Air (T_F, V_Mph)` returns `Value`. The generic package is made with `Real` (`Float` or `Long_Float`).

**Inputs:**

- `t_f`: air temperature, in degF.
- `v_mph`: wind speed, in miles per hour.

**Result:** Wind chill, or `t_f` outside the valid range.

**Result in this language:** a number.

**Errors:**

- An input is NaN or infinite.

The function returns a `Value` with `Ok` false and an error kind. It does not raise an exception.

### Wind_Chill_C

**In plain words:** The same wind chill, with the temperature in degC and the wind in km/h.

**Call:** `Ricemath_Psychro.Comfort.Wind_Chill_C (T_C, V_Kmh)` returns `Value`. The generic package is made with `Real` (`Float` or `Long_Float`).

**Inputs:**

- `t_c`: air temperature, in degC. Allowed: 10 or less.
- `v_kmh`: wind speed, in km/h. Allowed: more than 4.828032.

**Result:** Wind chill, in degC.

**Result in this language:** a number.

**Errors:**

- `t_c` is above 10 or `v_kmh` is too low. The error kind is `out_of_range`.
- An input is NaN or infinite. The error kind is `non_finite`.

The function returns a `Value` with `Ok` false and an error kind. It does not raise an exception.

### Wind_Chill_C_Or_Air

**In plain words:** Gives the wind chill in degC, or the air temperature when the wind chill does not apply.

**Call:** `Ricemath_Psychro.Comfort.Wind_Chill_C_Or_Air (T_C, V_Kmh)` returns `Value`. The generic package is made with `Real` (`Float` or `Long_Float`).

**Inputs:**

- `t_c`: air temperature, in degC.
- `v_kmh`: wind speed, in km/h.

**Result:** Wind chill, or `t_c` outside the valid range.

**Result in this language:** a number.

**Errors:**

- An input is NaN or infinite.

The function returns a `Value` with `Ok` false and an error kind. It does not raise an exception.

### Humidex

**In plain words:** Tells you how hot and humid the air feels in the Canadian humidex scale.

**Call:** `Ricemath_Psychro.Comfort.Humidex (T_C, Dew_Point_C)` returns `Value`. The generic package is made with `Real` (`Float` or `Long_Float`).

**Inputs:**

- `t_c`: air temperature, in degC.
- `dew_point_c`: dew point, in degC. Allowed: above -273.15 and not above `t_c`.

**Result:** Humidex (a number on a degC-like scale).

**Result in this language:** a number.

**Errors:**

- `dew_point_c` is above `t_c`. The error kind is `inconsistent_inputs`.
- `dew_point_c` is at or below -273.15. The error kind is `out_of_range`.
- An input is NaN or infinite. The error kind is `non_finite`.

The function returns a `Value` with `Ok` false and an error kind. It does not raise an exception.

### Humidex_Band

**In plain words:** Puts a humidex value into one of five ranges.

**Call:** `Ricemath_Psychro.Comfort.Band (H)` returns `Humidex_Band`. The generic package is made with `Real` (`Float` or `Long_Float`). This function has the Ada name `Band`.

**Inputs:**

- `h`: a humidex value.

**Result:** One of `Under20`, `From20To29`, `From30To39`, `From40To45`, `Over45`.

**Result in this language:** a `Humidex_Band` value.

**Errors:**

- It does not fail. A NaN gives `Under20`.

### Mix_Streams

**In plain words:** Mixes two air streams and gives the state of the mixture. Use it for return air and outside air.

**Call:** `Ricemath_Psychro.Process.Mix_Streams (M1, T1, W1, M2, T2, W2, Pressure)` returns `Mix_Result`. The generic package is made with `Real` (`Float` or `Long_Float`).

**Inputs:** `m1`, `m2` (dry-air flows, kg/s, above 0); `t1`, `t2` (degC); `w1`, `w2` (humidity ratios, kg/kg, 0 or more); `pressure` (Pa, above 0).

**Result:** A `MixResult` with the dry-air flow, the dry-bulb temperature, the humidity ratio, the enthalpy, the relative humidity and `fog`. When `fog` is true, liquid water forms; the state shown is the formal one and the true final state is not computed.

**Result in this language:** a record with the fields `dry_air_flow`, `t_dry_bulb`, `hum_ratio`, `enthalpy`, `rel_hum` and `fog`.

**Errors:** a flow is 0 or below, a humidity ratio is below 0, the pressure is 0 or below, or a number is not finite.

The function returns a `Value` with `Ok` false and an error kind. It does not raise an exception.

### Mix_Fraction_For_Temperature

**In plain words:** Finds the share of stream 1 in the mixture that gives a wanted temperature.

**Call:** `Ricemath_Psychro.Process.Mix_Fraction_For_Temperature (T1, W1, T2, W2, T_Target, Pressure)` returns `Value`. The generic package is made with `Real` (`Float` or `Long_Float`).

**Inputs:** `t1`, `w1`, `t2`, `w2`, `t_target` (degC) and `pressure` (Pa).

**Result:** The dry-air mass fraction of stream 1, from 0 to 1.

**Result in this language:** a number.

**Errors:** `t_target` is outside the two stream temperatures, or `t1` equals `t2`.

The function returns a `Value` with `Ok` false and an error kind. It does not raise an exception.

### Mix_Fraction_For_Humidity

**In plain words:** Finds the share of stream 1 that gives a wanted humidity ratio: `(w_target - w2) / (w1 - w2)`.

**Call:** `Ricemath_Psychro.Process.Mix_Fraction_For_Humidity (W1, W2, W_Target)` returns `Value`. The generic package is made with `Real` (`Float` or `Long_Float`).

**Inputs:** `w1`, `w2`, `w_target` (kg/kg).

**Result:** The dry-air mass fraction of stream 1, from 0 to 1.

**Result in this language:** a number.

**Errors:** `w_target` is outside the two streams, or `w1` equals `w2`.

The function returns a `Value` with `Ok` false and an error kind. It does not raise an exception.

### Sensible_Heat

**In plain words:** The heat to warm or cool air when its humidity ratio does not change, in W for a flow in kg/s.

**Call:** `Ricemath_Psychro.Process.Sensible_Heat (M, T_In, T_Out, W, Pressure)` returns `Value`. The generic package is made with `Real` (`Float` or `Long_Float`).

**Inputs:** `m` (kg/s), `t_in`, `t_out` (degC), `w` (kg/kg), `pressure` (Pa).

**Result:** `m (h(t_out, w) - h(t_in, w))`; positive for heating.

**Result in this language:** a number.

**Errors:** `w` is below 0 or the pressure is 0 or below.

The function returns a `Value` with `Ok` false and an error kind. It does not raise an exception.

### Coil_Loads

**In plain words:** The condensate and the heat taken out by a cooling coil that also dries the air, split into a sensible and a latent part.

**Call:** `Ricemath_Psychro.Process.Coil_Loads (M, T_In, W_In, T_Out, W_Out, T_Condensate)` returns `Coil_Result`. The generic package is made with `Real` (`Float` or `Long_Float`).

**Inputs:** `m` (kg/s), `t_in`, `w_in`, `t_out`, `w_out`, `t_condensate` (degC).

**Result:** `CoilLoads`: condensate flow, total, sensible, latent and sensible heat ratio. The split is a convention: the sensible part is the cooling at the outlet humidity ratio. The condensate enthalpy uses 4186 J/(kg K), a round value that is not from a read source.

**Result in this language:** a record with the fields `condensate_flow`, `total`, `sensible`, `latent` and `sensible_heat_ratio`.

**Errors:** a flow is 0 or below, a humidity ratio is below 0, or `w_out` is above `w_in`.

The function returns a `Value` with `Ok` false and an error kind. It does not raise an exception.

### Humidify_Steam

**In plain words:** The state of the air after steam is added. You give the specific enthalpy of the steam in the reference state of the crate (liquid water at 0 degC is 0); the crate has no steam table.

**Call:** `Ricemath_Psychro.Process.Humidify_Steam (M, T_In, W_In, Steam_Flow, Steam_Enthalpy, Pressure)` returns `State_Result`. The generic package is made with `Real` (`Float` or `Long_Float`).

**Inputs:** `m`, `steam_flow` (kg/s), `t_in` (degC), `w_in` (kg/kg), `steam_enthalpy` (J/kg), `pressure` (Pa).

**Result:** A `ProcessState` with temperature, humidity ratio, enthalpy and relative humidity.

**Result in this language:** a record with the fields `t_dry_bulb`, `hum_ratio`, `enthalpy` and `rel_hum`.

**Errors:** `m` is 0 or below, the steam flow or humidity ratio is below 0, or a number is not finite.

The function returns a `Value` with `Ok` false and an error kind. It does not raise an exception.

### Humidify_Adiabatic

**In plain words:** The state after a spray or pad humidifier or a direct evaporative cooler. The wet-bulb temperature stays constant.

**Call:** `Ricemath_Psychro.Process.Humidify_Adiabatic (T_In, W_In, Effectiveness, Pressure)` returns `State_Result`. The generic package is made with `Real` (`Float` or `Long_Float`).

**Inputs:** `t_in` (degC), `w_in` (kg/kg), `effectiveness` (0 to 1), `pressure` (Pa).

**Result:** A `ProcessState`; `t_out = t_in - effectiveness (t_in - t_wb)`.

**Result in this language:** a record with the fields `t_dry_bulb`, `hum_ratio`, `enthalpy` and `rel_hum`.

**Errors:** the effectiveness is outside 0 to 1, or the humidity ratio is below 0.

The function returns a `Value` with `Ok` false and an error kind. It does not raise an exception.

### Coil_Bypass

**In plain words:** The air state after a coil with a bypass factor: a share of the air passes the coil unchanged, the rest leaves saturated at the apparatus dew point. Textbooks often define the factor with temperatures, and then the values differ a little.

**Call:** `Ricemath_Psychro.Process.Coil_Bypass (T_In, W_In, T_Apparatus_Dew_Point, Bypass_Factor, Pressure)` returns `State_Result`. The generic package is made with `Real` (`Float` or `Long_Float`).

**Inputs:** `t_in` (degC), `w_in` (kg/kg), `t_apparatus_dew_point` (degC), `bypass_factor` (0 to 1), `pressure` (Pa).

**Result:** A `ProcessState`. Factor 1 gives the inlet air; factor 0 gives the saturated air.

**Result in this language:** a record with the fields `t_dry_bulb`, `hum_ratio`, `enthalpy` and `rel_hum`.

**Errors:** the bypass factor is outside 0 to 1, or the humidity ratio is below 0.

The function returns a `Value` with `Ok` false and an error kind. It does not raise an exception.

### Bypass_Factor_Of

**In plain words:** The bypass factor from enthalpies: `(h_out - h_adp) / (h_in - h_adp)`.

**Call:** `Ricemath_Psychro.Process.Bypass_Factor_Of (H_In, H_Out, H_Adp)` returns `Value`. The generic package is made with `Real` (`Float` or `Long_Float`).

**Inputs:** `h_in`, `h_out`, `h_adp` (J/kg of dry air).

**Result:** The factor, without a unit.

**Result in this language:** a number.

**Errors:** `h_in` equals `h_adp`.

The function returns a `Value` with `Ok` false and an error kind. It does not raise an exception.

### Dry_Air_Mass_Flow

**In plain words:** Turns a volume flow of moist air into a flow of dry air: `volume_flow / v`.

**Call:** `Ricemath_Psychro.Process.Dry_Air_Mass_Flow (Volume_Flow, T, W, Pressure)` returns `Value`. The generic package is made with `Real` (`Float` or `Long_Float`).

**Inputs:** `volume_flow` (m3/s, above 0), `t` (degC), `w` (kg/kg), `pressure` (Pa).

**Result:** The dry-air flow, in kg/s.

**Result in this language:** a number.

**Errors:** the volume flow is 0 or below, the humidity ratio is below 0, or the pressure is 0 or below.

The function returns a `Value` with `Ok` false and an error kind. It does not raise an exception.

Not in this language: `humidex_from_rh`.


## Release notes

Newest first.

### 0.1.1

First version of the Ada package. It has the public functions of the Rust crate, for `Float` and `Long_Float`, in SI and IP units. The functions that it does not have are on the lines "Not in this language". It is not in the Alire index yet.

## Licence

MIT or Apache-2.0, at your option.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-psychro/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-psychro/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Comfort indices and air processes

The packages `Ricemath_Psychro.Comfort` and `Ricemath_Psychro.Process` translate the Rust modules. Ada functions return a `Value` or a record, and raise the package exceptions on an invalid input. Relative humidity is a fraction from 0 to 1. The comfort functions use no heap allocation. The processes are in IP units.

```ada
V : constant Value := Ricemath_Psychro.Comfort.Heat_Index_F (90.0, 0.85); --  117.47 degF
```

Not offered in Ada yet: the 32-bit forms, the `_u` forms, `Humidex_From_RH` and the SI process forms. Use the plain functions of the Rust note `docs/expansion/air-processes-rs.md` for the list. `ada/tests/comfort_process_tests.adb` runs the checks.
