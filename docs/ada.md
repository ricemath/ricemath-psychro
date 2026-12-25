# Ada package ricemath_psychro

**Languages:** [Rust](https://github.com/ricemath/ricemath-psychro/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-psychro/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-psychro/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-psychro/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-psychro/blob/main/docs/c-api.md) | [Ada](https://github.com/ricemath/ricemath-psychro/blob/main/docs/ada.md) | [Excel](https://github.com/ricemath/ricemath-psychro/blob/main/docs/excel.md) | [R](https://github.com/ricemath/ricemath-psychro/blob/main/r/README.md) | [COBOL](https://github.com/ricemath/ricemath-psychro/blob/main/cobol/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-psychro/blob/main/csharp/README.md) | [Perl (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#perl) | [Java (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#java) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#matlab) | [PHP (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#vb)

## In plain words

Air always holds some water. `ricemath_psychro` is an Ada 2022 library that does the sums about air and the water in it. You give it a few facts, such as the air temperature and the relative humidity. It gives you other facts, such as the temperature at which water drops out of the air. Each function returns a value or an error. No function raises an exception.

## Install

With Alire, after the owner adds the crate to the index:

```sh
alr with ricemath_psychro
```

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

## Release notes

Newest first.

### 0.1.1

First version of the Ada package. It has every public function of the Rust crate, for `Float` and `Long_Float`, in SI and IP units. It is not in the Alire index yet.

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

`Humidex_From_Rh` finds the dew point with the same bisection as the Rust crate. Not offered in Ada: the `_u` forms, and the SI process forms (`mix_streams_si` and the other `_si` process functions). The reason: the Ada SI package has no enthalpy, wet-bulb or volume function, which these forms need. The IP process forms are in `Ricemath_Psychro.Process` without the `_ip` suffix. The 32-bit forms are the `Float` instance of each generic package. `Humidex_Band` is `Comfort.Band`. Use the plain functions of the Rust note `docs/expansion/air-processes-rs.md` for the list. `ada/tests/comfort_process_tests.adb` runs the checks.
