# ricemathpsychro

**Languages:** [Rust](https://github.com/ricemath/ricemath-psychro/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-psychro/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-psychro/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-psychro/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-psychro/blob/main/docs/c-api.md) | [Ada](https://github.com/ricemath/ricemath-psychro/blob/main/docs/ada.md) | [Excel](https://github.com/ricemath/ricemath-psychro/blob/main/docs/excel.md) | [R](https://github.com/ricemath/ricemath-psychro/blob/main/r/README.md) | [Perl (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#perl) | [Java (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#java) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#matlab) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#csharp) | [PHP (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#vb)

Air always holds some water. `ricemath-psychro` is a library that does the sums about air and the water in it. These sums have the name psychrometrics. You give the library a few facts, such as the air temperature and the relative humidity. It gives you other facts, such as the temperature at which water starts to drop out of the air. People who design heating and cooling systems use it, and so do people who work on weather, greenhouses and drying rooms. For example, a room is at 25 degrees Celsius with 50 % relative humidity. Water starts to drop on any surface in that room that is colder than 13.9 degrees Celsius, so you know if a cold pipe will get wet.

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

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-psychro/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-psychro/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Release notes

### 0.1.1

First release of `ricemathpsychro`.

- All functions of the library in SI and in inch-pound units, in 64-bit and in 32-bit (`_f32`) numbers.
- Errors are R errors with a kind and the name of the bad input.

## Source

The source folder of this package is at [github.com/ricemath/ricemath-psychro/tree/main/r](https://github.com/ricemath/ricemath-psychro/tree/main/r).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-psychro/issues).


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-psychro/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-psychro/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### `degree_of_saturation`

**In plain words:** Tells you how full of water the air is, compared with full air at the same temperature and pressure. The answer is 0 for dry air and 1 for full air.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"degree_of_saturation"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. |
| `hum_ratio` | `float` | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more. |
| `pressure` | `float` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000. |

**Result:** Degree of saturation, in 1. `call` gives a dictionary with the key `degree_of_saturation`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- `t_dry_bulb` is outside -100 to 200, `hum_ratio` is negative, `pressure` is 0 or below, or the result overflows. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).
- The saturation pressure at `t_dry_bulb` is not below `pressure`. The error kind is `inconsistent_inputs`. Python raises `InconsistentInputsError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call(
    "degree_of_saturation", "si", {"t_dry_bulb": 25.0, "hum_ratio": 0.01, "pressure": 101325.0}
)
print(result)
```

```text
{'degree_of_saturation': 0.49798012418513304}
```

**Method:** It divides the humidity ratio by the saturated humidity ratio.

### `dry_air_density`

**In plain words:** Tells you the mass of 1 m3 of dry air, at a temperature and a pressure. Use it to turn an air flow in volume into a flow in mass.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"dry_air_density"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200. |
| `pressure` | `float` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000. |

**Result:** Density of dry air, in kg/m3. `call` gives a dictionary with the key `dry_air_density`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- `pressure` is 0 or below, `t_dry_bulb` is at or below -273.15, or the result overflows. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call("dry_air_density", "si", {"t_dry_bulb": 25.0, "pressure": 101325.0})
print(result)
```

```text
{'dry_air_density': 1.1839581498317484}
```

**Method:** It applies the ideal gas law to dry air.

### `dry_air_enthalpy`

**In plain words:** Tells you the heat content of 1 kg of dry air at a temperature. Use it to size heating or cooling.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"dry_air_enthalpy"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200. |

**Result:** Enthalpy of dry air, in J/kg. `call` gives a dictionary with the key `dry_air_enthalpy`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- The result overflows. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call("dry_air_enthalpy", "si", {"t_dry_bulb": 25.0})
print(result)
```

```text
{'dry_air_enthalpy': 25150.0}
```

**Method:** It multiplies the specific heat of dry air by the temperature.

### `dry_air_volume`

**In plain words:** Tells you how much space 1 kg of dry air takes, at a temperature and a pressure. Use it to size fans and ducts.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"dry_air_volume"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200. |
| `pressure` | `float` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000. |

**Result:** Volume of dry air, in m3/kg. `call` gives a dictionary with the key `dry_air_volume`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- `pressure` is 0 or below, `t_dry_bulb` is at or below -273.15, or the result overflows. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call("dry_air_volume", "si", {"t_dry_bulb": 25.0, "pressure": 101325.0})
print(result)
```

```text
{'dry_air_volume': 0.8446244490500862}
```

**Method:** It applies the ideal gas law to dry air.

### `hum_ratio_from_enthalpy_and_t_dry_bulb`

**In plain words:** Tells you the humidity ratio when you know the heat content and the air temperature. Use it to undo a moist-air enthalpy calculation.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"hum_ratio_from_enthalpy_and_t_dry_bulb"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `enthalpy` | `float` | J/kg | enthalpy of the moist air (heat content) per kg of dry air | no limit in the code; the tests cover -60000 to 2400000. |
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200. |

**Result:** Humidity ratio, in kg/kg. `call` gives a dictionary with the key `hum_ratio`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- `t_dry_bulb` is so low (below about -1344) that the latent term is not positive, or the result overflows. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call(
    "hum_ratio_from_enthalpy_and_t_dry_bulb", "si", {"enthalpy": 50000.0, "t_dry_bulb": 25.0}
)
print(result)
```

```text
{'hum_ratio': 0.009754661432777234}
```

**Method:** It solves the enthalpy equation for the humidity ratio.

### `hum_ratio_from_rel_hum`

**In plain words:** Tells you how many kg of water the air holds for each kg of dry air, when you know the temperature, the relative humidity and the pressure. Use it when a sensor gives relative humidity.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"hum_ratio_from_rel_hum"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. |
| `rel_hum` | `float` | 1 | relative humidity, as a fraction (0.5 means 50 %) | 0 to 1. |
| `pressure` | `float` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000. |

**Result:** Humidity ratio, in kg/kg. `call` gives a dictionary with the key `hum_ratio`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- An input is outside its allowed range. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).
- The vapour pressure is not below `pressure`. The error kind is `inconsistent_inputs`. Python raises `InconsistentInputsError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call(
    "hum_ratio_from_rel_hum", "si", {"t_dry_bulb": 25.0, "rel_hum": 0.5, "pressure": 101325.0}
)
print(result)
```

