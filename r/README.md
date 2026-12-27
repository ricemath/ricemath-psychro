# ricemathpsychro

**Languages:** [Rust](https://github.com/ricemath/ricemath-psychro/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-psychro/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-psychro/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-psychro/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-psychro/blob/main/docs/c-api.md) | [Ada](https://github.com/ricemath/ricemath-psychro/blob/main/docs/ada.md) | [Excel](https://github.com/ricemath/ricemath-psychro/blob/main/docs/excel.md) | [R](https://github.com/ricemath/ricemath-psychro/blob/main/r/README.md) | [COBOL](https://github.com/ricemath/ricemath-psychro/blob/main/cobol/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-psychro/blob/main/csharp/README.md) | [Perl](https://github.com/ricemath/ricemath-psychro/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-psychro/blob/main/java/README.md) | [Fortran](https://github.com/ricemath/ricemath-psychro/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-psychro/blob/main/docs/matlab.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#kotlin) | [PHP (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#vb)

Air always holds some water. `ricemath-psychro` is a library that does the sums about air and the water in it. These sums have the name psychrometrics. You give the library a few facts, such as the air temperature and the relative humidity. It gives you other facts, such as the temperature at which water starts to drop out of the air. People who design heating and cooling systems use it, and so do people who work on weather, greenhouses and drying rooms. For example, a room is at 25 degrees Celsius with 50 % relative humidity. Water starts to drop on any surface in that room that is colder than 13.9 degrees Celsius, so you know if a cold pipe will get wet.

## Bulk calls with statistics

`psychro_bulk(name, ..., summary, limits, histogram, groups, first_row, values)` calculates a whole column with one of six functions (SI units): `moist_air_enthalpy`, `t_dry_bulb_from_enthalpy_and_hum_ratio`, `moist_air_volume`, `moist_air_density`, `dry_air_density` and `hum_ratio_from_vap_pres`. With no option you get the columns only. The statistics are optional arguments: they are calculated in the C library, in the same pass. The result has the named fields `values`, `status` and `stats`. A failed row has NaN and a status that is not zero, and it is left out of the statistics. `psychro_bulk_merge(a, b)` joins the results of two parts (two chunks or two threads). A call that the C library rejects raises an error with its code.

## Install

```sh
R CMD INSTALL r
```

- The package needs R 4.0 or newer, a C compiler and the `testthat` package if you want to run its tests.
- It calls the ricemath-psychro C library. Build that library first with `cargo build --release -p ricemath-psychro-capi`.
- Tell the installer where the library is. Set `RICEMATH_PSYCHRO_INCLUDE` to the folder `capi/generated` and `RICEMATH_PSYCHRO_LIBDIR` to the folder `target/release`.

Then add this line to your program:

```r
library(ricemathpsychro)
```

## Quick start

This program calculates the state of air at 25 degC, 50 % relative humidity and 101325 Pa (normal sea-level pressure). Relative humidity is a fraction from 0 to 1, not a percentage.

```r
library(ricemathpsychro)

air <- calc_from_rel_hum_si(25, 0.5, 101325)
cat(sprintf("dew point: %.2f degC\n", air[["t_dew_point"]]))
cat(sprintf("wet bulb: %.2f degC\n", air[["t_wet_bulb"]]))
cat(sprintf("enthalpy: %.0f J/kg\n", air[["moist_air_enthalpy"]]))
```

```text
dew point: 13.86 degC
wet bulb: 17.89 degC
enthalpy: 50322 J/kg
```

## Names and results

- Each function has the name from the list below, with a suffix for the unit system: `_si` or `_ip`. For example, `sat_vap_pres_si` and `sat_vap_pres_ip`.
- Add `_f32` after that for the 32-bit form, for example `sat_vap_pres_si_f32`.
- The four temperature-scale functions have no suffix for the unit system, only `_f32` where it exists.
- Each input is one number. A function with one result gives a number. A function with many results gives a named vector, as in the example above.
- `psychro_version()` gives the version of the C library.

## How to read an error

A function that cannot give a result raises an R error. The error has the class `ricemath_psychro_error`. It holds the `kind` of the fault (`non_finite`, `out_of_range`, `inconsistent_inputs` or `no_convergence`) and the name of the bad `input`. The program does not stop: you can catch the error with `tryCatch`.

This program gives 50 for 50 % relative humidity, but the limit is 1:

```r
library(ricemathpsychro)

e <- tryCatch(vap_pres_from_rel_hum_si(25, 50), error = function(e) e)
cat("kind:", e$kind, "\n")
cat("bad input:", e$input, "\n")
```

```text
kind: out_of_range
bad input: rel_hum
```

An input that is not one number, such as a vector or text, also raises an error.

## Functions

Each function below lists the SI form. The IP form has the same name, with units in degrees Fahrenheit, psi, pounds and feet.

### t_kelvin_from_t_celsius


**In plain words:** Changes a temperature from degrees Celsius to kelvin. Use it when a formula needs absolute temperature.

**Inputs:**

- `t_celsius`: temperature in degrees Celsius, in degC. Allowed: no limit in the code; the tests cover -100 to 200.

**Result:** Temperature in kelvin, in K.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.

**Method:** It adds 273.15 to the input.

### t_celsius_from_t_kelvin


**In plain words:** Changes a temperature from kelvin to degrees Celsius. Use it to show an absolute temperature in a common scale.

**Inputs:**

- `t_kelvin`: temperature in kelvin, in K. Allowed: no limit in the code; the tests cover 173.15 to 473.15.

**Result:** Temperature in degrees Celsius, in degC.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.

**Method:** It subtracts 273.15 from the input.

### t_rankine_from_t_fahrenheit


**In plain words:** Changes a temperature from degrees Fahrenheit to degrees Rankine. Use it for work in inch-pound (IP) units.

**Inputs:**

- `t_fahrenheit`: temperature in degrees Fahrenheit, in degF. Allowed: no limit in the code; the tests cover -148 to 392.

**Result:** Temperature in degrees Rankine, in degR.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- The shift gives a result that is not finite. The error kind is `out_of_range`.

**Method:** It adds 459.67 to the input.

### t_fahrenheit_from_t_rankine


**In plain words:** Changes a temperature from degrees Rankine to degrees Fahrenheit. Use it to show an absolute IP temperature in a common scale.

**Inputs:**

- `t_rankine`: temperature in degrees Rankine, in degR. Allowed: no limit in the code; the tests cover 311.67 to 851.67.

**Result:** Temperature in degrees Fahrenheit, in degF.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- The shift gives a result that is not finite. The error kind is `out_of_range`.

**Method:** It subtracts 459.67 from the input.

### sat_vap_pres


**In plain words:** Tells you the most water vapour that air can hold at a given temperature, written as a pressure. Use it as the base of most humidity work.

**Inputs:**

- `t_dry_bulb`: dry-bulb temperature (the air temperature that an ordinary thermometer shows), in degC. Allowed: -100 to 200.

**Result:** Saturation vapour pressure, in Pa.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- `t_dry_bulb` is outside -100 to 200. The error kind is `out_of_range`.

**Method:** It evaluates the published saturation-pressure formulas, one for ice and one for liquid water.

### vap_pres_from_rel_hum


**In plain words:** Tells you how much water vapour the air holds, as a pressure, when you know the temperature and the relative humidity. Use it when a sensor gives relative humidity.

**Inputs:**

- `t_dry_bulb`: dry-bulb temperature (the air temperature that an ordinary thermometer shows), in degC. Allowed: -100 to 200.
- `rel_hum`: relative humidity, as a fraction (0.5 means 50 %), in 1. Allowed: 0 to 1.

**Result:** Vapour pressure, in Pa.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- `t_dry_bulb` or `rel_hum` is outside its range. A common cause is 50 for 50 %. Pass 0.5.

**Method:** It multiplies the saturation pressure by the relative humidity.

### rel_hum_from_vap_pres


**In plain words:** Tells you how full of water the air is, as a fraction, when you know the vapour pressure. Use it to show a humidity that people know.

**Inputs:**

- `t_dry_bulb`: dry-bulb temperature (the air temperature that an ordinary thermometer shows), in degC. Allowed: -100 to 200.
- `vap_pres`: partial pressure of the water vapour in the air, in Pa. Allowed: 0 or more.

**Result:** Relative humidity, as a fraction, in 1.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- `vap_pres` is negative, `t_dry_bulb` is outside -100 to 200, or the result overflows. The error kind is `out_of_range`.

**Method:** It divides the vapour pressure by the saturation pressure.

### vap_pres_from_t_dew_point


**In plain words:** Tells you how much water vapour the air holds when you know its dew point. Use it when a dew-point sensor is your source.

**Inputs:**

- `t_dew_point`: dew-point temperature (the temperature at which the air starts to drop water), in degC. Allowed: -100 to 200.

**Result:** Vapour pressure, in Pa.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- `t_dew_point` is outside -100 to 200. The error kind is `out_of_range`.

**Method:** It takes the saturation pressure at the dew point.

### vap_pres_from_hum_ratio


**In plain words:** Tells you the vapour pressure of the air when you know the humidity ratio and the air pressure. Use it to move from a mass view to a pressure view of the water.

**Inputs:**

- `hum_ratio`: humidity ratio (kg of water per kg of dry air), in kg/kg. Allowed: 0 or more.
- `pressure`: total air pressure, in Pa. Allowed: above 0; the tests cover 1000 to 1000000.

**Result:** Vapour pressure, in Pa.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- `hum_ratio` is negative or `pressure` is 0 or below. The error kind is `out_of_range`.

**Method:** It splits the total pressure in proportion to the amounts of water and dry air.

### vapor_pressure_deficit


**In plain words:** Tells you how much more water vapour the air could still take. Use it for plants, drying and other work where dryness of the air matters.

**Inputs:**

- `t_dry_bulb`: dry-bulb temperature (the air temperature that an ordinary thermometer shows), in degC. Allowed: -100 to 200.
- `hum_ratio`: humidity ratio (kg of water per kg of dry air), in kg/kg. Allowed: 0 or more.
- `pressure`: total air pressure, in Pa. Allowed: above 0; the tests cover 1000 to 1000000.

**Result:** Vapour pressure deficit, in Pa.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- `t_dry_bulb` is outside its range, `hum_ratio` is negative, or `pressure` is 0 or below. The error kind is `out_of_range`.

**Method:** It subtracts the actual vapour pressure from the saturation pressure.

### hum_ratio_from_vap_pres


**In plain words:** Tells you how many kg of water the air holds for each kg of dry air, when you know the vapour pressure. Use it to move from a pressure view to a mass view.

**Inputs:**

- `vap_pres`: partial pressure of the water vapour in the air, in Pa. Allowed: 0 or more.
- `pressure`: total air pressure, in Pa. Allowed: above 0; the tests cover 1000 to 1000000.

**Result:** Humidity ratio, in kg/kg.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- `vap_pres` is negative, `pressure` is 0 or below, or the result overflows. The error kind is `out_of_range`.
- `vap_pres` is not below `pressure`. The error kind is `inconsistent_inputs`.

**Method:** It uses the ratio of the molar masses of water and dry air.

### hum_ratio_from_rel_hum


**In plain words:** Tells you how many kg of water the air holds for each kg of dry air, when you know the temperature, the relative humidity and the pressure. Use it when a sensor gives relative humidity.

**Inputs:**

- `t_dry_bulb`: dry-bulb temperature (the air temperature that an ordinary thermometer shows), in degC. Allowed: -100 to 200.
- `rel_hum`: relative humidity, as a fraction (0.5 means 50 %), in 1. Allowed: 0 to 1.
- `pressure`: total air pressure, in Pa. Allowed: above 0; the tests cover 1000 to 1000000.

**Result:** Humidity ratio, in kg/kg.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- An input is outside its allowed range. The error kind is `out_of_range`.
- The vapour pressure is not below `pressure`. The error kind is `inconsistent_inputs`.

**Method:** It finds the vapour pressure from the relative humidity, then converts it to a humidity ratio.

### rel_hum_from_hum_ratio


**In plain words:** Tells you the relative humidity when you know how much water the air holds by mass. Use it to show a humidity that people know.

**Inputs:**

- `t_dry_bulb`: dry-bulb temperature (the air temperature that an ordinary thermometer shows), in degC. Allowed: -100 to 200.
- `hum_ratio`: humidity ratio (kg of water per kg of dry air), in kg/kg. Allowed: 0 or more.
- `pressure`: total air pressure, in Pa. Allowed: above 0; the tests cover 1000 to 1000000.

**Result:** Relative humidity, as a fraction, in 1.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- `hum_ratio` is negative, `pressure` is 0 or below, `t_dry_bulb` is outside -100 to 200, or the result overflows. The error kind is `out_of_range`.

**Method:** It converts the humidity ratio to a vapour pressure, then divides by the saturation pressure.

### hum_ratio_from_t_dew_point


**In plain words:** Tells you the humidity ratio of the air when you know its dew point and the pressure. Use it when a dew-point sensor is your source.

**Inputs:**

- `t_dew_point`: dew-point temperature (the temperature at which the air starts to drop water), in degC. Allowed: -100 to 200.
- `pressure`: total air pressure, in Pa. Allowed: above 0; the tests cover 1000 to 1000000.

**Result:** Humidity ratio, in kg/kg.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- `t_dew_point` is outside -100 to 200 or `pressure` is 0 or below. The error kind is `out_of_range`.
- The saturation pressure at the dew point is not below `pressure`. The error kind is `inconsistent_inputs`.

**Method:** It takes the saturation pressure at the dew point, then converts it to a humidity ratio.

### hum_ratio_from_t_wet_bulb


**In plain words:** Tells you the humidity ratio when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

**Inputs:**

- `t_dry_bulb`: dry-bulb temperature (the air temperature that an ordinary thermometer shows), in degC. Allowed: no limit in the code; the tests cover -100 to 200.
- `t_wet_bulb`: wet-bulb temperature (what a thermometer with a wet cloth on its tip shows), in degC. Allowed: -100 to 200, and not above the dry-bulb temperature.
- `pressure`: total air pressure, in Pa. Allowed: above 0; the tests cover 1000 to 1000000.

**Result:** Humidity ratio, in kg/kg.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- `t_wet_bulb` is outside -100 to 200, `pressure` is 0 or below, or an extreme `t_dry_bulb` makes the equation undefined. The error kind is `out_of_range`.
- `t_wet_bulb` is above `t_dry_bulb`, or the saturation pressure at the wet bulb is not below `pressure`. The error kind is `inconsistent_inputs`.

**Method:** It applies the published wet-bulb equation to the saturated humidity ratio at the wet bulb.

### specific_hum_from_hum_ratio


**In plain words:** Changes a humidity ratio into a specific humidity. The first counts water per kg of dry air. The second counts water per kg of moist air.

**Inputs:**

- `hum_ratio`: humidity ratio (kg of water per kg of dry air), in kg/kg. Allowed: 0 or more.

**Result:** Specific humidity, in kg/kg.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- `hum_ratio` is negative. The error kind is `out_of_range`.

**Method:** It divides the humidity ratio by one plus the humidity ratio.

### hum_ratio_from_specific_hum


**In plain words:** Changes a specific humidity into a humidity ratio. Use it when your data counts water per kg of moist air.

**Inputs:**

- `specific_hum`: specific humidity (kg of water per kg of moist air), in kg/kg. Allowed: 0 or more and below 1.

**Result:** Humidity ratio, in kg/kg.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- `specific_hum` is below 0, or is 1 or above. The error kind is `out_of_range`.

**Method:** It divides the specific humidity by one minus the specific humidity.

### sat_hum_ratio


**In plain words:** Tells you the most water that air can carry, in kg per kg of dry air, at a given temperature and pressure. Use it to know when air is full.

**Inputs:**

- `t_dry_bulb`: dry-bulb temperature (the air temperature that an ordinary thermometer shows), in degC. Allowed: -100 to 200.
- `pressure`: total air pressure, in Pa. Allowed: above 0; the tests cover 1000 to 1000000.

**Result:** Humidity ratio of saturated air, in kg/kg.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- An input is outside its allowed range. The error kind is `out_of_range`.
- The saturation pressure is not below `pressure`. The error kind is `inconsistent_inputs`.

**Method:** It converts the saturation vapour pressure to a humidity ratio.

### degree_of_saturation


**In plain words:** Tells you how full of water the air is, compared with full air at the same temperature and pressure. The answer is 0 for dry air and 1 for full air.

**Inputs:**

- `t_dry_bulb`: dry-bulb temperature (the air temperature that an ordinary thermometer shows), in degC. Allowed: -100 to 200.
- `hum_ratio`: humidity ratio (kg of water per kg of dry air), in kg/kg. Allowed: 0 or more.
- `pressure`: total air pressure, in Pa. Allowed: above 0; the tests cover 1000 to 1000000.

**Result:** Degree of saturation, in 1.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- `t_dry_bulb` is outside -100 to 200, `hum_ratio` is negative, `pressure` is 0 or below, or the result overflows. The error kind is `out_of_range`.
- The saturation pressure at `t_dry_bulb` is not below `pressure`. The error kind is `inconsistent_inputs`.

**Method:** It divides the humidity ratio by the saturated humidity ratio.

### t_dew_point_from_rel_hum


**In plain words:** Tells you the temperature at which the air starts to drop water, when you know the temperature and the relative humidity. Use it to check if a wall or a pipe will get wet.

**Inputs:**

- `t_dry_bulb`: dry-bulb temperature (the air temperature that an ordinary thermometer shows), in degC. Allowed: -100 to 200.
- `rel_hum`: relative humidity, as a fraction (0.5 means 50 %), in 1. Allowed: 0 to 1.

**Result:** Dew-point temperature, in degC.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- `t_dry_bulb` or `rel_hum` is outside its range, or `rel_hum` gives a vapour pressure below saturation at -100 degC. The error kind is `out_of_range`.
- The search for the answer does not reach its aim. The error kind is `no_convergence`. The search always ends, so this error is very rare.

**Method:** It finds the vapour pressure, then searches by bisection for the temperature where that pressure is the saturation pressure.

### t_dew_point_from_vap_pres


**In plain words:** Tells you the dew point when you know the vapour pressure. Use it when your data is a pressure of water vapour.

**Inputs:**

- `t_dry_bulb`: dry-bulb temperature (the air temperature that an ordinary thermometer shows), in degC. Allowed: -100 to 200.
- `vap_pres`: partial pressure of the water vapour in the air, in Pa. Allowed: 0.0014051 to 1555074.

**Result:** Dew-point temperature, in degC.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- `vap_pres` or `t_dry_bulb` is outside its range. The error kind is `out_of_range`.
- The search for the answer does not reach its aim. The error kind is `no_convergence`. The search always ends, so this error is very rare.

**Method:** It searches by bisection for the temperature where the saturation pressure equals the vapour pressure.

### t_dew_point_from_hum_ratio


**In plain words:** Tells you the dew point when you know how much water the air holds by mass. Use it when your data is a humidity ratio.

**Inputs:**

- `t_dry_bulb`: dry-bulb temperature (the air temperature that an ordinary thermometer shows), in degC. Allowed: -100 to 200.
- `hum_ratio`: humidity ratio (kg of water per kg of dry air), in kg/kg. Allowed: 0 or more.
- `pressure`: total air pressure, in Pa. Allowed: above 0; the tests cover 1000 to 1000000.

**Result:** Dew-point temperature, in degC.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- `hum_ratio` is negative, `pressure` is 0 or below, `t_dry_bulb` is outside -100 to 200, or the vapour pressure has no dew point in -100 to 200. The error kind is `out_of_range`.
- The search for the answer does not reach its aim. The error kind is `no_convergence`. The search always ends, so this error is very rare.

**Method:** It converts the humidity ratio to a vapour pressure, then searches by bisection for the dew point.

### t_dew_point_from_t_wet_bulb


**In plain words:** Tells you the dew point when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

**Inputs:**

- `t_dry_bulb`: dry-bulb temperature (the air temperature that an ordinary thermometer shows), in degC. Allowed: -100 to 200.
- `t_wet_bulb`: wet-bulb temperature (what a thermometer with a wet cloth on its tip shows), in degC. Allowed: -100 to 200, and not above the dry-bulb temperature.
- `pressure`: total air pressure, in Pa. Allowed: above 0; the tests cover 1000 to 1000000.

**Result:** Dew-point temperature, in degC.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- A temperature that the calculation needs is outside -100 to 200 degC, or `pressure` is 0 or below. The error kind is `out_of_range`.
- `t_wet_bulb` is above `t_dry_bulb`, or `pressure` is not above the saturation pressure that the calculation needs. The error kind is `inconsistent_inputs`.
- The search for the answer does not reach its aim. The error kind is `no_convergence`. The search always ends, so this error is very rare.

**Method:** It finds the humidity ratio from the wet bulb, then the dew point from that ratio.

### t_wet_bulb_from_rel_hum


**In plain words:** Tells you what a wet-bulb thermometer would show, when you know the temperature, the relative humidity and the pressure. Use it for cooling and heat-stress work.

**Inputs:**

- `t_dry_bulb`: dry-bulb temperature (the air temperature that an ordinary thermometer shows), in degC. Allowed: -100 to 200.
- `rel_hum`: relative humidity, as a fraction (0.5 means 50 %), in 1. Allowed: 0 to 1.
- `pressure`: total air pressure, in Pa. Allowed: above 0; the tests cover 1000 to 1000000.

**Result:** Wet-bulb temperature, in degC.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- `t_dry_bulb` or `rel_hum` is outside its range, `pressure` is 0 or below, or the solver needs a temperature outside -100 to 200 degC. The error kind is `out_of_range`.
- The vapour pressure is not below `pressure`. The error kind is `inconsistent_inputs`.
- The search for the answer does not reach its aim. The error kind is `no_convergence`. The search always ends, so this error is very rare.

**Method:** It finds the humidity ratio, then searches by bisection for the wet bulb that gives that ratio.

### t_wet_bulb_from_hum_ratio


**In plain words:** Tells you what a wet-bulb thermometer would show, when you know how much water the air holds by mass. Use it when your data is a humidity ratio.

**Inputs:**

- `t_dry_bulb`: dry-bulb temperature (the air temperature that an ordinary thermometer shows), in degC. Allowed: -100 to 200.
- `hum_ratio`: humidity ratio (kg of water per kg of dry air), in kg/kg. Allowed: 0 or more.
- `pressure`: total air pressure, in Pa. Allowed: above 0; the tests cover 1000 to 1000000.

**Result:** Wet-bulb temperature, in degC.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- `hum_ratio` is negative, `pressure` is 0 or below, a temperature that the solver needs is outside -100 to 200 degC, or the vapour pressure has no dew point in that range. The error kind is `out_of_range`.
- The search for the answer does not reach its aim. The error kind is `no_convergence`. The search always ends, so this error is very rare.

**Method:** It searches by bisection for the wet bulb whose humidity ratio equals the input.

### t_wet_bulb_from_t_dew_point


**In plain words:** Tells you what a wet-bulb thermometer would show, when you know the dew point. Use it when a dew-point sensor is your source.

**Inputs:**

- `t_dry_bulb`: dry-bulb temperature (the air temperature that an ordinary thermometer shows), in degC. Allowed: -100 to 200.
- `t_dew_point`: dew-point temperature (the temperature at which the air starts to drop water), in degC. Allowed: -100 to 200, and not above the dry-bulb temperature.
- `pressure`: total air pressure, in Pa. Allowed: above 0; the tests cover 1000 to 1000000.

**Result:** Wet-bulb temperature, in degC.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- A temperature that the calculation needs is outside -100 to 200 degC, or `pressure` is 0 or below. The error kind is `out_of_range`.
- `t_dew_point` is above `t_dry_bulb`, or `pressure` is not above the saturation pressure that the calculation needs. The error kind is `inconsistent_inputs`.
- The search for the answer does not reach its aim. The error kind is `no_convergence`. The search always ends, so this error is very rare.

**Method:** It finds the humidity ratio from the dew point, then the wet bulb from that ratio.

### rel_hum_from_t_dew_point


**In plain words:** Tells you the relative humidity when you know the air temperature and the dew point. Use it to turn a dew-point reading into a humidity that people know.

**Inputs:**

- `t_dry_bulb`: dry-bulb temperature (the air temperature that an ordinary thermometer shows), in degC. Allowed: -100 to 200.
- `t_dew_point`: dew-point temperature (the temperature at which the air starts to drop water), in degC. Allowed: -100 to 200, and not above the dry-bulb temperature.

**Result:** Relative humidity, as a fraction, in 1.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- A temperature is outside -100 to 200. The error kind is `out_of_range`.
- `t_dew_point` is above `t_dry_bulb`. The error kind is `inconsistent_inputs`.

**Method:** It divides the saturation pressure at the dew point by the saturation pressure at the dry bulb.

### rel_hum_from_t_wet_bulb


**In plain words:** Tells you the relative humidity when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it with a wet-bulb thermometer.

**Inputs:**

- `t_dry_bulb`: dry-bulb temperature (the air temperature that an ordinary thermometer shows), in degC. Allowed: -100 to 200.
- `t_wet_bulb`: wet-bulb temperature (what a thermometer with a wet cloth on its tip shows), in degC. Allowed: -100 to 200, and not above the dry-bulb temperature.
- `pressure`: total air pressure, in Pa. Allowed: above 0; the tests cover 1000 to 1000000.

**Result:** Relative humidity, as a fraction, in 1.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- A temperature is outside -100 to 200 or `pressure` is 0 or below. The error kind is `out_of_range`.
- `t_wet_bulb` is above `t_dry_bulb`, or the saturation pressure at the wet bulb is not below `pressure`. The error kind is `inconsistent_inputs`.

**Method:** It finds the humidity ratio from the wet bulb, then the relative humidity from that ratio.

### dry_air_enthalpy


**In plain words:** Tells you the heat content of 1 kg of dry air at a temperature. Use it to size heating or cooling.

**Inputs:**

- `t_dry_bulb`: dry-bulb temperature (the air temperature that an ordinary thermometer shows), in degC. Allowed: no limit in the code; the tests cover -100 to 200.

**Result:** Enthalpy of dry air, in J/kg.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- The result overflows. The error kind is `out_of_range`.

**Method:** It multiplies the specific heat of dry air by the temperature.

### dry_air_volume


**In plain words:** Tells you how much space 1 kg of dry air takes, at a temperature and a pressure. Use it to size fans and ducts.

**Inputs:**

- `t_dry_bulb`: dry-bulb temperature (the air temperature that an ordinary thermometer shows), in degC. Allowed: no limit in the code; the tests cover -100 to 200.
- `pressure`: total air pressure, in Pa. Allowed: above 0; the tests cover 1000 to 1000000.

**Result:** Volume of dry air, in m3/kg.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- `pressure` is 0 or below, `t_dry_bulb` is at or below -273.15, or the result overflows. The error kind is `out_of_range`.

**Method:** It applies the ideal gas law to dry air.

### dry_air_density


**In plain words:** Tells you the mass of 1 m3 of dry air, at a temperature and a pressure. Use it to turn an air flow in volume into a flow in mass.

**Inputs:**

- `t_dry_bulb`: dry-bulb temperature (the air temperature that an ordinary thermometer shows), in degC. Allowed: no limit in the code; the tests cover -100 to 200.
- `pressure`: total air pressure, in Pa. Allowed: above 0; the tests cover 1000 to 1000000.

**Result:** Density of dry air, in kg/m3.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- `pressure` is 0 or below, `t_dry_bulb` is at or below -273.15, or the result overflows. The error kind is `out_of_range`.

**Method:** It applies the ideal gas law to dry air.

### moist_air_enthalpy


**In plain words:** Tells you the heat content of moist air, for each kg of dry air in it. Use it to size heating, cooling and drying.

**Inputs:**

- `t_dry_bulb`: dry-bulb temperature (the air temperature that an ordinary thermometer shows), in degC. Allowed: no limit in the code; the tests cover -100 to 200.
- `hum_ratio`: humidity ratio (kg of water per kg of dry air), in kg/kg. Allowed: 0 or more.

**Result:** Enthalpy of moist air per kg of dry air, in J/kg.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- `hum_ratio` is negative or the result overflows. The error kind is `out_of_range`.

**Method:** It adds the heat of the dry air and the heat of the water vapour.

### t_dry_bulb_from_enthalpy_and_hum_ratio


**In plain words:** Tells you the air temperature when you know the heat content and the humidity ratio. Use it to undo a moist-air enthalpy calculation.

**Inputs:**

- `enthalpy`: enthalpy of the moist air (heat content) per kg of dry air, in J/kg. Allowed: no limit in the code; the tests cover -60000 to 2400000.
- `hum_ratio`: humidity ratio (kg of water per kg of dry air), in kg/kg. Allowed: 0 or more.

**Result:** Dry-bulb temperature, in degC.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- `hum_ratio` is negative or the result is not finite. The error kind is `out_of_range`.

**Method:** It solves the enthalpy equation for the temperature.

### hum_ratio_from_enthalpy_and_t_dry_bulb


**In plain words:** Tells you the humidity ratio when you know the heat content and the air temperature. Use it to undo a moist-air enthalpy calculation.

**Inputs:**

- `enthalpy`: enthalpy of the moist air (heat content) per kg of dry air, in J/kg. Allowed: no limit in the code; the tests cover -60000 to 2400000.
- `t_dry_bulb`: dry-bulb temperature (the air temperature that an ordinary thermometer shows), in degC. Allowed: no limit in the code; the tests cover -100 to 200.

**Result:** Humidity ratio, in kg/kg.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- `t_dry_bulb` is so low (below about -1344) that the latent term is not positive, or the result overflows. The error kind is `out_of_range`.

**Method:** It solves the enthalpy equation for the humidity ratio.

### moist_air_volume


**In plain words:** Tells you how much space moist air takes, for each kg of dry air in it. Use it to size fans and ducts.

**Inputs:**

- `t_dry_bulb`: dry-bulb temperature (the air temperature that an ordinary thermometer shows), in degC. Allowed: no limit in the code; the tests cover -100 to 200.
- `hum_ratio`: humidity ratio (kg of water per kg of dry air), in kg/kg. Allowed: 0 or more.
- `pressure`: total air pressure, in Pa. Allowed: above 0; the tests cover 1000 to 1000000.

**Result:** Volume of moist air per kg of dry air, in m3/kg.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- `hum_ratio` is negative, `pressure` is 0 or below, `t_dry_bulb` is at or below absolute zero, or the result overflows. The error kind is `out_of_range`.

**Method:** It applies the ideal gas law to the mix of dry air and water vapour.

### t_dry_bulb_from_moist_air_volume_and_hum_ratio


**In plain words:** Tells you the air temperature when you know the volume of the air and the humidity ratio. Use it to undo a moist-air volume calculation.

**Inputs:**

- `volume`: volume of the moist air per kg of dry air, in m3/kg. Allowed: no limit in the code; the tests cover 0.5 to 1.5.
- `hum_ratio`: humidity ratio (kg of water per kg of dry air), in kg/kg. Allowed: 0 or more.
- `pressure`: total air pressure, in Pa. Allowed: above 0; the tests cover 1000 to 1000000.

**Result:** Dry-bulb temperature, in degC.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- `hum_ratio` is negative, `pressure` is 0 or below, or the result is not finite. The error kind is `out_of_range`.

**Method:** It solves the ideal gas law for the temperature.

### moist_air_density


**In plain words:** Tells you the mass of 1 m3 of moist air, water included. Use it to turn an air flow in volume into a flow in mass.

**Inputs:**

- `t_dry_bulb`: dry-bulb temperature (the air temperature that an ordinary thermometer shows), in degC. Allowed: no limit in the code; the tests cover -100 to 200.
- `hum_ratio`: humidity ratio (kg of water per kg of dry air), in kg/kg. Allowed: 0 or more.
- `pressure`: total air pressure, in Pa. Allowed: above 0; the tests cover 1000 to 1000000.

**Result:** Density of moist air, in kg/m3.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- `hum_ratio` is negative, `pressure` is 0 or below, `t_dry_bulb` is at or below -273.15, or the result overflows. The error kind is `out_of_range`.

**Method:** It divides the mass of dry air plus water by the volume of the moist air.

### sat_air_enthalpy


**In plain words:** Tells you the heat content of air that is full of water, at a given temperature and pressure. Use it for cooling-coil and drying work.

**Inputs:**

- `t_dry_bulb`: dry-bulb temperature (the air temperature that an ordinary thermometer shows), in degC. Allowed: -100 to 200.
- `pressure`: total air pressure, in Pa. Allowed: above 0; the tests cover 1000 to 1000000.

**Result:** Enthalpy of saturated air per kg of dry air, in J/kg.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- An input is outside its allowed range. The error kind is `out_of_range`.
- The saturation pressure is not below `pressure`. The error kind is `inconsistent_inputs`.

**Method:** It finds the saturated humidity ratio, then the moist-air enthalpy at that ratio.

### standard_atm_pressure


**In plain words:** Tells you the air pressure of a standard atmosphere at a height above sea level. Use it when you have no barometer reading.

**Inputs:**

- `altitude`: height above sea level, in m. Allowed: no limit in the code; the tests cover -500 to 10000.

**Result:** Pressure of the standard atmosphere, in Pa.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- `altitude` is so high that the base of the formula is negative, or the result overflows. The error kind is `out_of_range`.

**Method:** It applies the published standard-atmosphere formula for pressure.

### standard_atm_temperature


**In plain words:** Tells you the air temperature of a standard atmosphere at a height above sea level. Use it as a default when you have no measured temperature.

**Inputs:**

- `altitude`: height above sea level, in m. Allowed: no limit in the code; the tests cover -500 to 10000.

**Result:** Temperature of the standard atmosphere, in degC.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.

**Method:** It applies the published standard-atmosphere formula for temperature.

### station_pressure


**In plain words:** Tells you the pressure that a barometer shows at your height, when you know the sea-level pressure of a weather report. It is the reverse of `sea_level_pressure`.

**Inputs:**

- `sea_level_pressure`: pressure reduced to sea level, in Pa. Allowed: no limit in the code; the tests cover 30000 to 110000.
- `altitude`: height above sea level, in m. Allowed: no limit in the code; the tests cover -500 to 10000.
- `t_dry_bulb`: dry-bulb temperature (the air temperature that an ordinary thermometer shows), in degC. Allowed: no limit in the code; the tests cover -100 to 200.

**Result:** Pressure at the station, in Pa.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- The mean temperature of the air column, found from `t_dry_bulb` and `altitude`, is at or below absolute zero, or the result overflows. The error kind is `out_of_range`.

**Method:** It applies the hypsometric formula with the mean temperature of the air column.

### sea_level_pressure


**In plain words:** Tells you what the pressure would be at sea level, when you know the pressure at your height. Use it to compare readings from places at different heights.

**Inputs:**

- `station_pressure`: pressure that a barometer shows at the station, in Pa. Allowed: no limit in the code; the tests cover 30000 to 110000.
- `altitude`: height above sea level, in m. Allowed: no limit in the code; the tests cover -500 to 10000.
- `t_dry_bulb`: dry-bulb temperature (the air temperature that an ordinary thermometer shows), in degC. Allowed: no limit in the code; the tests cover -100 to 200.

**Result:** Pressure reduced to sea level, in Pa.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- The mean temperature of the air column, found from `t_dry_bulb` and `altitude`, is at or below absolute zero, or the result overflows. The error kind is `out_of_range`.

**Method:** It applies the hypsometric formula with the mean temperature of the air column.

### calc_from_rel_hum


**In plain words:** Gives you the whole moist-air state in one call, when you know the temperature, the relative humidity and the pressure. Use it when you need many properties at once.

**Inputs:**

- `t_dry_bulb`: dry-bulb temperature (the air temperature that an ordinary thermometer shows), in degC. Allowed: -100 to 200.
- `rel_hum`: relative humidity, as a fraction (0.5 means 50 %), in 1. Allowed: 0 to 1.
- `pressure`: total air pressure, in Pa. Allowed: above 0; the tests cover 1000 to 1000000.

**Result:** A `MoistAir` state with `hum_ratio`, `t_wet_bulb`, `t_dew_point`, `vap_pres`, `moist_air_enthalpy`, `moist_air_volume` and `degree_of_saturation`. The field `rel_hum` holds your input.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- An input is outside its range, or the dew point of the state is below -100. The error kind is `out_of_range`.
- The vapour pressure is not below `pressure`. The error kind is `inconsistent_inputs`.
- The search for the answer does not reach its aim. The error kind is `no_convergence`. The search always ends, so this error is very rare.

**Method:** It calls the single functions in order and collects the results in one state.

### calc_from_t_dew_point


**In plain words:** Gives you the whole moist-air state in one call, when you know the temperature, the dew point and the pressure. Use it when you need many properties at once.

**Inputs:**

- `t_dry_bulb`: dry-bulb temperature (the air temperature that an ordinary thermometer shows), in degC. Allowed: -100 to 200.
- `t_dew_point`: dew-point temperature (the temperature at which the air starts to drop water), in degC. Allowed: -100 to 200, and not above the dry-bulb temperature.
- `pressure`: total air pressure, in Pa. Allowed: above 0; the tests cover 1000 to 1000000.

**Result:** A `MoistAir` state with `hum_ratio`, `t_wet_bulb`, `rel_hum`, `vap_pres`, `moist_air_enthalpy`, `moist_air_volume` and `degree_of_saturation`. The field `t_dew_point` holds your input.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- A temperature is outside -100 to 200, or `pressure` is 0 or below. The error kind is `out_of_range`.
- `t_dew_point` is above `t_dry_bulb`, or the saturation pressure at the dew point is not below `pressure`. The error kind is `inconsistent_inputs`.
- The search for the answer does not reach its aim. The error kind is `no_convergence`. The search always ends, so this error is very rare.

**Method:** It calls the single functions in order and collects the results in one state.

### calc_from_t_wet_bulb


**In plain words:** Gives you the whole moist-air state in one call, when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you need many properties at once.

**Inputs:**

- `t_dry_bulb`: dry-bulb temperature (the air temperature that an ordinary thermometer shows), in degC. Allowed: -100 to 200.
- `t_wet_bulb`: wet-bulb temperature (what a thermometer with a wet cloth on its tip shows), in degC. Allowed: -100 to 200, and not above the dry-bulb temperature.
- `pressure`: total air pressure, in Pa. Allowed: above 0; the tests cover 1000 to 1000000.

**Result:** A `MoistAir` state with `hum_ratio`, `t_dew_point`, `rel_hum`, `vap_pres`, `moist_air_enthalpy`, `moist_air_volume` and `degree_of_saturation`. The field `t_wet_bulb` holds your input.

**It fails when:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`.
- A temperature is outside -100 to 200, `pressure` is 0 or below, or the dew point of the state is below -100. The error kind is `out_of_range`.
- `t_wet_bulb` is above `t_dry_bulb`, or a saturation or vapour pressure is not below `pressure`. The error kind is `inconsistent_inputs`.
- The search for the answer does not reach its aim. The error kind is `no_convergence`. The search always ends, so this error is very rare.

**Method:** It calls the single functions in order and collects the results in one state.

## Release notes

### 0.1.1

First release of `ricemathpsychro`.

- All functions of the library in SI and in inch-pound units, in 64-bit and in 32-bit (`_f32`) numbers.
- Errors are R errors with a kind and the name of the bad input.

## Uncertainty

Plain calls do not change. With an optional S3 class `uncertain`, replace an input
number with a measured number in the same position:

```r
plain <- sat_vap_pres_si(25)
measured <- sat_vap_pres_si(uncertain(25, 0.1))
```

The application supplies the `uncertain` class and its arithmetic operators.
The package adds no import. It reads `nominal` and `std_dev` fields, attributes,
or accessors with those names. Accessors and an optional `covariance(x, y)`
function can live with the class's `Ops.uncertain` method. Correlations in later
calculations stay intact through the class's operators. Standard deviations use
the input unit; a temperature standard deviation is a difference. Zero is exact.
A negative, infinite or NaN `std_dev` raises `ricemath_psychro_error` naming it.

Near an input limit or a continuous formula corner, a warning of class
`ricemath_psychro_near_limit` names the input and the call returns its result.
A jump makes the affected field `NA`; other fields remain available.
A measured result with several fields is a named list with an `unavailable`
mapping of field names to reasons. Printing it shows those reasons.
A single unavailable output raises `ricemath_psychro_error`.

The method is first order. Near a corner, the larger +/- is given with a `near_limit` warning.
See [numbers with an uncertainty](https://github.com/ricemath/ricemath-psychro/blob/main/docs/guide/numbers-with-an-uncertainty.md) for the same terms and worked examples in each language.

## Source

The source folder of this package is at [github.com/ricemath/ricemath-psychro/tree/main/r](https://github.com/ricemath/ricemath-psychro/tree/main/r).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-psychro/issues).

<!-- comfort-functions:begin (python3 -I tools/gen_comfort_pages.py) -->

## Comfort and air process functions

This language has the 44 comfort and air process functions of the C library. Each function takes numbers and returns the value, or a list for a process. A name with `_f32` takes 32-bit numbers. A name with `_si` or `_ip` is a process in SI or IP units.

| Function | What it does |
|---|---|
| `heat_index_f` | t_f in degF, rel_hum a fraction; result degF. |
| `heat_index_c` | t_c in degC, rel_hum a fraction; result degC. |
| `heat_index_f_or_air` | as heat_index_f; the air temperature outside the fit. |
| `heat_index_c_or_air` | as heat_index_c; the air temperature outside the fit. |
| `wind_chill_f` | t_f in degF, v_mph in mph; result degF. |
| `wind_chill_c` | t_c in degC, v_kmh in km/h; result degC. |
| `wind_chill_f_or_air` | as wind_chill_f; the air temperature outside the range. |
| `wind_chill_c_or_air` | as wind_chill_c; the air temperature outside the range. |
| `humidex` | t_c and dew_point_c in degC; result humidex number. |
| `humidex_from_rh` | t_c in degC, rel_hum a fraction; result humidex number. |
| `heat_index_in_fitted_range` | 1 inside the fitted range (t_f degF), else 0; NaN gives 0. |
| `humidex_band` | Humidex band code 0 to 4. |
| `heat_index_f_f32` | t_f in degF, rel_hum a fraction; result degF. |
| `heat_index_c_f32` | t_c in degC, rel_hum a fraction; result degC. |
| `heat_index_f_or_air_f32` | as heat_index_f; the air temperature outside the fit. |
| `heat_index_c_or_air_f32` | as heat_index_c; the air temperature outside the fit. |
| `wind_chill_f_f32` | t_f in degF, v_mph in mph; result degF. |
| `wind_chill_c_f32` | t_c in degC, v_kmh in km/h; result degC. |
| `wind_chill_f_or_air_f32` | as wind_chill_f; the air temperature outside the range. |
| `wind_chill_c_or_air_f32` | as wind_chill_c; the air temperature outside the range. |
| `humidex_f32` | t_c and dew_point_c in degC; result humidex number. |
| `humidex_from_rh_f32` | t_c in degC, rel_hum a fraction; result humidex number. |
| `heat_index_in_fitted_range_f32` | 1 inside the fitted range (t_f degF), else 0; NaN gives 0. |
| `humidex_band_f32` | Humidex band code 0 to 4. |
| `mix_streams_si` | Mix two streams; flows per dry air. |
| `mix_fraction_for_temperature_si` | Fraction of stream 1 for a target temperature. |
| `mix_fraction_for_humidity_si` | Fraction of stream 1 for a target humidity ratio. |
| `sensible_heat_si` | Sensible heat of a stream with no condensate. |
| `coil_loads_si` | Loads of a cooling and dehumidifying coil. |
| `humidify_steam_si` | Add steam to a stream. |
| `humidify_adiabatic_si` | Spray or pad humidifier. |
| `coil_bypass_si` | Coil with a bypass factor. |
| `bypass_factor_of_si` | Bypass factor from enthalpies. |
| `dry_air_mass_flow_si` | Dry-air mass flow from a volume flow. |
| `mix_streams_ip` | Mix two streams; flows per dry air. |
| `mix_fraction_for_temperature_ip` | Fraction of stream 1 for a target temperature. |
| `mix_fraction_for_humidity_ip` | Fraction of stream 1 for a target humidity ratio. |
| `sensible_heat_ip` | Sensible heat of a stream with no condensate. |
| `coil_loads_ip` | Loads of a cooling and dehumidifying coil. |
| `humidify_steam_ip` | Add steam to a stream. |
| `humidify_adiabatic_ip` | Spray or pad humidifier. |
| `coil_bypass_ip` | Coil with a bypass factor. |
| `bypass_factor_of_ip` | Bypass factor from enthalpies. |
| `dry_air_mass_flow_ip` | Dry-air mass flow from a volume flow. |

<!-- comfort-functions:end -->

## Comfort and air process functions with an uncertainty

The package has `heat_index_f_u`, `heat_index_c_u`, `wind_chill_f_u`, `wind_chill_c_u`, `humidex_u`, `humidex_from_rh_u`, `mix_streams_u` and `coil_loads_u`. Each input is a pair `c(value, std_dev)`. The inputs are independent. `fit_uncertainty` is in the unit of the result. A comfort function returns `c(value, std_dev, note)`. `mix_streams_u` returns a list with the matrix `outputs` and the flag `fog`. `coil_loads_u` returns a matrix with one row for each output. A bad input or standard deviation stops the call with an error of the class `ricemath_psychro_error`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-psychro/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-psychro/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