```text
{'hum_ratio': 0.009881043690749587}
```

**Method:** It finds the vapour pressure from the relative humidity, then converts it to a humidity ratio.

### `hum_ratio_from_specific_hum`

**In plain words:** Changes a specific humidity into a humidity ratio. Use it when your data counts water per kg of moist air.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"hum_ratio_from_specific_hum"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `specific_hum` | `float` | kg/kg | specific humidity (kg of water per kg of moist air) | 0 or more and below 1. |

**Result:** Humidity ratio, in kg/kg. `call` gives a dictionary with the key `hum_ratio`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- `specific_hum` is below 0, or is 1 or above. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call("hum_ratio_from_specific_hum", "si", {"specific_hum": 0.01})
print(result)
```

```text
{'hum_ratio': 0.010101010101010102}
```

**Method:** It divides the specific humidity by one minus the specific humidity.

### `hum_ratio_from_t_dew_point`

**In plain words:** Tells you the humidity ratio of the air when you know its dew point and the pressure. Use it when a dew-point sensor is your source.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"hum_ratio_from_t_dew_point"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dew_point` | `float` | degC | dew-point temperature (the temperature at which the air starts to drop water) | -100 to 200. |
| `pressure` | `float` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000. |

**Result:** Humidity ratio, in kg/kg. `call` gives a dictionary with the key `hum_ratio`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- `t_dew_point` is outside -100 to 200 or `pressure` is 0 or below. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).
- The saturation pressure at the dew point is not below `pressure`. The error kind is `inconsistent_inputs`. Python raises `InconsistentInputsError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call("hum_ratio_from_t_dew_point", "si", {"t_dew_point": 13.9, "pressure": 101325.0})
print(result)
```

```text
{'hum_ratio': 0.009904567998624927}
```

**Method:** It takes the saturation pressure at the dew point, then converts it to a humidity ratio.

### `hum_ratio_from_t_wet_bulb`

**In plain words:** Tells you the humidity ratio when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"hum_ratio_from_t_wet_bulb"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200. |
| `t_wet_bulb` | `float` | degC | wet-bulb temperature (what a thermometer with a wet cloth on its tip shows) | -100 to 200, and not above the dry-bulb temperature. |
| `pressure` | `float` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000. |

**Result:** Humidity ratio, in kg/kg. `call` gives a dictionary with the key `hum_ratio`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- `t_wet_bulb` is outside -100 to 200, `pressure` is 0 or below, or an extreme `t_dry_bulb` makes the equation undefined. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).
- `t_wet_bulb` is above `t_dry_bulb`, or the saturation pressure at the wet bulb is not below `pressure`. The error kind is `inconsistent_inputs`. Python raises `InconsistentInputsError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call(
    "hum_ratio_from_t_wet_bulb",
    "si",
    {"t_dry_bulb": 25.0, "t_wet_bulb": 18.0, "pressure": 101325.0},
)
print(result)
```

```text
{'hum_ratio': 0.010017730012246363}
```

**Method:** It applies the published wet-bulb equation to the saturated humidity ratio at the wet bulb.

### `hum_ratio_from_vap_pres`

**In plain words:** Tells you how many kg of water the air holds for each kg of dry air, when you know the vapour pressure. Use it to move from a pressure view to a mass view.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"hum_ratio_from_vap_pres"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vap_pres` | `float` | Pa | partial pressure of the water vapour in the air | 0 or more. |
| `pressure` | `float` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000. |

**Result:** Humidity ratio, in kg/kg. `call` gives a dictionary with the key `hum_ratio`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- `vap_pres` is negative, `pressure` is 0 or below, or the result overflows. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).
- `vap_pres` is not below `pressure`. The error kind is `inconsistent_inputs`. Python raises `InconsistentInputsError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call("hum_ratio_from_vap_pres", "si", {"vap_pres": 1500.0, "pressure": 101325.0})
print(result)
```

```text
{'hum_ratio': 0.009345529676934635}
```

**Method:** It uses the ratio of the molar masses of water and dry air.

### `moist_air_density`

**In plain words:** Tells you the mass of 1 m3 of moist air, water included. Use it to turn an air flow in volume into a flow in mass.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"moist_air_density"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200. |
| `hum_ratio` | `float` | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more. |
| `pressure` | `float` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000. |

**Result:** Density of moist air, in kg/m3. `call` gives a dictionary with the key `moist_air_density`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- `hum_ratio` is negative, `pressure` is 0 or below, `t_dry_bulb` is at or below -273.15, or the result overflows. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call(
    "moist_air_density", "si", {"t_dry_bulb": 25.0, "hum_ratio": 0.01, "pressure": 101325.0}
)
print(result)
```

```text
{'moist_air_density': 1.1768752484970857}
```

**Method:** It divides the mass of dry air plus water by the volume of the moist air.

### `moist_air_enthalpy`

**In plain words:** Tells you the heat content of moist air, for each kg of dry air in it. Use it to size heating, cooling and drying.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"moist_air_enthalpy"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200. |
| `hum_ratio` | `float` | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more. |

**Result:** Enthalpy of moist air per kg of dry air, in J/kg. `call` gives a dictionary with the key `moist_air_enthalpy`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- `hum_ratio` is negative or the result overflows. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call("moist_air_enthalpy", "si", {"t_dry_bulb": 25.0, "hum_ratio": 0.01})
print(result)
```

```text
{'moist_air_enthalpy': 50625.0}
```

**Method:** It adds the heat of the dry air and the heat of the water vapour.

### `moist_air_volume`

**In plain words:** Tells you how much space moist air takes, for each kg of dry air in it. Use it to size fans and ducts.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"moist_air_volume"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200. |
| `hum_ratio` | `float` | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more. |
| `pressure` | `float` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000. |

**Result:** Volume of moist air per kg of dry air, in m3/kg. `call` gives a dictionary with the key `moist_air_volume`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- `hum_ratio` is negative, `pressure` is 0 or below, `t_dry_bulb` is at or below absolute zero, or the result overflows. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call(
    "moist_air_volume", "si", {"t_dry_bulb": 25.0, "hum_ratio": 0.01, "pressure": 101325.0}
)
print(result)
```

```text
{'moist_air_volume': 0.8582048108240939}
```

**Method:** It applies the ideal gas law to the mix of dry air and water vapour.

### `rel_hum_from_hum_ratio`

**In plain words:** Tells you the relative humidity when you know how much water the air holds by mass. Use it to show a humidity that people know.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"rel_hum_from_hum_ratio"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. |
| `hum_ratio` | `float` | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more. |
| `pressure` | `float` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000. |

**Result:** Relative humidity, as a fraction, in 1. `call` gives a dictionary with the key `rel_hum`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- `hum_ratio` is negative, `pressure` is 0 or below, `t_dry_bulb` is outside -100 to 200, or the result overflows. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call(
    "rel_hum_from_hum_ratio", "si", {"t_dry_bulb": 25.0, "hum_ratio": 0.01, "pressure": 101325.0}
)
print(result)
```

```text
{'rel_hum': 0.5059241679834836}
```

**Method:** It converts the humidity ratio to a vapour pressure, then divides by the saturation pressure.

### `rel_hum_from_t_dew_point`

**In plain words:** Tells you the relative humidity when you know the air temperature and the dew point. Use it to turn a dew-point reading into a humidity that people know.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"rel_hum_from_t_dew_point"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. |
| `t_dew_point` | `float` | degC | dew-point temperature (the temperature at which the air starts to drop water) | -100 to 200, and not above the dry-bulb temperature. |

**Result:** Relative humidity, as a fraction, in 1. `call` gives a dictionary with the key `rel_hum`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- A temperature is outside -100 to 200. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).
- `t_dew_point` is above `t_dry_bulb`. The error kind is `inconsistent_inputs`. Python raises `InconsistentInputsError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call("rel_hum_from_t_dew_point", "si", {"t_dry_bulb": 25.0, "t_dew_point": 13.9})
print(result)
```

```text
{'rel_hum': 0.5011717159105903}
```

**Method:** It divides the saturation pressure at the dew point by the saturation pressure at the dry bulb.

### `rel_hum_from_t_wet_bulb`

**In plain words:** Tells you the relative humidity when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it with a wet-bulb thermometer.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"rel_hum_from_t_wet_bulb"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. |
| `t_wet_bulb` | `float` | degC | wet-bulb temperature (what a thermometer with a wet cloth on its tip shows) | -100 to 200, and not above the dry-bulb temperature. |
| `pressure` | `float` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000. |

**Result:** Relative humidity, as a fraction, in 1. `call` gives a dictionary with the key `rel_hum`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- A temperature is outside -100 to 200 or `pressure` is 0 or below. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).
- `t_wet_bulb` is above `t_dry_bulb`, or the saturation pressure at the wet bulb is not below `pressure`. The error kind is `inconsistent_inputs`. Python raises `InconsistentInputsError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call(
    "rel_hum_from_t_wet_bulb", "si", {"t_dry_bulb": 25.0, "t_wet_bulb": 18.0, "pressure": 101325.0}
)
print(result)
```

```text
{'rel_hum': 0.5068069530460323}
```

**Method:** It finds the humidity ratio from the wet bulb, then the relative humidity from that ratio.

### `rel_hum_from_vap_pres`

**In plain words:** Tells you how full of water the air is, as a fraction, when you know the vapour pressure. Use it to show a humidity that people know.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"rel_hum_from_vap_pres"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. |
| `vap_pres` | `float` | Pa | partial pressure of the water vapour in the air | 0 or more. |

**Result:** Relative humidity, as a fraction, in 1. `call` gives a dictionary with the key `rel_hum`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- `vap_pres` is negative, `t_dry_bulb` is outside -100 to 200, or the result overflows. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call("rel_hum_from_vap_pres", "si", {"t_dry_bulb": 25.0, "vap_pres": 1500.0})
print(result)
```

```text
{'rel_hum': 0.4733031063454072}
```

**Method:** It divides the vapour pressure by the saturation pressure.

### `sat_air_enthalpy`

**In plain words:** Tells you the heat content of air that is full of water, at a given temperature and pressure. Use it for cooling-coil and drying work.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"sat_air_enthalpy"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. |
| `pressure` | `float` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000. |

**Result:** Enthalpy of saturated air per kg of dry air, in J/kg. `call` gives a dictionary with the key `sat_air_enthalpy`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- An input is outside its allowed range. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).
- The saturation pressure is not below `pressure`. The error kind is `inconsistent_inputs`. Python raises `InconsistentInputsError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call("sat_air_enthalpy", "si", {"t_dry_bulb": 25.0, "pressure": 101325.0})
print(result)
```

```text
{'sat_air_enthalpy': 76306.66020142043}
```

**Method:** It finds the saturated humidity ratio, then the moist-air enthalpy at that ratio.

### `sat_hum_ratio`

**In plain words:** Tells you the most water that air can carry, in kg per kg of dry air, at a given temperature and pressure. Use it to know when air is full.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"sat_hum_ratio"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. |
| `pressure` | `float` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000. |

**Result:** Humidity ratio of saturated air, in kg/kg. `call` gives a dictionary with the key `sat_hum_ratio`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- An input is outside its allowed range. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).
- The saturation pressure is not below `pressure`. The error kind is `inconsistent_inputs`. Python raises `InconsistentInputsError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call("sat_hum_ratio", "si", {"t_dry_bulb": 25.0, "pressure": 101325.0})
print(result)
```

```text
{'sat_hum_ratio': 0.02008112274834953}
```

**Method:** It converts the saturation vapour pressure to a humidity ratio.

### `sat_vap_pres`

**In plain words:** Tells you the most water vapour that air can hold at a given temperature, written as a pressure. Use it as the base of most humidity work.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"sat_vap_pres"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. |

**Result:** Saturation vapour pressure, in Pa. `call` gives a dictionary with the key `sat_vap_pres`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- `t_dry_bulb` is outside -100 to 200. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call("sat_vap_pres", "si", {"t_dry_bulb": 25.0})
print(result)
```

```text
{'sat_vap_pres': 3169.2164701436163}
```

**Method:** It evaluates the published saturation-pressure formulas, one for ice and one for liquid water.

### `sea_level_pressure`

**In plain words:** Tells you what the pressure would be at sea level, when you know the pressure at your height. Use it to compare readings from places at different heights.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"sea_level_pressure"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `station_pressure` | `float` | Pa | pressure that a barometer shows at the station | no limit in the code; the tests cover 30000 to 110000. |
| `altitude` | `float` | m | height above sea level | no limit in the code; the tests cover -500 to 10000. |
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200. |

**Result:** Pressure reduced to sea level, in Pa. `call` gives a dictionary with the key `sea_level_pressure`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- The mean temperature of the air column, found from `t_dry_bulb` and `altitude`, is at or below absolute zero, or the result overflows. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call(
    "sea_level_pressure",
    "si",
    {"station_pressure": 100000.0, "altitude": 100.0, "t_dry_bulb": 25.0},
)
print(result)
```

```text
{'sea_level_pressure': 101151.20055471196}
```

**Method:** It applies the hypsometric formula with the mean temperature of the air column.

### `specific_hum_from_hum_ratio`

**In plain words:** Changes a humidity ratio into a specific humidity. The first counts water per kg of dry air. The second counts water per kg of moist air.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"specific_hum_from_hum_ratio"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hum_ratio` | `float` | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more. |

**Result:** Specific humidity, in kg/kg. `call` gives a dictionary with the key `specific_hum`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- `hum_ratio` is negative. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call("specific_hum_from_hum_ratio", "si", {"hum_ratio": 0.01})
print(result)
```

```text
{'specific_hum': 0.009900990099009901}
```

**Method:** It divides the humidity ratio by one plus the humidity ratio.

### `standard_atm_pressure`

**In plain words:** Tells you the air pressure of a standard atmosphere at a height above sea level. Use it when you have no barometer reading.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"standard_atm_pressure"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `altitude` | `float` | m | height above sea level | no limit in the code; the tests cover -500 to 10000. |

**Result:** Pressure of the standard atmosphere, in Pa. `call` gives a dictionary with the key `standard_atm_pressure`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- `altitude` is so high that the base of the formula is negative, or the result overflows. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call("standard_atm_pressure", "si", {"altitude": 100.0})
print(result)
```

```text
{'standard_atm_pressure': 100129.43294424526}
```

**Method:** It applies the published standard-atmosphere formula for pressure.

### `standard_atm_temperature`

**In plain words:** Tells you the air temperature of a standard atmosphere at a height above sea level. Use it as a default when you have no measured temperature.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"standard_atm_temperature"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `altitude` | `float` | m | height above sea level | no limit in the code; the tests cover -500 to 10000. |

**Result:** Temperature of the standard atmosphere, in degC. `call` gives a dictionary with the key `standard_atm_temperature`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call("standard_atm_temperature", "si", {"altitude": 100.0})
print(result)
```

```text
{'standard_atm_temperature': 14.35}
```

**Method:** It applies the published standard-atmosphere formula for temperature.

### `station_pressure`

**In plain words:** Tells you the pressure that a barometer shows at your height, when you know the sea-level pressure of a weather report. It is the reverse of `sea_level_pressure`.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"station_pressure"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sea_level_pressure` | `float` | Pa | pressure reduced to sea level | no limit in the code; the tests cover 30000 to 110000. |
| `altitude` | `float` | m | height above sea level | no limit in the code; the tests cover -500 to 10000. |
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200. |

**Result:** Pressure at the station, in Pa. `call` gives a dictionary with the key `station_pressure`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- The mean temperature of the air column, found from `t_dry_bulb` and `altitude`, is at or below absolute zero, or the result overflows. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call(
    "station_pressure",
    "si",
    {"sea_level_pressure": 101325.0, "altitude": 100.0, "t_dry_bulb": 25.0},
)
print(result)
```

```text
{'station_pressure': 100171.8214359641}
```

**Method:** It applies the hypsometric formula with the mean temperature of the air column.

### `t_celsius_from_t_kelvin`

**In plain words:** Changes a temperature from kelvin to degrees Celsius. Use it to show an absolute temperature in a common scale.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"t_celsius_from_t_kelvin"`. The variants are `"si"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_kelvin` | `float` | K | temperature in kelvin | no limit in the code; the tests cover 173.15 to 473.15. |

**Result:** Temperature in degrees Celsius, in degC. `call` gives a dictionary with the key `t_celsius`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call("t_celsius_from_t_kelvin", "si", {"t_kelvin": 298.15})
print(result)
```

```text
{'t_celsius': 25.0}
```

**Method:** It subtracts 273.15 from the input.

### `t_dew_point_from_hum_ratio`

**In plain words:** Tells you the dew point when you know how much water the air holds by mass. Use it when your data is a humidity ratio.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"t_dew_point_from_hum_ratio"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. |
| `hum_ratio` | `float` | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more. |
| `pressure` | `float` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000. |

**Result:** Dew-point temperature, in degC. `call` gives a dictionary with the key `t_dew_point`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- `hum_ratio` is negative, `pressure` is 0 or below, `t_dry_bulb` is outside -100 to 200, or the vapour pressure has no dew point in -100 to 200. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).
- The search for the answer does not reach its aim. The error kind is `no_convergence`. The search always ends, so this error is very rare. Python raises `NoConvergenceError` (also an `ArithmeticError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call(
    "t_dew_point_from_hum_ratio",
    "si",
    {"t_dry_bulb": 25.0, "hum_ratio": 0.01, "pressure": 101325.0},
)
print(result)
```

```text
{'t_dew_point': 14.04536872887272}
```

**Method:** It converts the humidity ratio to a vapour pressure, then searches by bisection for the dew point.

### `t_dew_point_from_rel_hum`

**In plain words:** Tells you the temperature at which the air starts to drop water, when you know the temperature and the relative humidity. Use it to check if a wall or a pipe will get wet.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"t_dew_point_from_rel_hum"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. |
| `rel_hum` | `float` | 1 | relative humidity, as a fraction (0.5 means 50 %) | 0 to 1. |

**Result:** Dew-point temperature, in degC. `call` gives a dictionary with the key `t_dew_point`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- `t_dry_bulb` or `rel_hum` is outside its range, or `rel_hum` gives a vapour pressure below saturation at -100 degC. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).
- The search for the answer does not reach its aim. The error kind is `no_convergence`. The search always ends, so this error is very rare. Python raises `NoConvergenceError` (also an `ArithmeticError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call("t_dew_point_from_rel_hum", "si", {"t_dry_bulb": 25.0, "rel_hum": 0.5})
print(result)
```

```text
{'t_dew_point': 13.86397326950961}
```

**Method:** It finds the vapour pressure, then searches by bisection for the temperature where that pressure is the saturation pressure.

### `t_dew_point_from_t_wet_bulb`

**In plain words:** Tells you the dew point when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"t_dew_point_from_t_wet_bulb"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. |
| `t_wet_bulb` | `float` | degC | wet-bulb temperature (what a thermometer with a wet cloth on its tip shows) | -100 to 200, and not above the dry-bulb temperature. |
| `pressure` | `float` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000. |

**Result:** Dew-point temperature, in degC. `call` gives a dictionary with the key `t_dew_point`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- A temperature that the calculation needs is outside -100 to 200 degC, or `pressure` is 0 or below. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).
- `t_wet_bulb` is above `t_dry_bulb`, or `pressure` is not above the saturation pressure that the calculation needs. The error kind is `inconsistent_inputs`. Python raises `InconsistentInputsError` (also a `ValueError`).
- The search for the answer does not reach its aim. The error kind is `no_convergence`. The search always ends, so this error is very rare. Python raises `NoConvergenceError` (also an `ArithmeticError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call(
    "t_dew_point_from_t_wet_bulb",
    "si",
    {"t_dry_bulb": 25.0, "t_wet_bulb": 18.0, "pressure": 101325.0},
)
print(result)
```

```text
{'t_dew_point': 14.072239248051606}
```

**Method:** It finds the humidity ratio from the wet bulb, then the dew point from that ratio.

### `t_dew_point_from_vap_pres`

**In plain words:** Tells you the dew point when you know the vapour pressure. Use it when your data is a pressure of water vapour.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"t_dew_point_from_vap_pres"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. |
| `vap_pres` | `float` | Pa | partial pressure of the water vapour in the air | 0.0014051 to 1555074. |

**Result:** Dew-point temperature, in degC. `call` gives a dictionary with the key `t_dew_point`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- `vap_pres` or `t_dry_bulb` is outside its range. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).
- The search for the answer does not reach its aim. The error kind is `no_convergence`. The search always ends, so this error is very rare. Python raises `NoConvergenceError` (also an `ArithmeticError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call("t_dew_point_from_vap_pres", "si", {"t_dry_bulb": 25.0, "vap_pres": 1500.0})
print(result)
```

```text
{'t_dew_point': 13.022325591987656}
```

**Method:** It searches by bisection for the temperature where the saturation pressure equals the vapour pressure.

### `t_dry_bulb_from_enthalpy_and_hum_ratio`

**In plain words:** Tells you the air temperature when you know the heat content and the humidity ratio. Use it to undo a moist-air enthalpy calculation.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"t_dry_bulb_from_enthalpy_and_hum_ratio"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `enthalpy` | `float` | J/kg | enthalpy of the moist air (heat content) per kg of dry air | no limit in the code; the tests cover -60000 to 2400000. |
| `hum_ratio` | `float` | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more. |

**Result:** Dry-bulb temperature, in degC. `call` gives a dictionary with the key `t_dry_bulb`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- `hum_ratio` is negative or the result is not finite. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call(
    "t_dry_bulb_from_enthalpy_and_hum_ratio", "si", {"enthalpy": 50000.0, "hum_ratio": 0.01}
)
print(result)
```

```text
{'t_dry_bulb': 24.390005855943784}
```

**Method:** It solves the enthalpy equation for the temperature.

### `t_dry_bulb_from_moist_air_volume_and_hum_ratio`

**In plain words:** Tells you the air temperature when you know the volume of the air and the humidity ratio. Use it to undo a moist-air volume calculation.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"t_dry_bulb_from_moist_air_volume_and_hum_ratio"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `volume` | `float` | m3/kg | volume of the moist air per kg of dry air | no limit in the code; the tests cover 0.5 to 1.5. |
| `hum_ratio` | `float` | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more. |
| `pressure` | `float` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000. |

**Result:** Dry-bulb temperature, in degC. `call` gives a dictionary with the key `t_dry_bulb`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- `hum_ratio` is negative, `pressure` is 0 or below, or the result is not finite. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call(
    "t_dry_bulb_from_moist_air_volume_and_hum_ratio",
    "si",
    {"volume": 0.85, "hum_ratio": 0.01, "pressure": 101325.0},
)
print(result)
```

```text
{'t_dry_bulb': 22.14955647375757}
```

**Method:** It solves the ideal gas law for the temperature.

### `t_fahrenheit_from_t_rankine`

**In plain words:** Changes a temperature from degrees Rankine to degrees Fahrenheit. Use it to show an absolute IP temperature in a common scale.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"t_fahrenheit_from_t_rankine"`. The variants are `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_rankine` | `float` | degR | temperature in degrees Rankine | no limit in the code; the tests cover 311.67 to 851.67. |

**Result:** Temperature in degrees Fahrenheit, in degF. `call` gives a dictionary with the key `t_fahrenheit`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- The shift gives a result that is not finite. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call("t_fahrenheit_from_t_rankine", "ip", {"t_rankine": 536.67})
print(result)
```

```text
{'t_fahrenheit': 76.99999999999994}
```

**Method:** It subtracts 459.67 from the input.

### `t_kelvin_from_t_celsius`

**In plain words:** Changes a temperature from degrees Celsius to kelvin. Use it when a formula needs absolute temperature.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"t_kelvin_from_t_celsius"`. The variants are `"si"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_celsius` | `float` | degC | temperature in degrees Celsius | no limit in the code; the tests cover -100 to 200. |

**Result:** Temperature in kelvin, in K. `call` gives a dictionary with the key `t_kelvin`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call("t_kelvin_from_t_celsius", "si", {"t_celsius": 25.0})
print(result)
```

```text
{'t_kelvin': 298.15}
```

**Method:** It adds 273.15 to the input.

### `t_rankine_from_t_fahrenheit`

**In plain words:** Changes a temperature from degrees Fahrenheit to degrees Rankine. Use it for work in inch-pound (IP) units.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"t_rankine_from_t_fahrenheit"`. The variants are `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_fahrenheit` | `float` | degF | temperature in degrees Fahrenheit | no limit in the code; the tests cover -148 to 392. |

**Result:** Temperature in degrees Rankine, in degR. `call` gives a dictionary with the key `t_rankine`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- The shift gives a result that is not finite. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call("t_rankine_from_t_fahrenheit", "ip", {"t_fahrenheit": 77.0})
print(result)
```

```text
{'t_rankine': 536.6700000000001}
```

**Method:** It adds 459.67 to the input.

### `t_wet_bulb_from_hum_ratio`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know how much water the air holds by mass. Use it when your data is a humidity ratio.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"t_wet_bulb_from_hum_ratio"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. |
| `hum_ratio` | `float` | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more. |
| `pressure` | `float` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000. |

**Result:** Wet-bulb temperature, in degC. `call` gives a dictionary with the key `t_wet_bulb`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- `hum_ratio` is negative, `pressure` is 0 or below, a temperature that the solver needs is outside -100 to 200 degC, or the vapour pressure has no dew point in that range. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).
- The search for the answer does not reach its aim. The error kind is `no_convergence`. The search always ends, so this error is very rare. Python raises `NoConvergenceError` (also an `ArithmeticError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call(
    "t_wet_bulb_from_hum_ratio", "si", {"t_dry_bulb": 25.0, "hum_ratio": 0.01, "pressure": 101325.0}
)
print(result)
```

```text
{'t_wet_bulb': 17.98567430224702}
```

**Method:** It searches by bisection for the wet bulb whose humidity ratio equals the input.

### `t_wet_bulb_from_rel_hum`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know the temperature, the relative humidity and the pressure. Use it for cooling and heat-stress work.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"t_wet_bulb_from_rel_hum"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. |
| `rel_hum` | `float` | 1 | relative humidity, as a fraction (0.5 means 50 %) | 0 to 1. |
| `pressure` | `float` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000. |

**Result:** Wet-bulb temperature, in degC. `call` gives a dictionary with the key `t_wet_bulb`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- `t_dry_bulb` or `rel_hum` is outside its range, `pressure` is 0 or below, or the solver needs a temperature outside -100 to 200 degC. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).
- The vapour pressure is not below `pressure`. The error kind is `inconsistent_inputs`. Python raises `InconsistentInputsError` (also a `ValueError`).
- The search for the answer does not reach its aim. The error kind is `no_convergence`. The search always ends, so this error is very rare. Python raises `NoConvergenceError` (also an `ArithmeticError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call(
    "t_wet_bulb_from_rel_hum", "si", {"t_dry_bulb": 25.0, "rel_hum": 0.5, "pressure": 101325.0}
)
print(result)
```

```text
{'t_wet_bulb': 17.889342251605253}
```

**Method:** It finds the humidity ratio, then searches by bisection for the wet bulb that gives that ratio.

### `t_wet_bulb_from_t_dew_point`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know the dew point. Use it when a dew-point sensor is your source.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"t_wet_bulb_from_t_dew_point"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. |
| `t_dew_point` | `float` | degC | dew-point temperature (the temperature at which the air starts to drop water) | -100 to 200, and not above the dry-bulb temperature. |
| `pressure` | `float` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000. |

**Result:** Wet-bulb temperature, in degC. `call` gives a dictionary with the key `t_wet_bulb`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- A temperature that the calculation needs is outside -100 to 200 degC, or `pressure` is 0 or below. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).
- `t_dew_point` is above `t_dry_bulb`, or `pressure` is not above the saturation pressure that the calculation needs. The error kind is `inconsistent_inputs`. Python raises `InconsistentInputsError` (also a `ValueError`).
- The search for the answer does not reach its aim. The error kind is `no_convergence`. The search always ends, so this error is very rare. Python raises `NoConvergenceError` (also an `ArithmeticError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call(
    "t_wet_bulb_from_t_dew_point",
    "si",
    {"t_dry_bulb": 25.0, "t_dew_point": 13.9, "pressure": 101325.0},
)
print(result)
```

```text
{'t_wet_bulb': 17.908422418200157}
```

**Method:** It finds the humidity ratio from the dew point, then the wet bulb from that ratio.

### `vap_pres_from_hum_ratio`

**In plain words:** Tells you the vapour pressure of the air when you know the humidity ratio and the air pressure. Use it to move from a mass view to a pressure view of the water.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"vap_pres_from_hum_ratio"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hum_ratio` | `float` | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more. |
| `pressure` | `float` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000. |

**Result:** Vapour pressure, in Pa. `call` gives a dictionary with the key `vap_pres`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- `hum_ratio` is negative or `pressure` is 0 or below. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call("vap_pres_from_hum_ratio", "si", {"hum_ratio": 0.01, "pressure": 101325.0})
print(result)
```

```text
{'vap_pres': 1603.383205816962}
```

**Method:** It splits the total pressure in proportion to the amounts of water and dry air.

### `vap_pres_from_rel_hum`

**In plain words:** Tells you how much water vapour the air holds, as a pressure, when you know the temperature and the relative humidity. Use it when a sensor gives relative humidity.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"vap_pres_from_rel_hum"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. |
| `rel_hum` | `float` | 1 | relative humidity, as a fraction (0.5 means 50 %) | 0 to 1. |

**Result:** Vapour pressure, in Pa. `call` gives a dictionary with the key `vap_pres`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- `t_dry_bulb` or `rel_hum` is outside its range. A common cause is 50 for 50 %. Pass 0.5.

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call("vap_pres_from_rel_hum", "si", {"t_dry_bulb": 25.0, "rel_hum": 0.5})
print(result)
```

```text
{'vap_pres': 1584.6082350718082}
```

**Method:** It multiplies the saturation pressure by the relative humidity.

### `vap_pres_from_t_dew_point`

**In plain words:** Tells you how much water vapour the air holds when you know its dew point. Use it when a dew-point sensor is your source.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"vap_pres_from_t_dew_point"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dew_point` | `float` | degC | dew-point temperature (the temperature at which the air starts to drop water) | -100 to 200. |

**Result:** Vapour pressure, in Pa. `call` gives a dictionary with the key `vap_pres`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- `t_dew_point` is outside -100 to 200. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call("vap_pres_from_t_dew_point", "si", {"t_dew_point": 13.9})
print(result)
```

```text
{'vap_pres': 1588.3216564339803}
```

**Method:** It takes the saturation pressure at the dew point.

### `vapor_pressure_deficit`

**In plain words:** Tells you how much more water vapour the air could still take. Use it for plants, drying and other work where dryness of the air matters.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"vapor_pressure_deficit"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. |
| `hum_ratio` | `float` | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more. |
| `pressure` | `float` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000. |

**Result:** Vapour pressure deficit, in Pa. `call` gives a dictionary with the key `vapor_pressure_deficit`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- `t_dry_bulb` is outside its range, `hum_ratio` is negative, or `pressure` is 0 or below. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call(
    "vapor_pressure_deficit", "si", {"t_dry_bulb": 25.0, "hum_ratio": 0.01, "pressure": 101325.0}
)
print(result)
```

```text
{'vapor_pressure_deficit': 1565.8332643266544}
```

**Method:** It subtracts the actual vapour pressure from the saturation pressure.

## Errors

A failed calculation raises a subclass of `PsychroError`. Each class also has a Python built-in base class, so a short `except` can catch it:

| Class | Built-in base | Cause |
|---|---|---|
| `OutOfRangeError` | `ValueError` | an input is outside its limits |
| `InconsistentInputsError` | `ValueError` | the inputs do not make one possible state |
| `NonFiniteError` | `ValueError` | an input is NaN (not a number) or infinite |
| `NoConvergenceError` | `ArithmeticError` | the search for the answer did not reach its aim (very rare) |
| `UnknownFunctionError` | `KeyError` | the function name does not exist |
| `UnknownVariantError` | `ValueError` | the function does not exist in that unit system |
| `LengthMismatchError` | `ValueError` | the buffers of a batch call have different lengths |

`LibraryNotFoundError` (also `OSError`) is raised at `import` time when the package cannot find its compiled code. It is not a `PsychroError`.

A missing or extra input name raises `TypeError`.

Each `PsychroError` has these attributes:

- `kind`: the error kind as text, for example `"out_of_range"`.
- `input`: the name of the input that caused the error, or an empty text.
- `function` and `variant`: the function and the unit system of the call.
- `code` and `status`: the numbers of the error, for programs that need them.

Catch a `PsychroError` and read the attributes:

```python
import pyrmathpsychro as psy

try:
    psy.call("vap_pres_from_rel_hum", "si", {"t_dry_bulb": 25.0, "rel_hum": 50.0})
except psy.PsychroError as error:
    print(type(error).__name__)
    print(error.kind, error.input, error.function, error.variant)
    print(error.status, error.code)
    print(isinstance(error, ValueError))
```

```text
OutOfRangeError
out_of_range rel_hum vap_pres_from_rel_hum si
513 1
True
```

Catch a built-in class when you do not need the details:

```python
import pyrmathpsychro as psy

try:
    psy.call("vap_pres_from_rel_hum", "si", {"t_dry_bulb": 25.0, "rel_hum": 50.0})
except ValueError as error:
    print("bad value:", error)
```

```text
bad value: vap_pres_from_rel_hum (si): out_of_range on input rel_hum
```

An unknown function name raises a `KeyError`:

```python
import pyrmathpsychro as psy

try:
    psy.call("no_such_function", "si", {})
except KeyError as error:
    print(error)
```

```text
no_such_function (si): unknown_function
```

## Number types

- `call`, `moist_air` and `call_batch` use f64 (64-bit) numbers.
- `call32`, `moist_air32` and `call32_batch` use f32 (32-bit) numbers.
- All forms give Python `float` values. An f32 value becomes a Python `float` with exactly the same value.
- An f32 result has about 7 correct digits. An f64 result has about 15.

## Accuracy

The results of the Python package are the results of the Rust core, bit for bit. The package tests replay 21,516 stored test rows, f64 and f32 together, and compare the bits with the Rust results.

The Rust core was compared with a calculation with 50 digits, with PsychroLib values, with table values and, for five functions, with CoolProp values. In the largest comparison, every result was inside its limit:

- The largest relative error of a result that is not near 0 was 5.2e-10 (the function `t_dew_point_from_hum_ratio`, SI).
- The largest absolute error was 8.8e-7 J/kg, on an enthalpy of about 50000 J/kg. The relative error there was 2e-14.
- The temperature conversions are exact up to 2.8e-14 degrees.

The equations are those of the ASHRAE Handbook - Fundamentals (2017), chapter 1, as PsychroLib implements them. Nobody on the project has read the handbook. ASHRAE does not certify, approve or endorse this library. It does not replace a check of the result by a qualified person.

See the [measured accuracy](https://github.com/ricemath/ricemath-psychro/blob/main/docs/accuracy-measured.md) for every function.

## Release notes

Newest first. This list shows what a Python user can see. The [full CHANGELOG.md](https://github.com/ricemath/ricemath-psychro/blob/main/CHANGELOG.md) has all the notes, also for the other languages.

### 0.1.1 - 2026-12-13

First release of `pyrmathpsychro` on PyPI.

- All 45 functions, the moist-air states and the batch calls, in f64 and in f32 (32-bit) numbers.
- One wheel holds the compiled module and a layer that calls the C library, so you install one package.
- The module `pyrmathpsychro.psychrolib` offers the function names of PsychroLib, so code written for PsychroLib needs few changes.

Known limit: for a state whose wet bulb would be above the boiling point of the pressure (for example dry bulb 200 degC, humidity ratio 0.2, 101325 Pa), `t_wet_bulb_from_hum_ratio` and the functions that use it give the same result as PsychroLib 2.5.0 (199.99974 degC in that example). The result is not physical there.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-psychro/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-psychro/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-psychro/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
